//! Live waveform and mel spectrogram data, to draw with whatever UI you have.
//!
//! The audio thread only copies its samples into a queue. A thread of its own computes messages
//! from them, and [`Visuals`] hands those out as numbers, each with the frame it belongs to. If
//! that thread cannot keep up, pictures lose a few frames, never the sound.

mod mel;

use std::{
    collections::VecDeque,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    thread::{Builder, sleep},
    time::{Duration, Instant},
};

use parking_lot::{Condvar, Mutex};
use rtrb::{Consumer, Producer, RingBuffer};

use crate::{
    clock::OutputClock,
    error::AudioError,
    level::{Db, Linear},
    stream::BlockTime,
};
use mel::MelAnalyzer;
pub use mel::MelConfig;

/// Samples that wait for the worker at most; about a second of stereo at 96 kHz.
const QUEUE_SAMPLES: usize = 1 << 18;
const QUEUE_BLOCKS: usize = 4_096;
/// How often the worker looks for new samples.
const POLL: Duration = Duration::from_millis(5);

/// Which data to compute.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisualsConfig {
    /// Frames summed up in one [`WaveformChunk`]; `None` computes no waveform.
    pub waveform: Option<usize>,
    /// `None` computes no spectrogram.
    pub mel: Option<MelConfig>,
    /// Messages kept for a reader that is slow. The oldest are dropped first.
    pub backlog: usize,
}

impl Default for VisualsConfig {
    fn default() -> Self {
        Self {
            waveform: Some(512),
            mel: Some(MelConfig::default()),
            backlog: 1_024,
        }
    }
}

/// One piece of data to draw.
#[derive(Clone, Debug, PartialEq)]
pub enum VisualMessage {
    Waveform(WaveformChunk),
    Mel(MelFrame),
}

impl VisualMessage {
    /// Rendered frame it shows, as [`OutputClock::heard_engine_frame`] counts them.
    pub fn frame(&self) -> u64 {
        match self {
            Self::Waveform(chunk) => chunk.frame,
            Self::Mel(mel) => mel.frame,
        }
    }
}

/// Lowest and highest sample of a stretch of audio.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extent {
    pub min: f32,
    pub max: f32,
}

impl Extent {
    /// The larger distance from zero.
    pub fn peak(self) -> Linear<f32> {
        Linear::new(self.max.abs().max(self.min.abs()))
    }
}

/// The outline of a short stretch of audio, for drawing a waveform.
#[derive(Clone, Debug, PartialEq)]
pub struct WaveformChunk {
    /// Rendered frame it starts at.
    pub frame: u64,
    /// Frames it covers.
    pub frames: usize,
    pub sample_rate: u32,
    channels: Vec<Extent>,
}

impl WaveformChunk {
    /// One entry per channel, in sample values from -1.0 to 1.0.
    pub fn linear(&self) -> &[Extent] {
        &self.channels
    }

    /// The peak of each channel in decibels, not below `floor`.
    pub fn db(&self, floor: Db<f32>) -> impl ExactSizeIterator<Item = Db<f32>> + '_ {
        self.channels
            .iter()
            .map(move |channel| channel.peak().to_db(floor))
    }
}

/// One column of a mel spectrogram: how loud each band is, from low to high.
#[derive(Clone, Debug, PartialEq)]
pub struct MelFrame {
    /// Rendered frame in the middle of the audio it was computed from.
    pub frame: u64,
    pub sample_rate: u32,
    bands: Vec<Linear<f32>>,
}

impl MelFrame {
    /// Amplitude per band. A sine of full scale reads about 1.0 in its band.
    pub fn linear(&self) -> &[Linear<f32>] {
        &self.bands
    }

    /// Level per band in decibels, not below `floor`.
    pub fn db(&self, floor: Db<f32>) -> impl ExactSizeIterator<Item = Db<f32>> + '_ {
        self.bands.iter().map(move |band| band.to_db(floor))
    }
}

/// Copies rendered audio to the worker. Write to it from
/// [`AudioProcessor::process`](crate::AudioProcessor::process).
pub struct VisualTap {
    samples: Producer<f32>,
    blocks: Producer<Block>,
}

/// Describes samples in the queue.
#[derive(Clone, Copy, Debug)]
struct Block {
    time: BlockTime,
    samples: usize,
}

impl VisualTap {
    /// Passes on one interleaved block, or nothing when the worker is behind. Real-time safe.
    pub fn write(&mut self, samples: &[f32], time: BlockTime) {
        if self.blocks.slots() == 0 {
            return;
        }
        let Ok(chunk) = self.samples.write_chunk_uninit(samples.len()) else {
            return;
        };
        chunk.fill_from_iter(samples.iter().copied());
        let _ = self.blocks.push(Block {
            time,
            samples: samples.len(),
        });
    }
}

/// Messages on their way to the reader. Neither end is the audio thread, so they may lock.
struct Outbox {
    messages: Mutex<VecDeque<VisualMessage>>,
    arrived: Condvar,
    backlog: usize,
    dropped: AtomicU64,
}

impl Outbox {
    fn push(&self, message: VisualMessage) {
        let mut messages = self.messages.lock();
        if messages.len() >= self.backlog {
            messages.pop_front();
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
        messages.push_back(message);
        self.arrived.notify_one();
    }
}

/// Receives live waveform and mel data. Dropping it ends the computation.
pub struct Visuals {
    outbox: Arc<Outbox>,
    clock: Option<Arc<OutputClock>>,
}

impl Visuals {
    /// Starts the worker. The tap goes to the audio thread, the other half to the UI.
    ///
    /// A [`Player`](crate::Player) does this for you.
    pub fn new(config: VisualsConfig) -> Result<(VisualTap, Self), AudioError> {
        let invalid = |what: &str| Err(AudioError::InvalidConfig(what.into()));
        if config.waveform == Some(0) {
            return invalid("a waveform chunk needs at least one frame");
        }
        if let Some(mel) = &config.mel {
            mel.validate()?;
        }

        let (samples, sample_consumer) = RingBuffer::new(QUEUE_SAMPLES);
        let (blocks, block_consumer) = RingBuffer::new(QUEUE_BLOCKS);
        let outbox = Arc::new(Outbox {
            messages: Mutex::default(),
            arrived: Condvar::new(),
            backlog: config.backlog.max(1),
            dropped: AtomicU64::new(0),
        });
        let mut worker = Worker {
            samples: sample_consumer,
            blocks: block_consumer,
            outbox: Arc::clone(&outbox),
            config,
            next_frame: 0,
            format: (0, 0),
            waveform: None,
            mel: None,
            scratch: Vec::new(),
        };
        Builder::new()
            .name("karat-visuals".into())
            .spawn(move || worker.run())?;

        Ok((
            VisualTap { samples, blocks },
            Self {
                outbox,
                clock: None,
            },
        ))
    }

    /// Lets [`heard`](Self::heard) follow what this clock says is heard. Use the one of the
    /// stream that the tap is in.
    pub fn follow(&mut self, clock: Arc<OutputClock>) {
        self.clock = Some(clock);
    }

    /// The next message whose audio has been heard. Call it for every picture until it returns
    /// `None`: the drawing then matches the sound. Without a playing stream everything counts as
    /// heard.
    pub fn heard(&mut self) -> Option<VisualMessage> {
        let heard = self
            .clock
            .as_ref()
            .and_then(|clock| clock.heard_engine_frame(Instant::now()));

        self.outbox
            .messages
            .lock()
            .pop_front_if(|message| heard.is_none_or(|heard| message.frame() <= heard))
    }

    /// The next message as soon as it is computed, up to a fraction of a second before its audio
    /// is heard.
    pub fn try_next(&mut self) -> Option<VisualMessage> {
        self.outbox.messages.lock().pop_front()
    }

    /// Like [`try_next`](Self::try_next), but waits for up to `timeout`.
    pub fn next_within(&mut self, timeout: Duration) -> Option<VisualMessage> {
        let mut messages = self.outbox.messages.lock();
        self.outbox
            .arrived
            .wait_while_for(&mut messages, |messages| messages.is_empty(), timeout);

        messages.pop_front()
    }

    /// Messages lost because they were not read in time.
    pub fn dropped(&self) -> u64 {
        self.outbox.dropped.load(Ordering::Relaxed)
    }
}

/// Computes messages from the samples of the tap.
struct Worker {
    samples: Consumer<f32>,
    blocks: Consumer<Block>,
    outbox: Arc<Outbox>,
    config: VisualsConfig,
    /// Frame that follows the last block, if none was dropped.
    next_frame: u64,
    /// Sample rate and channel count the analyzers were made for.
    format: (u32, usize),
    waveform: Option<WaveformAnalyzer>,
    mel: Option<MelAnalyzer>,
    scratch: Vec<f32>,
}

impl Worker {
    fn run(&mut self) {
        // The other owner is the reader; when it is gone, nobody wants the messages.
        while Arc::strong_count(&self.outbox) > 1 {
            let abandoned = self.blocks.is_abandoned();
            match self.blocks.pop() {
                Ok(block) => self.analyze(block),
                Err(_) if abandoned => return,
                Err(_) => sleep(POLL),
            }
        }
    }

    fn analyze(&mut self, block: Block) {
        let Ok(chunk) = self.samples.read_chunk(block.samples) else {
            return;
        };
        self.scratch.clear();
        self.scratch.extend(chunk);

        let time = block.time;
        let format = (time.sample_rate, time.channels);
        if format != self.format || time.frame != self.next_frame {
            // What was collected does not continue here.
            self.format = format;
            self.start_over(time);
        }
        self.next_frame = time.frame + (block.samples / time.channels.max(1)) as u64;

        let mut send = |message| self.outbox.push(message);
        if let Some(waveform) = &mut self.waveform {
            waveform.push(&self.scratch, &mut send);
        }
        if let Some(mel) = &mut self.mel {
            mel.push(&self.scratch, &mut send);
        }
    }

    fn start_over(&mut self, time: BlockTime) {
        self.waveform = self
            .config
            .waveform
            .map(|frames| WaveformAnalyzer::new(frames, time));
        match (&mut self.mel, self.config.mel) {
            (Some(mel), _) if mel.fits(time) => mel.restart(time.frame),
            (mel, Some(config)) => *mel = Some(MelAnalyzer::new(config, time)),
            _ => {}
        }
    }
}

/// Finds the extents of each stretch of audio.
struct WaveformAnalyzer {
    chunk_frames: usize,
    sample_rate: u32,
    /// Frame the current chunk starts at, and how many it has.
    frame: u64,
    collected: usize,
    channels: Vec<Extent>,
}

impl WaveformAnalyzer {
    const NOTHING: Extent = Extent {
        min: f32::INFINITY,
        max: f32::NEG_INFINITY,
    };

    fn new(chunk_frames: usize, time: BlockTime) -> Self {
        Self {
            chunk_frames,
            sample_rate: time.sample_rate,
            frame: time.frame,
            collected: 0,
            channels: vec![Self::NOTHING; time.channels],
        }
    }

    fn push(&mut self, samples: &[f32], send: &mut impl FnMut(VisualMessage)) {
        for frame in samples.chunks_exact(self.channels.len()) {
            for (extent, sample) in self.channels.iter_mut().zip(frame) {
                extent.min = extent.min.min(*sample);
                extent.max = extent.max.max(*sample);
            }
            self.collected += 1;

            if self.collected == self.chunk_frames {
                send(VisualMessage::Waveform(WaveformChunk {
                    frame: self.frame,
                    frames: self.chunk_frames,
                    sample_rate: self.sample_rate,
                    channels: self.channels.clone(),
                }));
                self.frame += self.chunk_frames as u64;
                self.collected = 0;
                self.channels.fill(Self::NOTHING);
            }
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a failure to set up a test is a failure of the test"
)]
mod tests;
