//! Full mode: plays a whole file, whatever its size, with little memory.
//!
//! A thread of its own reads a few seconds ahead, decodes them where needed, and queues them for
//! the audio thread. So disks may be slow, and neither the file nor its decoded samples ever have
//! to fit into memory.

mod position;
mod reader;
mod renderer;

use std::{
    ops::Range,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
        mpsc::Sender,
    },
    thread::sleep,
    time::{Duration, Instant},
};

use parking_lot::Mutex;
use rtrb::RingBuffer;

#[cfg(feature = "analysis")]
use crate::analysis::{Visuals, VisualsConfig};
use crate::{
    backend::{Backend, cpal::CpalBackend},
    config::{Channels, DeviceChoice, Latency, SampleRate, StreamConfig},
    error::AudioError,
    level::Linear,
    source::{self, AudioSource, FileAccess, SourceFormat},
    stream::{AudioStream, AudioStreamBuilder, StreamController, StreamInfo},
};
use position::PositionTracker;
use reader::{Command, Reader};
use renderer::Renderer;

/// What the player's handle tells the audio thread.
pub(crate) struct Controls {
    playing: AtomicBool,
    gain: AtomicU32,
    /// Number of the latest seek; queues of earlier ones are out of date.
    seek: AtomicU64,
}

/// Plays one file or other [`AudioSource`].
///
/// ```no_run
/// use karat_audio::Player;
///
/// let player = Player::open("song.flac")?;
/// player.play();
/// player.wait();
/// # Ok::<(), karat_audio::AudioError>(())
/// ```
///
/// Dropping the player stops it.
pub struct Player {
    stream: AudioStream,
    controls: Arc<Controls>,
    commands: Sender<Command>,
    position: Mutex<PositionTracker>,
    error: Arc<Mutex<Option<AudioError>>>,
    format: SourceFormat,
    #[cfg(feature = "analysis")]
    visuals: Option<Visuals>,
}

impl Player {
    /// Opens a file, ready to [`play`](Self::play) on the default device.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, AudioError> {
        Self::builder().open(path)
    }

    pub fn builder() -> PlayerBuilder {
        PlayerBuilder::default()
    }

    /// Plays, or carries on after [`pause`](Self::pause). A player that has finished starts over.
    pub fn play(&self) {
        if self.is_finished() {
            self.seek(Duration::ZERO);
        }
        self.controls.playing.store(true, Ordering::Release);
    }

    pub fn pause(&self) {
        self.controls.playing.store(false, Ordering::Release);
    }

    /// Whether it plays, or will once a device is there.
    pub fn is_playing(&self) -> bool {
        self.controls.playing.load(Ordering::Acquire) && !self.is_finished()
    }

    /// Continues at this time, or at the end if that is earlier.
    pub fn seek(&self, time: Duration) {
        let frame = self.frame_at(time);
        let id = self.position.lock().seek_to(frame);
        self.controls.seek.store(id, Ordering::Release);
        self.send(Command::Seek { id, frame });
    }

    /// Repeats a part, without a gap, until it is changed. `None` plays to the end.
    ///
    /// Repeating starts when the end of the part is reached, so nothing happens if that has been
    /// played already.
    pub fn set_loop(&self, part: Option<Range<Duration>>) -> Result<(), AudioError> {
        let part = part.map(|part| self.frame_at(part.start)..self.frame_at(part.end));
        if part.as_ref().is_some_and(Range::is_empty) {
            return Err(AudioError::InvalidConfig(
                "a repeated part has to end after it starts".into(),
            ));
        }
        self.send(Command::Loop(part));

        Ok(())
    }

    /// Repeats everything, without a gap.
    pub fn repeat(&self, repeat: bool) {
        self.send(Command::Loop(repeat.then_some(0..u64::MAX)));
    }

    /// Sets the volume. The change is smooth.
    pub fn set_gain(&self, gain: Linear<f32>) {
        if gain.is_finite() {
            let gain = gain.max(Linear::SILENCE).get();
            self.controls.gain.store(gain.to_bits(), Ordering::Relaxed);
        }
    }

    pub fn gain(&self) -> Linear<f32> {
        Linear::new(f32::from_bits(self.controls.gain.load(Ordering::Relaxed)))
    }

    /// What is heard right now.
    pub fn position(&self) -> Duration {
        let heard = self
            .stream
            .output_clock()
            .heard_engine_frame(Instant::now());
        let frame = self.position.lock().at(heard);

        self.time_of(frame)
    }

    /// Length of the file. `None` when it does not say; damaged files can state a wrong one.
    pub fn duration(&self) -> Option<Duration> {
        self.format.frames.map(|frames| self.time_of(frames))
    }

    /// Whether the end has been heard.
    pub fn is_finished(&self) -> bool {
        let heard = self
            .stream
            .output_clock()
            .heard_engine_frame(Instant::now());

        self.position.lock().finished(heard)
    }

    /// Why the file could not be read to its end.
    pub fn error(&self) -> Option<AudioError> {
        self.error.lock().clone()
    }

    pub fn format(&self) -> SourceFormat {
        self.format
    }

    /// The stream the player uses, to change devices and to ask how it goes.
    pub fn stream(&self) -> &StreamController {
        &self.stream
    }

    /// Takes the live waveform and mel data asked for with [`PlayerBuilder::visuals`]. It can
    /// be taken once, and moved to another thread.
    #[cfg(feature = "analysis")]
    pub fn take_visuals(&mut self) -> Option<Visuals> {
        self.visuals.take()
    }

    /// Waits until the end has been heard. Returns at once when nothing plays.
    pub fn wait(&self) {
        while self.is_playing() {
            sleep(Duration::from_millis(20));
        }
    }

    fn frame_at(&self, time: Duration) -> u64 {
        let frame = time.as_nanos() * u128::from(self.format.sample_rate) / 1_000_000_000;
        u64::try_from(frame).unwrap_or(u64::MAX)
    }

    fn time_of(&self, frame: u64) -> Duration {
        Duration::from_secs_f64(frame as f64 / f64::from(self.format.sample_rate))
    }

    fn send(&self, command: Command) {
        if self.commands.send(command).is_err() {
            tracing::warn!("the thread that reads the audio file has ended");
        }
    }
}

/// Settles how a [`Player`] reads and where it plays.
pub struct PlayerBuilder {
    stream: AudioStreamBuilder,
    config: StreamConfig,
    access: FileAccess,
    read_ahead: Duration,
    #[cfg(feature = "analysis")]
    visuals: Option<VisualsConfig>,
}

impl Default for PlayerBuilder {
    fn default() -> Self {
        Self {
            stream: AudioStreamBuilder::default(),
            config: StreamConfig::default(),
            access: FileAccess::default(),
            read_ahead: Duration::from_secs(2),
            #[cfg(feature = "analysis")]
            visuals: None,
        }
    }
}

impl PlayerBuilder {
    /// Adds a device to play on. The first one is preferred, the others are tried in turn.
    pub fn output(mut self, device: DeviceChoice) -> Self {
        self.config.outputs.push(device);
        self
    }

    pub fn latency(mut self, latency: Latency) -> Self {
        self.config.latency = latency;
        self
    }

    pub fn file_access(mut self, access: FileAccess) -> Self {
        self.access = access;
        self
    }

    /// How much audio to keep ready. More of it survives slower disks, and takes more memory:
    /// about 350 kB per second in CD quality.
    pub fn read_ahead(mut self, time: Duration) -> Self {
        self.read_ahead = time;
        self
    }

    /// Computes live waveform and mel data, see [`Player::take_visuals`].
    #[cfg(feature = "analysis")]
    pub fn visuals(mut self, config: VisualsConfig) -> Self {
        self.visuals = Some(config);
        self
    }

    pub fn on_state(mut self, listener: impl FnMut(&StreamInfo) + Send + 'static) -> Self {
        self.stream = self.stream.on_state(listener);
        self
    }

    pub fn open(self, path: impl AsRef<Path>) -> Result<Player, AudioError> {
        let source = source::open(path, self.access)?;
        self.start(source)
    }

    /// Plays audio of your own making instead of a file.
    pub fn start(self, source: Box<dyn AudioSource>) -> Result<Player, AudioError> {
        self.start_on(CpalBackend, source)
    }

    pub(crate) fn start_on(
        self,
        backend: impl Backend,
        source: Box<dyn AudioSource>,
    ) -> Result<Player, AudioError> {
        let format = source.format();
        let channels = u16::try_from(format.channels)
            .map_err(|_| AudioError::UnsupportedFile("it has too many channels".into()))?;
        // The stream runs at the file's own rate and channels; the stream converts them for the
        // device, whichever that is.
        let config = StreamConfig {
            sample_rate: SampleRate::Fixed(format.sample_rate),
            channels: Channels::Exact(channels),
            ..self.config
        };

        let controls = Arc::new(Controls {
            playing: AtomicBool::new(false),
            gain: AtomicU32::new(1.0_f32.to_bits()),
            seek: AtomicU64::new(0),
        });
        let error = Arc::new(Mutex::new(None));
        let (commands, queues) = Reader::spawn(source, self.read_ahead, Arc::clone(&error))?;
        let (anchors, anchor_consumer) = RingBuffer::new(256);
        let renderer = Renderer::new(Arc::clone(&controls), queues, anchors);

        #[cfg(feature = "analysis")]
        let (tap, mut visuals) = self.visuals.map(Visuals::new).transpose()?.unzip();
        #[cfg(feature = "analysis")]
        let renderer = renderer.with_tap(tap);

        let stream = self.stream.config(config).start_on(backend, || renderer)?;
        #[cfg(feature = "analysis")]
        if let Some(visuals) = &mut visuals {
            visuals.follow(Arc::clone(stream.output_clock()));
        }

        Ok(Player {
            stream,
            controls,
            commands,
            position: Mutex::new(PositionTracker::new(anchor_consumer)),
            error,
            format,
            #[cfg(feature = "analysis")]
            visuals,
        })
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "a failure to set up a test is a failure of the test"
)]
mod tests;
