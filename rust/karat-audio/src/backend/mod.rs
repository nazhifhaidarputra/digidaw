//! What the supervisor needs from an audio system. CPAL implements it for real devices, and a
//! fake one lets tests unplug devices that do not exist.

pub(crate) mod cpal;
#[cfg(test)]
pub(crate) mod fake;

use crate::{
    config::{Channels, DeviceChoice},
    error::AudioError,
    output::{InputFeed, OutputFeed},
    stream::ActiveDevice,
};

/// Something a running device reports, from any thread.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum DeviceEvent {
    /// The system moved the stream to another device; it keeps playing.
    Rerouted,
    /// The device runs at another rate than it said when it was opened; it keeps playing.
    RateChanged(u32),
    /// The system dropped some audio.
    Xrun,
    /// The stream is dead.
    Failed(AudioError),
}

/// Receives the events of one device stream. Must not block: it runs on the callback's thread.
pub(crate) type EventSink = Box<dyn FnMut(DeviceEvent) + Send>;

/// What to ask an output device for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FormatRequest {
    pub channels: Channels,
    /// Rate to open the device at when it can; its own rate otherwise.
    pub sample_rate: Option<u32>,
    pub buffer_frames: Option<u32>,
}

pub(crate) trait Backend: Send + 'static {
    /// Finds an output device and settles its format, without opening it.
    fn output(
        &mut self,
        choice: &DeviceChoice,
        request: FormatRequest,
    ) -> Result<Box<dyn OutputDevice>, AudioError>;

    /// Finds an input device. A choice without a host looks on `output_host`.
    fn input(
        &mut self,
        choice: &DeviceChoice,
        channels: Channels,
        output_host: &str,
    ) -> Result<Box<dyn InputDevice>, AudioError>;
}

pub(crate) trait OutputDevice {
    fn info(&self) -> &ActiveDevice;

    /// Opens the device and starts playing from `feed`.
    fn open(
        self: Box<Self>,
        feed: OutputFeed,
        events: EventSink,
    ) -> Result<Box<dyn RunningOutput>, AudioError>;
}

/// An open output. Dropping it closes the device.
pub(crate) trait RunningOutput {
    /// Whether the system default moved to another device than the one that plays.
    fn default_changed(&mut self) -> bool;

    /// Whether the rate the device reported cannot be trusted and has to be measured.
    fn rate_is_unreliable(&self) -> bool;

    /// Whether `choice` surely leads to the device that plays, so that opening it again would
    /// change nothing.
    fn serves(&self, choice: &DeviceChoice) -> bool;
}

pub(crate) trait InputDevice {
    fn info(&self) -> &ActiveDevice;

    /// Opens the device and starts capturing into `feed`.
    fn open(
        self: Box<Self>,
        feed: InputFeed,
        events: EventSink,
    ) -> Result<Box<dyn RunningInput>, AudioError>;
}

/// An open input. Dropping it closes the device.
pub(crate) trait RunningInput {
    /// Whether the rate the device reported cannot be trusted and has to be measured.
    fn rate_is_unreliable(&self) -> bool;
}
