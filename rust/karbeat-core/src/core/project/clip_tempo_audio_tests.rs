//! Clips of tempo-following audio, whose content counts subticks.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::float_cmp,
    clippy::arithmetic_side_effects,
    reason = "fixtures hold the clips they index, and exact conversions are expected"
)]

use std::sync::Arc;

use memmap2::{Mmap, MmapOptions};

use super::{Clip, ClipSourceType, ClipTimeUnit, ResizeEdge, SUBTICKS_PER_TICK, TickScale};
use crate::{
    core::project::{
        ApplicationState, AudioWaveform, ClipLoop, ClipModulation, CurvePoint, DawSource,
        EnvelopePoint, Fade, GainEnvelope, audio_waveform::AudioSampleMode,
    },
    shared::{AudioSourceId, ClipId, TrackId},
};

const S: u64 = SUBTICKS_PER_TICK;

/// 120 BPM at 48 kHz: 25 samples a tick.
fn scale() -> TickScale {
    TickScale::new(120.0, 48_000)
}

fn mono(frames: usize) -> Arc<Mmap> {
    let samples = vec![0.5_f32; frames];
    let bytes: &[u8] = bytemuck::cast_slice(&samples);
    let mut map = MmapOptions::new().len(bytes.len()).map_anon().expect("map");
    map.copy_from_slice(bytes);
    Arc::new(map.make_read_only().expect("read-only"))
}

/// A 120 BPM, 48 kHz project with an audio track and a one-second source in `mode`, recorded
/// at `original_bpm`.
fn project(
    mode: AudioSampleMode,
    original_bpm: Option<f32>,
) -> (ApplicationState, TrackId, AudioSourceId) {
    let mut app = ApplicationState::default();
    app.transport.bpm = 120.0;
    app.audio_config.sample_rate = 48_000;
    let track = app.add_new_audio_track().id;
    let source = app.asset_library.source_map.insert_with_key(|id| {
        Arc::new(AudioWaveform {
            id: Some(id),
            buffer: Some(mono(48_000)),
            sample_rate: 48_000,
            channels: 1,
            sample_mode: mode,
            original_bpm,
            ..AudioWaveform::default()
        })
    });
    (app, track, source)
}

fn stretched() -> (ApplicationState, TrackId, AudioSourceId) {
    project(AudioSampleMode::Stretch, Some(120.0))
}

/// A tempo-following clip at `start_tick`, `length` ticks long from `offset` ticks in.
fn tempo_clip(
    app: &mut ApplicationState,
    track: TrackId,
    source: AudioSourceId,
    start_tick: u64,
    length: u64,
    offset: u64,
) -> ClipId {
    let clip = app
        .create_new_clip(Some(source.to_u64()), ClipSourceType::Audio, track, 0)
        .expect("clip")
        .id;
    app.clips_pool[clip].time = ClipTimeUnit::TempoAudio {
        start_tick,
        loop_length: length * S,
        offset_start: offset * S,
    };
    let track = &mut app.tracks[track];
    track.clips.retain(|id| *id != clip);
    track
        .add_clip(clip, &app.clips_pool)
        .expect("track takes the clip");
    clip
}

fn shaped_audio_clip() -> Clip {
    Clip {
        source: None,
        time: ClipTimeUnit::Audio {
            start_tick: 960,
            loop_length: 4_800,
            offset_start: 2_400,
        },
        envelope: Some(Arc::new(GainEnvelope {
            fade_in: Fade {
                length: 480,
                ..Fade::default()
            },
            crossfade: 240,
            points: vec![EnvelopePoint {
                position: 3_600,
                gain: 0.5,
                ..EnvelopePoint::default()
            }],
            ..GainEnvelope::default()
        })),
        modulation: Some(Arc::new(ClipModulation::new(
            vec![CurvePoint {
                position: 1_200,
                value: 0.5,
                ..CurvePoint::default()
            }],
            Vec::new(),
            ClipLoop {
                enabled: true,
                time: 1_200,
                curve: Vec::new(),
            },
        ))),
        ..Clip::default()
    }
}

#[test]
fn subtick_conversions_round_trip_samples() {
    let scale = scale();
    assert_eq!(scale.subticks_per_sample(), S as f64 / 25.0);
    for samples in [0, 1, 7, 24, 25, 1_001, 48_000, 10_000_019] {
        assert_eq!(
            scale.subticks_to_samples(scale.samples_to_subticks(samples)),
            samples
        );
    }
    assert_eq!(scale.subticks_to_samples(960 * S), 24_000);
    assert_eq!(TickScale::new(120.0, 0).subticks_per_sample(), 0.0);
}

#[test]
fn subtick_spans_tile_where_clips_meet() {
    let scale = TickScale::new(133.7, 44_100);
    let left = scale.subtick_span_samples(17, 100 * S);
    let right_start = scale.to_samples(117);
    assert_eq!(scale.to_samples(17) + left, right_start);
    assert_eq!(scale.subtick_span_samples(u64::MAX, 10), 0);
}

#[test]
fn tempo_audio_reports_samples_at_any_tempo() {
    let time = ClipTimeUnit::TempoAudio {
        start_tick: 960,
        loop_length: 960 * S,
        offset_start: 96 * S,
    };
    assert_eq!(time.start_time_samples(120.0, 48_000), 24_000);
    assert_eq!(time.loop_length_samples(120.0, 48_000), 24_000);
    assert_eq!(time.offset_start_samples(120.0, 48_000), 2_400);
    assert_eq!(time.loop_length_samples(60.0, 48_000), 48_000);
    assert_eq!(time.end_samples(60.0, 48_000), 96_000);
    assert_eq!(time.loop_length_raw(), 960 * S);
    assert!(time.is_samples());
    assert!(time.follows_tempo());
    assert_eq!(time.content_units_per_sample(scale()), S as f64 / 25.0);
    let audio = ClipTimeUnit::Audio {
        start_tick: 0,
        loop_length: 1,
        offset_start: 0,
    };
    assert!(!audio.follows_tempo());
    assert_eq!(audio.content_units_per_sample(scale()), 1.0);
}

#[test]
fn following_the_tempo_converts_content_envelope_and_modulation() {
    let mut clip = shaped_audio_clip();
    let per_sample = S as f64 / 25.0;
    assert!(clip.follow_tempo(true, scale()));
    assert_eq!(
        clip.time,
        ClipTimeUnit::TempoAudio {
            start_tick: 960,
            loop_length: 192 * S,
            offset_start: 96 * S,
        }
    );
    let envelope = clip.envelope.as_deref().expect("envelope");
    assert_eq!(
        envelope.points[0].position,
        (3_600.0 * per_sample).round() as u64
    );
    assert_eq!(envelope.fade_in.length, (480.0 * per_sample).round() as u32);
    assert_eq!(envelope.crossfade, (240.0 * per_sample).round() as u32);
    let modulation = clip.modulation.as_deref().expect("modulation");
    assert_eq!(
        modulation.pan[0].position,
        (1_200.0 * per_sample).round() as u64
    );
    assert_eq!(modulation.looping.time, 48 * S);

    // Already in subticks: nothing changes.
    let converted = clip.clone();
    assert!(!clip.follow_tempo(true, scale()));
    assert_eq!(clip.time, converted.time);

    // And back to samples, where it started.
    assert!(clip.follow_tempo(false, scale()));
    let original = shaped_audio_clip();
    assert_eq!(clip.time, original.time);
    assert_eq!(clip.envelope, original.envelope);
    assert_eq!(clip.modulation, original.modulation);
}

#[test]
fn only_audio_clips_change_units() {
    for time in [
        ClipTimeUnit::Ticks {
            start_time: 0,
            loop_length: 960,
            offset_start: 0,
        },
        ClipTimeUnit::Samples {
            start_time: 0,
            loop_length: 960,
            offset_start: 0,
        },
    ] {
        let mut clip = Clip {
            time: time.clone(),
            ..Clip::default()
        };
        assert!(!clip.follow_tempo(true, scale()));
        assert!(!clip.follow_tempo(false, scale()));
        assert_eq!(clip.time, time);
    }
    // Without samples per tick nothing can convert.
    let mut clip = shaped_audio_clip();
    assert!(!clip.follow_tempo(true, TickScale::new(120.0, 0)));
}

#[test]
fn a_one_sample_clip_keeps_some_length_in_either_unit() {
    let mut clip = Clip {
        time: ClipTimeUnit::TempoAudio {
            start_tick: 0,
            loop_length: 1,
            offset_start: 0,
        },
        ..Clip::default()
    };
    assert!(clip.follow_tempo(false, scale()));
    assert_eq!(clip.time.loop_length_raw(), 1);
}

#[test]
fn dart_sample_views_convert_against_the_clip_unit() {
    let mut clip = shaped_audio_clip();
    let envelope = clip.envelope.as_deref().cloned().expect("envelope");
    let modulation = clip.modulation.as_deref().cloned().expect("modulation");
    // Sample clips pass through untouched.
    assert_eq!(
        clip.envelope_from_samples(envelope.clone(), scale()),
        envelope
    );
    assert_eq!(clip.envelope_in_samples(scale()), Some(envelope.clone()));
    assert_eq!(
        clip.modulation_from_samples(modulation.clone(), scale()),
        modulation
    );

    clip.follow_tempo(true, scale());
    assert_eq!(clip.envelope_in_samples(scale()), Some(envelope.clone()));
    assert_eq!(
        clip.modulation_in_samples(scale()),
        Some(modulation.clone())
    );
    let stored = clip.envelope_from_samples(envelope, scale());
    assert_eq!(Some(&stored), clip.envelope.as_deref());
    let stored = clip.modulation_from_samples(modulation, scale());
    assert_eq!(Some(&stored), clip.modulation.as_deref());

    // At another tempo the same subticks are other samples.
    let half = clip
        .envelope_in_samples(TickScale::new(240.0, 48_000))
        .expect("envelope");
    assert_eq!(half.points[0].position, 1_800);
    assert_eq!(
        Clip::default().envelope_in_samples(scale()),
        None,
        "no envelope, nothing to convert"
    );
}

#[test]
fn new_clips_of_tempo_following_audio_count_subticks() {
    let (mut app, track, source) = stretched();
    let clip = app
        .create_new_clip(Some(source.to_u64()), ClipSourceType::Audio, track, 480)
        .expect("clip");
    assert_eq!(
        clip.time,
        ClipTimeUnit::TempoAudio {
            start_tick: 480,
            loop_length: 1_920 * S,
            offset_start: 0,
        }
    );
    for (mode, original_bpm) in [
        (AudioSampleMode::Default, Some(120.0)),
        (AudioSampleMode::Stretch, None),
    ] {
        let (mut app, track, source) = project(mode, original_bpm);
        let clip = app
            .create_new_clip(Some(source.to_u64()), ClipSourceType::Audio, track, 480)
            .expect("clip");
        assert_eq!(
            clip.time,
            ClipTimeUnit::Audio {
                start_tick: 480,
                loop_length: 48_000,
                offset_start: 0,
            },
            "{mode:?} {original_bpm:?}"
        );
    }
}

#[test]
fn clips_added_to_a_track_take_their_source_unit() {
    let (mut app, track, source) = stretched();
    let clip = Clip {
        source: Some(DawSource::Audio(source)),
        ..shaped_audio_clip()
    };
    app.add_clip_to_track(track, clip).expect("added");
    let added = app.tracks[track].clips()[0];
    assert!(app.clips_pool[added].time.follows_tempo());
    assert_eq!(
        app.clips_pool[added]
            .time
            .loop_length_samples(120.0, 48_000),
        4_800
    );
}

#[test]
fn slicing_tempo_audio_splits_its_subticks() {
    let (mut app, track, source) = stretched();
    let clip = tempo_clip(&mut app, track, source, 960, 960, 96);
    let (left, right) = app.slice_clip(&track, &clip, 1_200).expect("cut");
    assert_eq!(
        left.time,
        ClipTimeUnit::TempoAudio {
            start_tick: 960,
            loop_length: 240 * S,
            offset_start: 96 * S,
        }
    );
    assert_eq!(
        right.time,
        ClipTimeUnit::TempoAudio {
            start_tick: 1_200,
            loop_length: 720 * S,
            offset_start: 336 * S,
        }
    );
    // The halves meet on one sample.
    assert_eq!(
        left.time.end_samples(97.0, 44_100),
        right.time.start_time_samples(97.0, 44_100)
    );
}

#[test]
fn slicing_tempo_audio_at_or_past_its_edges_is_refused() {
    let (mut app, track, source) = stretched();
    let clip = tempo_clip(&mut app, track, source, 960, 960, 0);
    for cut in [0, 960, 1_920, 5_000] {
        assert!(app.slice_clip(&track, &clip, cut).is_err(), "cut at {cut}");
        assert!(app.tracks[track].clips().contains(&clip), "cut at {cut}");
    }
}

#[test]
fn resizing_tempo_audio_moves_its_edges_in_whole_ticks() {
    let (mut app, track, source) = stretched();
    let clip = tempo_clip(&mut app, track, source, 960, 960, 96);
    let right = app
        .resize_clip(track, clip, ResizeEdge::Right, 1_440)
        .expect("resized");
    assert_eq!(right.time.loop_length_raw(), 480 * S);
    let left = app
        .resize_clip(track, clip, ResizeEdge::Left, 1_000)
        .expect("resized");
    assert_eq!(
        left.time,
        ClipTimeUnit::TempoAudio {
            start_tick: 1_000,
            loop_length: 440 * S,
            offset_start: 136 * S,
        }
    );
    // Past the content start, or past the other edge, nothing changes.
    let unchanged = app
        .resize_clip(track, clip, ResizeEdge::Left, 0)
        .expect("resized");
    assert_eq!(unchanged.time, left.time);
    let unchanged = app
        .resize_clip(track, clip, ResizeEdge::Right, 900)
        .expect("resized");
    assert_eq!(unchanged.time, left.time);
}

#[test]
fn batch_resizing_tempo_audio_keeps_ten_ticks_and_the_timeline_start() {
    let (mut app, track, source) = stretched();
    let clip = tempo_clip(&mut app, track, source, 960, 960, 96);
    let resized = app
        .resize_clip_batch(track, vec![clip], ResizeEdge::Right, -5_000)
        .expect("resized");
    assert_eq!(resized[0].time.loop_length_raw(), 10 * S);

    let resized = app
        .resize_clip_batch(track, vec![clip], ResizeEdge::Right, 950)
        .expect("resized");
    assert_eq!(resized[0].time.loop_length_raw(), 960 * S);

    let resized = app
        .resize_clip_batch(track, vec![clip], ResizeEdge::Left, -96)
        .expect("resized");
    assert_eq!(
        resized[0].time,
        ClipTimeUnit::TempoAudio {
            start_tick: 864,
            loop_length: 1_056 * S,
            offset_start: 0,
        }
    );
    let resized = app
        .resize_clip_batch(track, vec![clip], ResizeEdge::Left, -10_000)
        .expect("resized");
    assert_eq!(resized[0].time.start_time_raw(), 0);
    assert_eq!(resized[0].time.offset_start_raw(), 0);
    let resized = app
        .resize_clip_batch(track, vec![clip], ResizeEdge::Left, 100_000)
        .expect("resized");
    assert_eq!(resized[0].time.loop_length_raw(), 10 * S);
}

#[test]
fn moving_and_duplicating_tempo_audio_keeps_its_unit() {
    let (mut app, track, source) = stretched();
    let clip = tempo_clip(&mut app, track, source, 960, 960, 96);
    let moved = app.move_clip(track, track, clip, 3_840).expect("moved");
    assert_eq!(moved.time.start_time_raw(), 3_840);
    assert!(moved.time.follows_tempo());
    let moved = app
        .move_clip_batch(track, track, vec![clip], -960)
        .expect("moved");
    assert_eq!(moved[0].time.start_time_raw(), 2_880);
    let copies = app
        .duplicate_clip_groups(track, &[clip], &[7_680])
        .expect("duplicated");
    assert_eq!(copies[0].time.start_time_raw(), 7_680);
    assert_eq!(copies[0].time.loop_length_raw(), 960 * S);
    assert!(copies[0].time.follows_tempo());
}

#[test]
fn a_tempo_change_leaves_tempo_audio_alone() {
    let (mut app, track, source) = stretched();
    let clip = tempo_clip(&mut app, track, source, 960, 960, 96);
    let before = app.clips_pool[clip].time.clone();
    let durations = app.source_duration_scales();
    app.transport.bpm = 60.0;
    assert!(app.follow_source_durations(120.0, &durations).is_empty());
    assert_eq!(app.clips_pool[clip].time, before);
    // It now plays twice the samples.
    assert_eq!(
        app.clips_pool[clip].time.loop_length_samples(60.0, 48_000),
        48_000
    );
}

#[test]
fn a_tempo_change_leaves_audio_keeping_its_speed_alone() {
    let (mut app, track, source) = project(AudioSampleMode::Default, Some(100.0));
    let clip = app
        .create_new_clip(Some(source.to_u64()), ClipSourceType::Audio, track, 0)
        .expect("clip")
        .id;
    let durations = app.source_duration_scales();
    app.transport.bpm = 60.0;
    assert!(app.follow_source_durations(120.0, &durations).is_empty());
    assert_eq!(app.clips_pool[clip].time.loop_length_raw(), 48_000);
}

#[test]
fn starting_to_follow_the_tempo_converts_clips_into_subticks() {
    let (mut app, track, source) = project(AudioSampleMode::Default, None);
    let clip = app
        .create_new_clip(Some(source.to_u64()), ClipSourceType::Audio, track, 0)
        .expect("clip")
        .id;
    let durations = app.source_duration_scales();
    let waveform = Arc::make_mut(&mut app.asset_library.source_map[source]);
    waveform.sample_mode = AudioSampleMode::Stretch;
    waveform.original_bpm = Some(120.0);
    let previous = app.follow_source_durations(120.0, &durations);
    assert_eq!(previous.len(), 1);
    assert!(matches!(previous[0].time, ClipTimeUnit::Audio { .. }));
    assert_eq!(
        app.clips_pool[clip].time,
        ClipTimeUnit::TempoAudio {
            start_tick: 0,
            loop_length: 1_920 * S,
            offset_start: 0,
        }
    );

    // Undoing swaps the sample timing back.
    let mut previous = previous;
    app.swap_clip_timings(&mut previous);
    assert_eq!(app.clips_pool[clip].time.loop_length_raw(), 48_000);
}

#[test]
fn starting_to_follow_a_slower_source_tempo_converts_and_lengthens() {
    let (mut app, track, source) = project(AudioSampleMode::Default, None);
    let clip = app
        .create_new_clip(Some(source.to_u64()), ClipSourceType::Audio, track, 0)
        .expect("clip")
        .id;
    let durations = app.source_duration_scales();
    let waveform = Arc::make_mut(&mut app.asset_library.source_map[source]);
    waveform.sample_mode = AudioSampleMode::Resampled;
    // Recorded at 60 BPM, the audio plays in half the time at 120.
    waveform.original_bpm = Some(60.0);
    app.follow_source_durations(120.0, &durations);
    assert_eq!(
        app.clips_pool[clip].time,
        ClipTimeUnit::TempoAudio {
            start_tick: 0,
            loop_length: 960 * S,
            offset_start: 0,
        }
    );
}

#[test]
fn stopping_to_follow_the_tempo_converts_clips_back_at_the_current_tempo() {
    let (mut app, track, source) = stretched();
    let clip = tempo_clip(&mut app, track, source, 0, 960, 0);
    app.transport.bpm = 60.0;
    let durations = app.source_duration_scales();
    let waveform = Arc::make_mut(&mut app.asset_library.source_map[source]);
    waveform.sample_mode = AudioSampleMode::Default;
    assert_eq!(app.follow_source_durations(60.0, &durations).len(), 1);
    // At 60 BPM the clip had played 48 000 samples of audio recorded at 120, at half speed;
    // keeping its speed, the audio is 24 000 samples long again.
    assert_eq!(
        app.clips_pool[clip].time,
        ClipTimeUnit::Audio {
            start_tick: 0,
            loop_length: 24_000,
            offset_start: 0,
        }
    );
}

#[test]
fn a_new_source_tempo_rescales_tempo_audio_subticks() {
    let (mut app, track, source) = stretched();
    let clip = tempo_clip(&mut app, track, source, 0, 960, 96);
    let durations = app.source_duration_scales();
    Arc::make_mut(&mut app.asset_library.source_map[source]).original_bpm = Some(60.0);
    assert_eq!(app.follow_source_durations(120.0, &durations).len(), 1);
    assert_eq!(
        app.clips_pool[clip].time,
        ClipTimeUnit::TempoAudio {
            start_tick: 0,
            loop_length: 480 * S,
            offset_start: 48 * S,
        }
    );
}

#[test]
fn syncing_content_units_counts_the_clips_it_converts() {
    let (mut app, track, source) = project(AudioSampleMode::Default, Some(120.0));
    let clip = app
        .create_new_clip(Some(source.to_u64()), ClipSourceType::Audio, track, 0)
        .expect("clip")
        .id;
    assert_eq!(app.sync_clip_content_units(), 0);
    Arc::make_mut(&mut app.asset_library.source_map[source]).sample_mode = AudioSampleMode::Stretch;
    assert_eq!(app.sync_clip_content_units(), 1);
    assert!(app.clips_pool[clip].time.follows_tempo());
    assert_eq!(app.sync_clip_content_units(), 0);
}
