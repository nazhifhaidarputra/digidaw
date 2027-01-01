//! Runs a distortion at a higher sample rate. Distortion makes harmonics without end, and those
//! above half the sample rate come back as unrelated tones. At a higher rate most of them can be
//! filtered out first.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    reason = "buffers are built for the longest chunk, and every index stays inside one"
)]

use std::f64::consts::PI;

use karbeat_macros::EnumParam;
use serde::{Deserialize, Serialize};

use crate::frame::CHUNK;

/// Doublings up to the highest rate.
const STAGES: usize = 3;

/// Size of the filter in each doubling, which has `2 * size + 2` taps beside the middle one, and
/// its extra samples of delay. The first
/// filter cuts right above the audible range; the later ones have more room and can be shorter.
/// The extra delay rounds the latency to whole samples.
const FILTERS: [(usize, usize); STAGES] = [(15, 0), (4, 1), (3, 1)];

/// Shape of the filters' Kaiser window, for 80 dB of attenuation.
const KAISER_BETA: f64 = 7.86;

/// How many times the sample rate a distortion runs at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum Oversampling {
    Off,
    X2,
    #[default]
    X4,
    X8,
}

impl Oversampling {
    fn stages(self) -> usize {
        match self {
            Self::Off => 0,
            Self::X2 => 1,
            Self::X4 => 2,
            Self::X8 => 3,
        }
    }

    /// Samples that the filters delay the sound by.
    pub fn latency_samples(self) -> usize {
        FILTERS
            .iter()
            .take(self.stages())
            .enumerate()
            .map(|(stage, (size, extra))| (2 * size + 1 + extra) >> stage)
            .sum()
    }
}

/// Modified Bessel function of the first kind and order zero, as a series.
fn bessel_i0(x: f64) -> f64 {
    let mut term = 1.0;
    let mut sum = 1.0;
    for index in 1..32 {
        term *= (0.5 * x / f64::from(index)).powi(2);
        sum += term;
    }
    sum
}

/// Doubles the rate and halves it again with a half-band filter: every second tap is zero, apart
/// from the one in the middle.
#[derive(Clone, Debug)]
struct Doubler {
    /// The taps that are not zero, without the middle one. They add up to 1.0.
    taps: Vec<f32>,
    /// Each holds the past first and then the chunk being filtered.
    low: Vec<f32>,
    high: [Vec<f32>; 2],
    size: usize,
    extra: usize,
}

impl Doubler {
    /// `longest` is the most samples at the lower rate that are filtered at once.
    fn new((size, extra): (usize, usize), longest: usize) -> Self {
        let centre = (2 * size + 1) as f64;
        let taps: Vec<f64> = (0..2 * size + 2)
            .map(|index| {
                let offset = 2.0 * index as f64 - centre;
                let edge = (1.0 - (offset / (centre + 1.0)).powi(2)).sqrt();
                let window = bessel_i0(KAISER_BETA * edge);
                window * (0.5 * PI * offset).sin() / offset
            })
            .collect();
        let sum: f64 = taps.iter().sum();
        let history = 2 * size + 1;

        Self {
            taps: taps.iter().map(|tap| (tap / sum) as f32).collect(),
            low: vec![0.0; history + extra + longest],
            high: [0, 1].map(|_| vec![0.0; history + longest]),
            size,
            extra,
        }
    }

    fn reset(&mut self) {
        self.low.fill(0.0);
        self.high.iter_mut().for_each(|past| past.fill(0.0));
    }

    fn filter(taps: &[f32], past: &[f32]) -> f32 {
        taps.iter()
            .zip(past)
            .map(|(tap, sample)| tap * sample)
            .sum()
    }

    /// Writes two samples to `output` for each one of `input`.
    fn rise(&mut self, input: &[f32], output: &mut [f32]) {
        let history = 2 * self.size + 1;
        let start = history + self.extra;
        self.low[start..start + input.len()].copy_from_slice(input);

        for (index, pair) in output.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            pair[0] = Self::filter(&self.taps, &self.low[index..]);
            pair[1] = self.low[index + self.size + 1];
        }
        self.low.copy_within(input.len()..input.len() + start, 0);
    }

    /// Writes one sample to `output` for every two of `input`.
    fn fall(&mut self, input: &[f32], output: &mut [f32]) {
        let history = 2 * self.size + 1;
        let [even, odd] = &mut self.high;
        for (index, pair) in input.as_chunks::<2>().0.iter().enumerate() {
            even[history + index] = pair[0];
            odd[history + index] = pair[1];
        }

        for (index, sample) in output.iter_mut().enumerate() {
            *sample = 0.5 * (Self::filter(&self.taps, &even[index..]) + odd[index + self.size]);
        }
        for past in [even, odd] {
            past.copy_within(output.len()..output.len() + history, 0);
        }
    }
}

/// Oversamples one channel. Allocates only in [`Oversampler::new`].
#[derive(Clone, Debug)]
pub struct Oversampler {
    doublers: [Doubler; STAGES],
    /// The chunk at each of the higher rates.
    chunks: [Vec<f32>; STAGES],
    rate: Oversampling,
}

impl Oversampler {
    pub fn new() -> Self {
        Self {
            doublers: [0, 1, 2].map(|stage| Doubler::new(FILTERS[stage], CHUNK << stage)),
            chunks: [0, 1, 2].map(|stage| vec![0.0; CHUNK << (stage + 1)]),
            rate: Oversampling::default(),
        }
    }

    pub fn reset(&mut self) {
        self.doublers.iter_mut().for_each(Doubler::reset);
    }

    /// Applies `curve` to up to [`CHUNK`] samples at the higher rate. Another rate starts from
    /// silence.
    pub fn process(&mut self, rate: Oversampling, samples: &mut [f32], curve: impl Fn(f32) -> f32) {
        if rate != self.rate {
            self.rate = rate;
            self.reset();
        }
        self.run(rate.stages(), 0, samples, &curve);
    }

    /// Goes up from `stage`, applies the curve at the top, and comes down again.
    fn run(
        &mut self,
        stages: usize,
        stage: usize,
        samples: &mut [f32],
        curve: &impl Fn(f32) -> f32,
    ) {
        if stage == stages {
            samples
                .iter_mut()
                .for_each(|sample| *sample = curve(*sample));
            return;
        }
        // Taken out while the higher stages borrow the rest. An empty vector needs no memory.
        let mut chunk = std::mem::take(&mut self.chunks[stage]);
        let higher = &mut chunk[..2 * samples.len()];
        self.doublers[stage].rise(samples, higher);
        self.run(stages, stage + 1, higher, curve);
        self.doublers[stage].fall(higher, samples);
        self.chunks[stage] = chunk;
    }
}

impl Default for Oversampler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;

    const RATES: [Oversampling; 4] = [
        Oversampling::Off,
        Oversampling::X2,
        Oversampling::X4,
        Oversampling::X8,
    ];

    const LENGTH: u16 = 9_600;

    fn tone(hertz: f32) -> Vec<f32> {
        (0..LENGTH)
            .map(|index| (TAU * hertz * f32::from(index) / 48_000.0).sin())
            .collect()
    }

    fn run(rate: Oversampling, input: &[f32], curve: fn(f32) -> f32) -> Vec<f32> {
        let mut oversampler = Oversampler::new();
        let mut output = input.to_vec();
        for chunk in output.chunks_mut(CHUNK) {
            oversampler.process(rate, chunk, curve);
        }
        output
    }

    fn level(samples: &[f32], hertz: f32) -> f32 {
        let (mut real, mut imaginary) = (0.0, 0.0);
        for (index, sample) in (0_u16..).zip(samples) {
            let turn = TAU * hertz * f32::from(index) / 48_000.0;
            real += sample * turn.cos();
            imaginary += sample * turn.sin();
        }
        2.0 * real.hypot(imaginary) / samples.len() as f32
    }

    #[test]
    fn without_a_curve_only_the_latency_remains() {
        for rate in RATES {
            let latency = rate.latency_samples();
            for hertz in [0.0, 100.0, 5_000.0, 19_000.0] {
                let input: Vec<f32> = tone(hertz).iter().map(|sample| sample + 0.25).collect();
                let output = run(rate, &input, |sample| sample);
                for (index, sample) in output.iter().enumerate().skip(200) {
                    let difference = (sample - input[index - latency]).abs();
                    assert!(difference < 2.0e-3, "{rate:?} at {hertz} Hz: {difference}");
                }
            }
        }
    }

    #[test]
    fn higher_rates_keep_mirrored_harmonics_out() {
        // The fifth harmonic of 7 kHz is at 35 kHz, and comes back at 13 kHz.
        let clip = |sample: f32| (8.0 * sample).clamp(-1.0, 1.0);
        let mirrored = RATES.map(|rate| {
            let output = run(rate, &tone(7_000.0), clip);
            level(&output[4_800..], 13_000.0)
        });
        assert!(mirrored[0] > 0.1, "{mirrored:?}");
        // Much higher harmonics still get there, but they are weak.
        let limit = mirrored[0] / 25.0;
        assert!(
            mirrored[1..].iter().all(|level| *level < limit),
            "{mirrored:?}"
        );
    }
}
