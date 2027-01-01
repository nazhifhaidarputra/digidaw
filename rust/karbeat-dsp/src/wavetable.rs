//! Wavetables: a row of single-cycle waves (frames) an oscillator can morph through.
//!
//! A wave read faster than it was drawn aliases as soon as one of its harmonics passes Nyquist.
//! Every frame is therefore stored several times, each copy with fewer harmonics, and
//! [`Wavetable::view`] picks the richest copy that fits below Nyquist at the played pitch.
//!
//! Building a table runs an FFT per frame and allocates, so it belongs off the audio thread.
//! Reading one does neither.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "frame, level, and phase indices are bounded by the sizes the table was built with"
)]

use std::f32::consts::{PI, SQRT_2, TAU};

use karbeat_macros::EnumParam;
use realfft::{RealFftPlanner, num_complex::Complex32};
use serde::{Deserialize, Serialize};

use crate::interpolation::{hermite_interp_f32, lerp};

/// Samples of one frame.
pub const FRAME_SIZE: usize = 2048;

/// Frames a table holds at most.
pub const MAX_FRAMES: usize = 256;

/// Harmonics a frame can hold: every FFT bin between DC and Nyquist.
pub const MAX_HARMONICS: usize = FRAME_SIZE / 2 - 1;

/// Copies per frame. Two per octave, so a copy loses at most half an octave of highs.
const LEVELS: usize = 20;

/// Shortest copy, long enough to interpolate a sine cleanly.
const MIN_LEVEL_SIZE: usize = 64;

/// Where one copy of every frame lies in the sample storage.
#[derive(Clone, Copy, Debug)]
struct Level {
    offset: usize,
    size: usize,
    harmonics: usize,
}

/// The copies every table has, richest first, and the samples they take per frame.
fn level_layout() -> ([Level; LEVELS], usize) {
    let mut offset = 0;
    let mut harmonics = MAX_HARMONICS as f32;
    let levels = [(); LEVELS].map(|()| {
        let kept = (harmonics as usize).max(1);
        let size = (kept * 4)
            .next_power_of_two()
            .clamp(MIN_LEVEL_SIZE, FRAME_SIZE);
        let level = Level {
            offset,
            size,
            harmonics: kept,
        };
        offset += size;
        harmonics /= SQRT_2;
        level
    });
    (levels, offset)
}

/// Why a table could not be built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WavetableError {
    /// No samples, or a frame length of zero.
    Empty,
    /// The samples contain an infinite or undefined value.
    NotFinite,
}

/// Band-limited single-cycle frames, ready for playback.
#[derive(Clone, Debug)]
pub struct Wavetable {
    /// Every copy of the first frame, then of the second, and so on.
    samples: Vec<f32>,
    levels: [Level; LEVELS],
    frame_stride: usize,
    frames: usize,
}

impl Wavetable {
    /// Builds a table from consecutive frames of `frame_length` samples, which are resampled to
    /// [`FRAME_SIZE`]. A shorter last frame is filled with silence, frames past [`MAX_FRAMES`]
    /// are dropped, and the DC offset of each frame is removed.
    pub fn from_samples(samples: &[f32], frame_length: usize) -> Result<Self, WavetableError> {
        if samples.is_empty() || frame_length == 0 {
            return Err(WavetableError::Empty);
        }
        if samples.iter().any(|sample| !sample.is_finite()) {
            return Err(WavetableError::NotFinite);
        }

        let forward = RealFftPlanner::<f32>::new().plan_fft_forward(frame_length);
        let mut input = forward.make_input_vec();
        let mut spectrum = forward.make_output_vec();
        let scale = 1.0 / frame_length as f32;

        let spectra: Vec<Vec<Complex32>> = samples
            .chunks(frame_length)
            .take(MAX_FRAMES)
            .map(|frame| {
                input.fill(0.0);
                input[..frame.len()].copy_from_slice(frame);
                let transformed = forward.process(&mut input, &mut spectrum).is_ok();

                // A frame of even length has a Nyquist bin, which holds no phase to keep.
                let kept = (frame_length.saturating_sub(1) / 2).min(MAX_HARMONICS);
                (1..=kept)
                    .map(|bin| {
                        if transformed {
                            spectrum[bin] * scale
                        } else {
                            Complex32::default()
                        }
                    })
                    .collect()
            })
            .collect();

        Ok(Self::from_spectra(&spectra))
    }

    /// Builds a table from the harmonics of each frame, the fundamental first. `harmonic(frame,
    /// number)` returns the sine amplitude of a harmonic; numbers start at 1.
    pub fn from_harmonics(frames: usize, harmonic: impl Fn(usize, usize) -> f32) -> Self {
        let spectra: Vec<Vec<Complex32>> = (0..frames.clamp(1, MAX_FRAMES))
            .map(|frame| {
                (1..=MAX_HARMONICS)
                    // A sine of amplitude 1 is -0.5i in the bin of its frequency.
                    .map(|number| Complex32::new(0.0, -0.5 * harmonic(frame, number)))
                    .collect()
            })
            .collect();

        let mut table = Self::from_spectra(&spectra);
        table.normalize();
        table
    }

    /// Renders every copy of every frame. `spectra` holds the bins above DC.
    fn from_spectra(spectra: &[Vec<Complex32>]) -> Self {
        let (levels, frame_stride) = level_layout();
        let mut samples = vec![0.0; frame_stride * spectra.len()];
        let mut planner = RealFftPlanner::<f32>::new();

        for level in &levels {
            let inverse = planner.plan_fft_inverse(level.size);
            let mut bins = inverse.make_input_vec();
            let mut scratch = inverse.make_scratch_vec();

            for (frame, spectrum) in spectra.iter().enumerate() {
                bins.fill(Complex32::default());
                for (bin, value) in bins
                    .iter_mut()
                    .skip(1)
                    .zip(spectrum.iter().take(level.harmonics))
                {
                    *bin = *value;
                }

                let start = frame * frame_stride + level.offset;
                let output = &mut samples[start..start + level.size];
                if inverse
                    .process_with_scratch(&mut bins, output, &mut scratch)
                    .is_err()
                {
                    output.fill(0.0);
                }
            }
        }

        Self {
            samples,
            levels,
            frame_stride,
            frames: spectra.len(),
        }
    }

    /// Scales each frame to a peak of 1.0, by the same gain in all of its copies.
    fn normalize(&mut self) {
        let full = self.levels[0];
        for frame in self.samples.chunks_mut(self.frame_stride) {
            let peak = frame[..full.size]
                .iter()
                .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
            if peak > 0.0 {
                frame.iter_mut().for_each(|sample| *sample /= peak);
            }
        }
    }

    /// Number of frames.
    pub fn frames(&self) -> usize {
        self.frames
    }

    /// One frame with all of its harmonics, for display and editing.
    pub fn frame(&self, index: usize) -> &[f32] {
        let start = index.min(self.frames - 1) * self.frame_stride;
        &self.samples[start..start + self.levels[0].size]
    }

    /// The wave at `position`, from 0.0 (first frame) to 1.0 (last), for reading `increment`
    /// cycles per output sample. Neighbouring frames are blended.
    pub fn view(&self, position: f32, increment: f32) -> WavetableView<'_> {
        let level = self.level_for(increment);
        let place = position.clamp(0.0, 1.0) * (self.frames - 1) as f32;
        let first = place as usize;
        let second = (first + 1).min(self.frames - 1);
        WavetableView {
            first: self.copy(first, level),
            second: self.copy(second, level),
            blend: place - first as f32,
        }
    }

    fn copy(&self, frame: usize, level: Level) -> &[f32] {
        let start = frame * self.frame_stride + level.offset;
        &self.samples[start..start + level.size]
    }

    /// The richest copy whose highest harmonic stays below Nyquist, or the plainest one.
    fn level_for(&self, increment: f32) -> Level {
        let increment = increment.abs();
        self.levels
            .iter()
            .copied()
            .find(|level| level.harmonics as f32 * increment < 0.5)
            .unwrap_or(self.levels[LEVELS - 1])
    }
}

/// Amplitudes of the first `count` harmonics of a single-cycle `frame`, the fundamental first.
pub fn harmonics_of(frame: &[f32], count: usize) -> Vec<f32> {
    let spectrum = spectrum_of(frame);
    let scale = 2.0 / frame.len().max(1) as f32;
    (1..=count)
        .map(|bin| spectrum.get(bin).map_or(0.0, |value| value.norm() * scale))
        .collect()
}

/// `frame` with the amplitudes of its first harmonics replaced. Harmonics keep their phase, and
/// ones that were silent start as sines.
pub fn with_harmonics(frame: &[f32], amplitudes: &[f32]) -> Vec<f32> {
    let length = frame.len();
    let mut spectrum = spectrum_of(frame);
    let half = length as f32 / 2.0;
    let highest = length.saturating_sub(1) / 2;
    for (index, amplitude) in amplitudes.iter().take(highest).enumerate() {
        let Some(bin) = spectrum.get_mut(index + 1) else {
            break;
        };
        let amplitude = if amplitude.is_finite() {
            amplitude.max(0.0)
        } else {
            0.0
        };
        let strength = bin.norm();
        *bin = if strength > 1.0e-4 * half {
            *bin * (amplitude * half / strength)
        } else {
            Complex32::new(0.0, -amplitude * half)
        };
    }

    let mut output = vec![0.0; length];
    if length > 0 {
        let inverse = RealFftPlanner::<f32>::new().plan_fft_inverse(length);
        if inverse.process(&mut spectrum, &mut output).is_err() {
            return frame.to_vec();
        }
        let scale = 1.0 / length as f32;
        output.iter_mut().for_each(|sample| *sample *= scale);
    }
    output
}

/// Bins of `frame` from the constant part up, with the constant part and the Nyquist bin real.
fn spectrum_of(frame: &[f32]) -> Vec<Complex32> {
    if frame.is_empty() {
        return Vec::new();
    }
    let forward = RealFftPlanner::<f32>::new().plan_fft_forward(frame.len());
    let mut input = frame.to_vec();
    let mut spectrum = forward.make_output_vec();
    if forward.process(&mut input, &mut spectrum).is_err() {
        spectrum.fill(Complex32::default());
    }
    spectrum
}

/// Two neighbouring frames of a [`Wavetable`] at one level of detail.
#[derive(Clone, Copy, Debug)]
pub struct WavetableView<'a> {
    first: &'a [f32],
    second: &'a [f32],
    blend: f32,
}

impl WavetableView<'_> {
    /// Value at `phase` in cycles. Phases outside 0.0 to 1.0 wrap around.
    #[inline]
    pub fn at(&self, phase: f32) -> f32 {
        let size = self.first.len();
        let place = (phase - phase.floor()) * size as f32;
        let index = place as usize;
        let fraction = place - index as f32;
        let first = read(self.first, index, fraction);
        if self.blend <= 0.0 {
            return first;
        }
        lerp(self.blend, first, read(self.second, index, fraction))
    }
}

/// Interpolates a wave whose length is a power of two, so masking wraps the index.
#[inline]
fn read(wave: &[f32], index: usize, fraction: f32) -> f32 {
    let mask = wave.len() - 1;
    hermite_interp_f32(
        fraction,
        wave[index.wrapping_sub(1) & mask],
        wave[index & mask],
        wave[(index + 1) & mask],
        wave[(index + 2) & mask],
    )
}

// =====================================
// Built-in tables
// =====================================

/// Tables that come with the synth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum BuiltinTable {
    /// Sine, triangle, saw, and square.
    #[default]
    BasicShapes,
    /// A saw that opens from its fundamental to all harmonics.
    SawSweep,
    /// A pulse that narrows from a square.
    PulseWidth,
    /// Two resonant peaks moving through the vowels A, E, I, O, and U.
    Vowels,
    /// One resonant peak sweeping upwards.
    Resonance,
    /// Harmonics thinned out in a different pattern per frame.
    Digital,
    /// Organ stops added one by one.
    Organ,
    /// Bands of strong harmonics, harsh and vocal, for basses.
    Growl,
}

/// First two formants of the vowels A, E, I, O, and U, as harmonics of a low note.
const VOWEL_FORMANTS: [[f32; 2]; 5] = [
    [13.0, 20.0],
    [8.0, 32.0],
    [5.0, 41.0],
    [8.0, 14.0],
    [6.0, 12.0],
];

/// Harmonics of the organ's drawbars.
const ORGAN_STOPS: [usize; 9] = [1, 2, 3, 4, 6, 8, 10, 12, 16];

impl BuiltinTable {
    /// Computes the table. Allocates and runs FFTs.
    pub fn build(self) -> Wavetable {
        match self {
            Self::BasicShapes => Wavetable::from_harmonics(4, basic_shape),
            Self::SawSweep => Wavetable::from_harmonics(64, |frame, number| {
                let cutoff = 2.0_f32.powf(share(frame, 64) * 10.0);
                rolloff(number, cutoff) / number as f32
            }),
            Self::PulseWidth => Wavetable::from_harmonics(64, |frame, number| {
                let width = 0.5 - 0.47 * share(frame, 64);
                (PI * number as f32 * width).sin() / number as f32
            }),
            Self::Vowels => Wavetable::from_harmonics(65, vowel),
            Self::Resonance => Wavetable::from_harmonics(64, |frame, number| {
                let centre = 2.0_f32.powf(1.0 + share(frame, 64) * 6.0);
                (0.15 * rolloff(number, centre) + peak(number, centre, 0.12)) / number as f32
                    * centre.sqrt()
            }),
            Self::Digital => Wavetable::from_harmonics(32, |frame, number| {
                let pattern = (number * (2 * frame + 3)) ^ (number >> 2);
                if pattern % 5 < 2 {
                    1.0 / (number as f32).powf(0.8)
                } else {
                    0.0
                }
            }),
            Self::Organ => Wavetable::from_harmonics(ORGAN_STOPS.len(), |frame, number| {
                let pulled = ORGAN_STOPS.iter().take(frame + 1);
                if pulled.copied().any(|stop| stop == number) {
                    1.0
                } else {
                    0.0
                }
            }),
            Self::Growl => Wavetable::from_harmonics(64, |frame, number| {
                let turn = share(frame, 64) * TAU;
                let comb = (number as f32 * (0.35 + 0.3 * turn.sin())).cos().powi(4);
                let body = peak(number, 6.0 + 5.0 * turn.cos(), 0.5);
                (comb + 1.5 * body) / (number as f32).powf(0.75)
            }),
        }
    }
}

/// Place of `frame` among `frames`, from 0.0 to 1.0.
fn share(frame: usize, frames: usize) -> f32 {
    frame as f32 / (frames - 1) as f32
}

/// Gain of a harmonic behind a gentle low-pass at harmonic `cutoff`.
fn rolloff(number: usize, cutoff: f32) -> f32 {
    1.0 / (1.0 + (number as f32 / cutoff).powi(4))
}

/// Gain of a harmonic under a resonant peak at harmonic `centre`, `width` octaves wide.
fn peak(number: usize, centre: f32, width: f32) -> f32 {
    let octaves = (number as f32 / centre).log2();
    (-(octaves / width).powi(2)).exp()
}

fn basic_shape(frame: usize, number: usize) -> f32 {
    let odd = number % 2 == 1;
    let n = number as f32;
    match (frame, odd) {
        (0, _) => f32::from(u8::from(number == 1)),
        (1, true) => {
            let sign = if number % 4 == 1 { 1.0 } else { -1.0 };
            sign / (n * n)
        }
        (2, _) | (3, true) => 1.0 / n,
        _ => 0.0,
    }
}

fn vowel(frame: usize, number: usize) -> f32 {
    let place = share(frame, 65) * (VOWEL_FORMANTS.len() - 1) as f32;
    let from = place as usize;
    let to = (from + 1).min(VOWEL_FORMANTS.len() - 1);
    let formant = |index: usize| {
        lerp(
            place - from as f32,
            VOWEL_FORMANTS[from][index],
            VOWEL_FORMANTS[to][index],
        )
    };
    let voice = 0.08 / number as f32;
    voice + 0.5 * peak(number, formant(0), 0.25) + 0.3 * peak(number, formant(1), 0.18)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "tests build tables from valid samples only"
)]
mod tests {
    use super::*;

    const ALL: [BuiltinTable; 8] = [
        BuiltinTable::BasicShapes,
        BuiltinTable::SawSweep,
        BuiltinTable::PulseWidth,
        BuiltinTable::Vowels,
        BuiltinTable::Resonance,
        BuiltinTable::Digital,
        BuiltinTable::Organ,
        BuiltinTable::Growl,
    ];

    fn sine_frame(length: usize) -> Vec<f32> {
        (0..length)
            .map(|index| (TAU * index as f32 / length as f32).sin())
            .collect()
    }

    /// Magnitude spectrum of `cycles` whole cycles in 8192 samples, so harmonics fall on bins.
    fn spectrum(view: &WavetableView<'_>, cycles: usize) -> Vec<f32> {
        const SIZE: usize = 8192;
        let forward = RealFftPlanner::<f32>::new().plan_fft_forward(SIZE);
        let mut input: Vec<f32> = (0..SIZE)
            .map(|index| view.at(((index * cycles) % SIZE) as f32 / SIZE as f32))
            .collect();
        let mut output = forward.make_output_vec();
        forward.process(&mut input, &mut output).unwrap();
        output
            .iter()
            .map(|bin| bin.norm() * 2.0 / SIZE as f32)
            .collect()
    }

    #[test]
    fn harmonics_can_be_read_and_replaced() {
        let wave = |amplitudes: [f32; 3]| -> Vec<f32> {
            (0..FRAME_SIZE)
                .map(|index| {
                    let turn = TAU * index as f32 / FRAME_SIZE as f32;
                    (1..=3)
                        .zip(amplitudes)
                        .map(|(number, amplitude)| amplitude * (number as f32 * turn).sin())
                        .sum()
                })
                .collect()
        };
        let original = wave([0.5, 0.0, 0.25]);
        for (read, expected) in harmonics_of(&original, 4).iter().zip([0.5, 0.0, 0.25, 0.0]) {
            assert!((read - expected).abs() < 1.0e-4);
        }
        let edited = with_harmonics(&original, &[0.1, 0.3]);
        for (sample, expected) in edited.iter().zip(wave([0.1, 0.3, 0.25])) {
            assert!((sample - expected).abs() < 1.0e-4);
        }
    }

    #[test]
    fn a_frame_of_any_length_plays_as_it_was_drawn() {
        for length in [600, 2048, 4096] {
            let table = Wavetable::from_samples(&sine_frame(length), length).unwrap();
            let view = table.view(0.0, 0.001);
            for step in 0..100 {
                let phase = step as f32 / 100.0;
                let error = (view.at(phase) - (TAU * phase).sin()).abs();
                assert!(error < 1.0e-3, "length {length}, phase {phase}: {error}");
            }
        }
    }

    #[test]
    fn a_saw_does_not_alias_at_any_pitch() {
        let table = BuiltinTable::BasicShapes.build();
        for cycles in [5, 37, 151, 601, 1801, 3001] {
            let increment = cycles as f32 / 8192.0;
            let bins = spectrum(&table.view(2.0 / 3.0, increment), cycles);
            let fundamental = bins[cycles];
            let alias = bins
                .iter()
                .enumerate()
                .filter(|(bin, _)| bin % cycles != 0)
                .fold(0.0_f32, |loudest, (_, level)| loudest.max(*level));
            assert!(fundamental > 0.3, "cycles {cycles}: {fundamental}");
            assert!(
                alias < fundamental * 1.0e-3,
                "cycles {cycles}: alias {alias} against {fundamental}"
            );
        }
    }

    #[test]
    fn position_blends_neighbouring_frames() {
        let mut samples = sine_frame(FRAME_SIZE);
        samples.extend(sine_frame(FRAME_SIZE).iter().map(|sample| -sample));
        let table = Wavetable::from_samples(&samples, FRAME_SIZE).unwrap();
        assert_eq!(table.frames(), 2);
        assert!((table.view(0.0, 0.001).at(0.25) - 1.0).abs() < 1.0e-3);
        assert!(table.view(0.5, 0.001).at(0.25).abs() < 1.0e-3);
        assert!((table.view(1.0, 0.001).at(0.25) + 1.0).abs() < 1.0e-3);
    }

    #[test]
    fn built_in_tables_are_finite_and_normalized() {
        for table in ALL {
            let built = table.build();
            for index in 0..built.frames() {
                let peak = built
                    .frame(index)
                    .iter()
                    .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
                assert!((peak - 1.0).abs() < 1.0e-3, "{table:?} {index}: {peak}");
            }
        }
    }

    #[test]
    fn unusable_samples_are_refused() {
        assert_eq!(
            Wavetable::from_samples(&[], 2048).unwrap_err(),
            WavetableError::Empty
        );
        assert_eq!(
            Wavetable::from_samples(&[0.0], 0).unwrap_err(),
            WavetableError::Empty
        );
        assert_eq!(
            Wavetable::from_samples(&[f32::NAN], 1).unwrap_err(),
            WavetableError::NotFinite
        );
    }
}
