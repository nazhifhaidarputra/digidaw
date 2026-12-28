//! Real devices, through CPAL.

use std::{str::FromStr, sync::Arc, time::Instant};

use cpal::{
    BufferSize, Device, DeviceId, ErrorKind, Host, HostId, I24, SampleFormat, Stream,
    StreamConfig as CpalStreamConfig, SupportedBufferSize, SupportedStreamConfig,
    SupportedStreamConfigRange, U24,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use parking_lot::Mutex;

use super::{
    Backend, DeviceEvent, EventSink, FormatRequest, InputDevice, OutputDevice, RunningInput,
    RunningOutput,
};
use crate::{
    config::{Channels, DeviceChoice},
    error::AudioError,
    output::{InputFeed, OutputFeed},
    stream::ActiveDevice,
};

/// Buffer to report when the device keeps its own size to itself.
const UNKNOWN_BUFFER_FRAMES: u32 = 1_024;

pub(crate) struct CpalBackend;

impl Backend for CpalBackend {
    fn output(
        &mut self,
        choice: &DeviceChoice,
        request: FormatRequest,
    ) -> Result<Box<dyn OutputDevice>, AudioError> {
        let host = open_host(choice.host.as_deref())?;
        let device = match &choice.device {
            Some(id) => device_by_id(host.output_devices()?, id)?,
            None => default_output(&host)?,
        };
        let (config, format) = output_format(&host, &device, request)?;

        Ok(Box::new(CpalOutput {
            info: describe(&host, &device, &config, request.buffer_frames),
            follows_default: choice.device.is_none(),
            host,
            device,
            config,
            format,
        }))
    }

    fn input(
        &mut self,
        choice: &DeviceChoice,
        channels: Channels,
        output_host: &str,
    ) -> Result<Box<dyn InputDevice>, AudioError> {
        let host = open_host(Some(choice.host.as_deref().unwrap_or(output_host)))?;
        let device = match &choice.device {
            Some(id) => device_by_id(host.input_devices()?, id)?,
            None => host
                .default_input_device()
                .ok_or(AudioError::NoDevice("input"))?,
        };
        let default = device.default_input_config()?;
        let supported = match channels {
            Channels::Device => default,
            _ => select_config(
                device.supported_input_configs()?,
                channels,
                default.channels(),
                default.sample_rate(),
                default.sample_rate(),
            )
            .unwrap_or(default),
        };
        let config = supported.config();

        Ok(Box::new(CpalInput {
            info: describe(&host, &device, &config, None),
            device,
            config,
            format: supported.sample_format(),
        }))
    }
}

// ▱▱▱▱▱ Hosts and devices ▱▱▱▱▱

/// Finds a host by name, in any case: `ASIO` and `Asio` are the same.
pub(crate) fn find_host_id(name: &str) -> Option<HostId> {
    cpal::available_hosts()
        .into_iter()
        .find(|host_id| host_id.name().eq_ignore_ascii_case(name))
}

/// Opens the host called `name`, or the system's default host. The default is the one meant to
/// share devices with other programs. ASIO and JACK can take a device over or need a server, so
/// they are only used when asked for.
pub(crate) fn open_host(name: Option<&str>) -> Result<Host, AudioError> {
    match name {
        None => Ok(cpal::default_host()),
        Some(name) => {
            let id = find_host_id(name).ok_or_else(|| AudioError::HostNotFound(name.into()))?;
            Ok(cpal::host_from_id(id)?)
        }
    }
}

pub(crate) fn is_jack(host: &Host) -> bool {
    host.id().name().eq_ignore_ascii_case("JACK")
}

pub(crate) fn device_by_id(
    mut devices: impl Iterator<Item = Device>,
    id: &str,
) -> Result<Device, AudioError> {
    let missing = || AudioError::DeviceNotFound(id.into());
    let wanted = DeviceId::from_str(id).map_err(|_| missing())?;

    devices
        .find(|device| device.id().is_ok_and(|found| found == wanted))
        .ok_or_else(missing)
}

fn default_output(host: &Host) -> Result<Device, AudioError> {
    if let Some(device) = host.default_output_device() {
        return Ok(device);
    }
    if !host.id().name().eq_ignore_ascii_case("ASIO") {
        return Err(AudioError::NoDevice("output"));
    }

    // ASIO has drivers but no default one. FlexASIO works with any device, so prefer it.
    let mut drivers: Vec<_> = host.output_devices()?.collect();
    let is_flex = |device: &Device| {
        device
            .description()
            .is_ok_and(|text| text.to_string().contains("FlexASIO"))
            || device
                .id()
                .is_ok_and(|id| id.to_string().contains("FlexASIO"))
    };
    let index = drivers.iter().position(is_flex).unwrap_or(0);
    if drivers.is_empty() {
        return Err(AudioError::NoDevice("output"));
    }

    Ok(drivers.swap_remove(index))
}

fn describe(
    host: &Host,
    device: &Device,
    config: &CpalStreamConfig,
    requested_buffer: Option<u32>,
) -> ActiveDevice {
    let id = device
        .id()
        .map_or_else(|_| "Unavailable".into(), |id| id.to_string());

    ActiveDevice {
        host: host.id().name().into(),
        name: device
            .description()
            .map_or_else(|_| id.clone(), |text| text.to_string()),
        id,
        sample_rate: config.sample_rate,
        channels: config.channels,
        buffer_frames: match config.buffer_size {
            BufferSize::Fixed(frames) => frames,
            BufferSize::Default => requested_buffer.unwrap_or(UNKNOWN_BUFFER_FRAMES),
        },
    }
}

// ▱▱▱▱▱ Formats ▱▱▱▱▱

fn output_format(
    host: &Host,
    device: &Device,
    request: FormatRequest,
) -> Result<(CpalStreamConfig, SampleFormat), AudioError> {
    let default = device.default_output_config()?;
    let native_rate = default.sample_rate();
    let supported = select_config(
        device.supported_output_configs()?,
        request.channels,
        default.channels(),
        request.sample_rate.unwrap_or(native_rate),
        native_rate,
    )
    .ok_or_else(|| AudioError::UnsupportedFormat("it offers no usable sample format".into()))?;

    // The JACK server sets one buffer size for everybody, so there is nothing to ask for.
    let buffer_size = match (supported.buffer_size(), request.buffer_frames) {
        (SupportedBufferSize::Range { min, max }, Some(frames)) if !is_jack(host) => {
            BufferSize::Fixed(frames.clamp(*min, *max))
        }
        _ => BufferSize::Default,
    };

    Ok((
        CpalStreamConfig {
            channels: supported.channels(),
            sample_rate: supported.sample_rate(),
            buffer_size,
        },
        supported.sample_format(),
    ))
}

/// How well a format carries the app's 32-bit floats; 0 cannot be played.
fn format_priority(format: SampleFormat) -> u8 {
    match format {
        SampleFormat::F32 => 10,
        SampleFormat::F64 => 9,
        SampleFormat::I64 | SampleFormat::U64 => 8,
        SampleFormat::I32 | SampleFormat::U32 => 7,
        SampleFormat::I24 | SampleFormat::U24 => 6,
        SampleFormat::I16 | SampleFormat::U16 => 5,
        SampleFormat::I8 | SampleFormat::U8 => 4,
        _ => 0,
    }
}

/// Picks the channel count, then the rate, then the best sample format.
fn select_config(
    configs: impl IntoIterator<Item = SupportedStreamConfigRange>,
    channels: Channels,
    native_channels: u16,
    wanted_rate: u32,
    native_rate: u32,
) -> Option<SupportedStreamConfig> {
    let mut configs: Vec<_> = configs
        .into_iter()
        .filter(|config| format_priority(config.sample_format()) > 0)
        .collect();
    let count = select_channels(
        configs.iter().map(SupportedStreamConfigRange::channels),
        channels,
        native_channels,
    )?;
    configs.retain(|config| config.channels() == count);

    let best = |rate: Option<u32>| {
        configs
            .iter()
            .filter(|config| rate.is_none_or(|rate| config.contains_rate(rate)))
            .max_by_key(|config| format_priority(config.sample_format()))
    };
    if let Some(config) = best(Some(wanted_rate)) {
        return Some(config.with_sample_rate(wanted_rate));
    }

    tracing::debug!("the device cannot run at {wanted_rate} Hz, using its own rate");
    best(None).map(|config| {
        let rate = native_rate.clamp(config.min_sample_rate(), config.max_sample_rate());
        config.with_sample_rate(rate)
    })
}

/// The device channel count that fits the app best.
fn select_channels(
    offered: impl Iterator<Item = u16> + Clone,
    wanted: Channels,
    native: u16,
) -> Option<u16> {
    let most = offered.clone().max()?;
    let at_least = |count: u16| offered.clone().filter(|found| *found >= count).min();

    Some(match wanted {
        Channels::Device => at_least(native).unwrap_or(most),
        // The smallest layout that holds every channel; one that is too small gets a mix.
        Channels::Exact(count) => at_least(count).unwrap_or(most),
        Channels::AtMost(count) => offered
            .clone()
            .filter(|found| *found <= count)
            .max()
            .or_else(|| at_least(1))
            .unwrap_or(most),
    })
}

// ▱▱▱▱▱ Streams ▱▱▱▱▱

/// Calls `$build` with the Rust type of a sample format.
macro_rules! with_sample_type {
    ($format:expr, $build:ident) => {
        match $format {
            SampleFormat::I8 => $build!(i8),
            SampleFormat::I16 => $build!(i16),
            SampleFormat::I24 => $build!(I24),
            SampleFormat::I32 => $build!(i32),
            SampleFormat::I64 => $build!(i64),
            SampleFormat::U8 => $build!(u8),
            SampleFormat::U16 => $build!(u16),
            SampleFormat::U24 => $build!(U24),
            SampleFormat::U32 => $build!(u32),
            SampleFormat::U64 => $build!(u64),
            SampleFormat::F32 => $build!(f32),
            SampleFormat::F64 => $build!(f64),
            other => {
                return Err(AudioError::UnsupportedFormat(other.to_string()));
            }
        }
    };
}

struct CpalOutput {
    host: Host,
    device: Device,
    config: CpalStreamConfig,
    format: SampleFormat,
    info: ActiveDevice,
    follows_default: bool,
}

impl OutputDevice for CpalOutput {
    fn info(&self) -> &ActiveDevice {
        &self.info
    }

    fn open(
        self: Box<Self>,
        mut feed: OutputFeed,
        events: EventSink,
    ) -> Result<Box<dyn RunningOutput>, AudioError> {
        let channels = usize::from(self.config.channels);
        let playing = Arc::new(Mutex::new(self.device.id().ok()));
        let on_error = report_errors(events);

        macro_rules! build {
            ($sample:ty) => {
                self.device.build_output_stream(
                    self.config,
                    move |data: &mut [$sample], info: &cpal::OutputCallbackInfo| {
                        let now = Instant::now();
                        let timestamp = info.timestamp();
                        let delay = timestamp.playback.duration_since(timestamp.callback);
                        feed.render(data, channels, now, delay);
                    },
                    on_error,
                    None,
                )
            };
        }
        let stream = with_sample_type!(self.format, build)?;
        stream.play()?;

        Ok(Box::new(CpalRunningOutput {
            _stream: stream,
            unreliable_rate: is_jack(&self.host),
            // JACK has one output, and asking for it again is pointless.
            follows_default: self.follows_default && !is_jack(&self.host),
            host: self.host,
            playing,
        }))
    }
}

struct CpalRunningOutput {
    _stream: Stream,
    host: Host,
    playing: Arc<Mutex<Option<DeviceId>>>,
    follows_default: bool,
    unreliable_rate: bool,
}

impl RunningOutput for CpalRunningOutput {
    fn default_changed(&mut self) -> bool {
        if !self.follows_default {
            return false;
        }
        let default = self
            .host
            .default_output_device()
            .and_then(|device| device.id().ok());

        match (default, &*self.playing.lock()) {
            (Some(default), Some(playing)) => default != *playing,
            _ => false,
        }
    }

    fn rate_is_unreliable(&self) -> bool {
        self.unreliable_rate
    }

    fn serves(&self, choice: &DeviceChoice) -> bool {
        // Only JACK has a default output that is always the same device.
        let is_jack = |host: &String| is_jack(&self.host) && host.eq_ignore_ascii_case("JACK");
        let is_playing = |id: &String| {
            let playing = self.playing.lock();
            playing
                .as_ref()
                .is_some_and(|playing| playing.to_string() == *id)
        };

        choice.host.as_ref().is_some_and(is_jack) && choice.device.as_ref().is_none_or(is_playing)
    }
}

struct CpalInput {
    device: Device,
    config: CpalStreamConfig,
    format: SampleFormat,
    info: ActiveDevice,
}

impl InputDevice for CpalInput {
    fn info(&self) -> &ActiveDevice {
        &self.info
    }

    fn open(
        self: Box<Self>,
        mut feed: InputFeed,
        events: EventSink,
    ) -> Result<Box<dyn RunningInput>, AudioError> {
        let channels = usize::from(self.config.channels);
        let on_error = report_errors(events);

        macro_rules! build {
            ($sample:ty) => {
                self.device.build_input_stream(
                    self.config,
                    move |data: &[$sample], info: &cpal::InputCallbackInfo| {
                        let now = Instant::now();
                        let timestamp = info.timestamp();
                        let delay = timestamp.callback.duration_since(timestamp.capture);
                        feed.capture(data, channels, now, delay);
                    },
                    on_error,
                    None,
                )
            };
        }
        let stream = with_sample_type!(self.format, build)?;
        stream.play()?;

        Ok(Box::new(CpalRunningInput {
            _stream: stream,
            unreliable_rate: self.info.host.eq_ignore_ascii_case("JACK"),
        }))
    }
}

struct CpalRunningInput {
    _stream: Stream,
    unreliable_rate: bool,
}

impl RunningInput for CpalRunningInput {
    fn rate_is_unreliable(&self) -> bool {
        self.unreliable_rate
    }
}

/// Turns CPAL's stream errors into events.
fn report_errors(mut events: EventSink) -> impl FnMut(cpal::Error) + Send + 'static {
    move |error| match error.kind() {
        ErrorKind::Xrun => events(DeviceEvent::Xrun),
        ErrorKind::RealtimeDenied => {
            tracing::warn!("the audio callback runs without real-time priority: {error}");
        }
        ErrorKind::DeviceChanged => events(DeviceEvent::Rerouted),
        ErrorKind::StreamInvalidated if let Some(rate) = jack_rate(&error.to_string()) => {
            events(DeviceEvent::RateChanged(rate));
        }
        _ => events(DeviceEvent::Failed(error.into())),
    }
}

/// The rate in CPAL's "JACK server changed sample rate to 44100 Hz".
///
/// CPAL calls such a stream invalid, but it keeps running. PipeWire's JACK server even sends
/// this for every new stream while another program holds the device at a rate other than
/// PipeWire's configured one, which is all it reports before a client runs. Opening the stream
/// again would only repeat that.
fn jack_rate(message: &str) -> Option<u32> {
    let (_, rest) = message.split_once("JACK server changed sample rate to ")?;

    rest.split_whitespace().next()?.parse().ok()
}

impl From<cpal::Error> for AudioError {
    fn from(error: cpal::Error) -> Self {
        let text = error.to_string();
        match error.kind() {
            ErrorKind::DeviceBusy => Self::DeviceBusy(text),
            ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated => Self::DeviceLost(text),
            ErrorKind::HostUnavailable => Self::HostNotFound(text),
            ErrorKind::PermissionDenied => Self::PermissionDenied(text),
            ErrorKind::UnsupportedConfig => Self::UnsupportedFormat(text),
            _ => Self::Backend(text),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "fixtures are valid by construction")]
mod tests {
    use super::*;

    fn range(channels: u16, format: SampleFormat, rates: (u32, u32)) -> SupportedStreamConfigRange {
        SupportedStreamConfigRange::new(
            channels,
            rates.0,
            rates.1,
            SupportedBufferSize::Unknown,
            format,
        )
    }

    const RATES: (u32, u32) = (44_100, 96_000);

    #[test]
    fn hosts_are_found_in_any_case() {
        for host in cpal::available_hosts() {
            assert_eq!(find_host_id(&host.name().to_uppercase()), Some(host));
            assert_eq!(find_host_id(&host.name().to_lowercase()), Some(host));
        }
        assert_eq!(find_host_id("not-a-real-host"), None);
    }

    #[test]
    fn floats_are_preferred_whatever_the_order() {
        let configs = [SampleFormat::U8, SampleFormat::I16, SampleFormat::F32]
            .map(|format| range(2, format, RATES));

        let selected = select_config(configs, Channels::Exact(2), 2, 48_000, 48_000).unwrap();

        assert_eq!(selected.sample_format(), SampleFormat::F32);
        assert_eq!(selected.sample_rate(), 48_000);
    }

    #[test]
    fn an_unsupported_rate_falls_back_to_the_devices_own() {
        let configs = [SampleFormat::I16, SampleFormat::F32].map(|format| range(2, format, RATES));

        let selected = select_config(configs, Channels::Exact(2), 2, 192_000, 48_000).unwrap();

        assert_eq!(selected.sample_format(), SampleFormat::F32);
        assert_eq!(selected.sample_rate(), 48_000);
    }

    #[test]
    fn channel_counts_follow_the_request() {
        let select = |offered: &[u16], wanted, native| {
            select_channels(offered.iter().copied(), wanted, native)
        };

        assert_eq!(select(&[8, 4, 2], Channels::Exact(2), 8), Some(2));
        assert_eq!(select(&[8, 4], Channels::Exact(2), 8), Some(4));
        assert_eq!(select(&[1], Channels::Exact(2), 1), Some(1));
        assert_eq!(select(&[8, 4, 2], Channels::Device, 8), Some(8));
        assert_eq!(select(&[8, 4, 2], Channels::AtMost(6), 8), Some(4));
        assert_eq!(select(&[8, 4], Channels::AtMost(2), 8), Some(4));
        assert_eq!(select(&[], Channels::Device, 2), None);
    }

    #[test]
    fn the_jack_rate_is_read_from_the_error() {
        assert_eq!(
            jack_rate("JACK server changed sample rate to 44100 Hz"),
            Some(44_100)
        );
        assert_eq!(jack_rate("JACK server shut down: bye"), None);
    }
}
