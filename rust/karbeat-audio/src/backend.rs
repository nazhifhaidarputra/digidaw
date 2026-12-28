//! Connects the engine with the audio device.
//!
//! [`karat_audio`] owns the device: it opens it, resamples, recovers from failures, and falls
//! back to another one. This module describes what the user asked for in its terms, renders the
//! engine for it, and keeps [`AudioRuntimeSettings`] up to date with what it reports.

use std::{
    mem::replace,
    sync::{
        Arc, OnceLock,
        mpsc::{SyncSender, sync_channel},
    },
    time::{Duration, Instant},
};

use anyhow::Result;
use karat_audio::{
    AudioError, AudioProcessor, AudioStream, BlockTime, Channels, DeviceChoice, InputBlock,
    InputConfig, SampleRate, StreamConfig, StreamFormat, StreamInfo, StreamState,
    devices::{self, DeviceInfo},
    stream::{ActiveDevice, StreamStats},
};
use karbeat_host::retire::{RetirementService, mark_realtime_thread, report_leaks};
use karbeat_utils::typestate::InvalidState;
use parking_lot::{Mutex, RwLock};
use rtrb::{Consumer, Producer, RingBuffer};
use serde::{Deserialize, Serialize};

use crate::{
    commands::{AudioCommand, AudioFeedback, TelemetryRegistration},
    context::DawContext,
    dsp_engine::auto_worker_count,
    engine::{AudioEngine, AudioEngineTelemetry, record_dsp_load},
    event::TransportFeedback,
};

const OUTPUT_CHANNELS: u16 = 2;
/// Frames per device callback asked for when the user has no preference.
const DEVICE_BUFFER_FRAMES: u32 = 1_024;
/// How long engine teardown waits for everything the engine owned to be destroyed.
const TEARDOWN_DRAIN_TIMEOUT: Duration = Duration::from_secs(5);

/// Health counters of the application's stream.
static STREAM_STATS: OnceLock<Mutex<Arc<StreamStats>>> = OnceLock::new();

fn stream_stats() -> &'static Mutex<Arc<StreamStats>> {
    STREAM_STATS.get_or_init(Mutex::default)
}

/// Returns the cumulative number of device output samples replaced with silence after underruns.
pub fn output_underrun_samples() -> u64 {
    stream_stats().lock().underrun_samples()
}

// ▱▱▱▱▱ Settings ▱▱▱▱▱

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// Legacy user-selected device configuration, with absent values requesting backend defaults.
pub struct AudioDeviceConfig {
    /// The string name of the CPAL host (e.g., "ASIO", "WASAPI", "CoreAudio")
    pub host_name: Option<String>,
    /// The specific device name chosen by the user
    pub device_name: Option<String>,
    /// Backend-stable device identifier, when the selected backend exposes one.
    pub device_id: Option<String>,
    /// The user's desired sample rate (e.g., 44100, 48000, 96000)
    pub sample_rate: Option<u32>,
    /// The desired block/buffer size (e.g., 256, 512, 1024)
    pub buffer_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
/// Output device metadata exposed to the settings UI.
pub struct AudioDeviceInfo {
    /// Backend-specific stable identifier used to reopen the device.
    pub id: String,
    /// Human-readable device name reported by CPAL.
    pub name: String,
    /// Whether this is the selected host's current default output device.
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
/// Policy used to select the CPAL host.
pub enum OutputHostSelection {
    /// Follow the platform's default host.
    SystemDefault,
    /// Request the host with the contained CPAL name.
    Named(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
/// Policy used to select an output device within a host.
pub enum OutputDeviceSelection {
    /// Follow the host's default output device.
    SystemDefault,
    /// Request a particular device, retaining its name for display and fallback matching.
    Specific {
        /// Backend-specific device identifier.
        id: String,
        /// Human-readable device name captured when selected.
        name: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
/// Persisted output endpoint selection requested by the user.
pub struct RequestedOutputConfig {
    /// Host selection policy.
    pub host: OutputHostSelection,
    /// Device selection policy within the resolved host.
    pub device: OutputDeviceSelection,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
/// DSP timing requested for the engine independently of device-native timing.
pub struct RequestedDspConfig {
    /// Engine sample rate in frames per second.
    pub sample_rate: u32,
    /// Number of frames rendered per engine block.
    pub block_size: u32,
    /// Threads that render the graph, the DSP thread included; `None` picks one per core but
    /// one, and 1 renders serially.
    #[serde(default)]
    pub dsp_workers: Option<usize>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
/// Device input the engine captures for level −1 of the graph.
pub struct RequestedInputConfig {
    /// Whether an input stream is opened at all; off by default, so the app does not ask for
    /// the microphone until something listens.
    pub enabled: bool,
    /// Backend-specific device identifier; `None` follows the system default input.
    pub device_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
/// Current lifecycle state of the physical output stream.
pub enum DeviceStreamStatus {
    /// Initial device resolution or stream construction is in progress.
    Starting,
    /// The stream is active and consuming rendered frames.
    Running,
    /// A recoverable failure triggered delayed stream recreation.
    Retrying {
        /// Diagnostic reason for the current retry cycle.
        reason: String,
    },
    /// No usable stream could currently be established.
    Unavailable {
        /// Diagnostic reason the endpoint is unavailable.
        reason: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
/// Concrete configuration negotiated for the active stream.
pub struct ActualDeviceStreamConfig {
    /// Name of the audio host backing the stream.
    pub host_name: String,
    /// Backend-specific identifier of the opened device.
    pub device_id: String,
    /// Display name of the opened device.
    pub device_name: String,
    /// Device stream sample rate in frames per second.
    pub sample_rate: u32,
    /// Callback buffer size in frames.
    pub callback_buffer_size: u32,
    /// Number of interleaved output channels.
    pub channels: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
/// Configuration of the open input stream.
pub struct ActualInputStreamConfig {
    /// Backend-specific identifier of the opened device.
    pub device_id: String,
    /// Display name of the opened device.
    pub device_name: String,
    /// Device stream sample rate in frames per second.
    pub sample_rate: u32,
    /// Number of interleaved input channels.
    pub channels: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
/// Shared requested and observed state for the engine's output runtime.
pub struct AudioRuntimeSettings {
    /// User-selected host and device policy.
    pub requested_output: RequestedOutputConfig,
    /// Sample rate and block size at which the engine should render.
    pub requested_dsp: RequestedDspConfig,
    /// Device input captured alongside the output.
    #[serde(default)]
    pub requested_input: RequestedInputConfig,
    /// Negotiated device configuration while a stream is active.
    pub actual_stream: Option<ActualDeviceStreamConfig>,
    /// The open input stream, while one runs.
    #[serde(default)]
    pub actual_input: Option<ActualInputStreamConfig>,
    /// Why another device plays than the requested one, while that is so.
    #[serde(default)]
    pub output_fallback: Option<String>,
    /// Current stream startup or recovery state.
    pub stream_status: DeviceStreamStatus,
}

karbeat_utils::typestate! {
    /// Output stream lifecycle; [`DeviceStreamStatus`] is its stored snapshot.
    machine OutputStream {
        shared: (),
        erased: AnyOutputStream,
        states {
            Starting as StartingStream {}
            Running as RunningStream {}
            Retrying as RetryingStream { reason: String }
            Unavailable as UnavailableStream { reason: String }
        }
        transitions {
            // The stream is rebuilt after every outcome and settings changes can
            // arrive at any time, so each state is reachable from all of them.
            Starting | Running | Retrying | Unavailable => Starting: fn restart(shared, state) {
                Starting {}
            }

            Starting | Running | Retrying | Unavailable => Running: fn started(shared, state) {
                Running {}
            }

            Starting | Running | Retrying | Unavailable => Retrying: fn retry(
                shared,
                state,
                reason: String,
            ) {
                Retrying { reason }
            }

            Starting | Running | Retrying | Unavailable => Unavailable: fn unavailable(
                shared,
                state,
                reason: String,
            ) {
                Unavailable { reason }
            }
        }
    }
}

impl From<DeviceStreamStatus> for AnyOutputStream {
    fn from(status: DeviceStreamStatus) -> Self {
        let shared = ();
        match status {
            DeviceStreamStatus::Starting => OutputStream {
                shared,
                state: Starting {},
            }
            .into(),
            DeviceStreamStatus::Running => OutputStream {
                shared,
                state: Running {},
            }
            .into(),
            DeviceStreamStatus::Retrying { reason } => OutputStream {
                shared,
                state: Retrying { reason },
            }
            .into(),
            DeviceStreamStatus::Unavailable { reason } => OutputStream {
                shared,
                state: Unavailable { reason },
            }
            .into(),
        }
    }
}

impl From<AnyOutputStream> for DeviceStreamStatus {
    fn from(stream: AnyOutputStream) -> Self {
        match stream {
            AnyOutputStream::Starting(_) => Self::Starting,
            AnyOutputStream::Running(_) => Self::Running,
            AnyOutputStream::Retrying(stream) => Self::Retrying {
                reason: stream.state.reason,
            },
            AnyOutputStream::Unavailable(stream) => Self::Unavailable {
                reason: stream.state.reason,
            },
        }
    }
}

impl AudioRuntimeSettings {
    /// Runs a stream lifecycle transition on the stored status.
    fn advance_stream(
        &mut self,
        transition: impl FnOnce(
            AnyOutputStream,
        ) -> Result<AnyOutputStream, (AnyOutputStream, InvalidState)>,
    ) {
        let current = replace(&mut self.stream_status, DeviceStreamStatus::Starting);
        self.stream_status = match transition(current.into()) {
            Ok(next) => next.into(),
            Err((unchanged, invalid)) => {
                tracing::warn!("Output stream status: {invalid}");
                unchanged.into()
            }
        };
    }

    /// Records that the stream is being built or rebuilt.
    pub fn stream_restarting(&mut self) {
        self.advance_stream(AnyOutputStream::restart);
    }

    /// Records that the stream is consuming rendered frames.
    pub fn stream_started(&mut self) {
        self.advance_stream(AnyOutputStream::started);
    }

    /// Records a recoverable failure that triggers delayed stream recreation.
    pub fn stream_retrying(&mut self, reason: String) {
        self.advance_stream(|stream| stream.retry(reason));
    }

    /// Records that no usable stream could be established.
    pub fn stream_unavailable(&mut self, reason: String) {
        self.advance_stream(|stream| stream.unavailable(reason));
    }
}

impl Default for AudioRuntimeSettings {
    fn default() -> Self {
        Self {
            requested_output: RequestedOutputConfig {
                host: OutputHostSelection::SystemDefault,
                device: OutputDeviceSelection::SystemDefault,
            },
            requested_dsp: RequestedDspConfig {
                sample_rate: 48_000,
                block_size: 1_024,
                dsp_workers: None,
            },
            requested_input: RequestedInputConfig::default(),
            actual_stream: None,
            actual_input: None,
            output_fallback: None,
            stream_status: DeviceStreamStatus::Starting,
        }
    }
}

impl Default for AudioDeviceConfig {
    fn default() -> Self {
        Self {
            host_name: None,
            device_name: None,
            device_id: None,
            sample_rate: None,
            buffer_size: None, // Falls back to 1024
        }
    }
}
// ▱▱▱▱▱ Devices ▱▱▱▱▱

impl From<DeviceInfo> for AudioDeviceInfo {
    fn from(device: DeviceInfo) -> Self {
        Self {
            id: device.id,
            name: device.name,
            is_default: device.is_default,
        }
    }
}

/// Returns a list of available host names on the current OS
pub fn get_available_hosts() -> Vec<String> {
    devices::hosts()
}

/// Name of the host used when none is chosen.
pub fn default_host_name() -> String {
    devices::default_host()
}

/// Returns the available output devices for a specific host
pub fn get_output_devices(host_name: Option<&str>) -> Result<Vec<AudioDeviceInfo>> {
    let devices = devices::outputs(host_name)?;

    Ok(devices.into_iter().map(Into::into).collect())
}

/// Lists the input devices of a named host, or of the system default host.
pub fn get_input_devices(host_name: Option<&str>) -> Result<Vec<AudioDeviceInfo>> {
    let devices = devices::inputs(host_name)?;

    Ok(devices.into_iter().map(Into::into).collect())
}

/// Returns the supported sample rates for a specific device on a specific host
pub fn get_device_sample_rates(host_name: String, device_id: String) -> Result<Vec<u32>> {
    Ok(devices::output_sample_rates(Some(&host_name), &device_id)?)
}

// ▱▱▱▱▱ The stream ▱▱▱▱▱

/// What the audio stream should do for the user's settings.
fn stream_config(device: &AudioDeviceConfig, runtime: &AudioRuntimeSettings) -> StreamConfig {
    let wanted = DeviceChoice {
        host: device.host_name.clone(),
        device: device.device_id.clone(),
    };
    let system_default = DeviceChoice::system_default();
    let outputs = if wanted == system_default {
        vec![system_default]
    } else {
        vec![wanted, system_default]
    };

    StreamConfig {
        outputs,
        channels: Channels::Exact(OUTPUT_CHANNELS),
        device_buffer: Some(device.buffer_size.unwrap_or(DEVICE_BUFFER_FRAMES)),
        input: runtime.requested_input.enabled.then(|| InputConfig {
            // Without a host, the input opens on the output's.
            devices: vec![DeviceChoice {
                host: None,
                device: runtime.requested_input.device_id.clone(),
            }],
            channels: Channels::Device,
        }),
        sample_rate: SampleRate::Fixed(runtime.requested_dsp.sample_rate),
        block_frames: runtime.requested_dsp.block_size as usize,
        ..StreamConfig::default()
    }
}

/// Moves the running stream to the current settings. Nothing happens when they are what it
/// already runs with. Call without holding the settings locks.
pub fn apply_stream_settings(ctx: &DawContext) {
    let device = ctx.active_audio_config.read().clone();
    let config = stream_config(&device, &ctx.audio_runtime_settings.read());
    let Some(stream) = &ctx.audio_stream else {
        return;
    };
    if stream.config() == config {
        return;
    }

    // Before the change: the stream reports its own progress from then on.
    ctx.audio_runtime_settings.write().stream_restarting();
    if let Err(error) = stream.configure(|current| *current = config) {
        tracing::error!("Cannot change the audio stream: {error}");
        ctx.audio_runtime_settings
            .write()
            .stream_unavailable(error.to_string());
    }
}

/// Tries the requested output device again after another one took its place.
pub fn retry_output_device(ctx: &DawContext) -> Result<()> {
    if let Some(stream) = &ctx.audio_stream {
        stream.retry_devices()?;
    }

    Ok(())
}

/// Starts the engine on its own thread and the device stream that plays it.
///
/// Returns before a device is open. Without any device the engine still runs its thread, and
/// the stream plays as soon as one appears.
pub fn start_audio_stream(
    ctx: &mut DawContext,
    command_consumer: Consumer<AudioCommand>,
    device_config: AudioDeviceConfig,
) -> Result<()> {
    *ctx.active_audio_config.write() = device_config.clone();
    let config = {
        let mut runtime = ctx.audio_runtime_settings.write();
        runtime.requested_output = requested_output(&device_config);
        runtime.stream_restarting();
        stream_config(&device_config, &runtime)
    };
    note_audio_config(ctx, &config);

    let engine = engine_factory(ctx, command_consumer);
    let listener = settings_listener(
        Arc::clone(&ctx.audio_runtime_settings),
        Arc::clone(&ctx.audio_settings_listener),
    );
    let stream = AudioStream::builder()
        .config(config)
        .clocks(Arc::clone(&ctx.output_clock), Arc::clone(&ctx.input_clock))
        .on_state(listener)
        .start(engine)?;

    *stream_stats().lock() = Arc::clone(stream.stats());
    ctx.audio_stream = Some(stream);

    tracing::info!("Started the audio engine and its device stream");
    Ok(())
}

fn requested_output(device: &AudioDeviceConfig) -> RequestedOutputConfig {
    RequestedOutputConfig {
        host: device
            .host_name
            .clone()
            .map_or(OutputHostSelection::SystemDefault, |name| {
                OutputHostSelection::Named(name)
            }),
        device: device
            .device_id
            .clone()
            .map_or(OutputDeviceSelection::SystemDefault, |id| {
                OutputDeviceSelection::Specific {
                    name: device.device_name.clone().unwrap_or_else(|| id.clone()),
                    id,
                }
            }),
    }
}

/// Notes in the project's settings what the engine starts with.
fn note_audio_config(ctx: &mut DawContext, config: &StreamConfig) {
    let dsp = ctx.audio_runtime_settings.read().requested_dsp;
    let device = config
        .outputs
        .iter()
        .find_map(|choice| devices::find_output(choice).ok());
    let state = ctx.app_state.unrecorded();
    let audio_config = &mut state.audio_config;

    audio_config.sample_rate = dsp.sample_rate;
    audio_config.buffer_size = dsp.block_size;
    audio_config.selected_output_device = device.map_or_else(|| "Unknown".into(), |found| found.id);
}

/// Connects a new engine with the context, and returns what builds it on the audio thread.
fn engine_factory(
    ctx: &mut DawContext,
    commands: Consumer<AudioCommand>,
) -> impl FnOnce() -> EngineProcessor + Send + 'static {
    let (positions, position_consumer) = RingBuffer::<TransportFeedback>::new(100);
    ctx.position_consumer = Arc::new(Mutex::new(Some(position_consumer)));

    let (feedback, feedback_consumer) = RingBuffer::<AudioFeedback>::new(512);
    ctx.feedback_consumer = Arc::new(Mutex::new(Some(feedback_consumer)));

    let (telemetry, telemetry_consumers) = AudioEngineTelemetry::new();
    let (registrations, registration_receiver) = sync_channel::<TelemetryRegistration>(64);
    ctx.telemetry
        .attach(telemetry_consumers, registration_receiver);

    let midi = ctx.midi_input.take_receiver();
    let tempo = ctx.app_state.transport.bpm;
    let settings = Arc::clone(&ctx.audio_runtime_settings);

    move || {
        let parts = EngineParts {
            commands,
            positions,
            feedback,
            telemetry,
            registrations,
        };
        let mut engine = parts.build(settings.read().requested_dsp, tempo);
        if let Some(receiver) = midi {
            engine.attach_midi(receiver);
        }
        // Leaks on this thread are counted without logging.
        mark_realtime_thread();

        EngineProcessor {
            engine: Some(engine),
            settings,
        }
    }
}

/// The engine's ends of its queues.
struct EngineParts {
    commands: Consumer<AudioCommand>,
    positions: Producer<TransportFeedback>,
    feedback: Producer<AudioFeedback>,
    telemetry: AudioEngineTelemetry,
    registrations: SyncSender<TelemetryRegistration>,
}

impl EngineParts {
    fn build(self, dsp: RequestedDspConfig, tempo: f32) -> AudioEngine {
        AudioEngine::new(
            self.commands,
            self.positions,
            self.feedback,
            dsp.sample_rate,
            OUTPUT_CHANNELS,
            tempo,
            dsp.block_size as usize,
            self.telemetry,
            self.registrations,
        )
    }
}

/// Renders the engine for the audio stream, on the DSP thread.
struct EngineProcessor {
    /// Empty only while the processor is dropped.
    engine: Option<AudioEngine>,
    settings: Arc<RwLock<AudioRuntimeSettings>>,
}

impl AudioProcessor for EngineProcessor {
    fn prepare(&mut self, format: &StreamFormat) {
        let Some(engine) = &mut self.engine else {
            return;
        };
        let workers = self.settings.read().requested_dsp.dsp_workers;

        engine.process_command(AudioCommand::UpdateAudioConfig {
            sample_rate: Some(format.sample_rate),
            buffer_size: Some(format.block_frames),
        });
        engine.set_dsp_workers(workers.unwrap_or_else(auto_worker_count));
        engine.prepare_input(format.input_channels, format.block_frames);
    }

    fn process(&mut self, input: InputBlock<'_>, output: &mut [f32], time: BlockTime) {
        let Some(engine) = &mut self.engine else {
            return;
        };
        // The output clock maps heard audio to the stream's frames, and the playhead reads them
        // as the engine's.
        debug_assert_eq!(engine.rendered_frames(), time.frame);

        let started = Instant::now();
        engine.set_input(input);
        engine.process(output);
        if !time.prefill {
            let frames = output.len() / time.channels.max(1);
            record_dsp_load(started.elapsed().as_secs_f32(), frames, time.sample_rate);
        }
    }
}

impl Drop for EngineProcessor {
    fn drop(&mut self) {
        // Dropping the engine on its own thread retires everything it owns; the teardown
        // barrier then waits until all of it is destroyed and reports any leak once.
        self.engine = None;
        if !RetirementService::global().drain_all(TEARDOWN_DRAIN_TIMEOUT) {
            tracing::warn!("Engine teardown left values waiting for retirement");
        }
        report_leaks();
        tracing::info!("DSP thread shut down; AudioEngine dropped on DSP thread.");
    }
}

// ▱▱▱▱▱ Reporting ▱▱▱▱▱

/// Keeps the runtime settings up to date with what the stream does.
fn settings_listener(
    settings: Arc<RwLock<AudioRuntimeSettings>>,
    listener: AudioSettingsListenerSlot,
) -> impl FnMut(&StreamInfo) + Send + 'static {
    move |info| {
        let mut slot = listener.lock();
        let current = {
            let mut settings = settings.write();
            settings.follow_stream(info);
            settings.clone()
        };
        slot.take_if(|listener| !listener(current));
    }
}

/// Called with the runtime settings whenever the stream changes them. Returns whether it wants
/// to hear about the next change.
pub type AudioSettingsListener = Box<dyn FnMut(AudioRuntimeSettings) -> bool + Send>;

/// Holds the listener that shows the stream's state, if there is one.
pub type AudioSettingsListenerSlot = Arc<Mutex<Option<AudioSettingsListener>>>;

/// Reports the runtime settings now, and after every change of the stream. A new listener
/// replaces the old one.
pub fn watch_runtime_settings(ctx: &DawContext, mut listener: AudioSettingsListener) {
    // Held throughout, so that no change is missed or overtaken.
    let mut slot = ctx.audio_settings_listener.lock();
    let settings = ctx.audio_runtime_settings.read().clone();
    *slot = listener(settings).then_some(listener);
}

impl AudioRuntimeSettings {
    fn follow_stream(&mut self, info: &StreamInfo) {
        match &info.state {
            StreamState::Starting => self.stream_restarting(),
            StreamState::Running => {
                self.actual_stream = info.output.as_ref().map(Into::into);
                self.actual_input = info.input.as_ref().map(Into::into);
                self.output_fallback = info
                    .fallback
                    .as_ref()
                    .map(|fallback| fallback.reason.to_string());
                self.stream_started();
            }
            StreamState::Retrying { reason } => self.stream_retrying(reason.to_string()),
            StreamState::Stopped => self.stream_unavailable(AudioError::Stopped.to_string()),
        }
    }
}

impl From<&ActiveDevice> for ActualDeviceStreamConfig {
    fn from(device: &ActiveDevice) -> Self {
        Self {
            host_name: device.host.clone(),
            device_id: device.id.clone(),
            device_name: device.name.clone(),
            sample_rate: device.sample_rate,
            callback_buffer_size: device.buffer_frames,
            channels: device.channels,
        }
    }
}

impl From<&ActiveDevice> for ActualInputStreamConfig {
    fn from(device: &ActiveDevice) -> Self {
        Self {
            device_id: device.id.clone(),
            device_name: device.name.clone(),
            sample_rate: device.sample_rate,
            channels: device.channels,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use karat_audio::stream::Fallback;

    fn choice(host: Option<&str>, device: Option<&str>) -> AudioDeviceConfig {
        AudioDeviceConfig {
            host_name: host.map(Into::into),
            device_id: device.map(Into::into),
            ..AudioDeviceConfig::default()
        }
    }

    #[test]
    fn a_chosen_output_falls_back_to_the_system_default() {
        let runtime = AudioRuntimeSettings::default();

        let chosen = stream_config(&choice(Some("JACK"), None), &runtime);
        let default = stream_config(&choice(None, None), &runtime);

        assert_eq!(
            chosen.outputs,
            [
                DeviceChoice::on_host("JACK"),
                DeviceChoice::system_default()
            ]
        );
        assert_eq!(default.outputs, [DeviceChoice::system_default()]);
    }

    #[test]
    fn the_stream_renders_at_the_dsp_settings_whatever_the_device() {
        let mut runtime = AudioRuntimeSettings::default();
        runtime.requested_dsp.sample_rate = 96_000;
        runtime.requested_dsp.block_size = 256;

        let config = stream_config(&choice(None, None), &runtime);

        assert_eq!(config.sample_rate, SampleRate::Fixed(96_000));
        assert_eq!(config.block_frames, 256);
        assert_eq!(config.channels, Channels::Exact(2));
        assert_eq!(config.device_rate, None);
        assert_eq!(config.device_buffer, Some(1_024));
    }

    #[test]
    fn the_input_opens_only_when_enabled() {
        let mut runtime = AudioRuntimeSettings::default();
        assert_eq!(stream_config(&choice(None, None), &runtime).input, None);

        runtime.requested_input = RequestedInputConfig {
            enabled: true,
            device_id: Some("microphone".into()),
        };
        let input = stream_config(&choice(None, None), &runtime).input;

        assert_eq!(
            input.map(|input| input.devices),
            Some(vec![DeviceChoice::device("microphone")])
        );
    }

    #[test]
    fn a_fallback_is_reported_until_the_wanted_device_plays() {
        let speakers = ActiveDevice {
            host: "ALSA".into(),
            id: "alsa:default".into(),
            name: "Speakers".into(),
            sample_rate: 44_100,
            channels: 2,
            buffer_frames: 512,
        };
        let mut info = StreamInfo {
            state: StreamState::Running,
            output: Some(speakers),
            input: None,
            input_error: None,
            fallback: Some(Fallback {
                wanted: DeviceChoice::on_host("JACK"),
                reason: AudioError::NoDevice("output"),
            }),
            format: None,
        };
        let mut runtime = AudioRuntimeSettings::default();

        runtime.follow_stream(&info);
        assert_eq!(runtime.stream_status, DeviceStreamStatus::Running);
        assert!(runtime.output_fallback.is_some());

        info.fallback = None;
        runtime.follow_stream(&info);
        assert_eq!(runtime.output_fallback, None);
    }

    #[test]
    fn a_listener_hears_every_change_until_it_declines() {
        let ctx = DawContext::new();
        let heard = Arc::new(Mutex::new(Vec::new()));
        watch_runtime_settings(&ctx, {
            let heard = Arc::clone(&heard);
            Box::new(move |settings| {
                heard.lock().push(settings.stream_status);
                heard.lock().len() < 2
            })
        });
        let mut listener = settings_listener(
            Arc::clone(&ctx.audio_runtime_settings),
            Arc::clone(&ctx.audio_settings_listener),
        );
        let mut info = StreamInfo {
            state: StreamState::Retrying {
                reason: AudioError::NoDevice("output"),
            },
            output: None,
            input: None,
            input_error: None,
            fallback: None,
            format: None,
        };

        listener(&info);
        info.state = StreamState::Running;
        listener(&info);

        let heard = heard.lock();
        assert_eq!(heard.first(), Some(&DeviceStreamStatus::Starting));
        assert!(matches!(
            heard.get(1),
            Some(DeviceStreamStatus::Retrying { .. })
        ));
        assert_eq!(heard.len(), 2, "it declined");
        assert_eq!(
            ctx.audio_runtime_settings.read().stream_status,
            DeviceStreamStatus::Running
        );
    }
}
