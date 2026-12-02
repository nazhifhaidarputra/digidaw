//! Native UI-loop gateway shared by format backends. Only message payloads and exclusive audio
//! endpoints cross threads.
//!
//! Each backend owns one thread-local [`NativeHost`] on the native UI thread. Requests reach it
//! through [`call`] and the state and preparation functions below; its periodic pump advances
//! bounded preparation and state transactions, retires returned processors, services native
//! events, and coalesces parameter-state flushes without moving native or window objects to
//! worker threads.

use crate::{
    ControlTransfer, DigidawPluginHost, HostCapabilities, HostError, HostEvent, HostInstanceId,
    NativeEditorBinding, NativeEditorEvent, NativeSurfacePreference, NativeUiControlFlow,
    NativeUiDispatcher, NativeUiPlatform, NativeWindow, NativeWindowConstraints, NativeWindowId,
    NativeWindowIdAllocator, NativeWindowSize, NativeWindowSpec, PluginDescriptor, PluginState,
    PreparedProcessor, ProcessingConfig, ProcessorRetirement, SystemNativeUi, install_ui_interval,
    spawn_ui_local,
};
use futures_lite::future::yield_now;
use karbeat_plugin_api::prelude::ParameterSpec;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    mem::take,
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
    thread::Builder,
    time::{Duration, Instant},
};
use tokio::sync::oneshot;

type NativeBinding = NativeEditorBinding<<SystemNativeUi as NativeUiPlatform>::Window>;

/// Callback a plugin editor uses to ask its host window for new client dimensions.
pub type EditorResizeHandler = Rc<dyn Fn(u32, u32) -> bool>;

/// Owner-side hooks a format backend exposes to the shared native runtime, beyond the universal
/// host contracts.
pub trait NativeBackend: DigidawPluginHost + Sized + 'static {
    /// Format name used in diagnostics.
    const LABEL: &'static str;
    /// Whether editor bounds are known only once the view is attached to its parent window.
    const EDITOR_SIZED_ON_ATTACH: bool = false;
    /// Cooperative preparation state carried between native-loop iterations.
    type PrepareJob: 'static;

    /// Creates the backend on the native UI thread that will own it.
    fn create_on_owner() -> Self;
    /// Runs `action` with this backend's thread-local runtime slot.
    fn with_runtime_slot<R>(action: impl FnOnce(&RefCell<Option<NativeHost<Self>>>) -> R) -> R;
    /// Flag published once the runtime and its periodic pump are installed.
    fn runtime_ready() -> &'static AtomicBool;
    /// Starts preparing a suspended instance for `config`.
    fn begin_prepare(
        &mut self,
        instance: HostInstanceId,
        config: &ProcessingConfig,
    ) -> Result<Self::PrepareJob, HostError>;
    /// Advances a bounded slice of preparation and returns `true` once the instance is prepared.
    fn advance_prepare(
        &mut self,
        instance: HostInstanceId,
        job: &mut Self::PrepareJob,
    ) -> Result<bool, HostError>;
    /// Whether control-side parameter edits still wait to reach the processor.
    fn has_pending_parameters(&self, instance: HostInstanceId) -> Result<bool, HostError>;
    /// Dispatches the backend's own timers, descriptors, and editor idle work.
    fn pump(&mut self) -> Result<(), HostError>;
    /// Installs the callback used when the plugin asks its host window to resize.
    fn set_editor_resize_handler(
        &mut self,
        instance: HostInstanceId,
        handler: EditorResizeHandler,
    ) -> Result<(), HostError>;
    /// Returns the discovery descriptor retained for `instance`.
    fn descriptor(&self, instance: HostInstanceId) -> Result<&PluginDescriptor, HostError>;
    /// Returns the processing configuration `instance` is prepared for.
    fn processing_config(&self, instance: HostInstanceId) -> Result<&ProcessingConfig, HostError>;

    /// The plugin's own state-restore work, for formats that allow it on any thread.
    type RestoreJob: Send + 'static;
    /// What a finished [`Self::RestoreJob`] hands back to the owner.
    type Restored: Send + 'static;

    /// Starts restoring `state` into a prepared, suspended `instance`.
    ///
    /// Returns a job when the format lets the plugin's restore code run on another thread, or
    /// `None` to restore on the owner. A restore can take seconds for a sampler loading its
    /// samples; off the owner, it runs beside the preparation of other plugins. Until
    /// [`Self::finish_off_owner_restore`], the owner must not use `instance`.
    fn begin_off_owner_restore(
        &mut self,
        _instance: HostInstanceId,
        _state: &PluginState,
    ) -> Result<Option<Self::RestoreJob>, HostError> {
        Ok(None)
    }

    /// Runs a restore job, on a thread that is not the owner.
    fn run_off_owner_restore(job: Self::RestoreJob) -> Self::Restored;

    /// Completes, on the owner, a restore whose job has returned.
    fn finish_off_owner_restore(
        &mut self,
        _instance: HostInstanceId,
        _restored: Self::Restored,
    ) -> Result<(), HostError> {
        Err(HostError::InvalidTransition)
    }
}

/// Native-UI-thread runtime that owns one format backend, its editor windows, and pending
/// lifecycle work.
pub struct NativeHost<B: NativeBackend> {
    /// Format backend whose native objects share this runtime's native UI thread.
    pub host: B,
    native_ui: SystemNativeUi,
    window_ids: NativeWindowIdAllocator,
    windows: HashMap<HostInstanceId, Rc<RefCell<NativeBinding>>>,
    window_owners: HashMap<NativeWindowId, HostInstanceId>,
    editor_contexts: HashMap<HostInstanceId, String>,
    events: Vec<HostEvent>,
    event_overflow: Option<HostInstanceId>,
    parameter_flush_due: HashMap<HostInstanceId, Instant>,
    retirements: HashMap<HostInstanceId, NativeRetirement>,
    state_operations: HashSet<HostInstanceId>,
    parameter_flush_active: HashSet<HostInstanceId>,
    control_retirements: Vec<Box<dyn FnMut() -> bool>>,
}

struct NativeRetirement {
    queue: ProcessorRetirement,
    returned: bool,
}

impl NativeRetirement {
    /// Drops the endpoint if the audio side handed it back. Returns whether the instance is
    /// free to destroy: the endpoint came back, or its sender is gone without it.
    fn collect(&mut self) -> bool {
        if let Some(endpoint) = self.queue.take() {
            drop(endpoint);
            self.returned = true;
        }
        let abandoned = self.queue.is_abandoned();
        if abandoned {
            self.returned = true;
        }
        self.returned && abandoned
    }
}

/// A suspended instance ready for acknowledged engine publication. The native owner retains
/// teardown responsibility if publication fails or the transfer is abandoned.
pub struct PreparedNativeInstance {
    /// Runtime handle of the suspended native instance.
    pub instance: HostInstanceId,
    /// Features reported by the prepared plugin.
    pub capabilities: HostCapabilities,
    /// Parameter specifications discovered from the plugin controller.
    pub parameters: Vec<ParameterSpec>,
    /// Fresh opaque component and controller state captured after preparation.
    pub state: PluginState,
    /// Single-owner processor transfer reserved for publication to the audio engine.
    pub processor: PreparedProcessor,
}

impl<B: NativeBackend> NativeHost<B> {
    fn new(host: B, native_ui: SystemNativeUi) -> Self {
        Self {
            host,
            native_ui,
            window_ids: NativeWindowIdAllocator::default(),
            windows: HashMap::new(),
            window_owners: HashMap::new(),
            editor_contexts: HashMap::new(),
            events: Vec::new(),
            event_overflow: None,
            parameter_flush_due: HashMap::new(),
            retirements: HashMap::new(),
            state_operations: HashSet::new(),
            parameter_flush_active: HashSet::new(),
            control_retirements: Vec::new(),
        }
    }

    /// Reserves return capacity before a control command can enter the DSP queue.
    pub fn prepare_control<T: Send + 'static>(
        &mut self,
        payload: T,
    ) -> Result<ControlTransfer<T>, HostError> {
        if self.control_retirements.len() >= 128 {
            return Err(HostError::Busy);
        }
        let (transfer, mut retirement) = ControlTransfer::new(payload);
        self.control_retirements
            .push(Box::new(move || retirement.collect()));
        Ok(transfer)
    }

    /// Creates, prepares, optionally restores, snapshots, and transfers an instance synchronously.
    ///
    /// Any failure triggers instance cleanup; if cleanup also fails, both errors are preserved in
    /// [`HostError::LifecycleCleanup`]. This method must run on the native owner.
    pub fn create_prepared(
        &mut self,
        descriptor: &PluginDescriptor,
        config: &ProcessingConfig,
        state: Option<&PluginState>,
    ) -> Result<PreparedNativeInstance, HostError> {
        config.validate()?;
        let instance = self.host.create(descriptor)?;
        let result = (|| {
            self.host.prepare(instance, config)?;
            self.finish_prepared(instance, state)
        })();
        result.map_err(|operation| self.cleanup_failed_creation(instance, operation))
    }

    fn finish_prepared(
        &mut self,
        instance: HostInstanceId,
        state: Option<&PluginState>,
    ) -> Result<PreparedNativeInstance, HostError> {
        if let Some(state) = state {
            self.host.restore_state(instance, state)?;
        }
        let capabilities = self.host.capabilities(instance)?;
        let parameters = self.host.parameters(instance)?;
        let state = self.host.save_state(instance)?;
        let processor = self.take_processor(instance)?;
        Ok(PreparedNativeInstance {
            instance,
            capabilities,
            parameters,
            state,
            processor,
        })
    }

    fn cleanup_failed_creation(
        &mut self,
        instance: HostInstanceId,
        operation: HostError,
    ) -> HostError {
        match self.destroy(instance) {
            Ok(()) => operation,
            Err(cleanup) => HostError::LifecycleCleanup {
                operation: Box::new(operation),
                cleanup: Box::new(cleanup),
            },
        }
    }

    /// Prepare an exclusive endpoint for engine publication with reserved return capacity.
    pub fn take_processor(&mut self, id: HostInstanceId) -> Result<PreparedProcessor, HostError> {
        if self.retirements.contains_key(&id) {
            return Err(HostError::InvalidTransition);
        }
        let endpoint = self.host.take_processor(id)?;
        let (endpoint, retirement) = endpoint.prepare_transfer()?;
        self.retirements.insert(
            id,
            NativeRetirement {
                queue: retirement,
                returned: false,
            },
        );
        Ok(endpoint)
    }

    /// Creates and attaches the plugin editor to a host-owned native window, or focuses it if open.
    ///
    /// Window creation remains hidden until attachment succeeds. Any attachment or presentation
    /// failure closes the plugin view and tears down the partially created binding.
    pub fn open_editor(&mut self, id: HostInstanceId) -> Result<(), HostError> {
        if let Some(binding) = self.windows.get(&id) {
            binding.borrow_mut().request_focus()?;
            return Ok(());
        }
        let size = self.host.editor_size(id)?;
        let constraints = self.host.editor_constraints(id)?;
        let preferred_surface = self.host.editor_surface_preference(id)?;
        if matches!(preferred_surface, NativeSurfacePreference::Require(kind) if !self.native_ui.capabilities().supports(kind))
        {
            return Err(HostError::Unsupported(
                "native editor requires an unavailable platform surface",
            ));
        }
        let title = self.editor_title(id, self.editor_contexts.get(&id).map(String::as_str))?;
        let window_id = self.window_ids.allocate()?;
        let window = self.native_ui.create_window(
            window_id,
            &NativeWindowSpec {
                title: &title,
                initial_size: size,
                constraints,
                initially_visible: false,
                preferred_surface,
                stay_on_top: true,
            },
        )?;
        let binding = Rc::new(RefCell::new(NativeEditorBinding::new(window)?));
        let resize_binding = Rc::downgrade(&binding);
        self.host.set_editor_resize_handler(
            id,
            Rc::new(move |width, height| {
                let Ok(size) = NativeWindowSize::new(width, height) else {
                    return false;
                };
                resize_binding.upgrade().is_some_and(|binding| {
                    binding
                        .try_borrow_mut()
                        .is_ok_and(|mut binding| binding.resize_window(size).is_ok())
                })
            }),
        )?;
        let parent = binding.borrow().window()?.parent_handle()?;
        if let Err(error) = self.host.open_editor(id, &parent) {
            drop(self.host.close_editor(id));
            return Err(error);
        }
        if B::EDITOR_SIZED_ON_ATTACH
            && let Err(error) = self.apply_attached_bounds(id, &binding, size, constraints)
        {
            tracing::warn!("{} editor bounds after attachment: {error}", B::LABEL);
        }
        let show_result = (|| {
            let mut binding = binding.borrow_mut();
            binding.mark_attached()?;
            binding.show()?;
            binding.request_focus()
        })();
        if let Err(error) = show_result {
            drop(self.host.close_editor(id));
            let mut binding = binding.borrow_mut();
            binding.begin_close();
            drop(binding.finish_close());
            return Err(error.into());
        }
        self.window_owners.insert(window_id, id);
        self.windows.insert(id, binding);
        Ok(())
    }

    /// Applies the bounds an editor reports once it exists inside its parent window.
    fn apply_attached_bounds(
        &mut self,
        id: HostInstanceId,
        binding: &Rc<RefCell<NativeBinding>>,
        created_size: NativeWindowSize,
        created_constraints: NativeWindowConstraints,
    ) -> Result<(), HostError> {
        let constraints = self.host.editor_constraints(id)?;
        let size = self.host.editor_size(id)?;
        let mut binding = binding.borrow_mut();
        if constraints != created_constraints {
            binding.window_mut()?.set_constraints(constraints)?;
        }
        if size != created_size {
            binding.resize_window(size)?;
        }
        Ok(())
    }

    fn editor_title(&self, id: HostInstanceId, context: Option<&str>) -> Result<String, HostError> {
        let descriptor = self.host.descriptor(id)?;
        let context = context.map_or_else(|| format!("Instance {}", id.0), str::to_owned);
        Ok(format!("DigiDAW — {} — {context}", descriptor.name))
    }

    /// Applies project context labels without replacing the editor or its processing instance.
    pub fn set_editor_context(
        &mut self,
        id: HostInstanceId,
        context: String,
    ) -> Result<(), HostError> {
        let title = self.editor_title(id, Some(&context))?;
        if let Some(binding) = self.windows.get(&id) {
            binding.borrow_mut().window_mut()?.set_title(&title)?;
        }
        self.editor_contexts.insert(id, context);
        Ok(())
    }

    /// Detaches the plugin editor and then destroys its host-owned native window.
    ///
    /// If plugin detachment fails, the binding is restored to the open-window table so ownership
    /// is not lost and the caller can retry.
    pub fn close_editor(&mut self, id: HostInstanceId) -> Result<(), HostError> {
        let Some(binding) = self.windows.remove(&id) else {
            return self.host.close_editor(id);
        };
        let window_id = binding.borrow().id();
        binding.borrow_mut().begin_close();
        if let Err(error) = self.host.close_editor(id) {
            self.windows.insert(id, binding);
            return Err(error);
        }
        binding.borrow_mut().finish_close()?;
        self.window_owners.remove(&window_id);
        Ok(())
    }

    /// Closes the editor and destroys a native instance after state work has finished.
    ///
    /// An instance published to the engine is destroyed only once its endpoint came back from
    /// the audio side; until then this returns [`HostError::Busy`].
    pub fn destroy(&mut self, id: HostInstanceId) -> Result<(), HostError> {
        if self.state_operations.contains(&id) {
            return Err(HostError::Busy);
        }
        if let Some(retirement) = self.retirements.get_mut(&id)
            && !retirement.collect()
        {
            return Err(HostError::Busy);
        }
        self.close_editor(id)?;
        self.host.destroy(id)?;
        self.retirements.remove(&id);
        self.editor_contexts.remove(&id);
        self.parameter_flush_due.remove(&id);
        Ok(())
    }

    /// Drains queued control/editor events and reports any bounded-queue overflow once.
    ///
    /// When the 4,096-event queue discarded an oldest event, a final `QueueOverflow` event is
    /// appended for the affected instance and the overflow marker is cleared.
    pub fn take_events(&mut self) -> Vec<HostEvent> {
        let mut events = take(&mut self.events);
        if let Some(instance) = self.event_overflow.take() {
            events.push(HostEvent::QueueOverflow { instance });
        }
        events
    }

    fn push_event(&mut self, event: HostEvent) {
        if self.events.len() == 4096 {
            let dropped = self.events.remove(0);
            self.event_overflow = Some(match dropped {
                HostEvent::BeginEdit { instance, .. }
                | HostEvent::EndEdit { instance, .. }
                | HostEvent::ParameterChanged { instance, .. }
                | HostEvent::RestartRequested { instance, .. }
                | HostEvent::EditorClosed { instance }
                | HostEvent::QueueOverflow { instance } => instance,
            });
        }
        self.events.push(event);
    }

    fn pump(&mut self) {
        self.control_retirements
            .retain_mut(|retirement| !retirement());
        let mut retired = Vec::new();
        for (&id, retirement) in &mut self.retirements {
            if retirement.collect() {
                retired.push(id);
            }
        }
        for id in retired {
            match self.destroy(id) {
                Ok(()) | Err(HostError::UnknownInstance(_)) => {
                    self.retirements.remove(&id);
                }
                Err(HostError::Busy) => {}
                Err(error) => {
                    tracing::error!("{} endpoint teardown: {error}", B::LABEL);
                }
            }
        }
        if let Err(error) = self.host.pump() {
            tracing::error!("{} native loop: {error}", B::LABEL);
        }
        let mut native_events = Vec::new();
        if let Err(error) = self
            .native_ui
            .poll_events(|event| native_events.push(event))
        {
            tracing::error!("native editor event loop: {error}");
        }
        let mut closed = Vec::new();
        for event in native_events {
            let Some(id) = self.window_owners.get(&event.window()).copied() else {
                continue;
            };
            let Some(binding) = self.windows.get(&id) else {
                continue;
            };
            let editor_event = match binding.borrow_mut().handle_event(event) {
                Ok(event) => event,
                Err(error) => {
                    tracing::warn!("native editor event: {error}");
                    continue;
                }
            };
            match editor_event {
                NativeEditorEvent::ExternalResize(size) => {
                    if let Err(error) = self.host.resize_editor(id, size.width, size.height) {
                        tracing::debug!("{} editor size unchanged: {error}", B::LABEL);
                        if let Ok(accepted) = self.host.editor_size(id)
                            && accepted != size
                            && let Err(resize_error) = binding.borrow_mut().resize_window(accepted)
                        {
                            tracing::warn!(
                                "{} native window resize restore: {resize_error}",
                                B::LABEL
                            );
                        }
                    }
                }
                NativeEditorEvent::CloseRequested | NativeEditorEvent::Destroyed => {
                    if !closed.contains(&id) {
                        closed.push(id);
                    }
                }
                NativeEditorEvent::Ignored
                | NativeEditorEvent::ProgrammaticResizeAcknowledged
                | NativeEditorEvent::ScaleFactorChanged(_)
                | NativeEditorEvent::FocusChanged(_) => {}
            }
        }
        for id in closed {
            if let Err(error) = self.close_editor(id) {
                tracing::warn!("{} editor close: {error}", B::LABEL);
            }
            self.push_event(HostEvent::EditorClosed { instance: id });
        }
        if let Err(error) = self.native_ui.pump() {
            tracing::error!("native editor flush: {error}");
        }
        let now = Instant::now();
        for event in self.host.drain_events() {
            match &event {
                HostEvent::ParameterChanged { instance, .. } => {
                    self.parameter_flush_due
                        .insert(*instance, now + Duration::from_millis(50));
                }
                // The plugin closed its own editor, so the host window has to follow.
                HostEvent::EditorClosed { instance } => {
                    if let Err(error) = self.close_editor(*instance) {
                        tracing::warn!("{} editor close: {error}", B::LABEL);
                    }
                }
                HostEvent::BeginEdit { .. }
                | HostEvent::EndEdit { .. }
                | HostEvent::RestartRequested { .. }
                | HostEvent::QueueOverflow { .. } => {}
            }
            self.push_event(event);
        }
        let due: Vec<_> = self
            .parameter_flush_due
            .iter()
            .filter(|(id, deadline)| {
                **deadline <= now
                    && !self.state_operations.contains(id)
                    && !self.parameter_flush_active.contains(id)
            })
            .map(|(&id, _)| id)
            .collect();
        for id in due {
            self.parameter_flush_due.remove(&id);
            if self.host.has_pending_parameters(id).unwrap_or(false) {
                self.parameter_flush_active.insert(id);
                if let Err(error) = spawn_ui_local(async move {
                    if let Err(error) =
                        run_state_operation::<B>(id, StateOperation::FlushParameters).await
                    {
                        tracing::error!("{} idle parameter flush: {error}", B::LABEL);
                    }
                    drop(with_native_host::<B, _>(|owner| {
                        owner.parameter_flush_active.remove(&id);
                        Ok(())
                    }));
                }) {
                    self.parameter_flush_active.remove(&id);
                    tracing::error!("{} idle parameter scheduling: {error}", B::LABEL);
                }
            }
        }
    }
}

impl<B: NativeBackend> Drop for NativeHost<B> {
    fn drop(&mut self) {
        let windows = self.windows.keys().copied().collect::<Vec<_>>();
        for id in windows {
            drop(self.close_editor(id));
        }
    }
}

/// Reports whether the backend's thread-local native runtime has completed lazy initialization.
///
/// This is an acquire load paired with the release store performed after the runtime and its
/// periodic pump have been installed.
pub fn available<B: NativeBackend>() -> bool {
    B::runtime_ready().load(Ordering::Acquire)
}

enum StateOperation {
    Capture,
    Restore(PluginState),
    FlushParameters,
}

enum StateResult {
    Captured(PluginState),
    Restored,
    ParametersFlushed,
}

/// Captures fresh opaque state without holding an engine or project lock on the native UI thread.
pub async fn capture_state<B: NativeBackend>(
    instance: HostInstanceId,
) -> Result<PluginState, HostError> {
    match dispatch_state_operation::<B>(instance, StateOperation::Capture).await? {
        StateResult::Captured(state) => Ok(state),
        StateResult::Restored | StateResult::ParametersFlushed => Err(HostError::InvalidTransition),
    }
}

/// Prepares a production instance cooperatively while its caller waits off the UI owner.
pub async fn prepare_instance<B: NativeBackend>(
    descriptor: PluginDescriptor,
    config: ProcessingConfig,
    state: Option<PluginState>,
) -> Result<PreparedNativeInstance, HostError> {
    let dispatcher = NativeUiDispatcher::initialize()?;
    dispatcher
        .dispatch_async(move || async move {
            Ok(prepare_on_owner::<B>(descriptor, config, state).await)
        })
        .await?
}

/// Captures fresh state and prepares an independent duplicate with the source configuration.
/// The duplicate stays suspended until its caller publishes and resumes it. Dropping the
/// returned transfer schedules destruction on the native UI owner.
pub async fn duplicate_instance<B: NativeBackend>(
    instance: HostInstanceId,
) -> Result<PreparedNativeInstance, HostError> {
    prepare_copy::<B>(instance, |_| {}, false).await
}

/// Captures live state and prepares a suspended replacement for a realtime DSP configuration.
pub async fn prepare_reconfigured_instance<B: NativeBackend>(
    instance: HostInstanceId,
    sample_rate: u32,
    max_block_size: usize,
) -> Result<PreparedNativeInstance, HostError> {
    prepare_copy::<B>(
        instance,
        move |config| {
            config.sample_rate = f64::from(sample_rate);
            config.max_block_size = config.max_block_size.max(max_block_size);
            config.offline = false;
        },
        false,
    )
    .await
}

/// Captures live state and creates an independent offline endpoint on the native UI owner.
pub async fn prepare_offline_instance<B: NativeBackend>(
    instance: HostInstanceId,
    sample_rate: u32,
    max_block_size: usize,
    output_channels: usize,
) -> Result<PreparedNativeInstance, HostError> {
    prepare_copy::<B>(
        instance,
        move |config| {
            config.sample_rate = f64::from(sample_rate);
            config.max_block_size = max_block_size;
            config.main_output_channels = output_channels;
            if config.main_input_channels != 0 {
                config.main_input_channels = output_channels;
            }
            if config.sidechain_channels != 0 {
                config.sidechain_channels = output_channels;
            }
            config.offline = true;
        },
        true,
    )
    .await
}

async fn prepare_copy<B: NativeBackend>(
    instance: HostInstanceId,
    configure: impl FnOnce(&mut ProcessingConfig) + Send + 'static,
    start: bool,
) -> Result<PreparedNativeInstance, HostError> {
    let state = capture_state::<B>(instance).await?;
    let (descriptor, mut config) = call(move |owner: &mut NativeHost<B>| {
        Ok((
            owner.host.descriptor(instance)?.clone(),
            owner.host.processing_config(instance)?.clone(),
        ))
    })
    .await?;
    configure(&mut config);
    let prepared = prepare_instance::<B>(descriptor, config, Some(state)).await?;
    if start {
        let prepared_id = prepared.instance;
        call(move |owner: &mut NativeHost<B>| owner.host.resume(prepared_id)).await?;
    }
    Ok(prepared)
}

/// Restores opaque component/controller state through the native owner's state transaction.
pub async fn restore_state<B: NativeBackend>(
    instance: HostInstanceId,
    state: PluginState,
) -> Result<(), HostError> {
    match dispatch_state_operation::<B>(instance, StateOperation::Restore(state)).await? {
        StateResult::Restored => Ok(()),
        StateResult::Captured(_) | StateResult::ParametersFlushed => {
            Err(HostError::InvalidTransition)
        }
    }
}

/// Called by API/control workers, never the audio or native UI thread.
/// A bounded request queue rejects overload instead of silently dropping lifecycle commands.
pub async fn call<B: NativeBackend, T: Send + 'static>(
    action: impl FnOnce(&mut NativeHost<B>) -> Result<T, HostError> + Send + 'static,
) -> Result<T, HostError> {
    if NativeUiDispatcher::is_owner_thread() {
        return Err(HostError::WrongThread);
    }
    let dispatcher = NativeUiDispatcher::initialize()?;
    dispatcher
        .dispatch(move || Ok(with_native_host(action)))
        .await?
}

async fn dispatch_state_operation<B: NativeBackend>(
    instance: HostInstanceId,
    operation: StateOperation,
) -> Result<StateResult, HostError> {
    let dispatcher = NativeUiDispatcher::initialize()?;
    dispatcher
        .dispatch_async(
            move || async move { Ok(run_state_operation::<B>(instance, operation).await) },
        )
        .await?
}

async fn run_state_operation<B: NativeBackend>(
    instance: HostInstanceId,
    operation: StateOperation,
) -> Result<StateResult, HostError> {
    let was_running = with_native_host::<B, _>(|owner| {
        if !owner.state_operations.insert(instance) {
            return Err(HostError::Busy);
        }
        match owner.host.is_processing(instance) {
            Ok(running) => Ok(running),
            Err(error) => {
                owner.state_operations.remove(&instance);
                Err(error)
            }
        }
    })?;

    let result = loop {
        match with_native_host::<B, _>(|owner| owner.host.suspend(instance)) {
            Err(HostError::Busy) => yield_now().await,
            Err(error) => break Err(error),
            Ok(()) => {
                break with_native_host::<B, _>(|owner| match operation {
                    StateOperation::Capture => {
                        owner.host.save_state(instance).map(StateResult::Captured)
                    }
                    StateOperation::Restore(ref state) => owner
                        .host
                        .restore_state(instance, state)
                        .map(|()| StateResult::Restored),
                    StateOperation::FlushParameters => owner
                        .host
                        .flush_parameters(instance)
                        .map(|()| StateResult::ParametersFlushed),
                });
            }
        }
    };

    let result = if was_running {
        match with_native_host::<B, _>(|owner| owner.host.resume(instance)) {
            Ok(()) => result,
            Err(resume) => Err(HostError::StateResume {
                operation: result.err().map(Box::new),
                resume: Box::new(resume),
            }),
        }
    } else {
        result
    };
    drop(with_native_host::<B, _>(|owner| {
        owner.state_operations.remove(&instance);
        Ok(())
    }));
    result
}

async fn prepare_on_owner<B: NativeBackend>(
    descriptor: PluginDescriptor,
    config: ProcessingConfig,
    state: Option<PluginState>,
) -> Result<PreparedNativeInstance, HostError> {
    let (instance, mut job) = with_native_host::<B, _>(|owner| {
        config.validate()?;
        let instance = owner.host.create(&descriptor)?;
        match owner.host.begin_prepare(instance, &config) {
            Ok(job) => Ok((instance, job)),
            Err(operation) => Err(owner.cleanup_failed_creation(instance, operation)),
        }
    })?;
    let cleanup = |operation| {
        with_native_host::<B, _>(|owner| Ok(owner.cleanup_failed_creation(instance, operation)))
    };
    loop {
        match with_native_host::<B, _>(|owner| owner.host.advance_prepare(instance, &mut job)) {
            Ok(false) => yield_now().await,
            Ok(true) => break,
            Err(operation) => return Err(cleanup(operation)?),
        }
    }
    let mut state = state;
    if let Some(saved) = &state {
        let job =
            with_native_host::<B, _>(|owner| owner.host.begin_off_owner_restore(instance, saved));
        match job {
            Ok(Some(job)) => {
                let restored = match off_owner::<B>(job).await {
                    Ok(restored) => restored,
                    Err(operation) => return Err(cleanup(operation)?),
                };
                with_native_host::<B, _>(|owner| {
                    owner
                        .host
                        .finish_off_owner_restore(instance, restored)
                        .map_err(|operation| owner.cleanup_failed_creation(instance, operation))
                })?;
                state = None;
            }
            Ok(None) => {}
            Err(operation) => return Err(cleanup(operation)?),
        }
    }
    with_native_host::<B, _>(|owner| {
        owner
            .finish_prepared(instance, state.as_ref())
            .map_err(|operation| owner.cleanup_failed_creation(instance, operation))
    })
}

/// Runs `job` on a thread of its own and waits for it without holding the owner, which keeps
/// serving other work meanwhile.
async fn off_owner<B: NativeBackend>(job: B::RestoreJob) -> Result<B::Restored, HostError> {
    let (reply, restored) = oneshot::channel();
    Builder::new()
        .name("karbeat-plugin-restore".to_owned())
        .spawn(move || {
            drop(reply.send(B::run_off_owner_restore(job)));
            // The owner's executor only runs when the owner drains its queue; an empty task
            // makes it drain, which resumes the waiting preparation. A full queue drains soon
            // anyway.
            if NativeUiDispatcher::post(Box::new(|| {})).is_err() {
                tracing::debug!("{} restore finished without waking the owner", B::LABEL);
            }
        })
        .map_err(|error| {
            HostError::NativeDispatch(format!("could not start a restore thread: {error}"))
        })?;
    restored.await.map_err(|_| {
        HostError::NativeDispatch("the restore thread stopped without a result".into())
    })
}

fn with_native_host<B: NativeBackend, T>(
    action: impl FnOnce(&mut NativeHost<B>) -> Result<T, HostError>,
) -> Result<T, HostError> {
    B::with_runtime_slot(|slot| {
        let mut runtime = slot.try_borrow_mut().map_err(|_| HostError::WrongThread)?;
        if runtime.is_none() {
            let (native_ui, _) = SystemNativeUi::initialize()?;
            *runtime = Some(NativeHost::new(B::create_on_owner(), native_ui));
            install_ui_interval(Duration::from_millis(8), pump_runtime::<B>)?;
            B::runtime_ready().store(true, Ordering::Release);
        }
        action(runtime.as_mut().ok_or(HostError::WrongThread)?)
    })
}

fn pump_runtime<B: NativeBackend>() -> NativeUiControlFlow {
    B::with_runtime_slot(|slot| {
        let Ok(mut runtime) = slot.try_borrow_mut() else {
            return NativeUiControlFlow::Continue;
        };
        let Some(host) = runtime.as_mut() else {
            return NativeUiControlFlow::Break;
        };
        host.pump();
        NativeUiControlFlow::Continue
    })
}
