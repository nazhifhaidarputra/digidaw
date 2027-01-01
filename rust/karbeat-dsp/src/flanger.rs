//! Flanger: the sound against a copy with a very short, moving delay, which sweeps a row of
//! notches through it.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    reason = "delays are bounded by the lines built in Flanger::new"
)]

use std::{array::from_fn, f64::consts::TAU};

use karbeat_utils::types::{BipolarF32, NormalizedF32};

use crate::{delay::ModulatedDelayLine, frame::Glides, interpolation::lerp, lfo::MAX_SWEEP_HZ};

/// Shortest and longest delay that a sweep starts from, in milliseconds.
pub const FLANGER_DELAY_MS: [f32; 2] = [0.1, 10.0];

/// How much longer the delay gets at full depth, in milliseconds.
pub const FLANGER_SWEEP_MS: f32 = 7.5;

/// Share of the echo that goes round at full feedback.
pub const MAX_FLANGER_FEEDBACK: f32 = 0.95;

/// Settings of a [`Flanger`].
#[derive(Clone, Copy, Debug)]
pub struct FlangerSettings {
    pub rate_hz: f32,
    pub depth: NormalizedF32,
    /// Shortest delay of the sweep.
    pub delay_ms: f32,
    /// Negative feedback puts the peaks where the notches were.
    pub feedback: BipolarF32,
    /// How far the channels move apart: half a turn at 1.0.
    pub spread: NormalizedF32,
    pub mix: NormalizedF32,
}

/// A stereo flanger. Allocates only in [`Flanger::new`].
#[derive(Clone, Debug)]
pub struct Flanger {
    lines: [ModulatedDelayLine; 2],
    phase: f64,
    /// Shortest delay, sweep, feedback, spread, and mix.
    glides: Glides<5>,
    sample_rate: f64,
}

impl Default for Flanger {
    fn default() -> Self {
        Self::new(48_000.0)
    }
}

impl Flanger {
    pub fn new(sample_rate: f32) -> Self {
        let sample_rate = f64::from(sample_rate.max(1.0));
        let longest = f64::from(FLANGER_DELAY_MS[1] + FLANGER_SWEEP_MS) / 1_000.0;
        Self {
            lines: from_fn(|_| ModulatedDelayLine::new(longest * sample_rate)),
            phase: 0.0,
            glides: Glides::new(sample_rate),
            sample_rate,
        }
    }

    pub fn reset(&mut self) {
        self.lines.iter_mut().for_each(ModulatedDelayLine::reset);
        self.phase = 0.0;
        self.glides.reset();
    }

    /// Where the sweep is, in turns from 0.0 to 1.0.
    pub fn phase(&self) -> f64 {
        self.phase
    }

    pub fn set_phase(&mut self, phase: f64) {
        self.phase = phase.rem_euclid(1.0);
    }

    pub fn process(&mut self, settings: &FlangerSettings, left: &mut [f32], right: &mut [f32]) {
        let step = f64::from(settings.rate_hz.clamp(0.0, MAX_SWEEP_HZ)) / self.sample_rate;
        let samples = |ms: f32| f64::from(ms) / 1_000.0 * self.sample_rate;
        let [shortest, longest] = FLANGER_DELAY_MS;
        self.glides.aim([
            samples(settings.delay_ms.clamp(shortest, longest)),
            samples(FLANGER_SWEEP_MS) * f64::from(settings.depth.get()),
            f64::from(MAX_FLANGER_FEEDBACK * settings.feedback.get()),
            0.5 * f64::from(settings.spread.get()),
            f64::from(0.5 * settings.mix.get()),
        ]);

        for (left, right) in left.iter_mut().zip(right.iter_mut()) {
            let [shortest, sweep, feedback, spread, mix] = self.glides.advance();
            for (side, (line, sample)) in self.lines.iter_mut().zip([left, right]).enumerate() {
                let turn = TAU * (self.phase + side as f64 * spread);
                let delay = shortest + sweep * (0.5 - 0.5 * turn.cos());
                let echo = line.read(delay) as f32;
                let looped = *sample + echo * feedback as f32;
                line.write(f64::from(if looped.abs() < 1.0e-12 { 0.0 } else { looped }));
                *sample = lerp(mix as f32, *sample, echo);
            }
            self.phase = (self.phase + step).fract();
        }
    }
}
