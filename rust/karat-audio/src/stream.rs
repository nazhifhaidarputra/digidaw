//! Stream mode: the app renders audio block by block, and the stream takes care of the device.

use std::{
    ops::Deref,
    sync::{
        Arc,
        mpsc::{Sender, channel},
    },
    thread::{Builder, JoinHandle},
};

use parking_lot::Mutex;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use crate::output::StreamStats;
use crate::{
    audio_thread,
    backend::{Backend, cpal::CpalBackend},
    clock::{InputClock, OutputClock},
    config::{Channels, DeviceChoice, InputConfig, Latency, SampleRate, StreamConfig},
    error::AudioError,
    input::InputBlock,
    supervisor::{Message, Supervisor},
};

// ▱▱▱▱▱ What the app implements ▱▱▱▱▱

/// Renders audio. It is built on the audio thread, never leaves it, and outlives every change of
/// device, so it needs neither `Send` nor locks.
///
/// Closures of the shape of [`process`](Self::process) are processors too:
///
/// ```no_run
/// use karat_audio::{AudioStream, BlockTime, InputBlock};
///
/// let stream = AudioStream::builder().start(|| {
///     let mut phase = 0.0_f32;
///     move |_input: InputBlock<'_>, output: &mut [f32], time: BlockTime| {
///         for frame in output.chunks_exact_mut(time.channels) {
///             phase = (phase + 440.0 / time.sample_rate as f32).fract();
///             frame.fill((phase * std::f32::consts::TAU).sin() * 0.1);
///         }
///     }
/// })?;
/// # Ok::<(), karat_audio::AudioError>(())
/// ```
pub trait AudioProcessor {
    /// Called before the first block, and again whenever a stream starts with a device or gets
    /// another input. May allocate.
    fn prepare(&mut self, _format: &StreamFormat) {}

    /// Fills `output`, one block of interleaved samples. Must not wait, lock, or allocate.
    /// Samples outside -1.0 to 1.0 are clipped, and NaN plays as silence.
    fn process(&mut self, input: InputBlock<'_>, output: &mut [f32], time: BlockTime);
}

impl<F> AudioProcessor for F
where
    F: FnMut(InputBlock<'_>, &mut [f32], BlockTime),
{
    fn process(&mut self, input: InputBlock<'_>, output: &mut [f32], time: BlockTime) {
        self(input, output, time);
    }
}

/// What a processor renders, until the next [`prepare`](AudioProcessor::prepare).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct StreamFormat {
    pub sample_rate: u32,
    /// Channels interleaved in the output.
    pub channels: usize,
    /// Channels interleaved in the input; 0 without one.
    pub input_channels: usize,
    pub block_frames: usize,
}

/// Which block is being rendered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockTime {
    /// Frames rendered before this block since the stream was created. Restarting the device
    /// does not reset it. [`OutputClock::heard_engine_frame`] tells which one is heard now.
    pub frame: u64,
    pub sample_rate: u32,
    pub channels: usize,
    /// Rendered ahead to fill the queue, before the device asks for anything. How long such a
    /// block takes says nothing about the load.
    pub prefill: bool,
}

// ▱▱▱▱▱ What the app can ask ▱▱▱▱▱

/// A device a stream has open.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ActiveDevice {
    pub host: String,
    pub id: String,
    pub name: String,
    /// Rate the device runs at, which the app's own is converted to.
    pub sample_rate: u32,
    pub channels: u16,
    /// Frames per callback asked for. Some systems use another size.
    pub buffer_frames: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreamState {
    /// A device is being opened.
    Starting,
    Running,
    /// No device plays. The next attempt follows on its own.
    Retrying {
        reason: AudioError,
    },
    /// The stream has ended for good.
    Stopped,
}

/// Why a stream plays on another device than the one it should.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fallback {
    /// The first choice.
    pub wanted: DeviceChoice,
    /// What was wrong with it.
    pub reason: AudioError,
}

/// What a stream is doing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamInfo {
    pub state: StreamState,
    /// Device that plays, or played last.
    pub output: Option<ActiveDevice>,
    /// Device that is being recorded from.
    pub input: Option<ActiveDevice>,
    /// Why the input that was asked for is not open.
    pub input_error: Option<AudioError>,
    /// Set while a later choice of [`StreamConfig::outputs`] plays. The stream stays on it, even
    /// when the first choice comes back, until [`StreamController::retry_devices`] or a
    /// configuration that changes more than the input.
    pub fallback: Option<Fallback>,
    pub format: Option<StreamFormat>,
}

impl StreamInfo {
    pub(crate) fn new() -> Self {
        Self {
            state: StreamState::Starting,
            output: None,
            input: None,
            input_error: None,
            fallback: None,
            format: None,
        }
    }
}

/// Called with every change, on the thread that watches the device. It may take its time, but
/// the stream cannot recover from a failure meanwhile.
pub type StateListener = Box<dyn FnMut(&StreamInfo) + Send>;

/// State shared by the handles of a stream and the thread that supervises it.
pub(crate) struct Shared {
    pub config: Mutex<StreamConfig>,
    pub info: Mutex<StreamInfo>,
    pub stats: Arc<StreamStats>,
    pub output_clock: Arc<OutputClock>,
    pub input_clock: Arc<InputClock>,
}

/// Controls a stream from any thread. Clones control the same stream.
#[derive(Clone)]
pub struct StreamController {
    shared: Arc<Shared>,
    messages: Sender<Message>,
}

impl StreamController {
    pub fn config(&self) -> StreamConfig {
        self.shared.config.lock().clone()
    }

    /// Changes the settings. The stream restarts with them right away, unless nothing changed.
    /// Changing only the input does not interrupt the output.
    ///
    /// ```no_run
    /// # use karat_audio::{AudioError, AudioStream, DeviceChoice};
    /// # fn choose(stream: &AudioStream) -> Result<(), AudioError> {
    /// stream.configure(|config| config.outputs = vec![DeviceChoice::on_host("JACK")])
    /// # }
    /// ```
    pub fn configure(&self, change: impl FnOnce(&mut StreamConfig)) -> Result<(), AudioError> {
        let mut config = self.shared.config.lock();
        let mut changed = config.clone();
        change(&mut changed);
        validate(&changed)?;
        if changed == *config {
            return Ok(());
        }
        *config = changed;

        self.messages
            .send(Message::Configured)
            .map_err(|_| AudioError::Stopped)
    }

    /// Opens the devices again, starting from the first choice. Brings the stream back after a
    /// [`Fallback`].
    pub fn retry_devices(&self) -> Result<(), AudioError> {
        self.messages
            .send(Message::RetryDevices)
            .map_err(|_| AudioError::Stopped)
    }

    pub fn info(&self) -> StreamInfo {
        self.shared.info.lock().clone()
    }

    pub fn stats(&self) -> &Arc<StreamStats> {
        &self.shared.stats
    }

    /// Tells which rendered frame is heard now.
    pub fn output_clock(&self) -> &Arc<OutputClock> {
        &self.shared.output_clock
    }

    /// Tells when an input frame was captured.
    pub fn input_clock(&self) -> &Arc<InputClock> {
        &self.shared.input_clock
    }
}

// ▱▱▱▱▱ The stream ▱▱▱▱▱

/// A running stream. It opens a device, feeds it from an [`AudioProcessor`], and keeps doing so
/// when devices disappear, change, or fail.
///
/// Dropping it ends the stream in the background; [`stop`](Self::stop) also waits for that.
pub struct AudioStream {
    controller: StreamController,
    supervisor: Option<JoinHandle<()>>,
}

impl AudioStream {
    pub fn builder() -> AudioStreamBuilder {
        AudioStreamBuilder::default()
    }

    /// A handle to control the stream from elsewhere.
    pub fn controller(&self) -> StreamController {
        self.controller.clone()
    }

    /// Closes the device, drops the processor on its own thread, and waits for both.
    pub fn stop(mut self) {
        let _ = self.controller.messages.send(Message::Stop);
        if let Some(supervisor) = self.supervisor.take()
            && supervisor.join().is_err()
        {
            tracing::error!("the thread that supervises the audio device panicked");
        }
    }
}

impl Deref for AudioStream {
    type Target = StreamController;

    fn deref(&self) -> &StreamController {
        &self.controller
    }
}

impl Drop for AudioStream {
    fn drop(&mut self) {
        let _ = self.controller.messages.send(Message::Stop);
    }
}

/// Settles what a stream plays and on what. Everything has a sensible default.
#[derive(Default)]
pub struct AudioStreamBuilder {
    config: StreamConfig,
    output_clock: Option<Arc<OutputClock>>,
    input_clock: Option<Arc<InputClock>>,
    listener: Option<StateListener>,
}

impl AudioStreamBuilder {
    /// Replaces every setting made so far.
    pub fn config(mut self, config: StreamConfig) -> Self {
        self.config = config;
        self
    }

    /// Adds a device to play on. The first one is preferred, the others are tried in turn.
    pub fn output(mut self, device: DeviceChoice) -> Self {
        self.config.outputs.push(device);
        self
    }

    /// Captures input beside the output.
    pub fn input(mut self, input: InputConfig) -> Self {
        self.config.input = Some(input);
        self
    }

    pub fn channels(mut self, channels: Channels) -> Self {
        self.config.channels = channels;
        self
    }

    pub fn sample_rate(mut self, sample_rate: SampleRate) -> Self {
        self.config.sample_rate = sample_rate;
        self
    }

    pub fn block_frames(mut self, frames: usize) -> Self {
        self.config.block_frames = frames;
        self
    }

    pub fn latency(mut self, latency: Latency) -> Self {
        self.config.latency = latency;
        self
    }

    /// Reports to clocks the app already has, instead of new ones.
    pub fn clocks(mut self, output: Arc<OutputClock>, input: Arc<InputClock>) -> Self {
        self.output_clock = Some(output);
        self.input_clock = Some(input);
        self
    }

    pub fn on_state(mut self, listener: impl FnMut(&StreamInfo) + Send + 'static) -> Self {
        self.listener = Some(Box::new(listener));
        self
    }

    /// Starts the stream. `processor` runs once, on the audio thread, to build the processor.
    ///
    /// Returns before a device is open. A missing device is no error: the stream keeps looking
    /// for one, and [`StreamController::info`] tells how it goes.
    pub fn start<P, F>(self, processor: F) -> Result<AudioStream, AudioError>
    where
        P: AudioProcessor + 'static,
        F: FnOnce() -> P + Send + 'static,
    {
        self.start_on(CpalBackend, processor)
    }

    pub(crate) fn start_on<P, F>(
        self,
        backend: impl Backend,
        processor: F,
    ) -> Result<AudioStream, AudioError>
    where
        P: AudioProcessor + 'static,
        F: FnOnce() -> P + Send + 'static,
    {
        validate(&self.config)?;

        let shared = Arc::new(Shared {
            config: Mutex::new(self.config),
            info: Mutex::new(StreamInfo::new()),
            stats: Arc::default(),
            output_clock: self.output_clock.unwrap_or_default(),
            input_clock: self.input_clock.unwrap_or_default(),
        });
        let audio = audio_thread::spawn(
            processor,
            Arc::clone(&shared.output_clock),
            Arc::clone(&shared.stats),
        )?;

        let (messages, receiver) = channel();
        let supervisor = Supervisor::new(
            Box::new(backend),
            audio,
            Arc::clone(&shared),
            (messages.clone(), receiver),
            self.listener,
        );
        let supervisor = Builder::new()
            .name("karat-device".into())
            .spawn(move || supervisor.run())?;

        Ok(AudioStream {
            controller: StreamController { shared, messages },
            supervisor: Some(supervisor),
        })
    }
}

fn validate(config: &StreamConfig) -> Result<(), AudioError> {
    let invalid = |what: &str| Err(AudioError::InvalidConfig(what.into()));

    if config.block_frames == 0 {
        return invalid("a block needs at least one frame");
    }
    if config.sample_rate == SampleRate::Fixed(0) {
        return invalid("the sample rate is zero");
    }
    let no_channels = |channels| matches!(channels, Channels::Exact(0) | Channels::AtMost(0));
    if no_channels(config.channels)
        || config
            .input
            .as_ref()
            .is_some_and(|input| no_channels(input.channels))
    {
        return invalid("the channel count is zero");
    }

    Ok(())
}
