//! A wavetable oscillator for one voice: up to sixteen detuned copies of a wave, spread in
//! stereo, warped, and modulated by another oscillator.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    reason = "copy indices are bounded by MAX_UNISON, and phases stay between 0.0 and 1.0"
)]

use std::array::from_fn;

use karbeat_macros::EnumParam;
use karbeat_utils::types::NormalizedF32;
use serde::{Deserialize, Serialize};

use crate::{distortion::Warp, noise::NoiseGenerator, wavetable::Wavetable};

/// Copies one oscillator plays at most.
pub const MAX_UNISON: usize = 16;

/// Detune of the outermost copies at full detune, in semitones.
const MAX_DETUNE_SEMITONES: f32 = 1.0;

/// Phase modulation at full depth, in cycles.
const MAX_PHASE_SHIFT: f32 = 2.0;

/// Frequency modulation at full depth, as a multiple of the oscillator's own frequency.
const MAX_FREQUENCY_SHIFT: f32 = 8.0;

/// How another oscillator changes this one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum CrossModulation {
    #[default]
    Off,
    Frequency,
    Phase,
    Ring,
    Amplitude,
}

/// Pitch and level of every copy, shared by all voices of an oscillator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unison {
    voices: usize,
    ratios: [f32; MAX_UNISON],
    left: [f32; MAX_UNISON],
    right: [f32; MAX_UNISON],
}

impl Unison {
    /// `blend` is the level of the detuned copies against the ones in the middle. The total
    /// power stays the same for any number of copies.
    pub fn new(
        voices: usize,
        detune: NormalizedF32,
        blend: NormalizedF32,
        spread: NormalizedF32,
    ) -> Self {
        let voices = voices.clamp(1, MAX_UNISON);
        // From -1.0 for the lowest copy to 1.0 for the highest.
        let place = |index: usize| {
            if voices == 1 {
                0.0
            } else {
                2.0 * index as f32 / (voices - 1) as f32 - 1.0
            }
        };
        // An even number of copies has two in the middle, an odd number one.
        let level = |index: usize| {
            let from_middle = (2 * index + 1).abs_diff(voices);
            if from_middle <= 1 { 1.0 } else { blend.get() }
        };
        let power: f32 = (0..voices).map(|index| level(index).powi(2)).sum();
        let scale = power.sqrt().recip();

        // Neighbours go to opposite sides, so both sides get low and high copies.
        let pan = |index: usize| {
            let side = if index.is_multiple_of(2) { 1.0 } else { -1.0 };
            side * place(index) * spread.get()
        };
        Self {
            voices,
            ratios: from_fn(|index| {
                (place(index) * detune.get().powi(2) * MAX_DETUNE_SEMITONES / 12.0).exp2()
            }),
            left: from_fn(|index| level(index) * scale * (1.0 - pan(index)).min(1.0)),
            right: from_fn(|index| level(index) * scale * (1.0 + pan(index)).min(1.0)),
        }
    }
}

/// Settings of an oscillator for one stretch of samples.
#[derive(Clone, Copy)]
pub struct OscillatorSettings<'a> {
    pub table: &'a Wavetable,
    /// Place in the table, from the first frame to the last.
    pub position: NormalizedF32,
    /// Cycles per sample.
    pub increment: f32,
    pub warps: [Warp; 2],
    pub unison: &'a Unison,
    pub cross: CrossModulation,
    pub cross_depth: NormalizedF32,
}

/// Phases of one voice's oscillator.
#[derive(Clone, Debug, Default)]
pub struct WavetableOscillator {
    phases: [f32; MAX_UNISON],
}

impl WavetableOscillator {
    /// Starts a note at `phase`. `random` moves each copy by up to a full cycle.
    pub fn start(
        &mut self,
        phase: NormalizedF32,
        random: NormalizedF32,
        noise: &mut NoiseGenerator,
    ) {
        for copy in &mut self.phases {
            let offset = 0.5 * (noise.uniform() + 1.0) * random.get();
            *copy = (phase.get() + offset).fract();
        }
    }

    /// Writes the next samples. `modulator` is the other oscillator's output for the same
    /// samples; it is ignored while cross modulation is off.
    pub fn render(
        &mut self,
        settings: &OscillatorSettings<'_>,
        modulator: &[f32],
        left: &mut [f32],
        right: &mut [f32],
    ) {
        left.fill(0.0);
        right.fill(0.0);
        let depth = settings.cross_depth.get();
        let frequency_depth = match settings.cross {
            CrossModulation::Frequency => depth * depth * MAX_FREQUENCY_SHIFT,
            _ => 0.0,
        };
        let phase_depth = match settings.cross {
            CrossModulation::Phase => depth * depth * MAX_PHASE_SHIFT,
            _ => 0.0,
        };
        let [first, second] = settings.warps;
        let speed = first.speed() * second.speed() * (1.0 + frequency_depth);
        let unison = settings.unison;

        for copy in 0..unison.voices {
            let increment = settings.increment * unison.ratios[copy];
            let view = settings
                .table
                .view(settings.position.get(), increment * speed);
            let (gain_left, gain_right) = (unison.left[copy], unison.right[copy]);
            let mut phase = self.phases[copy];

            for (index, (left, right)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
                let input = modulator.get(index).copied().unwrap_or(0.0);
                let shifted = wrap(phase + input * phase_depth);
                let warped = first.phase(shifted);
                let read = view.at(second.phase(warped));
                let sample = first.shape(second.shape(read, warped), shifted);
                *left += sample * gain_left;
                *right += sample * gain_right;
                phase = wrap(phase + increment * (1.0 + input * frequency_depth));
            }
            self.phases[copy] = phase;
        }

        let amplitude: fn(f32) -> f32 = match settings.cross {
            CrossModulation::Ring => |input| input,
            CrossModulation::Amplitude => |input| 0.5 * (1.0 + input),
            _ => return,
        };
        for ((left, right), input) in left.iter_mut().zip(right.iter_mut()).zip(modulator) {
            let gain = 1.0 + depth * (amplitude(*input) - 1.0);
            *left *= gain;
            *right *= gain;
        }
    }
}

/// The phase within its cycle, from 0.0 up to but not including 1.0.
#[inline]
fn wrap(phase: f32) -> f32 {
    let wrapped = phase - phase.floor();
    // A tiny negative phase rounds up to exactly 1.0.
    if wrapped >= 1.0 { 0.0 } else { wrapped }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;
    use crate::{distortion::DistortionType, wavetable::BuiltinTable};

    fn zero() -> NormalizedF32 {
        NormalizedF32::new(0.0)
    }

    fn one() -> NormalizedF32 {
        NormalizedF32::new(1.0)
    }

    fn no_warp() -> Warp {
        Warp::new(DistortionType::None, zero())
    }

    fn rms(samples: &[f32]) -> f32 {
        (samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32).sqrt()
    }

    fn render(
        table: &Wavetable,
        unison: &Unison,
        cross: CrossModulation,
        modulator: &[f32],
    ) -> [Vec<f32>; 2] {
        let mut oscillator = WavetableOscillator::default();
        if unison.voices > 1 {
            oscillator.start(zero(), one(), &mut NoiseGenerator::new(11));
        }
        let settings = OscillatorSettings {
            table,
            position: zero(),
            increment: 440.0 / 48_000.0,
            warps: [no_warp(); 2],
            unison,
            cross,
            cross_depth: one(),
        };
        let mut left = vec![0.0; 48_000];
        let mut right = left.clone();
        for ((left, right), modulator) in left
            .chunks_mut(32)
            .zip(right.chunks_mut(32))
            .zip(modulator.chunks(32))
        {
            oscillator.render(&settings, modulator, left, right);
        }
        [left, right]
    }

    #[test]
    fn a_single_copy_plays_the_requested_pitch() {
        let table = BuiltinTable::BasicShapes.build();
        let unison = Unison::new(1, one(), one(), one());
        let [left, right] = render(&table, &unison, CrossModulation::Off, &[0.0; 48_000]);
        assert_eq!(left, right);
        let crossings = left
            .windows(2)
            .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
            .count();
        assert!((439..=440).contains(&crossings), "{crossings}");
        assert!((rms(&left) - 0.5_f32.sqrt()).abs() < 0.01);
    }

    #[test]
    fn unison_keeps_the_level_and_widens_the_image() {
        let table = BuiltinTable::BasicShapes.build();
        let detune = NormalizedF32::new(0.6);
        let silence = [0.0; 48_000];
        let single = render(
            &table,
            &Unison::new(1, detune, one(), zero()),
            CrossModulation::Off,
            &silence,
        );
        for voices in [2, 7, 16] {
            let narrow = Unison::new(voices, detune, one(), zero());
            let [left, right] = render(&table, &narrow, CrossModulation::Off, &silence);
            assert_eq!(left, right);
            let ratio = rms(&left) / rms(&single[0]);
            assert!((0.7..1.4).contains(&ratio), "{voices} copies: {ratio}");

            let wide = Unison::new(voices, detune, one(), one());
            let [left, right] = render(&table, &wide, CrossModulation::Off, &silence);
            let side: Vec<f32> = left.iter().zip(&right).map(|(l, r)| l - r).collect();
            assert!(rms(&side) > 0.2, "{voices} copies");
        }
    }

    #[test]
    fn every_cross_modulation_changes_the_sound_and_stays_finite() {
        let table = BuiltinTable::BasicShapes.build();
        let unison = Unison::new(1, zero(), one(), zero());
        let modulator: Vec<f32> = (0..48_000_u16)
            .map(|index| (TAU * 110.0 * f32::from(index) / 48_000.0).sin())
            .collect();
        let [plain, _] = render(&table, &unison, CrossModulation::Off, &modulator);
        for cross in [
            CrossModulation::Frequency,
            CrossModulation::Phase,
            CrossModulation::Ring,
            CrossModulation::Amplitude,
        ] {
            let [left, _] = render(&table, &unison, cross, &modulator);
            assert!(left.iter().all(|sample| sample.abs() <= 1.01), "{cross:?}");
            let change: Vec<f32> = left.iter().zip(&plain).map(|(a, b)| a - b).collect();
            assert!(rms(&change) > 0.1, "{cross:?}");
        }
    }
}
