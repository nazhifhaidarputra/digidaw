//! Which devices to use, in which format, and when to try failing ones again.

use std::time::Duration;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A device to open. An empty choice follows the system default.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DeviceChoice {
    /// Name of the audio host, such as `ALSA` or `WASAPI`. `None` is the system's default host
    /// for an output, and the host of the output for an input.
    pub host: Option<String>,
    /// Id of the device, as [`devices`](crate::devices) lists it. `None` follows the default
    /// device of the host.
    pub device: Option<String>,
}

impl DeviceChoice {
    /// The default device, followed when the user changes it.
    pub fn system_default() -> Self {
        Self::default()
    }

    /// The default device of the host called `name`.
    pub fn on_host(name: impl Into<String>) -> Self {
        Self {
            host: Some(name.into()),
            device: None,
        }
    }

    /// The device with this id.
    pub fn device(id: impl Into<String>) -> Self {
        Self {
            host: None,
            device: Some(id.into()),
        }
    }
}

/// How many channels the app works with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum Channels {
    /// As many as the device is laid out for.
    #[default]
    Device,
    /// Always this many. A device with another count gets a mix of them, see [`ChannelMap`].
    Exact(u16),
    /// As many as the device offers, up to this many.
    AtMost(u16),
}

/// Which channel of the app each output channel of the device plays.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ChannelMap {
    /// Channels keep their number. Mono plays on the first two; spare device channels stay
    /// silent; channels the device lacks are mixed into the ones it has.
    #[default]
    Auto,
    /// One entry per device channel: the channel of the app it plays, or `None` for silence.
    Custom(Vec<Option<u16>>),
}

/// Sample rate the app renders at. The device's own rate is bridged by resampling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SampleRate {
    /// The device's rate, so nothing is resampled. It changes with the device.
    #[default]
    Device,
    /// Always this rate.
    Fixed(u32),
}

/// How much rendered audio waits for the device. A longer queue survives longer hiccups; a
/// shorter one reacts faster.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum Latency {
    /// Eight blocks, at least 4096 frames, kept about half full to nearly full.
    #[default]
    Balanced,
    /// Two blocks or device buffers, whichever is longer. For live playing on a fast machine.
    Low,
    /// At least this many frames.
    Frames(u32),
}

/// Input to open beside the output.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct InputConfig {
    /// Devices in order of preference; empty follows the default input. When none opens, the
    /// output plays on without input.
    pub devices: Vec<DeviceChoice>,
    pub channels: Channels,
}

/// When to try a failing device again, and when to move on to the next choice.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RetryPolicy {
    /// Pause after the first failure. It doubles with every further one.
    pub initial_delay: Duration,
    pub max_delay: Duration,
    /// Failures in a row before the next device in the list is tried. The last one is retried
    /// for good. A device that is missing is skipped at once.
    pub attempts: u32,
    /// How long a stream has to run for its device to count as working again.
    pub stable_after: Duration,
    /// Pause between closing a device and opening it with new settings.
    pub release_pause: Duration,
    /// A device that asks for less than half of the audio it should, for this long, is stuck.
    pub stall_timeout: Duration,
    /// Pause before a stuck device is opened again. PipeWire resets a sound card that failed
    /// once nothing has used it for five seconds.
    pub stall_pause: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            initial_delay: Duration::from_secs(2),
            max_delay: Duration::from_secs(10),
            attempts: 3,
            stable_after: Duration::from_secs(10),
            release_pause: Duration::from_millis(500),
            stall_timeout: Duration::from_secs(3),
            stall_pause: Duration::from_secs(6),
        }
    }
}

impl RetryPolicy {
    /// Pause after `failures` failures in a row.
    pub fn delay(&self, failures: u32) -> Duration {
        let doublings = failures.saturating_sub(1).min(16);
        self.initial_delay
            .saturating_mul(1 << doublings)
            .min(self.max_delay)
    }
}

/// Everything about a stream that can change while it runs.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct StreamConfig {
    /// Output devices in order of preference; empty is the system default.
    pub outputs: Vec<DeviceChoice>,
    /// Channels the app renders.
    pub channels: Channels,
    pub channel_map: ChannelMap,
    /// Rate to open the device at, when it can. `None` uses the device's own.
    pub device_rate: Option<u32>,
    /// Frames per device callback to ask for. `None` leaves it to the device.
    pub device_buffer: Option<u32>,
    pub input: Option<InputConfig>,
    pub sample_rate: SampleRate,
    /// Frames the app renders at a time.
    pub block_frames: usize,
    pub latency: Latency,
    pub retry: RetryPolicy,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            outputs: Vec::new(),
            channels: Channels::default(),
            channel_map: ChannelMap::default(),
            device_rate: None,
            device_buffer: None,
            input: None,
            sample_rate: SampleRate::default(),
            block_frames: 512,
            latency: Latency::default(),
            retry: RetryPolicy::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RetryPolicy;

    #[test]
    fn retry_delays_double_up_to_the_maximum() {
        let policy = RetryPolicy::default();
        let seconds: Vec<_> = (1..=5).map(|n| policy.delay(n).as_secs()).collect();

        assert_eq!(seconds, [2, 4, 8, 10, 10]);
        assert_eq!(policy.delay(u32::MAX), policy.max_delay);
    }
}
