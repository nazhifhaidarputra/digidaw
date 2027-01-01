//! Convolution: plays the sound through a recorded or generated impulse response, such as a
//! room, a speaker, or a texture.
//!
//! The response is cut into partitions of [`PARTITION`] samples whose spectra are multiplied
//! with those of the input. The effect sounds [`PARTITION`] samples late, which acts as a short
//! pre-delay on the wet sound. The dry sound is on time.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "partition indices wrap at the lengths the buffers were built with"
)]

use std::{
    array::from_fn,
    fmt::{Debug, Formatter, Result as FmtResult},
    sync::Arc,
};

use karbeat_macros::EnumParam;
use karbeat_utils::types::NormalizedF32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex, num_complex::Complex32};
use serde::{Deserialize, Serialize};

use crate::{granular::SourceAudio, interpolation::lerp, noise::NoiseGenerator};

/// Samples per partition.
pub const PARTITION: usize = 512;

const FFT_SIZE: usize = PARTITION * 2;
const BINS: usize = PARTITION + 1;

/// Longest response, in seconds. Longer ones are cut.
pub const MAX_IMPULSE_SECONDS: f32 = 3.0;

/// Generated responses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum BuiltinImpulse {
    #[default]
    Room,
    Hall,
    Plate,
    /// Grows louder until it stops.
    Reverse,
    /// A small, resonant speaker.
    Speaker,
}

impl BuiltinImpulse {
    /// Renders left and right one after the other per frame. Allocates.
    pub fn render(self, sample_rate: f32) -> Vec<f32> {
        let (seconds, damping, seed) = match self {
            Self::Room => (0.5, 0.35, 101),
            Self::Hall => (2.6, 0.55, 202),
            Self::Plate => (1.4, 0.1, 303),
            Self::Reverse => (1.0, 0.3, 404),
            Self::Speaker => (0.04, 0.6, 505),
        };
        let frames = (seconds * sample_rate) as usize;
        let mut noise = NoiseGenerator::new(seed);
        let mut low = [0.0_f32; 2];
        (0..frames)
            .flat_map(|frame| {
                let share = frame as f32 / frames as f32;
                // 60 dB over the whole length, and duller towards the end.
                let level = match self {
                    Self::Reverse => 10.0_f32.powf(-3.0 * (1.0 - share)),
                    _ => 10.0_f32.powf(-3.0 * share),
                };
                let follow = (1.0 - damping) * (1.0 - 0.8 * damping * share);
                low = low.map(|low| low + follow * (noise.uniform() - low));
                low.map(|low| low * level)
            })
            .collect()
    }
}

/// The spectra of a stereo response.
#[derive(Clone, Debug)]
pub struct ImpulseResponse {
    /// Per channel, every partition's bins in a row.
    spectra: [Vec<Complex32>; 2],
    partitions: usize,
}

impl ImpulseResponse {
    /// Resamples the response to `sample_rate`, evens out its loudness, and transforms it.
    /// Allocates; call it off the audio thread. Returns `None` for an empty or silent response.
    pub fn new(source: &SourceAudio<'_>, sample_rate: f32) -> Option<Self> {
        if source.frames() == 0 || source.sample_rate <= 0.0 || sample_rate <= 0.0 {
            return None;
        }
        let step = f64::from(source.sample_rate / sample_rate);
        let length = ((source.frames() as f64 / step).ceil() as usize)
            .min((MAX_IMPULSE_SECONDS * sample_rate) as usize)
            .max(1);
        let frames: Vec<[f32; 2]> = (0..length)
            .map(|index| source.at(index as f64 * step))
            .collect();
        let energy: f32 = frames.iter().flatten().map(|sample| sample * sample).sum();
        if !energy.is_finite() || energy <= 0.0 {
            return None;
        }
        // Noise-like input comes out as loud as it went in. The transforms need the FFT size.
        let scale = (0.5 * energy).sqrt().recip() / FFT_SIZE as f32;

        let forward = RealFftPlanner::<f32>::new().plan_fft_forward(FFT_SIZE);
        let mut input = forward.make_input_vec();
        let mut output = forward.make_output_vec();
        let partitions = length.div_ceil(PARTITION);
        let mut spectra = [(); 2].map(|()| Vec::with_capacity(partitions * BINS));
        for part in frames.chunks(PARTITION) {
            for (channel, spectra) in spectra.iter_mut().enumerate() {
                input.fill(0.0);
                for (value, frame) in input.iter_mut().zip(part) {
                    *value = frame[channel] * scale;
                }
                forward.process(&mut input, &mut output).ok()?;
                spectra.extend_from_slice(&output);
            }
        }
        Some(Self {
            spectra,
            partitions,
        })
    }

    /// Length in samples, rounded up to whole partitions.
    pub fn samples(&self) -> usize {
        self.partitions * PARTITION
    }
}

#[derive(Clone)]
struct ConvolverChannel {
    /// The last two partitions of input.
    input: Vec<f32>,
    /// Spectra of past input, as a ring of partitions.
    history: Vec<Complex32>,
    output: Vec<f32>,
}

/// A stereo convolution effect. Allocates only in [`Convolver::new`].
#[derive(Clone)]
pub struct Convolver {
    forward: Arc<dyn RealToComplex<f32>>,
    inverse: Arc<dyn ComplexToReal<f32>>,
    channels: [ConvolverChannel; 2],
    capacity: usize,
    newest: usize,
    filled: usize,
    work: Vec<f32>,
    sum: Vec<Complex32>,
    scratch: Vec<Complex32>,
}

impl Debug for Convolver {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("Convolver")
            .field("capacity", &self.capacity)
            .finish_non_exhaustive()
    }
}

impl Convolver {
    pub fn new(sample_rate: f32) -> Self {
        let mut planner = RealFftPlanner::<f32>::new();
        let forward = planner.plan_fft_forward(FFT_SIZE);
        let inverse = planner.plan_fft_inverse(FFT_SIZE);
        let longest = (MAX_IMPULSE_SECONDS * sample_rate.max(1.0)) as usize;
        let capacity = longest.div_ceil(PARTITION).max(1);
        let scratch = forward.get_scratch_len().max(inverse.get_scratch_len());
        Self {
            channels: from_fn(|_| ConvolverChannel {
                input: vec![0.0; FFT_SIZE],
                history: vec![Complex32::default(); capacity * BINS],
                output: vec![0.0; PARTITION],
            }),
            capacity,
            newest: 0,
            filled: 0,
            work: vec![0.0; FFT_SIZE],
            sum: vec![Complex32::default(); BINS],
            scratch: vec![Complex32::default(); scratch],
            forward,
            inverse,
        }
    }

    pub fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.input.fill(0.0);
            channel.history.fill(Complex32::default());
            channel.output.fill(0.0);
        }
        self.filled = 0;
    }

    pub fn process(
        &mut self,
        impulse: &ImpulseResponse,
        mix: NormalizedF32,
        left: &mut [f32],
        right: &mut [f32],
    ) {
        for (left, right) in left.iter_mut().zip(right.iter_mut()) {
            for (channel, sample) in self.channels.iter_mut().zip([left, right]) {
                let wet = channel.output[self.filled];
                channel.input[PARTITION + self.filled] = *sample;
                *sample = lerp(mix.get(), *sample, wet);
            }
            self.filled += 1;
            if self.filled == PARTITION {
                self.convolve(impulse);
                self.filled = 0;
            }
        }
    }

    fn convolve(&mut self, impulse: &ImpulseResponse) {
        self.newest = (self.newest + 1) % self.capacity;
        let partitions = impulse.partitions.min(self.capacity);
        for (channel, response) in self.channels.iter_mut().zip(&impulse.spectra) {
            self.work.copy_from_slice(&channel.input);
            channel.input.copy_within(PARTITION.., 0);
            let slot = &mut channel.history[self.newest * BINS..][..BINS];
            if self
                .forward
                .process_with_scratch(&mut self.work, slot, &mut self.scratch)
                .is_err()
            {
                continue;
            }

            self.sum.fill(Complex32::default());
            for (age, response) in response
                .as_chunks::<BINS>()
                .0
                .iter()
                .take(partitions)
                .enumerate()
            {
                let place = (self.newest + self.capacity - age) % self.capacity;
                let past = &channel.history[place * BINS..][..BINS];
                for ((sum, past), response) in self.sum.iter_mut().zip(past).zip(response) {
                    *sum += past * response;
                }
            }
            // Rounding leaves tiny imaginary parts in the two bins that have to be real.
            self.sum[0].im = 0.0;
            self.sum[BINS - 1].im = 0.0;
            if self
                .inverse
                .process_with_scratch(&mut self.sum, &mut self.work, &mut self.scratch)
                .is_ok()
            {
                channel.output.copy_from_slice(&self.work[PARTITION..]);
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "the test responses are never silent")]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn response(samples: &[f32], channels: usize) -> ImpulseResponse {
        let source = SourceAudio {
            samples,
            channels,
            sample_rate: RATE,
        };
        ImpulseResponse::new(&source, RATE).unwrap()
    }

    #[test]
    fn a_delayed_click_as_response_delays_the_sound() {
        let mut click = vec![0.0; 1301];
        click[1300] = 0.25;
        let impulse = response(&click, 1);
        let mut noise = NoiseGenerator::new(2);
        let input: Vec<f32> = (0..8_000).map(|_| noise.uniform()).collect();
        let (mut left, mut right) = (input.clone(), input.clone());
        let mut convolver = Convolver::new(RATE);
        for (left, right) in left.chunks_mut(100).zip(right.chunks_mut(100)) {
            convolver.process(&impulse, NormalizedF32::new(1.0), left, right);
        }
        assert_eq!(left, right);
        let delay = PARTITION + 1300;
        for (index, sample) in left.iter().enumerate() {
            let expected = index.checked_sub(delay).map_or(0.0, |index| input[index]);
            assert!((sample - expected).abs() < 1.0e-4, "at {index}: {sample}");
        }
    }

    #[test]
    fn built_in_responses_keep_the_loudness() {
        for kind in [
            BuiltinImpulse::Room,
            BuiltinImpulse::Hall,
            BuiltinImpulse::Plate,
            BuiltinImpulse::Reverse,
            BuiltinImpulse::Speaker,
        ] {
            let impulse = response(&kind.render(RATE), 2);
            assert!(impulse.samples() <= (MAX_IMPULSE_SECONDS * RATE) as usize + PARTITION);
            let mut noise = NoiseGenerator::new(6);
            let mut left: Vec<f32> = (0..192_000).map(|_| 0.3 * noise.uniform()).collect();
            let mut right = left.clone();
            let before: f32 = left[144_000..].iter().map(|sample| sample * sample).sum();
            let mut convolver = Convolver::new(RATE);
            convolver.process(&impulse, NormalizedF32::new(1.0), &mut left, &mut right);
            let after: f32 = left[144_000..].iter().map(|sample| sample * sample).sum();
            let gain = (after / before).sqrt();
            assert!((0.6..1.6).contains(&gain), "{kind:?}: {gain}");
        }
    }
}
