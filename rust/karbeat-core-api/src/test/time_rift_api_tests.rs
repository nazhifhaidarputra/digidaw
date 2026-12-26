//! Tests for `time_rift_api`

#[cfg(test)]
mod tests {
    use crate::test::helpers::{add_dc_audio_source, make_ctx, make_seeded_ctx};
    use crate::{automation_api, clip_api, redo, time_rift_api, timeline_api, undo};
    use karbeat_audio::context::DawContext;
    use karbeat_core::core::project::{
        AutomationCurveType, AutomationPoint, AutomationTarget, ClipSourceType, DawSource,
        LoopRegion, MasterAutomationTarget, PunchRegion, TickScale,
    };
    use karbeat_core::shared::{AutomationId, id::TrackId};
    use karbeat_utils::types::{BipolarF64, NormalizedF64};

    /// Start, length and offset of the clips of `track`, in list order.
    fn clips(ctx: &DawContext, track: TrackId) -> Vec<(u64, u64, u64)> {
        ctx.app_state.tracks[track]
            .clips
            .iter()
            .map(|id| {
                let time = &ctx.app_state.clips_pool[*id].time;
                (
                    time.start_time_raw(),
                    time.loop_length_raw(),
                    time.offset_start_raw(),
                )
            })
            .collect()
    }

    fn tempo_lane(ctx: &mut DawContext, points: &[(u32, f64)]) -> AutomationId {
        let lane = automation_api::add_automation_lane(
            ctx,
            AutomationTarget::Master(MasterAutomationTarget::TempoBpm),
            "Tempo",
            None,
        )
        .expect("tempo lane")
        .0
        .id;
        let pool = &mut ctx.app_state.unrecorded().automation_pool;
        pool[lane].points.clear();
        for (tick, value) in points {
            pool[lane].add_point(AutomationPoint::new(*tick, NormalizedF64::new(*value)));
        }
        lane
    }

    fn points(ctx: &DawContext, lane: AutomationId) -> Vec<(u32, f64)> {
        ctx.app_state.automation_pool[lane]
            .points
            .iter()
            .map(|point| (point.time_ticks, point.value.get()))
            .collect()
    }

    /// Everything a rift may change, for comparing whole states.
    fn arrangement(ctx: &DawContext) -> String {
        let app = &ctx.app_state;
        let tracks: Vec<_> = app
            .tracks
            .values()
            .map(|track| (track.clips.clone(), clips(ctx, track.id)))
            .collect();
        let lanes: Vec<_> = app.automation_pool.values().collect();
        format!(
            "{tracks:?} {} {lanes:?} {:?}",
            app.clips_pool.len(),
            app.timeline
        )
    }

    #[test]
    fn a_rift_moves_later_clips_on_every_track_and_cuts_the_ones_across_it() {
        let (mut ctx, audio, midi, pattern) = make_seeded_ctx();
        let source = add_dc_audio_source(&mut ctx);
        clip_api::add_clip(
            &mut ctx,
            Some(source.to_u64()),
            ClipSourceType::Audio,
            audio,
            960,
        )
        .expect("audio clip");
        for start in [9_600, 1_920, 5_760] {
            clip_api::add_clip(
                &mut ctx,
                Some(pattern.to_u64()),
                ClipSourceType::Midi,
                midi,
                start,
            )
            .expect("midi clip");
        }
        let audio_before = clips(&ctx, audio);
        let midi_before = clips(&ctx, midi);
        let steps = ctx.history.undo_stack.len();
        let before = arrangement(&ctx);

        time_rift_api::open_time_rift(&mut ctx, 1_920, 7_680).expect("rift");

        let app = &ctx.app_state;
        let scale = TickScale::new(app.transport.bpm, app.audio_config.sample_rate);
        let kept = scale.to_samples(960);
        let (_, length, offset) = audio_before[0];
        assert!(kept < length, "the rift must cut the audio clip");
        assert_eq!(
            clips(&ctx, audio),
            [(960, kept, offset), (9_600, length - kept, offset + kept)]
        );
        // Of the MIDI clips only the first starts before the rift. It is cut when it reaches
        // over it.
        let (first_start, first_length, _) = midi_before[0];
        let mut expected = Vec::new();
        if first_start + first_length > 1_920 {
            expected.push((0, 1_920, 0));
            expected.push((9_600, first_length - 1_920, 1_920));
        } else {
            expected.push(midi_before[0]);
        }
        expected.extend(
            midi_before[1..]
                .iter()
                .map(|(start, length, offset)| (start + 7_680, *length, *offset)),
        );
        expected.sort_unstable();
        let mut moved = clips(&ctx, midi);
        assert!(moved.is_sorted_by_key(|clip| clip.0));
        moved.sort_unstable();
        assert_eq!(moved, expected);
        for id in &ctx.app_state.tracks[midi].clips {
            assert!(matches!(
                ctx.app_state.clips_pool[*id].source,
                Some(DawSource::Midi(id)) if id == pattern
            ));
        }

        // One undo step, exact both ways and more than once.
        assert_eq!(ctx.history.undo_stack.len(), steps + 1);
        assert_eq!(ctx.history.undo_label(), Some("Time Rift"));
        let after = arrangement(&ctx);
        for _ in 0..2 {
            undo(&mut ctx).expect("undo");
            assert_eq!(arrangement(&ctx), before);
            redo(&mut ctx).expect("redo");
            assert_eq!(arrangement(&ctx), after);
        }
    }

    #[test]
    fn opened_room_holds_the_curve_value_and_leaves_both_sides_as_they_were() {
        let mut ctx = make_ctx();
        let lane = tempo_lane(&mut ctx, &[(0, 0.2), (1_920, 0.6), (3_840, 0.4)]);
        let before = ctx.app_state.automation_pool[lane].clone();

        time_rift_api::open_time_rift(&mut ctx, 960, 480).expect("rift");
        let after = &ctx.app_state.automation_pool[lane];
        for tick in (0..960).step_by(60) {
            let (old, new) = (before.value_at(tick), after.value_at(tick));
            assert!((old.unwrap().get() - new.unwrap().get()).abs() < 1e-9);
        }
        for tick in (960..=1_440).step_by(60) {
            assert!((after.value_at(tick).unwrap().get() - 0.4).abs() < 1e-9);
        }
        for tick in (960..4_000).step_by(60) {
            let (old, new) = (before.value_at(tick), after.value_at(tick + 480));
            assert!((old.unwrap().get() - new.unwrap().get()).abs() < 1e-9);
        }

        undo(&mut ctx).expect("undo");
        assert_eq!(ctx.app_state.automation_pool[lane], before);

        // A rift right on a point only needs the value it arrives at.
        time_rift_api::open_time_rift(&mut ctx, 1_920, 480).expect("rift on a point");
        assert_eq!(
            points(&ctx, lane),
            [(0, 0.2), (1_920, 0.6), (2_400, 0.6), (4_320, 0.4)]
        );
    }

    #[test]
    fn flat_and_stepped_curves_get_no_extra_points() {
        let mut ctx = make_ctx();
        let lane = tempo_lane(&mut ctx, &[(0, 0.5), (1_920, 0.5), (3_840, 0.9)]);
        time_rift_api::open_time_rift(&mut ctx, 960, 480).expect("rift");
        assert_eq!(points(&ctx, lane), [(0, 0.5), (2_400, 0.5), (4_320, 0.9)]);

        ctx.app_state.unrecorded().automation_pool[lane].points[1].curve_type =
            AutomationCurveType::Step;
        ctx.app_state.unrecorded().automation_pool[lane].points[1].tension = BipolarF64::new(0.0);
        time_rift_api::open_time_rift(&mut ctx, 3_000, 480).expect("rift");
        assert_eq!(points(&ctx, lane), [(0, 0.5), (2_400, 0.5), (4_800, 0.9)]);
    }

    #[test]
    fn automation_regions_are_cut_and_keep_their_points() {
        let mut ctx = make_ctx();
        let lane = tempo_lane(
            &mut ctx,
            &[(0, 0.1), (480, 0.3), (1_440, 0.7), (4_000, 0.2)],
        );
        automation_api::create_automation_region(&mut ctx, lane, 0, 1_920, "A").expect("region");
        automation_api::create_automation_region(&mut ctx, lane, 3_840, 960, "B").expect("region");

        time_rift_api::open_time_rift(&mut ctx, 960, 960).expect("rift");
        let after = &ctx.app_state.automation_pool[lane];
        let spans: Vec<_> = after
            .regions
            .iter()
            .map(|region| {
                (
                    region.start_ticks,
                    region.end_ticks(),
                    region.content_offset,
                )
            })
            .collect();
        assert_eq!(spans, [(0, 960, 0), (1_920, 2_880, 960), (4_800, 5_760, 0)]);
        // The held value sits in the opened room, outside both halves of the region.
        let ticks: Vec<_> = points(&ctx, lane).iter().map(|point| point.0).collect();
        assert_eq!(ticks, [0, 480, 960, 1_919, 2_400, 4_960]);
    }

    #[test]
    fn markers_and_regions_move_with_the_arrangement_in_one_step() {
        let mut ctx = make_ctx();
        let intro = timeline_api::add_cue_marker(&mut ctx, 0, None).unwrap();
        let drop = timeline_api::add_cue_marker(&mut ctx, 1_920, None).unwrap();
        timeline_api::set_loop_region(&mut ctx, Some((960, 3_840))).unwrap();
        timeline_api::set_punch_region(&mut ctx, Some((1_920, 2_880))).unwrap();
        let before = arrangement(&ctx);

        time_rift_api::open_time_rift(&mut ctx, 1_920, 960).expect("rift");
        let timeline = &ctx.app_state.timeline;
        assert_eq!(timeline.markers[intro].tick, 0);
        assert_eq!(timeline.markers[drop].tick, 2_880);
        assert_eq!(
            timeline.loop_region.map(LoopRegion::as_ticks),
            Some((960, 4_800))
        );
        assert_eq!(
            timeline.punch_region.map(PunchRegion::as_ticks),
            Some((2_880, 3_840))
        );

        undo(&mut ctx).unwrap();
        assert_eq!(arrangement(&ctx), before);
    }

    #[test]
    fn a_rift_with_nothing_after_it_or_no_room_changes_nothing() {
        let (mut ctx, _, midi, _) = make_seeded_ctx();
        let steps = ctx.history.undo_stack.len();
        let before = arrangement(&ctx);
        let end = clips(&ctx, midi)[0].1;

        time_rift_api::open_time_rift(&mut ctx, end, 960).expect("nothing to move");
        assert!(time_rift_api::open_time_rift(&mut ctx, 0, 0).is_err());
        assert!(time_rift_api::open_time_rift(&mut ctx, 0, u64::from(u32::MAX) - 1).is_err());
        assert_eq!(ctx.history.undo_stack.len(), steps);
        assert_eq!(arrangement(&ctx), before);
    }
}
