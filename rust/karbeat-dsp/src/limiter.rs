//! A limiter: no sample leaves it above the ceiling.
//!
//! ```text
//! input --> gain --+--> delay ----------------------------------------> x --> output
//!                  |                                                    ^
//!                  +--> gain that the peak needs --> lowest of the      |
//!                       lookahead --> release --> average of the lookahead
//! ```
//!
//! The average turns the steps of the lowest gain into ramps as long as the lookahead. Every
//! gain in the average of a peak is low enough for that peak, so the average is as well.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "rings are longer than the lookahead, and every index is masked to their length"
)]

use std::{array::from_fn, f64::consts::PI, mem::take};

use karbeat_macros::karbeat_plugin;
use karbeat_plugin_types::{Db, Linear};

use crate::{compressor::GainMeter, frame::Glides};

const CHANNELS: usize = 2;

/// Longest lookahead that memory is reserved for.
const MAX_LOOKAHEAD_MS: f64 = 10.0;

/// The release has faded to less than a hundredth after this many release times.
const RELEASES_TO_SETTLE: f64 = 5.0;

/// A gain this close to 1.0 has arrived there.
const FULL_GAIN: f64 = 1.0 - 1.0e-9;

// =====================================
// Peaks
// =====================================

/// Points at which the wave is read for each sample, and the samples that each is read from.
const PHASES: usize = 4;
const TAPS: usize = 12;

/// Samples by which [`TruePeak`] is late.
const TRUE_PEAK_DELAY: usize = TAPS / 2;

/// Finds the peaks between the samples. A converter plays the wave through the samples, which
/// can rise above all of them.
#[derive(Clone, Debug)]
struct TruePeak {
    /// Weights of the samples for each point after the first, which is a sample itself.
    weights: [[f32; TAPS]; PHASES - 1],
    past: [f32; TAPS],
}

impl Default for TruePeak {
    fn default() -> Self {
        let mut weights = [[0.0; TAPS]; PHASES - 1];
        for (phase, weights) in weights.iter_mut().enumerate() {
            let point = (TAPS / 2) as f64 - (phase + 1) as f64 / PHASES as f64;
            let raw: [f64; TAPS] = from_fn(|tap| {
                let distance = tap as f64 - point;
                let window = (0.5 * PI * distance / (TAPS / 2) as f64).cos().powi(2);
                (PI * distance).sin() / (PI * distance) * window
            });
            let sum: f64 = raw.iter().sum();
            for (weight, raw) in weights.iter_mut().zip(raw) {
                *weight = (raw / sum) as f32;
            }
        }
        Self {
            weights,
            past: [0.0; TAPS],
        }
    }
}

impl TruePeak {
    /// The highest point around the sample from [`TRUE_PEAK_DELAY`] samples ago.
    #[inline]
    fn next(&mut self, sample: f32) -> f32 {
        self.past.copy_within(1.., 0);
        self.past[TAPS - 1] = sample;

        let mut peak = self.past[TAPS / 2 - 1].abs().max(self.past[TAPS / 2].abs());
        for weights in &self.weights {
            let point: f32 = weights.iter().zip(self.past).map(|(a, b)| a * b).sum();
            peak = peak.max(point.abs());
        }
        peak
    }
}

// =====================================
// Gain
// =====================================

/// The lowest of the latest gains.
#[derive(Clone, Debug, Default)]
struct Lowest {
    /// A ring of the gains that can still become the lowest, rising, and when each came.
    waiting: Vec<(u64, f64)>,
    first: usize,
    count: usize,
    now: u64,
}

impl Lowest {
    fn prepare(&mut self, longest: usize) {
        self.waiting = vec![(0, 1.0); longest.next_power_of_two()];
        self.reset();
    }

    fn reset(&mut self) {
        self.first = 0;
        self.count = 0;
        self.now = 0;
    }

    /// The lowest of `gain` and the gains of the `window - 1` samples before it.
    #[inline]
    fn next(&mut self, gain: f64, window: usize) -> f64 {
        let mask = self.waiting.len() - 1;
        while self.count > 0 && self.waiting[(self.first + self.count - 1) & mask].1 >= gain {
            self.count -= 1;
        }
        while self.count > 0 && self.waiting[self.first].0 + window as u64 <= self.now {
            self.first = (self.first + 1) & mask;
            self.count -= 1;
        }

        self.waiting[(self.first + self.count) & mask] = (self.now, gain);
        self.count += 1;
        self.now += 1;
        self.waiting[self.first].1
    }
}

/// The average of the latest gains.
#[derive(Clone, Debug, Default)]
struct Average {
    ring: Vec<f64>,
    position: usize,
    sum: f64,
    window: usize,
}

impl Average {
    fn prepare(&mut self, longest: usize) {
        self.ring = vec![1.0; longest.next_power_of_two()];
        self.reset();
    }

    fn reset(&mut self) {
        self.ring.fill(1.0);
        self.position = 0;
        self.sum = self.window as f64;
    }

    fn set_window(&mut self, window: usize) {
        if window == self.window {
            return;
        }
        self.window = window;
        self.add_up();
    }

    fn add_up(&mut self) {
        let mask = self.ring.len() - 1;
        self.sum = (1..=self.window)
            .map(|age| self.ring[self.position.wrapping_sub(age) & mask])
            .sum();
    }

    #[inline]
    fn next(&mut self, gain: f64) -> f64 {
        let mask = self.ring.len() - 1;
        let oldest = self.ring[self.position.wrapping_sub(self.window) & mask];
        self.ring[self.position] = gain;
        self.position = (self.position + 1) & mask;

        self.sum += gain - oldest;
        if self.position == 0 {
            // Rounding errors would otherwise add up for as long as the limiter runs.
            self.add_up();
        }
        self.sum / self.window as f64
    }
}

/// One channel's audio and gain.
#[derive(Clone, Debug, Default)]
struct Side {
    true_peak: TruePeak,
    lowest: Lowest,
    average: Average,

    /// Gain after the release.
    released: f64,

    delayed: Vec<f32>,
    position: usize,
}

impl Side {
    fn prepare(&mut self, longest: usize) {
        self.lowest.prepare(longest + 1);
        self.average.prepare(longest + 1);
        self.delayed = vec![0.0; (longest + TRUE_PEAK_DELAY + 1).next_power_of_two()];
        self.reset();
    }

    fn reset(&mut self) {
        self.true_peak.past.fill(0.0);
        self.lowest.reset();
        self.average.reset();
        self.released = 1.0;
        self.delayed.fill(0.0);
        self.position = 0;
    }

    /// The smoothed gain, for the audio from `window - 1` samples ago.
    #[inline]
    fn smoothed(&mut self, gain: f64, window: usize, kept: f64) -> f64 {
        let lowest = self.lowest.next(gain, window);
        self.released = if lowest < self.released {
            lowest
        } else {
            lowest + (self.released - lowest) * kept
        };
        if self.released > FULL_GAIN {
            self.released = 1.0;
        }
        self.average.next(self.released)
    }

    #[inline]
    fn delay(&mut self, sample: f32, samples: usize) -> f32 {
        let mask = self.delayed.len() - 1;
        self.delayed[self.position] = sample;
        let output = self.delayed[self.position.wrapping_sub(samples) & mask];
        self.position = (self.position + 1) & mask;
        output
    }
}

// =====================================
// Limiter
// =====================================

/// Turns the sound down just enough, and just in time, to keep it below a ceiling.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct Limiter {
    /// Gain before the limiter. More of it makes the result louder.
    #[param(
        id = "input",
        name = "Input",
        group = "Limiter",
        default = 0.0,
        min = -12.0,
        max = 24.0,
        step = 0.1
    )]
    pub input: Db<f64>,

    /// Level that no sample goes above.
    #[param(
        id = "ceiling",
        name = "Ceiling",
        group = "Limiter",
        default = -0.3,
        min = -24.0,
        max = 0.0,
        step = 0.1
    )]
    pub ceiling: Db<f64>,

    #[param(
        id = "release",
        name = "Release",
        group = "Limiter",
        default = 80.0,
        min = 1.0,
        max = 1000.0,
        step = 1.0
    )]
    pub release_ms: f64,

    /// Time in which the gain falls before a peak.
    #[param(
        id = "lookahead",
        name = "Lookahead",
        group = "Limiter",
        default = 3.0,
        min = 0.1,
        max = 10.0,
        step = 0.1
    )]
    pub lookahead_ms: f64,

    /// How much a peak on one side turns down the other.
    #[param(
        id = "link",
        name = "Stereo Link",
        group = "Limiter",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub link: f64,

    /// Whether the peaks between the samples count too.
    #[param(
        id = "true_peak",
        name = "True Peak",
        group = "Limiter",
        default = true
    )]
    pub true_peak: bool,

    sample_rate: f64,

    /// Input gain, ceiling and link on their way to new values.
    glides: Glides<3>,
    sides: [Side; CHANNELS],
    meter: GainMeter,
}

impl Default for Limiter {
    fn default() -> Self {
        let mut limiter = Self::base_default();
        limiter.prepare(48_000.0);
        limiter
    }
}

impl Limiter {
    /// Reserves the memory for a sample rate. Not for the audio thread.
    pub fn prepare(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.glides = Glides::new(sample_rate);

        let longest = (MAX_LOOKAHEAD_MS * 0.001 * sample_rate).ceil() as usize + 1;
        for side in &mut self.sides {
            side.prepare(longest);
        }
        self.reset();
    }

    /// Forgets the audio and the gain reduction, without allocating.
    pub fn reset(&mut self) {
        let window = self.window();
        for side in &mut self.sides {
            side.average.set_window(window);
            side.reset();
        }
        self.meter = GainMeter::default();
    }

    pub fn settle_parameters(&mut self) {
        self.glides.reset();
    }

    /// Samples that the gain is averaged over.
    fn window(&self) -> usize {
        let samples = self.lookahead_ms.get() * 0.001 * self.sample_rate;
        samples.round().max(1.0) as usize
    }

    pub fn latency_samples(&self) -> usize {
        self.window() - 1 + self.peak_delay()
    }

    fn peak_delay(&self) -> usize {
        if self.true_peak.get() {
            TRUE_PEAK_DELAY
        } else {
            0
        }
    }

    /// Samples until the delayed audio has left and the gain is back to normal.
    pub fn tail_samples(&self) -> usize {
        let settling = self.release_ms.get() * 0.001 * RELEASES_TO_SETTLE * self.sample_rate;
        self.latency_samples() + self.window() + settling.round() as usize
    }

    /// Reads the level after the input gain and the strongest reduction, and starts both over.
    pub fn take_meter(&mut self) -> GainMeter {
        take(&mut self.meter)
    }

    /// Limits both channels in place.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        let window = self.window();
        let delay = self.latency_samples();
        let finds_true_peaks = self.true_peak.get();
        let release = self.release_ms.get() * 0.001 * self.sample_rate;
        let kept = (-1.0 / release.max(1.0)).exp();

        for side in &mut self.sides {
            side.average.set_window(window);
        }
        self.glides.aim([
            self.input.get().to_linear().get(),
            self.ceiling.get().to_linear().get(),
            self.link.get(),
        ]);

        let mut loudest = 0.0_f32;
        let mut lowest = 1.0_f64;
        for (left, right) in left.iter_mut().zip(right) {
            let [input, ceiling, link] = self.glides.advance();
            let mut samples = [*left, *right].map(|sample| {
                // A broken plugin's output must not stay in the limiter.
                let sample = if sample.is_finite() { sample } else { 0.0 };
                sample * input as f32
            });

            let mut needed = [1.0; CHANNELS];
            for ((needed, side), sample) in needed.iter_mut().zip(&mut self.sides).zip(samples) {
                let peak = if finds_true_peaks {
                    side.true_peak.next(sample)
                } else {
                    sample.abs()
                };
                loudest = loudest.max(peak);
                *needed = (ceiling / f64::from(peak).max(ceiling)).min(1.0);
            }

            let lower = needed[0].min(needed[1]);
            let highest = ceiling as f32;
            for ((sample, side), needed) in samples.iter_mut().zip(&mut self.sides).zip(needed) {
                let linked = needed + (lower - needed) * link;
                let gain = side.smoothed(linked, window, kept);
                lowest = lowest.min(gain);

                // The gain is already low enough. This only takes off what rounding adds.
                let limited = side.delay(*sample, delay) * gain as f32;
                *sample = limited.clamp(-highest, highest);
            }
            [*left, *right] = samples;
        }

        self.meter.level = self.meter.level.max(Linear::new(loudest));
        let reduction = -20.0 * lowest.max(1.0e-9).log10();
        self.meter.reduction = self.meter.reduction.max(Db::new(reduction as f32));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const SAMPLE_RATE: f64 = 48_000.0;

    fn noise(mut seed: u32, samples: usize) -> Vec<f32> {
        (0..samples)
            .map(|index| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                // Bursts, so that the gain keeps falling and rising.
                let level = if (index / 700) % 3 == 0 { 3.0 } else { 0.3 };
                ((seed >> 8) as f32 / 8_388_608.0 - 1.0) * level
            })
            .collect()
    }

    fn sine(hertz: f64, amplitude: f64, phase: f64, samples: usize) -> Vec<f32> {
        (0..samples)
            .map(|index| {
                let turn = TAU * hertz * index as f64 / SAMPLE_RATE + phase;
                (turn.sin() * amplitude) as f32
            })
            .collect()
    }

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0, |peak, it| peak.max(it.abs()))
    }

    fn plain() -> Limiter {
        let mut limiter = Limiter::default();
        limiter.true_peak.set_base(false);
        limiter.reset();
        limiter
    }

    #[test]
    fn nothing_goes_above_the_ceiling() {
        for (lookahead, link) in [(0.1, 1.0), (3.0, 0.0), (10.0, 0.5)] {
            let mut limiter = Limiter::default();
            limiter.lookahead_ms.set_base(lookahead);
            limiter.link.set_base(link);
            limiter.ceiling.set_base(Db::new(-3.0));
            limiter.reset();
            let (mut left, mut right) = (noise(1, 24_000), noise(2, 24_000));
            assert!(peak(&left) > 2.9);
            limiter.process(&mut left, &mut right);

            let ceiling = Db::new(-3.0_f64).to_linear().get() as f32;
            assert!(peak(&left) <= ceiling && peak(&right) <= ceiling);
        }
    }

    #[test]
    fn the_gain_is_low_enough_for_every_peak_without_clipping() {
        for window in [1, 5, 144] {
            let mut side = Side::default();
            side.prepare(480);
            side.average.set_window(window);
            side.reset();
            let needed: Vec<f64> = noise(3, 24_000)
                .iter()
                .map(|sample| 1.0 / f64::from(sample.abs()).max(1.0))
                .collect();

            for (index, gain) in needed.iter().enumerate() {
                let smoothed = side.smoothed(*gain, window, 0.999);
                if let Some(delayed) = index.checked_sub(window - 1) {
                    assert!(smoothed <= needed[delayed] + 1.0e-9, "sample {delayed}");
                }
            }
        }
    }

    #[test]
    fn quiet_sound_is_only_delayed() {
        for true_peak in [false, true] {
            let mut limiter = Limiter::default();
            limiter.true_peak.set_base(true_peak);
            limiter.reset();
            let input = sine(440.0, 0.5, 0.0, 4_800);
            let (mut left, mut right) = (input.clone(), input.clone());
            limiter.process(&mut left, &mut right);

            let delay = limiter.latency_samples();
            assert_eq!(left[delay..], input[..input.len() - delay]);
        }
    }

    #[test]
    fn true_peak_mode_finds_the_peak_between_the_samples() {
        // At a quarter of the sample rate and this phase, every sample is 3 dB below the peak.
        let input = sine(SAMPLE_RATE / 4.0, 1.0, TAU / 8.0, 9_600);
        assert!(peak(&input) < 0.708);

        let limited = |true_peak| {
            let mut limiter = Limiter::default();
            limiter.ceiling.set_base(Db::new(-1.0));
            limiter.true_peak.set_base(true_peak);
            limiter.reset();
            let (mut left, mut right) = (input.clone(), input.clone());
            limiter.process(&mut left, &mut right);
            f64::from(peak(&left[4_800..])) * 2.0_f64.sqrt()
        };
        assert!((limited(false) - 1.0).abs() < 0.001);
        let ceiling = Db::new(-1.0_f64).to_linear().get();
        let highest = limited(true);
        assert!((highest / ceiling - 1.0).abs() < 0.01, "{highest}");
    }

    #[test]
    fn a_linked_peak_turns_both_sides_down() {
        for (link, expected) in [(1.0, 0.25), (0.0, 0.5)] {
            let mut limiter = plain();
            limiter.ceiling.set_base(Db::UNITY);
            limiter.link.set_base(link);
            limiter.reset();
            let (mut left, mut right) = (vec![2.0; 4_800], vec![0.5; 4_800]);
            limiter.process(&mut left, &mut right);
            assert!((right[4_799] - expected).abs() < 0.001, "{}", right[4_799]);
            assert!((limiter.take_meter().reduction.get() - 6.02).abs() < 0.01);
            assert_eq!(limiter.take_meter(), GainMeter::default());
        }
    }

    #[test]
    fn a_new_lookahead_and_broken_input_keep_the_ceiling() {
        let mut limiter = Limiter::default();
        for (round, lookahead) in [3.0, 0.1, 10.0, 1.0].into_iter().enumerate() {
            limiter.lookahead_ms.set_base(lookahead);
            let (mut left, mut right) = (noise(round as u32, 4_800), noise(9, 4_800));
            left[100] = f32::NAN;
            right[200] = f32::INFINITY;
            limiter.process(&mut left, &mut right);
            assert!(peak(&left) <= 1.0 && peak(&right) <= 1.0);
            assert!(left.iter().all(|sample| sample.is_finite()));
        }

        limiter.release_ms.set_base(20.0);
        let (mut left, mut right) = (vec![0.0; 48_000], vec![0.0; 48_000]);
        limiter.process(&mut left, &mut right);
        limiter.take_meter();
        limiter.process(&mut [0.0; 512], &mut [0.0; 512]);
        assert_eq!(limiter.take_meter(), GainMeter::default());
    }
}
