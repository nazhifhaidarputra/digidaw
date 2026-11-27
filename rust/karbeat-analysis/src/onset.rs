//! STFT, adaptive spectral whitening and multi-band spectral flux, producing one onset
//! strength envelope per frequency band.
//!
//! Each band's flux is computed independently, so a kick drum in the low band and hi-hats in
//! the top band each keep a clean envelope instead of masking each other in one sum.

use std::{array::from_fn, f64::consts::TAU, sync::Arc};

use realfft::{RealFftPlanner, RealToComplex, num_complex::Complex32};

use crate::input::ANALYSIS_RATE;

/// STFT window length: 46 ms at the analysis rate.
pub(crate) const FFT_SIZE: usize = 1024;
/// STFT hop: 11.6 ms at the analysis rate.
pub(crate) const HOP: usize = 256;
/// Envelope frames per second.
pub(crate) const FRAME_RATE: f64 = ANALYSIS_RATE as f64 / HOP as f64;
/// Band edges in Hz. Flux is computed in each band separately: kick and bass, low mids,
/// snare body and chords, upper mids, presence, and cymbals.
const BAND_EDGES_HZ: [f32; BANDS + 1] = [30.0, 150.0, 400.0, 1000.0, 2500.0, 6000.0, 11_025.0];
/// Number of frequency bands.
pub(crate) const BANDS: usize = 6;
/// Flux compares a frame with the one this many hops earlier (23 ms), since neighboring
/// frames overlap too much to show an attack.
const FLUX_LAG: usize = 2;
/// The whitening peak of a bin decays by 60 dB over this many seconds.
const WHITEN_MEMORY_SECONDS: f64 = 3.0;
/// Magnitude below which a bin counts as silent, so whitening does not lift noise in silent
/// bins to full scale. A full-scale sine reaches about `FFT_SIZE / 4`.
const WHITEN_FLOOR: f32 = 0.02;
/// Gain before log compression of the whitened magnitudes.
const LOG_GAIN: f32 = 100.0;
/// Width of the moving average subtracted from each envelope, in seconds.
const DETREND_SECONDS: f64 = 0.4;

/// Onset strength per band, one value per hop, frame `t` centered at `t * HOP` samples.
pub(crate) struct OnsetEnvelopes {
    /// Detrended, half-wave rectified flux of each band, scaled to unit RMS.
    pub bands: Vec<Vec<f32>>,
    /// Sum of the band envelopes, scaled to unit RMS.
    pub combined: Vec<f32>,
}

impl OnsetEnvelopes {
    pub fn frames(&self) -> usize {
        self.combined.len()
    }

    /// Whether any band carries onsets.
    pub fn is_silent(&self) -> bool {
        self.combined.iter().all(|value| *value <= 0.0)
    }
}

/// Streaming STFT onset detector: push mono samples at [`ANALYSIS_RATE`], then finish.
pub(crate) struct OnsetDetector {
    fft: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
    frame: Vec<f32>,
    spectrum: Vec<Complex32>,
    scratch: Vec<Complex32>,
    /// Samples not yet consumed by a full hop.
    pending: Vec<f32>,
    /// Whitening peak of every bin.
    peaks: Vec<f32>,
    decay: f32,
    /// Log-compressed whitened magnitudes of the last `FLUX_LAG` frames, oldest first.
    history: Vec<Vec<f32>>,
    current: Vec<f32>,
    /// Bin range of every band.
    band_bins: [(usize, usize); BANDS],
    flux: [Vec<f32>; BANDS],
}

impl OnsetDetector {
    pub fn new() -> Self {
        let fft = RealFftPlanner::<f32>::new().plan_fft_forward(FFT_SIZE);
        let bins = FFT_SIZE / 2 + 1;
        let window = (0..FFT_SIZE)
            .map(|n| {
                let phase = TAU * n as f64 / FFT_SIZE as f64;
                (0.5 - 0.5 * phase.cos()) as f32
            })
            .collect();
        let bin_hz = ANALYSIS_RATE as f32 / FFT_SIZE as f32;
        let band_bins = from_fn(|band| {
            let low = (BAND_EDGES_HZ[band] / bin_hz).ceil() as usize;
            let high = ((BAND_EDGES_HZ[band + 1] / bin_hz).ceil() as usize).min(bins);
            (low.min(high.saturating_sub(1)), high)
        });
        let frames_per_memory = WHITEN_MEMORY_SECONDS * FRAME_RATE;
        Self {
            frame: fft.make_input_vec(),
            spectrum: fft.make_output_vec(),
            scratch: fft.make_scratch_vec(),
            fft,
            window,
            // Frame 0 is centered on the first sample.
            pending: vec![0.0; FFT_SIZE / 2],
            peaks: vec![WHITEN_FLOOR; bins],
            decay: 10.0_f64.powf(-3.0 / frames_per_memory) as f32,
            history: vec![vec![0.0; bins]; FLUX_LAG],
            current: vec![0.0; bins],
            band_bins,
            flux: Default::default(),
        }
    }

    /// Analyzes every complete frame `samples` makes available.
    pub fn push(&mut self, samples: &[f32]) {
        self.pending.extend_from_slice(samples);
        let mut start = 0;
        while self.pending.len() - start >= FFT_SIZE {
            self.analyze_frame(start);
            start += HOP;
        }
        self.pending.drain(..start);
    }

    fn analyze_frame(&mut self, start: usize) {
        let samples = &self.pending[start..start + FFT_SIZE];
        for ((out, sample), weight) in self.frame.iter_mut().zip(samples).zip(&self.window) {
            *out = sample * weight;
        }
        if self
            .fft
            .process_with_scratch(&mut self.frame, &mut self.spectrum, &mut self.scratch)
            .is_err()
        {
            // Buffer sizes come from the plan, so this cannot fail; skip the frame if it does.
            return;
        }
        // Adaptive whitening (Stowell & Plumbley): divide each bin by its recent peak, so
        // quiet and loud bands contribute alike.
        for ((value, peak), bin) in self
            .current
            .iter_mut()
            .zip(&mut self.peaks)
            .zip(&self.spectrum)
        {
            let magnitude = bin.norm();
            *peak = magnitude.max(*peak * self.decay).max(WHITEN_FLOOR);
            *value = (LOG_GAIN * magnitude / *peak).ln_1p();
        }
        let previous = &self.history[0];
        for (flux, &(low, high)) in self.flux.iter_mut().zip(&self.band_bins) {
            let rise: f32 = self.current[low..high]
                .iter()
                .zip(&previous[low..high])
                .map(|(now, before)| (now - before).max(0.0))
                .sum();
            flux.push(rise / (high - low).max(1) as f32);
        }
        self.history.rotate_left(1);
        if let Some(newest) = self.history.last_mut() {
            newest.copy_from_slice(&self.current);
        }
    }

    /// Flushes the last frames and returns the envelopes.
    pub fn finish(mut self) -> OnsetEnvelopes {
        self.push(&[0.0; FFT_SIZE / 2]);
        let bands: Vec<Vec<f32>> = self.flux.into_iter().map(normalize_band).collect();
        let frames = bands.first().map_or(0, Vec::len);
        let mut combined = vec![0.0_f32; frames];
        for band in &bands {
            for (sum, value) in combined.iter_mut().zip(band) {
                *sum += value;
            }
        }
        scale_to_unit_rms(&mut combined);
        OnsetEnvelopes { bands, combined }
    }
}

/// Subtracts the moving average, keeps the rises above it, and scales to unit RMS.
fn normalize_band(flux: Vec<f32>) -> Vec<f32> {
    let half = ((DETREND_SECONDS * FRAME_RATE) / 2.0).round() as usize;
    let mut prefix = Vec::with_capacity(flux.len() + 1);
    prefix.push(0.0_f64);
    let mut total = 0.0_f64;
    for value in &flux {
        total += f64::from(*value);
        prefix.push(total);
    }
    let mut out: Vec<f32> = (0..flux.len())
        .map(|t| {
            let low = t.saturating_sub(half);
            let high = (t + half + 1).min(flux.len());
            let mean = (prefix[high] - prefix[low]) / (high - low) as f64;
            (f64::from(flux[t]) - mean).max(0.0) as f32
        })
        .collect();
    scale_to_unit_rms(&mut out);
    out
}

fn scale_to_unit_rms(values: &mut [f32]) {
    let energy: f64 = values.iter().map(|x| f64::from(*x).powi(2)).sum();
    let rms = (energy / values.len().max(1) as f64).sqrt();
    if rms > 1e-9 {
        let scale = (1.0 / rms) as f32;
        values.iter_mut().for_each(|x| *x *= scale);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test fixtures fail immediately")]
mod tests {
    use super::{BANDS, FRAME_RATE, OnsetDetector, OnsetEnvelopes};
    use crate::input::ANALYSIS_RATE;

    fn envelopes(samples: &[f32]) -> OnsetEnvelopes {
        let mut detector = OnsetDetector::new();
        for block in samples.chunks(1000) {
            detector.push(block);
        }
        detector.finish()
    }

    #[test]
    fn one_frame_per_hop_and_silence_has_no_onsets() {
        let silent = envelopes(&vec![0.0; ANALYSIS_RATE as usize]);
        assert_eq!(
            silent.frames(),
            (ANALYSIS_RATE as f64 / 256.0).ceil() as usize
        );
        assert!(silent.is_silent());
        assert_eq!(silent.bands.len(), BANDS);
    }

    #[test]
    fn a_click_peaks_at_its_time() {
        let mut samples = vec![0.0_f32; ANALYSIS_RATE as usize * 2];
        // Short noise burst at 1 s.
        let start = ANALYSIS_RATE as usize;
        let mut seed = 1_u32;
        for sample in &mut samples[start..start + 400] {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            *sample = (seed >> 9) as f32 / (1 << 23) as f32 - 1.0;
        }
        let env = envelopes(&samples);
        let peak = env
            .combined
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap()
            .0;
        let seconds = peak as f64 / FRAME_RATE;
        assert!((seconds - 1.0).abs() < 0.03, "peak at {seconds} s");
    }
}
