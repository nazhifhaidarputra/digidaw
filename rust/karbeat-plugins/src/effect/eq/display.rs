//! The graph of an equalizer: the spectrum of its output, and the curve of its bands.

use std::{f32::consts::TAU, sync::Arc};

use karbeat_plugin_api::prelude::*;
use num_complex::Complex32;
use realfft::{RealFftPlanner, RealToComplex};
use serde_json::Value;

use super::band::DigiParametricEQFilterNode;
use crate::effect::telemetry::Telemetry;

const FFT_SIZE: usize = 4096;
const SPECTRUM_POINTS: usize = 300;
const CURVE_POINTS: usize = 500;

/// Samples between two spectra, about 33 ms.
const SPECTRUM_INTERVAL: usize = 1600;

/// The buffer begins with the lengths of the spectrum and of the curve.
const HEADER_LENGTH: usize = 2;

/// 20 / ln(10), for decibels from a natural logarithm.
const DB_PER_NEPER: f32 = 8.685_889_6;

const SPECTRUM_FLOOR_DB: f32 = -100.0;
const SPECTRUM_CEILING_DB: f32 = 24.0;

/// `count` frequencies from 20 Hz to 20 kHz, with the same distance between each on a
/// logarithmic scale.
fn log_spaced(count: usize) -> Vec<f32> {
    let low = 20.0_f32.log2();
    let high = 20_000.0_f32.log2();

    (0..count)
        .map(|index| {
            let share = index as f32 / count.saturating_sub(1).max(1) as f32;
            (low + share * (high - low)).exp2()
        })
        .collect()
}

// =====================================
// Spectrum
// =====================================

/// Collects samples and turns them into a smoothed spectrum. Everything it needs is allocated
/// in advance.
#[derive(Clone)]
struct Spectrum {
    /// A ring of the latest samples.
    samples: Vec<f32>,
    position: usize,
    until_update: usize,

    window: Vec<f32>,
    fft: Arc<dyn RealToComplex<f32>>,
    fft_input: Vec<f32>,
    fft_output: Vec<Complex32>,
    fft_scratch: Vec<Complex32>,

    /// Level of each FFT bin in decibels.
    bins: Vec<f32>,

    /// Position of each display point between the bins.
    bin_positions: Vec<f32>,

    /// What is shown: a frequency and a level for each point.
    points: Vec<f32>,
}

impl Spectrum {
    fn new(sample_rate: f32) -> Self {
        let fft = RealFftPlanner::<f32>::new().plan_fft_forward(FFT_SIZE);
        let window = (0..FFT_SIZE)
            .map(|index| 0.5 * (1.0 - (TAU * index as f32 / (FFT_SIZE - 1) as f32).cos()))
            .collect();
        let points = log_spaced(SPECTRUM_POINTS)
            .into_iter()
            .flat_map(|hertz| [hertz, SPECTRUM_FLOOR_DB])
            .collect();

        let mut spectrum = Self {
            samples: vec![0.0; FFT_SIZE],
            position: 0,
            until_update: SPECTRUM_INTERVAL,
            window,
            fft_input: fft.make_input_vec(),
            fft_output: fft.make_output_vec(),
            fft_scratch: fft.make_scratch_vec(),
            fft,
            bins: vec![SPECTRUM_FLOOR_DB; FFT_SIZE / 2],
            bin_positions: vec![0.0; SPECTRUM_POINTS],
            points,
        };
        spectrum.prepare(sample_rate);
        spectrum
    }

    fn prepare(&mut self, sample_rate: f32) {
        let bins_per_hertz = FFT_SIZE as f32 / sample_rate.max(1.0);
        for (position, point) in self.bin_positions.iter_mut().zip(self.points.chunks(2)) {
            *position = point[0] * bins_per_hertz;
        }
    }

    fn clear(&mut self) {
        self.samples.fill(0.0);
        self.until_update = SPECTRUM_INTERVAL;
        for point in self.points.chunks_mut(2) {
            point[1] = SPECTRUM_FLOOR_DB;
        }
    }

    #[inline]
    fn push(&mut self, sample: f32) {
        self.samples[self.position] = sample;
        self.position = (self.position + 1) % FFT_SIZE;
    }

    fn update(&mut self) {
        let (newest, oldest) = self.samples.split_at(self.position);
        for ((input, sample), window) in self
            .fft_input
            .iter_mut()
            .zip(oldest.iter().chain(newest))
            .zip(&self.window)
        {
            *input = sample * window;
        }

        if self
            .fft
            .process_with_scratch(
                &mut self.fft_input,
                &mut self.fft_output,
                &mut self.fft_scratch,
            )
            .is_err()
        {
            return;
        }

        // The logarithm of the squared magnitude saves a square root.
        let full_scale = (FFT_SIZE as f32 / 2.0).ln();
        for (bin, output) in self.bins.iter_mut().zip(&self.fft_output) {
            let nepers = 0.5 * output.norm_sqr().max(1e-30).ln() - full_scale;
            *bin = (DB_PER_NEPER * nepers).clamp(SPECTRUM_FLOOR_DB, SPECTRUM_CEILING_DB);
        }

        let last = self.bins.len() - 1;
        for (position, point) in self.bin_positions.iter().zip(self.points.chunks_mut(2)) {
            let bin = (*position as usize).min(last);

            // High up, a point stands for many bins and shows the loudest of them.
            let radius = (position * 0.02) as usize;
            let level = if radius >= 1 {
                let end = (bin + radius).min(last);
                self.bins[bin.saturating_sub(radius).min(end)..=end]
                    .iter()
                    .copied()
                    .fold(SPECTRUM_FLOOR_DB, f32::max)
            } else {
                let next = self.bins[(bin + 1).min(last)];
                self.bins[bin] + (next - self.bins[bin]) * position.fract()
            };

            // Rises fast and falls slowly.
            let speed = if level > point[1] { 0.8 } else { 0.1 };
            point[1] += (level - point[1]) * speed;
        }
    }
}

// =====================================
// Display
// =====================================

/// What an equalizer shows while its window is open.
#[derive(Clone)]
pub struct EqDisplay {
    spectrum: Spectrum,
    shows_spectrum: bool,

    /// A frequency and a level for each point of the curve.
    curve: Vec<f32>,
    curve_frequencies: Vec<f32>,
    band_curve: Vec<f32>,
    curve_gain: Db<f32>,
    shows_curve: bool,

    telemetry: Telemetry,

    /// Whether the UI has not got the latest numbers yet.
    unpublished: bool,
}

impl Default for EqDisplay {
    fn default() -> Self {
        Self::new(48_000.0)
    }
}

impl EqDisplay {
    pub fn new(sample_rate: f32) -> Self {
        let curve_frequencies = log_spaced(CURVE_POINTS);

        Self {
            spectrum: Spectrum::new(sample_rate),
            shows_spectrum: false,
            curve: curve_frequencies
                .iter()
                .flat_map(|hertz| [*hertz, 0.0])
                .collect(),
            band_curve: vec![0.0; CURVE_POINTS],
            curve_frequencies,
            curve_gain: Db::UNITY,
            shows_curve: false,
            telemetry: Telemetry::new(HEADER_LENGTH + 2 * (SPECTRUM_POINTS + CURVE_POINTS)),
            unpublished: true,
        }
    }

    pub fn prepare(&mut self, sample_rate: f32) {
        self.spectrum.prepare(sample_rate);
    }

    /// Shows silence.
    pub fn clear(&mut self) {
        self.spectrum.clear();
        self.publish();
    }

    /// Delays the next spectrum by half an interval, so that two displays take turns.
    pub fn stagger(&mut self) {
        self.spectrum.until_update = SPECTRUM_INTERVAL / 2;
    }

    pub fn shows_spectrum(&self) -> bool {
        self.shows_spectrum
    }

    /// Follows the messages of the window that switch the spectrum and the curve on and off.
    /// Returns whether the curve has to be drawn.
    pub fn handle_command(&mut self, command: &str, payload: &Value) -> bool {
        let Some(active) = payload.get("active").and_then(Value::as_bool) else {
            return false;
        };

        match command {
            "SET_SPECTRUM_ACTIVE" => {
                if active && !self.shows_spectrum {
                    // What was collected earlier would flash up.
                    self.spectrum.clear();
                }
                self.shows_spectrum = active;
                false
            }
            "SET_MAGNITUDE_ACTIVE" => {
                self.shows_curve = active;
                active
            }
            _ => false,
        }
    }

    /// Adds an output sample. Only useful while [`shows_spectrum`](Self::shows_spectrum).
    #[inline]
    pub fn push(&mut self, sample: f32) {
        self.spectrum.push(sample);
    }

    /// Ends a block of `frames` and updates the spectrum when it is due.
    pub fn advance(&mut self, frames: usize) {
        if self.shows_spectrum {
            self.spectrum.until_update = self.spectrum.until_update.saturating_sub(frames);

            if self.spectrum.until_update == 0 {
                self.spectrum.until_update = SPECTRUM_INTERVAL;
                self.spectrum.update();
                self.unpublished = true;
            }
        }
        if self.unpublished {
            self.publish();
        }
    }

    /// Draws the curve again if it is shown and the bands or the gain changed.
    pub fn refresh_curve(
        &mut self,
        bands: &[DigiParametricEQFilterNode],
        bands_changed: bool,
        gain: Db<f32>,
        sample_rate: f32,
    ) {
        if self.shows_curve && (bands_changed || gain != self.curve_gain) {
            self.draw_curve(bands, gain, sample_rate);
        }
    }

    pub fn draw_curve(
        &mut self,
        bands: &[DigiParametricEQFilterNode],
        gain: Db<f32>,
        sample_rate: f32,
    ) {
        self.curve_gain = gain;
        for point in self.curve.chunks_mut(2) {
            point[1] = gain.get();
        }

        for band in bands {
            let (coefficients, stages) = band.stages();
            if stages == 0 {
                continue;
            }
            coefficients.magnitude_db_batch(
                &self.curve_frequencies,
                sample_rate,
                stages,
                &mut self.band_curve,
            );
            for (point, level) in self.curve.chunks_mut(2).zip(&self.band_curve) {
                point[1] += level;
            }
        }
        self.publish();
    }

    pub fn latest(&self) -> Option<SharedBuffer> {
        self.telemetry.latest()
    }

    /// Hands spectrum and curve to the UI. Tries again after the next block if the UI still
    /// reads every buffer.
    fn publish(&mut self) {
        let (spectrum, curve) = (&self.spectrum.points, &self.curve);

        let published = self.telemetry.publish(|numbers| {
            let (header, rest) = numbers.split_at_mut(HEADER_LENGTH);
            let (spectrum_part, curve_part) = rest.split_at_mut(spectrum.len());

            header.copy_from_slice(&[spectrum.len() as f32, curve.len() as f32]);
            spectrum_part.copy_from_slice(spectrum);
            curve_part.copy_from_slice(curve);
        });
        self.unpublished = !published;
    }
}
