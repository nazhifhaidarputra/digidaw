//! The queue between the audio thread and the device callback.
//!
//! The callback only copies: it never waits, locks, or allocates. When the device changes its
//! rate the audio thread hands over a fresh queue, and the callback returns the old one, so that
//! its memory is freed elsewhere.

use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use cpal::{FromSample, SizedSample};
use rtrb::{Consumer, Producer, RingBuffer, chunks::ChunkError};

use crate::{
    clock::{InputClock, OutputClock},
    config::ChannelMap,
    rate::RateProbe,
};

/// Queues that can be under way to or from a callback at once.
const QUEUE_SLOTS: usize = 8;

/// Health of a stream, updated while it runs. Counters only grow.
#[derive(Debug, Default)]
pub struct StreamStats {
    pub(crate) underrun_samples: AtomicU64,
    pub(crate) input_overrun_frames: AtomicU64,
    pub(crate) input_underruns: AtomicU64,
    pub(crate) xruns: AtomicU64,
    pub(crate) device_frames: AtomicU64,
    /// Rates the callbacks measured; 0 before they settled on one.
    pub(crate) output_rate: AtomicU32,
    pub(crate) input_rate: AtomicU32,
    load: AtomicU32,
    input_drift_ppm: AtomicU32,
}

impl StreamStats {
    /// Samples the device played as silence because the app rendered too slowly.
    pub fn underrun_samples(&self) -> u64 {
        self.underrun_samples.load(Ordering::Relaxed)
    }

    /// Input frames thrown away because the app fell behind.
    pub fn input_overrun_frames(&self) -> u64 {
        self.input_overrun_frames.load(Ordering::Relaxed)
    }

    /// Blocks that got no input because it arrived too late.
    pub fn input_underruns(&self) -> u64 {
        self.input_underruns.load(Ordering::Relaxed)
    }

    /// Dropouts the audio system itself reported.
    pub fn xruns(&self) -> u64 {
        self.xruns.load(Ordering::Relaxed)
    }

    /// Share of its time the audio thread spent on the last block; above 1.0 it is too slow.
    pub fn load(&self) -> f32 {
        f32::from_bits(self.load.load(Ordering::Relaxed))
    }

    /// How much faster the input device's clock runs than the output's, in parts per million.
    pub fn input_drift_ppm(&self) -> f32 {
        f32::from_bits(self.input_drift_ppm.load(Ordering::Relaxed))
    }

    pub(crate) fn count_input_underrun(&self) {
        self.input_underruns.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn set_load(&self, load: f32) {
        self.load.store(load.to_bits(), Ordering::Relaxed);
    }

    pub(crate) fn set_input_drift(&self, ppm: f64) {
        self.input_drift_ppm
            .store((ppm as f32).to_bits(), Ordering::Relaxed);
    }
}

/// Rendered audio on its way to the device, interleaved in the app's channels.
pub(crate) type OutputQueue = Consumer<f32>;

/// The audio thread's end: sends queues to the callback and frees the ones it is done with.
pub(crate) struct QueueSender {
    queues: Producer<OutputQueue>,
    retired: Consumer<OutputQueue>,
}

impl QueueSender {
    /// Makes the callback play `queue` from its next buffer on, dropping what is left of the
    /// one before.
    pub fn send(&mut self, queue: OutputQueue) {
        while self.retired.pop().is_ok() {}

        if self.queues.push(queue).is_err() {
            tracing::warn!("the device callback has not taken its last output queues yet");
        }
    }
}

/// The callback's end: fills device buffers from the current queue.
pub(crate) struct OutputFeed {
    queues: Consumer<OutputQueue>,
    retired: Producer<OutputQueue>,
    current: Option<OutputQueue>,
    channels: usize,
    map: ChannelMap,
    clock: Arc<OutputClock>,
    stats: Arc<StreamStats>,
    rate: RateProbe,
}

/// Connects an audio thread with the callback of one device stream.
pub(crate) fn output_queue(
    channels: usize,
    map: ChannelMap,
    clock: Arc<OutputClock>,
    stats: Arc<StreamStats>,
) -> (QueueSender, OutputFeed) {
    let (queue_producer, queue_consumer) = RingBuffer::new(QUEUE_SLOTS);
    let (retired_producer, retired_consumer) = RingBuffer::new(QUEUE_SLOTS);

    (
        QueueSender {
            queues: queue_producer,
            retired: retired_consumer,
        },
        OutputFeed {
            queues: queue_consumer,
            retired: retired_producer,
            current: None,
            channels: channels.max(1),
            map,
            clock,
            stats,
            rate: RateProbe::default(),
        },
    )
}

impl OutputFeed {
    /// Fills one device buffer. Its first frame reaches the hardware `playback_delay` after
    /// `now`. Real-time safe.
    pub fn render<T>(
        &mut self,
        data: &mut [T],
        device_channels: usize,
        now: Instant,
        playback_delay: Duration,
    ) where
        T: SizedSample + FromSample<f32>,
    {
        self.take_new_queue();

        let device_channels = device_channels.max(1);
        let requested = data.len() / device_channels;
        let played = self.write(data, device_channels);

        self.stats
            .device_frames
            .fetch_add(requested as u64, Ordering::Relaxed);
        if let Some(rate) = self.rate.record(requested, now + playback_delay) {
            self.stats.output_rate.store(rate, Ordering::Relaxed);
        }
        self.clock.record_callback(now, played, playback_delay);
    }

    fn take_new_queue(&mut self) {
        while self.retired.slots() > 0 {
            let Ok(next) = self.queues.pop() else {
                return;
            };
            if let Some(old) = self.current.replace(next) {
                let _ = self.retired.push(old);
            }
            self.clock.restart();
        }
    }

    /// Copies what is queued and returns how many frames that was. The rest plays as silence.
    fn write<T>(&mut self, data: &mut [T], device_channels: usize) -> usize
    where
        T: SizedSample + FromSample<f32>,
    {
        let mut frames = data.chunks_exact_mut(device_channels);
        let wanted = frames.len();
        let mut played = 0;

        if let Some(queue) = &mut self.current {
            let available = (queue.slots() / self.channels).min(wanted);
            if let Ok(chunk) = queue.read_chunk(available * self.channels) {
                played = available;
                let (first, second) = chunk.as_slices();
                let queued = first
                    .chunks_exact(self.channels)
                    .chain(second.chunks_exact(self.channels));
                // Not the other way round: `zip` would take a device frame before it notices
                // that the queue is empty, and leave that frame unwritten.
                for (app, frame) in queued.zip(&mut frames) {
                    write_frame(frame, app, &self.map);
                }
                chunk.commit_all();
            }
        }

        for frame in &mut frames {
            frame.fill(T::from_sample(0.0));
        }
        // A buffer that ends within a frame is a bug of the backend; keep the rest silent.
        frames.into_remainder().fill(T::from_sample(0.0));

        let missing = (wanted - played) * self.channels;
        self.stats
            .underrun_samples
            .fetch_add(missing as u64, Ordering::Relaxed);

        played
    }
}

/// Spreads one frame of the app over the channels of the device.
#[inline(always)]
fn write_frame<T>(device: &mut [T], app: &[f32], map: &ChannelMap)
where
    T: SizedSample + FromSample<f32>,
{
    let to_device = |sample: f32| T::from_sample(sanitize(sample));

    match (map, app) {
        (ChannelMap::Custom(map), _) => {
            for (index, output) in device.iter_mut().enumerate() {
                let source = map.get(index).copied().flatten();
                let sample = source.and_then(|channel| app.get(usize::from(channel)));
                *output = to_device(sample.copied().unwrap_or(0.0));
            }
        }
        (ChannelMap::Auto, [mono]) => {
            for (index, output) in device.iter_mut().enumerate() {
                *output = to_device(if index < 2 { *mono } else { 0.0 });
            }
        }
        (ChannelMap::Auto, _) if app.len() <= device.len() => {
            for (index, output) in device.iter_mut().enumerate() {
                *output = to_device(app.get(index).copied().unwrap_or(0.0));
            }
        }
        // Too few device channels: each plays the average of the app channels that land on it.
        (ChannelMap::Auto, _) => {
            let count = device.len();
            for (index, output) in device.iter_mut().enumerate() {
                let sources = app.iter().skip(index).step_by(count);
                let shares = sources.len().max(1) as f32;
                *output = to_device(sources.sum::<f32>() / shares);
            }
        }
    }
}

/// Keeps a sample finite and within the range devices accept.
#[inline(always)]
fn sanitize(sample: f32) -> f32 {
    if sample.is_finite() {
        sample.clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

/// Queues whole frames with one bulk write. Returns `false` when not all of them fit.
#[inline]
pub(crate) fn push_frames(queue: &mut Producer<f32>, samples: &[f32], channels: usize) -> bool {
    let room = queue.slots() / channels * channels;
    let count = room.min(samples.len() / channels * channels);
    let Ok(chunk) = queue.write_chunk_uninit(count) else {
        return false;
    };

    chunk.fill_from_iter(samples.iter().copied()) == samples.len()
}

/// The input callback's end: queues what the device captured.
pub(crate) struct InputFeed {
    queue: Producer<f32>,
    clock: Arc<InputClock>,
    stats: Arc<StreamStats>,
    rate: RateProbe,
}

impl InputFeed {
    /// Connects an input callback with the audio thread, which gets the second value.
    pub fn new(
        rate: u32,
        channels: usize,
        clock: Arc<InputClock>,
        stats: Arc<StreamStats>,
    ) -> (Self, Consumer<f32>) {
        // Half a second absorbs any hiccup of the audio thread.
        let frames = (rate as usize / 2).max(4_096);
        let (queue, consumer) = RingBuffer::new(frames * channels);
        clock.reset(rate);
        stats.input_rate.store(0, Ordering::Relaxed);

        (
            Self {
                queue,
                clock,
                stats,
                rate: RateProbe::default(),
            },
            consumer,
        )
    }

    /// Queues one device buffer, whose first frame was captured `capture_delay` before `now`. A
    /// buffer that does not fit is dropped whole, so channels never shift. Real-time safe.
    pub fn capture<T>(
        &mut self,
        data: &[T],
        device_channels: usize,
        now: Instant,
        capture_delay: Duration,
    ) where
        T: SizedSample,
        f32: FromSample<T>,
    {
        let device_channels = device_channels.max(1);
        let frames = data.len() / device_channels;
        let samples = &data[..frames * device_channels];

        let queued = match self.queue.write_chunk_uninit(samples.len()) {
            Ok(chunk) => {
                chunk.fill_from_iter(
                    samples
                        .iter()
                        .map(|sample| <f32 as FromSample<T>>::from_sample_(*sample)),
                );
                frames
            }
            Err(ChunkError::TooFewSlots(_)) => {
                self.stats
                    .input_overrun_frames
                    .fetch_add(frames as u64, Ordering::Relaxed);
                0
            }
        };

        let captured_at = now.checked_sub(capture_delay).unwrap_or(now);
        if let Some(rate) = self.rate.record(frames, captured_at) {
            self.stats.input_rate.store(rate, Ordering::Relaxed);
        }
        self.clock.record_callback(now, queued, capture_delay);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(channels: usize, map: ChannelMap) -> (QueueSender, OutputFeed, Arc<StreamStats>) {
        let stats = Arc::new(StreamStats::default());
        let clock = Arc::new(OutputClock::new());
        let (sender, feed) = output_queue(channels, map, clock, Arc::clone(&stats));
        (sender, feed, stats)
    }

    /// Starts a new queue of `frames`.
    fn replace(sender: &mut QueueSender, frames: usize, channels: usize) -> Producer<f32> {
        let (producer, consumer) = RingBuffer::new(frames * channels);
        sender.send(consumer);
        producer
    }

    /// What a device of `device_channels` plays when the app queued `samples`.
    fn played(app_channels: usize, map: ChannelMap, samples: &[f32], device: usize) -> Vec<f32> {
        let (mut sender, mut feed, _) = feed(app_channels, map);
        let frames = samples.len() / app_channels;
        let mut queue = replace(&mut sender, frames, app_channels);
        assert!(push_frames(&mut queue, samples, app_channels));

        let mut output = vec![42.0_f32; frames * device];
        feed.render(&mut output, device, Instant::now(), Duration::ZERO);
        output
    }

    #[test]
    fn output_is_finite_and_in_range() {
        assert_eq!(played(2, ChannelMap::Auto, &[f32::NAN, 2.0], 2), [0.0, 1.0]);
    }

    #[test]
    fn quiet_samples_are_neither_quantized_nor_gated() {
        let quiet = [1.0e-6, -1.0e-6];
        assert_eq!(played(2, ChannelMap::Auto, &quiet, 2), quiet);
    }

    #[test]
    fn channels_are_matched_to_the_device() {
        let stereo = [0.25, -0.5];

        // More device channels than the app has: the spare ones are silent.
        assert_eq!(
            played(2, ChannelMap::Auto, &stereo, 6),
            [0.25, -0.5, 0.0, 0.0, 0.0, 0.0]
        );
        // Fewer: they are mixed.
        assert_eq!(played(2, ChannelMap::Auto, &stereo, 1), [-0.125]);
        assert_eq!(
            played(4, ChannelMap::Auto, &[0.2, 0.4, 0.6, 0.8], 2),
            [0.4, 0.6]
        );
        // Mono is heard on both sides.
        assert_eq!(played(1, ChannelMap::Auto, &[0.5], 4), [0.5, 0.5, 0.0, 0.0]);
        // A map decides for itself.
        let map = ChannelMap::Custom(vec![None, Some(1), Some(0), Some(9)]);
        assert_eq!(played(2, map, &stereo, 4), [0.0, -0.5, 0.25, 0.0]);
    }

    #[test]
    fn an_empty_queue_plays_silence_and_is_counted() {
        let (mut sender, mut feed, stats) = feed(2, ChannelMap::Auto);
        let mut queue = replace(&mut sender, 8, 2);
        assert!(push_frames(&mut queue, &[0.5, 0.5], 2));

        let mut output = [1.0_f32; 6];
        feed.render(&mut output, 2, Instant::now(), Duration::ZERO);

        assert_eq!(output, [0.5, 0.5, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(stats.underrun_samples(), 4);
    }

    #[test]
    fn a_buffer_that_ends_within_a_frame_does_not_shift_the_channels() {
        let (mut sender, mut feed, _) = feed(2, ChannelMap::Auto);
        let mut queue = replace(&mut sender, 8, 2);
        assert!(push_frames(&mut queue, &[0.25, -0.25, 0.5, -0.5], 2));

        let mut malformed = [1.0_f32; 1];
        feed.render(&mut malformed, 2, Instant::now(), Duration::ZERO);
        assert_eq!(malformed, [0.0]);

        let mut aligned = [0.0_f32; 4];
        feed.render(&mut aligned, 2, Instant::now(), Duration::ZERO);
        assert_eq!(aligned, [0.25, -0.25, 0.5, -0.5]);
    }

    #[test]
    fn a_new_queue_replaces_what_the_old_one_still_held() {
        let (mut sender, mut feed, _) = feed(1, ChannelMap::Auto);
        let mut old = replace(&mut sender, 4, 1);
        assert!(push_frames(&mut old, &[0.1; 4], 1));
        let mut output = [0.0_f32; 1];
        feed.render(&mut output, 1, Instant::now(), Duration::ZERO);

        let mut new = replace(&mut sender, 4, 1);
        assert!(push_frames(&mut new, &[0.9; 4], 1));
        feed.render(&mut output, 1, Instant::now(), Duration::ZERO);

        assert_eq!(output, [0.9]);
        assert_eq!(sender.retired.slots(), 1, "the old queue is handed back");
    }

    #[test]
    fn only_whole_frames_are_queued() {
        let (mut queue, mut consumer) = RingBuffer::new(5);

        assert!(!push_frames(&mut queue, &[0.1; 6], 2));
        assert_eq!(consumer.slots(), 4);
        while consumer.pop().is_ok() {}
        assert!(!push_frames(&mut queue, &[0.1], 2));
        assert_eq!(consumer.slots(), 0);
    }

    #[test]
    fn input_that_does_not_fit_is_dropped_whole() {
        let stats = Arc::new(StreamStats::default());
        let clock = Arc::new(InputClock::new());
        let (mut feed, consumer) = InputFeed::new(8_192, 1, clock, Arc::clone(&stats));

        feed.capture(&[0.5_f32; 4_000], 1, Instant::now(), Duration::ZERO);
        feed.capture(&[0.5_f32; 100], 1, Instant::now(), Duration::ZERO);

        assert_eq!(consumer.slots(), 4_000);
        assert_eq!(stats.input_overrun_frames(), 100);
    }
}
