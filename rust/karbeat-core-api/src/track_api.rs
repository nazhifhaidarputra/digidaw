use super::{
    external_plugin_api::{
        add_instrument, delete_track as external_plugin_api_delete_track, descriptor, track_targets,
    },
    project_api::capture_live_state,
};
use karbeat_audio::commands::MixerChannelTarget;
use karbeat_audio::context::DawContext;
use karbeat_audio::event::PluginTarget;
use karbeat_core::core::file_manager::midi::MidiFile;
use karbeat_core::core::project::track::RemovedTrackType;
use karbeat_core::core::project::{
    AudioTrack, Pattern, TrackInputSettings, TrackType, clip::ClipSourceType,
};
use karbeat_core::shared::{constants::f64::PPQ, id::*};
use karbeat_plugins::generator::sampler::SAMPLER_ID;
use karbeat_utils::{color::Color, hash::hash_str};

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
    ctx.edit_with_registry("Add Instrument Track", |edit, registry| {
        let (track, ..) = edit.add_new_midi_track_with_generator_id(registry, registry_id)?;
        Ok(track)
    })
}

/// Puts every track of `file` into the project as a new MIDI track played by a new sampler,
/// with one clip of the track's notes from the song start. The clips last whole bars of the
/// project's meter. Undone as one step.
pub fn import_midi(ctx: &mut DawContext, file: MidiFile) -> anyhow::Result<ImportedMidi> {
    anyhow::ensure!(!file.tracks.is_empty(), "The MIDI file contains no notes");
    let registry_id = hash_str(SAMPLER_ID);
    let bpm = file.bpm;
    let notes = file.tracks.iter().map(|track| track.notes.len()).sum();
    let track_ids = ctx.edit_with_registry("Import MIDI", |edit, registry| {
        let (numerator, denominator) = edit.transport.time_signature;
        let bar_ticks = (PPQ * 4.0 * f64::from(numerator.max(1)) / f64::from(denominator.max(1)))
            .round()
            .max(1.0) as u64;
        let mut track_ids = Vec::with_capacity(file.tracks.len());
        for midi_track in file.tracks {
            let (track, ..) = edit.add_new_midi_track_with_generator_id(registry, registry_id)?;
            if let Some(track) = edit.tracks.get_mut(track.id) {
                track.name.clone_from(&midi_track.name);
            }
            let length = midi_track.end_tick().div_ceil(bar_ticks).max(1) * bar_ticks;
            let pattern_id = edit.pattern_pool.insert_with_key(|id| Pattern {
                controller_lanes: midi_track.controller_lanes,
                ..Pattern::from_notes(id, midi_track.name, midi_track.notes, length)
            });
            edit.create_new_clip(Some(pattern_id.to_u64()), ClipSourceType::Midi, track.id, 0)?;
            track_ids.push(track.id);
        }
        Ok(track_ids)
    })?;
    let tracks = track_ids
        .iter()
        .filter_map(|id| ctx.app_state.tracks.get(*id).cloned())
        .collect();
    Ok(ImportedMidi { tracks, notes, bpm })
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

    ctx.edit_with_registry("Change Instrument", |edit, registry| {
        let (track, ..) = edit.replace_track_generator_with_id(registry, track_id, registry_id)?;
        Ok(track)
    })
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
    ctx.edit("Rename Track", |edit| {
        let track = edit
            .tracks
            .get_mut(track_id)
            .ok_or_else(|| anyhow::anyhow!("Track not found"))?;
        track.name = new_name.to_string();
        Ok(())
    })
}

/// Changes a track color and records the previous color for undo.
pub fn change_track_color(
    ctx: &mut DawContext,
    track_id: TrackId,
    new_color: &str,
) -> anyhow::Result<()> {
    ctx.edit("Change Track Color", |edit| {
        let track = edit
            .tracks
            .get_mut(track_id)
            .ok_or_else(|| anyhow::anyhow!("Track not found"))?;
        track.color = Color::new_from_string(new_color).ok_or_else(|| {
            anyhow::anyhow!("Invalid color format. Use hex string like #RRGGBB or #RRGGBBAA")
        })?;
        Ok(())
    })
}

/// Sets the device input an audio track records and monitors, and publishes the track graph so
/// the engine monitors the new channels.
pub fn set_track_input(
    ctx: &mut DawContext,
    track_id: TrackId,
    input: TrackInputSettings,
) -> anyhow::Result<AudioTrack> {
    anyhow::ensure!(
        matches!(input.channels, 1 | 2),
        "A track records one or two input channels"
    );
    ctx.edit("Change Track Input", |edit| {
        let track = edit
            .tracks
            .get_mut(track_id)
            .ok_or_else(|| anyhow::anyhow!("Track not found"))?;
        anyhow::ensure!(
            track.track_type == TrackType::Audio,
            "Only audio tracks take device input"
        );
        track.input = input;
        Ok(track.clone())
    })
}

/// Creates an audio track, records its insertion, and publishes the updated track graph.
pub fn add_new_audio_track(ctx: &mut DawContext) -> AudioTrack {
    ctx.edit_always("Add Audio Track", |edit| edit.add_new_audio_track())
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
    ctx.edit("Delete Track", |edit| edit.remove_track(track_id))
}

/// Update track order
pub fn update_track_order(
    ctx: &mut DawContext,
    track_id: TrackId,
    new_idx: usize,
) -> anyhow::Result<()> {
    ctx.edit("Reorder Tracks", |edit| {
        edit.update_track_order(track_id, new_idx)
    })
}
