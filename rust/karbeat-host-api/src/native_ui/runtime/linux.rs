//! Native UI owner on Linux: a dedicated thread running its own GLib main context.
//!
//! Plugin editors here are X11 or Wayland windows on connections of their own, so nothing ties
//! the owner to GTK. Running it beside Flutter's GTK thread instead of on it means creating,
//! pumping, and destroying plugins never stalls the Flutter window, which presents its frames on
//! the GTK thread. Every source is attached to the owner's context explicitly: the default
//! context belongs to GTK.

use std::{
    ffi::{c_int, c_uint},
    marker::PhantomData,
    mem::transmute,
    rc::Rc,
    sync::{
        Mutex, OnceLock, PoisonError,
        atomic::{AtomicBool, Ordering},
        mpsc::sync_channel,
    },
    thread::Builder,
    time::Duration,
};

use glib::{
    ControlFlow, MainContext, MainLoop, Priority, Source,
    ffi::{
        GSource, g_source_attach, g_source_set_callback, g_timeout_source_new, gboolean, gpointer,
    },
    source::idle_source_new,
    translate::{FromGlibPtrFull, ToGlibPtr},
};

use super::{
    super::{NativeUiError, NativeUiWakeHandle},
    common::{self, NativeUiControlFlow, NativeUiDispatcher},
};

static DRAIN_SCHEDULED: AtomicBool = AtomicBool::new(false);

/// The owner thread's main context, set once the thread is bound and running.
static OWNER_CONTEXT: OnceLock<MainContext> = OnceLock::new();

/// Serializes starting the owner thread.
static OWNER_START: Mutex<()> = Mutex::new(());

/// GLib wake handle that coalesces scheduling of the bounded UI task drain.
#[derive(Debug, Clone, Copy, Default)]
pub struct GlibWakeHandle;

impl NativeUiWakeHandle for GlibWakeHandle {
    fn wake(&self) -> Result<(), NativeUiError> {
        wake_ui_owner()
    }
}

pub(super) fn initialize_dispatcher() -> Result<(), NativeUiError> {
    owner_context()?;
    schedule_drain()
}

pub(super) fn wake_ui_owner() -> Result<(), NativeUiError> {
    schedule_drain()
}

/// The owner's context, starting the owner thread the first time.
fn owner_context() -> Result<&'static MainContext, NativeUiError> {
    if let Some(context) = OWNER_CONTEXT.get() {
        return Ok(context);
    }
    let _start = OWNER_START.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(context) = OWNER_CONTEXT.get() {
        return Ok(context);
    }
    common::ensure_queue()?;
    let context = MainContext::new();
    let owner_context = context.clone();
    let (ready, started) = sync_channel(1);
    Builder::new()
        .name("karbeat-native-ui".to_owned())
        .spawn(move || run_owner(&owner_context, |result| drop(ready.send(result))))
        .map_err(|error| NativeUiError::RuntimeInitializationFailed(error.to_string()))?;
    started
        .recv()
        .map_err(|_| NativeUiError::RuntimeUnavailable)??;
    Ok(OWNER_CONTEXT.get_or_init(|| context))
}

/// Binds the calling thread as the owner and runs `context` until the process exits.
fn run_owner(context: &MainContext, started: impl FnOnce(Result<(), NativeUiError>)) {
    let result = context.with_thread_default(|| {
        if let Err(error) = common::bind_owner_thread() {
            started(Err(error));
            return;
        }
        started(Ok(()));
        MainLoop::new(Some(context), false).run();
    });
    if let Err(error) = result {
        tracing::error!("Native UI owner could not take its main context: {error}");
    }
}

fn schedule_drain() -> Result<(), NativeUiError> {
    let context = owner_context()?;
    if DRAIN_SCHEDULED
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Ok(());
    }
    // A source rather than `invoke`, which would run the drain inside an owner-thread caller.
    idle_source_new(None, Priority::DEFAULT_IDLE, || {
        drain_on_ui_owner();
        ControlFlow::Break
    })
    .attach(Some(context));
    Ok(())
}

fn drain_on_ui_owner() {
    DRAIN_SCHEDULED.store(false, Ordering::Release);
    if common::drain_owner_tasks()
        && let Err(error) = schedule_drain()
    {
        tracing::error!("Native UI owner could not reschedule its task drain: {error}");
    }
}

/// A recurring native UI interval. It stays installed until its callback returns
/// [`NativeUiControlFlow::Break`].
#[derive(Debug)]
pub struct NativeUiInterval {
    _source: Source,
}

/// Installs a recurring callback on the native UI owner.
pub fn install_ui_interval(
    interval: Duration,
    callback: impl FnMut() -> NativeUiControlFlow + 'static,
) -> Result<NativeUiInterval, NativeUiError> {
    let milliseconds = c_uint::try_from(interval.as_millis()).unwrap_or(c_uint::MAX);
    // SAFETY: the new source is owned here until `attach_owner_source` takes it.
    let source = unsafe { g_timeout_source_new(milliseconds) };
    let callback: OwnerCallback = Box::new(callback);
    // SAFETY: a timeout source calls a plain `GSourceFunc`.
    let source = unsafe { attach_owner_source(source, Some(run_source), callback) }?;
    Ok(NativeUiInterval { _source: source })
}

/// A Unix file descriptor watched by the native UI owner. Dropping it stops the watch; drop it on
/// the owner thread, where its callback lives.
pub struct UiFdSource {
    source: Option<Source>,
    active: Rc<AtomicBool>,
    _owner_thread: PhantomData<Rc<()>>,
}

impl Drop for UiFdSource {
    fn drop(&mut self) {
        if self.active.swap(false, Ordering::AcqRel)
            && let Some(source) = self.source.take()
        {
            source.destroy();
        }
    }
}

/// Watches a Unix file descriptor on the native UI owner.
pub fn install_ui_fd_source(
    fd: c_int,
    mut callback: impl FnMut() -> NativeUiControlFlow + 'static,
) -> Result<UiFdSource, NativeUiError> {
    let active = Rc::new(AtomicBool::new(true));
    let callback_active = active.clone();
    let callback: OwnerCallback = Box::new(move || {
        let result = callback();
        if result == NativeUiControlFlow::Break {
            callback_active.store(false, Ordering::Release);
        }
        result
    });
    // SAFETY: the new source is owned here until `attach_owner_source` takes it.
    let source = unsafe { g_unix_fd_source_new(fd, G_IO_IN | G_IO_ERR | G_IO_HUP) };
    // SAFETY: GLib calls a Unix FD source's callback as `GUnixFDSourceFunc`, the signature of
    // `run_fd_source`, and documents casting it to `GSourceFunc` for `g_source_set_callback`.
    let function = unsafe {
        transmute::<GlibUnixFdCallback, unsafe extern "C" fn(gpointer) -> gboolean>(run_fd_source)
    };
    // SAFETY: `function` matches how a Unix FD source calls back, as above.
    let source = unsafe { attach_owner_source(source, Some(function), callback) }?;
    Ok(UiFdSource {
        source: Some(source),
        active,
        _owner_thread: PhantomData,
    })
}

/// A callback that runs only on the owner thread, so it need not be `Send`.
type OwnerCallback = Box<dyn FnMut() -> NativeUiControlFlow>;

/// Attaches `source` to the owner's context with `callback`.
///
/// # Safety
///
/// `source` must be a new source this call may take, and GLib must call `function` with the
/// callback data this sets, as a source of its kind calls back. Must run on the owner thread,
/// where the callback is called and freed.
unsafe fn attach_owner_source(
    source: *mut GSource,
    function: Option<unsafe extern "C" fn(gpointer) -> gboolean>,
    callback: OwnerCallback,
) -> Result<Source, NativeUiError> {
    if source.is_null() {
        return Err(NativeUiError::RuntimeInitializationFailed(
            "GLib did not create a source".into(),
        ));
    }
    // SAFETY: the caller hands over the only reference to `source`.
    let source = unsafe { Source::from_glib_full(source) };
    if !NativeUiDispatcher::is_owner_thread() {
        return Err(NativeUiError::WrongThread);
    }
    let context = OWNER_CONTEXT
        .get()
        .ok_or(NativeUiError::RuntimeUnavailable)?;
    let callback = Box::into_raw(Box::new(callback));
    // SAFETY: GLib owns `callback` from here and frees it once through `drop_callback`. The
    // caller guarantees `function` reads it as an `OwnerCallback`.
    unsafe {
        g_source_set_callback(
            source.to_glib_none().0,
            function,
            callback.cast(),
            Some(drop_callback),
        );
    }
    // SAFETY: both pointers are live; the context takes its own reference to the source.
    unsafe {
        g_source_attach(source.to_glib_none().0, context.to_glib_none().0);
    }
    Ok(source)
}

const G_IO_IN: c_uint = 1;
const G_IO_ERR: c_uint = 8;
const G_IO_HUP: c_uint = 16;

type GlibUnixFdCallback = unsafe extern "C" fn(c_int, c_uint, gpointer) -> gboolean;

unsafe extern "C" {
    fn g_unix_fd_source_new(fd: c_int, condition: c_uint) -> *mut GSource;
}

/// Calls the `OwnerCallback` in `user_data`.
unsafe fn call_owner_callback(user_data: gpointer) -> gboolean {
    // SAFETY: `attach_owner_source` set this exact allocation as the callback data.
    let callback = unsafe { &mut *user_data.cast::<OwnerCallback>() };
    gboolean::from(callback() == NativeUiControlFlow::Continue)
}

unsafe extern "C" fn run_source(user_data: gpointer) -> gboolean {
    // SAFETY: GLib passes the callback data `attach_owner_source` set.
    unsafe { call_owner_callback(user_data) }
}

unsafe extern "C" fn run_fd_source(_: c_int, _: c_uint, user_data: gpointer) -> gboolean {
    // SAFETY: GLib passes the callback data `attach_owner_source` set.
    unsafe { call_owner_callback(user_data) }
}

unsafe extern "C" fn drop_callback(user_data: gpointer) {
    // SAFETY: this is the unique allocation `attach_owner_source` handed to GLib.
    drop(unsafe { Box::from_raw(user_data.cast::<OwnerCallback>()) });
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "runtime test fixtures fail on unexpected results"
)]
mod tests {
    use std::{
        cell::RefCell,
        io::Write,
        os::{fd::AsRawFd, unix::net::UnixStream},
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
            mpsc::{channel, sync_channel},
        },
        thread::{current, spawn},
        time::Duration,
    };

    use super::super::common::NativeUiDispatcher;
    use super::{UiFdSource, install_ui_fd_source, install_ui_interval};
    use crate::native_ui::NativeUiControlFlow;
    use futures_lite::future::block_on;

    thread_local! {
        static FD_SOURCE: RefCell<Option<UiFdSource>> = const { RefCell::new(None) };
    }

    #[test]
    fn tasks_run_on_a_dedicated_owner_thread() {
        let dispatcher = NativeUiDispatcher::initialize().unwrap();
        let caller = current().id();
        // Nothing iterates the default main context here, as nothing would in the app while GTK
        // is busy: the owner runs on its own.
        let (owner, is_owner, name) = block_on(dispatcher.dispatch(|| {
            Ok((
                current().id(),
                NativeUiDispatcher::is_owner_thread(),
                current().name().map(str::to_owned),
            ))
        }))
        .unwrap();
        assert_ne!(owner, caller);
        assert!(is_owner);
        assert_eq!(name.as_deref(), Some("karbeat-native-ui"));
        assert!(!NativeUiDispatcher::is_owner_thread());
    }

    #[test]
    fn a_request_dropped_before_it_is_polled_never_runs() {
        let dispatcher = NativeUiDispatcher::initialize().unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let task_calls = calls.clone();
        drop(dispatcher.dispatch(move || {
            task_calls.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }));
        block_on(dispatcher.dispatch(|| Ok(()))).unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn more_requests_than_one_drain_takes_all_complete() {
        let (queued, ready) = sync_channel(1);
        let calls = Arc::new(AtomicUsize::new(0));
        let worker_calls = calls.clone();
        let worker = spawn(move || {
            let dispatcher = NativeUiDispatcher::initialize().unwrap();
            let requests = (0..9)
                .map(|_| {
                    let calls = worker_calls.clone();
                    dispatcher.dispatch(move || {
                        calls.fetch_add(1, Ordering::Relaxed);
                        Ok(())
                    })
                })
                .collect::<Vec<_>>();
            for request in requests {
                block_on(request).unwrap();
            }
            queued.send(()).unwrap();
        });
        ready.recv_timeout(Duration::from_secs(5)).unwrap();
        worker.join().unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 9);
    }

    #[test]
    fn intervals_and_fd_sources_run_on_the_owner() {
        let dispatcher = NativeUiDispatcher::initialize().unwrap();
        let (fired, events) = channel();
        let (mut writer, reader) = UnixStream::pair().unwrap();
        let interval_fired = fired.clone();
        block_on(dispatcher.dispatch(move || {
            let mut ticks = 0;
            install_ui_interval(Duration::from_millis(1), move || {
                ticks += 1;
                if ticks < 3 {
                    return NativeUiControlFlow::Continue;
                }
                interval_fired.send("interval").unwrap();
                NativeUiControlFlow::Break
            })?;
            let source = install_ui_fd_source(reader.as_raw_fd(), move || {
                let _reader = &reader;
                fired.send("fd").unwrap();
                NativeUiControlFlow::Break
            })?;
            FD_SOURCE.with(|slot| *slot.borrow_mut() = Some(source));
            Ok(())
        }))
        .unwrap();
        writer.write_all(b"x").unwrap();

        let mut seen = [
            events.recv_timeout(Duration::from_secs(5)).unwrap(),
            events.recv_timeout(Duration::from_secs(5)).unwrap(),
        ];
        seen.sort_unstable();
        assert_eq!(seen, ["fd", "interval"]);
        block_on(dispatcher.dispatch(|| {
            FD_SOURCE.with(|slot| drop(slot.borrow_mut().take()));
            Ok(())
        }))
        .unwrap();
    }
}
