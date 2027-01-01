//! A spectral oscillator for one voice. A sound is split into short spectra once, and voices
//! put them together again at any pitch and any speed, or stand still on one of them.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "bin and frame indices are bounded by the sizes the buffers were built with"
)]

use std::{
    f32::consts::TAU,
    fmt::{Debug, Formatter, Result as FmtResult},
    sync::Arc,
};

use karbeat_utils::types::NormalizedF32;
use realfft::{ComplexToReal, RealFftPlanner, num_complex::Complex32};

use crate::{granular::SourceAudio, interpolation::lerp};

/// Samples per spectrum.
const SIZE: usize = 2048;

/// Samples between spectra. A quarter of the size lets neighbours blend without a ripple.
const HOP: usize = SIZE / 4;

const BINS: usize = SIZE / 2 + 1;

/// Longest part of a sound that is analysed.
pub const MAX_SPECTRAL_SECONDS: f32 = 30.0;

/// What four overlapping squared Hann windows add up to.
const WINDOW_SUM: f32 = 1.5;

fn hann() -> Vec<f32> {
    (0..SIZE)
        .map(|index| 0.5 - 0.5 * (TAU * index as f32 / SIZE as f32).cos())
        .collect()
}

/// Level and exact frequency of what a bin holds.
#[derive(Clone, Copy, Debug, Default)]
struct Partial {
    level: f32,
    /// In cycles per sample of the analysed sound.
    frequency: f32,
}

/// The spectra of a sound.
#[derive(Clone, Debug)]
pub struct SpectralSource {
    partials: Vec<Partial>,
    frames: usize,
    sample_rate: f32,
}

impl SpectralSource {
    /// Analyses up to [`MAX_SPECTRAL_SECONDS`] of a sound, mixed to mono. Takes a while and
    /// allocates, so call it off the audio thread. Returns `None` for an empty sound.
    pub fn analyse(source: &SourceAudio<'_>) -> Option<Self> {
        let channels = source.channels.max(1);
        let longest = (source.sample_rate * MAX_SPECTRAL_SECONDS) as usize;
        let mono: Vec<f32> = source
            .samples
            .chunks_exact(channels)
            .take(longest)
            .map(|frame| frame.iter().sum::<f32>() / channels as f32)
            .collect();
        if mono.is_empty() || source.sample_rate <= 0.0 {
            return None;
        }

        let window = hann();
        let forward = RealFftPlanner::<f32>::new().plan_fft_forward(SIZE);
        let mut input = forward.make_input_vec();
        let mut output = forward.make_output_vec();
        let mut scratch = forward.make_scratch_vec();
        let mut transform = |start: usize| -> Option<Vec<Complex32>> {
            for (index, (value, gain)) in input.iter_mut().zip(&window).enumerate() {
                // Spectrum zero is centred on the first sample.
                let sample = (start + index).checked_sub(SIZE / 2);
                *value = sample
                    .and_then(|index| mono.get(index))
                    .copied()
                    .unwrap_or(0.0)
                    * gain;
            }
            forward
                .process_with_scratch(&mut input, &mut output, &mut scratch)
                .ok()?;
            Some(output.clone())
        };

        let frames = mono.len() / HOP + 1;
        let mut partials = Vec::with_capacity(frames * BINS);
        for frame in 0..frames {
            let now = transform(frame * HOP)?;
            // One sample later, every partial has turned by exactly its frequency.
            let later = transform(frame * HOP + 1)?;
            partials.extend(now.iter().zip(&later).map(|(now, later)| {
                let turned = (later * now.conj()).arg() / TAU;
                Partial {
                    level: now.norm() * 2.0 / SIZE as f32,
                    frequency: if turned < 0.0 { turned + 1.0 } else { turned }.min(0.5),
                }
            }));
        }
        Some(Self {
            partials,
            frames,
            sample_rate: source.sample_rate,
        })
    }

    /// Length of the analysed part.
    pub fn seconds(&self) -> f32 {
        (self.frames * HOP) as f32 / self.sample_rate
    }

    fn frame(&self, index: usize) -> &[Partial] {
        let start = index.min(self.frames - 1) * BINS;
        &self.partials[start..start + BINS]
    }
}

/// Settings of a spectral oscillator for one stretch of samples.
#[derive(Clone, Copy, Debug)]
pub struct SpectralSettings {
    /// Place in the sound. Moving it scans the sound without changing the pitch.
    pub position: NormalizedF32,
    /// 1.0 is the recorded pitch.
    pub pitch: f32,
    /// Moves every partial by the same distance, in Hz, which makes the sound inharmonic.
    pub shift_hz: f32,
    /// Partials outside these limits are left out.
    pub low_cut_hz: f32,
    pub high_cut_hz: f32,
    /// How long partials linger after they faded in the sound.
    pub smear: NormalizedF32,
}

/// Puts the spectra of a [`SpectralSource`] together for one voice. Allocates only in
/// [`SpectralOscillator::new`].
#[derive(Clone)]
pub struct SpectralOscillator {
    inverse: Arc<dyn ComplexToReal<f32>>,
    window: Vec<f32>,
    /// Phase each output bin has reached, in cycles.
    phases: Vec<f32>,
    /// Level each output bin lingers at.
    levels: Vec<f32>,
    targets: Vec<Partial>,
    spectrum: Vec<Complex32>,
    scratch: Vec<Complex32>,
    wave: Vec<f32>,
    /// The sum of the overlapping waves that are still sounding.
    overlap: Vec<f32>,
    /// Samples of `overlap` that were played already.
    played: usize,
}

impl Debug for SpectralOscillator {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("SpectralOscillator")
            .field("played", &self.played)
            .finish_non_exhaustive()
    }
}

impl SpectralOscillator {
    pub fn new() -> Self {
        let inverse = RealFftPlanner::<f32>::new().plan_fft_inverse(SIZE);
        Self {
            window: hann(),
            phases: vec![0.0; BINS],
            levels: vec![0.0; BINS],
            targets: vec![Partial::default(); BINS],
            spectrum: inverse.make_input_vec(),
            scratch: inverse.make_scratch_vec(),
            wave: inverse.make_output_vec(),
            overlap: vec![0.0; SIZE],
            played: HOP,
            inverse,
        }
    }

    /// Starts a note at full level: the waves that would have started before it are added
    /// already, so nothing fades in.
    pub fn start(&mut self, source: &SpectralSource, settings: &SpectralSettings, rate: f32) {
        self.levels.fill(0.0);
        self.overlap.fill(0.0);
        for (index, phase) in self.phases.iter_mut().enumerate() {
            // Partials that start together click. The golden ratio spreads them evenly.
            *phase = (index as f32 * 0.618_034).fract();
        }
        for _ in 0..SIZE / HOP {
            self.next_wave(source, settings, rate);
        }
        self.played = 0;
    }

    /// Writes the next samples of the mono sound.
    pub fn render(
        &mut self,
        source: &SpectralSource,
        settings: &SpectralSettings,
        rate: f32,
        mut output: &mut [f32],
    ) {
        while !output.is_empty() {
            if self.played >= HOP {
                self.next_wave(source, settings, rate);
                self.played = 0;
            }
            let count = output.len().min(HOP - self.played);
            let (now, rest) = output.split_at_mut(count);
            now.copy_from_slice(&self.overlap[self.played..self.played + count]);
            self.played += count;
            output = rest;
        }
    }

    /// Drops the oldest [`HOP`] samples and adds the wave of the next spectrum.
    fn next_wave(&mut self, source: &SpectralSource, settings: &SpectralSettings, rate: f32) {
        self.overlap.copy_within(HOP.., 0);
        self.overlap[SIZE - HOP..].fill(0.0);
        self.gather(source, settings, rate);

        let linger = 0.995 * settings.smear.get().powf(0.25);
        for (bin, value) in self.spectrum.iter_mut().enumerate() {
            let target = self.targets[bin];
            let level = target.level.max(self.levels[bin] * linger);
            self.levels[bin] = if level < 1.0e-9 { 0.0 } else { level };

            // A lingering partial whose source is gone keeps its bin's own frequency.
            let frequency = if target.level > 0.0 {
                target.frequency
            } else {
                bin as f32 / SIZE as f32
            };
            let phase = (self.phases[bin] + frequency * HOP as f32).fract();
            self.phases[bin] = phase;
            *value = Complex32::from_polar(0.5 * self.levels[bin], TAU * phase);
            // Neighbouring bins of one partial alternate in sign under a centred window.
            if bin % 2 == 1 {
                *value = -*value;
            }
        }
        self.spectrum[0] = Complex32::default();
        self.spectrum[BINS - 1] = Complex32::default();

        if self
            .inverse
            .process_with_scratch(&mut self.spectrum, &mut self.wave, &mut self.scratch)
            .is_err()
        {
            return;
        }
        for ((sum, sample), gain) in self.overlap.iter_mut().zip(&self.wave).zip(&self.window) {
            // The analysis window halved every level, so twice of it is needed here.
            *sum += sample * gain * 2.0 / WINDOW_SUM;
        }
    }

    /// Moves the partials of the current place in the sound to the bins they sound in.
    fn gather(&mut self, source: &SpectralSource, settings: &SpectralSettings, rate: f32) {
        self.targets.fill(Partial::default());
        let place = settings.position.get() * (source.frames - 1) as f32;
        let index = place as usize;
        let share = place - index as f32;
        let (from, to) = (source.frame(index), source.frame(index + 1));

        let speed = settings.pitch * source.sample_rate / rate;
        let shift = settings.shift_hz / rate;
        let (low, high) = (settings.low_cut_hz / rate, settings.high_cut_hz / rate);
        for (from, to) in from.iter().zip(to) {
            let level = lerp(share, from.level, to.level);
            let louder = if from.level > to.level { from } else { to };
            let frequency = louder.frequency * speed + shift;
            if level <= 0.0 || frequency <= 0.0 || frequency >= 0.5 {
                continue;
            }
            if frequency < low || frequency > high {
                continue;
            }
            let bin = (frequency * SIZE as f32).round() as usize;
            let target = &mut self.targets[bin.min(BINS - 1)];
            if level > target.level {
                *target = Partial { level, frequency };
            }
        }
    }
}

impl Default for SpectralOscillator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "the test sounds are never empty")]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn tone(hertz: f32) -> Vec<f32> {
        (0..48_000_u16)
            .map(|index| 0.5 * (TAU * hertz * f32::from(index) / RATE).sin())
            .collect()
    }

    fn settings() -> SpectralSettings {
        SpectralSettings {
            position: NormalizedF32::new(0.5),
            pitch: 1.0,
            shift_hz: 0.0,
            low_cut_hz: 0.0,
            high_cut_hz: 24_000.0,
            smear: NormalizedF32::new(0.0),
        }
    }

    fn render(samples: &[f32], settings: &SpectralSettings, block: usize) -> Vec<f32> {
        let source = SpectralSource::analyse(&SourceAudio {
            samples,
            channels: 1,
            sample_rate: RATE,
        })
        .unwrap();
        let mut oscillator = SpectralOscillator::new();
        oscillator.start(&source, settings, RATE);
        let mut output = vec![0.0; 24_000];
        for block in output.chunks_mut(block) {
            oscillator.render(&source, settings, RATE, block);
        }
        output
    }

    fn frequency(samples: &[f32]) -> f32 {
        let rising = samples
            .windows(2)
            .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
            .count();
        rising as f32 * RATE / samples.len() as f32
    }

    fn rms(samples: &[f32]) -> f32 {
        (samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32).sqrt()
    }

    #[test]
    fn a_frozen_tone_keeps_its_level_and_follows_pitch_and_shift() {
        let tone = tone(600.0);
        for (pitch, shift_hz, expected) in
            [(1.0, 0.0, 600.0), (1.5, 0.0, 900.0), (1.0, 250.0, 850.0)]
        {
            let settings = SpectralSettings {
                pitch,
                shift_hz,
                ..settings()
            };
            let output = render(&tone, &settings, 64);
            let heard = frequency(&output);
            assert!(
                (heard - expected).abs() < 6.0,
                "{heard} Hz instead of {expected}"
            );
            let level = rms(&output) / rms(&tone);
            assert!((0.6..1.3).contains(&level), "{expected} Hz: level {level}");
            let onset = rms(&output[..512]) / rms(&output);
            assert!(onset > 0.6, "{expected} Hz fades in: {onset}");
        }
    }

    #[test]
    fn cuts_remove_partials_and_blocks_do_not_matter() {
        let tone = tone(600.0);
        let cut = SpectralSettings {
            low_cut_hz: 2_000.0,
            ..settings()
        };
        assert!(rms(&render(&tone, &cut, 64)) < 0.02);
        assert_eq!(
            render(&tone, &settings(), 48),
            render(&tone, &settings(), 512)
        );
    }

    #[test]
    fn an_empty_sound_has_no_spectra() {
        let empty = SourceAudio {
            samples: &[],
            channels: 2,
            sample_rate: RATE,
        };
        assert!(SpectralSource::analyse(&empty).is_none());
    }
}
