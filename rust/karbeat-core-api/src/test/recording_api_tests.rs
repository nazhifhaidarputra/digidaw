//! Tests for turning recorded takes into clips.

#[cfg(test)]
mod tests {
    use crate as api;
    use crate::{audio_waveform_api, recording_api, test::helpers::make_seeded_ctx, track_api};
    use karbeat_audio::midi::{RecordedMidi, RecordedMidiNote};
    use karbeat_audio::recording::RecordedMidiTake;
    use karbeat_audio::recording::RecordedTake;
    use karbeat_core::core::project::track::controller_lane::{
        ControllerLane, ControllerPoint, ControllerShape, ControllerTarget,
    };
    use karbeat_core::{
        core::project::{DawSource, TrackInputSettings},
        shared::TrackId,
    };
    use karbeat_utils::types::NormalizedF32;

    use crate::test::helpers::make_ctx;
    use karbeat_audio::commands::AudioCommand;
    use karbeat_audio::context::DawContext;
    use std::iter::from_fn;

    /// A context whose audio commands queue up on the returned consumer, standing in for the
    /// engine.
    fn ctx_with_engine_queue() -> (DawContext, rtrb::Consumer<AudioCommand>) {
        let ctx = make_ctx();
        let (producer, consumer) = rtrb::RingBuffer::new(64);
        *ctx.command_sender.lock() = Some(producer);
        (ctx, consumer)
    }

    /// A finished take of `frames` stereo frames written to `dir`.
    fn recorded_take(dir: &tempfile::TempDir, track_id: TrackId, frames: u64) -> RecordedTake {
        let path = dir.path().join("Recording_2026-10-30T14-05-33+07-00.wav");
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 48_000,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut writer = hound::WavWriter::create(&path, spec).expect("take fixture");
        for _ in 0..frames * 2 {
            writer.write_sample(0.25_f32).expect("take sample");
        }
        writer.finalize().expect("take fixture");
        RecordedTake {
            track_id,
            path,
            name: "Recording_2026-10-30T14:05:33+07:00".into(),
            start_playhead_samples: 48_000,
            start_tick: 1_920,
            frames,
            sample_rate: 48_000,
        }
    }

    #[test]
    fn a_take_becomes_a_named_clip_where_it_started_and_undo_removes_it() {
        let mut ctx = make_ctx();
        ctx.app_state.unrecorded().transport.bpm = 120.0;
        ctx.app_state.unrecorded().audio_config.sample_rate = 48_000;
        ctx.audio_runtime_settings.write().requested_dsp.sample_rate = 48_000;
        let track = track_api::add_new_audio_track(&mut ctx);
        let dir = tempfile::tempdir().expect("temporary dir");
        let take = recorded_take(&dir, track.id, 24_000);

        let pending = recording_api::begin_take_import(&ctx, &take).expect("import begins");
        let completed = audio_waveform_api::execute_audio_import(pending).expect("decodes");
        let updated = recording_api::commit_take(&mut ctx, &take, completed).expect("commits");

        assert_eq!(updated.clips.len(), 1);
        let clip = &ctx.app_state.clips_pool[updated.clips[0]];
        assert_eq!(clip.name, "Recording_2026-10-30T14:05:33+07:00");
        // One second at 120 BPM is two beats of 960 ticks.
        assert_eq!(clip.time.start_time_raw(), 1_920);
        let Some(DawSource::Audio(source_id)) = clip.source else {
            panic!("a take is an audio clip");
        };
        assert_eq!(
            ctx.app_state.asset_library.source_map[source_id].name,
            "Recording_2026-10-30T14:05:33+07:00"
        );

        api::undo(&mut ctx).expect("the take can be undone");
        assert!(ctx.app_state.tracks[track.id].clips.is_empty());
    }

    #[test]
    fn a_take_that_never_played_adds_nothing() {
        let (mut ctx, mut engine) = ctx_with_engine_queue();
        let track = track_api::add_new_audio_track(&mut ctx);
        recording_api::start_track_recording(&mut ctx, track.id).expect("arms the track");
        assert_eq!(recording_api::recording_tracks(&ctx), vec![track.id]);
        assert!(recording_api::start_track_recording(&mut ctx, track.id).is_err());

        let finisher = recording_api::end_track_recording(&mut ctx, track.id).expect("ends");
        // The engine drops the take it never recorded into.
        drop(from_fn(|| engine.pop().ok()).collect::<Vec<_>>());
        assert_eq!(finisher.wait().expect("the writer finishes"), None);
        assert!(recording_api::recording_tracks(&ctx).is_empty());
        assert!(ctx.app_state.tracks[track.id].clips.is_empty());
    }

    #[test]
    fn arming_without_an_engine_leaves_no_take() {
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx);
        assert!(recording_api::start_track_recording(&mut ctx, track.id).is_err());
        assert!(recording_api::recording_tracks(&ctx).is_empty());
    }

    #[test]
    fn arming_an_audio_track_turns_the_input_on() {
        let (mut ctx, _engine) = ctx_with_engine_queue();
        let track = track_api::add_new_audio_track(&mut ctx);
        let started = recording_api::start_track_recording(&mut ctx, track.id).expect("arms");
        assert!(started.enabled_input);
        assert!(ctx.audio_runtime_settings.read().requested_input.enabled);
        let again = track_api::add_new_audio_track(&mut ctx);
        let second = recording_api::start_track_recording(&mut ctx, again.id).expect("arms");
        assert!(!second.enabled_input);
    }

    /// A MIDI take on `track_id` with a held chord under the pedal, starting on bar 2.
    fn midi_take(track_id: TrackId) -> RecordedMidiTake {
        let note = |key, start_tick, duration| RecordedMidiNote {
            key,
            velocity: 90,
            start_tick,
            duration,
        };
        RecordedMidiTake {
            track_id,
            name: "Recording".into(),
            midi: RecordedMidi {
                start_tick: 3_840,
                length_ticks: 5_000,
                notes: vec![note(64, 480, 240), note(60, 0, 960)],
                controller_lanes: vec![ControllerLane::new(
                    ControllerTarget::SUSTAIN,
                    vec![ControllerPoint {
                        tick: 0,
                        value: NormalizedF32::new(1.0),
                        shape: ControllerShape::Hold,
                    }],
                )],
            },
        }
    }

    #[test]
    fn a_midi_take_becomes_a_new_clip_and_pattern_in_one_undo_step() {
        let (mut ctx, _, midi, _) = make_seeded_ctx();
        let clips = ctx.app_state.tracks[midi].clips.len();
        let patterns = ctx.app_state.pattern_pool.len();
        let steps = ctx.history.undo_stack.len();

        let track = recording_api::commit_midi_take(&mut ctx, midi_take(midi)).expect("commits");
        assert_eq!(track.clips.len(), clips + 1);
        assert_eq!(ctx.history.undo_stack.len(), steps + 1);
        let clip = track
            .clips
            .iter()
            .map(|id| &ctx.app_state.clips_pool[*id])
            .find(|clip| clip.name == "Recording")
            .expect("the clip is named after the take");
        assert_eq!(clip.time.start_time_raw(), 3_840);
        assert_eq!(clip.time.loop_length_raw(), 5_000);
        let Some(DawSource::Midi(pattern_id)) = clip.source else {
            panic!("a MIDI take is a pattern clip");
        };
        let pattern = &ctx.app_state.pattern_pool[pattern_id];
        let notes: Vec<_> = pattern
            .notes
            .iter()
            .map(|note| (note.key, note.start_tick, note.duration, note.velocity))
            .collect();
        assert_eq!(notes, [(60, 0, 960, 90), (64, 480, 240, 90)]);
        assert!(pattern.controller_lane(ControllerTarget::SUSTAIN).is_some());

        api::undo(&mut ctx).expect("undo");
        assert_eq!(ctx.app_state.tracks[midi].clips.len(), clips);
        assert_eq!(ctx.app_state.pattern_pool.len(), patterns);
        api::redo(&mut ctx).expect("redo");
        assert_eq!(ctx.app_state.tracks[midi].clips.len(), clips + 1);
        assert_eq!(ctx.app_state.pattern_pool[pattern_id].notes.len(), 2);
    }

    #[test]
    fn a_midi_take_whose_track_is_gone_leaves_nothing_behind() {
        let mut ctx = make_ctx();
        let patterns = ctx.app_state.pattern_pool.len();
        assert!(recording_api::commit_midi_take(&mut ctx, midi_take(TrackId::from(99))).is_err());
        assert_eq!(ctx.app_state.pattern_pool.len(), patterns);
    }

    #[test]
    fn arming_a_midi_track_leaves_the_audio_input_off() {
        let (mut ctx, _, midi, _) = make_seeded_ctx();
        let (producer, mut engine) = rtrb::RingBuffer::new(64);
        *ctx.command_sender.lock() = Some(producer);
        let started = recording_api::start_track_recording(&mut ctx, midi).expect("arms");
        assert!(!started.enabled_input);
        assert!(!ctx.audio_runtime_settings.read().requested_input.enabled);
        assert_eq!(recording_api::recording_tracks(&ctx), vec![midi]);

        let finisher = recording_api::end_track_recording(&mut ctx, midi).expect("ends");
        drop(from_fn(|| engine.pop().ok()).collect::<Vec<_>>());
        assert_eq!(finisher.wait().expect("ends"), None, "nothing was played");
    }

    #[test]
    fn track_input_settings_apply_only_to_audio_tracks() {
        let mut ctx = make_ctx();
        let track = track_api::add_new_audio_track(&mut ctx);
        let input = TrackInputSettings {
            first_channel: 1,
            channels: 1,
            monitor: true,
        };
        let updated = track_api::set_track_input(&mut ctx, track.id, input).expect("sets input");
        assert_eq!(updated.input, input);
        let invalid = TrackInputSettings {
            channels: 3,
            ..input
        };
        assert!(track_api::set_track_input(&mut ctx, track.id, invalid).is_err());
    }
}
