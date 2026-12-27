#![allow(
    clippy::as_conversions,
    reason = "band edges map between bin indices and frequencies in f32"
)]

use std::sync::Arc;

use karbeat_plugin_types::{Db, Linear};
use realfft::{RealFftPlanner, RealToComplex, num_complex::Complex32};

use crate::windowing::WindowableSlice;

/// Lowest frequency a spectrum band covers, in Hz.
pub const SPECTRUM_MIN_HZ: f32 = 20.0;

/// Level mapped to 0 in normalized band output, relative to full scale.
pub const SPECTRUM_FLOOR: Db<f32> = Db::new(-90.0);

/// Turns a block of mono samples into log-spaced, normalized band levels.
///
/// Allocates only in [`SpectrumAnalyzer::new`]; analysis reuses its buffers. Meant for UI
/// display off the audio thread.
pub struct SpectrumAnalyzer {
    fft: Arc<dyn RealToComplex<f32>>,
    input: Vec<f32>,
    output: Vec<Complex32>,
    scratch: Vec<Complex32>,
    magnitudes: Vec<f32>,
}

impl SpectrumAnalyzer {
    /// Creates an analyzer for blocks of `size` samples.
    pub fn new(size: usize) -> Self {
        let fft = RealFftPlanner::<f32>::new().plan_fft_forward(size.max(2));
        let input = fft.make_input_vec();
        let output = fft.make_output_vec();
        let scratch = fft.make_scratch_vec();
        let magnitudes = vec![0.0; output.len()];
        Self {
            fft,
            input,
            output,
            scratch,
            magnitudes,
        }
    }

    /// Number of samples analyzed per block.
    pub fn size(&self) -> usize {
        self.input.len()
    }

    /// Writes `bands.len()` levels, log-spaced from [`SPECTRUM_MIN_HZ`] to Nyquist, each mapped
    /// from [`SPECTRUM_FLOOR`]..0 dBFS to 0..1.
    ///
    /// Uses the last [`Self::size`] of `samples`, zero-padded at the front when shorter. A sine
    /// at full scale reads close to 1.
    pub fn analyze_bands(&mut self, samples: &[f32], sample_rate: u32, bands: &mut [f32]) {
        bands.fill(0.0);
        let size = self.input.len();
        let tail = samples.len().min(size);
        let (pad, data) = self.input.split_at_mut(size - tail);
        pad.fill(0.0);
        data.copy_from_slice(samples.get(samples.len() - tail..).unwrap_or_default());
        self.input.apply_hann();

        if self
            .fft
            .process_with_scratch(&mut self.input, &mut self.output, &mut self.scratch)
            .is_err()
        {
            return;
        }

        // A Hann window halves a sine's coherent gain; one-sided bins halve it again.
        let scale = 4.0 / size as f32;
        for (magnitude, bin) in self.magnitudes.iter_mut().zip(&self.output) {
            *magnitude = bin.norm() * scale;
        }

        let nyquist = sample_rate as f32 / 2.0;
        if nyquist <= SPECTRUM_MIN_HZ || bands.is_empty() {
            return;
        }
        let bin_hz = sample_rate as f32 / size as f32;
        let ratio = nyquist / SPECTRUM_MIN_HZ;
        let count = bands.len() as f32;
        let last_bin = self.magnitudes.len().saturating_sub(1);

        for (index, band) in bands.iter_mut().enumerate() {
            let low = SPECTRUM_MIN_HZ * ratio.powf(index as f32 / count) / bin_hz;
            let high = SPECTRUM_MIN_HZ * ratio.powf((index + 1) as f32 / count) / bin_hz;
            let amplitude = if high - low < 1.0 {
                // Narrower than a bin: interpolate at the band center.
                self.interpolate((low + high) / 2.0)
            } else {
                let first = (low.ceil() as usize).min(last_bin);
                let end = (high.floor() as usize).clamp(first, last_bin) + 1;
                self.magnitudes
                    .get(first..end)
                    .unwrap_or_default()
                    .iter()
                    .copied()
                    .fold(0.0, f32::max)
            };
            *band = normalize_level(Linear::new(amplitude));
        }
    }

    /// Magnitude at a fractional bin position.
    fn interpolate(&self, position: f32) -> f32 {
        let below = position.floor().max(0.0) as usize;
        let fraction = position - below as f32;
        let at = |bin: usize| self.magnitudes.get(bin).copied().unwrap_or(0.0);
        at(below) + (at(below + 1) - at(below)) * fraction
    }
}

/// Maps a linear amplitude to 0..1 over [`SPECTRUM_FLOOR`]..0 dBFS.
fn normalize_level(amplitude: Linear<f32>) -> f32 {
    let above_floor = amplitude.to_db(SPECTRUM_FLOOR) - SPECTRUM_FLOOR;

    (above_floor.get() / -SPECTRUM_FLOOR.get()).min(1.0)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;

    fn sine(frequency: f32, sample_rate: u32, frames: usize) -> Vec<f32> {
        (0..frames)
            .map(|frame| (TAU * frequency * frame as f32 / sample_rate as f32).sin())
            .collect()
    }

    #[test]
    fn sine_peaks_in_its_band() {
        let sample_rate = 48_000;
        let mut analyzer = SpectrumAnalyzer::new(2048);
        let mut bands = vec![0.0; 64];
        analyzer.analyze_bands(&sine(1_000.0, sample_rate, 2048), sample_rate, &mut bands);

        let ratio = (sample_rate as f32 / 2.0) / SPECTRUM_MIN_HZ;
        let expected = ((1_000.0 / SPECTRUM_MIN_HZ).ln() / ratio.ln() * 64.0) as usize;
        let peak = bands
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(index, _)| index)
            .unwrap();
        assert!(
            peak.abs_diff(expected) <= 1,
            "peak {peak}, expected {expected}"
        );
        assert!(bands[peak] > 0.9, "full-scale sine reads {}", bands[peak]);
        assert!(bands[2] < 0.5, "low band leaks {}", bands[2]);
    }

    #[test]
    fn silence_reads_zero() {
        let mut analyzer = SpectrumAnalyzer::new(1024);
        let mut bands = vec![1.0; 32];
        analyzer.analyze_bands(&[0.0; 100], 44_100, &mut bands);
        assert!(bands.iter().all(|&band| band == 0.0));
    }
}
