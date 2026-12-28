//! Which frame is being heard, and when a frame was captured.
//!
//! Rendered audio waits in a queue, in the resampler, and in the device before it is heard, so
//! anything shown when it is *rendered* runs ahead of the sound. The device callbacks publish
//! here what they play and when it reaches the hardware, so pictures, playheads, and recordings
//! can line up with the sound.

use std::{
    hint::spin_loop,
    sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering, fence},
    time::{Duration, Instant},
};

use parking_lot::Mutex;

/// How the frames of one device stream map to engine frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutputEpoch {
    /// Engine frame rendered into the stream's first device frame.
    pub engine_frame: u64,
    /// Engine sample rate.
    pub dsp_rate: u32,
    /// Device sample rate.
    pub device_rate: u32,
    /// Device frames by which the rate bridge delays the engine output.
    pub bridge_delay_frames: u64,
}

/// Which device frame is playing now, published by the device callback.
///
/// The callback writes with atomics only. The epoch lock is taken by the DSP thread when it
/// attaches or detaches a stream and by the feedback relay, never by the callback or the render
/// loop.
pub struct OutputClock {
    origin: Instant,
    /// The latest callback: device frames consumed before it, frames it consumed (not
    /// counting underrun silence), and when its first frame reaches the hardware.
    latest: CallbackRecord,
    /// Device frames the stream consumed in total.
    consumed_frames: AtomicU64,
    /// Whether the attached stream has run a callback yet.
    started: AtomicBool,
    epoch: Mutex<Option<OutputEpoch>>,
}

impl Default for OutputClock {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputClock {
    /// A clock no stream drives yet. Pass it to
    /// [`AudioStreamBuilder::clocks`](crate::stream::AudioStreamBuilder::clocks).
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
            latest: CallbackRecord::default(),
            consumed_frames: AtomicU64::new(0),
            started: AtomicBool::new(false),
            epoch: Mutex::new(None),
        }
    }

    /// Starts counting a new device stream. Call before the stream runs its first callback.
    pub fn attach(&self, epoch: OutputEpoch) {
        self.started.store(false, Ordering::Release);
        self.consumed_frames.store(0, Ordering::Relaxed);
        *self.epoch.lock() = Some(epoch);
    }

    /// Stops mapping frames after the device stream was dropped.
    pub fn detach(&self) {
        *self.epoch.lock() = None;
        self.started.store(false, Ordering::Release);
    }

    /// Starts counting from zero again, when the callback moves on to a newly attached queue.
    /// Real-time safe.
    pub(crate) fn restart(&self) {
        self.started.store(false, Ordering::Release);
        self.consumed_frames.store(0, Ordering::Relaxed);
    }

    /// Records a device callback that consumed `frames` engine frames at `now`, whose first
    /// frame reaches the hardware `playback_delay` later. Real-time safe.
    pub fn record_callback(&self, now: Instant, frames: usize, playback_delay: Duration) {
        let first_frame = self.consumed_frames.load(Ordering::Relaxed);
        let playback_at = nanos_since(self.origin, now)
            .saturating_add(u64::try_from(playback_delay.as_nanos()).unwrap_or(u64::MAX));
        self.latest.publish(first_frame, frames as u64, playback_at);
        self.consumed_frames
            .store(first_frame + frames as u64, Ordering::Relaxed);
        self.started.store(true, Ordering::Release);
    }

    /// The engine frame being heard at `now`, or `None` while no stream is playing.
    pub fn heard_engine_frame(&self, now: Instant) -> Option<u64> {
        let epoch = (*self.epoch.lock())?;
        if !self.started.load(Ordering::Acquire) || epoch.device_rate == 0 {
            return None;
        }
        let (first_frame, frames, playback_at) = self.latest.read();

        // Frames before the latest callback's first one are still playing until it lands;
        // frames it has not received yet (an underrun) cannot be heard.
        let elapsed_nanos = i128::from(nanos_since(self.origin, now)) - i128::from(playback_at);
        let elapsed_frames = elapsed_nanos * i128::from(epoch.device_rate) / 1_000_000_000;
        let heard_device = (i128::from(first_frame) + elapsed_frames)
            .clamp(0, i128::from(first_frame + frames)) as u64;

        let heard_bridged = heard_device.saturating_sub(epoch.bridge_delay_frames);
        let heard_engine =
            u128::from(heard_bridged) * u128::from(epoch.dsp_rate) / u128::from(epoch.device_rate);
        Some(epoch.engine_frame + u64::try_from(heard_engine).unwrap_or(u64::MAX))
    }
}

/// The latest device callback, published with a seqlock so the callback never waits: the
/// device frames before it, its frame count, and when its first frame met the hardware, in
/// nanoseconds since the clock's origin.
#[derive(Default)]
struct CallbackRecord {
    /// Odd while the callback is writing.
    sequence: AtomicU64,
    first_frame: AtomicU64,
    frames: AtomicU64,
    at_nanos: AtomicU64,
}

impl CallbackRecord {
    /// Real-time safe; only the device callback publishes.
    fn publish(&self, first_frame: u64, frames: u64, at_nanos: u64) {
        let sequence = self.sequence.load(Ordering::Relaxed);
        self.sequence
            .store(sequence.wrapping_add(1), Ordering::Relaxed);
        fence(Ordering::Release);
        self.first_frame.store(first_frame, Ordering::Relaxed);
        self.frames.store(frames, Ordering::Relaxed);
        self.at_nanos.store(at_nanos, Ordering::Relaxed);
        self.sequence
            .store(sequence.wrapping_add(2), Ordering::Release);
    }

    fn read(&self) -> (u64, u64, u64) {
        loop {
            let before = self.sequence.load(Ordering::Acquire);
            if before % 2 == 1 {
                spin_loop();
                continue;
            }
            let values = (
                self.first_frame.load(Ordering::Relaxed),
                self.frames.load(Ordering::Relaxed),
                self.at_nanos.load(Ordering::Relaxed),
            );
            fence(Ordering::Acquire);
            if self.sequence.load(Ordering::Relaxed) == before {
                return values;
            }
        }
    }
}

fn nanos_since(origin: Instant, instant: Instant) -> u64 {
    u64::try_from(instant.saturating_duration_since(origin).as_nanos()).unwrap_or(u64::MAX)
}

/// When device input was captured, published by the input callback, so a recording can be
/// placed on the timeline where it was played.
pub struct InputClock {
    origin: Instant,
    /// The latest callback: frames captured before it, frames it delivered, and when its
    /// first frame was captured.
    latest: CallbackRecord,
    /// Frames captured in total.
    captured_frames: AtomicU64,
    started: AtomicBool,
    /// Sample rate of the current input stream.
    device_rate: AtomicU32,
}

impl Default for InputClock {
    fn default() -> Self {
        Self::new()
    }
}

impl InputClock {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
            latest: CallbackRecord::default(),
            captured_frames: AtomicU64::new(0),
            started: AtomicBool::new(false),
            device_rate: AtomicU32::new(0),
        }
    }

    /// Starts counting a new input stream running at `device_rate`. Call before the stream
    /// runs its first callback.
    pub fn reset(&self, device_rate: u32) {
        self.started.store(false, Ordering::Release);
        self.captured_frames.store(0, Ordering::Relaxed);
        self.device_rate.store(device_rate, Ordering::Relaxed);
    }

    /// Corrects the rate of a stream that turned out to run at another one than it reported.
    pub(crate) fn set_device_rate(&self, device_rate: u32) {
        self.device_rate.store(device_rate, Ordering::Relaxed);
    }

    /// Sample rate of the current input stream; 0 before one starts.
    pub fn device_rate(&self) -> u32 {
        self.device_rate.load(Ordering::Relaxed)
    }

    /// Records an input callback at `now` that delivered `frames` frames, the first of which
    /// was captured `capture_delay` earlier. Real-time safe.
    pub fn record_callback(&self, now: Instant, frames: usize, capture_delay: Duration) {
        let first_frame = self.captured_frames.load(Ordering::Relaxed);
        let captured_at = nanos_since(self.origin, now)
            .saturating_sub(u64::try_from(capture_delay.as_nanos()).unwrap_or(u64::MAX));
        self.latest.publish(first_frame, frames as u64, captured_at);
        self.captured_frames
            .store(first_frame + frames as u64, Ordering::Relaxed);
        self.started.store(true, Ordering::Release);
    }

    /// When input frame `frame` of the stream was, or will be, captured at `device_rate`, or
    /// `None` before the stream's first callback.
    pub fn captured_at(&self, frame: u64, device_rate: u32) -> Option<Instant> {
        if !self.started.load(Ordering::Acquire) || device_rate == 0 {
            return None;
        }
        let (first_frame, _, captured_at) = self.latest.read();
        let offset_nanos =
            (i128::from(frame) - i128::from(first_frame)) * 1_000_000_000 / i128::from(device_rate);
        let nanos = (i128::from(captured_at) + offset_nanos).max(0) as u64;
        Some(self.origin + Duration::from_nanos(nanos))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn epoch(engine_frame: u64) -> OutputEpoch {
        OutputEpoch {
            engine_frame,
            dsp_rate: RATE,
            device_rate: RATE,
            bridge_delay_frames: 0,
        }
    }

    fn after(origin: Instant, millis: u64) -> Instant {
        origin + Duration::from_millis(millis)
    }

    #[test]
    fn heard_frame_follows_the_device_playback_time() {
        let clock = OutputClock::new();
        let origin = Instant::now();
        assert_eq!(clock.heard_engine_frame(origin), None);

        clock.attach(epoch(1_000));
        assert_eq!(clock.heard_engine_frame(origin), None, "no callback yet");

        // 480 frames consumed at +10 ms reach the DAC 20 ms later.
        clock.record_callback(after(origin, 10), 480, Duration::from_millis(20));
        let playback_at = after(origin, 30);
        assert_eq!(clock.heard_engine_frame(playback_at), Some(1_000));
        assert_eq!(
            clock.heard_engine_frame(playback_at + Duration::from_millis(5)),
            Some(1_240)
        );
        // Frames the device has not received cannot be heard, even long after.
        assert_eq!(
            clock.heard_engine_frame(playback_at + Duration::from_secs(1)),
            Some(1_480)
        );

        clock.detach();
        assert_eq!(clock.heard_engine_frame(playback_at), None);
    }

    #[test]
    fn heard_frame_removes_the_bridge_delay_and_converts_the_rate() {
        let clock = OutputClock::new();
        let origin = Instant::now();
        clock.attach(OutputEpoch {
            engine_frame: 0,
            dsp_rate: 48_000,
            device_rate: 96_000,
            bridge_delay_frames: 200,
        });
        clock.record_callback(origin, 0, Duration::ZERO);
        clock.record_callback(origin, 2_000, Duration::ZERO);
        // 12.5 ms in, device frame 1_200 is bridge output 1_000, which is engine frame 500.
        assert_eq!(
            clock.heard_engine_frame(origin + Duration::from_micros(12_500)),
            Some(500)
        );
    }

    #[test]
    fn input_frames_map_to_their_capture_time() {
        let clock = InputClock::new();
        let origin = clock.origin;
        assert_eq!(clock.captured_at(0, 48_000), None);
        // The first callback delivers 480 frames captured 10 ms before it ran.
        clock.record_callback(after(origin, 30), 480, Duration::from_millis(10));
        assert_eq!(clock.captured_at(0, 48_000), Some(after(origin, 20)));
        // The second delivers the next 480, each a 48th of a millisecond later.
        clock.record_callback(after(origin, 40), 480, Duration::from_millis(10));
        assert_eq!(clock.captured_at(480, 48_000), Some(after(origin, 30)));
        assert_eq!(clock.captured_at(960, 48_000), Some(after(origin, 40)));
        clock.reset(48_000);
        assert_eq!(clock.captured_at(0, 48_000), None);
    }
}
