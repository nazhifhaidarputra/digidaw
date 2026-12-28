//! Schroeder's reverb (1962): the first algorithmic reverb, and the ancestor of most others.
//!
//! A room answers a sound with thousands of echoes that arrive ever closer together while they
//! fade. Two filters imitate that, both a short [`DelayLine`] fed back into itself:
//!
//! ```text
//!          ┌─ comb 29.7 ms ─┐
//! input ───┼─ comb 37.1 ms ─┼─ average ── allpass 5.0 ms ── allpass 1.7 ms ── wet
//!          ├─ comb 41.1 ms ─┤
//!          └─ comb 43.7 ms ─┘
//! ```
//!
//! - The [`FeedbackComb`]s make the sound *fade*: each repeats it, quieter and duller every
//!   time.
//! - The [`SchroederAllpass`]es make it *dense*: each turns one echo into many, without
//!   changing the balance of low and high frequencies in the long run.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "delay lengths and sample arithmetic stay within the bounds of the prepared layout"
)]

use karbeat_macros::karbeat_plugin;
use karbeat_plugin_types::{Linear, SmoothableParam};

use super::{
    filters::{OnePole, gain_per_trip},
    next_prime,
};
use crate::delay::DelayLine;

/// Comb delays from Schroeder's design, long enough to be heard as a room's reflections.
const COMB_DELAYS_MS: [f64; 4] = [29.7, 37.1, 41.1, 43.7];

/// Allpass delays, much shorter than the combs' so that they fill the gaps between echoes.
const ALLPASS_DELAYS_MS: [f64; 2] = [5.0, 1.7];

/// Feedback of the allpasses. Higher is denser, but starts to ring on its own.
const ALLPASS_GAIN: Linear<f64> = Linear::new(0.7);

/// Extra delay of each further channel, so left and right differ and sound wide.
const STEREO_SPREAD_SAMPLES: usize = 23;

const PARAMETER_SMOOTHING_SECONDS: f64 = 0.01;

// =====================================
// Building blocks
// =====================================

/// An echo that repeats forever, quieter each time: `y[n] = x[n] + g * y[n - M]`.
///
/// With M = 1 this is the plain one-pole filter. A longer delay spreads its decay out into
/// separate echoes, M samples apart.
///
/// A low-pass filter in the loop makes every echo duller than the one before, as air and walls
/// do. Without it the highs ring on as long as the lows, which sounds like metal.
#[derive(Clone, Debug)]
pub struct FeedbackComb {
    delay: DelayLine,

    /// Gain of one trip around the loop. It has to stay below 1.0, or the echoes grow.
    gain: Linear<f64>,

    low_pass: OnePole,
}

impl FeedbackComb {
    /// Creates a comb that does not repeat yet; see [`Self::set_decay`].
    pub fn new(delay_samples: usize) -> Self {
        Self {
            delay: DelayLine::new(delay_samples),
            gain: Linear::SILENCE,
            low_pass: OnePole::default(),
        }
    }

    /// Makes the echoes fall by 60 dB in `decay_samples`.
    ///
    /// One trip around the loop takes M samples, so it has to lose `M / decay_samples` of the
    /// 60 dB. A longer comb therefore gets a lower gain, and all combs fade together.
    pub fn set_decay(&mut self, decay_samples: f64) {
        self.gain = gain_per_trip(self.delay.len() as f64, decay_samples);
    }

    /// Makes the echoes fade twice as fast at `hertz`, and faster still above it. Call it after
    /// [`Self::set_decay`], which it depends on. [`MAX_DAMPING_HZ`] switches it off.
    ///
    /// [`MAX_DAMPING_HZ`]: super::MAX_DAMPING_HZ
    pub fn set_damping(&mut self, hertz: f64, sample_rate: f64) {
        self.low_pass.set_damping(hertz, self.gain, sample_rate);
    }

    /// Filters one sample.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        let echo = self.low_pass.process(self.delay.read());
        let output = input + echo * self.gain;

        // The output goes back in, not the input: that is what makes an echo echo again.
        self.delay.write(output);

        output
    }

    /// Clears the echoes without allocating.
    pub fn reset(&mut self) {
        self.delay.reset();
        self.low_pass.reset();
    }
}

/// Turns one echo into many, while passing every frequency equally loud in the long run:
///
/// ```text
/// v[n] = x[n] + g * v[n - M]        (what goes into the delay)
/// y[n] = v[n - M] - g * v[n]        (what comes out)
/// ```
///
/// The first line alone is a comb, which boosts some frequencies and dips others. The second
/// line subtracts exactly what evens that out again.
#[derive(Clone, Debug)]
pub struct SchroederAllpass {
    delay: DelayLine,
    gain: Linear<f64>,
}

impl SchroederAllpass {
    pub fn new(delay_samples: usize, gain: Linear<f64>) -> Self {
        Self {
            delay: DelayLine::new(delay_samples),
            gain,
        }
    }

    /// Changes how dense the echoes get. It has to stay below 1.0.
    pub fn set_gain(&mut self, gain: Linear<f64>) {
        self.gain = gain;
    }

    /// Filters one sample.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        let delayed = self.delay.read();
        let feedback = input + delayed * self.gain;

        self.delay.write(feedback);

        delayed - feedback * self.gain
    }

    /// Clears the echoes without allocating.
    pub fn reset(&mut self) {
        self.delay.reset();
    }
}

// =====================================
// One channel
// =====================================

/// The complete reverb of one channel: four combs side by side, then two allpasses in a row.
#[derive(Clone, Debug)]
struct SchroederChannel {
    combs: [FeedbackComb; COMB_DELAYS_MS.len()],
    allpasses: [SchroederAllpass; ALLPASS_DELAYS_MS.len()],
}

impl SchroederChannel {
    /// `extra_samples` lengthens every delay, to make this channel differ from the others.
    fn new(sample_rate: f64, extra_samples: usize) -> Self {
        let length = |milliseconds: f64| {
            let samples = (milliseconds * 0.001 * sample_rate).round() as usize;

            next_prime(samples + extra_samples)
        };

        Self {
            combs: COMB_DELAYS_MS.map(|delay| FeedbackComb::new(length(delay))),
            allpasses: ALLPASS_DELAYS_MS
                .map(|delay| SchroederAllpass::new(length(delay), ALLPASS_GAIN)),
        }
    }

    fn set_decay(&mut self, settings: AppliedDecay, sample_rate: f64) {
        for comb in &mut self.combs {
            comb.set_decay(settings.seconds * sample_rate);
            comb.set_damping(settings.damping_hz, sample_rate);
        }
    }

    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        // In parallel: every comb hears the same input, and their outputs are averaged.
        let combs: f64 = self.combs.iter_mut().map(|comb| comb.process(input)).sum();
        let average = combs / COMB_DELAYS_MS.len() as f64;

        // In series: each allpass multiplies the echoes of the one before it.
        self.allpasses
            .iter_mut()
            .fold(average, |sample, allpass| allpass.process(sample))
    }

    fn reset(&mut self) {
        self.combs.iter_mut().for_each(FeedbackComb::reset);
        self.allpasses.iter_mut().for_each(SchroederAllpass::reset);
    }
}

// =====================================
// The reverb with its parameters
// =====================================

/// Dry and wet gain of one frame.
#[derive(Clone, Copy, Debug)]
pub struct ReverbMix {
    dry: Linear<f64>,
    wet: Linear<f64>,
}

/// Schroeder reverb for any number of channels, with the parameters a plugin shows.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct SchroederReverb {
    /// Seconds the reverb takes to fall by 60 dB.
    #[param(
        id = "decay",
        name = "Decay",
        group = "Reverb",
        default = 1.8,
        min = 0.2,
        max = 8.0,
        step = 0.1
    )]
    pub decay_seconds: f64,

    /// Frequency at which the reverb fades twice as fast. Off at its highest value.
    #[param(
        id = "damping",
        name = "Damping",
        group = "Reverb",
        default = 5000.0,
        min = 500.0,
        max = 20000.0,
        step = 10.0
    )]
    pub damping_hz: f64,

    /// Gain of the input.
    #[param(
        id = "dry_mix",
        name = "Dry",
        group = "Reverb",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.001
    )]
    pub dry_mix: Linear<f64>,

    /// Gain of the reverb.
    #[param(
        id = "wet_mix",
        name = "Wet",
        group = "Reverb",
        default = 0.3,
        min = 0.0,
        max = 1.0,
        step = 0.001
    )]
    pub wet_mix: Linear<f64>,

    sample_rate: f64,
    channels: Vec<SchroederChannel>,

    /// What the combs are set to.
    applied: AppliedDecay,
}

/// How the combs fade.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct AppliedDecay {
    seconds: f64,
    damping_hz: f64,
}

impl Default for SchroederReverb {
    fn default() -> Self {
        Self::base_default()
    }
}

impl SchroederReverb {
    /// Builds the delay lines. Allocates, so never call it while processing audio.
    pub fn prepare(&mut self, sample_rate: f64, channels: usize) {
        self.sample_rate = sample_rate;
        self.channels = (0..channels)
            .map(|channel| SchroederChannel::new(sample_rate, channel * STEREO_SPREAD_SAMPLES))
            .collect();

        for mix in [&mut self.dry_mix, &mut self.wet_mix] {
            mix.set_smoothing_time(PARAMETER_SMOOTHING_SECONDS, sample_rate);
        }

        self.settle_parameters();
        self.apply_decay();
    }

    /// Silences the reverb without allocating.
    pub fn reset(&mut self) {
        self.channels.iter_mut().for_each(SchroederChannel::reset);
        self.settle_parameters();
    }

    /// Moves every smoothed parameter straight to its target value.
    pub fn settle_parameters(&mut self) {
        for mix in [&mut self.dry_mix, &mut self.wet_mix] {
            mix.smoother.reset(mix.get().get());
        }
    }

    /// Samples until the reverb of a signal that stopped can no longer be heard (-90 dB).
    pub fn tail_samples(&self) -> f64 {
        self.decay_seconds.get() * self.sample_rate * 1.5
    }

    /// Takes over a changed decay time or damping. Call once per block, before its samples.
    pub fn update_parameters(&mut self) {
        if self.applied != self.wanted_decay() {
            self.apply_decay();
        }
    }

    fn wanted_decay(&self) -> AppliedDecay {
        AppliedDecay {
            seconds: self.decay_seconds.get(),
            damping_hz: self.damping_hz.get(),
        }
    }

    fn apply_decay(&mut self) {
        self.applied = self.wanted_decay();

        for channel in &mut self.channels {
            channel.set_decay(self.applied, self.sample_rate);
        }
    }

    /// Dry and wet gain of the next frame. Call once per frame, for all its channels.
    #[inline]
    pub fn next_mix(&mut self) -> ReverbMix {
        ReverbMix {
            dry: self.dry_mix.next_smoothed(),
            wet: self.wet_mix.next_smoothed(),
        }
    }

    /// Adds the reverb to one sample of `channel`.
    #[inline]
    pub fn process_sample(&mut self, channel: usize, input: f64, mix: ReverbMix) -> f64 {
        let wet = self
            .channels
            .get_mut(channel)
            .map_or(0.0, |channel| channel.process(input));

        input * mix.dry + wet * mix.wet
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reverb::MAX_DAMPING_HZ;
    use karbeat_plugin_types::Db;

    const SAMPLE_RATE: f64 = 48_000.0;

    /// What a filter answers to a single 1 followed by zeros.
    fn impulse_response(length: usize, mut process: impl FnMut(f64) -> f64) -> Vec<f64> {
        (0..length)
            .map(|index| process(if index == 0 { 1.0 } else { 0.0 }))
            .collect()
    }

    fn energy(samples: &[f64]) -> f64 {
        samples.iter().map(|sample| sample * sample).sum()
    }

    /// The reverb alone, without the dry signal and the damping.
    fn wet_reverb(decay_seconds: f64) -> SchroederReverb {
        let mut reverb = SchroederReverb::default();
        reverb.decay_seconds.set_base(decay_seconds);
        reverb.damping_hz.set_base(MAX_DAMPING_HZ);
        reverb.dry_mix.set_base(Linear::SILENCE);
        reverb.wet_mix.set_base(Linear::UNITY);
        reverb.prepare(SAMPLE_RATE, 2);
        reverb
    }

    fn reverb_response(reverb: &mut SchroederReverb, channel: usize, seconds: f64) -> Vec<f64> {
        impulse_response((SAMPLE_RATE * seconds) as usize, |input| {
            let mix = reverb.next_mix();
            reverb.process_sample(channel, input, mix)
        })
    }

    #[test]
    fn comb_repeats_the_input_quieter_every_time() {
        let mut comb = FeedbackComb::new(3);
        comb.gain = Linear::new(0.5);

        let response = impulse_response(7, |input| comb.process(input));

        assert_eq!(response, [1.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.25]);
    }

    #[test]
    fn allpass_spreads_the_input_into_decaying_echoes() {
        let mut allpass = SchroederAllpass::new(2, Linear::new(0.5));

        let response = impulse_response(7, |input| allpass.process(input));

        assert_eq!(response, [-0.5, 0.0, 0.75, 0.0, 0.375, 0.0, 0.1875]);
    }

    #[test]
    fn allpass_keeps_the_energy_of_the_input() {
        let mut allpass = SchroederAllpass::new(7, ALLPASS_GAIN);

        let response = impulse_response(2_000, |input| allpass.process(input));

        assert!((energy(&response) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn combs_of_different_lengths_fade_together() {
        for length in [1_000, 2_000] {
            let mut comb = FeedbackComb::new(length);
            comb.set_decay(10_000.0);

            let response = impulse_response(10_001, |input| comb.process(input));

            // -60 dB is a thousandth.
            assert!((response[10_000] - 0.001).abs() < 1e-9);
        }
    }

    #[test]
    fn reverb_falls_by_sixty_decibels_in_the_decay_time() {
        let decay_seconds = 1.0;
        let response = reverb_response(&mut wet_reverb(decay_seconds), 0, 2.0);

        let level_at = |seconds: f64| {
            let start = (seconds * SAMPLE_RATE) as usize;
            let window = &response[start..start + 9_600];
            Linear::new((energy(window) / window.len() as f64).sqrt()).to_db(Db::new(-200.0))
        };
        let fall = level_at(0.3) - level_at(0.3 + decay_seconds);

        assert!((fall.get() - 60.0).abs() < 1.5, "fell by {fall}");
    }

    #[test]
    fn channels_get_different_echoes() {
        let mut reverb = wet_reverb(1.0);

        let left = reverb_response(&mut reverb, 0, 0.2);
        let right = reverb_response(&mut reverb, 1, 0.2);

        assert_ne!(left, right);
    }

    #[test]
    fn the_longest_decay_stays_stable() {
        let mut reverb = wet_reverb(8.0);

        let loudest = (0..480_000_u32)
            .map(|index| {
                let mix = reverb.next_mix();
                let input = if index % 2_000 < 1_000 { 1.0 } else { -1.0 };
                reverb.process_sample(0, input, mix).abs()
            })
            .fold(0.0, f64::max);

        assert!(loudest.is_finite() && loudest < 100.0, "reached {loudest}");
    }

    #[test]
    fn reset_silences_the_reverb() {
        let mut reverb = wet_reverb(8.0);
        reverb_response(&mut reverb, 0, 0.5);

        reverb.reset();

        let mix = reverb.next_mix();
        assert!((0..5_000).all(|_| reverb.process_sample(0, 0.0, mix) == 0.0));
    }

    #[test]
    fn damping_makes_the_highs_fade_before_the_lows() {
        // What changes from one sample to the next is mostly highs.
        let brightness_late = |damping_hz: f64| {
            let mut reverb = wet_reverb(2.0);
            reverb.damping_hz.set_base(damping_hz);
            reverb.update_parameters();

            let response = reverb_response(&mut reverb, 0, 1.0);
            let late = &response[24_000..];
            let changes: Vec<f64> = late.windows(2).map(|pair| pair[1] - pair[0]).collect();
            energy(&changes) / energy(late)
        };

        assert!(brightness_late(3_000.0) < brightness_late(MAX_DAMPING_HZ) * 0.1);
    }
}
