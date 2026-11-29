//! Autocorrelation of the band envelopes and tempo candidate extraction.

use realfft::{RealFftPlanner, num_complex::Complex32};

use crate::onset::{FRAME_RATE, OnsetEnvelopes};

/// Slowest tempo considered as a candidate.
pub const MIN_BPM: f64 = 30.0;
/// Fastest tempo considered as a candidate.
pub const MAX_BPM: f64 = 300.0;
/// Autocorrelation peaks kept as candidates, strongest first.
const MAX_PEAKS: usize = 12;
/// Candidates closer than this relative distance are the same tempo.
const SAME_TEMPO: f64 = 0.02;
/// Metrical multiples of the slowest beat period the autocorrelation covers.
const MAX_MULTIPLE: f64 = 4.0;

/// The tempos a detection may choose from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TempoRange {
    min_bpm: f64,
    max_bpm: f64,
}

impl TempoRange {
    /// Slowest tempo the analyzer supports.
    pub const MIN_BPM: f64 = MIN_BPM;
    /// Fastest tempo the analyzer supports.
    pub const MAX_BPM: f64 = MAX_BPM;

    /// Every tempo the analyzer supports.
    pub const ALL: Self = Self {
        min_bpm: MIN_BPM,
        max_bpm: MAX_BPM,
    };

    /// A range clamped to what the analyzer supports, or `None` when it does not overlap.
    pub fn new(min_bpm: f64, max_bpm: f64) -> Option<Self> {
        if !min_bpm.is_finite() || !max_bpm.is_finite() {
            return None;
        }
        let min_bpm = min_bpm.max(MIN_BPM);
        let max_bpm = max_bpm.min(MAX_BPM);
        (min_bpm < max_bpm).then_some(Self { min_bpm, max_bpm })
    }

    pub fn min_bpm(self) -> f64 {
        self.min_bpm
    }

    pub fn max_bpm(self) -> f64 {
        self.max_bpm
    }

    /// Whether `bpm` is inside this range.
    pub(crate) fn contains(self, bpm: f64) -> bool {
        (self.min_bpm..=self.max_bpm).contains(&bpm)
    }
}

/// Beat period in envelope frames of a tempo.
pub(crate) fn period_of(bpm: f64) -> f64 {
    60.0 * FRAME_RATE / bpm
}

/// Tempo of a beat period in envelope frames.
pub(crate) fn bpm_of(period: f64) -> f64 {
    60.0 * FRAME_RATE / period
}

/// Whether two periods describe the same tempo.
pub(crate) fn same_tempo(a: f64, b: f64) -> bool {
    (a / b - 1.0).abs() < SAME_TEMPO
}

/// Normalized autocorrelation: 1.0 at lag 0, bias-corrected for the shrinking overlap.
pub(crate) struct Autocorrelation {
    values: Vec<f64>,
}

impl Autocorrelation {
    /// Value at a fractional `lag`, linearly interpolated; 0 outside the computed range.
    pub fn at(&self, lag: f64) -> f64 {
        if lag.is_nan() || lag < 0.0 {
            return 0.0;
        }
        let index = lag.floor() as usize;
        let fraction = lag - lag.floor();
        match (self.values.get(index), self.values.get(index + 1)) {
            (Some(a), Some(b)) => a + (b - a) * fraction,
            (Some(a), None) if fraction == 0.0 => *a,
            _ => 0.0,
        }
    }

    /// Largest lag with a value.
    pub fn max_lag(&self) -> usize {
        self.values.len().saturating_sub(1)
    }

    fn weighted_add(&mut self, other: &Self, weight: f64) {
        for (sum, value) in self.values.iter_mut().zip(&other.values) {
            *sum += weight * value;
        }
    }
}

/// Autocorrelation of `signal` with its mean removed, for lags `0..=max_lag`, through an FFT.
pub(crate) fn autocorrelate(signal: &[f32], max_lag: usize) -> Autocorrelation {
    let n = signal.len();
    let max_lag = max_lag.min(n.saturating_sub(1));
    if n < 2 {
        return Autocorrelation { values: vec![0.0] };
    }
    let mean = signal.iter().map(|x| f64::from(*x)).sum::<f64>() / n as f64;
    let size = (2 * n).next_power_of_two();
    let mut planner = RealFftPlanner::<f32>::new();
    let forward = planner.plan_fft_forward(size);
    let inverse = planner.plan_fft_inverse(size);
    let mut buffer = forward.make_input_vec();
    for (slot, value) in buffer.iter_mut().zip(signal) {
        *slot = (f64::from(*value) - mean) as f32;
    }
    let mut spectrum = forward.make_output_vec();
    if forward.process(&mut buffer, &mut spectrum).is_err() {
        return Autocorrelation { values: vec![0.0] };
    }
    for bin in &mut spectrum {
        *bin = Complex32::new(bin.norm_sqr(), 0.0);
    }
    if inverse.process(&mut spectrum, &mut buffer).is_err() {
        return Autocorrelation { values: vec![0.0] };
    }
    let zero = f64::from(buffer[0]) / n as f64;
    let values = buffer[..=max_lag]
        .iter()
        .enumerate()
        .map(|(lag, value)| {
            if zero <= 0.0 {
                0.0
            } else {
                f64::from(*value) / (n - lag) as f64 / zero
            }
        })
        .collect();
    Autocorrelation { values }
}

/// Range of beat periods, in frames, that candidates may take for `frames` of envelope:
/// at least two beats must fit.
pub(crate) fn period_range(frames: usize, range: TempoRange) -> (f64, f64) {
    let shortest = period_of(range.max_bpm()).max(2.0);
    let longest = period_of(range.min_bpm()).min(frames as f64 / 2.0);
    (shortest, longest)
}

/// Autocorrelation of every band, summed with weights by how periodic each band is.
///
/// Returns `None` when no band repeats at all, such as for silence or noise.
pub(crate) fn band_autocorrelation(
    envelopes: &OnsetEnvelopes,
    range: TempoRange,
) -> Option<Autocorrelation> {
    let frames = envelopes.frames();
    let (shortest, longest) = period_range(frames, range);
    if longest <= shortest {
        return None;
    }
    let max_lag = ((longest * MAX_MULTIPLE).ceil() as usize).min(frames * 3 / 4);
    let mut combined = Autocorrelation {
        values: vec![0.0; max_lag + 1],
    };
    let mut total = 0.0;
    for band in &envelopes.bands {
        let acf = autocorrelate(band, max_lag);
        let low = shortest.ceil() as usize;
        let high = (longest.floor() as usize).min(acf.max_lag());
        // A band's weight is its clearest repetition in the tempo range.
        let clarity = acf
            .values
            .get(low..=high)
            .unwrap_or_default()
            .iter()
            .copied()
            .fold(0.0_f64, f64::max);
        if clarity > 0.0 {
            combined.weighted_add(&acf, clarity);
            total += clarity;
        }
    }
    if total <= 0.0 {
        return None;
    }
    combined.values.iter_mut().for_each(|value| *value /= total);
    Some(combined)
}

/// A tempo hypothesis, kept until the final scoring decides between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Candidate {
    /// Beat period in envelope frames.
    pub period: f64,
    /// Autocorrelation at the period.
    pub strength: f64,
}

/// Autocorrelation peaks in the tempo range, strongest first, plus the half and double tempo
/// of each, so octave errors can be resolved by scoring rather than by the peak picker.
pub(crate) fn extract_candidates(
    acf: &Autocorrelation,
    frames: usize,
    range: TempoRange,
) -> Vec<Candidate> {
    let (shortest, longest) = period_range(frames, range);
    let low = (shortest.floor() as usize).max(1);
    let high = (longest.ceil() as usize).min(acf.max_lag().saturating_sub(1));
    let values = &acf.values;
    let mut peaks: Vec<Candidate> = (low..=high)
        .filter(|&lag| {
            let value = values[lag];
            value > 0.0 && value >= values[lag - 1] && value > values[lag + 1]
        })
        .map(|lag| {
            let (a, b, c) = (values[lag - 1], values[lag], values[lag + 1]);
            let curvature = a - 2.0 * b + c;
            let offset = if curvature < 0.0 {
                (0.5 * (a - c) / curvature).clamp(-0.5, 0.5)
            } else {
                0.0
            };
            let period = lag as f64 + offset;
            Candidate {
                period,
                strength: acf.at(period),
            }
        })
        .filter(|candidate| (shortest..=longest).contains(&candidate.period))
        .collect();
    peaks.sort_by(|a, b| b.strength.total_cmp(&a.strength));
    peaks.truncate(MAX_PEAKS);

    let mut candidates: Vec<Candidate> = Vec::with_capacity(peaks.len() * 3);
    let mut add = |period: f64| {
        if !(shortest..=longest).contains(&period)
            || candidates
                .iter()
                .any(|known| same_tempo(known.period, period))
        {
            return;
        }
        candidates.push(Candidate {
            period,
            strength: acf.at(period),
        });
    };
    for peak in &peaks {
        add(peak.period);
    }
    for peak in &peaks {
        add(peak.period * 2.0);
        add(peak.period / 2.0);
    }
    candidates
}

#[cfg(test)]
mod tests {
    use super::{TempoRange, autocorrelate, bpm_of, extract_candidates, period_of, same_tempo};

    /// Impulses every `period` frames.
    fn pulses(frames: usize, period: usize) -> Vec<f32> {
        (0..frames)
            .map(|t| if t % period == 0 { 1.0 } else { 0.0 })
            .collect()
    }

    #[test]
    fn periods_and_tempos_convert_both_ways() {
        assert!((bpm_of(period_of(123.0)) - 123.0).abs() < 1e-9);
    }

    #[test]
    fn autocorrelation_peaks_at_the_period() {
        let acf = autocorrelate(&pulses(1000, 40), 200);
        assert!((acf.at(0.0) - 1.0).abs() < 1e-6);
        assert!(acf.at(40.0) > 0.9);
        assert!(acf.at(80.0) > 0.9);
        assert!(acf.at(20.0) < 0.1);
    }

    #[test]
    fn candidates_include_the_peak_and_its_octaves() {
        let acf = autocorrelate(&pulses(2000, 43), 700);
        let candidates = extract_candidates(&acf, 2000, TempoRange::ALL);
        for octave in [43.0, 21.5, 86.0] {
            assert!(
                candidates.iter().any(|c| same_tempo(c.period, octave)),
                "missing {octave}"
            );
        }
    }
}
