//! Devices for tests, which can be busy, vanish, or change their rate on command.

use std::{
    sync::Arc,
    time::{Duration, Instant},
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

#[derive(Clone)]
pub(crate) struct FakeDevice {
    pub id: &'static str,
    /// Rate the device says it has.
    pub rate: u32,
    pub channels: u16,
    /// Fails to open with this, as long as it is set.
    pub error: Option<AudioError>,
    /// Reported right after it is opened, the way PipeWire's JACK server does.
    pub on_open: Option<DeviceEvent>,
    pub unreliable_rate: bool,
}

impl FakeDevice {
    pub fn new(id: &'static str, rate: u32, channels: u16) -> Self {
        Self {
            id,
            rate,
            channels,
            error: None,
            on_open: None,
            unreliable_rate: false,
        }
    }

    fn info(&self) -> ActiveDevice {
        ActiveDevice {
            host: "Fake".into(),
            id: self.id.into(),
            name: self.id.into(),
            sample_rate: self.rate,
            channels: self.channels,
            buffer_frames: 256,
        }
    }
}

struct OpenOutput {
    id: &'static str,
    channels: usize,
    feed: OutputFeed,
    events: EventSink,
}

struct OpenInput {
    channels: usize,
    feed: InputFeed,
    events: EventSink,
}

#[derive(Default)]
struct State {
    devices: Vec<FakeDevice>,
    default: Option<&'static str>,
    output: Option<OpenOutput>,
    input: Option<OpenInput>,
    opens: Vec<&'static str>,
    input_opens: Vec<&'static str>,
}

/// A handle to the fake machine; clones share it.
#[derive(Clone, Default)]
pub(crate) struct FakeSystem(Arc<Mutex<State>>);

impl FakeSystem {
    /// A machine with these devices, the first of which is the default.
    pub fn new(devices: impl IntoIterator<Item = FakeDevice>) -> Self {
        let system = Self::default();
        for device in devices {
            system.plug_in(device);
        }
        system
    }

    pub fn plug_in(&self, device: FakeDevice) {
        let mut state = self.0.lock();
        state.default.get_or_insert(device.id);
        state.devices.push(device);
    }

    pub fn set_default(&self, id: &'static str) {
        self.0.lock().default = Some(id);
    }

    /// Removes a device; if it plays, its stream reports so.
    pub fn unplug(&self, id: &str) {
        let events = {
            let mut state = self.0.lock();
            state.devices.retain(|device| device.id != id);
            if state.default == Some(id) {
                state.default = state.devices.first().map(|device| device.id);
            }
            state.output.take_if(|output| output.id == id)
        };
        if let Some(mut output) = events {
            (output.events)(DeviceEvent::Failed(AudioError::DeviceLost("gone".into())));
        }
    }

    /// Runs one callback of the open output and returns what it played, or nothing.
    pub fn play(&self, frames: usize) -> Vec<f32> {
        self.play_at(frames, Instant::now())
    }

    /// Runs one callback of the open output, as if at another time.
    pub fn play_at(&self, frames: usize, now: Instant) -> Vec<f32> {
        let mut state = self.0.lock();
        let Some(output) = &mut state.output else {
            return Vec::new();
        };
        let mut data = vec![0.0; frames * output.channels];
        output
            .feed
            .render(&mut data, output.channels, now, Duration::ZERO);
        data
    }

    /// Runs one callback of the open input.
    pub fn record(&self, samples: &[f32]) {
        self.record_at(samples, Instant::now());
    }

    /// Runs one callback of the open input, as if at another time.
    pub fn record_at(&self, samples: &[f32], now: Instant) {
        if let Some(input) = &mut self.0.lock().input {
            input
                .feed
                .capture(samples, input.channels, now, Duration::ZERO);
        }
    }

    /// Makes the open output report something.
    pub fn report(&self, event: DeviceEvent) {
        if let Some(output) = &mut self.0.lock().output {
            (output.events)(event);
        }
    }

    /// Makes the open input report that it failed.
    pub fn fail_input(&self, error: AudioError) {
        if let Some(input) = &mut self.0.lock().input {
            (input.events)(DeviceEvent::Failed(error));
        }
    }

    pub fn is_recording(&self) -> bool {
        self.0.lock().input.is_some()
    }

    pub fn playing(&self) -> Option<&'static str> {
        self.0.lock().output.as_ref().map(|output| output.id)
    }

    /// Every device that was opened for output, in order.
    pub fn opens(&self) -> Vec<&'static str> {
        self.0.lock().opens.clone()
    }

    /// Every device that was opened for input, in order.
    pub fn input_opens(&self) -> Vec<&'static str> {
        self.0.lock().input_opens.clone()
    }

    fn find(&self, choice: &DeviceChoice) -> Result<FakeDevice, AudioError> {
        let state = self.0.lock();
        let wanted = match &choice.device {
            Some(id) => id.as_str(),
            None => state.default.ok_or(AudioError::NoDevice("output"))?,
        };

        state
            .devices
            .iter()
            .find(|device| device.id == wanted)
            .cloned()
            .ok_or_else(|| AudioError::DeviceNotFound(wanted.into()))
    }

    fn end(&self, device: FakeDevice) -> FakeEnd {
        FakeEnd {
            info: device.info(),
            system: self.clone(),
            device,
            follows_default: false,
            is_input: false,
        }
    }
}

struct FakeEnd {
    system: FakeSystem,
    device: FakeDevice,
    info: ActiveDevice,
    follows_default: bool,
    is_input: bool,
}

impl Backend for FakeSystem {
    fn output(
        &mut self,
        choice: &DeviceChoice,
        _request: FormatRequest,
    ) -> Result<Box<dyn OutputDevice>, AudioError> {
        let device = self.find(choice)?;
        let mut end = self.end(device);
        end.follows_default = choice.device.is_none();
        Ok(Box::new(end))
    }

    fn input(
        &mut self,
        choice: &DeviceChoice,
        _channels: Channels,
        _output_host: &str,
    ) -> Result<Box<dyn InputDevice>, AudioError> {
        let device = self.find(choice)?;
        let mut end = self.end(device);
        end.is_input = true;
        Ok(Box::new(end))
    }
}

impl OutputDevice for FakeEnd {
    fn info(&self) -> &ActiveDevice {
        &self.info
    }

    fn open(
        self: Box<Self>,
        feed: OutputFeed,
        mut events: EventSink,
    ) -> Result<Box<dyn RunningOutput>, AudioError> {
        self.system.0.lock().opens.push(self.device.id);
        if let Some(error) = &self.device.error {
            return Err(error.clone());
        }
        if let Some(event) = &self.device.on_open {
            events(event.clone());
        }
        self.system.0.lock().output = Some(OpenOutput {
            id: self.device.id,
            channels: usize::from(self.device.channels),
            feed,
            events,
        });

        Ok(self)
    }
}

impl RunningOutput for FakeEnd {
    fn default_changed(&mut self) -> bool {
        let default = self.system.0.lock().default;
        self.follows_default && default.is_some_and(|id| id != self.device.id)
    }

    fn rate_is_unreliable(&self) -> bool {
        self.device.unreliable_rate
    }

    fn serves(&self, choice: &DeviceChoice) -> bool {
        choice.device.as_deref() == Some(self.device.id)
    }
}

impl InputDevice for FakeEnd {
    fn info(&self) -> &ActiveDevice {
        &self.info
    }

    fn open(
        self: Box<Self>,
        feed: InputFeed,
        mut events: EventSink,
    ) -> Result<Box<dyn RunningInput>, AudioError> {
        if let Some(event) = &self.device.on_open {
            events(event.clone());
        }
        let mut state = self.system.0.lock();
        state.input_opens.push(self.device.id);
        state.input = Some(OpenInput {
            channels: usize::from(self.device.channels),
            feed,
            events,
        });
        drop(state);

        Ok(self)
    }
}

impl RunningInput for FakeEnd {
    fn rate_is_unreliable(&self) -> bool {
        self.device.unreliable_rate
    }
}

impl Drop for FakeEnd {
    fn drop(&mut self) {
        let mut state = self.system.0.lock();
        if self.is_input {
            state.input = None;
        } else {
            state.output.take_if(|output| output.id == self.device.id);
        }
    }
}
