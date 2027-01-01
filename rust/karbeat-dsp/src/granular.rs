//! A granular oscillator for one voice: plays a sound as a cloud of short, overlapping pieces.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "read positions are checked against the length of the sound before they index it"
)]

use std::f32::consts::TAU;

use karbeat_utils::types::NormalizedF32;

use crate::{interpolation::lerp, noise::NoiseGenerator};

/// Grains one voice plays at once. A new grain is skipped while all of them sound.
pub const MAX_GRAINS: usize = 24;

/// Interleaved audio that an oscillator plays from.
#[derive(Clone, Copy, Debug)]
pub struct SourceAudio<'a> {
    pub samples: &'a [f32],
    pub channels: usize,
    pub sample_rate: f32,
}

impl SourceAudio<'_> {
    pub fn frames(&self) -> usize {
        self.samples.len() / self.channels.max(1)
    }

    /// Left and right at a frame, or silence outside the sound. Mono plays on both sides.
    #[inline]
    fn frame(&self, index: usize) -> [f32; 2] {
        let base = index * self.channels;
        let Some(left) = self.samples.get(base) else {
            return [0.0; 2];
        };
        let right = if self.channels > 1 {
            self.samples.get(base + 1).unwrap_or(left)
        } else {
            left
        };
        [*left, *right]
    }

    /// Interpolates between frames. Positions outside the sound are silent.
    #[inline]
    pub fn at(&self, position: f64) -> [f32; 2] {
        if position < 0.0 {
            return [0.0; 2];
        }
        let index = position as usize;
        let share = (position - index as f64) as f32;
        let (from, to) = (self.frame(index), self.frame(index + 1));
        [lerp(share, from[0], to[0]), lerp(share, from[1], to[1])]
    }
}

/// Settings of a grain cloud for one stretch of samples.
#[derive(Clone, Copy, Debug)]
pub struct GranularSettings {
    /// Where grains start, as a share of the sound.
    pub position: NormalizedF32,
    /// Length of a grain.
    pub grain_seconds: f32,
    /// Grains started per second.
    pub density: f32,
    /// Playback speed: 1.0 is the recorded pitch.
    pub pitch: f32,
    /// How far grains start from `position`, as a share of the sound.
    pub spray: NormalizedF32,
    /// Share of the grains that play backwards.
    pub reverse: NormalizedF32,
    /// How far grains are panned at random.
    pub spread: NormalizedF32,
}

#[derive(Clone, Copy, Debug, Default)]
struct Grain {
    position: f64,
    step: f64,
    age: f32,
    /// Length in output samples. Zero marks a free slot.
    length: f32,
    gains: [f32; 2],
}

/// The grains of one voice.
#[derive(Clone, Debug)]
pub struct GranularOscillator {
    grains: [Grain; MAX_GRAINS],
    /// Output samples until the next grain starts.
    wait: f32,
    noise: NoiseGenerator,
}

impl GranularOscillator {
    pub fn new(seed: u32) -> Self {
        Self {
            grains: [Grain::default(); MAX_GRAINS],
            wait: 0.0,
            noise: NoiseGenerator::new(seed),
        }
    }

    /// Writes the next samples, with loudness kept even across densities and grain lengths.
    pub fn render(
        &mut self,
        source: &SourceAudio<'_>,
        settings: &GranularSettings,
        sample_rate: f32,
        left: &mut [f32],
        right: &mut [f32],
    ) {
        left.fill(0.0);
        right.fill(0.0);
        if source.frames() == 0 || source.channels == 0 || sample_rate <= 0.0 {
            return;
        }
        let interval = sample_rate / settings.density.clamp(0.5, 500.0);
        let frames = left.len().min(right.len());
        let mut from = 0;
        while from < frames {
            if self.wait < 1.0 {
                self.start_grain(source, settings, sample_rate);
                self.wait += interval;
            }
            // Grains start on whole samples, so everything up to the next start is one run.
            let run = (self.wait.floor() as usize).clamp(1, frames - from);
            self.render_grains(
                source,
                &mut left[from..from + run],
                &mut right[from..from + run],
            );
            self.wait -= run as f32;
            from += run;
        }
    }

    fn start_grain(
        &mut self,
        source: &SourceAudio<'_>,
        settings: &GranularSettings,
        sample_rate: f32,
    ) {
        // Every start draws the same count of random numbers, whatever the settings are, so
        // moving one control does not reshuffle the others.
        let [place, direction, side] = [(); 3].map(|()| self.noise.uniform());
        let Some(slot) = self.grains.iter_mut().find(|grain| grain.length <= 0.0) else {
            return;
        };
        let length = (settings.grain_seconds.clamp(0.002, 1.0) * sample_rate).max(2.0);
        let frames = source.frames() as f64;
        let share = settings.position.get() + place * settings.spray.get();
        let start = f64::from(share.clamp(0.0, 1.0)) * (frames - 1.0);
        let step = f64::from(settings.pitch * source.sample_rate / sample_rate);
        let backwards = 0.5 * (direction + 1.0) < settings.reverse.get();

        let overlap = (settings.density * length / sample_rate).max(1.0);
        let level = overlap.sqrt().recip();
        let pan = side * settings.spread.get();
        *slot = Grain {
            position: if backwards {
                start + step * f64::from(length)
            } else {
                start
            },
            step: if backwards { -step } else { step },
            age: 0.0,
            length,
            gains: [(1.0 - pan).min(1.0) * level, (1.0 + pan).min(1.0) * level],
        };
    }

    fn render_grains(&mut self, source: &SourceAudio<'_>, left: &mut [f32], right: &mut [f32]) {
        for grain in self.grains.iter_mut().filter(|grain| grain.length > 0.0) {
            for (left, right) in left.iter_mut().zip(right.iter_mut()) {
                if grain.age >= grain.length {
                    break;
                }
                let window = 0.5 - 0.5 * (TAU * grain.age / grain.length).cos();
                let [l, r] = source.at(grain.position);
                *left += l * window * grain.gains[0];
                *right += r * window * grain.gains[1];
                grain.position += grain.step;
                grain.age += 1.0;
            }
            if grain.age >= grain.length {
                grain.length = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn share(value: f32) -> NormalizedF32 {
        NormalizedF32::new(value)
    }

    fn settings() -> GranularSettings {
        GranularSettings {
            position: share(0.3),
            grain_seconds: 0.05,
            density: 80.0,
            pitch: 1.0,
            spray: share(0.2),
            reverse: share(0.0),
            spread: share(0.0),
        }
    }

    fn tone() -> Vec<f32> {
        (0..48_000_u16)
            .map(|index| 0.5 * (TAU * 480.0 * f32::from(index) / RATE).sin())
            .collect()
    }

    fn render(samples: &[f32], settings: &GranularSettings, block: usize) -> [Vec<f32>; 2] {
        let source = SourceAudio {
            samples,
            channels: 1,
            sample_rate: RATE,
        };
        let mut oscillator = GranularOscillator::new(4);
        let mut left = vec![0.0; 24_000];
        let mut right = left.clone();
        for (left, right) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
            oscillator.render(&source, settings, RATE, left, right);
        }
        [left, right]
    }

    fn rms(samples: &[f32]) -> f32 {
        (samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32).sqrt()
    }

    #[test]
    fn a_cloud_is_the_same_for_any_block_size() {
        let tone = tone();
        assert_eq!(
            render(&tone, &settings(), 32),
            render(&tone, &settings(), 480)
        );
    }

    #[test]
    fn density_and_length_keep_the_level() {
        let tone = tone();
        for (density, grain_seconds) in [(40.0, 0.05), (80.0, 0.1), (200.0, 0.1), (60.0, 0.3)] {
            let settings = GranularSettings {
                density,
                grain_seconds,
                ..settings()
            };
            let level = rms(&render(&tone, &settings, 64)[0]);
            assert!(
                (0.1..0.45).contains(&level),
                "{density} per second, {grain_seconds} s: {level}"
            );
        }
    }

    #[test]
    fn edges_silence_and_reverse_are_safe() {
        for (position, pitch) in [(0.0, 4.0), (1.0, 4.0), (1.0, 0.1)] {
            let settings = GranularSettings {
                position: share(position),
                pitch,
                spray: share(1.0),
                reverse: share(0.5),
                spread: share(1.0),
                ..settings()
            };
            let [left, right] = render(&tone(), &settings, 64);
            assert!(left.iter().chain(&right).all(|sample| sample.is_finite()));
            assert_ne!(left, right);
        }
        assert_eq!(rms(&render(&[], &settings(), 64)[0]), 0.0);
    }
}
