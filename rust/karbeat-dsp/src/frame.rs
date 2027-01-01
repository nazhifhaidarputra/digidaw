//! Frames of up to four channels, for processors that treat all channels alike.
//!
//! One SIMD instruction then works on every channel at once, so stereo costs as much as mono.

use karbeat_plugin_types::ParameterSmoother;
use wide::f32x4;

/// One sample of up to [`FRAME_CHANNELS`] channels. Channels that do not exist are silent.
pub type Frame = f32x4;

pub const FRAME_CHANNELS: usize = 4;

/// Most frames that are processed in one go.
pub const CHUNK: usize = 32;

/// Reads frames from `channels`, beginning at sample `start`.
///
/// Every channel must be at least `start + frames.len()` long.
#[inline]
#[allow(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "the caller keeps the range inside the channels"
)]
pub fn load_frames(channels: &[&mut [f32]], start: usize, frames: &mut [Frame]) {
    if let [left, right] = channels {
        let end = start + frames.len();

        for ((frame, left), right) in frames
            .iter_mut()
            .zip(&left[start..end])
            .zip(&right[start..end])
        {
            *frame = Frame::from([*left, *right, 0.0, 0.0]);
        }
        return;
    }

    for (index, frame) in frames.iter_mut().enumerate() {
        let mut lanes = [0.0; FRAME_CHANNELS];

        for (lane, channel) in lanes.iter_mut().zip(channels) {
            *lane = channel[start + index];
        }
        *frame = Frame::from(lanes);
    }
}

/// Writes frames to `channels`, beginning at sample `start`. The counterpart of [`load_frames`].
#[inline]
#[allow(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "the caller keeps the range inside the channels"
)]
pub fn store_frames(frames: &[Frame], channels: &mut [&mut [f32]], start: usize) {
    for (index, frame) in frames.iter().enumerate() {
        for (lane, channel) in frame.to_array().iter().zip(channels.iter_mut()) {
            channel[start + index] = *lane;
        }
    }
}

/// Peak of the loudest channel.
#[inline(always)]
pub fn frame_peak(frame: Frame) -> f32 {
    let [first, second, third, fourth] = frame.abs().to_array();

    first.max(second).max(third.max(fourth))
}

const GLIDE_SECONDS: f64 = 0.01;

/// Speed at which [`glide`] moves a value, for its smoother.
pub fn glide_coefficient(sample_rate: f64) -> f64 {
    ParameterSmoother::coefficient_from_time(GLIDE_SECONDS, sample_rate)
}

/// The next `frames` values of `smoother` on its way to `target`, at most [`CHUNK`].
#[inline]
#[allow(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::float_cmp,
    reason = "samples are single precision, and a settled smoother equals its target"
)]
pub fn glide(smoother: &mut ParameterSmoother, target: f64, frames: usize) -> [f32; CHUNK] {
    smoother.set_target(target);

    if smoother.current() == target {
        return [target as f32; CHUNK];
    }

    let mut values = [0.0; CHUNK];
    for value in values.iter_mut().take(frames) {
        // Arrives exactly, so the shortcut above does not depend on where a block ends.
        if smoother.is_settled() {
            smoother.reset(target);
        }
        *value = smoother.next() as f32;
    }
    values
}

/// Settings that glide to new values, one step per sample. They start at their first values.
#[derive(Clone, Copy, Debug)]
pub struct Glides<const N: usize> {
    smoothers: [ParameterSmoother; N],
    started: bool,
}

impl<const N: usize> Default for Glides<N> {
    fn default() -> Self {
        Self::new(48_000.0)
    }
}

impl<const N: usize> Glides<N> {
    pub fn new(sample_rate: f64) -> Self {
        Self {
            smoothers: [ParameterSmoother::new(0.0, glide_coefficient(sample_rate)); N],
            started: false,
        }
    }

    /// Jumps to the next values that [`Self::aim`] gets.
    pub fn reset(&mut self) {
        self.started = false;
    }

    pub fn aim(&mut self, targets: [f64; N]) {
        for (smoother, target) in self.smoothers.iter_mut().zip(targets) {
            smoother.set_target(target);
            // Arrives exactly, so settled values no longer change.
            if !self.started || smoother.is_settled() {
                smoother.reset(target);
            }
        }
        self.started = true;
    }

    #[inline]
    pub fn advance(&mut self) -> [f64; N] {
        self.smoothers.each_mut().map(ParameterSmoother::next)
    }
}
