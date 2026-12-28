//! Tests for `api::transport_api`

#[cfg(test)]
mod tests {
    use crate::test::helpers::make_ctx;
    use crate::transport_api;
    use karbeat_audio::engine::PlaybackMode;
    use karbeat_core::shared::id::{GeneratorId, PatternId};

    #[test]
    fn set_playing_no_stream_returns_ok() {
        let mut ctx = make_ctx();
        let result = transport_api::set_playing(&mut ctx, true);
        assert!(result.is_ok());
        let result = transport_api::set_playing(&mut ctx, false);
        assert!(result.is_ok());
    }

    #[test]
    fn set_playhead_no_stream_is_noop() {
        let mut ctx = make_ctx();
        transport_api::set_playhead(&mut ctx, 0);
        transport_api::set_playhead(&mut ctx, u32::MAX);
    }

    #[test]
    fn set_looping_no_stream_is_noop() {
        let mut ctx = make_ctx();
        transport_api::set_looping(&mut ctx, true);
        transport_api::set_looping(&mut ctx, false);
    }

    #[test]
    fn set_bpm_updates_transport_state() {
        let mut ctx = make_ctx();
        transport_api::set_bpm(&mut ctx, 140.0).unwrap();
        // AppState should be updated immediately (independent of ring buffer)
        assert_eq!(ctx.app_state.transport.bpm, 140.0);
    }

    #[test]
    fn set_bpm_zero_is_accepted_no_panic() {
        let mut ctx = make_ctx();
        transport_api::set_bpm(&mut ctx, 0.0).unwrap();
        assert_eq!(ctx.app_state.transport.bpm, 0.0);
    }

    #[test]
    fn set_bpm_negative_is_accepted_no_panic() {
        // The API layer does not validate this and passes it through
        let mut ctx = make_ctx();
        transport_api::set_bpm(&mut ctx, -10.0).unwrap();
        assert_eq!(ctx.app_state.transport.bpm, -10.0);
    }

    #[test]
    fn set_bpm_rejects_non_finite_values() {
        let mut ctx = make_ctx();
        transport_api::set_bpm(&mut ctx, 120.0).unwrap();
        assert!(transport_api::set_bpm(&mut ctx, f32::NAN).is_err());
        assert!(transport_api::set_bpm(&mut ctx, f32::INFINITY).is_err());
        assert_eq!(ctx.app_state.transport.bpm, 120.0);
    }

    #[test]
    fn stop_song_playback_no_stream_is_noop() {
        let mut ctx = make_ctx();
        transport_api::stop_song_playback(&mut ctx);
    }

    #[test]
    fn toggle_pattern_playback_no_stream_is_noop() {
        let mut ctx = make_ctx();
        let pat_id = PatternId::from(1);
        let gen_id = GeneratorId::from(1);
        transport_api::toggle_pattern_playback(&mut ctx, pat_id, gen_id);
    }

    #[test]
    fn toggle_playing_with_playback_no_stream_is_noop() {
        let mut ctx = make_ctx();
        transport_api::toggle_playing_with_playback(&mut ctx, PlaybackMode::Song);
    }

    #[test]
    fn switch_pattern_generator_no_stream_is_noop() {
        let mut ctx = make_ctx();
        let gen_id = GeneratorId::from(1);
        transport_api::switch_pattern_generator(&mut ctx, gen_id);
    }
}
