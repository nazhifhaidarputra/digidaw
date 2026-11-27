//! Beat tracking at a known tempo by dynamic programming (Ellis, 2007), and downbeats.

/// How strongly beat intervals are held to the tempo: higher keeps them more even.
const TIGHTNESS: f64 = 100.0;
/// Edge beats whose smoothed onset strength is below this share of its RMS are dropped.
const EDGE_THRESHOLD: f64 = 0.5;
/// Beats per bar assumed for downbeats.
const BEATS_PER_BAR: usize = 4;

/// Beat positions, in fractional envelope frames, that best follow onsets while keeping
/// beat intervals close to `period`.
pub(crate) fn track_beats(envelope: &[f32], period: f64) -> Vec<f64> {
    let frames = envelope.len();
    if frames == 0 || period.is_nan() || period < 1.0 {
        return Vec::new();
    }
    let shortest = (period / 2.0).round().max(1.0) as usize;
    let longest = (period * 2.0).round() as usize;
    // Interval penalties, indexed by interval.
    let penalty: Vec<f64> = (0..=longest)
        .map(|interval| {
            let ratio = (interval.max(1) as f64 / period).ln();
            TIGHTNESS * ratio * ratio
        })
        .collect();

    let mut cumulative = vec![0.0_f64; frames];
    let mut previous: Vec<Option<usize>> = vec![None; frames];
    for t in 0..frames {
        let mut best: Option<(usize, f64)> = None;
        for (interval, cost) in penalty
            .iter()
            .enumerate()
            .take(longest.min(t) + 1)
            .skip(shortest)
        {
            let before = t - interval;
            let value = cumulative[before] - cost;
            if best.is_none_or(|(_, top)| value > top) {
                best = Some((before, value));
            }
        }
        let onset = f64::from(envelope[t]);
        match best {
            Some((before, value)) if value > 0.0 => {
                cumulative[t] = onset + value;
                previous[t] = Some(before);
            }
            _ => cumulative[t] = onset,
        }
    }

    let Some(last) = last_beat(&cumulative, period) else {
        return Vec::new();
    };
    let mut beats = vec![last];
    while let Some(before) = beats.last().and_then(|&beat| previous[beat]) {
        beats.push(before);
    }
    beats.reverse();
    trim_edges(&mut beats, envelope, period);
    beats
        .into_iter()
        .map(|beat| refine(envelope, beat))
        .collect()
}

/// The best scoring frame within the last beat period. Its chain of beats explains the most
/// onsets; a later off-beat would need squeezed intervals to connect.
fn last_beat(cumulative: &[f64], period: f64) -> Option<usize> {
    let start = cumulative.len().saturating_sub(period.ceil() as usize);
    cumulative
        .iter()
        .enumerate()
        .skip(start)
        // The earliest of equal scores: silence after the last beat only repeats its score.
        .fold(None, |best: Option<(usize, f64)>, (t, &value)| match best {
            Some((_, top)) if top >= value => best,
            _ => Some((t, value)),
        })
        .map(|(t, _)| t)
}

/// Drops leading and trailing beats in stretches without onsets, such as silence or a tail.
fn trim_edges(beats: &mut Vec<usize>, envelope: &[f32], period: f64) {
    let half = (period / 2.0).round().max(1.0) as usize;
    let mut prefix = Vec::with_capacity(envelope.len() + 1);
    prefix.push(0.0_f64);
    for value in envelope {
        let total = prefix.last().copied().unwrap_or_default();
        prefix.push(total + f64::from(*value));
    }
    let smoothed = |t: usize| {
        let low = t.saturating_sub(half);
        let high = (t + half + 1).min(envelope.len());
        (prefix[high] - prefix[low]) / (high - low).max(1) as f64
    };
    let energy: f64 = (0..envelope.len()).map(|t| smoothed(t).powi(2)).sum();
    let threshold = EDGE_THRESHOLD * (energy / envelope.len().max(1) as f64).sqrt();
    let first = beats.iter().position(|&beat| smoothed(beat) >= threshold);
    let last = beats.iter().rposition(|&beat| smoothed(beat) >= threshold);
    match (first, last) {
        (Some(first), Some(last)) => {
            beats.truncate(last + 1);
            beats.drain(..first);
        }
        _ => beats.clear(),
    }
}

/// Moves a beat on an onset peak to the peak's interpolated sub-frame position.
fn refine(envelope: &[f32], beat: usize) -> f64 {
    let (Some(before), Some(at), Some(after)) = (
        beat.checked_sub(1).and_then(|t| envelope.get(t)),
        envelope.get(beat),
        envelope.get(beat + 1),
    ) else {
        return beat as f64;
    };
    let (a, b, c) = (f64::from(*before), f64::from(*at), f64::from(*after));
    let curvature = a - 2.0 * b + c;
    if b >= a && b >= c && curvature < 0.0 {
        beat as f64 + (0.5 * (a - c) / curvature).clamp(-0.5, 0.5)
    } else {
        beat as f64
    }
}

/// Strongest value of `envelope` within a frame of `position`.
fn strength_near(envelope: &[f32], position: f64) -> f64 {
    let center = position.round() as usize;
    (center.saturating_sub(1)..=center + 1)
        .filter_map(|t| envelope.get(t))
        .map(|value| f64::from(*value))
        .fold(0.0, f64::max)
}

/// Every fourth beat, starting from the beat phase with the strongest low-frequency and
/// overall onsets: kick drums and bass notes most often land on the first beat of a bar.
pub(crate) fn downbeats(beats: &[f64], low_band: &[f32], combined: &[f32]) -> Vec<f64> {
    let phase = (0..BEATS_PER_BAR.min(beats.len()))
        .map(|phase| {
            let accents: Vec<f64> = beats
                .iter()
                .skip(phase)
                .step_by(BEATS_PER_BAR)
                .map(|&beat| 2.0 * strength_near(low_band, beat) + strength_near(combined, beat))
                .collect();
            let mean = accents.iter().sum::<f64>() / accents.len().max(1) as f64;
            (phase, mean)
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0, |(phase, _)| phase);
    beats
        .iter()
        .skip(phase)
        .step_by(BEATS_PER_BAR)
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{downbeats, track_beats};

    fn pulses(frames: usize, period: usize, phase: usize) -> Vec<f32> {
        (0..frames)
            .map(|t| {
                if t >= phase && (t - phase).is_multiple_of(period) {
                    1.0
                } else {
                    0.0
                }
            })
            .collect()
    }

    #[test]
    fn beats_follow_the_onsets() {
        let envelope = pulses(1000, 43, 10);
        let beats = track_beats(&envelope, 43.0);
        assert!(beats.len() >= 22, "{} beats", beats.len());
        for (index, beat) in beats.iter().enumerate() {
            assert!(
                (beat - (10 + 43 * index) as f64).abs() < 1.0,
                "beat {index} at {beat}"
            );
        }
    }

    #[test]
    fn beats_bridge_a_missing_onset() {
        let mut envelope = pulses(1000, 40, 0);
        envelope[400] = 0.0;
        let beats = track_beats(&envelope, 40.0);
        assert!(beats.iter().any(|beat| (beat - 400.0).abs() <= 1.0));
    }

    #[test]
    fn downbeats_follow_the_low_accents() {
        let beats: Vec<f64> = (0..16).map(|i| f64::from(i) * 40.0).collect();
        let combined = pulses(700, 40, 0);
        // Kicks on the second beat of every bar.
        let low = pulses(700, 160, 40);
        assert_eq!(
            downbeats(&beats, &low, &combined),
            vec![40.0, 200.0, 360.0, 520.0]
        );
    }
}
