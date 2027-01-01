//! Measures rendered audio: loudness, peaks, stereo image, and spectrum.
#![allow(
    clippy::as_conversions,
    reason = "frame counts, seconds, and frequencies convert within the range of a song"
)]

use anyhow::{Context, ensure};
use hound::{SampleFormat, WavReader};
use karbeat_dsp::loudness::LoudnessMeter;
use realfft::{RealFftPlanner, num_complex::Complex32};
use serde_json::{Map, Value, json};
use std::{f32::consts::TAU, path::Path};

/// Samples in each analysed window.
const WINDOW: usize = 4_096;
/// Lowest level in an answer, in decibels.
const SILENCE: f64 = -120.0;

/// Names and upper limits of the bands, in hertz.
const BANDS: [(&str, f32); 7] = [
    ("sub_20_60", 60.0),
    ("bass_60_150", 150.0),
    ("low_mid_150_500", 500.0),
    ("mid_500_2k", 2_000.0),
    ("presence_2k_5k", 5_000.0),
    ("treble_5k_10k", 10_000.0),
    ("air_10k_20k", 20_000.0),
];

/// Interleaved stereo audio.
pub struct Rendered {
    samples: Vec<f32>,
    rate: u32,
}

/// A part of the render to measure, in seconds.
pub struct Section {
    pub name: String,
    pub from: f64,
    pub to: f64,
}

impl Rendered {
    pub fn read(path: &Path) -> anyhow::Result<Self> {
        let reader = WavReader::open(path)?;
        let spec = reader.spec();
        ensure!(spec.channels == 2, "Only stereo renders can be measured");
        let samples = match spec.sample_format {
            SampleFormat::Float => reader
                .into_samples::<f32>()
                .collect::<Result<Vec<_>, _>>()?,
            SampleFormat::Int => {
                let full = 2.0_f32.powi(i32::from(spec.bits_per_sample) - 1);
                reader
                    .into_samples::<i32>()
                    .map(|sample| sample.map(|sample| sample as f32 / full))
                    .collect::<Result<Vec<_>, _>>()?
            }
        };
        Ok(Self {
            samples,
            rate: spec.sample_rate,
        })
    }

    pub fn seconds(&self) -> f64 {
        (self.samples.len() / 2) as f64 / f64::from(self.rate)
    }

    /// The measurements of a section, or of everything.
    pub fn measure(&self, section: Option<&Section>) -> anyhow::Result<Value> {
        let frame = |seconds: f64| {
            let sample = (seconds * f64::from(self.rate)).round().max(0.0) as usize * 2;
            sample.min(self.samples.len())
        };
        let range = section.map_or(0..self.samples.len(), |section| {
            frame(section.from)..frame(section.to)
        });
        let samples = self
            .samples
            .get(range)
            .context("The section ends before it starts")?;
        ensure!(!samples.is_empty(), "The section is empty");

        let peak = samples
            .iter()
            .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
        let clipped = samples.iter().filter(|sample| sample.abs() > 1.0).count();
        let power = mean_square(samples.iter().copied());
        let (loudness, loudest) = self.loudness(samples);
        Ok(json!({
            "lufs": rounded(loudness),
            "loudest_3_seconds_lufs": rounded(loudest),
            "peak_db": amplitude_db(f64::from(peak)),
            "samples_over_0_db": clipped,
            "crest_db": rounded(amplitude_db(f64::from(peak)) - power_db(power)),
            "correlation": rounded(correlation(samples)),
            "bands_db": self.bands(samples),
        }))
    }

    /// Integrated loudness, and the highest loudness of three seconds.
    fn loudness(&self, samples: &[f32]) -> (f64, f64) {
        let mut meter = LoudnessMeter::new(self.rate);
        let mut loudest = f32::NEG_INFINITY;
        for block in samples.chunks(self.rate as usize / 5) {
            meter.process(block, 2, self.rate);
            loudest = loudest.max(meter.reading().short_term);
        }
        let integrated = f64::from(meter.reading().integrated);
        (integrated.max(SILENCE), f64::from(loudest).max(SILENCE))
    }

    /// Level of each band over the whole section, where a full-scale sine reads about -3 dB.
    fn bands(&self, samples: &[f32]) -> Value {
        let fft = RealFftPlanner::<f32>::new().plan_fft_forward(WINDOW);
        let mut input = fft.make_input_vec();
        let mut output = fft.make_output_vec();
        let mut powers = [0.0_f64; BANDS.len()];
        let mut windows = 0.0_f64;
        for channel in 0..2_usize {
            for frames in samples.chunks_exact(WINDOW * 2) {
                let one_side = frames.iter().skip(channel).step_by(2);
                for (index, (place, sample)) in input.iter_mut().zip(one_side).enumerate() {
                    let hann = 0.5 - 0.5 * (TAU * index as f32 / WINDOW as f32).cos();
                    *place = sample * hann;
                }
                if fft.process(&mut input, &mut output).is_ok() {
                    self.add_powers(&output, &mut powers);
                    windows += 1.0;
                }
            }
        }

        let levels: Map<_, _> = BANDS
            .iter()
            .zip(powers)
            .map(|((name, _), power)| {
                (
                    (*name).to_owned(),
                    json!(power_db(power / windows.max(1.0))),
                )
            })
            .collect();
        Value::Object(levels)
    }

    fn add_powers(&self, bins: &[Complex32], powers: &mut [f64; BANDS.len()]) {
        // A Hann window keeps 3/8 of the power, and each bin stands for two halves.
        let scale = 2.0 / (0.375 * (WINDOW as f64) * (WINDOW as f64));
        for (index, bin) in bins.iter().enumerate() {
            let frequency = index as f32 * self.rate as f32 / WINDOW as f32;
            if frequency < 20.0 {
                continue;
            }
            let band = BANDS.iter().position(|(_, limit)| frequency < *limit);
            if let Some(power) = band.and_then(|band| powers.get_mut(band)) {
                *power += f64::from(bin.norm_sqr()) * scale;
            }
        }
    }
}

fn mean_square(samples: impl Iterator<Item = f32>) -> f64 {
    let (sum, count) = samples.fold((0.0_f64, 0.0_f64), |(sum, count), sample| {
        (sum + f64::from(sample) * f64::from(sample), count + 1.0)
    });
    sum / count.max(1.0)
}

/// How alike the sides are: 1 for mono, 0 for unrelated sides, and below 0 when a mono sum
/// cancels.
fn correlation(samples: &[f32]) -> f64 {
    let (pairs, _) = samples.as_chunks::<2>();
    let (mut product, mut left, mut right) = (0.0_f64, 0.0_f64, 0.0_f64);
    for [l, r] in pairs {
        let (l, r) = (f64::from(*l), f64::from(*r));
        product += l * r;
        left += l * l;
        right += r * r;
    }
    let size = (left * right).sqrt();
    if size > 0.0 { product / size } else { 1.0 }
}

fn rounded(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn power_db(power: f64) -> f64 {
    rounded((10.0 * power.log10()).max(SILENCE))
}

fn amplitude_db(amplitude: f64) -> f64 {
    rounded((20.0 * amplitude.log10()).max(SILENCE))
}
