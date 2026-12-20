//! Per-track clip spans, so a block looks only at the clips that can overlap it.

use hashbrown::HashMap;

use karbeat_core::{
    core::project::{AudioTrack, Clip, ClipTimeUnit, TickScale},
    shared::ClipId,
};
use std::ops::Range;

/// Clip spans of every track in project samples at one tempo.
///
/// Song playback asks which clips overlap each block. Walking a track's clip list from its
/// first clip costs a lookup per clip already played, so the cost grows with the song. The
/// spans are computed once per graph and tempo instead, as running maxima that a binary
/// search can cut at both ends.
#[derive(Default)]
pub(super) struct ClipSchedule {
    /// Bits of the tick scale the spans were computed for; `None` forces a rebuild.
    scale_key: Option<u64>,
    /// One entry per graph track, in graph order.
    tracks: Vec<TrackSpans>,
}

#[derive(Default)]
struct TrackSpans {
    /// For each clip, the latest start among it and the clips before it.
    start_ceiling: Vec<u32>,
    /// For each clip, the latest end among it and the clips before it.
    end_ceiling: Vec<u32>,
}

impl ClipSchedule {
    /// Marks the spans stale after the track list or the clips changed.
    pub fn invalidate(&mut self) {
        self.scale_key = None;
    }

    /// Recomputes the spans when the graph or the tempo scale changed since the last call.
    pub fn ensure(
        &mut self,
        tracks: &[AudioTrack],
        clips: &HashMap<ClipId, Clip>,
        scale: TickScale,
    ) {
        if self.scale_key == Some(scale.bits()) && self.tracks.len() == tracks.len() {
            return;
        }
        self.scale_key = Some(scale.bits());
        self.tracks.resize_with(tracks.len(), TrackSpans::default);
        for (spans, track) in self.tracks.iter_mut().zip(tracks) {
            spans.start_ceiling.clear();
            spans.end_ceiling.clear();
            let (mut latest_start, mut latest_end) = (0, 0);
            for clip_id in track.clips() {
                // A stale clip ID plays nothing and must not hide the clips after it.
                if let Some(clip) = clips.get(clip_id) {
                    let (start, length, _) = clip_span_samples(&clip.time, scale);
                    latest_start = latest_start.max(start);
                    latest_end = latest_end.max(start.wrapping_add(length));
                }
                spans.start_ceiling.push(latest_start);
                spans.end_ceiling.push(latest_end);
            }
        }
    }

    /// Indices into the clip list of track `track_index` that can overlap the samples
    /// `start_time..=end_time`. Clips before the range all end before `start_time`; the range
    /// stops at the first clip that starts after `end_time`.
    pub fn candidates(&self, track_index: usize, start_time: u32, end_time: u32) -> Range<usize> {
        let Some(spans) = self.tracks.get(track_index) else {
            return 0..0;
        };
        let last = spans
            .start_ceiling
            .partition_point(|start| *start <= end_time);
        let first = spans
            .end_ceiling
            .partition_point(|end| *end < start_time)
            .min(last);
        first..last
    }
}

/// Timeline start, length, and source offset of a clip in project samples at `scale`, the
/// playing tempo.
///
/// Tick clips convert their absolute start and end ticks, so a clip ends on the sample where
/// a clip placed at its end tick starts. Tempo-following audio converts its subticks the same
/// way, so it covers the same ticks and the same audio at any tempo; other audio keeps its
/// samples.
pub(super) fn clip_span_samples(time: &ClipTimeUnit, scale: TickScale) -> (u32, u32, u32) {
    let to_samples = |ticks: u64| scale.to_samples(ticks) as u32;
    match time {
        ClipTimeUnit::Samples {
            start_time,
            loop_length,
            offset_start,
        } => (
            *start_time as u32,
            *loop_length as u32,
            *offset_start as u32,
        ),
        ClipTimeUnit::Ticks {
            start_time,
            loop_length,
            offset_start,
        } => {
            let start = u64::from(*start_time);
            let st = to_samples(start);
            let end = to_samples(start + u64::from(*loop_length));
            (
                st,
                end.saturating_sub(st),
                to_samples(u64::from(*offset_start)),
            )
        }
        ClipTimeUnit::Audio {
            start_tick,
            loop_length,
            offset_start,
        } => (
            to_samples(*start_tick),
            *loop_length as u32,
            *offset_start as u32,
        ),
        ClipTimeUnit::TempoAudio {
            start_tick,
            loop_length,
            offset_start,
        } => {
            let saturate = |samples: u64| u32::try_from(samples).unwrap_or(u32::MAX);
            (
                to_samples(*start_tick),
                saturate(scale.subtick_span_samples(*start_tick, *loop_length)),
                saturate(scale.subticks_to_samples(*offset_start)),
            )
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::float_cmp,
    clippy::arithmetic_side_effects,
    reason = "fixtures hold the clips they index, and exact factors are expected"
)]
mod tests {
    use super::*;
    use karbeat_core::core::project::{ApplicationState, SUBTICKS_PER_TICK, TrackType};
    use karbeat_utils::color::Color;

    /// A track whose clips have the given `(start, length)` spans in samples, plus the IDs
    /// of the clips in track order.
    fn track(spans: &[(u64, u64)]) -> (Vec<AudioTrack>, HashMap<ClipId, Clip>) {
        let mut app = ApplicationState::default();
        let track_id = app.tracks.insert_with_key(|id| {
            AudioTrack::new(id, "Clips", Color::new_from_rgb(0, 0, 0), TrackType::Audio)
        });
        let ids: Vec<ClipId> = spans
            .iter()
            .map(|(start_time, loop_length)| {
                app.clips_pool.insert_with_key(|id| Clip {
                    name: String::new(),
                    id,
                    source: None,
                    time: ClipTimeUnit::Samples {
                        start_time: *start_time,
                        loop_length: *loop_length,
                        offset_start: 0,
                    },
                    envelope: None,
                    modulation: None,
                })
            })
            .collect();
        app.tracks[track_id].add_clips_bulk(&ids, &app.clips_pool);
        let clips = app
            .clips_pool
            .iter()
            .map(|(id, clip)| (id, clip.clone()))
            .collect();
        (vec![app.tracks[track_id].clone()], clips)
    }

    /// The clips the old full walk visited for a block: every clip not ending before the
    /// block, up to the first one starting after it.
    fn walked(spans: &[(u64, u64)], start_time: u32, end_time: u32) -> Vec<usize> {
        let mut visited = Vec::new();
        for (index, (start, length)) in spans.iter().enumerate() {
            if *start as u32 > end_time {
                break;
            }
            if (*start + *length) as u32 >= start_time {
                visited.push(index);
            }
        }
        visited
    }

    #[test]
    fn candidates_cover_every_clip_the_full_walk_visits() {
        // Back-to-back clips, a long one overlapping its successors, and a gap.
        let spans = [
            (0, 100),
            (100, 100),
            (150, 1_000),
            (200, 50),
            (300, 20),
            (2_000, 100),
            (2_100, 100),
        ];
        let (tracks, clips) = track(&spans);
        let mut schedule = ClipSchedule::default();
        schedule.ensure(&tracks, &clips, TickScale::new(120.0, 48_000));
        for start_time in (0..2_400).step_by(37) {
            for length in [1, 64, 512] {
                let end_time = start_time + length;
                let candidates = schedule.candidates(0, start_time, end_time);
                for index in walked(&spans, start_time, end_time) {
                    assert!(
                        candidates.contains(&index),
                        "clip {index} missing for {start_time}..{end_time}: {candidates:?}"
                    );
                }
                assert!(
                    candidates.end == spans.len() || spans[candidates.end].0 as u32 > end_time,
                    "range for {start_time}..{end_time} stops early: {candidates:?}"
                );
            }
        }
        // Late in the song only the clips near the playhead are visited.
        assert_eq!(schedule.candidates(0, 2_050, 2_060), 5..6);
        assert_eq!(schedule.candidates(1, 0, 100), 0..0);
    }

    #[test]
    fn spans_follow_the_tempo_and_the_graph() {
        let (mut tracks, mut clips) = track(&[(0, 100)]);
        let tick_clip = *tracks[0].clips().first().expect("clip");
        clips.get_mut(&tick_clip).expect("clip").time = ClipTimeUnit::Ticks {
            start_time: 10,
            loop_length: 4,
            offset_start: 0,
        };
        let mut schedule = ClipSchedule::default();
        schedule.ensure(&tracks, &clips, TickScale::new(120.0, 48_000));
        assert_eq!(schedule.candidates(0, 250, 260), 0..1);
        assert!(schedule.candidates(0, 500, 510).is_empty());
        // Twice the samples per tick moves the clip to 500..600.
        schedule.ensure(&tracks, &clips, TickScale::new(60.0, 48_000));
        assert_eq!(schedule.candidates(0, 500, 510), 0..1);

        // A graph edit is picked up after invalidation.
        tracks.clear();
        schedule.invalidate();
        schedule.ensure(&tracks, &clips, TickScale::new(60.0, 48_000));
        assert!(schedule.candidates(0, 500, 510).is_empty());
    }

    fn clip(time: ClipTimeUnit) -> Clip {
        Clip {
            time,
            ..Clip::default()
        }
    }

    fn tempo_audio(start_tick: u64, length_ticks: u64, offset_ticks: u64) -> ClipTimeUnit {
        ClipTimeUnit::TempoAudio {
            start_tick,
            loop_length: length_ticks * SUBTICKS_PER_TICK,
            offset_start: offset_ticks * SUBTICKS_PER_TICK,
        }
    }

    #[test]
    fn tempo_following_audio_covers_the_same_ticks_at_any_tempo() {
        // One beat from beat two, offset by a tenth of a beat.
        let time = tempo_audio(960, 960, 96);
        assert_eq!(
            clip_span_samples(&time, TickScale::new(120.0, 48_000)),
            (24_000, 24_000, 2_400)
        );
        assert_eq!(
            clip_span_samples(&time, TickScale::new(60.0, 48_000)),
            (48_000, 48_000, 4_800)
        );
        assert_eq!(
            clip_span_samples(&time, TickScale::new(240.0, 48_000)),
            (12_000, 12_000, 1_200)
        );
    }

    #[test]
    fn audio_keeping_its_speed_keeps_its_samples_at_any_tempo() {
        let time = ClipTimeUnit::Audio {
            start_tick: 960,
            loop_length: 4_800,
            offset_start: 480,
        };
        assert_eq!(
            clip_span_samples(&time, TickScale::new(120.0, 48_000)),
            (24_000, 4_800, 480)
        );
        assert_eq!(
            clip_span_samples(&time, TickScale::new(60.0, 48_000)),
            (48_000, 4_800, 480)
        );
    }

    #[test]
    fn fractional_subticks_keep_sample_accuracy() {
        let scale = TickScale::new(120.0, 48_000);
        // 25 samples a tick: 1 001 samples is 40.04 ticks, not a whole tick count.
        let subticks = scale.samples_to_subticks(1_001);
        let time = ClipTimeUnit::TempoAudio {
            start_tick: 0,
            loop_length: subticks,
            offset_start: scale.samples_to_subticks(7),
        };
        assert_eq!(clip_span_samples(&time, scale), (0, 1_001, 7));
    }

    #[test]
    fn tempo_audio_clips_that_meet_in_subticks_meet_on_one_sample() {
        // An odd tempo, so a subtick is not a whole number of samples.
        let scale = TickScale::new(133.7, 44_100);
        let left = ClipTimeUnit::TempoAudio {
            start_tick: 17,
            loop_length: 12_345,
            offset_start: 0,
        };
        let (start, length, _) = clip_span_samples(&left, scale);
        // The right half of a cut at tick 17 + 12 345 / 256, rounded down, starts there.
        let cut_tick = 17 + 12_345 / SUBTICKS_PER_TICK;
        let left_cut = ClipTimeUnit::TempoAudio {
            start_tick: 17,
            loop_length: (cut_tick - 17) * SUBTICKS_PER_TICK,
            offset_start: 0,
        };
        let right = tempo_audio(cut_tick, 10, 0);
        let (left_start, left_length, _) = clip_span_samples(&left_cut, scale);
        let (right_start, _, _) = clip_span_samples(&right, scale);
        assert_eq!(left_start + left_length, right_start);
        assert!(start + length > right_start);
    }

    #[test]
    fn tempo_audio_spans_saturate_instead_of_wrapping() {
        let time = ClipTimeUnit::TempoAudio {
            start_tick: 0,
            loop_length: u64::MAX / 2,
            offset_start: u64::MAX / 2,
        };
        let (_, length, offset) = clip_span_samples(&time, TickScale::new(10.0, 192_000));
        assert_eq!((length, offset), (u32::MAX, u32::MAX));
    }

    #[test]
    fn tempo_audio_spans_rebuild_when_the_tempo_changes() {
        let (tracks, mut clips) = track(&[(0, 100)]);
        let clip_id = *tracks[0].clips().first().expect("clip");
        *clips.get_mut(&clip_id).expect("clip") = clip(tempo_audio(0, 40, 0));
        let mut schedule = ClipSchedule::default();
        // 40 ticks: 1 000 samples at 120 BPM, 2 000 at 60.
        schedule.ensure(&tracks, &clips, TickScale::new(120.0, 48_000));
        assert!(schedule.candidates(0, 1_500, 1_600).is_empty());
        schedule.ensure(&tracks, &clips, TickScale::new(60.0, 48_000));
        assert_eq!(schedule.candidates(0, 1_500, 1_600), 0..1);
    }
}
