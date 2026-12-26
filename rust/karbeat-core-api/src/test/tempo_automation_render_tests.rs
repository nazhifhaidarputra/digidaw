//! Tests for how tempo automation keeps stretched sources from rendering offline.

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use karbeat_audio::context::DawContext;
    use karbeat_core::core::project::{
        AudioSourceId, AutomationTarget, MasterAutomationTarget, MixerChannelParamTarget,
        ModulationSource,
        track::audio_waveform::{AudioSampleMode, AudioWaveform, BeatGrid},
    };

    use crate::{
        audio_analysis_api::{
            begin_fit_to_tempo, begin_refresh_render, cancel_stale_renders, commit_render,
            execute_render, set_sample_mode, set_waveform_edits, set_waveform_realtime,
            sources_needing_render,
        },
        automation_api::{
            add_automation_lane, remove_automation_lane, set_automation_lane_enabled,
        },
        test::helpers::{add_dc_audio_source, make_ctx},
        transport_api::set_bpm,
        undo,
    };

    const TEMPO: AutomationTarget = AutomationTarget::Master(MasterAutomationTarget::TempoBpm);

    fn source(ctx: &DawContext, id: AudioSourceId) -> &AudioWaveform {
        &ctx.app_state.asset_library.source_map[id]
    }

    /// A source whose tempo detection found 120 BPM, in a 100 BPM project.
    fn setup() -> (DawContext, AudioSourceId) {
        let mut ctx = make_ctx();
        ctx.app_state.unrecorded().transport.bpm = 100.0;
        let id = add_dc_audio_source(&mut ctx);
        let waveform = Arc::make_mut(&mut ctx.app_state.unrecorded().asset_library.source_map[id]);
        waveform.original_bpm = Some(120.0);
        waveform.beat_grid = Some(BeatGrid {
            bpm: 120.0,
            confidence: 1.0,
            beats: vec![0.0, 0.5],
            downbeats: vec![0.0],
        });
        (ctx, id)
    }

    fn fit(ctx: &mut DawContext, id: AudioSourceId) {
        let pending = begin_fit_to_tempo(ctx, id, false).unwrap();
        let completed = execute_render(pending, &|| false, &mut |_| {}).unwrap();
        assert!(commit_render(ctx, completed));
    }

    fn refresh(ctx: &mut DawContext, id: AudioSourceId) {
        let pending = begin_refresh_render(ctx, id).unwrap().unwrap();
        let completed = execute_render(pending, &|| false, &mut |_| {}).unwrap();
        assert!(commit_render(ctx, completed));
    }

    /// Automates the tempo, starting from the project tempo. Returns the lane.
    fn automate_tempo(ctx: &mut DawContext) -> u64 {
        let (lane, _) = add_automation_lane(ctx, TEMPO, "Tempo", None).unwrap();
        assert!(ctx.app_state.tempo_is_automated());
        lane.id.to_u64()
    }

    fn time_ratio(ctx: &DawContext, id: AudioSourceId) -> f32 {
        source(ctx, id)
            .edited
            .as_ref()
            .map_or(1.0, |edited| edited.edits.time_ratio)
    }

    #[test]
    fn tempo_changes_render_nothing_while_the_tempo_is_automated() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id);
        automate_tempo(&mut ctx);

        for bpm in [150.0, 61.0, 100.0, 333.0] {
            set_bpm(&mut ctx, bpm).unwrap();
            assert!(sources_needing_render(&ctx).is_empty(), "{bpm} BPM");
            assert!(
                begin_refresh_render(&ctx, id).unwrap().is_none(),
                "{bpm} BPM"
            );
        }
        // The render fitted to 100 BPM stays, and the engine stretches it live from there.
        let waveform = source(&ctx, id);
        assert!(waveform.edited.as_ref().unwrap().buffer.is_some());
        assert!((time_ratio(&ctx, id) - 1.2).abs() < 1e-6);
        assert!((waveform.playback_bpm().unwrap() - 100.0).abs() < 1e-3);
        assert!((waveform.tempo_rate(150.0) - 1.5).abs() < 1e-6);
    }

    #[test]
    fn removing_the_tempo_lane_refits_to_the_project_tempo() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id);
        automate_tempo(&mut ctx);
        set_bpm(&mut ctx, 150.0).unwrap();
        assert!(sources_needing_render(&ctx).is_empty());

        remove_automation_lane(&mut ctx, TEMPO).unwrap();
        assert!(!ctx.app_state.tempo_is_automated());
        assert_eq!(sources_needing_render(&ctx), vec![id]);
        refresh(&mut ctx, id);
        assert!((time_ratio(&ctx, id) - 0.8).abs() < 1e-6);
    }

    #[test]
    fn disabling_the_tempo_lane_refits_and_enabling_it_stops_refitting() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id);
        let lane = automate_tempo(&mut ctx);
        set_bpm(&mut ctx, 150.0).unwrap();

        set_automation_lane_enabled(&mut ctx, lane.into(), false).unwrap();
        assert_eq!(sources_needing_render(&ctx), vec![id]);

        set_automation_lane_enabled(&mut ctx, lane.into(), true).unwrap();
        assert!(sources_needing_render(&ctx).is_empty());
    }

    #[test]
    fn a_lane_disabled_from_the_start_lets_tempo_changes_render() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id);
        let lane = automate_tempo(&mut ctx);
        set_automation_lane_enabled(&mut ctx, lane.into(), false).unwrap();

        set_bpm(&mut ctx, 150.0).unwrap();
        assert_eq!(sources_needing_render(&ctx), vec![id]);
    }

    #[test]
    fn lanes_on_other_targets_leave_tempo_renders_alone() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id);
        add_automation_lane(
            &mut ctx,
            AutomationTarget::Master(MasterAutomationTarget::MixerChannel(
                MixerChannelParamTarget::Volume,
            )),
            "Volume",
            None,
        )
        .unwrap();
        assert!(!ctx.app_state.tempo_is_automated());

        set_bpm(&mut ctx, 150.0).unwrap();
        assert_eq!(sources_needing_render(&ctx), vec![id]);
    }

    #[test]
    fn a_modulation_source_on_the_tempo_also_stops_tempo_renders() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id);
        let lfo = ctx
            .app_state
            .unrecorded()
            .add_modulation_source(ModulationSource::LFO { rate_hz: 1.0 });
        ctx.app_state
            .unrecorded()
            .link_modulation(lfo, TEMPO, 0.1, 0.5)
            .unwrap();

        set_bpm(&mut ctx, 150.0).unwrap();
        assert!(sources_needing_render(&ctx).is_empty());
    }

    #[test]
    fn turning_realtime_off_while_automated_stretches_live() {
        let (mut ctx, id) = setup();
        assert!(!set_waveform_realtime(&mut ctx, id, true).unwrap());
        fit(&mut ctx, id);
        automate_tempo(&mut ctx);

        // Offline stretching asked for, but the tempo moves: nothing renders.
        assert!(!set_waveform_realtime(&mut ctx, id, false).unwrap());
        let waveform = source(&ctx, id);
        assert!(!waveform.edited.as_ref().is_some_and(|e| e.edits.realtime));
        assert!(waveform.edited.as_ref().is_none_or(|e| e.buffer.is_none()));
        assert_eq!(time_ratio(&ctx, id), 1.0);
        assert!(sources_needing_render(&ctx).is_empty());
        // The engine stretches the original 120 BPM audio to whatever tempo plays.
        assert!((waveform.tempo_rate(90.0) - 0.75).abs() < 1e-6);

        set_bpm(&mut ctx, 140.0).unwrap();
        assert!(sources_needing_render(&ctx).is_empty());
    }

    #[test]
    fn fit_while_automated_sets_the_tempo_without_stretching_offline() {
        let (mut ctx, id) = setup();
        automate_tempo(&mut ctx);
        let pending = begin_fit_to_tempo(&ctx, id, false).unwrap();
        let completed = execute_render(pending, &|| false, &mut |_| {}).unwrap();
        assert!(commit_render(&mut ctx, completed));

        let waveform = source(&ctx, id);
        assert_eq!(waveform.sample_mode, AudioSampleMode::Stretch);
        assert_eq!(waveform.original_bpm, Some(120.0));
        assert_eq!(time_ratio(&ctx, id), 1.0);
        assert!((waveform.tempo_rate(100.0) - 100.0 / 120.0).abs() < 1e-6);
        assert!(sources_needing_render(&ctx).is_empty());
    }

    #[test]
    fn beat_by_beat_fitting_is_refused_while_automated() {
        let (mut ctx, id) = setup();
        automate_tempo(&mut ctx);
        assert!(begin_fit_to_tempo(&ctx, id, true).is_err());

        remove_automation_lane(&mut ctx, TEMPO).unwrap();
        assert!(begin_fit_to_tempo(&ctx, id, true).is_ok());
    }

    #[test]
    fn entering_stretch_while_automated_needs_no_render() {
        let (mut ctx, id) = setup();
        automate_tempo(&mut ctx);
        assert!(!set_sample_mode(&mut ctx, id, AudioSampleMode::Stretch).unwrap());
        assert!(sources_needing_render(&ctx).is_empty());

        // Without the automation the source fits the project tempo offline.
        remove_automation_lane(&mut ctx, TEMPO).unwrap();
        assert_eq!(sources_needing_render(&ctx), vec![id]);
    }

    #[test]
    fn other_edits_still_render_while_automated_and_keep_the_time_ratio() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id);
        automate_tempo(&mut ctx);
        set_bpm(&mut ctx, 150.0).unwrap();

        assert!(set_waveform_edits(&mut ctx, id, false, false, true).unwrap());
        assert_eq!(sources_needing_render(&ctx), vec![id]);
        refresh(&mut ctx, id);
        let edits = &source(&ctx, id).edited.as_ref().unwrap().edits;
        assert!(edits.reverse);
        assert!((edits.time_ratio - 1.2).abs() < 1e-6);
        assert!(sources_needing_render(&ctx).is_empty());
    }

    #[test]
    fn automating_the_tempo_cancels_a_running_tempo_fit() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id);
        ctx.app_state.unrecorded().transport.bpm = 150.0;
        let pending = begin_refresh_render(&ctx, id).unwrap().unwrap();
        let running = pending.track();
        assert_eq!(cancel_stale_renders(&ctx), 0);

        automate_tempo(&mut ctx);
        assert_eq!(cancel_stale_renders(&ctx), 1);
        assert!(running.is_stale());
        // The stale render stops instead of finishing.
        assert!(execute_render(pending, &|| false, &mut |_| {}).is_err());
    }

    #[test]
    fn a_render_made_while_automated_survives_tempo_changes_but_not_the_lane_removal() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id);
        automate_tempo(&mut ctx);
        assert!(set_waveform_edits(&mut ctx, id, false, false, true).unwrap());
        let pending = begin_refresh_render(&ctx, id).unwrap().unwrap();
        let running = pending.track();

        // Its recipe ignores the project tempo while the tempo is automated.
        set_bpm(&mut ctx, 150.0).unwrap();
        assert_eq!(cancel_stale_renders(&ctx), 0);
        assert!(!running.is_stale());

        // Without the automation the source must refit to 150 BPM instead.
        remove_automation_lane(&mut ctx, TEMPO).unwrap();
        assert_eq!(cancel_stale_renders(&ctx), 1);
        assert!(running.is_stale());
    }

    #[test]
    fn undoing_the_tempo_lane_brings_tempo_renders_back() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id);
        automate_tempo(&mut ctx);
        ctx.app_state.unrecorded().transport.bpm = 150.0;
        assert!(sources_needing_render(&ctx).is_empty());

        undo(&mut ctx).unwrap();
        assert!(!ctx.app_state.tempo_is_automated());
        assert_eq!(sources_needing_render(&ctx), vec![id]);
    }
}
