//! Tests for tempo fitting, offline renders and beat grid commits.

#[cfg(test)]
mod tests {
    use std::{f32::consts::TAU, sync::Arc};

    use karbeat_audio::context::DawContext;
    use karbeat_core::{
        core::project::{
            AudioSourceId, DawSource,
            clip::{ClipSourceType, ClipTimeUnit, ResizeEdge},
            track::audio_waveform::{AudioSampleMode, AudioWaveform, BeatGrid},
        },
        shared::id::{ClipId, TrackId},
    };

    use crate::clip_api::{batch_resize_clips, resize_clip};
    use crate::test::helpers::{add_dc_audio_source, make_ctx};
    use crate::{
        audio_analysis_api::{
            begin_fit_to_tempo, begin_refresh_render, cancel_stale_renders, commit_beat_grid,
            commit_render, execute_render, set_sample_mode, set_source_tempo, set_waveform_edits,
            set_waveform_pitch, set_waveform_realtime, sources_needing_render, warp_key_frames,
        },
        redo,
        transport_api::set_bpm,
        undo,
    };

    fn source(ctx: &DawContext, id: AudioSourceId) -> &AudioWaveform {
        &ctx.app_state.asset_library.source_map[id]
    }

    fn frames(buffer: &memmap2::Mmap, channels: usize) -> usize {
        buffer.len() / size_of::<f32>() / channels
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

    fn fit(ctx: &mut DawContext, id: AudioSourceId, warp: bool) {
        let pending = begin_fit_to_tempo(ctx, id, warp).unwrap();
        let completed = execute_render(pending, &|| false, &mut |_| {}).unwrap();
        assert!(commit_render(ctx, completed));
    }

    #[test]
    fn fit_renders_to_the_project_tempo_and_undo_restores_the_source() {
        let (mut ctx, id) = setup();

        fit(&mut ctx, id, false);

        let fitted = source(&ctx, id);
        assert_eq!(fitted.sample_mode, AudioSampleMode::Stretch);
        assert_eq!(fitted.original_bpm, Some(120.0));
        let edited = fitted.edited.as_ref().unwrap();
        assert!((edited.edits.time_ratio - 1.2).abs() < 1e-6);
        let rendered = Arc::clone(edited.buffer.as_ref().unwrap());
        assert!(frames(&rendered, 2).abs_diff(57_600) < 600);
        assert!((fitted.playback_bpm().unwrap() - 100.0).abs() < 1e-3);
        assert!(fitted.tempo_rate(100.0) > 0.999);

        undo(&mut ctx).unwrap();
        let restored = source(&ctx, id);
        assert_eq!(restored.sample_mode, AudioSampleMode::Default);
        assert!(restored.edited.is_none());

        redo(&mut ctx).unwrap();
        let redone = source(&ctx, id).edited.as_ref().unwrap();
        assert!(Arc::ptr_eq(redone.buffer.as_ref().unwrap(), &rendered));
    }

    /// A source whose tempo detection found `detected` BPM, with beats from 0.1 s on, in a
    /// `project` BPM project.
    fn detected_setup(detected: f32, project: f32) -> (DawContext, AudioSourceId) {
        let mut ctx = make_ctx();
        ctx.app_state.unrecorded().transport.bpm = project;
        let id = add_dc_audio_source(&mut ctx);
        let beat = 60.0 / detected;
        assert!(commit_beat_grid(
            &mut ctx,
            id,
            BeatGrid {
                bpm: detected,
                confidence: 1.0,
                beats: vec![0.1, 0.1 + beat],
                downbeats: vec![0.1],
            }
        ));
        (ctx, id)
    }

    #[test]
    fn fit_uses_the_octave_of_the_detected_tempo_nearest_the_project_tempo() {
        // (detected, project, fitted source tempo)
        for (detected, project, fitted) in [
            (87.0, 174.0, 174.0),
            (60.0, 100.0, 120.0),
            (170.0, 90.0, 85.0),
        ] {
            let (mut ctx, id) = detected_setup(detected, project);
            fit(&mut ctx, id, false);
            let waveform = source(&ctx, id);
            assert_eq!(
                waveform.original_bpm,
                Some(fitted),
                "{detected} BPM in {project} BPM"
            );
            // An exact octave needs no stretch, so no render is kept.
            let ratio = waveform
                .edited
                .as_ref()
                .map_or(1.0, |edited| edited.edits.time_ratio);
            assert!(
                (ratio - fitted / project).abs() < 1e-6,
                "time ratio {ratio}"
            );
            assert!((waveform.playback_bpm().unwrap() - project).abs() < 1e-3);
        }
    }

    #[test]
    fn warp_puts_half_time_beats_on_every_second_project_beat() {
        // At 174 BPM, each beat detected at 87 BPM spans two project beats, so the second
        // detected beat stays where it is instead of moving to the next project beat.
        let (ctx, id) = detected_setup(87.0, 174.0);
        let pending = begin_fit_to_tempo(&ctx, id, true).unwrap();
        let key_frames = warp_key_frames(&pending, 48_000);
        assert_eq!(key_frames.len(), 2, "{key_frames:?}");
        for (input, output) in key_frames {
            assert!(input.abs_diff(output) < 50, "{input} moves to {output}");
        }
    }

    #[test]
    fn tempo_following_modes_follow_the_nearest_octave_of_the_detected_tempo() {
        let (mut ctx, id) = detected_setup(87.0, 174.0);
        set_sample_mode(&mut ctx, id, AudioSampleMode::Resampled).unwrap();
        assert_eq!(source(&ctx, id).original_bpm, Some(174.0));
        assert_eq!(source(&ctx, id).tempo_rate(174.0), 1.0);
        // Default keeps the tempo as detected.
        set_sample_mode(&mut ctx, id, AudioSampleMode::Default).unwrap();
        assert_eq!(source(&ctx, id).original_bpm, Some(87.0));
    }

    #[test]
    fn render_is_discarded_when_the_source_changed_meanwhile() {
        let (mut ctx, id) = setup();
        let pending = begin_fit_to_tempo(&ctx, id, false).unwrap();
        let completed = execute_render(pending, &|| false, &mut |_| {}).unwrap();

        Arc::make_mut(&mut ctx.app_state.unrecorded().asset_library.source_map[id]).sample_mode =
            AudioSampleMode::Resampled;

        assert!(!commit_render(&mut ctx, completed));
        assert!(source(&ctx, id).edited.is_none());
    }

    #[test]
    fn cancelled_render_returns_an_error() {
        let (ctx, id) = setup();
        let pending = begin_fit_to_tempo(&ctx, id, false).unwrap();
        assert!(execute_render(pending, &|| true, &mut |_| {}).is_err());
    }

    #[test]
    fn beat_by_beat_fit_needs_detected_beats() {
        let mut ctx = make_ctx();
        let id = add_dc_audio_source(&mut ctx);
        assert!(begin_fit_to_tempo(&ctx, id, true).is_err());

        assert!(commit_beat_grid(
            &mut ctx,
            id,
            BeatGrid {
                bpm: 120.0,
                confidence: 1.0,
                beats: vec![0.0, 0.5],
                downbeats: vec![0.0],
            }
        ));
        fit(&mut ctx, id, true);
        assert!(source(&ctx, id).edited.as_ref().unwrap().edits.warp);
    }

    #[test]
    fn detected_tempo_is_undoable() {
        let mut ctx = make_ctx();
        let id = add_dc_audio_source(&mut ctx);
        let grid = BeatGrid {
            bpm: 128.0,
            confidence: 0.8,
            beats: vec![0.1, 0.57],
            downbeats: vec![0.1],
        };

        assert!(commit_beat_grid(&mut ctx, id, grid.clone()));
        assert_eq!(source(&ctx, id).original_bpm, Some(128.0));
        assert_eq!(source(&ctx, id).beat_grid.as_ref(), Some(&grid));

        undo(&mut ctx).unwrap();
        assert_eq!(source(&ctx, id).original_bpm, None);
        assert!(source(&ctx, id).beat_grid.is_none());
    }

    #[test]
    fn a_typed_tempo_replaces_the_detected_beats_and_is_undoable() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id, true);

        // The fit follows the source tempo, so it renders again.
        assert!(set_source_tempo(&mut ctx, id, 60.0).unwrap());
        let waveform = source(&ctx, id);
        assert_eq!(waveform.original_bpm, Some(60.0));
        assert!(waveform.beat_grid.is_none());
        assert!(!waveform.edited.as_ref().unwrap().edits.warp);
        assert!(begin_fit_to_tempo(&ctx, id, true).is_err());

        undo(&mut ctx).unwrap();
        let waveform = source(&ctx, id);
        assert_eq!(waveform.original_bpm, Some(120.0));
        assert!(waveform.beat_grid.is_some());
        assert!(waveform.edited.as_ref().unwrap().edits.warp);
    }

    #[test]
    fn a_typed_tempo_must_be_in_range_and_changes_something() {
        let mut ctx = make_ctx();
        let id = add_dc_audio_source(&mut ctx);
        assert!(set_source_tempo(&mut ctx, id, 10.0).is_err());
        assert!(set_source_tempo(&mut ctx, id, 500.0).is_err());

        assert!(!set_source_tempo(&mut ctx, id, 90.0).unwrap());
        let history = ctx.history.undo_stack.len();
        assert!(!set_source_tempo(&mut ctx, id, 90.0).unwrap());
        assert_eq!(ctx.history.undo_stack.len(), history);
        assert_eq!(source(&ctx, id).original_bpm, Some(90.0));
    }

    #[test]
    fn fitting_needs_a_known_tempo() {
        let mut ctx = make_ctx();
        let id = add_dc_audio_source(&mut ctx);
        assert_eq!(source(&ctx, id).original_bpm, None);
        assert!(begin_fit_to_tempo(&ctx, id, false).is_err());
    }

    #[test]
    fn tempo_change_refits_stretched_sources() {
        let (mut ctx, id) = setup();
        assert!(sources_needing_render(&ctx).is_empty());
        fit(&mut ctx, id, false);

        ctx.app_state.unrecorded().transport.bpm = 150.0;
        assert_eq!(sources_needing_render(&ctx), vec![id]);
        let pending = begin_refresh_render(&ctx, id).unwrap().unwrap();
        let completed = execute_render(pending, &|| false, &mut |_| {}).unwrap();
        assert!(commit_render(&mut ctx, completed));

        let refitted = source(&ctx, id);
        let edited = refitted.edited.as_ref().unwrap();
        assert!((edited.edits.time_ratio - 0.8).abs() < 1e-6);
        assert!(frames(edited.buffer.as_ref().unwrap(), 2).abs_diff(38_400) < 600);
        assert!((refitted.playback_bpm().unwrap() - 150.0).abs() < 1e-3);
    }

    #[test]
    fn refresh_skips_a_render_that_already_matches_the_tempo() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id, false);
        assert!(begin_refresh_render(&ctx, id).unwrap().is_none());
    }

    #[test]
    fn a_render_for_an_old_tempo_is_not_committed() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id, false);
        ctx.app_state.unrecorded().transport.bpm = 150.0;
        let pending = begin_refresh_render(&ctx, id).unwrap().unwrap();
        let completed = execute_render(pending, &|| false, &mut |_| {}).unwrap();

        ctx.app_state.unrecorded().transport.bpm = 160.0;
        assert!(!commit_render(&mut ctx, completed));
        let kept = source(&ctx, id).edited.as_ref().unwrap();
        assert!((kept.edits.time_ratio - 1.2).abs() < 1e-6);
    }

    #[test]
    fn a_render_that_ignores_the_tempo_survives_a_tempo_change() {
        let mut ctx = make_ctx();
        let id = ramp_source(&mut ctx);
        assert!(set_waveform_edits(&mut ctx, id, false, false, true).unwrap());
        let pending = begin_refresh_render(&ctx, id).unwrap().unwrap();
        let completed = execute_render(pending, &|| false, &mut |_| {}).unwrap();

        ctx.app_state.unrecorded().transport.bpm += 20.0;
        assert!(commit_render(&mut ctx, completed));
    }

    #[test]
    fn a_tempo_change_cancels_a_running_stretch_render() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id, false);
        ctx.app_state.unrecorded().transport.bpm = 150.0;
        let pending = begin_refresh_render(&ctx, id).unwrap().unwrap();
        let running = pending.track();
        assert_eq!(cancel_stale_renders(&ctx), 0);
        assert!(!running.is_stale());

        ctx.app_state.unrecorded().transport.bpm = 160.0;
        assert_eq!(cancel_stale_renders(&ctx), 1);
        assert!(running.is_stale());
    }

    #[test]
    fn undo_cancels_a_render_of_the_undone_edit() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id, false);
        assert!(set_waveform_edits(&mut ctx, id, true, false, false).unwrap());
        let pending = begin_refresh_render(&ctx, id).unwrap().unwrap();
        let running = pending.track();

        // Undo brings back the fitted render: nothing needs rendering, yet the normalize
        // render in flight is stale.
        undo(&mut ctx).unwrap();
        assert!(sources_needing_render(&ctx).is_empty());
        assert_eq!(cancel_stale_renders(&ctx), 1);
        assert!(running.is_stale());
    }

    #[test]
    fn a_render_stops_once_it_goes_stale() {
        let mut ctx = make_ctx();
        let id = long_source(&mut ctx, 70.0);
        Arc::make_mut(&mut ctx.app_state.unrecorded().asset_library.source_map[id]).original_bpm =
            Some(120.0);
        ctx.app_state.unrecorded().transport.bpm = 100.0;
        let pending = begin_fit_to_tempo(&ctx, id, false).unwrap();

        // The tempo changes while the render runs; only the stale check can stop it.
        let mut cancelled = 0;
        let result = execute_render(pending, &|| false, &mut |fraction| {
            if fraction > 0.0 && cancelled == 0 {
                ctx.app_state.unrecorded().transport.bpm = 90.0;
                cancelled = cancel_stale_renders(&ctx);
            }
        });
        assert_eq!(cancelled, 1);
        assert!(result.is_err());
    }

    #[test]
    fn a_long_source_renders_to_the_exact_stretched_length() {
        let mut ctx = make_ctx();
        let id = long_source(&mut ctx, 70.0);
        Arc::make_mut(&mut ctx.app_state.unrecorded().asset_library.source_map[id]).original_bpm =
            Some(120.0);
        ctx.app_state.unrecorded().transport.bpm = 100.0;
        fit(&mut ctx, id, false);
        let edited = source(&ctx, id).edited.as_ref().unwrap();
        let expected = (70.0 * 48_000.0 * 1.2_f64).round() as usize;
        let rendered = frames(edited.buffer.as_ref().unwrap(), 2);
        // Chunked renders are exact; a single-thread pool renders in one pass, within 1%.
        assert!(
            rendered.abs_diff(expected) <= expected / 100,
            "{rendered} of {expected}"
        );
    }

    /// A stereo 220 Hz source of `seconds` at 48 kHz.
    fn long_source(ctx: &mut DawContext, seconds: f64) -> AudioSourceId {
        let frames = (seconds * 48_000.0) as usize;
        let samples: Vec<f32> = (0..frames)
            .flat_map(|frame| {
                let value = (frame as f32 * 220.0 * TAU / 48_000.0).sin() * 0.5;
                [value, value]
            })
            .collect();
        let bytes: &[u8] = bytemuck::cast_slice(&samples);
        let mut map = memmap2::MmapOptions::new()
            .len(bytes.len())
            .map_anon()
            .unwrap();
        map.copy_from_slice(bytes);
        let buffer = Arc::new(map.make_read_only().unwrap());
        ctx.app_state
            .unrecorded()
            .asset_library
            .source_map
            .insert_with_key(|id| {
                Arc::new(AudioWaveform {
                    id: Some(id),
                    buffer: Some(buffer),
                    sample_rate: 48_000,
                    channels: 2,
                    duration: seconds,
                    ..AudioWaveform::default()
                })
            })
    }

    /// A source whose left channel counts 0, 1, 2 ... and right channel is its negative.
    fn ramp_source(ctx: &mut DawContext) -> AudioSourceId {
        let samples: Vec<f32> = (0..4_800)
            .flat_map(|frame| {
                let value = frame as f32 / 4_800.0;
                [value, -value]
            })
            .collect();
        let bytes: &[u8] = bytemuck::cast_slice(&samples);
        let mut map = memmap2::MmapOptions::new()
            .len(bytes.len())
            .map_anon()
            .unwrap();
        map.copy_from_slice(bytes);
        let buffer = Arc::new(map.make_read_only().unwrap());
        ctx.app_state
            .unrecorded()
            .asset_library
            .source_map
            .insert_with_key(|id| {
                Arc::new(AudioWaveform {
                    id: Some(id),
                    buffer: Some(buffer),
                    sample_rate: 48_000,
                    channels: 2,
                    ..AudioWaveform::default()
                })
            })
    }

    fn rendered(ctx: &DawContext, id: AudioSourceId) -> Vec<f32> {
        let buffer = source(ctx, id)
            .edited
            .as_ref()
            .unwrap()
            .buffer
            .clone()
            .unwrap();
        bytemuck::cast_slice::<u8, f32>(&buffer[..]).to_vec()
    }

    fn refresh(ctx: &mut DawContext, id: AudioSourceId) {
        let pending = begin_refresh_render(ctx, id).unwrap().unwrap();
        let completed = execute_render(pending, &|| false, &mut |_| {}).unwrap();
        assert!(commit_render(ctx, completed));
    }

    #[test]
    fn reverse_invert_and_normalize_render_without_stretching() {
        let mut ctx = make_ctx();
        let id = ramp_source(&mut ctx);
        assert!(set_waveform_edits(&mut ctx, id, true, true, true).unwrap());
        refresh(&mut ctx, id);

        let output = rendered(&ctx, id);
        assert_eq!(output.len(), 4_800 * 2);
        // Reversed: the last frame first. Inverted: left becomes negative.
        let last = 4_799.0 / 4_800.0;
        assert_eq!(&output[..2], &[-last, last]);
        assert_eq!(&output[output.len() - 2..], &[-0.0, 0.0]);
        let waveform = source(&ctx, id);
        assert!((waveform.playback_gain().get() - 1.0 / last).abs() < 1e-4);
        assert!(waveform.normalized);
    }

    #[test]
    fn edits_are_undoable_and_drop_the_stale_render() {
        let mut ctx = make_ctx();
        let id = ramp_source(&mut ctx);
        assert!(set_waveform_edits(&mut ctx, id, false, false, true).unwrap());
        refresh(&mut ctx, id);
        assert!(set_waveform_edits(&mut ctx, id, false, true, true).unwrap());
        assert!(source(&ctx, id).edited.as_ref().unwrap().buffer.is_none());

        undo(&mut ctx).unwrap();
        let edits = &source(&ctx, id).edited.as_ref().unwrap().edits;
        assert!(edits.reverse && !edits.invert);
        undo(&mut ctx).unwrap();
        assert!(source(&ctx, id).edited.is_none());
        assert!(!set_waveform_edits(&mut ctx, id, false, false, false).unwrap());
    }

    /// A one-second stereo 440 Hz sine source.
    fn sine_source(ctx: &mut DawContext) -> AudioSourceId {
        let samples: Vec<f32> = (0..48_000)
            .flat_map(|frame| {
                let value = (frame as f32 * 440.0 * TAU / 48_000.0).sin() * 0.5;
                [value, value]
            })
            .collect();
        let bytes: &[u8] = bytemuck::cast_slice(&samples);
        let mut map = memmap2::MmapOptions::new()
            .len(bytes.len())
            .map_anon()
            .unwrap();
        map.copy_from_slice(bytes);
        let buffer = Arc::new(map.make_read_only().unwrap());
        ctx.app_state
            .unrecorded()
            .asset_library
            .source_map
            .insert_with_key(|id| {
                Arc::new(AudioWaveform {
                    id: Some(id),
                    buffer: Some(buffer),
                    sample_rate: 48_000,
                    channels: 2,
                    ..AudioWaveform::default()
                })
            })
    }

    /// Rising zero crossings of the left channel in the middle half second.
    fn middle_crossings(interleaved: &[f32]) -> usize {
        let left: Vec<f32> = interleaved.iter().step_by(2).copied().collect();
        left[12_000..36_000]
            .windows(2)
            .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
            .count()
    }

    #[test]
    fn pitch_edit_renders_and_is_undoable() {
        let mut ctx = make_ctx();
        let id = sine_source(&mut ctx);
        assert!(set_waveform_pitch(&mut ctx, id, 1200.0, false).unwrap());
        refresh(&mut ctx, id);

        let output = rendered(&ctx, id);
        let frames = output.len() / 2;
        assert!(frames.abs_diff(48_000) <= 480, "{frames} frames");
        // An octave up doubles the 220 crossings of 440 Hz over half a second.
        let crossings = middle_crossings(&output);
        assert!((400..=480).contains(&crossings), "{crossings} crossings");

        assert!(set_waveform_pitch(&mut ctx, id, 10_000.0, true).unwrap());
        let edits = &source(&ctx, id).edited.as_ref().unwrap().edits;
        assert_eq!(edits.pitch_semitones, 24.0);
        assert!(edits.preserve_formants);
        assert!(set_waveform_pitch(&mut ctx, id, f32::NAN, false).is_err());

        undo(&mut ctx).unwrap();
        let edits = &source(&ctx, id).edited.as_ref().unwrap().edits;
        assert_eq!(edits.pitch_semitones, 12.0);
        undo(&mut ctx).unwrap();
        assert!(source(&ctx, id).edited.is_none());
    }

    #[test]
    fn realtime_pitch_plays_live_and_keeps_the_other_edits_rendered() {
        let mut ctx = make_ctx();
        let id = sine_source(&mut ctx);
        assert!(!set_waveform_realtime(&mut ctx, id, true).unwrap());
        assert!(set_waveform_edits(&mut ctx, id, false, false, true).unwrap());
        refresh(&mut ctx, id);
        let reversed = rendered(&ctx, id);

        // The pitch plays live: nothing renders, and the reverse render stays loaded.
        assert!(!set_waveform_pitch(&mut ctx, id, 700.0, true).unwrap());
        assert_eq!(rendered(&ctx, id), reversed);
        assert!(sources_needing_render(&ctx).is_empty());
        let (scale, formants) = source(&ctx, id).realtime_pitch().unwrap();
        assert!((scale - 2_f64.powf(7.0 / 12.0)).abs() < 1e-9);
        assert!(formants);

        // Offline, the pitch joins the render; the original plays until it arrives.
        assert!(set_waveform_realtime(&mut ctx, id, false).unwrap());
        assert!(source(&ctx, id).edited.as_ref().unwrap().buffer.is_none());
        assert_eq!(source(&ctx, id).realtime_pitch(), None);
        refresh(&mut ctx, id);
        assert_ne!(rendered(&ctx, id), reversed);

        undo(&mut ctx).unwrap();
        assert!(source(&ctx, id).edited.as_ref().unwrap().edits.realtime);
        assert!(!set_waveform_realtime(&mut ctx, id, true).unwrap());
    }

    #[test]
    fn realtime_fit_sets_the_tempo_without_rendering() {
        let (mut ctx, id) = setup();
        assert!(!set_waveform_realtime(&mut ctx, id, true).unwrap());
        assert!(begin_fit_to_tempo(&ctx, id, true).is_err());
        fit(&mut ctx, id, false);
        let waveform = source(&ctx, id);
        assert_eq!(waveform.sample_mode, AudioSampleMode::Stretch);
        assert!(waveform.edited.as_ref().unwrap().buffer.is_none());
        // Playback stretches 120 BPM audio to the 100 BPM project live.
        assert!((waveform.tempo_rate(100.0) - 100.0 / 120.0).abs() < 1e-6);

        // Tempo changes need no render either.
        ctx.app_state.unrecorded().transport.bpm = 150.0;
        assert!(sources_needing_render(&ctx).is_empty());
    }

    #[test]
    fn leaving_stretch_mode_drops_the_tempo_fit() {
        let (mut ctx, id) = setup();
        fit(&mut ctx, id, false);
        assert!(!set_sample_mode(&mut ctx, id, AudioSampleMode::Resampled).unwrap());
        let waveform = source(&ctx, id);
        assert_eq!(waveform.sample_mode, AudioSampleMode::Resampled);
        assert!(waveform.edited.is_none());

        undo(&mut ctx).unwrap();
        assert_eq!(source(&ctx, id).sample_mode, AudioSampleMode::Stretch);
        assert!(source(&ctx, id).edited.as_ref().unwrap().buffer.is_some());
    }

    #[test]
    fn stretch_without_a_detected_tempo_anchors_to_the_project_tempo() {
        let mut ctx = make_ctx();
        ctx.app_state.unrecorded().transport.bpm = 157.0;
        let id = add_dc_audio_source(&mut ctx);

        // Entering Stretch at 157 BPM: the audio plays as placed.
        assert!(!set_sample_mode(&mut ctx, id, AudioSampleMode::Stretch).unwrap());
        assert_eq!(source(&ctx, id).original_bpm, Some(157.0));
        assert_eq!(source(&ctx, id).tempo_rate(157.0), 1.0);

        // Raising the tempo to 160 stretches by 160/157.
        ctx.app_state.unrecorded().transport.bpm = 160.0;
        let rate = source(&ctx, id).tempo_rate(160.0);
        assert!((rate - 160.0 / 157.0).abs() < 1e-9, "rate {rate}");
        assert_eq!(sources_needing_render(&ctx), vec![id]);
        refresh(&mut ctx, id);
        let edited = source(&ctx, id).edited.as_ref().unwrap();
        assert!((edited.edits.time_ratio - 157.0 / 160.0).abs() < 1e-6);

        // Back to Default forgets the anchor; Stretch again anchors to the tempo then.
        assert!(!set_sample_mode(&mut ctx, id, AudioSampleMode::Default).unwrap());
        assert_eq!(source(&ctx, id).original_bpm, None);
        assert!(source(&ctx, id).edited.is_none());
        set_sample_mode(&mut ctx, id, AudioSampleMode::Stretch).unwrap();
        assert_eq!(source(&ctx, id).original_bpm, Some(160.0));
        undo(&mut ctx).unwrap();
        assert_eq!(source(&ctx, id).original_bpm, None);
    }

    /// A 120 BPM project with one clip of an undetected source on a new audio track.
    fn clip_setup() -> (DawContext, AudioSourceId, TrackId, ClipId) {
        clip_setup_at(0)
    }

    fn clip_setup_at(start_tick: u32) -> (DawContext, AudioSourceId, TrackId, ClipId) {
        let mut ctx = make_ctx();
        ctx.app_state.unrecorded().transport.bpm = 120.0;
        let source = add_dc_audio_source(&mut ctx);
        let track = ctx.app_state.unrecorded().add_new_audio_track().id;
        let clip = ctx
            .app_state
            .unrecorded()
            .create_new_clip(
                Some(source.to_u64()),
                ClipSourceType::Audio,
                track,
                start_tick,
            )
            .unwrap()
            .id;
        (ctx, source, track, clip)
    }

    /// Start tick, length in ticks and content offset in project samples of an audio clip.
    fn span(ctx: &DawContext, clip: ClipId) -> (u64, u64, u64) {
        let app = &ctx.app_state;
        let (bpm, rate) = (app.transport.bpm, app.audio_config.sample_rate);
        let time = &app.clips_pool[clip].time;
        assert!(
            matches!(
                time,
                ClipTimeUnit::Audio { .. } | ClipTimeUnit::TempoAudio { .. }
            ),
            "not an audio clip"
        );
        (
            time.start_time_raw(),
            ClipTimeUnit::samples_to_ticks(time.loop_length_samples(bpm, rate), bpm, rate),
            time.offset_start_samples(bpm, rate),
        )
    }

    fn clip_source(ctx: &DawContext, clip: ClipId) -> AudioSourceId {
        match ctx.app_state.clips_pool[clip].source {
            Some(DawSource::Audio(source)) => source,
            _ => panic!("not an audio clip"),
        }
    }

    /// Clip length and content offset in samples at the project tempo.
    fn samples(ctx: &DawContext, clip: ClipId) -> (u64, u64) {
        let app = &ctx.app_state;
        let (bpm, rate) = (app.transport.bpm, app.audio_config.sample_rate);
        let time = &app.clips_pool[clip].time;
        (
            time.loop_length_samples(bpm, rate),
            time.offset_start_samples(bpm, rate),
        )
    }

    #[test]
    fn tempo_changes_rescale_clips_of_tempo_following_sources() {
        let (mut ctx, source, track, clip) = clip_setup();
        set_sample_mode(&mut ctx, source, AudioSampleMode::Stretch).unwrap();
        // A plain resize leaves a second of space past the one-second audio.
        let (_, length, _) = span(&ctx, clip);
        batch_resize_clips(
            &mut ctx,
            track,
            vec![clip],
            ResizeEdge::Right,
            length as i64,
            false,
        )
        .unwrap();
        let (start, ticks, _) = span(&ctx, clip);
        let (before, _) = samples(&ctx, clip);
        assert_eq!(before, 96_000);

        // Twice the tempo: the audio plays in half the time, and so does the extra space.
        set_bpm(&mut ctx, 240.0).unwrap();
        assert_eq!(samples(&ctx, clip).0, 48_000);
        let (new_start, new_ticks, _) = span(&ctx, clip);
        assert_eq!(new_start, start);
        assert!(new_ticks.abs_diff(ticks) <= 1, "{new_ticks} vs {ticks}");

        undo(&mut ctx).unwrap();
        assert_eq!(ctx.app_state.transport.bpm, 120.0);
        assert_eq!(samples(&ctx, clip).0, before);
        redo(&mut ctx).unwrap();
        assert_eq!(samples(&ctx, clip).0, 48_000);
    }

    #[test]
    fn a_tempo_drag_undoes_to_the_clips_from_before_it() {
        let (mut ctx, source, _, clip) = clip_setup();
        set_sample_mode(&mut ctx, source, AudioSampleMode::Resampled).unwrap();
        let before = samples(&ctx, clip);

        for bpm in [130.0, 150.0, 180.0] {
            set_bpm(&mut ctx, bpm).unwrap();
        }
        assert!(samples(&ctx, clip).0.abs_diff(32_000) <= 1);

        while ctx.app_state.transport.bpm != 120.0 {
            undo(&mut ctx).unwrap();
        }
        assert_eq!(samples(&ctx, clip), before);
    }

    #[test]
    fn tempo_changes_leave_clips_of_other_sources_alone() {
        let (mut ctx, _, _, clip) = clip_setup();
        let before = samples(&ctx, clip);
        set_bpm(&mut ctx, 240.0).unwrap();
        assert_eq!(samples(&ctx, clip), before);
    }

    #[test]
    fn detecting_the_source_tempo_rescales_stretched_clips() {
        let (mut ctx, source, _, clip) = clip_setup();
        set_sample_mode(&mut ctx, source, AudioSampleMode::Stretch).unwrap();
        let before = samples(&ctx, clip);

        // Detected at 240 BPM, the audio plays at half speed in the 120 BPM project.
        assert!(commit_beat_grid(
            &mut ctx,
            source,
            BeatGrid {
                bpm: 240.0,
                confidence: 1.0,
                beats: vec![0.0, 0.25],
                downbeats: vec![0.0],
            },
        ));
        assert_eq!(samples(&ctx, clip).0, before.0 * 2);

        undo(&mut ctx).unwrap();
        assert_eq!(samples(&ctx, clip), before);
    }

    #[test]
    fn stretch_mode_resize_stretches_the_audio() {
        let (mut ctx, _, track, clip) = clip_setup();
        let (start, length, _) = span(&ctx, clip);

        batch_resize_clips(
            &mut ctx,
            track,
            vec![clip],
            ResizeEdge::Right,
            length as i64 / 2,
            true,
        )
        .unwrap();

        // 1.5x as long: the source now plays at 120/180 of its speed, pitch kept.
        let (new_start, new_length, _) = span(&ctx, clip);
        assert_eq!(new_start, start);
        assert!(new_length.abs_diff(length * 3 / 2) <= 1, "{new_length}");
        let waveform = source(&ctx, clip_source(&ctx, clip));
        assert_eq!(waveform.sample_mode, AudioSampleMode::Stretch);
        assert!((waveform.original_bpm.unwrap() - 180.0).abs() < 1e-3);
        assert!((waveform.tempo_rate(120.0) - 2.0 / 3.0).abs() < 1e-6);

        // One undo restores the length, the mode and the unknown tempo.
        undo(&mut ctx).unwrap();
        assert_eq!(span(&ctx, clip).1, length);
        let waveform = source(&ctx, clip_source(&ctx, clip));
        assert_eq!(waveform.sample_mode, AudioSampleMode::Default);
        assert_eq!(waveform.original_bpm, None);
    }

    #[test]
    fn left_edge_stretch_keeps_the_end_in_place() {
        let (mut ctx, _, track, clip) = clip_setup_at(96_000);
        let (start, length, _) = span(&ctx, clip);
        let end = start + length;

        batch_resize_clips(
            &mut ctx,
            track,
            vec![clip],
            ResizeEdge::Left,
            -(length as i64 / 2),
            true,
        )
        .unwrap();

        let (new_start, new_length, _) = span(&ctx, clip);
        assert!((new_start + new_length).abs_diff(end) <= 1);
        assert!(new_length.abs_diff(length * 3 / 2) <= 1);
    }

    #[test]
    fn stretching_a_shared_source_makes_the_clip_unique() {
        let (mut ctx, source_id, track, clip) = clip_setup();
        let (_, length, _) = span(&ctx, clip);
        let other = ctx
            .app_state
            .unrecorded()
            .create_new_clip(
                Some(source_id.to_u64()),
                ClipSourceType::Audio,
                track,
                100_000,
            )
            .unwrap()
            .id;

        batch_resize_clips(
            &mut ctx,
            track,
            vec![clip],
            ResizeEdge::Right,
            length as i64,
            true,
        )
        .unwrap();

        assert_ne!(clip_source(&ctx, clip), source_id);
        assert_eq!(clip_source(&ctx, other), source_id);
        assert_eq!(span(&ctx, other).1, length);
        let original = &ctx.app_state.asset_library.source_map[source_id];
        assert_eq!(original.sample_mode, AudioSampleMode::Default);
    }

    #[test]
    fn resize_trims_when_stretching_is_off() {
        let (mut ctx, source_id, track, clip) = clip_setup();
        let (_, length, _) = span(&ctx, clip);
        batch_resize_clips(
            &mut ctx,
            track,
            vec![clip],
            ResizeEdge::Right,
            -(length as i64 / 2),
            false,
        )
        .unwrap();
        assert!(span(&ctx, clip).1.abs_diff(length / 2) <= 1);
        let waveform = source(&ctx, source_id);
        assert_eq!(waveform.sample_mode, AudioSampleMode::Default);
        assert_eq!(waveform.original_bpm, None);
    }

    #[test]
    fn stretch_mode_resize_to_the_same_length_changes_nothing() {
        let (mut ctx, source_id, track, clip) = clip_setup();
        let (start, length, offset) = span(&ctx, clip);

        let resized = resize_clip(
            &mut ctx,
            track,
            clip,
            ResizeEdge::Right,
            start + length,
            true,
        )
        .unwrap();

        assert_eq!(resized.id, clip);
        assert_eq!(span(&ctx, clip), (start, length, offset));
        assert_eq!(
            source(&ctx, source_id).sample_mode,
            AudioSampleMode::Default
        );
    }

    #[test]
    fn source_without_edits_needs_no_render() {
        let (ctx, id) = setup();
        assert!(begin_refresh_render(&ctx, id).unwrap().is_none());
        assert!(sources_needing_render(&ctx).is_empty());
    }
}
