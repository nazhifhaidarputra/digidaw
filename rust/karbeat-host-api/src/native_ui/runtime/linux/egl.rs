//! Keeps the embedder's EGL context away from plugin code on the GLib thread.
//!
//! Flutter's Linux embedder renders with EGL and leaves its context current on the GTK main
//! thread, which is also the native UI owner. libglvnd refuses `glXMakeCurrent` while a context
//! of another window-system binding is current on the calling thread and reports it as an X
//! `BadAccess` error. Plugins that draw with GLX (DPF/pugl editors such as Dragonfly Reverb)
//! install no X error handler, so Xlib's default handler exits the process. Every callback the
//! runtime runs therefore releases the current EGL context first and restores it afterwards.

use std::{
    ffi::{c_int, c_uint, c_void},
    ptr::null_mut,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use libloading::os::unix::{Library, RTLD_LOCAL, RTLD_NOW};
use tracing::warn;

type EglHandle = *mut c_void;
type EglBoolean = c_uint;
type EglEnum = c_uint;

type GetCurrentHandle = unsafe extern "C" fn() -> EglHandle;
type GetCurrentSurface = unsafe extern "C" fn(EglEnum) -> EglHandle;
type MakeCurrent = unsafe extern "C" fn(EglHandle, EglHandle, EglHandle, EglHandle) -> EglBoolean;
type GetError = unsafe extern "C" fn() -> c_int;

const EGL_LIBRARY: &str = "libEGL.so.1";
const EGL_FALSE: EglBoolean = 0;
const EGL_DRAW: EglEnum = 0x3059;
const EGL_READ: EglEnum = 0x305A;
/// `RTLD_NOLOAD` from glibc and musl: only succeed when the library is already loaded.
const RTLD_NOLOAD: c_int = 0x4;

static EGL: OnceLock<EglApi> = OnceLock::new();
static RELEASE_FAILURE_REPORTED: AtomicBool = AtomicBool::new(false);
static RESTORE_FAILURE_REPORTED: AtomicBool = AtomicBool::new(false);

struct EglApi {
    _library: Library,
    get_current_display: GetCurrentHandle,
    get_current_context: GetCurrentHandle,
    get_current_surface: GetCurrentSurface,
    make_current: MakeCurrent,
    get_error: GetError,
}

impl EglApi {
    /// Returns the process's EGL entry points once something else has loaded libEGL.
    ///
    /// No EGL context can be current before libEGL is loaded, so the runtime never loads it
    /// itself; a miss is retried on the next callback in case the embedder loads it later.
    fn loaded() -> Option<&'static Self> {
        if let Some(api) = EGL.get() {
            return Some(api);
        }
        let api = Self::open()?;
        Some(EGL.get_or_init(|| api))
    }

    fn open() -> Option<Self> {
        // SAFETY: RTLD_NOLOAD only returns a handle to an already initialized libEGL, so no
        // library constructors run here.
        let library =
            unsafe { Library::open(Some(EGL_LIBRARY), RTLD_NOW | RTLD_LOCAL | RTLD_NOLOAD) }
                .ok()?;
        Some(Self {
            // SAFETY: eglGetCurrentDisplay has this signature in EGL 1.4.
            get_current_display: unsafe { entry_point(&library, b"eglGetCurrentDisplay\0") }?,
            // SAFETY: eglGetCurrentContext has this signature in EGL 1.4.
            get_current_context: unsafe { entry_point(&library, b"eglGetCurrentContext\0") }?,
            // SAFETY: eglGetCurrentSurface has this signature in EGL 1.4.
            get_current_surface: unsafe { entry_point(&library, b"eglGetCurrentSurface\0") }?,
            // SAFETY: eglMakeCurrent has this signature in EGL 1.4.
            make_current: unsafe { entry_point(&library, b"eglMakeCurrent\0") }?,
            // SAFETY: eglGetError has this signature in EGL 1.4.
            get_error: unsafe { entry_point(&library, b"eglGetError\0") }?,
            _library: library,
        })
    }

    fn error(&self) -> c_int {
        // SAFETY: eglGetError takes no arguments and only reads thread state.
        unsafe { (self.get_error)() }
    }
}

/// Reads a function pointer out of `library`.
///
/// # Safety
///
/// `T` must be the function-pointer type of `name`'s C signature.
unsafe fn entry_point<T: Copy>(library: &Library, name: &[u8]) -> Option<T> {
    // SAFETY: the caller guarantees that `T` matches the symbol's signature.
    let symbol = unsafe { library.get::<T>(name) }.ok()?;
    Some(*symbol)
}

/// The EGL binding that was current on this thread before plugin code ran.
struct ReleasedEglContext {
    api: &'static EglApi,
    display: EglHandle,
    draw: EglHandle,
    read: EglHandle,
    context: EglHandle,
}

impl ReleasedEglContext {
    /// Releases the calling thread's current EGL context, if there is one.
    fn release() -> Option<Self> {
        let api = EglApi::loaded()?;
        // SAFETY: eglGetCurrentContext takes no arguments and only reads thread state.
        let context = unsafe { (api.get_current_context)() };
        if context.is_null() {
            return None;
        }
        // SAFETY: eglGetCurrentDisplay takes no arguments and only reads thread state.
        let display = unsafe { (api.get_current_display)() };
        // SAFETY: EGL_DRAW is a valid readdraw argument.
        let draw = unsafe { (api.get_current_surface)(EGL_DRAW) };
        // SAFETY: EGL_READ is a valid readdraw argument.
        let read = unsafe { (api.get_current_surface)(EGL_READ) };
        // SAFETY: `display` is the thread's current, initialized display; null surfaces and a
        // null context release the binding.
        let released = unsafe { (api.make_current)(display, null_mut(), null_mut(), null_mut()) };
        if released == EGL_FALSE {
            if !RELEASE_FAILURE_REPORTED.swap(true, Ordering::Relaxed) {
                warn!(
                    "Failed to release the UI thread's EGL context before plugin code (EGL error {:#x}); GLX plugin editors may fail",
                    api.error()
                );
            }
            return None;
        }
        Some(Self {
            api,
            display,
            draw,
            read,
            context,
        })
    }
}

impl Drop for ReleasedEglContext {
    fn drop(&mut self) {
        // SAFETY: these are the exact handles that were current on this thread before
        // `release`, and the embedder that owns them is still running.
        let restored =
            unsafe { (self.api.make_current)(self.display, self.draw, self.read, self.context) };
        if restored == EGL_FALSE && !RESTORE_FAILURE_REPORTED.swap(true, Ordering::Relaxed) {
            warn!(
                "Failed to restore the UI thread's EGL context after plugin code (EGL error {:#x}); a plugin may have left a GL context current",
                self.api.error()
            );
        }
    }
}

/// Runs `callback` with no EGL context current on this thread, then restores the context that
/// was current before, also when `callback` unwinds.
pub(super) fn without_current_egl<T>(callback: impl FnOnce() -> T) -> T {
    let _released = ReleasedEglContext::release();
    callback()
}
