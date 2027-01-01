#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test fixtures")]
mod tests {
    use crate::{
        redo,
        test::helpers::{add_dc_audio_source, karbeatzer_v2_registry_id, make_ctx},
        track_api::add_midi_track_with_generator_id,
        undo,
        wavi_api::*,
    };
    use karbeat_audio::context::DawContext;
    use karbeat_core::shared::id::{AudioSourceId, GeneratorId, TrackId};
    use karbeat_dsp::wavetable::{BuiltinTable, FRAME_SIZE};
    use karbeat_plugins::generator::wavi::{
        WAVI_ID,
        patch::{EffectKind, LfoDrawing, RackSlot, SplitPart},
        presets::PRESETS,
        sequencer::{ArpStep, ClipNote, NoteClip},
        table_editor::TableEdit,
    };
    use karbeat_utils::hash::hash_str;

    fn wavi_track() -> (DawContext, TrackId, GeneratorId) {
        let mut ctx = make_ctx();
        let track = add_midi_track_with_generator_id(&mut ctx, hash_str(WAVI_ID))
            .unwrap()
            .id;
        let generator = ctx.app_state.tracks[track].generator.as_ref().unwrap().id;
        (ctx, track, generator)
    }

    #[test]
    fn a_preset_can_be_loaded_and_undone() {
        let (mut ctx, track, wavi) = wavi_track();
        let before = wavi_patch(&ctx, wavi).unwrap();
        load_wavi_preset(&mut ctx, wavi, 1).unwrap();
        let name = |ctx: &DawContext| wavi_patch(ctx, wavi).unwrap().preset;
        assert_eq!(name(&ctx).as_deref(), Some(PRESETS[1].name));

        // The track keeps a copy of its generator, which must agree.
        let copy = ctx.app_state.tracks[track].generator.as_ref().unwrap();
        assert_eq!(copy, &ctx.app_state.generator_pool[wavi]);

        undo(&mut ctx).unwrap();
        assert_eq!(wavi_patch(&ctx, wavi).unwrap(), before);
        redo(&mut ctx).unwrap();
        assert_eq!(name(&ctx).as_deref(), Some(PRESETS[1].name));
        assert!(load_wavi_preset(&mut ctx, wavi, PRESETS.len()).is_err());

        // Loading the same sound again changes nothing, so there is no second step to undo.
        load_wavi_preset(&mut ctx, wavi, 1).unwrap();
        undo(&mut ctx).unwrap();
        assert_eq!(wavi_patch(&ctx, wavi).unwrap(), before);
    }

    #[test]
    fn a_built_in_table_is_copied_before_it_is_edited() {
        let (mut ctx, _, wavi) = wavi_track();
        let builtin = wavi_table(&ctx, wavi, 0, BuiltinTable::BasicShapes).unwrap();
        edit_wavi_table(&mut ctx, wavi, 0, &TableEdit::Remove { frame: 0 }).unwrap();
        let own = wavi_table(&ctx, wavi, 0, BuiltinTable::BasicShapes).unwrap();
        assert_eq!(own.samples().len() + FRAME_SIZE, builtin.samples().len());

        // A failed edit leaves no trace.
        let patch = wavi_patch(&ctx, wavi).unwrap();
        let missing = TableEdit::Remove { frame: 999 };
        assert!(edit_wavi_table(&mut ctx, wavi, 0, &missing).is_err());
        assert!(edit_wavi_table(&mut ctx, wavi, 3, &missing).is_err());
        assert_eq!(wavi_patch(&ctx, wavi).unwrap(), patch);

        set_wavi_table(&mut ctx, wavi, 0, None).unwrap();
        assert!(wavi_patch(&ctx, wavi).unwrap().tables[0].is_none());
    }

    #[test]
    fn audio_sources_become_tables_and_grains() {
        let (mut ctx, _, wavi) = wavi_track();
        let source = add_dc_audio_source(&mut ctx);
        load_wavi_table(&mut ctx, wavi, 1, source, Some(24_000)).unwrap();
        set_wavi_source(&mut ctx, wavi, 2, Some(source)).unwrap();
        let patch = wavi_patch(&ctx, wavi).unwrap();
        let table = patch.tables[1].as_ref().unwrap();
        assert_eq!(
            (table.name.as_str(), table.samples().len()),
            ("dc", 2 * FRAME_SIZE)
        );
        assert_eq!(patch.sources, [None, None, Some(source.to_u64())]);

        let missing = AudioSourceId::from_u64(u64::MAX);
        assert!(set_wavi_source(&mut ctx, wavi, 0, Some(missing)).is_err());
        assert!(load_wavi_table(&mut ctx, wavi, 0, missing, None).is_err());
    }

    #[test]
    fn effects_can_be_added_moved_and_changed() {
        let (mut ctx, _, wavi) = wavi_track();
        for (slot, kind) in [EffectKind::Reverb, EffectKind::Delay]
            .into_iter()
            .enumerate()
        {
            assert_eq!(add_wavi_effect(&mut ctx, wavi, 0, kind).unwrap(), slot);
        }
        move_wavi_effect(&mut ctx, wavi, 0, 0, 2).unwrap();
        let options = RackSlot {
            part: SplitPart::Second,
            ..RackSlot::default()
        };
        set_wavi_effect_options(&mut ctx, wavi, 0, 1, options).unwrap();

        let rack = wavi_patch(&ctx, wavi).unwrap().rack;
        assert_eq!(rack[0].order, [1, 2, 0, 3, 4, 5, 6, 7]);
        assert_eq!(rack[0].slots[0].kind, EffectKind::Reverb);
        assert_eq!(rack[0].slots[1].kind, EffectKind::Delay);
        assert_eq!(rack[0].slots[1].part, SplitPart::Second);

        move_wavi_effect(&mut ctx, wavi, 0, 2, 0).unwrap();
        let rack = wavi_patch(&ctx, wavi).unwrap().rack;
        assert_eq!(rack[0].order, [0, 1, 2, 3, 4, 5, 6, 7]);

        assert!(move_wavi_effect(&mut ctx, wavi, 0, 0, 8).is_err());
        assert!(set_wavi_effect(&mut ctx, wavi, 3, 0, EffectKind::Delay).is_err());
        assert!(set_wavi_effect(&mut ctx, wavi, 0, 8, EffectKind::Delay).is_err());
    }

    #[test]
    fn drawings_steps_and_clips_are_kept() {
        let (mut ctx, _, wavi) = wavi_track();
        let mut drawing = LfoDrawing::default();
        drawing.shape[1].x = 0.25;
        set_wavi_lfo(&mut ctx, wavi, 3, drawing.clone()).unwrap();
        let steps = vec![
            ArpStep {
                transpose: 12,
                ..ArpStep::default()
            };
            4
        ];
        set_wavi_arp_steps(&mut ctx, wavi, steps.clone()).unwrap();
        let clip = NoteClip {
            beats: 2.0,
            notes: vec![ClipNote {
                beat: 0.5,
                beats: 0.5,
                key: 62,
                velocity: 100,
            }],
        };
        set_wavi_clip(&mut ctx, wavi, 11, clip.clone()).unwrap();

        let patch = wavi_patch(&ctx, wavi).unwrap();
        assert_eq!(patch.lfos[3], drawing);
        assert_eq!(patch.arp_steps, steps);
        assert_eq!(patch.clips[11], clip);

        undo(&mut ctx).unwrap();
        undo(&mut ctx).unwrap();
        let patch = wavi_patch(&ctx, wavi).unwrap();
        assert_eq!(patch.lfos[3], drawing);
        assert_eq!(patch.arp_steps.len(), 16);

        assert!(set_wavi_lfo(&mut ctx, wavi, 4, drawing).is_err());
        assert!(set_wavi_clip(&mut ctx, wavi, 12, clip).is_err());
        assert!(set_wavi_arp_steps(&mut ctx, wavi, Vec::new()).is_err());
    }

    #[test]
    fn other_synths_are_refused() {
        let mut ctx = make_ctx();
        let track = add_midi_track_with_generator_id(&mut ctx, karbeatzer_v2_registry_id())
            .unwrap()
            .id;
        let synth = ctx.app_state.tracks[track].generator.as_ref().unwrap().id;
        assert!(wavi_patch(&ctx, synth).is_err());
        assert!(load_wavi_preset(&mut ctx, synth, 1).is_err());
        let steps = vec![ArpStep::default()];
        assert!(set_wavi_arp_steps(&mut ctx, synth, steps).is_err());
    }
}
