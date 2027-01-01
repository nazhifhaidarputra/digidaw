//! Filters for single synth voices. Their cutoff can move at audio speed without blowing up,
//! which the direct-form biquads in [`crate::filter`] cannot promise.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "coefficients come from clamped settings, and stage indices from fixed-size arrays"
)]

use std::{array::from_fn, f32::consts::PI};

use karbeat_macros::EnumParam;
use karbeat_plugin_types::Db;
use karbeat_utils::types::NormalizedF32;
use serde::{Deserialize, Serialize};

use crate::{delay::ModulatedDelayLine, interpolation::lerp};

/// Lowest cutoff, in Hz.
pub const MIN_CUTOFF_HZ: f32 = 20.0;

/// Highest cutoff, in Hz, unless Nyquist is lower.
pub const MAX_CUTOFF_HZ: f32 = 20_000.0;

/// Allpass stages of the diffuser.
const DIFFUSER_STAGES: usize = 16;

/// Levels below this are inaudible. Dropping them keeps the processor out of denormal numbers,
/// which are many times slower.
const SILENCE: f32 = 1.0e-12;

/// Formants of the vowels A, E, I, O, and U, in Hz.
const VOWELS: [[f32; 3]; 5] = [
    [800.0, 1150.0, 2900.0],
    [400.0, 1700.0, 2600.0],
    [300.0, 2250.0, 3000.0],
    [450.0, 800.0, 2830.0],
    [325.0, 700.0, 2530.0],
];

/// Level of each formant against the first.
const FORMANT_LEVELS: [f32; 3] = [1.0, 0.6, 0.35];

/// What a [`VoiceFilter`] does to the sound.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum VoiceFilterType {
    #[default]
    Lp12,
    Lp24,
    Hp12,
    Hp24,
    Bp12,
    Bp24,
    Notch,
    Comb,
    /// Vowels. The cutoff moves from A to U.
    Formant,
    /// Four saturating low-pass stages in one feedback loop, like a transistor ladder.
    Ladder,
    /// A ladder that keeps its bass out of the feedback and squeals at high resonance.
    Acid,
    /// Smears the phase around the cutoff, which turns clicks into chirps.
    Diffuser,
}

/// Settings of a [`VoiceFilter`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoiceFilterSettings {
    pub kind: VoiceFilterType,
    pub cutoff_hz: f32,
    pub resonance: NormalizedF32,
    pub drive: Db<f32>,
}

/// Coefficients of a two-pole filter in topology-preserving form.
#[derive(Clone, Copy, Debug, Default)]
struct SvfCoefficients {
    damping: f32,
    a1: f32,
    a2: f32,
    a3: f32,
}

impl SvfCoefficients {
    /// `g` is the warped cutoff. `damping` is the inverse of the quality factor.
    fn new(g: f32, damping: f32) -> Self {
        let a1 = 1.0 / (1.0 + g * (g + damping));
        Self {
            damping,
            a1,
            a2: g * a1,
            a3: g * g * a1,
        }
    }
}

/// What a two-pole filter makes of one sample.
#[derive(Clone, Copy)]
struct SvfOutput {
    low: f32,
    band: f32,
    high: f32,
}

/// Memory of a two-pole filter.
#[derive(Clone, Copy, Debug, Default)]
struct Svf {
    first: f32,
    second: f32,
}

impl Svf {
    #[inline]
    fn process(&mut self, input: f32, c: &SvfCoefficients) -> SvfOutput {
        let v3 = input - self.second;
        let band = c.a1 * self.first + c.a2 * v3;
        let low = self.second + c.a2 * self.first + c.a3 * v3;
        self.first = 2.0 * band - self.first;
        self.second = 2.0 * low - self.second;
        SvfOutput {
            low,
            band,
            high: input - c.damping * band - low,
        }
    }

    fn drop_silence(&mut self) {
        if self.first.abs() < SILENCE && self.second.abs() < SILENCE {
            *self = Self::default();
        }
    }
}

/// Memory of a ladder: its four stages, and the bass taken out of the feedback.
#[derive(Clone, Copy, Debug, Default)]
struct Ladder {
    stages: [f32; 4],
    feedback_bass: f32,
}

/// Coefficients of a [`Ladder`].
#[derive(Clone, Copy, Debug, Default)]
struct LadderCoefficients {
    /// Gain of one stage from input to output within a sample.
    stage: f32,
    feedback: f32,
    /// Share of the way the bass follower moves per sample. Zero keeps all bass in the loop.
    bass: f32,
}

impl Ladder {
    /// Returns the output after the third and the fourth stage.
    #[inline]
    fn process(&mut self, input: f32, c: &LadderCoefficients) -> [f32; 2] {
        let g = c.stage;
        let rest = 1.0 - g;
        // What the last stage will put out for no input. It makes the loop delay-free.
        let held = self
            .stages
            .iter()
            .fold(0.0, |held, stage| held * g + stage * rest);
        let loop_gain = g * g * g * g;
        let wanted = input + c.feedback * (self.feedback_bass - held);
        let mut signal = (wanted / (1.0 + c.feedback * loop_gain)).tanh();

        let mut third = 0.0;
        for (index, stage) in self.stages.iter_mut().enumerate() {
            let step = (signal - *stage) * g;
            signal = step + *stage;
            *stage = signal + step;
            if index == 2 {
                third = signal;
            }
        }
        self.feedback_bass += c.bass * (signal - self.feedback_bass);
        [third, signal]
    }

    fn drop_silence(&mut self) {
        if self.stages.iter().all(|stage| stage.abs() < SILENCE) {
            *self = Self::default();
        }
    }
}

/// Memory of one channel, for every filter type.
#[derive(Clone, Debug)]
struct ChannelState {
    svf: [Svf; DIFFUSER_STAGES],
    ladder: Ladder,
    comb: ModulatedDelayLine,
}

/// Coefficients of the filter type in use.
#[derive(Clone, Copy, Debug)]
struct Coefficients {
    kind: VoiceFilterType,
    drive: f32,
    svf: SvfCoefficients,
    formants: [SvfCoefficients; 3],
    ladder: LadderCoefficients,
    comb_delay: f64,
    comb_feedback: f32,
}

/// A stereo filter for one voice. Allocates only in [`VoiceFilter::new`].
#[derive(Clone, Debug)]
pub struct VoiceFilter {
    sample_rate: f32,
    channels: [ChannelState; 2],
    coefficients: Coefficients,
}

impl Default for VoiceFilter {
    fn default() -> Self {
        Self::new(48_000.0)
    }
}

impl VoiceFilter {
    pub fn new(sample_rate: f32) -> Self {
        let sample_rate = sample_rate.max(1.0);
        let longest = f64::from(sample_rate / MIN_CUTOFF_HZ);
        let mut filter = Self {
            sample_rate,
            channels: from_fn(|_| ChannelState {
                svf: [Svf::default(); DIFFUSER_STAGES],
                ladder: Ladder::default(),
                comb: ModulatedDelayLine::new(longest),
            }),
            coefficients: Coefficients {
                kind: VoiceFilterType::default(),
                drive: 1.0,
                svf: SvfCoefficients::default(),
                formants: [SvfCoefficients::default(); 3],
                ladder: LadderCoefficients::default(),
                comb_delay: longest,
                comb_feedback: 0.0,
            },
        };
        filter.set(&VoiceFilterSettings {
            kind: VoiceFilterType::default(),
            cutoff_hz: MAX_CUTOFF_HZ,
            resonance: NormalizedF32::new(0.0),
            drive: Db::new(0.0),
        });
        filter
    }

    /// Forgets the sound so far, for a new note.
    pub fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.svf = [Svf::default(); DIFFUSER_STAGES];
            channel.ladder = Ladder::default();
            channel.comb.reset();
        }
    }

    fn warped(&self, hertz: f32) -> f32 {
        let highest = MAX_CUTOFF_HZ.min(self.sample_rate * 0.45);
        (PI * hertz.clamp(MIN_CUTOFF_HZ, highest) / self.sample_rate).tan()
    }

    /// Applies new settings from the next sample on. Switching the type clears the memory.
    pub fn set(&mut self, settings: &VoiceFilterSettings) {
        if settings.kind != self.coefficients.kind {
            self.reset();
        }
        let resonance = settings.resonance.get();
        let g = self.warped(settings.cutoff_hz);
        let c = &mut self.coefficients;
        c.kind = settings.kind;
        c.drive = settings.drive.to_linear().get().max(1.0);

        match settings.kind {
            VoiceFilterType::Comb => {
                let hertz = settings.cutoff_hz.clamp(MIN_CUTOFF_HZ, MAX_CUTOFF_HZ);
                c.comb_delay = f64::from(self.sample_rate / hertz);
                c.comb_feedback = resonance * 0.98;
            }
            VoiceFilterType::Formant => {
                let octaves = (settings.cutoff_hz.max(MIN_CUTOFF_HZ) / MIN_CUTOFF_HZ).log2();
                let range = (MAX_CUTOFF_HZ / MIN_CUTOFF_HZ).log2();
                let place = (octaves / range).clamp(0.0, 1.0) * (VOWELS.len() - 1) as f32;
                let from = place as usize;
                let to = (from + 1).min(VOWELS.len() - 1);
                let damping = 0.4 - 0.36 * resonance;
                let hertz: [f32; 3] = from_fn(|index| {
                    lerp(place - from as f32, VOWELS[from][index], VOWELS[to][index])
                });
                self.coefficients.formants =
                    hertz.map(|hertz| SvfCoefficients::new(self.warped(hertz), damping));
            }
            VoiceFilterType::Ladder => {
                c.ladder = LadderCoefficients {
                    stage: g / (1.0 + g),
                    feedback: 4.1 * resonance,
                    bass: 0.0,
                };
            }
            VoiceFilterType::Acid => {
                c.ladder = LadderCoefficients {
                    stage: g / (1.0 + g),
                    feedback: 4.6 * resonance,
                    bass: (2.0 * PI * 100.0 / self.sample_rate).min(1.0),
                };
            }
            VoiceFilterType::Diffuser => c.svf = SvfCoefficients::new(g, 2.0 - 1.7 * resonance),
            // Two stages in a row resonate twice, so each gets less.
            VoiceFilterType::Lp24 | VoiceFilterType::Hp24 | VoiceFilterType::Bp24 => {
                c.svf = SvfCoefficients::new(g, 1.41 - 1.2 * resonance);
            }
            _ => c.svf = SvfCoefficients::new(g, 1.41 - 1.37 * resonance),
        }
    }

    /// Filters both channels in place.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        let c = self.coefficients;
        for (state, samples) in self.channels.iter_mut().zip([left, right]) {
            for sample in samples.iter_mut() {
                let input = if c.drive > 1.0 {
                    (*sample * c.drive).tanh()
                } else {
                    *sample
                };
                *sample = state.process(input, &c);
            }
            state.svf.iter_mut().for_each(Svf::drop_silence);
            state.ladder.drop_silence();
        }
    }
}

impl ChannelState {
    #[inline]
    fn process(&mut self, input: f32, c: &Coefficients) -> f32 {
        let first = &mut self.svf[0];
        match c.kind {
            VoiceFilterType::Lp12 => first.process(input, &c.svf).low,
            VoiceFilterType::Hp12 => first.process(input, &c.svf).high,
            VoiceFilterType::Bp12 => first.process(input, &c.svf).band,
            VoiceFilterType::Lp24 => {
                let once = first.process(input, &c.svf).low;
                self.svf[1].process(once, &c.svf).low
            }
            VoiceFilterType::Hp24 => {
                let once = first.process(input, &c.svf).high;
                self.svf[1].process(once, &c.svf).high
            }
            VoiceFilterType::Bp24 => {
                let once = first.process(input, &c.svf).band;
                self.svf[1].process(once, &c.svf).band
            }
            VoiceFilterType::Notch => {
                let output = first.process(input, &c.svf);
                output.low + output.high
            }
            VoiceFilterType::Comb => {
                let echo = self.comb.read(c.comb_delay) as f32;
                let looped = input + echo * c.comb_feedback;
                let kept = if looped.abs() < SILENCE { 0.0 } else { looped };
                self.comb.write(f64::from(kept));
                looped * (1.0 - 0.5 * c.comb_feedback)
            }
            VoiceFilterType::Formant => {
                self.svf
                    .iter_mut()
                    .zip(&c.formants)
                    .zip(FORMANT_LEVELS)
                    .map(|((svf, c), level)| svf.process(input, c).band * c.damping * level)
                    .sum::<f32>()
                    * 2.0
            }
            VoiceFilterType::Ladder => {
                // The feedback takes bass away; some extra input gives part of it back.
                let input = input * (1.0 + 0.4 * c.ladder.feedback);
                self.ladder.process(input, &c.ladder)[1]
            }
            VoiceFilterType::Acid => {
                let input = input * (1.0 + 0.25 * c.ladder.feedback);
                self.ladder.process(input, &c.ladder)[0]
            }
            VoiceFilterType::Diffuser => self.svf.iter_mut().fold(input, |signal, svf| {
                signal - 2.0 * c.svf.damping * svf.process(signal, &c.svf).band
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;
    use crate::noise::{NoiseColor, NoiseGenerator};

    const RATE: f32 = 48_000.0;
    const KINDS: [VoiceFilterType; 12] = [
        VoiceFilterType::Lp12,
        VoiceFilterType::Lp24,
        VoiceFilterType::Hp12,
        VoiceFilterType::Hp24,
        VoiceFilterType::Bp12,
        VoiceFilterType::Bp24,
        VoiceFilterType::Notch,
        VoiceFilterType::Comb,
        VoiceFilterType::Formant,
        VoiceFilterType::Ladder,
        VoiceFilterType::Acid,
        VoiceFilterType::Diffuser,
    ];

    fn settings(kind: VoiceFilterType, cutoff_hz: f32, resonance: f32) -> VoiceFilterSettings {
        VoiceFilterSettings {
            kind,
            cutoff_hz,
            resonance: NormalizedF32::new(resonance),
            drive: Db::new(0.0),
        }
    }

    /// Gain of a quiet sine through the filter, once it has settled.
    fn gain(settings: &VoiceFilterSettings, hertz: f32) -> f32 {
        let mut filter = VoiceFilter::new(RATE);
        filter.set(settings);
        let mut left: Vec<f32> = (0..48_000_u16)
            .map(|index| 0.01 * (TAU * hertz * f32::from(index) / RATE).sin())
            .collect();
        let mut right = left.clone();
        filter.process(&mut left, &mut right);
        assert_eq!(left, right);
        let peak = left[24_000..]
            .iter()
            .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
        peak / 0.01
    }

    #[test]
    fn passbands_and_stopbands_are_where_they_should_be() {
        use VoiceFilterType::{Bp12, Diffuser, Hp12, Hp24, Ladder, Lp12, Lp24, Notch};
        for (kind, low, middle, high) in [
            (Lp12, 0.9..1.1, 0.5..0.8, 0.0..0.02),
            (Lp24, 0.9..1.1, 0.3..0.7, 0.0..0.001),
            (Hp12, 0.0..0.02, 0.5..0.8, 0.9..1.1),
            (Hp24, 0.0..0.001, 0.3..0.7, 0.9..1.1),
            (Bp12, 0.0..0.15, 0.5..0.8, 0.0..0.15),
            (Notch, 0.9..1.1, 0.0..0.05, 0.9..1.1),
            (Ladder, 0.9..1.1, 0.2..0.3, 0.0..0.001),
            (Diffuser, 0.95..1.05, 0.95..1.05, 0.95..1.05),
        ] {
            let settings = settings(kind, 1_000.0, 0.0);
            for (hertz, expected) in [(100.0, low), (1_000.0, middle), (10_000.0, high)] {
                let gain = gain(&settings, hertz);
                assert!(expected.contains(&gain), "{kind:?} at {hertz} Hz: {gain}");
            }
        }
    }

    #[test]
    fn filters_survive_full_resonance_and_fast_sweeps() {
        for kind in KINDS {
            let mut filter = VoiceFilter::new(RATE);
            let mut noise = NoiseGenerator::new(3);
            let mut sweep = NoiseGenerator::new(5);
            let mut loudest = 0.0_f32;
            for _ in 0..12_000 {
                let cutoff = 20.0 * 1000.0_f32.powf(0.5 * (sweep.uniform() + 1.0));
                filter.set(&VoiceFilterSettings {
                    drive: Db::new(24.0),
                    ..settings(kind, cutoff, 1.0)
                });
                let mut left = [(); 8].map(|()| noise.next(NoiseColor::White));
                let mut right = left;
                filter.process(&mut left, &mut right);
                loudest = left
                    .iter()
                    .fold(loudest, |peak, sample| peak.max(sample.abs()));
                assert!(left.iter().all(|sample| sample.is_finite()), "{kind:?}");
            }
            assert!(loudest < 60.0, "{kind:?} peaks at {loudest}");
        }
    }

    #[test]
    fn ladders_ring_on_at_full_resonance_and_fade_without_it() {
        for kind in [VoiceFilterType::Ladder, VoiceFilterType::Acid] {
            for (resonance, rings) in [(1.0, true), (0.3, false)] {
                let mut filter = VoiceFilter::new(RATE);
                filter.set(&settings(kind, 1_000.0, resonance));
                let mut left = vec![0.0; 96_000];
                left[0] = 1.0;
                let mut right = left.clone();
                filter.process(&mut left, &mut right);
                let tail = left[90_000..]
                    .iter()
                    .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
                assert_eq!(tail > 0.01, rings, "{kind:?} at {resonance}: {tail}");
            }
        }
    }
}
