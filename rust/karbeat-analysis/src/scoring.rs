//! Multi-resolution scoring of tempo candidates, half and double tempo resolution, and the
//! confidence of the result.
//!
//! Each candidate is judged at several resolutions:
//!
//! * **Metrical**: the autocorrelation at the beat period and its multiples (half bar, bar),
//!   so a tempo whose beats also group into bars scores higher.
//! * **Subdivision**: the autocorrelation at half the period. Real beats are usually split
//!   into eighths; a tempo two thirds or three quarters of the real one is not.
//! * **Pulse**: frame-accurate alignment of a beat pulse train with the onset envelope, at its
//!   best phase. Wrong periods drift out of phase and smear.
//! * **Stability**: the local autocorrelation at the period in overlapping time windows, so a
//!   tempo that holds for the whole audio beats one that fits a single passage.
//!
//! A log-normal tempo prior breaks near ties, and short audio that looks like a cut loop
//! favors tempos that fit a whole number of beats into it.
//!
//! The weights and priors were chosen with the golden test (`tests/golden.rs`), checked by
//! cross-validation on halves of the set so they do not just memorize it.

use crate::{
    onset::{FRAME_RATE, OnsetEnvelopes},
    periodicity::{Autocorrelation, Candidate, bpm_of, same_tempo},
};

/// Metrical multiples of the period and their weights.
const METRICAL_LEVELS: [(f64, f64); 4] = [(1.0, 1.0), (2.0, 0.5), (3.0, 0.33), (4.0, 0.25)];
/// Weight of the off-beat in the pulse train, relative to the beat.
const OFFBEAT_WEIGHT: f64 = 0.5;
/// Stability windows, in seconds.
const WINDOW_SECONDS: f64 = 10.0;
const WINDOW_HOP_SECONDS: f64 = 5.0;
/// Weights of the metrical, pulse and stability scores, each relative to the best candidate,
/// and of the subdivision autocorrelation.
const METRICAL_WEIGHT: f64 = 0.4;
const PULSE_WEIGHT: f64 = 0.5;
const STABILITY_WEIGHT: f64 = 0.15;
const SUBDIVISION_WEIGHT: f64 = 0.6;
/// Center and width, in octaves, of the tempo prior applied to every candidate.
const PRIOR_CENTER_BPM: f64 = 120.0;
const PRIOR_OCTAVES: f64 = 0.6;
/// Audio up to this long may be a loop cut to a whole number of beats.
pub(crate) const LOOP_MAX_SECONDS: f64 = 32.0;
/// Share of the score decided by how well a tempo fits a loop's length.
const LOOP_WEIGHT: f64 = 0.5;
/// Beat count error, in beats, that halves a loop fit.
const LOOP_TOLERANCE_BEATS: f64 = 0.06;
/// Half or double tempos considered in octave resolution must reach this share of the best
/// candidate's acoustic score.
const OCTAVE_RATIO: f64 = 0.4;
/// Center and width, in octaves, of the tempo preference that decides between octaves.
/// Half and double tempos sound much alike, so where listeners place the beat decides.
const OCTAVE_CENTER_BPM: f64 = 105.0;
const OCTAVE_WIDTH: f64 = 0.5;
/// Relative range and step of the final period refinement.
const REFINE_RANGE: f64 = 0.02;
const REFINE_STEPS: usize = 80;

/// A candidate after scoring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scored {
    /// Beat period in envelope frames.
    pub period: f64,
    /// Overall score, 0..1 relative to the best candidate.
    pub score: f64,
    /// Score from the audio alone, before the tempo prior.
    acoustic: f64,
    /// Mean local autocorrelation at the period, 0..1.
    stability: f64,
}

/// The tempo chosen from the candidates.
pub(crate) struct Decision {
    pub period: f64,
    /// 0 (no clear pulse) to 1 (one steady, unambiguous tempo).
    pub confidence: f64,
    /// Every candidate, best first.
    pub candidates: Vec<Scored>,
}

/// Envelope value at a fractional frame, linearly interpolated; 0 outside.
fn sample(envelope: &[f32], position: f64) -> f64 {
    if position.is_nan() || position < 0.0 {
        return 0.0;
    }
    let index = position.floor() as usize;
    let fraction = position - position.floor();
    match (envelope.get(index), envelope.get(index + 1)) {
        (Some(a), Some(b)) => f64::from(*a) + f64::from(b - a) * fraction,
        (Some(a), None) => f64::from(*a),
        _ => 0.0,
    }
}

/// Mean envelope value on a pulse train of `period` starting at `phase`, with off-beats at
/// half weight.
fn pulse_at(envelope: &[f32], period: f64, phase: f64) -> f64 {
    let frames = envelope.len() as f64;
    let mut sum = 0.0;
    let mut count = 0.0;
    let mut position = phase;
    while position < frames {
        sum +=
            sample(envelope, position) + OFFBEAT_WEIGHT * sample(envelope, position + period / 2.0);
        count += 1.0;
        position += period;
    }
    if count > 0.0 { sum / count } else { 0.0 }
}

/// Best phase of a pulse train of `period`, and how far its alignment stands above the
/// average phase.
pub(crate) fn best_phase(envelope: &[f32], period: f64) -> (f64, f64) {
    let phases = period.ceil().max(1.0) as usize;
    let mut best = (0.0, f64::MIN);
    let mut total = 0.0;
    for step in 0..phases {
        let phase = step as f64;
        let value = pulse_at(envelope, period, phase);
        total += value;
        if value > best.1 {
            best = (phase, value);
        }
    }
    (best.0, (best.1 - total / phases as f64).max(0.0))
}

/// Mean over the autocorrelation's metrical multiples of `period` it covers.
fn metrical(acf: &Autocorrelation, period: f64) -> f64 {
    let (sum, weights) = METRICAL_LEVELS
        .iter()
        .filter(|(multiple, _)| multiple * period <= acf.max_lag() as f64)
        .fold((0.0, 0.0), |(sum, weights), (multiple, weight)| {
            (
                sum + weight * acf.at(multiple * period).max(0.0),
                weights + weight,
            )
        });
    if weights > 0.0 { sum / weights } else { 0.0 }
}

/// Normalized autocorrelation of `window` at a fractional `lag`, mean removed.
fn local_autocorrelation(window: &[f32], lag: f64) -> f64 {
    let n = window.len();
    let mean = window.iter().map(|x| f64::from(*x)).sum::<f64>() / n.max(1) as f64;
    let variance = window
        .iter()
        .map(|x| (f64::from(*x) - mean).powi(2))
        .sum::<f64>()
        / n.max(1) as f64;
    let span = n as f64 - lag - 1.0;
    if variance <= 1e-12 || span < 1.0 {
        return 0.0;
    }
    let count = span.floor() as usize;
    let sum: f64 = (0..count)
        .map(|t| (f64::from(window[t]) - mean) * (sample(window, t as f64 + lag) - mean))
        .sum();
    sum / count as f64 / variance
}

/// Mean over overlapping time windows of the local autocorrelation at `period`.
fn stability(envelope: &[f32], period: f64) -> f64 {
    let length = ((WINDOW_SECONDS * FRAME_RATE) as usize).max((period * 3.0) as usize);
    let hop = ((WINDOW_HOP_SECONDS * FRAME_RATE) as usize).max(1);
    let mut starts: Vec<usize> = (0..)
        .map(|index| index * hop)
        .take_while(|start| start + length <= envelope.len())
        .collect();
    if starts.is_empty() {
        starts.push(0);
    }
    let total: f64 = starts
        .iter()
        .map(|&start| {
            let end = (start + length).min(envelope.len());
            local_autocorrelation(&envelope[start..end], period).max(0.0)
        })
        .sum();
    total / starts.len() as f64
}

/// Log-normal preference centered on `center` BPM, `octaves` wide; 1.0 at its center.
fn log_normal(bpm: f64, center: f64, octaves: f64) -> f64 {
    let distance = (bpm / center).log2() / octaves;
    (-0.5 * distance * distance).exp()
}

/// Tempo prior applied to every candidate.
fn prior(bpm: f64) -> f64 {
    log_normal(bpm, PRIOR_CENTER_BPM, PRIOR_OCTAVES)
}

/// How well `bpm` fits a whole number of beats into a loop of `duration` seconds: 1.0 for
/// a whole number of bars, less for a whole number of beats, near 0 otherwise.
pub(crate) fn loop_fit(bpm: f64, duration: f64) -> f64 {
    let beats = duration * bpm / 60.0;
    let whole = beats.round();
    if whole < 2.0 {
        return 0.0;
    }
    let error = (beats - whole) / LOOP_TOLERANCE_BEATS;
    let grouping = if whole % 4.0 == 0.0 {
        1.0
    } else if whole % 2.0 == 0.0 {
        0.7
    } else {
        0.4
    };
    grouping * 0.5_f64.powf(error * error)
}

/// `values` divided by their maximum.
fn normalized(values: &[f64]) -> Vec<f64> {
    let max = values.iter().copied().fold(0.0_f64, f64::max);
    values
        .iter()
        .map(|value| if max > 0.0 { value / max } else { 0.0 })
        .collect()
}

/// Whether two periods are the same tempo or an octave apart.
fn octave_related(a: f64, b: f64) -> bool {
    [0.5, 1.0, 2.0].iter().any(|ratio| same_tempo(a, b * ratio))
}

/// Scores every candidate, resolves half and double tempo, and rates the confidence.
///
/// `duration` is the audio length in seconds. Returns `None` without candidates.
pub(crate) fn decide(
    envelopes: &OnsetEnvelopes,
    acf: &Autocorrelation,
    candidates: &[Candidate],
    duration: f64,
) -> Option<Decision> {
    let envelope = &envelopes.combined;
    let metrical_scores: Vec<f64> = candidates
        .iter()
        .map(|candidate| metrical(acf, candidate.period))
        .collect();
    let pulse_scores: Vec<f64> = candidates
        .iter()
        .map(|candidate| best_phase(envelope, candidate.period).1)
        .collect();
    let stability_scores: Vec<f64> = candidates
        .iter()
        .map(|candidate| stability(envelope, candidate.period))
        .collect();
    let metrical_scores = normalized(&metrical_scores);
    let pulse_scores = normalized(&pulse_scores);
    let relative_stability = normalized(&stability_scores);
    let is_loop = duration <= LOOP_MAX_SECONDS;

    let mut scored: Vec<Scored> = candidates
        .iter()
        .enumerate()
        .map(|(index, candidate)| {
            let bpm = bpm_of(candidate.period);
            let mut acoustic = METRICAL_WEIGHT * metrical_scores[index]
                + PULSE_WEIGHT * pulse_scores[index]
                + STABILITY_WEIGHT * relative_stability[index]
                + SUBDIVISION_WEIGHT * acf.at(candidate.period / 2.0).max(0.0);
            if is_loop {
                acoustic *= 1.0 - LOOP_WEIGHT + LOOP_WEIGHT * loop_fit(bpm, duration);
            }
            Scored {
                period: candidate.period,
                score: acoustic * prior(bpm),
                acoustic,
                stability: stability_scores[index],
            }
        })
        .collect();
    let top = scored.iter().map(|c| c.score).fold(0.0_f64, f64::max);
    if top <= 0.0 {
        return None;
    }
    scored.iter_mut().for_each(|c| c.score /= top);
    scored.sort_by(|a, b| b.score.total_cmp(&a.score));

    let best = *scored.first()?;
    let chosen = resolve_octave(&scored, best);
    let rival = scored
        .iter()
        .filter(|c| !octave_related(c.period, chosen.period))
        .map(|c| c.score)
        .fold(0.0_f64, f64::max);
    let margin = (1.0 - rival / best.score.max(1e-9)).clamp(0.0, 1.0);
    let salience = acf.at(chosen.period).clamp(0.0, 1.0);
    let steadiness = chosen.stability.clamp(0.0, 1.0);
    let confidence = (0.7 * (salience * steadiness).sqrt() + 0.3 * margin).clamp(0.0, 1.0);
    Some(Decision {
        period: chosen.period,
        confidence,
        candidates: scored,
    })
}

/// Half / double tempo resolution: among the best candidate and its half and double tempos
/// that sound nearly as good, picks the one with the best acoustic score weighed by the
/// octave preference.
fn resolve_octave(scored: &[Scored], best: Scored) -> Scored {
    let weigh = |candidate: &Scored| {
        candidate.acoustic * log_normal(bpm_of(candidate.period), OCTAVE_CENTER_BPM, OCTAVE_WIDTH)
    };
    scored
        .iter()
        .filter(|candidate| octave_related(candidate.period, best.period))
        .filter(|candidate| candidate.acoustic >= OCTAVE_RATIO * best.acoustic)
        .max_by(|a, b| weigh(a).total_cmp(&weigh(b)))
        .copied()
        .unwrap_or(best)
}

/// Refines `period` to the nearby value whose pulse train aligns best with the whole
/// envelope, which resolves the tempo far finer than one envelope frame.
pub(crate) fn refine_period(envelope: &[f32], period: f64) -> f64 {
    let mut best = (period, best_phase(envelope, period).1);
    for step in 0..=REFINE_STEPS {
        let offset = -REFINE_RANGE + 2.0 * REFINE_RANGE * step as f64 / REFINE_STEPS as f64;
        let candidate = period * (1.0 + offset);
        let contrast = best_phase(envelope, candidate).1;
        if contrast > best.1 {
            best = (candidate, contrast);
        }
    }
    best.0
}

#[cfg(test)]
mod tests {
    use super::{Scored, best_phase, loop_fit, prior, refine_period, resolve_octave};
    use crate::periodicity::period_of;

    fn pulses(frames: usize, period: f64, phase: f64) -> Vec<f32> {
        let mut envelope = vec![0.0_f32; frames];
        let mut position = phase;
        while (position as usize) < frames {
            envelope[position.round() as usize] = 1.0;
            position += period;
        }
        envelope
    }

    #[test]
    fn best_phase_finds_the_pulse() {
        let envelope = pulses(2000, 40.0, 13.0);
        let (phase, contrast) = best_phase(&envelope, 40.0);
        assert_eq!(phase, 13.0);
        assert!(contrast > 0.5);
        assert!(best_phase(&envelope, 37.0).1 < contrast / 2.0);
    }

    #[test]
    fn refinement_finds_a_fractional_period() {
        let envelope = pulses(20_000, 43.07, 5.0);
        let refined = refine_period(&envelope, 43.0);
        assert!((refined - 43.07).abs() < 0.03, "refined to {refined}");
    }

    #[test]
    fn loops_prefer_whole_bars() {
        // 8 beats at 120 BPM in 4 s.
        assert!(loop_fit(120.0, 4.0) > 0.99);
        assert!(loop_fit(90.0, 4.0) < loop_fit(120.0, 4.0));
        assert!(loop_fit(127.0, 4.0) < 0.1);
    }

    #[test]
    fn prior_peaks_at_its_center() {
        assert!((prior(120.0) - 1.0).abs() < 1e-12);
        assert!(prior(60.0) < prior(90.0));
        assert!((prior(60.0) - prior(240.0)).abs() < 1e-12);
    }

    fn scored(bpm: f64, acoustic: f64) -> Scored {
        Scored {
            period: period_of(bpm),
            score: acoustic * prior(bpm),
            acoustic,
            stability: 0.5,
        }
    }

    #[test]
    fn octave_resolution_prefers_the_common_tempo_range_among_close_octaves() {
        // 60 BPM wins the scores, but its double sounds nearly as good.
        let candidates = [scored(60.0, 1.0), scored(120.0, 0.8), scored(80.0, 0.7)];
        let chosen = resolve_octave(&candidates, candidates[0]);
        assert_eq!(chosen.period, period_of(120.0));
        // A double tempo far weaker than the winner is not taken.
        let candidates = [scored(60.0, 1.0), scored(120.0, 0.2)];
        let chosen = resolve_octave(&candidates, candidates[0]);
        assert_eq!(chosen.period, period_of(60.0));
    }
}
