//! Tests for `api::clip_api`

#[cfg(test)]
mod tests {
    use crate::clip_api;
    use crate::{
        test::helpers::{make_ctx, make_seeded_ctx},
        undo,
    };
    use karbeat_audio::context::DawContext;
    use karbeat_core::core::project::{
        ClipboardContent, DawSource,
        clip::{Clip, ClipSourceType, ClipTimeUnit, ResizeEdge},
    };
    use karbeat_core::shared::AudioSourceId;
    use karbeat_core::shared::id::{ClipId, TrackId};

    fn add_midi_clip(ctx: &mut DawContext, track_id: TrackId, start: u32) -> Clip {
        clip_api::add_clip(ctx, None, ClipSourceType::Midi, track_id, start)
            .expect("add_clip should succeed")
    }

    fn add_audio_clip(ctx: &mut DawContext, track_id: TrackId, start: u64) -> Clip {
        let app = ctx.app_state.unrecorded();
        let clip_id = app.clips_pool.insert_with_key(|id| Clip {
            name: "test audio".to_string(),
            id,
            source: Some(DawSource::Audio(AudioSourceId::from(9999))),
            time: ClipTimeUnit::Audio {
                start_tick: start,
                loop_length: 48_000,
                offset_start: 0,
            },
            envelope: None,
            modulation: None,
        });
        app.tracks
            .get_mut(track_id)
            .expect("audio track should exist")
            .add_clip(clip_id, &app.clips_pool)
            .expect("audio track should accept audio clip");
        app.clips_pool[clip_id].clone()
    }

    #[test]
    fn get_clip_happy_path() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        // The seeded ctx already has one clip on midi_id (from make_seeded_ctx)
        let clips: Vec<_> = ctx.app_state.tracks[midi_id]
            .clips
            .iter()
            .cloned()
            .collect();
        assert!(!clips.is_empty(), "seeded ctx should have clips");
        let clip_id = clips[0];

        let result = clip_api::get_clip(&ctx, midi_id, clip_id, |c| c.id);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), clip_id);
    }

    #[test]
    fn get_clip_missing_track_returns_err() {
        let ctx = make_ctx();
        let bogus_track = TrackId::from(99999);
        let bogus_clip = ClipId::from(99999);
        let result = clip_api::get_clip(&ctx, bogus_track, bogus_clip, |_| ());
        assert!(result.is_err());
    }

    #[test]
    fn get_clip_missing_clip_returns_err() {
        let (ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let bogus_clip = ClipId::from(99999);
        let result = clip_api::get_clip(&ctx, midi_id, bogus_clip, |_| ());
        assert!(result.is_err());
    }

    #[test]
    fn add_clip_happy_path() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let before = ctx.app_state.tracks[midi_id].clips.len();
        add_midi_clip(&mut ctx, midi_id, 3840); // start at beat 4
        let after = ctx.app_state.tracks[midi_id].clips.len();
        assert_eq!(after, before + 1);
    }

    #[test]
    fn new_midi_patterns_use_creation_ordinals_for_names() {
        let (mut ctx, _audio_id, midi_id, first_pattern_id) = make_seeded_ctx();

        let second_clip = add_midi_clip(&mut ctx, midi_id, 3840);
        let second_pattern_id = match second_clip.source {
            Some(DawSource::Midi(pattern_id)) => pattern_id,
            _ => panic!("new MIDI clip should reference a pattern"),
        };

        assert_eq!(
            ctx.app_state.pattern_pool[first_pattern_id].name,
            "Pattern 1"
        );
        assert_eq!(
            ctx.app_state.pattern_pool[second_pattern_id].name,
            "Pattern 2"
        );
        assert_eq!(second_clip.name, "Pattern 2");
    }

    #[test]
    fn add_clip_invalid_track_returns_err() {
        let mut ctx = make_ctx();
        let bogus_id = TrackId::from(99999);
        let result = clip_api::add_clip(&mut ctx, None, ClipSourceType::Midi, bogus_id, 0);
        assert!(result.is_err());
    }

    #[test]
    fn add_clip_wrong_type_for_audio_track_returns_err() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        // Adding MIDI clip to an Audio track should fail due to type mismatch
        let result = clip_api::add_clip(&mut ctx, None, ClipSourceType::Midi, audio_id, 0);
        assert!(result.is_err(), "MIDI clip on Audio track should fail");
    }

    #[test]
    fn delete_clip_happy_path() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip_id = ctx.app_state.tracks[midi_id].clips[0];
        let before = ctx.app_state.tracks[midi_id].clips.len();

        let result = clip_api::delete_clip(&mut ctx, midi_id, clip_id);
        assert!(result.is_ok());
        let after = ctx.app_state.tracks[midi_id].clips.len();
        assert_eq!(after, before - 1);
    }

    #[test]
    fn delete_clip_missing_clip_returns_err() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let bogus_clip = ClipId::from(99999);
        let result = clip_api::delete_clip(&mut ctx, midi_id, bogus_clip);
        assert!(result.is_err());
    }

    #[test]
    fn move_clip_same_track_changes_start_time() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip_id = ctx.app_state.tracks[midi_id].clips[0];
        let result = clip_api::move_clip(&mut ctx, midi_id, midi_id, clip_id, 9600);
        assert!(result.is_ok(), "{:?}", result.err());
        let new_start = result.unwrap().time.start_time_raw();
        assert_eq!(new_start, 9600);
    }

    #[test]
    fn move_audio_clip_to_midi_track_returns_err_without_mutating() {
        let (mut ctx, audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip = add_audio_clip(&mut ctx, audio_id, 24_000);

        let result = clip_api::move_clip(&mut ctx, audio_id, midi_id, clip.id, 48_000);

        let error = result.expect_err("audio-to-MIDI move must fail");
        assert!(
            error
                .to_string()
                .contains("Cannot move audio clip to MIDI track")
        );
        assert!(ctx.app_state.tracks[audio_id].clips.contains(&clip.id));
        assert!(!ctx.app_state.tracks[midi_id].clips.contains(&clip.id));
        assert_eq!(
            ctx.app_state.clips_pool[clip.id].time.start_time_raw(),
            24_000
        );
    }

    #[test]
    fn batch_move_audio_clip_to_midi_track_is_atomic_error() {
        let (mut ctx, audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip = add_audio_clip(&mut ctx, audio_id, 24_000);

        let result = clip_api::batch_move_clips(&mut ctx, audio_id, midi_id, vec![clip.id], 24_000);

        let error = result.expect_err("audio-to-MIDI batch move must fail");
        assert!(
            error
                .to_string()
                .contains("Cannot move audio clip to MIDI track")
        );
        assert!(ctx.app_state.tracks[audio_id].clips.contains(&clip.id));
        assert!(!ctx.app_state.tracks[midi_id].clips.contains(&clip.id));
        assert_eq!(
            ctx.app_state.clips_pool[clip.id].time.start_time_raw(),
            24_000
        );
    }

    #[test]
    fn move_clip_missing_source_track_returns_err() {
        let mut ctx = make_ctx();
        let bogus_src = TrackId::from(99998);
        let bogus_tgt = TrackId::from(99999);
        let bogus_clip = ClipId::from(99999);
        let result = clip_api::move_clip(&mut ctx, bogus_src, bogus_tgt, bogus_clip, 0);
        assert!(result.is_err());
    }

    #[test]
    fn move_clip_missing_clip_returns_err() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let bogus_clip = ClipId::from(99999);
        let result = clip_api::move_clip(&mut ctx, midi_id, midi_id, bogus_clip, 100);
        assert!(result.is_err());
    }

    #[test]
    fn resize_clip_right_edge_extends_length() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip_id = ctx.app_state.tracks[midi_id].clips[0];
        let clip = ctx.app_state.clips_pool[clip_id].clone();
        let original_start = clip.time.start_time_raw();
        let original_length = clip.time.loop_length_raw();

        // Extend right edge by doubling
        let new_end = original_start + original_length * 2;
        let result = clip_api::resize_clip(
            &mut ctx,
            midi_id,
            clip.id,
            ResizeEdge::Right,
            new_end,
            false,
        );
        assert!(result.is_ok(), "{:?}", result.err());
        let new_clip = result.unwrap();
        assert_eq!(
            new_clip.time.start_time_raw(),
            original_start,
            "Start should not change"
        );
        assert!(
            new_clip.time.loop_length_raw() > original_length,
            "Length should increase"
        );
    }

    #[test]
    fn resize_clip_missing_track_returns_err() {
        let mut ctx = make_ctx();
        let bogus_track = TrackId::from(99999);
        let bogus_clip = ClipId::from(99999);
        let result = clip_api::resize_clip(
            &mut ctx,
            bogus_track,
            bogus_clip,
            ResizeEdge::Right,
            1000,
            false,
        );
        assert!(result.is_err());
    }

    #[test]
    fn slice_clip_at_midpoint() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip_id = ctx.app_state.tracks[midi_id].clips[0];
        let clip = ctx.app_state.clips_pool[clip_id].clone();
        let start = clip.time.start_time_raw();
        let len = clip.time.loop_length_raw();
        let midpoint = start + len / 2;

        let result = clip_api::slice_clip(&mut ctx, midi_id, clip.id, midpoint);
        assert!(result.is_ok(), "{:?}", result.err());
        let (left, right) = result.unwrap();
        assert!(left.time.loop_length_raw() > 0);
        assert!(right.time.loop_length_raw() > 0);
        assert_eq!(
            left.time.start_time_raw() + left.time.loop_length_raw(),
            midpoint
        );
        assert_eq!(right.time.start_time_raw(), midpoint);
    }

    #[test]
    fn slice_clip_outside_boundaries_returns_err() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip_id = ctx.app_state.tracks[midi_id].clips[0];
        let clip = ctx.app_state.clips_pool[clip_id].clone();
        // Cut point before clip start
        let result = clip_api::slice_clip(&mut ctx, midi_id, clip.id, 0);
        assert!(result.is_err(), "Cut outside bounds should Err");
    }

    #[test]
    fn slice_clip_missing_clip_returns_err() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let bogus_clip = ClipId::from(99999);
        let result = clip_api::slice_clip(&mut ctx, midi_id, bogus_clip, 500);
        assert!(result.is_err());
    }

    #[test]
    fn batch_delete_clips_all_valid() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        // Add a second clip
        add_midi_clip(&mut ctx, midi_id, 9600);
        let clip_ids: Vec<ClipId> = ctx.app_state.tracks[midi_id]
            .clips
            .iter()
            .copied()
            .collect();
        assert!(clip_ids.len() >= 2);

        let result = clip_api::batch_delete_clips(&mut ctx, midi_id, clip_ids);
        assert!(result.is_ok());
        assert!(ctx.app_state.tracks[midi_id].clips.is_empty());
    }

    #[test]
    fn batch_delete_clips_partial_invalid_ids_silently_skipped() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let valid_id = ctx.app_state.tracks[midi_id].clips[0];
        let bogus_id = ClipId::from(99999);

        // Mix of valid + invalid
        let result = clip_api::batch_delete_clips(&mut ctx, midi_id, vec![valid_id, bogus_id]);
        assert!(
            result.is_ok(),
            "Should succeed even with invalid IDs mixed in"
        );
    }

    #[test]
    fn batch_delete_clips_empty_list_is_noop() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let before = ctx.app_state.tracks[midi_id].clips.len();
        let result = clip_api::batch_delete_clips(&mut ctx, midi_id, vec![]);
        assert!(result.is_ok());
        assert_eq!(ctx.app_state.tracks[midi_id].clips.len(), before);
    }

    #[test]
    fn batch_move_clips_with_positive_delta() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip_id = ctx.app_state.tracks[midi_id].clips[0];
        let clip = ctx.app_state.clips_pool[clip_id].clone();
        let old_start = clip.time.start_time_raw();

        let result = clip_api::batch_move_clips(&mut ctx, midi_id, midi_id, vec![clip.id], 960);
        assert!(result.is_ok(), "{:?}", result.err());
        let moved = result.unwrap();
        assert!(!moved.is_empty());
        assert_eq!(moved[0].time.start_time_raw(), old_start + 960);
    }

    #[test]
    fn batch_move_clips_empty_list_returns_empty() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let result = clip_api::batch_move_clips(&mut ctx, midi_id, midi_id, vec![], 100);
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn batch_resize_clips_right_edge_extends() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip_id = ctx.app_state.tracks[midi_id].clips[0];
        let clip = ctx.app_state.clips_pool[clip_id].clone();
        let original_length = clip.time.loop_length_raw();

        // Stretch mode only stretches audio: a MIDI clip still resizes as usual.
        let result = clip_api::batch_resize_clips(
            &mut ctx,
            midi_id,
            vec![clip.id],
            ResizeEdge::Right,
            960,
            true,
        );
        assert!(result.is_ok(), "{:?}", result.err());
        let resized = result.unwrap();
        assert!(!resized.is_empty());
        assert!(resized[0].time.loop_length_raw() > original_length);
    }

    #[test]
    fn batch_duplicate_clip_groups_is_atomic_and_does_not_touch_clipboard() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let second = add_midi_clip(&mut ctx, midi_id, 4_800);
        let first_id = ctx.app_state.tracks[midi_id].clips[0];
        let source_ids = vec![first_id, second.id];
        let clip_count_before = ctx.app_state.tracks[midi_id].clips.len();
        let history_count_before = ctx.history.undo_stack.len();

        assert!(matches!(ctx.app_state.clipboard, ClipboardContent::Empty));

        let duplicated = clip_api::batch_duplicate_clip_groups(
            &mut ctx,
            midi_id,
            source_ids,
            vec![9_600, 19_200],
        )
        .expect("batch duplicate should succeed");

        let starts = duplicated
            .iter()
            .map(|clip| clip.time.start_time_raw())
            .collect::<Vec<_>>();
        assert_eq!(starts, vec![9_600, 14_400, 19_200, 24_000]);
        assert_eq!(
            ctx.app_state.tracks[midi_id].clips.len(),
            clip_count_before + 4
        );
        assert!(matches!(ctx.app_state.clipboard, ClipboardContent::Empty));
        assert_eq!(ctx.history.undo_stack.len(), history_count_before + 1);
        assert_eq!(ctx.history.undo_label(), Some("Duplicate Clips"));

        undo(&mut ctx).expect("one undo should remove the complete draw batch");
        assert_eq!(ctx.app_state.tracks[midi_id].clips.len(), clip_count_before);
    }

    #[test]
    fn batch_duplicate_audio_clip_groups_uses_tick_positions() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        let source = add_audio_clip(&mut ctx, audio_id, 24_000);

        let duplicated = clip_api::batch_duplicate_clip_groups(
            &mut ctx,
            audio_id,
            vec![source.id],
            vec![72_000, 120_000],
        )
        .expect("audio batch duplicate should succeed");

        assert_eq!(
            duplicated
                .iter()
                .map(|clip| clip.time.start_time_raw())
                .collect::<Vec<_>>(),
            vec![72_000, 120_000]
        );
        assert!(duplicated.iter().all(|clip| clip.time.is_samples()));
        assert!(matches!(ctx.app_state.clipboard, ClipboardContent::Empty));
    }

    #[test]
    fn audio_clip_start_tick_tracks_tempo_without_stretching_content() {
        let time = ClipTimeUnit::Audio {
            start_tick: 960,
            loop_length: 48_000,
            offset_start: 240,
        };

        assert_eq!(time.start_time_raw(), 960);
        assert_eq!(time.start_time_samples(120.0, 48_000), 24_000);
        assert_eq!(time.start_time_samples(60.0, 48_000), 48_000);
        assert_eq!(time.loop_length_samples(60.0, 48_000), 48_000);
        assert_eq!(time.offset_start_samples(60.0, 48_000), 240);
    }

    #[test]
    fn audio_clip_tick_placement_roundtrips_through_project_encoding() {
        let time = ClipTimeUnit::Audio {
            start_tick: 1_920,
            loop_length: 48_000,
            offset_start: 240,
        };

        let encoded = rmp_serde::to_vec(&time).expect("audio clip time should serialize");
        let decoded: ClipTimeUnit =
            rmp_serde::from_slice(&encoded).expect("audio clip time should deserialize");

        assert_eq!(decoded, time);
    }

    #[test]
    fn slice_audio_clip_converts_tick_delta_to_sample_dimensions() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        ctx.app_state.unrecorded().transport.bpm = 120.0;
        ctx.app_state.unrecorded().audio_config.sample_rate = 48_000;
        let clip = add_audio_clip(&mut ctx, audio_id, 960);

        let (left, right) = clip_api::slice_clip(&mut ctx, audio_id, clip.id, 1_920)
            .expect("audio clip should split at a timeline tick");

        assert_eq!(left.time.start_time_raw(), 960);
        assert_eq!(left.time.loop_length_raw(), 24_000);
        assert_eq!(right.time.start_time_raw(), 1_920);
        assert_eq!(right.time.loop_length_raw(), 24_000);
        assert_eq!(right.time.offset_start_raw(), 24_000);
    }

    #[test]
    fn resize_audio_clip_keeps_tick_anchor_and_changes_sample_length() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        ctx.app_state.unrecorded().transport.bpm = 120.0;
        ctx.app_state.unrecorded().audio_config.sample_rate = 48_000;
        let clip = add_audio_clip(&mut ctx, audio_id, 960);

        let resized = clip_api::batch_resize_clips(
            &mut ctx,
            audio_id,
            vec![clip.id],
            ResizeEdge::Right,
            960,
            false,
        )
        .expect("audio clip should resize by a tick delta");

        assert_eq!(resized[0].time.start_time_raw(), 960);
        assert_eq!(resized[0].time.loop_length_raw(), 72_000);
    }

    #[test]
    fn legacy_audio_sample_placement_migrates_to_ticks() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        let app = ctx.app_state.unrecorded();
        app.transport.bpm = 120.0;
        app.audio_config.sample_rate = 48_000;
        let clip_id = app.clips_pool.insert_with_key(|id| Clip {
            name: "legacy audio".to_string(),
            id,
            source: Some(DawSource::Audio(AudioSourceId::from(9999))),
            time: ClipTimeUnit::Samples {
                start_time: 24_000,
                loop_length: 48_000,
                offset_start: 120,
            },
            envelope: None,
            modulation: None,
        });
        app.tracks[audio_id].clips.push(clip_id);

        assert_eq!(app.migrate_legacy_audio_clip_placement(), 1);
        assert_eq!(
            app.clips_pool[clip_id].time,
            ClipTimeUnit::Audio {
                start_tick: 960,
                loop_length: 48_000,
                offset_start: 120,
            }
        );
    }

    #[test]
    fn batch_duplicate_clip_groups_rejects_invalid_source_without_mutating() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let valid_id = ctx.app_state.tracks[midi_id].clips[0];
        let invalid_id = ClipId::from(999_999);
        let clip_count_before = ctx.app_state.tracks[midi_id].clips.len();
        let pool_count_before = ctx.app_state.clips_pool.len();
        let history_count_before = ctx.history.undo_stack.len();

        let result = clip_api::batch_duplicate_clip_groups(
            &mut ctx,
            midi_id,
            vec![valid_id, invalid_id],
            vec![9_600],
        );

        assert!(result.is_err());
        assert_eq!(ctx.app_state.tracks[midi_id].clips.len(), clip_count_before);
        assert_eq!(ctx.app_state.clips_pool.len(), pool_count_before);
        assert_eq!(ctx.history.undo_stack.len(), history_count_before);
    }

    fn tick_span(ctx: &DawContext, track_id: TrackId, clip_id: ClipId) -> (u32, u32) {
        match ctx
            .app_state
            .get_clip(&track_id, &clip_id)
            .map(|clip| clip.time)
        {
            Some(ClipTimeUnit::Ticks {
                start_time,
                loop_length,
                ..
            }) => (start_time, start_time + loop_length),
            other => panic!("expected a tick clip, got {other:?}"),
        }
    }

    #[test]
    fn quantize_clips_snaps_both_edges_in_one_undo_step() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let first = add_midi_clip(&mut ctx, midi_id, 5_000).id;
        let second = add_midi_clip(&mut ctx, midi_id, 9_700).id;
        clip_api::resize_clip(&mut ctx, midi_id, second, ResizeEdge::Right, 9_900, false)
            .expect("resize");
        let history = ctx.history.undo_stack.len();

        let changed = clip_api::retime_clips(
            &mut ctx,
            midi_id,
            &[first, second],
            clip_api::ClipRetiming::Quantize { step_ticks: 960 },
        )
        .expect("quantize");

        assert_eq!(changed.len(), 2);
        assert_eq!(tick_span(&ctx, midi_id, first), (4_800, 8_640));
        // A clip shorter than a step keeps one step.
        assert_eq!(tick_span(&ctx, midi_id, second), (9_600, 10_560));
        assert_eq!(ctx.history.undo_stack.len(), history + 1);

        undo(&mut ctx).expect("undo");
        assert_eq!(tick_span(&ctx, midi_id, first), (5_000, 8_840));
        assert_eq!(tick_span(&ctx, midi_id, second), (9_700, 9_900));
    }

    #[test]
    fn quantize_clip_starts_keeps_lengths() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip = add_midi_clip(&mut ctx, midi_id, 5_000).id;

        clip_api::retime_clips(
            &mut ctx,
            midi_id,
            &[clip],
            clip_api::ClipRetiming::QuantizeStart { step_ticks: 960 },
        )
        .expect("quantize starts");

        assert_eq!(tick_span(&ctx, midi_id, clip), (4_800, 8_640));
    }

    #[test]
    fn legato_clips_end_at_the_next_selected_clip() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let first = add_midi_clip(&mut ctx, midi_id, 10_000).id;
        let second = add_midi_clip(&mut ctx, midi_id, 20_000).id;
        let third = add_midi_clip(&mut ctx, midi_id, 22_000).id;

        clip_api::retime_clips(
            &mut ctx,
            midi_id,
            &[first, second, third],
            clip_api::ClipRetiming::Legato,
        )
        .expect("legato");

        assert_eq!(tick_span(&ctx, midi_id, first), (10_000, 20_000));
        assert_eq!(tick_span(&ctx, midi_id, second), (20_000, 22_000));
        assert_eq!(tick_span(&ctx, midi_id, third), (22_000, 25_840));
    }

    #[test]
    fn retime_clips_without_changes_adds_no_history() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip = add_midi_clip(&mut ctx, midi_id, 3_840).id;
        let history = ctx.history.undo_stack.len();

        let changed = clip_api::retime_clips(
            &mut ctx,
            midi_id,
            &[clip],
            clip_api::ClipRetiming::Quantize { step_ticks: 960 },
        )
        .expect("quantize");

        assert!(changed.is_empty());
        assert_eq!(ctx.history.undo_stack.len(), history);
    }

    #[test]
    fn quantize_clips_trims_audio_clips_on_the_tick_grid() {
        let (mut ctx, audio_id, _midi_id, _pat_id) = make_seeded_ctx();
        let clip = add_audio_clip(&mut ctx, audio_id, 1_000).id;

        clip_api::retime_clips(
            &mut ctx,
            audio_id,
            &[clip],
            clip_api::ClipRetiming::QuantizeStart { step_ticks: 960 },
        )
        .expect("quantize audio start");

        match ctx
            .app_state
            .get_clip(&audio_id, &clip)
            .map(|clip| clip.time)
        {
            Some(ClipTimeUnit::Audio {
                start_tick,
                loop_length,
                ..
            }) => {
                assert_eq!(start_tick, 960);
                assert_eq!(loop_length, 48_000);
            }
            other => panic!("expected an audio clip, got {other:?}"),
        }
    }
}
