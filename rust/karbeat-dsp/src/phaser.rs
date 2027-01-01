//! Phaser: allpass filters turn the phase of a copy, and mixing it with the sound cuts moving
//! notches.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    reason = "stage counts are clamped to the fixed number of stages"
)]

use std::f32::consts::{PI, TAU};

use karbeat_utils::types::{BipolarF32, NormalizedF32};

use crate::{frame::Glides, interpolation::lerp, lfo::MAX_SWEEP_HZ};

/// Most allpass stages. Every two stages cut one notch.
pub const MAX_PHASER_STAGES: usize = 12;

/// Share of the output that goes round at full feedback.
pub const MAX_PHASER_FEEDBACK: f32 = 0.9;

/// Octaves that the notches move up and down at full depth.
pub const PHASER_OCTAVES: f32 = 3.0;

/// Samples between updates of the moving filters.
const UPDATE: usize = 16;

/// Settings of a [`Phaser`].
#[derive(Clone, Copy, Debug)]
pub struct PhaserSettings {
    pub stages: usize,
    pub rate_hz: f32,
    pub centre_hz: f32,
    /// How far the notches move: [`PHASER_OCTAVES`] up and down at 1.0.
    pub depth: NormalizedF32,
    pub feedback: BipolarF32,
    /// How far the channels move apart: half a turn at 1.0.
    pub spread: NormalizedF32,
    pub mix: NormalizedF32,
}

#[derive(Clone, Copy, Debug, Default)]
struct PhaserChannel {
    stages: [f32; MAX_PHASER_STAGES],
    last: f32,
    /// Tuning of the stages until the next update.
    gain: f32,
}

/// A stereo phaser.
#[derive(Clone, Debug)]
pub struct Phaser {
    channels: [PhaserChannel; 2],
    phase: f32,
    /// Samples until the notches move again. Counting them keeps the sound independent of the
    /// block size.
    until_update: usize,
    /// Centre in octaves, depth, and spread, one step per update.
    sweep: Glides<3>,
    /// Feedback and mix.
    levels: Glides<2>,
    sample_rate: f32,
}

impl Default for Phaser {
    fn default() -> Self {
        Self::new(48_000.0)
    }
}

impl Phaser {
    pub fn new(sample_rate: f32) -> Self {
        let sample_rate = sample_rate.max(1.0);
        Self {
            channels: [PhaserChannel::default(); 2],
            phase: 0.0,
            until_update: 0,
            sweep: Glides::new(f64::from(sample_rate) / UPDATE as f64),
            levels: Glides::new(f64::from(sample_rate)),
            sample_rate,
        }
    }

    pub fn reset(&mut self) {
        self.channels = [PhaserChannel::default(); 2];
        self.phase = 0.0;
        self.until_update = 0;
        self.sweep.reset();
        self.levels.reset();
    }

    /// Where the sweep is, in turns from 0.0 to 1.0.
    pub fn phase(&self) -> f64 {
        f64::from(self.phase)
    }

    pub fn set_phase(&mut self, phase: f64) {
        self.phase = phase.rem_euclid(1.0) as f32;
    }

    pub fn process(&mut self, settings: &PhaserSettings, left: &mut [f32], right: &mut [f32]) {
        let stages = settings.stages.clamp(2, MAX_PHASER_STAGES);
        self.sweep.aim([
            f64::from(settings.centre_hz.max(1.0).log2()),
            f64::from(PHASER_OCTAVES * settings.depth.get()),
            0.5 * f64::from(settings.spread.get()),
        ]);
        self.levels.aim([
            f64::from(MAX_PHASER_FEEDBACK * settings.feedback.get()),
            f64::from(0.5 * settings.mix.get()),
        ]);
        let rate = settings.rate_hz.clamp(0.0, MAX_SWEEP_HZ) / self.sample_rate;

        let length = left.len().min(right.len());
        let mut from = 0;
        while from < length {
            if self.until_update == 0 {
                self.update(rate);
            }
            let to = length.min(from + self.until_update);
            let pairs = left[from..to].iter_mut().zip(&mut right[from..to]);

            for (left, right) in pairs {
                let [feedback, mix] = self.levels.advance().map(|level| level as f32);

                for (state, sample) in self.channels.iter_mut().zip([left, right]) {
                    let input = *sample + feedback * state.last;
                    let turned = state.stages[..stages]
                        .iter_mut()
                        .fold(input, |signal, stage| {
                            let step = (signal - *stage) * state.gain;
                            let low = step + *stage;
                            *stage = low + step;
                            2.0 * low - signal
                        });
                    state.last = if turned.abs() < 1.0e-12 { 0.0 } else { turned };
                    *sample = lerp(mix, *sample, turned);
                }
            }
            self.until_update -= to - from;
            from = to;
        }
    }

    /// Moves the notches for the next [`UPDATE`] samples and drops inaudible memory.
    fn update(&mut self, rate: f32) {
        let [centre, depth, spread] = self.sweep.advance().map(|value| value as f32);

        for (side, state) in self.channels.iter_mut().enumerate() {
            let turn = (TAU * (self.phase + side as f32 * spread)).sin();
            let hertz = (centre + depth * turn).exp2();
            let limited = hertz.clamp(20.0, self.sample_rate * 0.45);
            let g = (PI * limited / self.sample_rate).tan();
            state.gain = g / (1.0 + g);

            if state.stages.iter().all(|stage| stage.abs() < 1.0e-12) {
                state.stages = [0.0; MAX_PHASER_STAGES];
            }
        }
        self.phase = (self.phase + rate * UPDATE as f32).fract();
        self.until_update = UPDATE;
    }
}
