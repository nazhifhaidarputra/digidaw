use super::{
    external_plugin_api::{
        add_instrument, delete_track as external_plugin_api_delete_track, descriptor, track_targets,
    },
    project_api::capture_live_state,
};
use karbeat_audio::commands::MixerChannelTarget;
use karbeat_audio::commands::{AudioCommand, EffectTarget};
use karbeat_audio::context::DawContext;
use karbeat_audio::event::PluginTarget;
use karbeat_core::core::file_manager::midi::MidiFile;
use karbeat_core::core::history::actions::{
    Batch, ClipEditRecorder, PatternsAdded, StructureRecorder, TrackRecolored, TrackRenamed,
    TracksReordered,
};
use karbeat_core::core::project::track::RemovedTrackType;
use karbeat_core::core::project::{
    AudioTrack, Pattern, TrackInputSettings, TrackType, clip::ClipSourceType,
};
use karbeat_core::shared::{constants::f64::PPQ, id::*};
use karbeat_plugins::generator::sampler::SAMPLER_ID;
use karbeat_utils::{color::Color, hash::hash_str};
use std::mem::replace;

/// History label of a MIDI file import.
const IMPORT_MIDI: &str = "Import MIDI";

/// What a MIDI file import added to the project.
#[derive(Debug, Clone)]
pub struct ImportedMidi {
    /// The new MIDI tracks, in file order.
    pub tracks: Vec<AudioTrack>,
    /// Notes the new clips play.
    pub notes: usize,
    /// Tempo the file starts at, in BPM. The project tempo is left as it is.
    pub bpm: Option<f32>,
}

/// Looks up a track and maps it while borrowed from project state.
pub fn get_track<T, F>(ctx: &DawContext, track_id: TrackId, mapper: F) -> Option<T>
where
    F: Fn(&AudioTrack) -> T,
{
    let track = ctx.app_state.tracks.get(track_id)?;
    Some(mapper(track))
}

/// Creates a MIDI track with an assigned generator identifier and updates the graph.
pub fn add_midi_track_with_generator_id(
    ctx: &mut DawContext,
    registry_id: u32,
) -> anyhow::Result<AudioTrack> {
    if ctx.plugin_catalog.external(registry_id).is_some() {
        return add_instrument(ctx, registry_id);
    }
    let structure_before = StructureRecorder::begin(&ctx.app_state, &[], &[]);
    let (audio_track, gen_id, generator_plugin_factory) = ctx
        .app_state
        .add_new_midi_track_with_generator_id(&mut ctx.plugin_registry, registry_id)?;

    let (plugin, telemetry) = ctx.prepare_plugin_install(generator_plugin_factory);
    let _ = ctx.send_audio_command(AudioCommand::InstallGenerator {
        generator_id: gen_id,
        track_id: audio_track.id,
        registry_id,
        plugin,
        telemetry: Some(telemetry),
    });

    let action = structure_before.finish(&ctx.app_state, "Add Instrument Track");
    ctx.push_history(action);
    ctx.broadcast_track_graph();
    ctx.broadcast_routing();
    Ok(audio_track)
}

/// Puts every track of `file` into the project as a new MIDI track played by a new sampler,
/// with one clip of the track's notes from the song start. The clips last whole bars of the
/// project's meter. Undone as one step.
pub fn import_midi(ctx: &mut DawContext, file: MidiFile) -> anyhow::Result<ImportedMidi> {
    anyhow::ensure!(!file.tracks.is_empty(), "The MIDI file contains no notes");
    let registry_id = hash_str(SAMPLER_ID);
    let structure_before = StructureRecorder::begin(&ctx.app_state, &[], &[]);
    let mut track_ids = Vec::with_capacity(file.tracks.len());
    for midi_track in &file.tracks {
        let (track, generator_id, factory) = ctx
            .app_state
            .add_new_midi_track_with_generator_id(&mut ctx.plugin_registry, registry_id)?;
        if let Some(track) = ctx.app_state.tracks.get_mut(track.id) {
            track.name.clone_from(&midi_track.name);
        }
        let (plugin, telemetry) = ctx.prepare_plugin_install(factory);
        let _ = ctx.send_audio_command(AudioCommand::InstallGenerator {
            generator_id,
            track_id: track.id,
            registry_id,
            plugin,
            telemetry: Some(telemetry),
        });
        track_ids.push(track.id);
    }
    let structure = structure_before.finish(&ctx.app_state, IMPORT_MIDI);

    let (numerator, denominator) = ctx.app_state.transport.time_signature;
    let bar_ticks = (PPQ * 4.0 * f64::from(numerator.max(1)) / f64::from(denominator.max(1)))
        .round()
        .max(1.0) as u64;
    let clips_before = ClipEditRecorder::begin(&ctx.app_state, IMPORT_MIDI, &track_ids, &[]);
    let mut pattern_ids = Vec::with_capacity(track_ids.len());
    let mut notes = 0;
    for (track_id, midi_track) in track_ids.iter().zip(file.tracks) {
        let length = midi_track.end_tick().div_ceil(bar_ticks).max(1) * bar_ticks;
        notes += midi_track.notes.len();
        let pattern_id = ctx.app_state.pattern_pool.insert_with_key(|id| Pattern {
            controller_lanes: midi_track.controller_lanes,
            ..Pattern::from_notes(id, midi_track.name, midi_track.notes, length)
        });
        pattern_ids.push(pattern_id);
        ctx.app_state.create_new_clip(
            Some(pattern_id.to_u64()),
            ClipSourceType::Midi,
            *track_id,
            0,
        )?;
    }
    let clips = clips_before.finish(&mut ctx.app_state);

    ctx.push_history(Batch::new(
        IMPORT_MIDI,
        vec![
            Box::new(PatternsAdded::new(IMPORT_MIDI, pattern_ids)),
            Box::new(structure),
            Box::new(clips),
        ],
    ));
    ctx.broadcast_track_graph();
    ctx.broadcast_routing();
    let tracks = track_ids
        .iter()
        .filter_map(|id| ctx.app_state.tracks.get(*id).cloned())
        .collect();
    Ok(ImportedMidi {
        tracks,
        notes,
        bpm: file.bpm,
    })
}

/// Swaps the generator of a MIDI track for a built-in generator, keeping the track's clips,
/// mixer channel, and routing, and records the swap for undo.
///
/// A hosted (external) generator on the track must be removed first with
/// [`super::external_plugin_api::begin_remove_generator`], because its native instance cannot be
/// retired here. An external replacement goes through
/// [`super::external_plugin_api::begin_replace_instrument`].
pub fn replace_track_generator(
    ctx: &mut DawContext,
    track_id: TrackId,
    registry_id: u32,
) -> anyhow::Result<AudioTrack> {
    anyhow::ensure!(
        ctx.plugin_catalog.external(registry_id).is_none(),
        "External generators are installed through the hosted plugin transaction"
    );
    let previous = ctx
        .app_state
        .tracks
        .get(track_id)
        .and_then(|track| track.generator.as_ref())
        .map(|generator| PluginTarget::Generator(generator.id));
    if let Some(previous) = previous {
        anyhow::ensure!(
            descriptor(ctx, previous).is_none(),
            "Remove the external generator before replacing it"
        );
        // Undo reinstalls the previous generator from project state, so keep its live settings.
        if let Err(error) = capture_live_state(ctx, &[previous], &[]) {
            tracing::warn!("Replacing generator without its live plugin state: {error:#}");
        }
    }

    let structure_before = StructureRecorder::begin(&ctx.app_state, &[], &[]);
    let (track, previous_id, gen_id, generator_plugin_factory) = ctx
        .app_state
        .replace_track_generator_with_id(&mut ctx.plugin_registry, track_id, registry_id)?;

    if let Some(generator_id) = previous_id {
        let _ = ctx.send_audio_command(AudioCommand::RemoveGenerator { generator_id });
    }
    let (plugin, telemetry) = ctx.prepare_plugin_install(generator_plugin_factory);
    let _ = ctx.send_audio_command(AudioCommand::InstallGenerator {
        generator_id: gen_id,
        track_id,
        registry_id,
        plugin,
        telemetry: Some(telemetry),
    });

    let action = structure_before.finish(&ctx.app_state, "Change Instrument");
    ctx.push_history(action);
    ctx.broadcast_track_graph();
    Ok(track)
}

/// Renames a track and records the previous name for undo.
pub fn change_track_name(
    ctx: &mut DawContext,
    track_id: TrackId,
    new_name: &str,
) -> anyhow::Result<()> {
    if new_name.len() > 20 {
        return Err(anyhow::anyhow!("Track name cannot exceed 20 characters"));
    }
    let track = ctx
        .app_state
        .tracks
        .get_mut(track_id)
        .ok_or_else(|| anyhow::anyhow!("Track not found"))?;
    let previous = replace(&mut track.name, new_name.to_string());
    ctx.push_history(TrackRenamed::new(track_id, previous));
    Ok(())
}

/// Changes a track color and records the previous color for undo.
pub fn change_track_color(
    ctx: &mut DawContext,
    track_id: TrackId,
    new_color: &str,
) -> anyhow::Result<()> {
    let track = ctx
        .app_state
        .tracks
        .get_mut(track_id)
        .ok_or_else(|| anyhow::anyhow!("Track not found"))?;
    let color = Color::new_from_string(new_color).ok_or_else(|| {
        anyhow::anyhow!("Invalid color format. Use hex string like #RRGGBB or #RRGGBBAA")
    })?;
    let previous = replace(&mut track.color, color);
    ctx.push_history(TrackRecolored::new(track_id, previous));
    Ok(())
}

/// Sets the device input an audio track records and monitors, and publishes the track graph so
/// the engine monitors the new channels.
///
/// Input routing is a setup choice like the audio device, so it is saved with the project but
/// not recorded in undo history.
pub fn set_track_input(
    ctx: &mut DawContext,
    track_id: TrackId,
    input: TrackInputSettings,
) -> anyhow::Result<AudioTrack> {
    anyhow::ensure!(
        matches!(input.channels, 1 | 2),
        "A track records one or two input channels"
    );
    let track = ctx
        .app_state
        .tracks
        .get_mut(track_id)
        .ok_or_else(|| anyhow::anyhow!("Track not found"))?;
    anyhow::ensure!(
        track.track_type == TrackType::Audio,
        "Only audio tracks take device input"
    );
    track.input = input;
    let track = track.clone();
    ctx.mark_project_modified();
    ctx.broadcast_track_graph();
    Ok(track)
}

/// Creates an audio track, records its insertion, and publishes the updated track graph.
pub fn add_new_audio_track(ctx: &mut DawContext) -> AudioTrack {
    let structure_before = StructureRecorder::begin(&ctx.app_state, &[], &[]);
    let track = ctx.app_state.add_new_audio_track();
    let action = structure_before.finish(&ctx.app_state, "Add Audio Track");
    ctx.push_history(action);
    ctx.broadcast_track_graph();
    ctx.broadcast_routing();
    track
}

/// Maps all tracks in project storage order into a caller-selected collection.
pub fn get_tracks<C, U, M>(ctx: &DawContext, mapper: M) -> C
where
    M: Fn(u64, &AudioTrack) -> U,
    C: FromIterator<U>,
{
    ctx.app_state
        .tracks
        .iter()
        .map(|(id, track)| mapper(id.to_u64(), track))
        .collect()
}

/// Get tracks ordered by index (For UI)
pub fn get_tracks_ordered<C, U, M>(ctx: &DawContext, mapper: M) -> anyhow::Result<C>
where
    M: Fn(u64, &AudioTrack) -> U,
    C: FromIterator<U>,
{
    Ok(ctx
        .app_state
        .get_track_ordered_by_index()
        .iter()
        .map(|t| mapper(t.id.to_u64(), t))
        .collect())
}

/// Removes a track and its dependent project/audio state, returning its track type.
pub fn delete_track(ctx: &mut DawContext, track_id: TrackId) -> anyhow::Result<RemovedTrackType> {
    if track_targets(ctx, track_id)
        .iter()
        .any(|target| descriptor(ctx, *target).is_some())
    {
        return external_plugin_api_delete_track(ctx, track_id);
    }

    let plugins = track_targets(ctx, track_id);
    if let Err(error) = capture_live_state(ctx, &plugins, &[MixerChannelTarget::Track(track_id)]) {
        tracing::warn!("Deleting track without its live plugin state: {error:#}");
    }
    let structure_before = StructureRecorder::begin(&ctx.app_state, &[track_id], &[]);
    let effect_ids: Vec<_> = ctx
        .app_state
        .mixer
        .channels
        .get(track_id)
        .map(|channel| {
            channel
                .channel
                .effects
                .iter()
                .map(|effect| effect.id)
                .collect()
        })
        .unwrap_or_default();

    let generator_id = ctx
        .app_state
        .tracks
        .get(track_id)
        .and_then(|t| t.generator.as_ref().map(|g| g.id));

    let deleted_track_type = ctx.app_state.remove_track(track_id)?;

    if let Some(gen_id) = generator_id {
        let _ = ctx.send_audio_command(AudioCommand::RemoveGenerator {
            generator_id: gen_id,
        });
    }
    for effect_id in effect_ids {
        let _ = ctx.send_audio_command(AudioCommand::RemoveEffect {
            target: EffectTarget::Track(track_id),
            effect_id,
        });
    }
    let action = structure_before.finish(&ctx.app_state, "Delete Track");
    ctx.push_history(action);
    ctx.broadcast_track_graph();
    ctx.broadcast_routing();
    Ok(deleted_track_type)
}

/// Update track order
pub fn update_track_order(
    ctx: &mut DawContext,
    track_id: TrackId,
    new_idx: usize,
) -> anyhow::Result<()> {
    let previous = TracksReordered::capture(&ctx.app_state);
    ctx.app_state.update_track_order(track_id, new_idx)?;
    ctx.push_history(previous);
    Ok(())
}
