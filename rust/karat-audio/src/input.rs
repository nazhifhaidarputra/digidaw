//! Input of a device, brought to the app's sample rate and block length.
//!
//! The device's callback queues its samples. Once per block the audio thread takes what the
//! block needs and resamples it. The input device runs on its own clock, which drifts from the
//! output clock that paces the app. A [`DriftController`] watches how much input is waiting and
//! nudges the resampling ratio, so the backlog, and with it the input latency, stays constant.

use rtrb::Consumer;

use crate::{bridge::DeviceRateBridge, error::AudioError};

/// Input captured for one block.
#[derive(Clone, Copy, Debug, Default)]
pub struct InputBlock<'a> {
    /// Interleaved samples at the app's rate, as many frames as the output block. Empty without
    /// an input device, and when its input did not arrive in time.
    pub samples: &'a [f32],
    /// Channels of the input device; 0 without one.
    pub channels: usize,
    /// Device frame the block starts at. [`InputClock`](crate::clock::InputClock) tells when it
    /// was captured.
    pub device_frame: u64,
    /// Device frames per frame of the block, before drift correction.
    pub device_frames_per_frame: f64,
}

impl InputBlock<'_> {
    /// Whether the block holds input, rather than nothing or a dropout.
    pub fn is_live(&self) -> bool {
        !self.samples.is_empty()
    }

    /// One sample, or silence where there is none.
    #[inline]
    pub fn sample(&self, frame: usize, channel: usize) -> f32 {
        if channel >= self.channels {
            return 0.0;
        }

        self.samples
            .get(frame * self.channels + channel)
            .copied()
            .unwrap_or(0.0)
    }
}

/// Input of one device, brought to the app's sample rate and block length.
pub(crate) struct InputCapture {
    consumer: Consumer<f32>,
    device_channels: usize,
    device_rate: u32,
    app_rate: u32,
    bridge: DeviceRateBridge,
    drift: DriftController,
    /// One bridge call worth of device samples.
    staging: Vec<f32>,
    /// Converted samples at the app's rate not yet taken by a block.
    pending: Vec<f32>,
    pending_len: usize,
    /// Device frames read from the ring since the stream started.
    consumed_frames: u64,
    /// Every channel of the current block at the app's rate, interleaved.
    block: Vec<f32>,
    /// Whether `block` holds captured input; it is silence after an underrun.
    live: bool,
    /// Device frame the current block's first frame was captured as.
    block_device_frame: u64,
}

impl InputCapture {
    /// Prepares to convert `device_channels` channels from `device_rate` to `app_rate` in
    /// blocks of up to `block_frames`. Allocates; call when the stream starts.
    pub fn new(
        consumer: Consumer<f32>,
        device_channels: usize,
        device_rate: u32,
        app_rate: u32,
        block_frames: usize,
    ) -> Result<Self, AudioError> {
        let bridge = DeviceRateBridge::adjustable_fixed_output(
            device_rate,
            app_rate,
            device_channels,
            block_frames,
        )?;
        let staging = vec![0.0; bridge.maximum_input_frames() * device_channels];
        let pending =
            vec![0.0; (block_frames * 2) * device_channels + bridge.maximum_output_samples()];
        Ok(Self {
            consumer,
            device_channels,
            device_rate,
            app_rate,
            bridge,
            drift: DriftController::default(),
            staging,
            pending,
            pending_len: 0,
            consumed_frames: 0,
            block: vec![0.0; block_frames * device_channels],
            live: false,
            block_device_frame: 0,
        })
    }

    /// Prepares the same stream for other rates or another block length. Allocates.
    pub fn reconfigure(
        self,
        device_rate: u32,
        app_rate: u32,
        block_frames: usize,
    ) -> Result<Self, AudioError> {
        let consumed_frames = self.consumed_frames;
        let mut capture = Self::new(
            self.consumer,
            self.device_channels,
            device_rate,
            app_rate,
            block_frames,
        )?;
        capture.consumed_frames = consumed_frames;

        Ok(capture)
    }

    /// Captures the next block of `frames`. When too little input has arrived the block is
    /// silent; returns whether it holds input. Real-time safe.
    pub fn capture(&mut self, frames: usize) -> bool {
        let samples = frames * self.device_channels;
        if self.block.len() < samples || !self.fill(frames) {
            let advance = frames as f64 * self.device_per_app_frame();
            self.block_device_frame += advance.round() as u64;
            self.live = false;
            return false;
        }

        self.block_device_frame = self.first_pending_device_frame();
        self.block[..samples].copy_from_slice(&self.pending[..samples]);
        self.pending.copy_within(samples..self.pending_len, 0);
        self.pending_len -= samples;
        self.correct_drift(frames);
        self.live = true;

        true
    }

    /// The block captured last.
    pub fn current(&self, frames: usize) -> InputBlock<'_> {
        InputBlock {
            samples: self
                .block
                .get(..frames * self.device_channels)
                .filter(|_| self.live)
                .unwrap_or(&[]),
            channels: self.device_channels,
            device_frame: self.block_device_frame,
            device_frames_per_frame: self.device_per_app_frame(),
        }
    }

    pub fn channels(&self) -> usize {
        self.device_channels
    }

    pub fn drift_ppm(&self) -> f64 {
        self.drift.drift_ppm()
    }

    /// Device frames per app frame at the nominal rates.
    fn device_per_app_frame(&self) -> f64 {
        f64::from(self.device_rate) / f64::from(self.app_rate.max(1))
    }

    /// Converts queued device input until `frames` app frames are pending or the ring runs
    /// dry. Returns whether `frames` are pending.
    fn fill(&mut self, frames: usize) -> bool {
        let channels = self.device_channels;
        while self.pending_len < frames * channels {
            let needed = self.bridge.input_frames_next() * channels;
            if self.consumer.slots() < needed || self.staging.len() < needed {
                break;
            }
            let Ok(chunk) = self.consumer.read_chunk(needed) else {
                break;
            };
            let (first, second) = chunk.as_slices();
            self.staging[..first.len()].copy_from_slice(first);
            self.staging[first.len()..first.len() + second.len()].copy_from_slice(second);
            chunk.commit_all();
            self.consumed_frames += (needed / channels) as u64;
            let converted = self.bridge.process(&self.staging[..needed]);
            let Some(room) = self
                .pending
                .get_mut(self.pending_len..self.pending_len + converted.len())
            else {
                break;
            };
            room.copy_from_slice(converted);
            self.pending_len += converted.len();
        }
        self.pending_len >= frames * channels
    }

    /// Device frame the first pending app frame was converted from.
    fn first_pending_device_frame(&self) -> u64 {
        let behind = (self.pending_len / self.device_channels.max(1)
            + self.bridge.output_delay_frames()) as f64
            * self.device_per_app_frame();
        self.consumed_frames.saturating_sub(behind.round() as u64)
    }

    /// Device input waiting to become app frames, in device frames.
    fn backlog_frames(&self) -> f64 {
        let channels = self.device_channels.max(1);
        (self.consumer.slots() / channels) as f64
            + (self.pending_len / channels) as f64 * self.device_per_app_frame()
    }

    /// Feeds the backlog after a block of `frames` to the drift controller and applies the
    /// ratio it asks for. Real-time safe.
    fn correct_drift(&mut self, frames: usize) {
        let elapsed = frames as f64 / f64::from(self.app_rate.max(1));
        let relative = self.drift.update(
            self.backlog_frames() / f64::from(self.device_rate.max(1)),
            elapsed,
        );
        self.bridge.set_relative_ratio(relative);
    }

    /// Whether a block of `frames` can be captured without converting more than one call.
    pub fn ready(&self, frames: usize) -> bool {
        let channels = self.device_channels;
        self.pending_len >= frames * channels
            || self.consumer.slots() >= self.bridge.input_frames_next() * channels
    }
}

/// Holds the input backlog at the level it settled at after the stream started, by scaling the
/// resampling ratio: a growing backlog means the input clock runs faster than the output's, so
/// more input is taken per block.
///
/// The backlog is smoothed over [`Self::SMOOTHING`] seconds, which averages away the sawtooth
/// of the device callbacks, and a PI loop that settles in about a minute steers it.
#[derive(Debug)]
struct DriftController {
    /// Smoothed backlog in seconds.
    smoothed: Option<f64>,
    /// Backlog held once warm-up ends, in seconds.
    target: Option<f64>,
    /// Seconds of input seen so far, until warm-up ends.
    warmed: f64,
    /// Integral of the backlog error, in second-seconds.
    integral: f64,
    /// Current ratio scale; below 1 takes more input per block.
    relative: f64,
}

impl Default for DriftController {
    fn default() -> Self {
        Self {
            smoothed: None,
            target: None,
            warmed: 0.0,
            integral: 0.0,
            relative: 1.0,
        }
    }
}

impl DriftController {
    /// Seconds over which the backlog is averaged.
    const SMOOTHING: f64 = 2.0;
    /// Seconds after the start before the backlog is taken as the target.
    const WARM_UP: f64 = 1.0;
    /// Proportional gain, per second of backlog error.
    const PROPORTIONAL: f64 = 0.2;
    /// Integral gain, per second-second of backlog error.
    const INTEGRAL: f64 = 0.01;
    /// Largest correction, as a fraction of the nominal ratio.
    const MAX_CORRECTION: f64 = 0.01;

    /// Takes the `backlog` in seconds after `elapsed` seconds of input and returns the ratio
    /// scale to resample the next block with.
    pub fn update(&mut self, backlog: f64, elapsed: f64) -> f64 {
        let smoothed = match self.smoothed {
            Some(smoothed) => {
                let weight = elapsed / (Self::SMOOTHING + elapsed);
                smoothed + (backlog - smoothed) * weight
            }
            None => backlog,
        };
        self.smoothed = Some(smoothed);
        let Some(target) = self.target else {
            self.warmed += elapsed;
            if self.warmed >= Self::WARM_UP {
                self.target = Some(smoothed);
            }
            return self.relative;
        };
        let error = smoothed - target;
        let integral_limit = Self::MAX_CORRECTION / Self::INTEGRAL;
        self.integral = (self.integral + error * elapsed).clamp(-integral_limit, integral_limit);
        let correction = Self::PROPORTIONAL * error + Self::INTEGRAL * self.integral;
        self.relative = 1.0 - correction.clamp(-Self::MAX_CORRECTION, Self::MAX_CORRECTION);
        self.relative
    }

    /// How much faster the input clock runs than the output's, in parts per million.
    pub fn drift_ppm(&self) -> f64 {
        (1.0 / self.relative - 1.0) * 1.0e6
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "input tests fail immediately when a fixture cannot be built"
)]
mod tests {
    use super::{DriftController, InputCapture};
    use rtrb::{Producer, RingBuffer};

    fn state_with_ring(channels: usize, block: usize) -> (InputCapture, Producer<f32>) {
        let (producer, consumer) = RingBuffer::new(block * channels * 64);
        let capture = InputCapture::new(consumer, channels, 48_000, 48_000, block).unwrap();

        (capture, producer)
    }

    #[test]
    fn captured_blocks_carry_the_device_signal_per_channel() {
        let (mut state, mut producer) = state_with_ring(2, 64);
        let mut blocks = 0;
        for _ in 0..40 {
            while producer.slots() >= 2 {
                producer.push(0.25).unwrap();
                producer.push(-0.5).unwrap();
            }
            if !state.ready(64) {
                continue;
            }
            assert!(state.capture(64));
            blocks += 1;
            assert_eq!(state.current(64).samples.len(), 128);
        }
        assert!(blocks > 10);
        // Once the resampler's delay has passed, each channel holds its own level.
        let block = state.current(64).samples;
        assert!(
            block.chunks_exact(2).all(|frame| {
                (frame[0] - 0.25).abs() < 1.0e-3 && (frame[1] + 0.5).abs() < 1.0e-3
            })
        );
    }

    #[test]
    fn blocks_know_the_device_frame_they_start_at() {
        let (mut state, mut producer) = state_with_ring(1, 64);
        for _ in 0..4_096 {
            producer.push(0.0).unwrap();
        }
        // The resampler's delay reaches back before the stream's first frame at the start.
        for _ in 0..8 {
            state.capture(64);
        }
        let first = state.current(64).device_frame;
        assert!(first > 0);
        state.capture(64);
        assert_eq!(state.current(64).device_frame - first, 64);
    }

    #[test]
    fn a_short_ring_renders_silent_input() {
        let (mut state, mut producer) = state_with_ring(2, 4);
        producer.push(1.0).unwrap();
        assert!(!state.ready(4));
        assert!(!state.capture(4));
        assert!(!state.current(4).is_live());
        assert_eq!(state.current(4).channels, 2);
    }

    /// Runs `seconds` of a device whose clock runs `drift_ppm` fast against the engine,
    /// returning the controller and the backlog it ends with, in seconds.
    fn simulate_drift(drift_ppm: f64, seconds: f64) -> (DriftController, f64) {
        let block = 256.0 / 48_000.0;
        let mut controller = DriftController::default();
        let mut backlog = 0.02;
        let mut relative = 1.0;
        let mut time = 0.0;
        while time < seconds {
            // The device delivers faster by the drift; each block takes input at `1 / relative`.
            backlog += block * (1.0 + drift_ppm * 1.0e-6) - block / relative;
            // The callback sawtooth: the backlog is read at a random phase of a 10 ms period.
            let jitter = 0.005 * ((time * 977.0).sin());
            relative = controller.update(backlog + jitter, block);
            time += block;
        }
        (controller, backlog)
    }

    #[test]
    fn drift_correction_follows_a_fast_input_clock_and_holds_the_backlog() {
        let (controller, backlog) = simulate_drift(1_000.0, 300.0);
        assert!(
            (controller.drift_ppm() - 1_000.0).abs() < 50.0,
            "drift estimate {} ppm",
            controller.drift_ppm()
        );
        assert!(
            (backlog - 0.02).abs() < 0.005,
            "backlog wandered to {backlog}"
        );
    }

    #[test]
    fn drift_correction_stays_neutral_on_a_shared_clock() {
        let (controller, backlog) = simulate_drift(0.0, 120.0);
        assert!(controller.drift_ppm().abs() < 50.0);
        assert!((backlog - 0.02).abs() < 0.005);
    }
}
