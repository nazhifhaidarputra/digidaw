//! Bit crusher: rounds samples to few levels and repeats them, like an early sampler.

#![allow(
    clippy::arithmetic_side_effects,
    reason = "sample arithmetic on clamped settings"
)]

use karbeat_utils::types::NormalizedF32;

use crate::interpolation::lerp;

/// Settings of a [`BitCrusher`].
#[derive(Clone, Copy, Debug)]
pub struct BitCrusherSettings {
    /// Resolution, from 1 to 16 bits. Fractions fade between resolutions.
    pub bits: f32,
    /// Rate the sound is sampled at again, in Hz.
    pub rate_hz: f32,
    pub mix: NormalizedF32,
}

/// A stereo bit crusher.
#[derive(Clone, Debug)]
pub struct BitCrusher {
    held: [f32; 2],
    /// Share of the next held sample that has passed.
    progress: f32,
    sample_rate: f32,
}

impl BitCrusher {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            held: [0.0; 2],
            progress: 1.0,
            sample_rate: sample_rate.max(1.0),
        }
    }

    pub fn reset(&mut self) {
        self.held = [0.0; 2];
        self.progress = 1.0;
    }

    pub fn process(&mut self, settings: &BitCrusherSettings, left: &mut [f32], right: &mut [f32]) {
        let step = (settings.rate_hz / self.sample_rate).clamp(0.001, 1.0);
        let levels = (settings.bits.clamp(1.0, 16.0) - 1.0).exp2();
        for (left, right) in left.iter_mut().zip(right.iter_mut()) {
            if self.progress >= 1.0 {
                self.progress -= 1.0;
                self.held = [*left, *right].map(|sample| (sample * levels).round() / levels);
            }
            self.progress += step;
            *left = lerp(settings.mix.get(), *left, self.held[0]);
            *right = lerp(settings.mix.get(), *right, self.held[1]);
        }
    }
}
