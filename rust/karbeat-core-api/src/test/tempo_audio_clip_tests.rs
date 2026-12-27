//! Clips of tempo-following audio, which count their content in subticks, through the API.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test fixtures fail immediately"
)]
mod tests {
    use karbeat_audio::context::DawContext;
    use karbeat_core::{
        core::project::{
            AudioSourceId, EnvelopePoint, GainEnvelope,
            clip::{ClipSourceType, ClipTimeUnit, ResizeEdge, SUBTICKS_PER_TICK},
            track::audio_waveform::AudioSampleMode,
        },
        shared::id::{ClipId, TrackId},
    };
    use karbeat_utils::audio::Linear;

    use crate::clip_api::{batch_resize_clips, set_clip_envelope, slice_clip};
    use crate::test::helpers::{add_dc_audio_source, make_ctx};
    use crate::{audio_analysis_api::set_sample_mode, redo, transport_api::set_bpm, undo};

    const S: u64 = SUBTICKS_PER_TICK;

    /// A 120 BPM project with a one-second clip of a source in `mode`, placed at beat 2.
    fn setup(mode: AudioSampleMode) -> (DawContext, AudioSourceId, TrackId, ClipId) {
        let mut ctx = make_ctx();
        ctx.app_state.unrecorded().transport.bpm = 120.0;
        ctx.app_state.unrecorded().audio_config.sample_rate = 48_000;
        let source = add_dc_audio_source(&mut ctx);
        let track = ctx.app_state.unrecorded().add_new_audio_track().id;
        let clip = ctx
            .app_state
            .unrecorded()
            .create_new_clip(Some(source.to_u64()), ClipSourceType::Audio, track, 960)
            .unwrap()
            .id;
        if mode != AudioSampleMode::Default {
            set_sample_mode(&mut ctx, source, mode).unwrap();
        }
        (ctx, source, track, clip)
    }

    fn time(ctx: &DawContext, clip: ClipId) -> ClipTimeUnit {
        ctx.app_state.clips_pool[clip].time.clone()
    }

    #[test]
    fn entering_a_tempo_following_mode_moves_clips_into_subticks_undoably() {
        for mode in [AudioSampleMode::Stretch, AudioSampleMode::Resampled] {
            let (mut ctx, _, _, clip) = setup(mode);
            // Anchored at the project tempo: one second is two beats.
            assert_eq!(
                time(&ctx, clip),
                ClipTimeUnit::TempoAudio {
                    start_tick: 960,
                    loop_length: 1_920 * S,
                    offset_start: 0,
                },
                "{mode:?}"
            );
            undo(&mut ctx).unwrap();
            assert_eq!(
                time(&ctx, clip),
                ClipTimeUnit::Audio {
                    start_tick: 960,
                    loop_length: 48_000,
                    offset_start: 0,
                }
            );
            redo(&mut ctx).unwrap();
            assert!(time(&ctx, clip).follows_tempo());
        }
    }

    #[test]
    fn leaving_a_tempo_following_mode_moves_clips_back_into_samples() {
        let (mut ctx, source, _, clip) = setup(AudioSampleMode::Stretch);
        set_sample_mode(&mut ctx, source, AudioSampleMode::Default).unwrap();
        assert_eq!(
            time(&ctx, clip),
            ClipTimeUnit::Audio {
                start_tick: 960,
                loop_length: 48_000,
                offset_start: 0,
            }
        );
        // Between the two tempo-following modes the unit stays.
        set_sample_mode(&mut ctx, source, AudioSampleMode::Stretch).unwrap();
        set_sample_mode(&mut ctx, source, AudioSampleMode::Resampled).unwrap();
        assert_eq!(time(&ctx, clip).loop_length_raw(), 1_920 * S);
    }

    #[test]
    fn a_tempo_change_keeps_tempo_audio_as_stored_and_undoes_cleanly() {
        let (mut ctx, _, _, clip) = setup(AudioSampleMode::Stretch);
        let before = time(&ctx, clip);
        // Nothing to rescale: the clip already counts the tempo's own units.
        assert!(!set_bpm(&mut ctx, 60.0).unwrap());
        assert_eq!(time(&ctx, clip), before);
        assert_eq!(time(&ctx, clip).loop_length_samples(60.0, 48_000), 96_000);
        undo(&mut ctx).unwrap();
        assert_eq!(ctx.app_state.transport.bpm, 120.0);
        assert_eq!(time(&ctx, clip), before);
    }

    #[test]
    fn a_tempo_change_with_a_mixed_project_rescales_nothing() {
        let (mut ctx, _, track, stretched) = setup(AudioSampleMode::Stretch);
        let other = add_dc_audio_source(&mut ctx);
        let plain = ctx
            .app_state
            .unrecorded()
            .create_new_clip(Some(other.to_u64()), ClipSourceType::Audio, track, 96_000)
            .unwrap()
            .id;
        let (stretched_before, plain_before) = (time(&ctx, stretched), time(&ctx, plain));
        assert!(!set_bpm(&mut ctx, 150.0).unwrap());
        assert_eq!(time(&ctx, stretched), stretched_before);
        assert_eq!(time(&ctx, plain), plain_before);
    }

    #[test]
    fn stretching_tempo_audio_scales_its_subticks() {
        let (mut ctx, _, track, clip) = setup(AudioSampleMode::Stretch);
        batch_resize_clips(&mut ctx, track, vec![clip], ResizeEdge::Right, 960, true).unwrap();
        assert_eq!(
            time(&ctx, clip),
            ClipTimeUnit::TempoAudio {
                start_tick: 960,
                loop_length: 2_880 * S,
                offset_start: 0,
            }
        );
        undo(&mut ctx).unwrap();
        assert_eq!(time(&ctx, clip).loop_length_raw(), 1_920 * S);
    }

    #[test]
    fn stretching_tempo_audio_from_the_left_keeps_its_end() {
        let (mut ctx, _, track, clip) = setup(AudioSampleMode::Stretch);
        batch_resize_clips(&mut ctx, track, vec![clip], ResizeEdge::Left, -480, true).unwrap();
        let stretched = time(&ctx, clip);
        assert_eq!(stretched.start_time_raw(), 480);
        assert_eq!(
            stretched.start_time_raw() * S + stretched.loop_length_raw(),
            (960 + 1_920) * S
        );
    }

    #[test]
    fn stretching_audio_keeping_its_speed_moves_it_into_subticks() {
        let (mut ctx, _, track, clip) = setup(AudioSampleMode::Default);
        batch_resize_clips(&mut ctx, track, vec![clip], ResizeEdge::Right, 960, true).unwrap();
        assert_eq!(
            time(&ctx, clip),
            ClipTimeUnit::TempoAudio {
                start_tick: 960,
                loop_length: 2_880 * S,
                offset_start: 0,
            }
        );
        undo(&mut ctx).unwrap();
        assert!(matches!(time(&ctx, clip), ClipTimeUnit::Audio { .. }));
    }

    #[test]
    fn slicing_tempo_audio_keeps_both_halves_in_subticks_and_the_envelope_in_place() {
        let (mut ctx, _, track, clip) = setup(AudioSampleMode::Stretch);
        let envelope = GainEnvelope {
            points: vec![EnvelopePoint {
                position: 1_000 * S,
                gain: Linear::new(0.5),
                ..EnvelopePoint::default()
            }],
            ..GainEnvelope::default()
        };
        set_clip_envelope(&mut ctx, clip, envelope.clone()).unwrap();
        let (left, right) = slice_clip(&mut ctx, track, clip, 1_920).unwrap();
        assert_eq!(left.time.loop_length_raw(), 960 * S);
        assert_eq!(right.time.offset_start_raw(), 960 * S);
        assert_eq!(right.time.loop_length_raw(), 960 * S);
        // Envelope points count the content, so the right half still finds its point.
        assert_eq!(right.envelope.as_deref(), Some(&envelope));
    }
}
