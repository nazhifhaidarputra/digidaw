//! Chorus: copies of the sound whose pitch drifts slowly, as in a group of players.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    reason = "delays are bounded by the lines built in Chorus::new"
)]

use std::{array::from_fn, f64::consts::TAU};

use karbeat_utils::types::NormalizedF32;

use crate::{delay::ModulatedDelayLine, frame::Glides, interpolation::lerp, lfo::MAX_SWEEP_HZ};

/// Most delayed copies per channel.
pub const MAX_CHORUS_VOICES: usize = 6;

/// Shortest and longest delay that the copies move around, in milliseconds.
pub const CHORUS_DELAY_MS: [f32; 2] = [2.0, 30.0];

/// How far the delay moves at full depth, in seconds.
const SWING_SECONDS: f64 = 0.006;

/// Shortest delay that a copy moves to, in seconds.
const SHORTEST_SECONDS: f64 = 0.001;

/// Settings of a [`Chorus`].
#[derive(Clone, Copy, Debug)]
pub struct ChorusSettings {
    pub rate_hz: f32,
    pub depth: NormalizedF32,
    /// Delay the copies move around.
    pub delay_ms: f32,
    /// Delayed copies per channel.
    pub voices: usize,
    /// How far the channels move apart: half a turn at 1.0.
    pub spread: NormalizedF32,
    pub mix: NormalizedF32,
}

/// A stereo chorus. Allocates only in [`Chorus::new`].
#[derive(Clone, Debug)]
pub struct Chorus {
    lines: [ModulatedDelayLine; 2],
    phase: f64,
    /// Delay, swing, spread, and mix.
    glides: Glides<4>,
    sample_rate: f64,
}

impl Default for Chorus {
    fn default() -> Self {
        Self::new(48_000.0)
    }
}

impl Chorus {
    pub fn new(sample_rate: f32) -> Self {
        let sample_rate = f64::from(sample_rate.max(1.0));
        let longest = (f64::from(CHORUS_DELAY_MS[1]) / 1_000.0 + SWING_SECONDS) * sample_rate;
        Self {
            lines: from_fn(|_| ModulatedDelayLine::new(longest)),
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

    /// Where the movement is, in turns from 0.0 to 1.0.
    pub fn phase(&self) -> f64 {
        self.phase
    }

    pub fn set_phase(&mut self, phase: f64) {
        self.phase = phase.rem_euclid(1.0);
    }

    pub fn process(&mut self, settings: &ChorusSettings, left: &mut [f32], right: &mut [f32]) {
        let step = f64::from(settings.rate_hz.clamp(0.0, MAX_SWEEP_HZ)) / self.sample_rate;
        let [shortest, longest] = CHORUS_DELAY_MS;
        let centre = f64::from(settings.delay_ms.clamp(shortest, longest)) / 1_000.0;
        let swing = SWING_SECONDS.min(centre - SHORTEST_SECONDS);
        self.glides.aim([
            centre * self.sample_rate,
            swing * self.sample_rate * f64::from(settings.depth.get()),
            0.5 * f64::from(settings.spread.get()),
            f64::from(settings.mix.get()),
        ]);

        let voices = settings.voices.clamp(1, MAX_CHORUS_VOICES);
        // Copies differ in phase, so their levels add up like noise and not like one tone.
        let level = 1.0 / (voices as f64).sqrt();

        for (left, right) in left.iter_mut().zip(right.iter_mut()) {
            let [centre, swing, spread, mix] = self.glides.advance();
            for (side, (line, sample)) in self.lines.iter_mut().zip([left, right]).enumerate() {
                let wet: f64 = (0..voices)
                    .map(|copy| {
                        let turn = copy as f64 / voices as f64 + side as f64 * spread;
                        line.read(centre + swing * (TAU * (self.phase + turn)).sin())
                    })
                    .sum();
                line.write(f64::from(*sample));
                *sample = lerp(mix as f32, *sample, (wet * level) as f32);
            }
            self.phase = (self.phase + step).fract();
        }
    }
}
