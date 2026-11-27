//! Tempo, beat and downbeat detection: the full pipeline from audio to beat grid.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::{
    AnalysisError,
    beats::{downbeats, track_beats},
    input::{AudioInput, stream_mono},
    onset::{FRAME_RATE, OnsetDetector},
    periodicity::{band_autocorrelation, bpm_of, extract_candidates, period_of},
    scoring::{LOOP_MAX_SECONDS, decide, refine_period},
};

/// Share of the progress taken by the STFT front end; the rest is much faster.
const FRONT_END_SHARE: f32 = 0.9;
/// Shortest audio analyzed, in seconds.
const MIN_SECONDS: f64 = 1.0;
/// A loop's tempo snaps to a whole number of beats over its length when the beat count is
/// this close to whole.
const LOOP_SNAP_BEATS: f64 = 0.1;

/// A tempo the analysis considered, with its final score.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TempoCandidate {
    pub bpm: f32,
    /// Relative to the best scoring candidate, from 0.0 to 1.0.
    pub score: f32,
}

/// Detected tempo, beats and downbeats, in seconds from the start of the audio.
#[derive(Clone, Debug, PartialEq)]
pub struct TempoAnalysis {
    pub bpm: f32,
    /// How clear and steady the detected pulse is, from 0.0 (unclear) to 1.0 (steady).
    pub confidence: f32,
    pub beats: Vec<f32>,
    /// Bar starts, assuming four beats to the bar.
    pub downbeats: Vec<f32>,
    /// Every tempo candidate, best scoring first. The chosen tempo may be the half or double
    /// of the best one after octave resolution.
    pub candidates: Vec<TempoCandidate>,
}

/// Snaps the tempo of a short loop to fit a whole number of beats into its length.
fn snap_to_loop(bpm: f64, duration: f64) -> f64 {
    if duration > LOOP_MAX_SECONDS {
        return bpm;
    }
    let beats = duration * bpm / 60.0;
    let whole = beats.round();
    if whole >= 4.0 && (beats - whole).abs() < LOOP_SNAP_BEATS {
        60.0 * whole / duration
    } else {
        bpm
    }
}

fn seconds(frames: &[f64]) -> Vec<f32> {
    frames
        .iter()
        .map(|frame| (frame / FRAME_RATE) as f32)
        .collect()
}

/// Detects the tempo, beats and downbeats of `input`.
///
/// Runs on the calling thread; a three minute song takes well under a second. `cancel` is
/// checked between blocks of audio, and `progress` receives the fraction done.
pub fn analyze_tempo(
    input: AudioInput<'_>,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(f32),
) -> Result<TempoAnalysis, AnalysisError> {
    if input.channels == 0 || input.sample_rate == 0 || input.frames() == 0 {
        return Err(AnalysisError::InvalidInput("the audio is empty"));
    }
    let duration = input.duration();
    if duration < MIN_SECONDS {
        return Err(AnalysisError::InvalidInput(
            "the audio is too short to detect a tempo",
        ));
    }

    let mut detector = OnsetDetector::new();
    stream_mono(
        input,
        cancel,
        &mut |fraction| progress(fraction * FRONT_END_SHARE),
        &mut |block| detector.push(block),
    )?;
    let envelopes = detector.finish();
    if cancel.load(Ordering::Acquire) {
        return Err(AnalysisError::Cancelled);
    }
    if envelopes.is_silent() {
        return Err(AnalysisError::NoBeats);
    }

    let acf = band_autocorrelation(&envelopes).ok_or(AnalysisError::NoBeats)?;
    let candidates = extract_candidates(&acf, envelopes.frames());
    let decision = decide(&envelopes, &acf, &candidates, duration).ok_or(AnalysisError::NoBeats)?;
    let period = refine_period(&envelopes.combined, decision.period);
    let bpm = snap_to_loop(bpm_of(period), duration);

    let beat_frames = track_beats(&envelopes.combined, period_of(bpm));
    if beat_frames.len() < 2 {
        return Err(AnalysisError::NoBeats);
    }
    let low_band = envelopes.bands.first().map_or(&[][..], Vec::as_slice);
    let downbeat_frames = downbeats(&beat_frames, low_band, &envelopes.combined);
    progress(1.0);

    tracing::debug!(
        "Tempo {bpm:.2} BPM (confidence {:.2}) from {} candidates",
        decision.confidence,
        decision.candidates.len()
    );
    Ok(TempoAnalysis {
        bpm: bpm as f32,
        confidence: decision.confidence as f32,
        beats: seconds(&beat_frames),
        downbeats: seconds(&downbeat_frames),
        candidates: decision
            .candidates
            .iter()
            .map(|candidate| TempoCandidate {
                bpm: bpm_of(candidate.period) as f32,
                score: candidate.score as f32,
            })
            .collect(),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test fixtures fail immediately")]
mod tests {
    use std::{f32::consts::TAU, sync::atomic::AtomicBool};

    use super::{TempoAnalysis, analyze_tempo, snap_to_loop};
    use crate::{AnalysisError, AudioInput};

    const RATE: u32 = 44_100;

    /// Stereo drum loop: kick on beats 1 and 3, snare on 2 and 4, noisy hats on eighths.
    fn drum_loop(bpm: f32, seconds: f32) -> Vec<f32> {
        let frames = (seconds * RATE as f32) as usize;
        let eighth = 30.0 / bpm * RATE as f32;
        let mut seed = 0x2545_f491_u32;
        let mut noise = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed as f32 / u32::MAX as f32) * 2.0 - 1.0
        };
        let mut mono = vec![0.0_f32; frames];
        for step in 0.. {
            let start = (step as f32 * eighth) as usize;
            if start >= frames {
                break;
            }
            let beat = step / 2;
            for (offset, sample) in mono[start..].iter_mut().take(RATE as usize / 5).enumerate() {
                let t = offset as f32 / RATE as f32;
                let mut value = 0.3 * noise() * (-t * 60.0).exp();
                if step % 2 == 0 && beat % 2 == 0 {
                    let phase = TAU * (50.0 * t + 60.0 * (1.0 - (-t * 30.0).exp()));
                    value += 0.9 * phase.sin() * (-t * 12.0).exp();
                }
                if step % 2 == 0 && beat % 2 == 1 {
                    value += 0.6 * noise() * (-t * 20.0).exp();
                }
                *sample += value;
            }
        }
        mono.iter().flat_map(|sample| [*sample, *sample]).collect()
    }

    fn analyze(samples: &[f32]) -> Result<TempoAnalysis, AnalysisError> {
        analyze_tempo(
            AudioInput {
                samples,
                channels: 2,
                sample_rate: RATE,
            },
            &AtomicBool::new(false),
            &mut |_| {},
        )
    }

    #[test]
    fn detects_the_tempo_of_drum_loops() {
        for bpm in [85.0, 100.0, 120.0, 128.0, 140.0, 174.0] {
            let analysis = analyze(&drum_loop(bpm, 20.0)).unwrap();
            // Fast tempos may be read at half time, as many listeners hear them.
            let accepted = if bpm > 160.0 {
                &[bpm, bpm / 2.0][..]
            } else {
                &[bpm][..]
            };
            assert!(
                accepted
                    .iter()
                    .any(|tempo| (analysis.bpm - tempo).abs() < 1.0),
                "{bpm} BPM detected as {}",
                analysis.bpm
            );
            assert!(
                analysis.confidence > 0.5,
                "confidence {}",
                analysis.confidence
            );
            assert!(analysis.candidates.len() > 1);
        }
    }

    #[test]
    fn beats_land_on_the_drum_hits() {
        let bpm = 120.0;
        let analysis = analyze(&drum_loop(bpm, 20.0)).unwrap();
        assert!(analysis.beats.len() >= 36, "{} beats", analysis.beats.len());
        let period = 60.0 / bpm;
        for beat in &analysis.beats {
            let error = (beat / period - (beat / period).round()) * period;
            assert!(error.abs() < 0.02, "beat at {beat} s is {error} s off");
        }
        // Kicks on beats 1 and 3: downbeats are on even beats.
        for downbeat in &analysis.downbeats {
            let index = (downbeat / period).round() as i32;
            assert_eq!(index % 2, 0, "downbeat at {downbeat} s");
        }
    }

    #[test]
    fn silence_has_no_beats_and_short_audio_is_rejected() {
        assert_eq!(
            analyze(&vec![0.0; RATE as usize * 8]),
            Err(AnalysisError::NoBeats)
        );
        assert!(matches!(
            analyze(&vec![0.0; 1000]),
            Err(AnalysisError::InvalidInput(_))
        ));
    }

    #[test]
    fn cancellation_stops_the_analysis() {
        let samples = drum_loop(120.0, 10.0);
        let result = analyze_tempo(
            AudioInput {
                samples: &samples,
                channels: 2,
                sample_rate: RATE,
            },
            &AtomicBool::new(true),
            &mut |_| {},
        );
        assert_eq!(result, Err(AnalysisError::Cancelled));
    }

    #[test]
    fn loop_tempos_snap_to_whole_beats() {
        // 8 beats in 4.01 s is 119.7 BPM.
        assert!((snap_to_loop(119.5, 4.01) - 119.700_75).abs() < 1e-3);
        assert_eq!(snap_to_loop(119.5, 60.0), 119.5);
    }
}
