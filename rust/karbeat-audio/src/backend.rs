use std::{
    mem::replace,
    str::FromStr,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc::{SyncSender, TryRecvError, sync_channel},
    },
    thread::{sleep, spawn},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow};
use cpal::{
    DeviceId, FromSample, OutputCallbackInfo, SizedSample,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use karbeat_host::retire::{RetirementService, mark_realtime_thread, report_leaks};
use karbeat_utils::typestate::InvalidState;
use parking_lot::Mutex;
use rtrb::{Consumer, Producer, RingBuffer};
use serde::{Deserialize, Serialize};

use crate::{
    commands::{AudioCommand, AudioFeedback, TelemetryRegistration},
    context::DawContext,
    dsp_engine::{REALTIME_SLICE, RealtimeSlice, auto_worker_count, promote_current_thread},
    engine::{
        AudioEngine, AudioEngineTelemetry, InputCapture, record_dsp_load, record_stream_load,
    },
    event::TransportFeedback,
    playback_sync::{InputClock, OutputEpoch},
    rate_bridge::DeviceRateBridge,
};

static OUTPUT_UNDERRUN_SAMPLES: AtomicU64 = AtomicU64::new(0);
static INPUT_OVERRUN_FRAMES: AtomicU64 = AtomicU64::new(0);
const OUTPUT_CHANNELS: usize = 2;
/// How long engine teardown waits for everything the engine owned to be destroyed.
const TEARDOWN_DRAIN_TIMEOUT: Duration = Duration::from_secs(5);
const OUTPUT_CHANNELS_U16: u16 = 2;
const OUTPUT_CHANNELS_U64: u64 = 2;
type OutputFrame = [f32; OUTPUT_CHANNELS];

/// Returns the cumulative number of device output samples replaced with silence after underruns.
pub fn output_underrun_samples() -> u64 {
    OUTPUT_UNDERRUN_SAMPLES.load(Ordering::Relaxed)
}

#[inline(always)]
fn sanitize_output_sample(sample: f32) -> f32 {
    if sample.is_finite() {
        sample.clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

/// Returns the cumulative number of device input frames dropped because the engine fell behind.
pub fn input_overrun_frames() -> u64 {
    INPUT_OVERRUN_FRAMES.load(Ordering::Relaxed)
}

/// Queues a device input buffer for the engine and returns how many frames it queued. A buffer
/// that does not fit is dropped whole, so the queue never holds half a frame.
#[inline]
fn read_input_data<T>(data: &[T], device_channels: usize, producer: &mut Producer<f32>) -> usize
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let frames = data.len() / device_channels.max(1);
    let samples = frames * device_channels;
    match producer.write_chunk_uninit(samples) {
        Ok(chunk) => {
            chunk.fill_from_iter(
                data[..samples]
                    .iter()
                    .map(|sample| <f32 as FromSample<T>>::from_sample_(*sample)),
            );
            frames
        }
        Err(_) => {
            INPUT_OVERRUN_FRAMES.fetch_add(frames as u64, Ordering::Relaxed);
            0
        }
    }
}

/// Fills a device buffer from the engine queue and returns how many engine frames it used.
#[inline]
fn write_output_data<T>(
    data: &mut [T],
    device_channels: usize,
    consumer: &mut Consumer<OutputFrame>,
) -> usize
where
    T: SizedSample + FromSample<f32>,
{
    debug_assert!(device_channels >= OUTPUT_CHANNELS);
    let mut output_frames = data.chunks_exact_mut(device_channels);
    let wanted = output_frames.len();
    // One bulk read instead of a queue operation per frame.
    let available = consumer.slots().min(wanted);
    let mut consumed = 0;
    if let Ok(chunk) = consumer.read_chunk(available) {
        consumed = available;
        let (first, second) = chunk.as_slices();
        for (output_frame, engine_frame) in (&mut output_frames).zip(first.iter().chain(second)) {
            write_output_frame(output_frame, *engine_frame);
        }
        chunk.commit_all();
    }
    // Whatever the engine has not rendered yet plays as silence.
    for output_frame in &mut output_frames {
        OUTPUT_UNDERRUN_SAMPLES.fetch_add(OUTPUT_CHANNELS_U64, Ordering::Relaxed);
        write_output_frame(output_frame, [0.0; OUTPUT_CHANNELS]);
    }

    // A valid stereo CPAL callback is frame-aligned. Keep any malformed tail
    // silent without consuming half of the next engine frame.
    for output in output_frames.into_remainder() {
        *output = T::from_sample(0.0);
    }
    consumed
}

/// Writes one engine frame to the first two channels of a device frame and silences the rest.
#[inline(always)]
fn write_output_frame<T>(output_frame: &mut [T], engine_frame: OutputFrame)
where
    T: SizedSample + FromSample<f32>,
{
    for output in output_frame.iter_mut() {
        *output = T::from_sample(0.0);
    }
    if let [left, right, ..] = output_frame {
        *left = T::from_sample(sanitize_output_sample(engine_frame[0]));
        *right = T::from_sample(sanitize_output_sample(engine_frame[1]));
    }
}

/// Queues interleaved stereo `samples` as whole frames with one bulk write. Returns `false`
/// when `samples` is not frame-aligned or the queue could not take every frame; the frames
/// that fit are still queued.
#[inline]
fn push_output_frames(producer: &mut Producer<OutputFrame>, samples: &[f32]) -> bool {
    let (frames, incomplete) = samples.as_chunks::<OUTPUT_CHANNELS>();
    if !incomplete.is_empty() {
        return false;
    }
    let Ok(chunk) = producer.write_chunk_uninit(producer.slots().min(frames.len())) else {
        return false;
    };
    chunk.fill_from_iter(frames.iter().copied()) == frames.len()
}

enum RestartReason {
    StreamError,
    ConfigurationChanged,
    DefaultDeviceChanged,
}

/// Macro to generate the stream building logic
/// $device: cpal device
/// $config: cpal config
/// $ctx: The AudioContext (moved into the closure)
/// $consumer: The RingBuffer consumer (moved into the closure)
/// $clock: The output clock the callback reports its playback position to
/// $sample_type: The primitive type (f32, i16, etc)
macro_rules! run_stream {
    (
        $device:expr,
        $config:expr,
        $consumer:expr,
        $clock:expr,
        $sample_type:ty,
        $err_fn:expr
    ) => {{
        let mut consumer = $consumer;
        let clock = Arc::clone(&$clock);
        let device_channels = usize::from($config.channels);

        $device.build_output_stream(
            &$config,
            move |data: &mut [$sample_type], info: &OutputCallbackInfo| {
                let now = Instant::now();
                let frames = write_output_data(data, device_channels, &mut consumer);
                let timestamp = info.timestamp();
                let playback_delay = timestamp
                    .playback
                    .duration_since(&timestamp.callback)
                    .unwrap_or_default();
                clock.record_callback(now, frames, playback_delay);
            },
            $err_fn,
            None,
        )
    }};
}
macro_rules! run_input_stream {
    (
        $device:expr,
        $config:expr,
        $producer:expr,
        $clock:expr,
        $sample_type:ty,
        $err_fn:expr
    ) => {{
        let mut producer = $producer;
        let clock = Arc::clone(&$clock);
        let device_channels = usize::from($config.channels);

        $device.build_input_stream(
            &$config,
            move |data: &[$sample_type], info: &cpal::InputCallbackInfo| {
                let now = Instant::now();
                let frames = read_input_data(data, device_channels, &mut producer);
                let timestamp = info.timestamp();
                let capture_delay = timestamp
                    .callback
                    .duration_since(&timestamp.capture)
                    .unwrap_or_default();
                clock.record_callback(now, frames, capture_delay);
            },
            $err_fn,
            None,
        )
    }};
}

/// Device input handed to the DSP thread with a stream attach.
struct InputAttach {
    consumer: Consumer<f32>,
    device_rate: u32,
    device_channels: usize,
    /// The opened stream, as reported in the runtime settings.
    actual: ActualInputStreamConfig,
}

/// Builds and starts the input stream that feeds level −1 of the graph. Not real-time safe.
fn start_input_stream(
    host: &cpal::Host,
    request: &RequestedInputConfig,
    clock: &Arc<InputClock>,
) -> Result<(cpal::Stream, InputAttach)> {
    let device = match &request.device_id {
        Some(requested) => {
            let requested = DeviceId::from_str(requested)
                .map_err(|error| anyhow!("invalid input device id '{requested}': {error}"))?;
            host.input_devices()?
                .find(|device| device.id().is_ok_and(|id| id == requested))
                .context("requested input device not found")?
        }
        None => host
            .default_input_device()
            .context("no audio input device available")?,
    };
    let supported = device
        .default_input_config()
        .context("no default input config available")?;
    let sample_format = supported.sample_format();
    let config: cpal::StreamConfig = supported.config();
    let device_channels = usize::from(config.channels);
    // Half a second of input absorbs any scheduling hiccup of the DSP thread.
    let capacity = (config.sample_rate as usize / 2).max(4_096) * device_channels;
    let (producer, consumer) = RingBuffer::<f32>::new(capacity);
    clock.reset(config.sample_rate);
    let err_fn = |error: cpal::StreamError| tracing::warn!("Audio input stream error: {error}");
    let stream = match sample_format {
        cpal::SampleFormat::I8 => run_input_stream!(device, config, producer, clock, i8, err_fn),
        cpal::SampleFormat::I16 => run_input_stream!(device, config, producer, clock, i16, err_fn),
        cpal::SampleFormat::I24 => {
            run_input_stream!(device, config, producer, clock, cpal::I24, err_fn)
        }
        cpal::SampleFormat::I32 => run_input_stream!(device, config, producer, clock, i32, err_fn),
        cpal::SampleFormat::I64 => run_input_stream!(device, config, producer, clock, i64, err_fn),
        cpal::SampleFormat::U8 => run_input_stream!(device, config, producer, clock, u8, err_fn),
        cpal::SampleFormat::U16 => run_input_stream!(device, config, producer, clock, u16, err_fn),
        cpal::SampleFormat::U24 => {
            run_input_stream!(device, config, producer, clock, cpal::U24, err_fn)
        }
        cpal::SampleFormat::U32 => run_input_stream!(device, config, producer, clock, u32, err_fn),
        cpal::SampleFormat::U64 => run_input_stream!(device, config, producer, clock, u64, err_fn),
        cpal::SampleFormat::F32 => run_input_stream!(device, config, producer, clock, f32, err_fn),
        cpal::SampleFormat::F64 => run_input_stream!(device, config, producer, clock, f64, err_fn),
        _ => Err(cpal::BuildStreamError::StreamConfigNotSupported),
    }?;
    stream.play()?;
    let actual = ActualInputStreamConfig {
        device_id: device.id().map(|id| id.to_string()).unwrap_or_default(),
        device_name: device
            .description()
            .map(|description| description.to_string())
            .unwrap_or_default(),
        sample_rate: config.sample_rate,
        channels: config.channels,
    };
    Ok((
        stream,
        InputAttach {
            consumer,
            device_rate: config.sample_rate,
            device_channels,
            actual,
        },
    ))
}

/// Resolve the automatic host.
///
/// CPAL's platform default is deliberately used here because it is the host
/// intended to coexist with ordinary desktop applications. Low-latency hosts
/// such as ASIO and JACK can take exclusive ownership of an endpoint (or depend
/// on a separately configured server), so choosing them merely because they can
/// enumerate a device makes startup fail while applications such as Spotify are
/// already playing. They remain available through an explicit `host_name`.
fn automatic_host() -> cpal::Host {
    let host = cpal::default_host();
    tracing::info!("Connected to automatic audio Host: {}", host.id().name());
    host
}

const INITIAL_RETRY_DELAY: Duration = Duration::from_secs(2);
const MAX_RETRY_DELAY: Duration = Duration::from_secs(10);
const STABLE_STREAM_DURATION: Duration = Duration::from_secs(10);

fn next_retry_delay(delay: Duration) -> Duration {
    delay.saturating_mul(2).min(MAX_RETRY_DELAY)
}

fn output_sample_format_priority(format: cpal::SampleFormat) -> u8 {
    match format {
        // The engine renders f32. Keeping that representation all the way to
        // the device avoids integer quantization of quiet signals.
        cpal::SampleFormat::F32 => 10,
        cpal::SampleFormat::F64 => 9,
        cpal::SampleFormat::I64 | cpal::SampleFormat::U64 => 8,
        cpal::SampleFormat::I32 | cpal::SampleFormat::U32 => 7,
        cpal::SampleFormat::I24 | cpal::SampleFormat::U24 => 6,
        cpal::SampleFormat::I16 | cpal::SampleFormat::U16 => 5,
        cpal::SampleFormat::I8 | cpal::SampleFormat::U8 => 4,
        _ => 0,
    }
}

fn select_output_config(
    configs: impl IntoIterator<Item = cpal::SupportedStreamConfigRange>,
    target_sample_rate: u32,
    native_sample_rate: u32,
) -> Option<(cpal::SupportedStreamConfig, bool)> {
    let supported_configs = configs
        .into_iter()
        .filter(|config| usize::from(config.channels()) >= OUTPUT_CHANNELS)
        .filter(|config| output_sample_format_priority(config.sample_format()) > 0)
        .collect::<Vec<_>>();

    let preferred_channels = supported_configs
        .iter()
        .map(cpal::SupportedStreamConfigRange::channels)
        .min_by_key(|channels| (*channels != OUTPUT_CHANNELS_U16, *channels))?;
    let preferred_configs = supported_configs
        .iter()
        .filter(|config| config.channels() == preferred_channels)
        .collect::<Vec<_>>();

    if let Some(config) = preferred_configs
        .iter()
        .filter(|config| {
            config.min_sample_rate() <= target_sample_rate
                && config.max_sample_rate() >= target_sample_rate
        })
        .max_by_key(|config| output_sample_format_priority(config.sample_format()))
    {
        return Some((config.with_sample_rate(target_sample_rate), false));
    }

    preferred_configs
        .iter()
        .max_by_key(|config| output_sample_format_priority(config.sample_format()))
        .map(|config| {
            let sample_rate =
                native_sample_rate.clamp(config.min_sample_rate(), config.max_sample_rate());
            ((*config).clone().with_sample_rate(sample_rate), true)
        })
}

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
/// Concrete configuration negotiated for the active CPAL stream.
pub struct ActualDeviceStreamConfig {
    /// Name of the CPAL host backing the stream.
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
            // The monitor rebuilds the stream after every outcome and settings changes can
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
// The monitor never owns AudioEngine. It only asks the persistent DSP thread
// to attach/detach a device-output ring for each CPAL stream incarnation.
enum DspControl {
    Attach {
        dsp_config: RequestedDspConfig,
        device_sample_rate: u32,
        ready_tx: SyncSender<Result<Consumer<OutputFrame>, String>>,
        input: Option<InputAttach>,
    },
    Detach,
}

/// Finds an available CPAL host by name.
///
/// CPAL names its hosts after their identifiers (`Asio`, `Jack`, `Wasapi`), so matching ignores
/// case to keep the conventional spellings and previously saved selections resolving.
fn find_host_id(host_name: &str) -> Option<cpal::HostId> {
    cpal::available_hosts()
        .into_iter()
        .find(|host_id| host_id.name().eq_ignore_ascii_case(host_name))
}

/// Resolve the host based on user preference or OS defaults
fn resolve_host(preferred_host: Option<&str>) -> cpal::Host {
    if let Some(host_name) = preferred_host {
        if let Some(host_id) = find_host_id(host_name) {
            if let Ok(host) = cpal::host_from_id(host_id) {
                tracing::info!("Connected to user-selected Host: {}", host_name);
                return host;
            }
        }
        tracing::warn!(
            "Requested host '{}' not found or failed to load. Falling back...",
            host_name
        );
    }

    automatic_host()
}

/// Returns a list of available host names on the current OS
pub fn get_available_hosts() -> Vec<String> {
    cpal::available_hosts()
        .into_iter()
        .filter(|h| !h.name().eq_ignore_ascii_case("ASIO") || cfg!(feature = "asio"))
        .map(|h| h.name().to_string())
        .collect()
}

/// Returns the available output devices for a specific host
pub fn get_output_devices(host_name: Option<&str>) -> Result<Vec<AudioDeviceInfo>, anyhow::Error> {
    let host = match host_name {
        None => cpal::default_host(),
        Some(name) => {
            let host_id =
                find_host_id(name).ok_or_else(|| anyhow!("Audio host '{name}' is unavailable"))?;
            cpal::host_from_id(host_id)?
        }
    };
    let default_id = host
        .default_output_device()
        .and_then(|device| device.id().ok())
        .map(|id| id.to_string());
    let mut devices = vec![];

    for dev in host.output_devices()? {
        if let (Ok(id), Ok(desc)) = (dev.id(), dev.description()) {
            let id = id.to_string();
            devices.push(AudioDeviceInfo {
                is_default: default_id.as_deref() == Some(id.as_str()),
                id,
                name: desc.to_string(),
            });
        }
    }

    Ok(devices)
}

/// Lists the input devices of a named host, or of the system default host.
pub fn get_input_devices(host_name: Option<&str>) -> Result<Vec<AudioDeviceInfo>, anyhow::Error> {
    let host = match host_name {
        None => cpal::default_host(),
        Some(name) => {
            let host_id =
                find_host_id(name).ok_or_else(|| anyhow!("Audio host '{name}' is unavailable"))?;
            cpal::host_from_id(host_id)?
        }
    };
    let default_id = host
        .default_input_device()
        .and_then(|device| device.id().ok())
        .map(|id| id.to_string());
    let mut devices = vec![];

    for dev in host.input_devices()? {
        if let (Ok(id), Ok(desc)) = (dev.id(), dev.description()) {
            let id = id.to_string();
            devices.push(AudioDeviceInfo {
                is_default: default_id.as_deref() == Some(id.as_str()),
                id,
                name: desc.to_string(),
            });
        }
    }

    Ok(devices)
}

/// Returns the supported sample rates for a specific device on a specific host
pub fn get_device_sample_rates(
    host_name: String,
    device_id: String,
) -> Result<Vec<u32>, anyhow::Error> {
    let host_id = find_host_id(&host_name).unwrap_or_else(|| cpal::default_host().id());

    let host = cpal::host_from_id(host_id)?;
    let device = host
        .output_devices()?
        .find(|d| {
            let Ok(id) = d.id() else {
                return false;
            };

            id.to_string() == device_id
        })
        .ok_or_else(|| anyhow::anyhow!("Device not found"))?;

    let mut rates = vec![];
    for config in device.supported_output_configs()? {
        rates.push(config.min_sample_rate());
        rates.push(config.max_sample_rate());
    }

    rates.sort();
    rates.dedup();
    Ok(rates)
}

/// Helper to dry up the code and fetch the device repeatedly during restarts
fn get_device_and_config(
    config_pref: &AudioDeviceConfig,
) -> Result<(cpal::Device, cpal::StreamConfig, cpal::SampleFormat)> {
    let host = resolve_host(config_pref.host_name.as_deref());

    let device = if let Some(dev_id) = &config_pref.device_id {
        // Try to load the user's specifically saved device
        host.output_devices()?
            .find(|d| {
                if let Ok(id_str) = d.id() {
                    let Ok(device_id) = DeviceId::from_str(dev_id.as_str()) else {
                        return false;
                    };
                    return id_str == device_id;
                }
                false
            })
            .ok_or_else(|| anyhow!("Requested device '{}' not found", dev_id))?
    } else if host.id().name().eq_ignore_ascii_case("ASIO") {
        if let Some(default) = host.default_output_device() {
            default
        } else {
            let mut first = None;
            let mut flex_asio = None;
            for device in host.output_devices()? {
                let is_flex_asio = device
                    .description()
                    .is_ok_and(|description| description.to_string().contains("FlexASIO"))
                    || device
                        .id()
                        .is_ok_and(|id| id.to_string().contains("FlexASIO"));
                if is_flex_asio {
                    flex_asio = Some(device);
                    break;
                }
                if first.is_none() {
                    first = Some(device);
                }
            }
            flex_asio
                .or(first)
                .context("no ASIO output device available")?
        }
    } else {
        host.default_output_device()
            .context("no audio output device available")?
    };

    let default_config = device
        .default_output_config()
        .context("no default output config available")?;
    let native_sample_rate = default_config.sample_rate();

    let target_sample_rate = config_pref.sample_rate.unwrap_or(native_sample_rate);

    let supported_configs = device
        .supported_output_configs()
        .map_err(|e| anyhow!("error querying configs: {e}"))?
        .collect::<Vec<_>>();

    let (supported_config, used_fallback_rate) =
        select_output_config(supported_configs, target_sample_rate, native_sample_rate)
            .context("device does not support output with at least 2 channels")?;

    if used_fallback_rate {
        tracing::warn!("Requested sample rate unsupported by device, falling back");
    }

    // Yield to the Server's globally locked buffer size if using JACK to prevent crash loop
    let buffer_size = if host.id().name().eq_ignore_ascii_case("JACK") {
        cpal::BufferSize::Default
    } else {
        match supported_config.buffer_size() {
            cpal::SupportedBufferSize::Range { min, max } => {
                let desired = config_pref.buffer_size.unwrap_or(1024);
                cpal::BufferSize::Fixed(desired.clamp(*min, *max))
            }
            cpal::SupportedBufferSize::Unknown => cpal::BufferSize::Default,
        }
    };

    let config = cpal::StreamConfig {
        channels: supported_config.channels(),
        sample_rate: supported_config.sample_rate(),
        buffer_size,
    };

    Ok((device, config, supported_config.sample_format()))
}
/// Start the audio stream by initializing the Command Queue and Audio Engine
/// and then spawning the Monitor Thread to handle stream failures.
pub fn start_audio_stream(
    ctx: &mut DawContext,
    command_consumer: Consumer<AudioCommand>,
    config_pref: AudioDeviceConfig,
) -> Result<()> {
    // Sync the passed config into the context's active_audio_config.
    {
        let mut active_cfg = ctx.active_audio_config.write();
        *active_cfg = config_pref.clone();
    }

    let active_config_arc = Arc::clone(&ctx.active_audio_config);
    let runtime_settings_arc = Arc::clone(&ctx.audio_runtime_settings);

    // Resolve once on the caller thread only to initialize the public/runtime state.
    // AudioEngine itself is intentionally NOT created here.
    let (device, config, sample_format) = get_device_and_config(&config_pref)?;

    let device_sample_rate = config.sample_rate;
    let channels = config.channels as usize;
    let device_buffer_size = match config.buffer_size {
        cpal::BufferSize::Fixed(size) => size as usize,
        cpal::BufferSize::Default => config_pref.buffer_size.unwrap_or(1024) as usize,
    };

    {
        let mut runtime = runtime_settings_arc.write();
        runtime.requested_output = RequestedOutputConfig {
            host: config_pref
                .host_name
                .clone()
                .map(OutputHostSelection::Named)
                .unwrap_or(OutputHostSelection::SystemDefault),
            device: match (&config_pref.device_id, &config_pref.device_name) {
                (Some(id), Some(name)) => OutputDeviceSelection::Specific {
                    id: id.clone(),
                    name: name.clone(),
                },
                (Some(id), None) => OutputDeviceSelection::Specific {
                    id: id.clone(),
                    name: id.clone(),
                },
                _ => OutputDeviceSelection::SystemDefault,
            },
        };
        runtime.actual_stream = Some(actual_stream_config(
            &device,
            &config,
            config_pref.host_name.as_deref(),
            device_buffer_size as u32,
        ));
        runtime.stream_restarting();
    }

    {
        let mut active_cfg = active_config_arc.write();
        active_cfg.sample_rate = Some(device_sample_rate);
        active_cfg.buffer_size = Some(device_buffer_size as u32);
        active_cfg.host_name = config_pref.host_name;
        active_cfg.device_id = config_pref.device_id;
    }

    tracing::info!(
        "Initial Stream Config: {:?} Hz, {} Channels",
        device_sample_rate,
        channels
    );
    tracing::info!("Initial Sample format: {:?}", sample_format);

    let initial_dsp_config = runtime_settings_arc.read().requested_dsp;
    ctx.app_state.audio_config.sample_rate = initial_dsp_config.sample_rate;
    ctx.app_state.audio_config.buffer_size = initial_dsp_config.block_size;
    ctx.app_state.audio_config.selected_output_device = device
        .id()
        .map(|id| id.to_string())
        .unwrap_or_else(|_| "Unknown".into());

    let (pos_producer, pos_consumer) = RingBuffer::<TransportFeedback>::new(100);
    ctx.position_consumer = Arc::new(Mutex::new(Some(pos_consumer)));
    let dsp_output_clock = Arc::clone(&ctx.output_clock);
    let output_clock = Arc::clone(&ctx.output_clock);
    let input_clock = Arc::clone(&ctx.input_clock);

    let (feedback_producer, feedback_consumer) = RingBuffer::<AudioFeedback>::new(512);
    ctx.feedback_consumer = Arc::new(Mutex::new(Some(feedback_consumer)));

    let initial_bpm = ctx.app_state.transport.bpm;

    let (engine_telemetry, telemetry_consumers) = AudioEngineTelemetry::new();
    let (telemetry_reg_sender, telemetry_reg_receiver) = sync_channel::<TelemetryRegistration>(64);

    ctx.telemetry.attach(telemetry_consumers, telemetry_reg_receiver);

    let (dsp_control_tx, dsp_control_rx) = sync_channel::<DspControl>(1);

    // Persistent DSP thread. AudioEngine is constructed, used, and dropped only here.
    spawn(move || {
        let mut engine = AudioEngine::new(
            command_consumer,
            pos_producer,
            feedback_producer,
            initial_dsp_config.sample_rate,
            OUTPUT_CHANNELS_U16,
            initial_bpm,
            initial_dsp_config.block_size as usize,
            engine_telemetry,
            telemetry_reg_sender,
        );
        // Leaks on this thread are counted without logging.
        mark_realtime_thread();

        let mut _priority = None;
        let mut realtime_slice = RealtimeSlice::new(REALTIME_SLICE);
        'dsp_lifetime: loop {
            let attach = match dsp_control_rx.recv() {
                Ok(DspControl::Attach {
                    dsp_config,
                    device_sample_rate,
                    ready_tx,
                    input,
                }) => (dsp_config, device_sample_rate, ready_tx, input),
                Ok(DspControl::Detach) => continue,
                Err(_) => break,
            };

            let (dsp_config, device_sample_rate, ready_tx, input) = attach;
            let block_frames = dsp_config.block_size as usize;

            engine.process_command(AudioCommand::UpdateAudioConfig {
                sample_rate: Some(dsp_config.sample_rate),
                buffer_size: Some(block_frames),
            });
            if _priority.is_none() {
                _priority = promote_current_thread(block_frames, dsp_config.sample_rate);
            }
            engine.set_dsp_workers(dsp_config.dsp_workers.unwrap_or_else(auto_worker_count));
            let previous_input = match input {
                Some(input) => match InputCapture::new(
                    input.consumer,
                    input.device_channels,
                    input.device_rate,
                    dsp_config.sample_rate,
                    block_frames,
                ) {
                    Ok(capture) => engine.attach_input(capture),
                    Err(error) => {
                        tracing::warn!("Audio input is unavailable: {error}");
                        engine.detach_input()
                    }
                },
                None => engine.detach_input(),
            };
            drop(previous_input);

            let mut rate_bridge = match DeviceRateBridge::new(
                dsp_config.sample_rate,
                device_sample_rate,
                OUTPUT_CHANNELS,
                dsp_config.block_size as usize,
            ) {
                Ok(bridge) => bridge,
                Err(error) => {
                    let _ = ready_tx.send(Err(error.to_string()));
                    continue;
                }
            };

            // The stream's first device frame carries the next engine frame rendered.
            dsp_output_clock.attach(OutputEpoch {
                engine_frame: engine.rendered_frames(),
                dsp_rate: dsp_config.sample_rate,
                device_rate: device_sample_rate,
                bridge_delay_frames: rate_bridge.output_delay_frames() as u64,
            });

            let maximum_device_frames = rate_bridge.maximum_output_samples() / OUTPUT_CHANNELS;
            let ring_buffer_capacity = (maximum_device_frames * 8).next_power_of_two().max(4_096);
            let (mut producer, consumer) = RingBuffer::<OutputFrame>::new(ring_buffer_capacity);
            let mut staging_buffer = vec![0.0; dsp_config.block_size as usize * OUTPUT_CHANNELS];

            // Build the latency cushion before the CPAL stream is started.
            let prefill_blocks = ((ring_buffer_capacity / 2) / maximum_device_frames).max(1);
            realtime_slice.blocked();
            for _ in 0..prefill_blocks {
                realtime_slice.yield_if_due();
                engine.process(&mut staging_buffer);
                let queued =
                    push_output_frames(&mut producer, rate_bridge.process(&staging_buffer));
                debug_assert!(queued, "pre-filled output must fit in the ring buffer");
            }

            if ready_tx.send(Ok(consumer)).is_err() {
                // The monitor abandoned this attach attempt.
                dsp_output_clock.detach();
                continue;
            }

            // Render until the monitor detaches this device stream. The engine itself
            // never crosses the thread boundary and survives all device restarts.
            loop {
                match dsp_control_rx.try_recv() {
                    Ok(DspControl::Detach) => break,
                    Ok(DspControl::Attach { ready_tx, .. }) => {
                        let _ = ready_tx.send(Err(
                            "DSP output was attached before the previous stream detached".into(),
                        ));
                        break;
                    }
                    Err(TryRecvError::Disconnected) => {
                        break 'dsp_lifetime;
                    }
                    Err(TryRecvError::Empty) => {}
                }

                // With an input stream, a block waits for its input unless the output is
                // about to run dry, which would be the worse dropout.
                let output_low = producer.slots() >= ring_buffer_capacity / 4 * 3;
                if producer.slots() >= maximum_device_frames
                    && (output_low || engine.input_ready(block_frames))
                {
                    realtime_slice.yield_if_due();
                    let render_started = Instant::now();
                    engine.process(&mut staging_buffer);
                    let render_elapsed = render_started.elapsed().as_secs_f32();
                    let bridge_started = Instant::now();
                    let queued =
                        push_output_frames(&mut producer, rate_bridge.process(&staging_buffer));
                    debug_assert!(queued, "rendered output must fit in the ring buffer");
                    let bridge_elapsed = bridge_started.elapsed().as_secs_f32();
                    record_dsp_load(
                        render_elapsed,
                        dsp_config.block_size as usize,
                        dsp_config.sample_rate,
                    );
                    record_stream_load(
                        render_elapsed + bridge_elapsed,
                        dsp_config.block_size as usize,
                        dsp_config.sample_rate,
                    );
                } else {
                    sleep(Duration::from_millis(1));
                    realtime_slice.blocked();
                }
            }
            dsp_output_clock.detach();
            let input_drift_ppm = engine.input_drift_ppm();
            if let Some(input) = engine.detach_input() {
                tracing::info!(
                    "Audio input detached; its clock ran {input_drift_ppm:.0} ppm from the output's"
                );
                drop(input);
            }
        }

        // Dropping the engine on its own thread retires everything it owns; the teardown
        // barrier then waits until all of it is destroyed and reports any leak once.
        drop(engine);
        if !RetirementService::global().drain_all(TEARDOWN_DRAIN_TIMEOUT) {
            tracing::warn!("Engine teardown left values waiting for retirement");
        }
        report_leaks();
        tracing::info!("DSP thread shut down; AudioEngine dropped on DSP thread.");
    });

    // Spawn the device monitor thread. This thread never contains AudioEngine.
    spawn(move || {
        let mut retry_delay = INITIAL_RETRY_DELAY;

        loop {
            tracing::info!("Monitor: Attempting to build and start audio stream...");

            let mut current_config_pref = active_config_arc.read().clone();
            let current_dsp_config = runtime_settings_arc.read().requested_dsp;

            let (device, config, sample_format) = match get_device_and_config(&current_config_pref)
            {
                Ok(res) => res,
                Err(e) => {
                    runtime_settings_arc.write().stream_retrying(e.to_string());
                    tracing::error!(
                        "Monitor: Failed to resolve audio device: {}. Retrying in {:?}...",
                        e,
                        retry_delay
                    );
                    sleep(retry_delay);
                    retry_delay = next_retry_delay(retry_delay);
                    continue;
                }
            };

            let device_sample_rate = config.sample_rate;
            let device_buffer_size = match config.buffer_size {
                cpal::BufferSize::Fixed(size) => size as usize,
                cpal::BufferSize::Default => {
                    current_config_pref.buffer_size.unwrap_or(1024) as usize
                }
            };

            let playing_device_id = device.id().ok();
            let current_host = resolve_host(current_config_pref.host_name.as_deref());
            let actual_config = actual_stream_config(
                &device,
                &config,
                current_config_pref.host_name.as_deref(),
                device_buffer_size as u32,
            );

            {
                let mut cfg = active_config_arc.write();
                cfg.sample_rate = Some(device_sample_rate);
                cfg.buffer_size = Some(device_buffer_size as u32);
                current_config_pref = cfg.clone();
            }

            // The input stream starts first, so its ring is filling by the time the DSP thread
            // renders; without it, output still plays.
            let current_input = runtime_settings_arc.read().requested_input.clone();
            let (input_stream, input_attach) = if current_input.enabled {
                match start_input_stream(&current_host, &current_input, &input_clock) {
                    Ok((stream, attach)) => (Some(stream), Some(attach)),
                    Err(error) => {
                        tracing::warn!("Monitor: Could not open the audio input: {error}");
                        (None, None)
                    }
                }
            } else {
                (None, None)
            };
            let actual_input = input_attach.as_ref().map(|attach| attach.actual.clone());

            // Ask the DSP thread to create the rate bridge + output ring. The returned
            // Consumer is the only DSP-owned data path that crosses into the monitor.
            let (ready_tx, ready_rx) = sync_channel::<Result<Consumer<OutputFrame>, String>>(1);

            if dsp_control_tx
                .send(DspControl::Attach {
                    dsp_config: current_dsp_config,
                    device_sample_rate,
                    ready_tx,
                    input: input_attach,
                })
                .is_err()
            {
                tracing::error!("DSP thread exited; audio monitor cannot continue.");
                return;
            }

            let consumer = match ready_rx.recv() {
                Ok(Ok(consumer)) => consumer,
                Ok(Err(error)) => {
                    runtime_settings_arc
                        .write()
                        .stream_unavailable(error.clone());
                    tracing::error!("Could not configure DSP output path: {error}");
                    sleep(retry_delay);
                    retry_delay = next_retry_delay(retry_delay);
                    continue;
                }
                Err(error) => {
                    tracing::error!("DSP thread exited while attaching output: {error}");
                    return;
                }
            };

            let (restart_tx, restart_rx) = sync_channel::<()>(1);
            let tx_clone = restart_tx.clone();
            let err_config_arc = Arc::clone(&active_config_arc);

            let err_fn = move |err: cpal::StreamError| match err {
                cpal::StreamError::DeviceNotAvailable => {
                    tracing::error!("Audio device disconnected: {}. Triggering restart...", err);
                    let _ = tx_clone.try_send(());
                }
                cpal::StreamError::BackendSpecific { ref err } => {
                    let err_msg = err.to_string().to_lowercase();
                    if err_msg.contains("underrun") || err_msg.contains("overrun") {
                        tracing::warn!(
                            "Audio glitch (buffer underrun) detected due to CPU lag. Recovering naturally..."
                        );
                    } else if err_msg.contains("buffer size changed to:") {
                        tracing::warn!(
                            "Host forced a different buffer size. Adapting config to prevent crash loop..."
                        );

                        let parts: Vec<&str> = err_msg.split("buffer size changed to:").collect();
                        if parts.len() > 1 {
                            let num_str = parts[1]
                                .trim()
                                .chars()
                                .take_while(|c| c.is_ascii_digit())
                                .collect::<String>();
                            if let Ok(new_size) = num_str.parse::<u32>() {
                                let mut cfg = err_config_arc.write();
                                if cfg.buffer_size != Some(new_size) {
                                    tracing::info!(
                                        "Dynamically updating buffer size to {}",
                                        new_size
                                    );
                                    cfg.buffer_size = Some(new_size);
                                    let _ = tx_clone.try_send(());
                                } else {
                                    tracing::debug!(
                                        "Buffer size is already synced to {}. Ignoring redundant error.",
                                        new_size
                                    );
                                }
                            }
                        }
                    } else {
                        tracing::error!(
                            "Audio stream backend error: {}. Triggering restart...",
                            err_msg
                        );
                        let _ = tx_clone.try_send(());
                    }
                }
                cpal::StreamError::BufferUnderrun => {
                    tracing::warn!(
                        "Native buffer underrun detected due to CPU lag. Recovering naturally..."
                    );
                }
                cpal::StreamError::StreamInvalidated => {
                    tracing::error!("Audio stream invalidated by the OS. Triggering restart...");
                    let _ = tx_clone.try_send(());
                }
            };

            let stream_result = match sample_format {
                cpal::SampleFormat::I8 => {
                    run_stream!(device, config, consumer, output_clock, i8, err_fn)
                }
                cpal::SampleFormat::I16 => {
                    run_stream!(device, config, consumer, output_clock, i16, err_fn)
                }
                cpal::SampleFormat::I24 => {
                    run_stream!(device, config, consumer, output_clock, cpal::I24, err_fn)
                }
                cpal::SampleFormat::I32 => {
                    run_stream!(device, config, consumer, output_clock, i32, err_fn)
                }
                cpal::SampleFormat::I64 => {
                    run_stream!(device, config, consumer, output_clock, i64, err_fn)
                }
                cpal::SampleFormat::U8 => {
                    run_stream!(device, config, consumer, output_clock, u8, err_fn)
                }
                cpal::SampleFormat::U16 => {
                    run_stream!(device, config, consumer, output_clock, u16, err_fn)
                }
                cpal::SampleFormat::U24 => {
                    run_stream!(device, config, consumer, output_clock, cpal::U24, err_fn)
                }
                cpal::SampleFormat::U32 => {
                    run_stream!(device, config, consumer, output_clock, u32, err_fn)
                }
                cpal::SampleFormat::U64 => {
                    run_stream!(device, config, consumer, output_clock, u64, err_fn)
                }
                cpal::SampleFormat::F32 => {
                    run_stream!(device, config, consumer, output_clock, f32, err_fn)
                }
                cpal::SampleFormat::F64 => {
                    run_stream!(device, config, consumer, output_clock, f64, err_fn)
                }
                _ => Err(cpal::BuildStreamError::StreamConfigNotSupported),
            };

            let stream = match stream_result {
                Ok(stream) => stream,
                Err(e) => {
                    let _ = dsp_control_tx.send(DspControl::Detach);
                    tracing::error!(
                        "Monitor: Failed to build stream: {}. Retrying in {:?}...",
                        e,
                        retry_delay
                    );
                    sleep(retry_delay);
                    retry_delay = next_retry_delay(retry_delay);
                    continue;
                }
            };

            if let Err(e) = stream.play() {
                drop(stream);
                let _ = dsp_control_tx.send(DspControl::Detach);

                runtime_settings_arc.write().stream_retrying(e.to_string());
                tracing::error!(
                    "Monitor: Failed to play stream: {}. Retrying in {:?}...",
                    e,
                    retry_delay
                );
                sleep(retry_delay);
                retry_delay = next_retry_delay(retry_delay);
                continue;
            }

            {
                let mut runtime = runtime_settings_arc.write();
                runtime.actual_stream = Some(actual_config);
                runtime.actual_input = actual_input;
                runtime.stream_started();
            }

            tracing::info!("Monitor: Audio stream is successfully running.");
            let stream_started_at = Instant::now();

            let restart_reason = loop {
                if restart_rx.try_recv().is_ok() {
                    tracing::info!("Monitor: Restart signal received from CPAL callback.");
                    break RestartReason::StreamError;
                }

                let latest_config = active_config_arc.read().clone();
                let (latest_dsp_config, latest_input) = {
                    let runtime = runtime_settings_arc.read();
                    (runtime.requested_dsp, runtime.requested_input.clone())
                };

                if latest_config != current_config_pref
                    || latest_dsp_config != current_dsp_config
                    || latest_input != current_input
                {
                    tracing::info!(
                        "Monitor: Audio configuration changed by user. Restarting stream..."
                    );
                    break RestartReason::ConfigurationChanged;
                }

                if latest_config.device_id.is_none() {
                    if let Some(default_dev) = current_host.default_output_device() {
                        if let Ok(ref default_id) = default_dev.id() {
                            if let Some(ref playing_device_id_some) = playing_device_id {
                                if default_id != playing_device_id_some {
                                    tracing::info!(
                                        "Monitor: OS Default device changed from '{}' to '{}'. Restarting stream...",
                                        playing_device_id_some,
                                        default_id
                                    );
                                    break RestartReason::DefaultDeviceChanged;
                                }
                            }
                        }
                    }
                }

                sleep(Duration::from_millis(100));
            };

            // Stop the callback first so it no longer consumes from this ring, then
            // detach the producer/rate bridge on the DSP thread.
            drop(stream);
            drop(input_stream);
            if dsp_control_tx.send(DspControl::Detach).is_err() {
                tracing::error!("DSP thread exited during stream cleanup.");
                return;
            }

            match restart_reason {
                RestartReason::StreamError
                    if stream_started_at.elapsed() < STABLE_STREAM_DURATION =>
                {
                    tracing::warn!(
                        "Audio stream failed shortly after startup. Retrying in {:?}...",
                        retry_delay
                    );
                    sleep(retry_delay);
                    retry_delay = next_retry_delay(retry_delay);
                }
                _ => {
                    retry_delay = INITIAL_RETRY_DELAY;
                    sleep(Duration::from_millis(500));
                }
            }
        }
    });

    tracing::info!("Successfully initialized Audio backend, DSP thread, and Monitor thread");
    Ok(())
}

fn actual_stream_config(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    requested_host_name: Option<&str>,
    callback_buffer_size: u32,
) -> ActualDeviceStreamConfig {
    let host_name = requested_host_name
        .map(str::to_string)
        .unwrap_or_else(|| cpal::default_host().id().name().to_string());
    let device_id = device
        .id()
        .map(|id| id.to_string())
        .unwrap_or_else(|_| "Unavailable".to_string());
    let device_name = device
        .description()
        .map(|description| description.to_string())
        .unwrap_or_else(|_| device_id.clone());
    ActualDeviceStreamConfig {
        host_name,
        device_id,
        device_name,
        sample_rate: config.sample_rate,
        callback_buffer_size,
        channels: config.channels,
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "backend tests fail immediately when deterministic fixtures violate their invariants"
)]
mod tests {
    use super::{
        INITIAL_RETRY_DELAY, MAX_RETRY_DELAY, automatic_host, find_host_id, get_available_hosts,
        next_retry_delay, push_output_frames, select_output_config, write_output_data,
    };
    use cpal::{SampleFormat, SupportedBufferSize, SupportedStreamConfigRange};
    use rtrb::RingBuffer;

    #[test]
    fn automatic_host_is_the_cpal_platform_default() {
        assert_eq!(automatic_host().id(), cpal::default_host().id());
    }

    #[test]
    fn listed_hosts_resolve_by_name_in_any_case() {
        for name in get_available_hosts() {
            let host_id = find_host_id(&name).unwrap();
            assert_eq!(find_host_id(&name.to_uppercase()), Some(host_id));
            assert_eq!(find_host_id(&name.to_lowercase()), Some(host_id));
        }
        assert_eq!(find_host_id("not-a-real-host"), None);
    }

    #[test]
    fn stream_retry_delay_is_capped() {
        let mut delay = INITIAL_RETRY_DELAY;

        delay = next_retry_delay(delay);
        assert_eq!(delay.as_secs(), 4);
        delay = next_retry_delay(delay);
        assert_eq!(delay.as_secs(), 8);
        delay = next_retry_delay(delay);
        assert_eq!(delay, MAX_RETRY_DELAY);
        assert_eq!(next_retry_delay(delay), MAX_RETRY_DELAY);
    }

    #[test]
    fn device_output_is_finite_and_in_cpals_nominal_range() {
        let (mut producer, mut consumer) = RingBuffer::new(1);
        producer.push([f32::NAN, 2.0]).unwrap();

        let mut output = [42.0_f32; 2];
        write_output_data(&mut output, 2, &mut consumer);

        assert_eq!(output, [0.0, 1.0]);
    }

    #[test]
    fn quiet_float_samples_are_not_quantized_or_gated() {
        let (mut producer, mut consumer) = RingBuffer::new(1);
        producer.push([1.0e-6, -1.0e-6]).unwrap();

        let mut output = [0.0_f32; 2];
        write_output_data(&mut output, 2, &mut consumer);

        assert_eq!(output, [1.0e-6, -1.0e-6]);
    }

    #[test]
    fn stream_config_prefers_f32_over_enumeration_order() {
        let configs = [
            supported_config(2, SampleFormat::U8, 44_100, 96_000),
            supported_config(2, SampleFormat::I16, 44_100, 96_000),
            supported_config(2, SampleFormat::F32, 44_100, 96_000),
        ];

        let (selected, used_fallback_rate) = select_output_config(configs, 48_000, 48_000).unwrap();

        assert_eq!(selected.sample_format(), SampleFormat::F32);
        assert_eq!(selected.sample_rate(), 48_000);
        assert!(!used_fallback_rate);
    }

    #[test]
    fn stream_config_keeps_high_precision_when_rate_falls_back() {
        let configs = [
            supported_config(2, SampleFormat::I16, 44_100, 96_000),
            supported_config(2, SampleFormat::F32, 44_100, 96_000),
        ];

        let (selected, used_fallback_rate) =
            select_output_config(configs, 192_000, 48_000).unwrap();

        assert_eq!(selected.sample_format(), SampleFormat::F32);
        assert_eq!(selected.sample_rate(), 48_000);
        assert!(used_fallback_rate);
    }

    fn supported_config(
        channels: u16,
        sample_format: SampleFormat,
        min_sample_rate: u32,
        max_sample_rate: u32,
    ) -> SupportedStreamConfigRange {
        SupportedStreamConfigRange::new(
            channels,
            min_sample_rate,
            max_sample_rate,
            SupportedBufferSize::Unknown,
            sample_format,
        )
    }

    #[test]
    fn malformed_callback_tail_does_not_shift_stereo_frames() {
        let (mut producer, mut consumer) = RingBuffer::new(2);
        producer.push([0.25, -0.25]).unwrap();
        producer.push([0.5, -0.5]).unwrap();

        let mut malformed_output = [1.0_f32; 1];
        write_output_data(&mut malformed_output, 2, &mut consumer);
        assert_eq!(malformed_output, [0.0]);

        let mut aligned_output = [0.0_f32; 4];
        write_output_data(&mut aligned_output, 2, &mut consumer);
        assert_eq!(aligned_output, [0.25, -0.25, 0.5, -0.5]);
    }

    #[test]
    fn stream_config_prefers_stereo_then_smallest_multichannel_layout() {
        let configs = [
            supported_config(8, SampleFormat::F32, 44_100, 96_000),
            supported_config(4, SampleFormat::F32, 44_100, 96_000),
            supported_config(2, SampleFormat::I16, 44_100, 96_000),
        ];
        let (selected, _) = select_output_config(configs, 48_000, 48_000).unwrap();
        assert_eq!(selected.channels(), 2);

        let multichannel = [
            supported_config(8, SampleFormat::F32, 44_100, 96_000),
            supported_config(4, SampleFormat::I16, 44_100, 96_000),
        ];
        let (selected, _) = select_output_config(multichannel, 48_000, 48_000).unwrap();
        assert_eq!(selected.channels(), 4);
    }

    #[test]
    fn device_adapter_writes_stereo_to_first_two_channels_and_silences_the_rest() {
        let (mut producer, mut consumer) = RingBuffer::new(1);
        producer.push([0.25, -0.5]).unwrap();

        let mut output = [1.0_f32; 6];
        write_output_data(&mut output, 6, &mut consumer);

        assert_eq!(output, [0.25, -0.5, 0.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn engine_output_is_queued_as_complete_frames() {
        let (mut producer, mut consumer) = RingBuffer::new(2);

        assert!(push_output_frames(&mut producer, &[0.25, -0.25, 0.5, -0.5]));
        assert_eq!(consumer.pop().unwrap(), [0.25, -0.25]);
        assert_eq!(consumer.pop().unwrap(), [0.5, -0.5]);
        assert!(!push_output_frames(&mut producer, &[0.25]));
    }
}
