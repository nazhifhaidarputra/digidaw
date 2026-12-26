//! Tests for `api::clipboard_api`

#[cfg(test)]
mod tests {
    use crate::clip_api;
    use crate::clipboard_api;
    use crate::track_api;
    use crate::undo;

    use crate::test::helpers::{add_dc_audio_source, make_ctx, make_seeded_ctx};
    use karbeat_audio::context::DawContext;
    use karbeat_core::core::project::{ClipLaneError, ClipboardContent};
    use karbeat_core::core::project::{
        DawSource,
        clip::{ClipSourceType, ClipTimeUnit},
    };
    use karbeat_core::shared::id::{ClipId, PatternId, TrackId};

    #[test]
    fn get_clipboard_contents_initial_empty() {
        let ctx = make_ctx();
        let is_empty =
            clipboard_api::get_clipboard_contents(&ctx, |cb| matches!(cb, ClipboardContent::Empty));
        assert!(is_empty, "Fresh state clipboard should be Empty");
    }

    #[test]
    fn copy_pattern_notes_happy_path() {
        let (mut ctx, _audio_id, _midi_id, pattern_id) = make_seeded_ctx();
        let note_ids: Vec<_> = ctx.app_state.pattern_pool[pattern_id]
            .notes
            .iter()
            .map(|n| n.id)
            .collect();
        assert!(!note_ids.is_empty());

        let result = clipboard_api::copy_pattern_notes(&mut ctx, pattern_id, note_ids, |cb| {
            matches!(cb, ClipboardContent::Notes(_))
        });
        assert!(result.is_ok());
        assert!(result.unwrap(), "Clipboard should contain notes after copy");
    }

    #[test]
    fn copy_pattern_notes_missing_pattern_returns_err() {
        let mut ctx = make_ctx();
        let bogus_id = PatternId::from(99999);
        let result = clipboard_api::copy_pattern_notes(&mut ctx, bogus_id, vec![], |_cb| ());
        assert!(result.is_err());
    }

    #[test]
    fn paste_notes_empty_clipboard_returns_empty() {
        let (mut ctx, _audio_id, _midi_id, pattern_id) = make_seeded_ctx();
        // Clipboard is still empty (never copied)
        let result = clipboard_api::paste_notes(&mut ctx, pattern_id, 0, None, |n| n.id);
        assert!(result.is_ok());
        assert!(
            result.unwrap().is_empty(),
            "Paste with empty clipboard should return empty"
        );
    }

    #[test]
    fn paste_notes_with_copied_content() {
        let (mut ctx, _audio_id, _midi_id, pattern_id) = make_seeded_ctx();
        let note_ids: Vec<_> = ctx.app_state.pattern_pool[pattern_id]
            .notes
            .iter()
            .map(|n| n.id)
            .collect();

        // Copy notes
        clipboard_api::copy_pattern_notes(&mut ctx, pattern_id, note_ids, |_| ()).unwrap();

        // Paste at tick 2000
        let result = clipboard_api::paste_notes(&mut ctx, pattern_id, 2000, None, |n| n.id);
        assert!(result.is_ok(), "{:?}", result.err());
        assert!(
            !result.unwrap().is_empty(),
            "Paste should return pasted notes"
        );
    }

    #[test]
    fn paste_notes_with_target_key_override() {
        let (mut ctx, _audio_id, _midi_id, pattern_id) = make_seeded_ctx();
        let note_ids: Vec<_> = ctx.app_state.pattern_pool[pattern_id]
            .notes
            .iter()
            .map(|n| n.id)
            .collect();

        clipboard_api::copy_pattern_notes(&mut ctx, pattern_id, note_ids, |_| ()).unwrap();

        // Anchor the earliest copied note at key 48 while preserving pitch intervals.
        let result = clipboard_api::paste_notes(&mut ctx, pattern_id, 5000, Some(48), |n| n.key);
        assert!(result.is_ok());
        let keys = result.unwrap();
        assert_eq!(keys, vec![48, 52, 55]);
    }

    #[test]
    fn cut_notes_empty_list_is_noop() {
        let (mut ctx, _audio_id, _midi_id, pattern_id) = make_seeded_ctx();
        let before = ctx.app_state.pattern_pool[pattern_id].notes.len();
        let result = clipboard_api::cut_notes(&mut ctx, pattern_id, vec![]);
        assert!(result.is_ok());
        let after = ctx.app_state.pattern_pool[pattern_id].notes.len();
        assert_eq!(before, after, "Empty cut should not remove notes");
    }

    #[test]
    fn cut_notes_removes_notes_and_sets_clipboard() {
        let (mut ctx, _audio_id, _midi_id, pattern_id) = make_seeded_ctx();
        let note_ids: Vec<_> = ctx.app_state.pattern_pool[pattern_id]
            .notes
            .iter()
            .map(|n| n.id)
            .collect();
        let count = note_ids.len();

        let result = clipboard_api::cut_notes(&mut ctx, pattern_id, note_ids);
        assert!(result.is_ok());
        assert!(
            ctx.app_state.pattern_pool[pattern_id].notes.is_empty(),
            "All notes should have been cut"
        );
        let has_notes = clipboard_api::get_clipboard_contents(&ctx, |cb| {
            matches!(cb, ClipboardContent::Notes(_))
        });
        assert!(has_notes, "Clipboard should contain notes after cut");
    }

    #[test]
    fn copy_clips_empty_ids_leaves_clipboard_empty() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        clipboard_api::copy_clips(&mut ctx, &[(midi_id, vec![])]);
        let is_empty =
            clipboard_api::get_clipboard_contents(&ctx, |cb| matches!(cb, ClipboardContent::Empty));
        assert!(is_empty, "Copying empty slice should leave clipboard empty");
    }

    #[test]
    fn copy_clips_happy_path() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip_ids: Vec<_> = ctx.app_state.tracks[midi_id]
            .clips
            .iter()
            .copied()
            .collect();
        clipboard_api::copy_clips(&mut ctx, &[(midi_id, clip_ids.clone())]);
        let has_clips = clipboard_api::get_clipboard_contents(&ctx, |cb| {
            matches!(cb, ClipboardContent::Clips(_))
        });
        assert!(has_clips, "Clipboard should contain clips after copy");
    }

    #[test]
    fn cut_clips_empty_ids_is_noop() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let before = ctx.app_state.tracks[midi_id].clips.len();
        clipboard_api::cut_clips(&mut ctx, &[(midi_id, vec![])]);
        let after = ctx.app_state.tracks[midi_id].clips.len();
        assert_eq!(before, after);
    }

    #[test]
    fn cut_clips_removes_from_track() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let clip_ids: Vec<_> = ctx.app_state.tracks[midi_id]
            .clips
            .iter()
            .copied()
            .collect();
        let count = clip_ids.len();
        clipboard_api::cut_clips(&mut ctx, &[(midi_id, clip_ids)]);
        assert!(
            ctx.app_state.tracks[midi_id].clips.is_empty(),
            "All clips should be cut"
        );
    }

    #[test]
    fn paste_clips_empty_clipboard_returns_err() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        // Clipboard is empty
        let paste_pos = ClipTimeUnit::Ticks {
            start_time: 0,
            loop_length: 0,
            offset_start: 0,
        };
        let result = clipboard_api::paste_clips(&mut ctx, midi_id, &paste_pos);
        // paste_clip_lanes returns Err when clipboard doesn't contain clips
        assert!(result.is_err(), "Paste with empty clipboard should Err");
    }

    #[test]
    fn paste_clips_happy_path() {
        let (mut ctx, _audio_id, midi_id, _pat_id) = make_seeded_ctx();
        // Copy first
        let clip_ids: Vec<_> = ctx.app_state.tracks[midi_id]
            .clips
            .iter()
            .copied()
            .collect();
        clipboard_api::copy_clips(&mut ctx, &[(midi_id, clip_ids.clone())]);

        let paste_pos = ClipTimeUnit::Ticks {
            start_time: 9600,
            loop_length: 0,
            offset_start: 0,
        };
        let result = clipboard_api::paste_clips(&mut ctx, midi_id, &paste_pos);
        assert!(result.is_ok(), "{:?}", result.err());
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn paste_audio_clips_on_midi_track_is_rejected() {
        let (mut ctx, audio_id, midi_id, _pat_id) = make_seeded_ctx();
        let source_id = add_dc_audio_source(&mut ctx);
        clip_api::add_clip(
            &mut ctx,
            Some(source_id.to_u64()),
            ClipSourceType::Audio,
            audio_id,
            0,
        )
        .expect("audio clip should be created");
        let audio_clip_ids: Vec<_> = ctx.app_state.tracks[audio_id]
            .clips
            .iter()
            .copied()
            .collect();
        clipboard_api::copy_clips(&mut ctx, &[(audio_id, audio_clip_ids)]);

        let paste_pos = ClipTimeUnit::Ticks {
            start_time: 9600,
            loop_length: 0,
            offset_start: 0,
        };
        let result = clipboard_api::paste_clips(&mut ctx, midi_id, &paste_pos);
        assert!(
            result.is_err(),
            "audio clips must not be pasted onto a MIDI track"
        );
        assert!(
            ctx.app_state.tracks[midi_id]
                .clips
                .iter()
                .all(|clip_id| !matches!(
                    ctx.app_state.clips_pool[*clip_id].source,
                    Some(DawSource::Audio(id))
                        if id == source_id
                )),
            "rejected paste must not leave audio clips on the MIDI track"
        );

        let audio_paste_pos = ClipTimeUnit::Audio {
            start_tick: 9600,
            loop_length: 0,
            offset_start: 0,
        };
        let result = clipboard_api::paste_clips(&mut ctx, audio_id, &audio_paste_pos);
        assert!(
            result.is_ok(),
            "audio clips should paste onto an audio track: {:?}",
            result.err()
        );
    }

    /// A project with an audio clip at tick 0 and one at 960 on its own track, next to the MIDI
    /// clip at tick 0. Returns the selection of the MIDI clip and the later audio clip.
    fn two_lanes() -> (DawContext, TrackId, TrackId, Vec<(TrackId, Vec<ClipId>)>) {
        let (mut ctx, audio, midi, _) = make_seeded_ctx();
        let source = Some(add_dc_audio_source(&mut ctx).to_u64());
        for start in [0, 960] {
            clip_api::add_clip(&mut ctx, source, ClipSourceType::Audio, audio, start).unwrap();
        }
        let lanes = vec![
            (audio, vec![ctx.app_state.tracks[audio].clips[1]]),
            (midi, ctx.app_state.tracks[midi].clips.clone()),
        ];
        (ctx, audio, midi, lanes)
    }

    fn starts(ctx: &DawContext, track: TrackId) -> Vec<u64> {
        ctx.app_state.tracks[track]
            .clips
            .iter()
            .map(|id| ctx.app_state.clips_pool[*id].time.start_time_raw())
            .collect()
    }

    fn at(start_time: u32) -> ClipTimeUnit {
        ClipTimeUnit::Ticks {
            start_time,
            loop_length: 0,
            offset_start: 0,
        }
    }

    #[test]
    fn clips_of_several_tracks_paste_back_onto_their_own_tracks() {
        let (mut ctx, audio, midi, lanes) = two_lanes();
        clipboard_api::copy_clips(&mut ctx, &lanes);
        let steps = ctx.history.undo_stack.len();

        // Either source track can be the target; the clips keep their tracks and spacing.
        let pasted = clipboard_api::paste_clips(&mut ctx, midi, &at(9_600)).unwrap();
        assert_eq!(
            pasted.iter().map(|lane| lane.track_id).collect::<Vec<_>>(),
            [audio, midi]
        );
        assert_eq!(starts(&ctx, audio), [0, 960, 10_560]);
        assert_eq!(starts(&ctx, midi), [0, 9_600]);
        assert_eq!(ctx.history.undo_stack.len(), steps + 1);
        undo(&mut ctx).unwrap();
        assert_eq!(starts(&ctx, audio), [0, 960]);
    }

    #[test]
    fn clips_of_several_tracks_do_not_paste_elsewhere() {
        let (mut ctx, audio, midi, lanes) = two_lanes();
        let other = track_api::add_new_audio_track(&mut ctx).id;
        clipboard_api::copy_clips(&mut ctx, &lanes);

        let error = clipboard_api::paste_clips(&mut ctx, other, &at(9_600)).unwrap_err();
        assert!(error.is::<ClipLaneError>(), "{error}");

        // A source track that is gone cannot take its clips back.
        track_api::delete_track(&mut ctx, audio).unwrap();
        let error = clipboard_api::paste_clips(&mut ctx, midi, &at(9_600)).unwrap_err();
        assert!(error.is::<ClipLaneError>(), "{error}");
        assert_eq!(starts(&ctx, midi), [0]);
    }

    #[test]
    fn clips_of_one_track_still_paste_onto_another() {
        let (mut ctx, _, _, lanes) = two_lanes();
        let other = track_api::add_new_audio_track(&mut ctx).id;
        clipboard_api::copy_clips(&mut ctx, &lanes[..1]);
        clipboard_api::paste_clips(&mut ctx, other, &at(480)).unwrap();
        assert_eq!(starts(&ctx, other), [480]);
    }

    #[test]
    fn cutting_several_tracks_is_one_step() {
        let (mut ctx, audio, midi, lanes) = two_lanes();
        let steps = ctx.history.undo_stack.len();
        clipboard_api::cut_clips(&mut ctx, &lanes);
        assert_eq!(starts(&ctx, audio), [0]);
        assert!(starts(&ctx, midi).is_empty());
        assert_eq!(ctx.history.undo_stack.len(), steps + 1);
        clipboard_api::paste_clips(&mut ctx, audio, &at(0)).unwrap();
        assert_eq!(starts(&ctx, audio), [0, 960]);
        assert_eq!(starts(&ctx, midi), [0]);
    }

    #[test]
    fn duplicates_stay_on_their_tracks_and_keep_the_spacing() {
        let (mut ctx, audio, midi, lanes) = two_lanes();
        clip_api::duplicate_clip_lanes(&mut ctx, &lanes, 3_840).unwrap();
        assert_eq!(starts(&ctx, audio), [0, 960, 4_800]);
        assert_eq!(starts(&ctx, midi), [0, 3_840]);

        // Clips listed under another track than theirs fail without a trace.
        let swapped = [lanes[0].clone(), (audio, lanes[1].1.clone())];
        let error = clip_api::duplicate_clip_lanes(&mut ctx, &swapped, 3_840).unwrap_err();
        assert!(error.is::<ClipLaneError>(), "{error}");
        assert_eq!(starts(&ctx, audio), [0, 960, 4_800]);
    }
}
