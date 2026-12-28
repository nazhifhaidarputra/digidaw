//! The mel spectrogram: a spectrum whose bands are spaced the way we hear pitch.

use std::{f32::consts::TAU, sync::Arc};

use realfft::{RealFftPlanner, RealToComplex, num_complex::Complex};

use super::{MelFrame, VisualMessage};
use crate::{error::AudioError, level::Linear, stream::BlockTime};

/// Largest supported FFT, which is over a second at 48 kHz.
const MAX_FFT_FRAMES: usize = 1 << 16;
/// Power that a Hann window spreads over neighbouring bins, relative to the middle one.
const HANN_SPREAD: f32 = 1.5;

/// How a mel spectrogram is computed. All channels are mixed into one first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MelConfig {
    pub bands: usize,
    /// Frames each column is computed from. More of them separate low notes better, and blur
    /// fast changes.
    pub fft_frames: usize,
    /// Frames from one column to the next.
    pub hop_frames: usize,
    /// Lowest frequency shown, in hertz.
    pub low: f32,
    /// Highest frequency shown, in hertz. Never above half the sample rate.
    pub high: f32,
}

impl Default for MelConfig {
    fn default() -> Self {
        Self {
            bands: 64,
            fft_frames: 2_048,
            hop_frames: 512,
            low: 20.0,
            high: 20_000.0,
        }
    }
}

impl MelConfig {
    pub(super) fn validate(&self) -> Result<(), AudioError> {
        let problem = if self.bands == 0 {
            "a mel spectrogram needs at least one band"
        } else if !(2..=MAX_FFT_FRAMES).contains(&self.fft_frames) {
            "the FFT size has to be from 2 to 65536 frames"
        } else if self.hop_frames == 0 {
            "the columns of a spectrogram have to be at least one frame apart"
        } else if !(self.low >= 0.0 && self.low < self.high && self.high.is_finite()) {
            "the frequency range of a spectrogram has to go from low to high"
        } else {
            return Ok(());
        };

        Err(AudioError::InvalidConfig(problem.into()))
    }
}

pub(super) struct MelAnalyzer {
    config: MelConfig,
    sample_rate: u32,
    channels: usize,
    fft: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
    bands: Vec<Band>,
    /// Mixed samples not consumed by a hop yet, and the frame the first one is.
    mixed: Vec<f32>,
    frame: u64,
    /// Frames to throw away before the next column, when columns do not overlap.
    gap: usize,
    windowed: Vec<f32>,
    spectrum: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
}

/// Weights of neighbouring FFT bins that make up a band.
struct Band {
    first_bin: usize,
    weights: Vec<f32>,
}

impl MelAnalyzer {
    pub fn new(config: MelConfig, time: BlockTime) -> Self {
        let size = config.fft_frames;
        let fft = RealFftPlanner::new().plan_fft_forward(size);

        Self {
            window: (0..size)
                .map(|index| 0.5 - 0.5 * (TAU * index as f32 / size as f32).cos())
                .collect(),
            bands: mel_bands(&config, time.sample_rate),
            mixed: Vec::with_capacity(size * 2),
            frame: time.frame,
            gap: 0,
            windowed: fft.make_input_vec(),
            spectrum: fft.make_output_vec(),
            scratch: fft.make_scratch_vec(),
            fft,
            config,
            sample_rate: time.sample_rate,
            channels: time.channels,
        }
    }

    pub fn fits(&self, time: BlockTime) -> bool {
        self.sample_rate == time.sample_rate && self.channels == time.channels
    }

    /// Forgets what was collected and continues at `frame`.
    pub fn restart(&mut self, frame: u64) {
        self.mixed.clear();
        self.gap = 0;
        self.frame = frame;
    }

    pub fn push(&mut self, samples: &[f32], send: &mut impl FnMut(VisualMessage)) {
        let share = 1.0 / self.channels as f32;
        self.mixed.extend(
            samples
                .chunks_exact(self.channels)
                .map(|frame| frame.iter().sum::<f32>() * share),
        );

        let size = self.config.fft_frames;
        let mut start = self.gap.min(self.mixed.len());
        self.gap -= start;
        while self.gap == 0 && self.mixed.len() - start >= size {
            let bands = self.column(start);
            send(VisualMessage::Mel(MelFrame {
                frame: self.frame + (start + size / 2) as u64,
                sample_rate: self.sample_rate,
                bands,
            }));

            let next = start + self.config.hop_frames;
            start = next.min(self.mixed.len());
            self.gap = next - start;
        }
        self.mixed.drain(..start);
        self.frame += start as u64;
    }

    /// Computes the column of the samples from `start` on.
    fn column(&mut self, start: usize) -> Vec<Linear<f32>> {
        for ((windowed, sample), weight) in self
            .windowed
            .iter_mut()
            .zip(&self.mixed[start..])
            .zip(&self.window)
        {
            *windowed = sample * weight;
        }
        let transformed = self.fft.process_with_scratch(
            &mut self.windowed,
            &mut self.spectrum,
            &mut self.scratch,
        );
        debug_assert!(transformed.is_ok(), "the buffers come from the plan");

        // A sine of full scale has the amplitude `size / 4` in its bin: half goes to the
        // negative frequencies, and the window halves it again.
        let size = self.config.fft_frames as f32;
        let scale = (4.0 / size).powi(2) / HANN_SPREAD;
        self.bands
            .iter()
            .map(|band| {
                let power: f32 = band
                    .weights
                    .iter()
                    .zip(&self.spectrum[band.first_bin..])
                    .map(|(weight, bin)| weight * bin.norm_sqr())
                    .sum();
                Linear::new((power * scale).sqrt())
            })
            .collect()
    }
}

/// The mel scale in its most common form, as HTK defines it.
fn hertz_to_mel(hertz: f32) -> f32 {
    2_595.0 * (1.0 + hertz / 700.0).log10()
}

fn mel_to_hertz(mel: f32) -> f32 {
    700.0 * (10.0_f32.powf(mel / 2_595.0) - 1.0)
}

/// Triangular bands, evenly spaced in mel, each reaching to the middle of its neighbours.
fn mel_bands(config: &MelConfig, sample_rate: u32) -> Vec<Band> {
    let nyquist = sample_rate as f32 / 2.0;
    let high = config.high.min(nyquist);
    let (low, high) = (hertz_to_mel(config.low.min(high)), hertz_to_mel(high));
    let step = (high - low) / (config.bands + 1) as f32;
    let bins = config.fft_frames / 2 + 1;
    let bin_of = |index: usize| {
        let hertz = mel_to_hertz(low + step * index as f32);
        hertz * config.fft_frames as f32 / sample_rate as f32
    };

    (0..config.bands)
        .map(|band| {
            let center = bin_of(band + 1);
            // At low frequencies the bands are narrower than the bins. Reaching at least one bin
            // to each side then interpolates between bins, instead of leaving a band empty.
            let left = (center - bin_of(band)).max(1.0);
            let right = (bin_of(band + 2) - center).max(1.0);
            let first_bin = (center - left).ceil().max(0.0) as usize;
            let last_bin = ((center + right).floor() as usize).min(bins - 1);

            Band {
                first_bin: first_bin.min(bins - 1),
                weights: (first_bin..=last_bin)
                    .map(|bin| {
                        let distance = bin as f32 - center;
                        let reach = if distance < 0.0 { left } else { right };
                        (1.0 - distance.abs() / reach).max(0.0)
                    })
                    .collect(),
            }
        })
        .collect()
}
