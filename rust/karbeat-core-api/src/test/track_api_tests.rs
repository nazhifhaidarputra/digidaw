//! Tests for `api::track_api`

#[cfg(test)]
mod tests {
    use crate::test::helpers::{karbeatzer_v2_registry_id, make_ctx};
    use crate::track_api;
    use karbeat_core::shared::id::TrackId;

    #[test]
    fn get_track_returns_none_for_missing_id() {
        let ctx = make_ctx();
        let bogus_id = TrackId::from(99999);
        let result = track_api::get_track(&ctx, bogus_id, |t| t.name.clone());
        assert!(result.is_none(), "Should return None for unknown TrackId");
    }

    #[test]
    fn get_track_maps_correctly() {
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx);
        let name = track_api::get_track(&ctx, track.id, |t| t.name.clone());
        assert!(name.is_some());
        assert_eq!(name.unwrap(), track.name);
    }

    #[test]
    fn add_new_audio_track_increments_count() {
        let mut ctx = make_ctx();
        assert_eq!(ctx.app_state.tracks.len(), 0);
        track_api::add_new_audio_track(&mut ctx);
        assert_eq!(ctx.app_state.tracks.len(), 1);
        track_api::add_new_audio_track(&mut ctx);
        assert_eq!(ctx.app_state.tracks.len(), 2);
    }

    #[test]
    fn add_new_audio_track_uses_user_friendly_default_name() {
        let mut ctx = make_ctx();

        let track = track_api::add_new_audio_track(&mut ctx);

        assert_eq!(track.name, "Audio track");
    }

    #[test]
    fn add_midi_track_with_generator_id_happy_path() {
        let mut ctx = make_ctx();
        let result =
            track_api::add_midi_track_with_generator_id(&mut ctx, karbeatzer_v2_registry_id());
        assert!(result.is_ok(), "Should add MIDI track: {:?}", result.err());
        let track = result.unwrap();
        assert!(
            track.generator.is_some(),
            "MIDI track must have a generator"
        );
    }

    #[test]
    fn add_midi_track_with_invalid_registry_id_returns_err() {
        let mut ctx = make_ctx();
        let result = track_api::add_midi_track_with_generator_id(&mut ctx, 0xDEADBEEF);
        assert!(result.is_err(), "Should error on unknown registry ID");
    }

    #[test]
    fn change_track_name_happy_path() {
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx);
        let result = track_api::change_track_name(&mut ctx, track.id, "My Track");
        assert!(result.is_ok());
        let name = track_api::get_track(&ctx, track.id, |t| t.name.clone()).unwrap();
        assert_eq!(name, "My Track");
    }

    #[test]
    fn change_track_name_exactly_20_chars_ok() {
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx);
        let twenty = "12345678901234567890"; // exactly 20
        assert_eq!(twenty.len(), 20);
        let result = track_api::change_track_name(&mut ctx, track.id, twenty);
        assert!(result.is_ok(), "20-char name should be allowed");
    }

    #[test]
    fn change_track_name_too_long_returns_err() {
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx);
        let too_long = "123456789012345678901"; // 21 chars
        assert_eq!(too_long.len(), 21);
        let result = track_api::change_track_name(&mut ctx, track.id, too_long);
        assert!(result.is_err(), "21-char name should be rejected");
    }

    #[test]
    fn change_track_name_empty_ok() {
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx);
        let result = track_api::change_track_name(&mut ctx, track.id, "");
        assert!(result.is_ok(), "Empty name should be allowed");
    }

    #[test]
    fn change_track_name_missing_track_returns_err() {
        let mut ctx = make_ctx();
        let bogus_id = TrackId::from(99999);
        let result = track_api::change_track_name(&mut ctx, bogus_id, "Ghost");
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("Track not found"), "Got: {}", msg);
    }

    #[test]
    fn change_track_color_valid_hex6() {
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx);
        let result = track_api::change_track_color(&mut ctx, track.id, "#FF8A65");
        assert!(result.is_ok(), "Valid #RRGGBB should be accepted");
    }

    #[test]
    fn change_track_color_valid_hex8() {
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx);
        let result = track_api::change_track_color(&mut ctx, track.id, "#FF8A65FF");
        assert!(result.is_ok(), "Valid #RRGGBBAA should be accepted");
    }

    #[test]
    fn change_track_color_invalid_format_returns_err() {
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx);
        let result = track_api::change_track_color(&mut ctx, track.id, "notacolor");
        assert!(result.is_err(), "Invalid color string should return Err");
    }

    #[test]
    fn change_track_color_missing_track_returns_err() {
        let mut ctx = make_ctx();
        let bogus_id = TrackId::from(99999);
        let result = track_api::change_track_color(&mut ctx, bogus_id, "#FF0000");
        assert!(result.is_err());
    }

    #[test]
    fn get_tracks_returns_all() {
        let mut ctx = make_ctx();
        track_api::add_new_audio_track(&mut ctx);
        track_api::add_new_audio_track(&mut ctx);
        let names: Vec<String> = track_api::get_tracks(&ctx, |_id, t| t.name.clone());
        assert_eq!(names.len(), 2);
    }

    #[test]
    fn get_tracks_ordered_respects_index() {
        let mut ctx = make_ctx();
        track_api::add_new_audio_track(&mut ctx);
        track_api::add_new_audio_track(&mut ctx);
        track_api::add_new_audio_track(&mut ctx);
        let ordered: Vec<usize> = track_api::get_tracks_ordered(&ctx, |_id, t| t.order_idx)
            .expect("get_tracks_ordered should succeed");
        let mut sorted = ordered.clone();
        sorted.sort();
        assert_eq!(
            ordered, sorted,
            "Tracks should be in ascending order_idx order"
        );
    }

    #[test]
    fn delete_track_removes_it() {
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx);
        assert_eq!(ctx.app_state.tracks.len(), 1);
        let result = track_api::delete_track(&mut ctx, track.id);
        assert!(result.is_ok());
        assert_eq!(ctx.app_state.tracks.len(), 0);
    }

    #[test]
    fn delete_track_missing_id_returns_err() {
        let mut ctx = make_ctx();
        let bogus_id = TrackId::from(99999);
        let result = track_api::delete_track(&mut ctx, bogus_id);
        assert!(result.is_err());
    }

    #[test]
    fn update_track_order_valid() {
        let mut ctx = make_ctx();
        let t1 = track_api::add_new_audio_track(&mut ctx);
        let t2 = track_api::add_new_audio_track(&mut ctx);
        // Move t1 (currently at idx 0) to position 1
        let result = track_api::update_track_order(&mut ctx, t1.id, 1);
        assert!(result.is_ok(), "{:?}", result.err());
        // After reorder, t1 should now have order_idx 1
        let t1_new_idx = track_api::get_track(&ctx, t1.id, |t| t.order_idx).unwrap();
        let t2_new_idx = track_api::get_track(&ctx, t2.id, |t| t.order_idx).unwrap();
        assert_eq!(t1_new_idx, 1);
        assert_eq!(t2_new_idx, 0);
    }

    #[test]
    fn update_track_order_missing_track_returns_err() {
        let mut ctx = make_ctx();
        let bogus_id = TrackId::from(99999);
        let result = track_api::update_track_order(&mut ctx, bogus_id, 0);
        assert!(result.is_err());
    }

    #[test]
    fn update_track_order_out_of_bounds_clamps() {
        // The implementation clamps OOB to len-1, so it should succeed (not panic)
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx);
        let result = track_api::update_track_order(&mut ctx, track.id, 9999);
        assert!(result.is_ok(), "OOB index should clamp, not error");
    }
}

/// MIDI file import and the samplers it creates.
#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test fixtures")]
mod midi_import {
    use crate::test::helpers::{add_dc_audio_source, karbeatzer_v2_registry_id, make_ctx};
    use crate::{plugin_api, redo, track_api, undo};
    use karbeat_audio::context::DawContext;
    use karbeat_core::{
        core::{
            file_manager::midi::{MidiFile, MidiFileTrack},
            project::{
                ClipTimeUnit, DawSource, GeneratorInstanceType, Note, NoteId, TrackType,
                track::controller_lane::{
                    ControllerLane, ControllerPoint, ControllerShape, ControllerTarget,
                },
            },
        },
        shared::id::{AudioSourceId, TrackId},
    };
    use karbeat_plugins::generator::sampler::SAMPLER_ID;
    use karbeat_utils::{hash::hash_str, types::NormalizedF32};

    fn note(start_tick: u64, duration: u64, key: u8) -> Note {
        Note {
            id: NoteId::default(),
            start_tick,
            duration,
            key,
            velocity: 100,
            probability: 1.0,
            micro_offset: 0,
            mute: false,
            pan: 0.0,
            pitch: 0.0,
        }
    }

    fn pedal_lane() -> ControllerLane {
        ControllerLane::new(
            ControllerTarget::SUSTAIN,
            vec![ControllerPoint {
                tick: 0,
                value: NormalizedF32::new(1.0),
                shape: ControllerShape::Hold,
            }],
        )
    }

    fn file() -> MidiFile {
        MidiFile {
            tracks: vec![
                MidiFileTrack {
                    name: "Piano".into(),
                    channel: 0,
                    notes: vec![note(0, 960, 60), note(960, 960, 64)],
                    controller_lanes: vec![pedal_lane()],
                },
                MidiFileTrack {
                    name: "Bass".into(),
                    channel: 1,
                    // Ends past the first 4/4 bar, so its clip lasts two bars.
                    notes: vec![note(3_840, 480, 36)],
                    controller_lanes: Vec::new(),
                },
            ],
            bpm: Some(128.0),
            time_signature: Some((4, 4)),
        }
    }

    fn generator_of(ctx: &DawContext, track: TrackId) -> karbeat_core::shared::id::GeneratorId {
        ctx.app_state.tracks[track].generator.as_ref().unwrap().id
    }

    #[test]
    fn importing_adds_a_sampler_track_with_one_clip_per_midi_track() {
        let mut ctx = make_ctx();
        ctx.app_state.unrecorded().transport.time_signature = (4, 4);
        let imported = track_api::import_midi(&mut ctx, file()).unwrap();

        assert_eq!(imported.notes, 3);
        assert_eq!(imported.bpm, Some(128.0));
        let names: Vec<_> = imported.tracks.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["Piano", "Bass"]);
        for (track, (bar_count, keys)) in imported
            .tracks
            .iter()
            .zip([(1, vec![60, 64]), (2, vec![36])])
        {
            assert_eq!(track.track_type, TrackType::Midi);
            let generator = &ctx.app_state.generator_pool[generator_of(&ctx, track.id)];
            let GeneratorInstanceType::Plugin(plugin) = &generator.instance_type;
            assert_eq!(plugin.registry_id, hash_str(SAMPLER_ID));

            let track = &ctx.app_state.tracks[track.id];
            assert_eq!(track.clips.len(), 1);
            let clip = &ctx.app_state.clips_pool[track.clips[0]];
            let Some(DawSource::Midi(pattern_id)) = clip.source else {
                panic!("expected a MIDI clip");
            };
            let ClipTimeUnit::Ticks {
                start_time,
                loop_length,
                ..
            } = clip.time
            else {
                panic!("expected a tick clip");
            };
            assert_eq!((start_time, loop_length), (0, bar_count * 3_840));
            let pattern = &ctx.app_state.pattern_pool[pattern_id];
            let pedals = usize::from(bar_count == 1);
            assert_eq!(pattern.controller_lanes.len(), pedals);
            let pattern_keys: Vec<_> = pattern.notes.iter().map(|note| note.key).collect();
            assert_eq!(pattern_keys, keys);
            assert_eq!(pattern.length_ticks, u64::from(bar_count) * 3_840);
        }
    }

    #[test]
    fn one_undo_removes_the_whole_import_and_redo_restores_it() {
        let mut ctx = make_ctx();
        let imported = track_api::import_midi(&mut ctx, file()).unwrap();
        let counts = |ctx: &DawContext| {
            (
                ctx.app_state.tracks.len(),
                ctx.app_state.generator_pool.len(),
                ctx.app_state.clips_pool.len(),
                ctx.app_state.pattern_pool.len(),
            )
        };
        assert_eq!(counts(&ctx), (2, 2, 2, 2));

        undo(&mut ctx).unwrap();
        assert_eq!(counts(&ctx), (0, 0, 0, 0));

        redo(&mut ctx).unwrap();
        assert_eq!(counts(&ctx), (2, 2, 2, 2));
        let track = &ctx.app_state.tracks[imported.tracks[1].id];
        let clip = &ctx.app_state.clips_pool[track.clips[0]];
        let Some(DawSource::Midi(pattern_id)) = clip.source else {
            panic!("expected a MIDI clip");
        };
        assert_eq!(ctx.app_state.pattern_pool[pattern_id].notes.len(), 1);
    }

    #[test]
    fn a_sampler_plays_the_source_it_is_given() {
        let mut ctx = make_ctx();
        let imported = track_api::import_midi(&mut ctx, file()).unwrap();
        let generator = generator_of(&ctx, imported.tracks[0].id);
        assert_eq!(plugin_api::sampler_source(&ctx, generator).unwrap(), None);

        let source = add_dc_audio_source(&mut ctx);
        plugin_api::set_sampler_source(&mut ctx, generator, Some(source)).unwrap();
        assert_eq!(
            plugin_api::sampler_source(&ctx, generator).unwrap(),
            Some(source)
        );
        // The track keeps a copy of its generator, which must agree.
        let track_copy = ctx.app_state.tracks[imported.tracks[0].id]
            .generator
            .as_ref()
            .unwrap();
        assert_eq!(track_copy, &ctx.app_state.generator_pool[generator]);

        undo(&mut ctx).unwrap();
        assert_eq!(plugin_api::sampler_source(&ctx, generator).unwrap(), None);
        redo(&mut ctx).unwrap();
        assert_eq!(
            plugin_api::sampler_source(&ctx, generator).unwrap(),
            Some(source)
        );

        plugin_api::set_sampler_source(&mut ctx, generator, None).unwrap();
        assert_eq!(plugin_api::sampler_source(&ctx, generator).unwrap(), None);
    }

    #[test]
    fn only_samplers_take_existing_sources() {
        let mut ctx = make_ctx();
        let imported = track_api::import_midi(&mut ctx, file()).unwrap();
        let generator = generator_of(&ctx, imported.tracks[0].id);
        let missing = AudioSourceId::from_u64(u64::MAX);
        assert!(plugin_api::set_sampler_source(&mut ctx, generator, Some(missing)).is_err());

        let synth =
            track_api::add_midi_track_with_generator_id(&mut ctx, karbeatzer_v2_registry_id())
                .unwrap();
        let synth = generator_of(&ctx, synth.id);
        assert!(plugin_api::sampler_source(&ctx, synth).is_err());
        let source = add_dc_audio_source(&mut ctx);
        assert!(plugin_api::set_sampler_source(&mut ctx, synth, Some(source)).is_err());
    }
}
