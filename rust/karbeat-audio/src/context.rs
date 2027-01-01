//! Centralized application context containing all shared state.
//!
//! This module replaces scattered lazy static globals with a single `KarbeatContext` struct
//! for improved testability and explicit dependencies.

use karbeat_utils::types::NormalizedF32;
use std::{
    mem::take,
    slice::from_ref,
    sync::{
        Arc, Once,
        atomic::{AtomicU64, Ordering},
    },
};

use hashbrown::HashMap;
use karat_audio::AudioStream;
use karbeat_host::{ExternalPluginInstanceHandle, HostClient, HostStateCapture};
use karbeat_plugins::{
    generator::sampler::SET_SOURCE_COMMAND,
    registry::{PluginFactory, PluginRegistry},
};
use parking_lot::{Mutex, RwLock};
use rtrb::{Consumer, Producer};
use serde_json::json;

use crate::{
    backend::{AudioDeviceConfig, AudioRuntimeSettings, AudioSettingsListenerSlot},
    builtin_plugin::prepare_builtin_plugin,
    commands::{AudioCommand, AudioFeedback, PreparedPluginTelemetry, retiring},
    event::{PluginTarget, TransportFeedback},
    message::TelemetryHub,
    midi::MidiInputManager,
    playback_sync::{HeardTransport, InputClock, OutputClock},
    plugin_catalog::PluginCatalog,
    plugin_controls::{HostedRequest, PluginControls},
    project_state::ProjectStateFeedback,
    recording::RecordingRegistry,
    render_state::{AudioAutomationLane, AudioGraphState, PluginBox, retiring_plugin},
};
use karbeat_core::{
    core::{
        history::{
            Edit, Edited, EngineSync, HistoryAction, HistoryManager, ModulationSync, PluginSync,
            actions::{ControlValue, ControlsMoved},
        },
        mitigation::{MitigationState, SessionSettings},
        project::{
            ApplicationState, AudioTrack, AutomationLane, Clip, EditOnly, GeneratorInstanceType,
            LoopRegion, MixerChannelParams, MixerChannelTarget, Pattern, PluginInstance,
            PunchRegion,
        },
    },
    shared::{AudioSourceId, AutomationId, ClipId, PatternId},
};
use karbeat_plugin_api::types::BusConfig;

/// Application-owned coordination point for project state, history, audio queues, and telemetry.
///
/// The API modules change `app_state` with [`DawContext::edit`] and its variants, which record the
/// undo step and send the audio thread's private render state what changed.
pub struct DawContext {
    /// Tells this context apart from others alive in the process, such as those of tests
    /// running in parallel; unique for the life of the process.
    pub instance_id: u64,

    /// Serialized project model used as the control-side source of truth. Change it through
    /// [`Self::edit`] and its variants, which record how to undo the change.
    pub app_state: EditOnly<ApplicationState>,
    /// Undo/redo history manager
    pub history: HistoryManager,
    /// Known plugin parameter values and the drags moving them.
    pub plugin_controls: PluginControls,

    /// Application-level settings such as auto save; never persisted in a project.
    pub session_settings: SessionSettings,

    /// Recovery and session-marker locations, available once the host configures mitigation.
    pub mitigation: Option<MitigationState>,

    /// Audio command queue producer (UI → Audio)
    pub command_sender: Arc<Mutex<Option<Producer<AudioCommand>>>>,

    /// Parameter feedback consumer (Audio → UI)
    pub feedback_consumer: Arc<Mutex<Option<rtrb::Consumer<AudioFeedback>>>>,
    /// Save replies intercepted by the control worker that owns the feedback consumer.
    pub project_state_feedback: Arc<Mutex<ProjectStateFeedback>>,

    /// The running device stream; it renders the engine and survives device changes.
    pub audio_stream: Option<AudioStream>,

    /// Playback position ring buffer consumer
    pub position_consumer: Arc<Mutex<Option<rtrb::Consumer<TransportFeedback>>>>,
    /// Device playback clock that delays position feedback until its audio is heard.
    pub output_clock: Arc<OutputClock>,
    /// Whether playback is heard, as the position relay last saw it.
    pub heard_transport: Arc<HeardTransport>,
    /// When device input was captured, for placing recordings on the timeline.
    pub input_clock: Arc<InputClock>,
    /// Takes being recorded and their file writers.
    pub recordings: Arc<Mutex<RecordingRegistry>>,
    /// Live MIDI inputs and their queue to the engine. Created here and never replaced.
    pub midi_input: Arc<MidiInputManager>,

    /// Plugin factory registry
    pub plugin_registry: PluginRegistry,

    /// External discovery descriptors and UI IDs, separate from first-party factories.
    pub external_plugin_failures: HashMap<PluginTarget, String>,

    pub hosted_targets: HashMap<PluginTarget, HostedTargetState>,

    /// Combined first-party and externally discovered plugin metadata.
    pub plugin_catalog: PluginCatalog,

    /// Format-independent control-side access to live hosted plug-in state.
    pub host_state_capture: Arc<dyn HostStateCapture>,

    /// Format-independent asynchronous external plugin control client.
    pub external_plugins: HostClient,

    /// The live, thread-safe audio configuration.
    /// The UI writes to this, and the background stream monitor reads from it.
    pub active_audio_config: Arc<RwLock<AudioDeviceConfig>>,

    /// Requested and active stream/DSP settings shared with the backend supervisor.
    pub audio_runtime_settings: Arc<RwLock<AudioRuntimeSettings>>,
    /// Told about every change the stream makes to them.
    pub audio_settings_listener: AudioSettingsListenerSlot,

    /// Telemetry consumers, shared with the FFI session so that reading telemetry never takes
    /// the core lock. Created here and never replaced; engines attach to it.
    pub telemetry: Arc<TelemetryHub>,
}

karbeat_utils::typestate! {
    /// Host-side state of one external plugin target.
    #[derive(Clone, Debug)]
    pub machine HostedTarget {
        shared: (),
        erased: #[derive(Clone, Debug)] HostedTargetState,
        states {
            /// A live instance backs the target.
            #[derive(Clone, Debug)]
            Active as ActiveHostedTarget { pub instance: ExternalPluginInstanceHandle }
            /// A lifecycle operation is replacing the instance.
            #[derive(Clone, Debug)]
            Transitioning as TransitioningHostedTarget {}
            /// The plugin could not be loaded.
            #[derive(Clone, Debug)]
            Failed as FailedHostedTarget { pub reason: String }
        }
        transitions {
            // An active target takes the instance that replaces its previous one.
            Active | Transitioning | Failed => Active: fn activate(
                shared,
                state,
                instance: ExternalPluginInstanceHandle,
            ) {
                Active { instance }
            }

            Active | Failed => Transitioning: fn begin_transition(shared, state) {
                Transitioning {}
            }

            Active | Transitioning => Failed: fn fail(shared, state, reason: String) {
                Failed { reason }
            }
        }
    }
}

impl HostedTargetState {
    /// State of a target whose plugin could not be loaded.
    pub fn failed(reason: String) -> Self {
        HostedTarget {
            shared: (),
            state: Failed { reason },
        }
        .into()
    }
}

#[derive(Clone)]
pub struct ControlHandles {
    pub command_sender: Arc<Mutex<Option<Producer<AudioCommand>>>>,
    pub feedback_consumer: Arc<Mutex<Option<Consumer<AudioFeedback>>>>,
    pub project_state_feedback: Arc<Mutex<ProjectStateFeedback>>,
    pub external_plugins: HostClient,
}

impl DawContext {
    /// Creates a context with a blank project, first-party registry, and disconnected audio queues.
    pub fn new() -> Self {
        Self::with_external_plugins(HostClient::unavailable())
    }

    /// Marks `target` as backed by `instance`, whatever state it was in or if it is new.
    pub fn activate_hosted_target(
        &mut self,
        target: PluginTarget,
        instance: ExternalPluginInstanceHandle,
    ) {
        let active = match self.hosted_targets.remove(&target) {
            // Every state can activate, so the machine comes back either way.
            Some(state) => match state.activate(instance) {
                Ok(next) | Err((next, _)) => next,
            },
            None => HostedTarget {
                shared: (),
                state: Active { instance },
            }
            .into(),
        };
        self.hosted_targets.insert(target, active);
    }

    /// Creates a context with an injected format-independent external plugin host.
    pub fn with_external_plugins(external_plugins: HostClient) -> Self {
        let plugin_registry = PluginRegistry::new_with_defaults();
        let plugin_catalog = PluginCatalog::new(&plugin_registry);
        let output_clock = Arc::new(OutputClock::new());
        static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(1);
        Self {
            instance_id: NEXT_INSTANCE.fetch_add(1, Ordering::Relaxed),
            app_state: EditOnly::default(),
            history: HistoryManager::new(),
            plugin_controls: PluginControls::default(),
            session_settings: SessionSettings::default(),
            mitigation: None,
            command_sender: Arc::new(Mutex::new(None)),
            feedback_consumer: Arc::new(Mutex::new(None)),
            project_state_feedback: Arc::new(Mutex::new(Default::default())),
            audio_stream: None,
            position_consumer: Arc::new(Mutex::new(None)),
            midi_input: Arc::new(MidiInputManager::new(Arc::clone(&output_clock))),
            output_clock,
            heard_transport: Arc::default(),
            input_clock: Arc::new(InputClock::new()),
            recordings: Arc::default(),
            plugin_registry,
            plugin_catalog,
            host_state_capture: Arc::new(external_plugins.clone()),
            external_plugins,
            external_plugin_failures: HashMap::new(),
            hosted_targets: HashMap::new(),
            active_audio_config: Arc::new(RwLock::new(AudioDeviceConfig::default())),
            audio_runtime_settings: Arc::new(RwLock::new(AudioRuntimeSettings::default())),
            audio_settings_listener: Arc::default(),
            telemetry: Arc::new(TelemetryHub::new()),
        }
    }

    /// Pushes one command into the bounded UI-to-audio queue.
    ///
    /// Returns an error when the stream is uninitialized or the queue has no free slot.
    pub fn send_audio_command(&mut self, command: AudioCommand) -> anyhow::Result<()> {
        if let Some(sender) = self.command_sender.lock().as_mut() {
            sender
                .push(command)
                .map_err(|_| anyhow::anyhow!("Audio command queue is full"))?;
        } else {
            return Err(anyhow::anyhow!("Audio stream is not initialized"));
        };

        Ok(())
    }

    pub fn control_handles(&self) -> ControlHandles {
        ControlHandles {
            command_sender: Arc::clone(&self.command_sender),
            feedback_consumer: Arc::clone(&self.feedback_consumer),
            project_state_feedback: Arc::clone(&self.project_state_feedback),
            external_plugins: self.external_plugins.clone(),
        }
    }

    /// Best-effort pushes a command sequence when an audio sender exists.
    ///
    /// Individual full-queue failures and an absent sender are intentionally ignored; this helper
    /// preserves the existing non-atomic chained-notification behavior.
    pub fn try_send_audio_command_chain(
        &mut self,
        commands: Vec<AudioCommand>,
    ) -> anyhow::Result<()> {
        if let Some(sender) = self.command_sender.lock().as_mut() {
            commands.into_iter().for_each(|command| {
                let _ = sender.push(command);
            });
        }

        Ok(())
    }

    /// Returns the first-party factory registered for `registry_id`.
    pub fn get_plugin_factory(&self, registry_id: u32) -> Option<PluginFactory> {
        let registry = &self.plugin_registry;
        let Some((plugin, _)) = registry.create_plugin_by_id(registry_id) else {
            return None;
        };

        Some(plugin)
    }

    /// Constructs and prepares a first-party plugin plus its preallocated telemetry channel.
    ///
    /// Preparation uses the requested DSP rate and block size and configures one stereo main bus
    /// in each direction before the value can be transferred to the audio thread.
    pub fn prepare_plugin_install(
        &self,
        factory: PluginFactory,
    ) -> (PluginBox, PreparedPluginTelemetry) {
        let config = self.audio_runtime_settings.read().requested_dsp;
        let mut plugin = factory();
        plugin.prepare(config.sample_rate as f32, config.block_size as usize);
        let bus = BusConfig {
            name: "Main".into(),
            channel_count: 2,
            is_optional: false,
        };
        plugin.set_io_layout(from_ref(&bus), from_ref(&bus));
        let telemetry = PreparedPluginTelemetry::new(plugin.as_ref());
        (retiring_plugin(plugin), telemetry)
    }

    // ======================================
    // Granular graph-state broadcast helpers
    // ======================================

    fn update_track_graph(
        &mut self,
    ) -> (
        HashMap<PatternId, Pattern>,
        HashMap<ClipId, Clip>,
        Box<[AudioTrack]>,
    ) {
        let app = &mut self.app_state;
        let mut tracks_vec: Box<[AudioTrack]> = app.tracks.values().cloned().collect();
        tracks_vec.sort_by_key(|t| t.id);

        // return the pattern pool and tracks
        let patterns = app
            .pattern_pool
            .iter()
            .map(|(id, pattern)| (id, pattern.clone()))
            .collect();
        let clips = app
            .clips_pool
            .iter()
            .map(|(id, clip)| (id, clip.clone()))
            .collect();
        (patterns, clips, tracks_vec)
    }

    /// Rebuilds and best-effort publishes tracks, clips, and patterns to the audio thread.
    pub fn broadcast_track_graph(&mut self) {
        let (patterns, clips, tracks) = self.update_track_graph();
        let (tracks_len, patterns_len) = (tracks.len(), patterns.len());
        let _ = self.send_audio_command(AudioCommand::UpdateTrackGraph {
            tracks: retiring(tracks),
            clips: retiring(clips),
            patterns: retiring(patterns),
        });
        tracing::debug!(
            "number of tracks: {}, number of patterns: {}",
            tracks_len,
            patterns_len
        );
    }

    /// Best-effort publishes the project's routing connections to the audio thread.
    ///
    /// Track graph updates do not carry routing, so call this after adding or removing
    /// tracks: a track without its route to the master is silent.
    pub fn broadcast_routing(&mut self) {
        let routing = self.app_state.mixer.routing.to_vec().into_boxed_slice();
        let _ = self.send_audio_command(AudioCommand::UpdateRouting {
            routing: retiring(routing),
        });
    }

    /// Best-effort publishes one audio source's current waveform to the audio thread.
    pub fn broadcast_audio_source(&mut self, id: AudioSourceId) {
        let Some(waveform) = self.app_state.asset_library.source_map.get(id).cloned() else {
            return;
        };
        let _ = self.send_audio_command(AudioCommand::UpdateAudioSource {
            id,
            waveform: retiring(waveform),
        });
    }

    /// Best-effort publishes the project's song loop region to the audio thread.
    pub fn broadcast_loop_region(&mut self) {
        let region = self
            .app_state
            .timeline
            .loop_region
            .map(LoopRegion::as_ticks);
        let _ = self.send_audio_command(AudioCommand::SetSongLoopRegion(region));
    }

    /// Best-effort publishes the project's punch region to the audio thread.
    pub fn broadcast_punch_region(&mut self) {
        let region = self
            .app_state
            .timeline
            .punch_region
            .map(PunchRegion::as_ticks);
        let _ = self.send_audio_command(AudioCommand::SetPunchRegion(region));
    }

    /// Builds a complete render graph snapshot and best-effort replaces audio-thread graph state.
    pub fn broadcast_full_graph(&mut self) {
        let graph = AudioGraphState::from(&*self.app_state);
        let _ = self.send_audio_command(AudioCommand::ReplaceFullGraph {
            graph: retiring(graph),
        });
    }

    /// Converts one project automation lane into its audio-only form and publishes it.
    pub fn broadcast_automation_lane(&mut self, id: AutomationId, lane: &AutomationLane) {
        let lane_audio_graph = AudioAutomationLane {
            points: lane.points.clone(),
            enabled: lane.enabled,
            default_value: lane.default_value,
        };
        let _ = self.send_audio_command(AudioCommand::UpdateAutomationLane {
            id,
            lane: retiring(lane_audio_graph),
        });
    }

    /// Records one reversible project action and clears redo state according to history rules.
    ///
    /// Recording history also marks the project modified, so undoable edits never need a separate
    /// [`Self::mark_project_modified`] call.
    pub fn push_history(&mut self, action: impl HistoryAction) {
        self.history.push(action);
        self.mark_project_modified();
    }

    /// Stores the value the user gave a control and records the step. The caller has sent the
    /// value to the engine, which needs it even when the project has it already: automation may
    /// have moved the control since.
    ///
    /// Values of one drag become one step.
    pub fn record_control(&mut self, label: &'static str, value: ControlValue) {
        let before = match value {
            ControlValue::Plugin {
                target, param_id, ..
            } => self
                .plugin_controls
                .value(target, param_id)
                .map(|value| ControlValue::Plugin {
                    target,
                    param_id,
                    value,
                }),
            _ => value.in_project(&self.app_state),
        };
        self.mark_project_modified();
        if before == Some(value) || value.store(self.app_state.unrecorded()).is_err() {
            return;
        }

        // The project keeps controls within their bounds.
        let after = value.in_project(&self.app_state).unwrap_or(value);
        let gesture = match value {
            ControlValue::Plugin {
                target,
                param_id,
                value,
            } => {
                self.plugin_controls.set_value(target, param_id, value);
                self.plugin_controls.moving(target, param_id)
            }
            _ => None,
        };
        let Some(before) = before.filter(|before| *before != after) else {
            return;
        };
        let step = ControlsMoved::new(label, gesture, before, after);
        if gesture.is_some() {
            self.history.push_joined(step);
        } else {
            self.history.push(step);
        }
    }

    /// Runs `edit` on the project as one undoable step named `label`, then sends the audio engine
    /// what changed.
    ///
    /// The step is recorded from what the edit changed, so there is nothing else to call. An edit
    /// that changes nothing records nothing, and one that fails leaves the project as it was.
    pub fn edit<T>(
        &mut self,
        label: &'static str,
        edit: impl FnOnce(&mut Edit<'_>) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let edited = self.app_state.unrecorded().edit(label, edit)?;
        self.commit(edited)
    }

    /// Like [`Self::edit`], for edits that cannot fail.
    pub fn edit_always<T>(
        &mut self,
        label: &'static str,
        edit: impl FnOnce(&mut Edit<'_>) -> T,
    ) -> T {
        let edited = self.app_state.unrecorded().edit_always(label, edit);
        self.record(edited, false)
    }

    /// Like [`Self::edit`], for edits that add built-in plugins.
    pub fn edit_with_registry<T>(
        &mut self,
        label: &'static str,
        edit: impl FnOnce(&mut Edit<'_>, &mut PluginRegistry) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let registry = &mut self.plugin_registry;
        let edited = self
            .app_state
            .unrecorded()
            .edit(label, |running| edit(running, registry))?;
        self.commit(edited)
    }

    /// Like [`Self::edit`], for edits repeated while dragging a control. Edits with the same
    /// `label` and `item` shortly after each other undo as one step.
    pub fn edit_dragged<T>(
        &mut self,
        label: &'static str,
        item: u64,
        edit: impl FnOnce(&mut Edit<'_>) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let edited = self
            .app_state
            .unrecorded()
            .edit_dragged(label, item, edit)?;
        self.commit(edited)
    }

    /// Like [`Self::edit`], for one of a series of edits made as each becomes ready, such as the
    /// plugins of a template. Those following each other undo as one step; `series` comes from
    /// [`HistoryManager::begin_series`].
    pub fn edit_in_series<T>(
        &mut self,
        label: &'static str,
        series: u64,
        edit: impl FnOnce(&mut Edit<'_>) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let mut edited = self
            .app_state
            .unrecorded()
            .edit_dragged(label, series, edit)?;
        self.ensure_engine_accepts(&mut edited)?;
        Ok(self.record(edited, true))
    }

    /// Runs several edits as one undoable step named `label`. When `edits` fails, the ones made
    /// before it failed are undone.
    pub fn edit_together<T>(
        &mut self,
        label: &'static str,
        edits: impl FnOnce(&mut Self) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        self.history.begin_group();
        let result = edits(self);
        if result.is_ok() {
            self.history.end_group(label);
            return result;
        }
        match self.history.abort_group(self.app_state.unrecorded()) {
            Ok(sync) => self.apply_engine_sync(sync),
            Err(error) => {
                tracing::error!("Could not undo the failed edit {label}: {error}");
                self.clear_history();
                self.broadcast_full_graph();
            }
        }
        result
    }

    fn commit<T>(&mut self, mut edited: Edited<T>) -> anyhow::Result<T> {
        self.ensure_engine_accepts(&mut edited)?;
        Ok(self.record(edited, false))
    }

    /// Undoes an edit whose plugin changes do not fit into the engine's command queue. Graphs are
    /// sent again with the next edit, but a lost plugin change would never be made up for.
    fn ensure_engine_accepts<T>(&mut self, edited: &mut Edited<T>) -> anyhow::Result<()> {
        let needed = edited.sync.plugin_commands();
        let accepted = needed == 0
            || self
                .command_sender
                .lock()
                .as_ref()
                .is_none_or(|sender| sender.slots() >= needed);
        if accepted {
            return Ok(());
        }
        if let Some(step) = &mut edited.step {
            // The engine never saw the edit, so it has nothing to take back.
            drop(step.undo(self.app_state.unrecorded())?);
        }
        anyhow::bail!("Audio command queue is full")
    }

    /// Adds the step to the history, as part of the previous one when `joined`.
    fn record<T>(&mut self, edited: Edited<T>, joined: bool) -> T {
        if let Some(step) = edited.step {
            if joined {
                self.history.push_joined(step);
            } else {
                self.history.push(step);
            }
            self.mark_project_modified();
            self.apply_engine_sync(edited.sync);
        }
        edited.value
    }

    /// Puts another project in place of this one. Its plugins and their history go with it.
    pub fn load_project(&mut self, project: ApplicationState) {
        *self.app_state.unrecorded() = project;
        self.plugin_controls.clear();
        self.clear_history();
    }

    /// Puts `project` in place of the current one, for edits that were prepared on a copy of it.
    /// They cannot be undone, so the history is cleared.
    pub fn replace_project(&mut self, project: ApplicationState) {
        let app = self.app_state.unrecorded();
        let session = take(&mut app.session);
        *app = project;
        app.session = session;
        self.mark_project_modified();
        self.clear_history();
    }

    /// Discards undo/redo history.
    ///
    /// Call after the project is replaced, and after any edit that removes project entities
    /// without recording history: history entries hold detached keys that such an edit would
    /// invalidate.
    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    /// Sends the engine updates an undo or redo reported. Plugin changes run first so the
    /// graph and routing published afterwards refer to processors that exist.
    pub fn apply_engine_sync(&mut self, sync: EngineSync) {
        for change in &sync.plugins {
            self.apply_plugin_sync(*change);
        }
        if sync.routing && !sync.full_graph {
            self.broadcast_routing();
        }
        if !sync.full_graph {
            for change in &sync.modulation {
                self.apply_modulation_sync(*change);
            }
            for id in &sync.lanes {
                if let Some(lane) = self.app_state.automation_pool.get(*id).cloned() {
                    self.broadcast_automation_lane(*id, &lane);
                }
            }
        }
        if !sync.full_graph {
            for id in &sync.sources {
                self.broadcast_audio_source(*id);
            }
        }
        if sync.full_graph {
            self.broadcast_full_graph();
        } else if sync.track_graph {
            self.broadcast_track_graph();
        }
        if sync.tempo {
            let bpm = self.app_state.transport.bpm;
            let _ = self.send_audio_command(AudioCommand::SetBPM(bpm));
        }
        if sync.loop_region {
            self.broadcast_loop_region();
        }
        if sync.punch_region {
            self.broadcast_punch_region();
        }
    }

    /// Sends the engine the fader, pan, and switches the project has for a channel.
    fn send_channel_values(&mut self, target: MixerChannelTarget) {
        let Some(channel) = self.app_state.get_mixer_channel_from_target(target) else {
            return;
        };
        let params = [
            MixerChannelParams::Volume(channel.volume.get_base()),
            MixerChannelParams::Pan(channel.pan.get_base()),
            MixerChannelParams::Mute(channel.mute),
            MixerChannelParams::Solo(channel.solo),
            MixerChannelParams::InvertedPhase(channel.inverted_phase),
        ];
        for param in params {
            let _ =
                self.send_audio_command(AudioCommand::SetMixerChannelParameter { target, param });
        }
    }

    fn apply_modulation_sync(&mut self, change: ModulationSync) {
        let app = &self.app_state;
        let command = match change {
            ModulationSync::AddSource(id) => app
                .modulation_sources
                .get(id)
                .cloned()
                .map(|source| AudioCommand::AddModulationSource { id, source }),
            ModulationSync::RemoveSource(id) => Some(AudioCommand::RemoveModulationSource(id)),
            ModulationSync::AddLink(id) => {
                app.modulation_links
                    .get(id)
                    .map(|link| AudioCommand::AddModulationLink {
                        id,
                        link: link.prop.clone(),
                    })
            }
            ModulationSync::RemoveLink(id) => Some(AudioCommand::RemoveModulationLink(id)),
            ModulationSync::RemoveLane(id) => Some(AudioCommand::RemoveAutomationLane { id }),
        };
        if let Some(command) = command {
            let _ = self.send_audio_command(command);
        }
    }

    fn apply_plugin_sync(&mut self, change: PluginSync) {
        let command = match change {
            PluginSync::InstallGenerator {
                generator_id,
                track_id,
            } => {
                let Some(GeneratorInstanceType::Plugin(instance)) = self
                    .app_state
                    .generator_pool
                    .get(generator_id)
                    .map(|generator| generator.instance_type.clone())
                else {
                    return;
                };
                let Some((plugin, telemetry)) = self.prepare_restored_plugin(&instance) else {
                    return;
                };
                // The new plugin has the values of its saved state, whatever the last one had.
                self.plugin_controls
                    .forget_values(PluginTarget::Generator(generator_id));
                AudioCommand::InstallGenerator {
                    generator_id,
                    track_id,
                    registry_id: instance.registry_id,
                    plugin,
                    telemetry: Some(telemetry),
                }
            }
            PluginSync::RemoveGenerator { generator_id } => {
                AudioCommand::RemoveGenerator { generator_id }
            }
            PluginSync::InstallEffect { target, effect_id } => {
                let Some((effect, position)) = self
                    .app_state
                    .get_mixer_channel_from_target(target.into())
                    .and_then(|channel| {
                        let position = channel.effects.position(effect_id)?;
                        Some((channel.effects.get(effect_id)?.clone(), position))
                    })
                else {
                    return;
                };
                let Some((plugin, telemetry)) = self.prepare_restored_plugin(&effect.instance)
                else {
                    return;
                };
                self.plugin_controls.forget_values(target.effect(effect_id));
                let _ = self.send_audio_command(AudioCommand::InstallEffect {
                    target,
                    effect_id,
                    registry_id: effect.instance.registry_id,
                    plugin,
                    telemetry: Some(telemetry),
                });
                if effect.instance.bypass {
                    let _ = self.send_audio_command(AudioCommand::SetEffectBypass {
                        target,
                        effect_id,
                        bypass: true,
                    });
                }
                let mix = effect.instance.mix();
                if mix.get() < NormalizedF32::MAX {
                    let _ = self.send_audio_command(AudioCommand::SetEffectMix {
                        target,
                        effect_id,
                        mix,
                    });
                }
                AudioCommand::MoveEffect {
                    target,
                    effect_id,
                    new_position: position,
                }
            }
            PluginSync::RemoveEffect { target, effect_id } => {
                AudioCommand::RemoveEffect { target, effect_id }
            }
            PluginSync::MoveEffect {
                target,
                effect_id,
                position,
            } => AudioCommand::MoveEffect {
                target,
                effect_id,
                new_position: position,
            },
            PluginSync::SetEffectBypass {
                target,
                effect_id,
                bypass,
            } => AudioCommand::SetEffectBypass {
                target,
                effect_id,
                bypass,
            },
            PluginSync::SetEffectMix { target, effect_id } => {
                let Some(mix) = self
                    .app_state
                    .get_mixer_channel_from_target(target.into())
                    .and_then(|channel| channel.effects.get(effect_id))
                    .map(|effect| effect.instance.mix())
                else {
                    return;
                };
                AudioCommand::SetEffectMix {
                    target,
                    effect_id,
                    mix,
                }
            }
            PluginSync::SetChannelValues(target) => {
                self.send_channel_values(target.into());
                return;
            }
            PluginSync::SetGroupSwitches(track_id) => AudioCommand::SetTrackGroupSwitches {
                track_id,
                switches: self.app_state.group_switches_of(track_id),
            },
            PluginSync::SetControl(ControlValue::Channel { target, param }) => {
                AudioCommand::SetMixerChannelParameter { target, param }
            }
            PluginSync::SetControl(ControlValue::EffectMix {
                target,
                effect_id,
                mix,
            }) => AudioCommand::SetEffectMix {
                target,
                effect_id,
                mix,
            },
            PluginSync::SetControl(ControlValue::Plugin {
                target,
                param_id,
                value,
            }) => {
                self.plugin_controls.set_value(target, param_id, value);
                if self.hosted_targets.contains_key(&target) {
                    // Its editor and its processor both have to follow.
                    let request = HostedRequest::SetParameter(target, param_id, value);
                    self.plugin_controls.hosted.requests.push(request);
                    return;
                }
                AudioCommand::SetParameter {
                    target,
                    param_id,
                    value,
                }
            }
            PluginSync::RestoreHostedState(target) => {
                let state = self
                    .app_state
                    .unrecorded()
                    .plugin_instance_mut(target)
                    .and_then(|plugin| plugin.external.as_ref()?.state.clone());
                if let Some(state) = state {
                    // The parameters come with the state; those set after it follow.
                    self.plugin_controls.forget_values(target);
                    let request = HostedRequest::RestoreState(target, state);
                    self.plugin_controls.hosted.requests.push(request);
                }
                return;
            }
            PluginSync::SetSamplerSource {
                generator_id,
                source,
            } => AudioCommand::ExecutePluginCommand {
                target: PluginTarget::Generator(generator_id),
                command: SET_SOURCE_COMMAND.to_owned(),
                payload: json!({ "source": source.map(AudioSourceId::to_u64) }),
                request_id: 0,
            },
            PluginSync::AddBus(bus_id) => {
                let Some(name) = self
                    .app_state
                    .mixer
                    .buses
                    .get(bus_id)
                    .map(|bus| bus.name.clone())
                else {
                    return;
                };
                AudioCommand::AddBus { bus_id, name }
            }
            PluginSync::RemoveBus(bus_id) => AudioCommand::RemoveBus { bus_id },
        };
        let _ = self.send_audio_command(command);
    }

    /// Builds a first-party processor from a restored project instance at the requested DSP
    /// configuration. Returns `None` when the plugin is no longer registered.
    fn prepare_restored_plugin(
        &self,
        instance: &PluginInstance,
    ) -> Option<(PluginBox, PreparedPluginTelemetry)> {
        let Some(factory) = self.get_plugin_factory(instance.registry_id) else {
            tracing::warn!(
                "Cannot restore plugin {}: registry id {} is not available",
                instance.name,
                instance.registry_id
            );
            return None;
        };
        let dsp = self.audio_runtime_settings.read().requested_dsp;
        Some(prepare_builtin_plugin(
            factory,
            instance,
            &self.app_state.asset_library,
            dsp.sample_rate,
            usize::try_from(dsp.block_size).unwrap_or(usize::MAX),
        ))
    }

    /// Marks the project as having unsaved changes.
    ///
    /// Call this after a mutation succeeds when the change would appear in the saved project,
    /// either directly in `app_state` or in live engine values that saving syncs back into it
    /// (mixer and plugin parameters). Transport, preview, telemetry, clipboard-copy, device and
    /// query operations must not call it. APIs that record history are already covered by
    /// [`Self::push_history`].
    ///
    /// Edits made in an external plugin's own editor arrive as events of the plugin host and are
    /// recorded like any other.
    pub fn mark_project_modified(&mut self) {
        self.app_state.unrecorded().session.mark_modified();
    }

    /// Extracts the position consumer. This should only be called once when starting the UI stream.
    pub fn take_position_consumer(&self) -> Option<Consumer<TransportFeedback>> {
        self.position_consumer.lock().take()
    }

    /// Extracts the feedback consumer.
    pub fn take_feedback_consumer(&self) -> Option<Consumer<AudioFeedback>> {
        self.feedback_consumer.lock().take()
    }
}

/// Process-wide guard ensuring logger initialization is attempted at most once.
pub static INIT_LOGGER: Once = Once::new();
