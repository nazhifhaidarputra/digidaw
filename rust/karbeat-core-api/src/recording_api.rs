//! Recording device input to audio clips and live MIDI to MIDI clips.
//!
//! A take starts armed: its file and writer exist, and the engine records into it once the
//! song plays. Ending it waits for the writer, then the file is imported like any audio source
//! and placed as a clip where the take started, as one undoable step. A MIDI take has no file:
//! its notes and controller lanes become a new pattern instead.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use karbeat_audio::{
    commands::AudioCommand,
    context::DawContext,
    engine::{InputSource, RecordTake},
    midi::RecordedMidiNote,
    recording::{RecordedMidiTake, RecordedTake, TakeClocks, TakeFinisher, TakeRequest},
};
use karbeat_core::core::{
    history::actions::{Batch, ClipEditRecorder, PatternsAdded},
    project::{AudioTrack, ClipSourceType, Note, Pattern, TrackType},
};
use karbeat_core::shared::id::*;
use karbeat_host::retire::Retiree;

use crate::{
    audio_settings_api::select_input,
    audio_waveform_api::{self, CompletedAudioImport, PendingAudioImport},
};

/// Name of a take recorded at `now`: `Recording_` and the local time with its UTC offset, such as
/// `Recording_2026-10-30T14:05:33+07:00`.
pub fn take_name(now: &jiff::Zoned) -> String {
    format!("Recording_{}", now.strftime("%Y-%m-%dT%H:%M:%S%:z"))
}

/// File name of a take called `name`, without the colons some file systems reject.
fn take_file_stem(name: &str) -> String {
    name.replace(':', "-")
}

/// How a take started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartedTake {
    /// Whether the device input was off and had to be turned on, restarting the audio stream.
    pub enabled_input: bool,
}

/// Undo step of a MIDI take.
const RECORD_MIDI: &str = "Record MIDI";

/// Arms `track_id` to record once the song plays: its device input on an audio track, and live
/// MIDI on a MIDI track.
///
/// The take's WAV file goes in the project's session folder, so saving the project packs it.
/// Turns the device input on when it is off.
pub fn start_track_recording(
    ctx: &mut DawContext,
    track_id: TrackId,
) -> anyhow::Result<StartedTake> {
    let track = ctx
        .app_state
        .tracks
        .get(track_id)
        .ok_or_else(|| anyhow::anyhow!("Track not found"))?;
    if track.track_type == TrackType::Midi {
        start_midi_recording(ctx, track_id)?;
        return Ok(StartedTake {
            enabled_input: false,
        });
    }
    anyhow::ensure!(
        track.track_type == TrackType::Audio,
        "Only audio and MIDI tracks record"
    );
    let source = InputSource::from(&track.input);
    anyhow::ensure!(
        !ctx.recordings.lock().is_recording(track_id),
        "The track is already recording"
    );

    let requested_input = ctx.audio_runtime_settings.read().requested_input.clone();
    let enabled_input = !requested_input.enabled;
    if enabled_input {
        select_input(ctx, true, requested_input.device_id)?;
    }

    let name = take_name(&jiff::Zoned::now());
    let directory = ctx.app_state.asset_library.ensure_session_dir()?;
    let request = TakeRequest {
        track_id,
        source,
        sample_rate: ctx.audio_runtime_settings.read().requested_dsp.sample_rate,
        path: unique_take_path(&directory, &take_file_stem(&name)),
        name,
    };
    let clocks = TakeClocks {
        input: Arc::clone(&ctx.input_clock),
        output: Arc::clone(&ctx.output_clock),
    };
    let take = ctx.recordings.lock().begin(request, clocks)?;
    send_take(ctx, track_id, take)?;
    Ok(StartedTake { enabled_input })
}

/// Arms `track_id` to record the live MIDI played on it.
fn start_midi_recording(ctx: &mut DawContext, track_id: TrackId) -> anyhow::Result<()> {
    let sample_rate = ctx.audio_runtime_settings.read().requested_dsp.sample_rate;
    let take = ctx.recordings.lock().begin_midi(
        track_id,
        take_name(&jiff::Zoned::now()),
        sample_rate,
        Arc::clone(&ctx.output_clock),
    )?;
    send_take(ctx, track_id, take)
}

/// Hands `take` to the engine, and ends it when the engine cannot be reached.
fn send_take(
    ctx: &mut DawContext,
    track_id: TrackId,
    take: Retiree<RecordTake>,
) -> anyhow::Result<()> {
    if let Err(error) = ctx.send_audio_command(AudioCommand::StartRecordingTake(take)) {
        // The dropped take abandons its ring, which ends the writer.
        if let Some(finisher) = ctx.recordings.lock().finish(track_id) {
            finisher.wait()?;
        }
        return Err(error.context("The audio engine did not take the recording"));
    }
    Ok(())
}

/// A free path for a take file called `stem` in `directory`.
fn unique_take_path(directory: &Path, stem: &str) -> PathBuf {
    let mut path = directory.join(format!("{stem}.wav"));
    let mut counter = 2;
    while path.exists() {
        path = directory.join(format!("{stem}_{counter}.wav"));
        counter += 1;
    }
    path
}

/// Tracks with a take waiting for or recording audio.
pub fn recording_tracks(ctx: &DawContext) -> Vec<TrackId> {
    ctx.recordings.lock().recording_tracks()
}

/// Ends the take of `track_id`. Wait on the finisher without holding the project; it returns
/// the finished take, or `None` when it recorded no audio.
pub fn end_track_recording(
    ctx: &mut DawContext,
    track_id: TrackId,
) -> anyhow::Result<TakeFinisher> {
    let finisher = ctx
        .recordings
        .lock()
        .finish(track_id)
        .ok_or_else(|| anyhow::anyhow!("The track is not recording"))?;
    // A take the engine already ended, or never received, ignores this.
    let _ = ctx.send_audio_command(AudioCommand::EndRecordingTake { track_id });
    Ok(finisher)
}

/// Starts importing a finished take's file; decode it with
/// [`audio_waveform_api::execute_audio_import`].
pub fn begin_take_import(
    ctx: &DawContext,
    take: &RecordedTake,
) -> anyhow::Result<PendingAudioImport> {
    audio_waveform_api::begin_audio_import(ctx, &take.path.to_string_lossy())
}

/// Adds a decoded take as an audio source named after it and places it as a clip on its track
/// where it started, as one undoable step. Returns the updated track.
pub fn commit_take(
    ctx: &mut DawContext,
    take: &RecordedTake,
    completed: CompletedAudioImport,
) -> anyhow::Result<AudioTrack> {
    let source_id = audio_waveform_api::commit_audio_import(ctx, completed);
    if let Some(waveform) = ctx.app_state.asset_library.source_map.get_mut(source_id) {
        Arc::make_mut(waveform).name.clone_from(&take.name);
    }
    let start_tick = timeline_tick(take.start_tick)?;

    let recorder = ClipEditRecorder::begin(&ctx.app_state, "Record Audio", &[take.track_id], &[]);
    ctx.app_state.create_new_clip(
        Some(source_id.to_u64()),
        ClipSourceType::Audio,
        take.track_id,
        start_tick,
    )?;
    let action = recorder.finish(&mut ctx.app_state);
    ctx.push_history(action);
    ctx.broadcast_track_graph();
    recorded_track(ctx, take.track_id)
}

/// Adds what a MIDI take recorded as a pattern named after it and places it as a clip on its
/// track where it started, as one undoable step. Returns the updated track.
pub fn commit_midi_take(
    ctx: &mut DawContext,
    take: RecordedMidiTake,
) -> anyhow::Result<AudioTrack> {
    let RecordedMidiTake {
        track_id,
        name,
        midi,
    } = take;
    // Checked before the pattern is added, so a failed take leaves nothing behind.
    recorded_track(ctx, track_id)?;
    let start_tick = timeline_tick(midi.start_tick)?;
    let mut notes: Vec<Note> = midi.notes.into_iter().map(note).collect();
    notes.sort();

    let clip_before = ClipEditRecorder::begin(&ctx.app_state, RECORD_MIDI, &[track_id], &[]);
    let pattern_id = ctx.app_state.pattern_pool.insert_with_key(|id| Pattern {
        controller_lanes: midi.controller_lanes,
        ..Pattern::from_notes(id, name, notes, midi.length_ticks)
    });
    let placed = ctx.app_state.create_new_clip(
        Some(pattern_id.to_u64()),
        ClipSourceType::Midi,
        track_id,
        start_tick,
    );
    let clip = clip_before.finish(&mut ctx.app_state);
    ctx.push_history(Batch::new(
        RECORD_MIDI,
        vec![
            Box::new(PatternsAdded::new(RECORD_MIDI, [pattern_id])),
            Box::new(clip),
        ],
    ));
    placed?;
    ctx.broadcast_track_graph();
    recorded_track(ctx, track_id)
}

fn note(recorded: RecordedMidiNote) -> Note {
    Note {
        id: NoteId::default(),
        start_tick: recorded.start_tick,
        duration: recorded.duration,
        key: recorded.key,
        velocity: recorded.velocity,
        probability: 1.0,
        micro_offset: 0,
        mute: false,
        pan: 0.0,
        pitch: 0.0,
    }
}

fn timeline_tick(tick: u64) -> anyhow::Result<u32> {
    u32::try_from(tick)
        .map_err(|_| anyhow::anyhow!("The recording starts past the end of the timeline"))
}

fn recorded_track(ctx: &DawContext, track_id: TrackId) -> anyhow::Result<AudioTrack> {
    ctx.app_state
        .tracks
        .get(track_id)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("The recorded track was deleted"))
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "recording tests fail immediately when a fixture cannot be built"
)]
mod tests {
    use super::*;
    use std::fs::write;

    #[test]
    fn take_names_carry_the_local_offset_and_files_drop_colons() {
        let zoned: jiff::Zoned = "2026-10-30T14:05:33+07:00[Asia/Jakarta]"
            .parse()
            .expect("fixture time must parse");
        let name = take_name(&zoned);
        assert_eq!(name, "Recording_2026-10-30T14:05:33+07:00");
        assert_eq!(take_file_stem(&name), "Recording_2026-10-30T14-05-33+07-00");
    }

    #[test]
    fn take_paths_never_overwrite_an_earlier_take() {
        let dir = tempfile::tempdir().expect("temporary dir");
        let first = unique_take_path(dir.path(), "Recording");
        write(&first, b"").expect("take file");
        let second = unique_take_path(dir.path(), "Recording");
        assert_ne!(first, second);
        assert!(second.ends_with("Recording_2.wav"));
    }
}
