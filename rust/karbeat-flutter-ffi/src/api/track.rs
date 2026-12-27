// rust\src\api\track.rs

use std::collections::HashMap;

use crate::api::context::DawContext;
use crate::api::jobs::run_job;
use crate::api::pattern::UiPattern;
use crate::api::{
    audio_analysis::schedule_source_renders,
    context::{project_ctx, read_ctx},
    project::{
        UiApplicationState, UiClip, UiClipModulation, UiGainEnvelope, UiTrack, UiTrackInput,
        project_scale,
    },
};
use flutter_rust_bridge::frb;
use karbeat_audio::event::PluginTarget;
use karbeat_core::core::project::{
    TrackType,
    clip::{ClipSourceType, ResizeEdge},
};
use karbeat_core::{core::file_manager::midi::load_mid_file, shared::id::*};
use karbeat_core_api::{
    clip_api::{self, ClipRetiming},
    external_plugin_api::{
        InstalledPlugin, RemovedProjectItem, begin_add_instrument, begin_delete_track,
        begin_remove_generator, begin_replace_instrument, commit_install, commit_removal,
        descriptor, execute_install, execute_removal, track_targets,
    },
    jobs::{JobClass, JobKind, JobSpec},
    mixer_api::execute_template_effect,
    timeline_selection_api::{self, TimelineSelection},
    track_api, track_clone_api,
};

pub enum UiSourceType {
    Audio,
    Midi,
}

pub enum UiResizeEdge {
    Left,
    Right,
}

impl From<ResizeEdge> for UiResizeEdge {
    fn from(value: ResizeEdge) -> Self {
        match value {
            ResizeEdge::Left => UiResizeEdge::Left,
            ResizeEdge::Right => UiResizeEdge::Right,
        }
    }
}

impl From<&UiResizeEdge> for ResizeEdge {
    fn from(value: &UiResizeEdge) -> Self {
        match value {
            UiResizeEdge::Left => ResizeEdge::Left,
            UiResizeEdge::Right => ResizeEdge::Right,
        }
    }
}

impl From<UiResizeEdge> for ResizeEdge {
    fn from(value: UiResizeEdge) -> Self {
        match value {
            UiResizeEdge::Left => ResizeEdge::Left,
            UiResizeEdge::Right => ResizeEdge::Right,
        }
    }
}

pub fn create_clip(
    ctx: &DawContext,
    source_id: Option<u64>,
    source_type: UiSourceType,
    track_id: u64,
    start_time: u32,
) -> Result<UiClip, String> {
    project_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    let track_id = TrackId::from_u64(track_id);
    let core_source_type = match source_type {
        UiSourceType::Audio => ClipSourceType::Audio,
        UiSourceType::Midi => ClipSourceType::Midi,
    };

    let clip = clip_api::add_clip(ctx, source_id, core_source_type, track_id, start_time)
        .map_err(|e| format!("{}", e))?;

    let ui_clip = UiClip::new(&clip, scale);
    Ok(ui_clip)
}

pub fn delete_clip(ctx: &DawContext, track_id: u64, clip_id: u64) -> Result<(), String> {
    project_ctx!(ctx);
    let track_id = TrackId::from_u64(track_id);
    let clip_id = ClipId::from_u64(clip_id);

    clip_api::delete_clip(ctx, track_id, clip_id)
        .map_err(|e| format!("Failed to delete clip: {}", e))?;

    Ok(())
}

/// Resizes a clip edge to `new_time_val`. With `stretch` (the timeline's stretch mode), an
/// audio clip's audio is stretched to the new length instead of trimmed.
pub fn resize_clip(
    ctx: &DawContext,
    track_id: u64,
    clip_id: u64,
    edge: UiResizeEdge,
    new_time_val: u64,
    stretch: bool,
) -> Result<UiClip, String> {
    let scale = project_scale(&ctx.project_write().app_state);
    let track_id = TrackId::from_u64(track_id);
    let clip_id = ClipId::from_u64(clip_id);
    let core_edge: ResizeEdge = edge.into();

    let res = clip_api::resize_clip(
        &mut ctx.project_write(),
        track_id,
        clip_id,
        core_edge,
        new_time_val,
        stretch,
    )
    .map_err(|e| format!("{}", e))?;
    if stretch {
        // A stretching resize changes the source tempo; render it in the background.
        schedule_source_renders(ctx, false);
    }

    Ok(UiClip::new(&res, scale))
}

pub fn move_clip(
    ctx: &DawContext,
    source_track_id: u64,
    clip_id: u64,
    new_start_time: u64,
    new_track_id: Option<u64>,
) -> Result<UiClip, String> {
    project_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    let source_track_id = TrackId::from_u64(source_track_id);
    let clip_id = ClipId::from_u64(clip_id);
    let target_track_id = new_track_id
        .map(TrackId::from_u64)
        .unwrap_or(source_track_id);

    let res = clip_api::move_clip(
        ctx,
        source_track_id,
        target_track_id,
        clip_id,
        new_start_time,
    )
    .map_err(|e| format!("{}", e))?;

    Ok(UiClip::new(&res, scale))
}

/// Cut a clip in half.
/// This will retain the original clip at the left cut region,
/// while the right cut region will clone a new clip with the same source,
/// but with the offset at the cut point
///
/// # Parameters
///
/// - source_track_id: Track where clip resides
/// - clip_id: The cut clip id inside the track
/// - cut_point: Absolute timeline tick of the cut location
pub fn slice_clip(
    ctx: &DawContext,
    source_track_id: u64,
    clip_id: u64,
    cut_point: u64,
) -> Result<Vec<UiClip>, String> {
    project_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    let source_track_id_typed = TrackId::from_u64(source_track_id);
    let clip_id_typed = ClipId::from_u64(clip_id);

    let (c1, c2) = clip_api::slice_clip(ctx, source_track_id_typed, clip_id_typed, cut_point)
        .map_err(|e| format!("{}", e))?;

    Ok(vec![UiClip::new(&c1, scale), UiClip::new(&c2, scale)])
}

/// What importing a MIDI file added to the project.
pub struct UiMidiImport {
    /// The project after the import.
    pub state: UiApplicationState,
    /// MIDI tracks added, one per channel of every file track that plays notes.
    pub tracks: u32,
    /// Notes the new clips play.
    pub notes: u32,
    /// Tempo the file starts at, in BPM; the project tempo is left as it is.
    pub bpm: Option<f32>,
}

/// Reads the MIDI file at `path` and puts each of its tracks into the project as a MIDI track
/// played by a new sampler, with one clip of its notes from the song start. Undone as one step.
pub async fn import_midi_file(ctx: &DawContext, path: String) -> Result<UiMidiImport, String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginInstall, JobClass::Control),
        move |_| {
            let file = load_mid_file(&path).map_err(|error| error.to_string())?;
            let operation = ctx.begin_project_operation();
            let mut core = operation.write_core();
            let imported =
                track_api::import_midi(&mut core, file).map_err(|error| error.to_string())?;
            Ok::<_, String>(UiMidiImport {
                state: UiApplicationState::from(core.app_state.clone()),
                tracks: u32::try_from(imported.tracks.len()).unwrap_or(u32::MAX),
                notes: u32::try_from(imported.notes).unwrap_or(u32::MAX),
                bpm: imported.bpm,
            })
        },
    )
    .await
}

/// Add a MIDI track with a generator by its registry ID (preferred method).
pub async fn add_midi_track_with_generator_id(
    ctx: &DawContext,
    registry_id: u32,
) -> Result<UiTrack, String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginInstall, JobClass::Control),
        move |_| add_midi_track_with_generator_id_blocking(&ctx, registry_id),
    )
    .await
}

fn add_midi_track_with_generator_id_blocking(
    ctx: &DawContext,
    registry_id: u32,
) -> Result<UiTrack, String> {
    let operation = ctx.begin_project_operation();
    let external = operation
        .read_core()
        .plugin_catalog
        .external(registry_id)
        .is_some();
    if !external {
        let mut core = operation.write_core();
        let track = track_api::add_midi_track_with_generator_id(&mut core, registry_id)
            .map_err(|error| error.to_string())?;
        return Ok(UiTrack::from_track(&track, &core.app_state));
    }

    let pending = {
        let core = operation.read_core();
        begin_add_instrument(&core, registry_id).map_err(|error| error.to_string())?
    };
    let completed = execute_install(pending).map_err(|error| error.to_string())?;
    let mut core = operation.write_core();
    match commit_install(&mut core, completed) {
        InstalledPlugin::Instrument(track) => Ok(UiTrack::from_track(&track, &core.app_state)),
        InstalledPlugin::Effect(_) => {
            Err("External instrument transaction returned an effect".into())
        }
    }
}

/// What cloning a track added to the project.
pub struct UiTrackClone {
    /// The project with the clone in it.
    pub state: UiApplicationState,
    /// Names of the effects that could not be recreated, such as external plugins that are no
    /// longer on this machine.
    pub skipped: Vec<String>,
}

/// Clones a track with its clips, instrument, effects, mixer settings, routing, and automation,
/// and places the clone below it.
///
/// Undone as one step when the track has only built-in plugins; external plugins cannot be
/// undone and clear the undo history.
pub async fn clone_track(ctx: &DawContext, track_id: u64) -> Result<UiTrackClone, String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginInstall, JobClass::Control),
        move |_| {
            clone_track_blocking(&ctx, TrackId::from_u64(track_id))
                .map_err(|error| format!("{error:#}"))
        },
    )
    .await
}

fn clone_track_blocking(ctx: &DawContext, track_id: TrackId) -> anyhow::Result<UiTrackClone> {
    let operation = ctx.begin_project_operation();
    let pending = track_clone_api::begin_clone_track(&operation.read_core(), track_id)?;
    let captured = track_clone_api::execute_track_clone_capture(pending)?;
    let instrument = track_clone_api::begin_clone_instrument(&operation.read_core(), &captured)?;
    let instrument = instrument.map(execute_install).transpose()?;
    let mut clone =
        track_clone_api::create_track_clone(&mut operation.write_core(), captured, instrument)?;
    for (source, saved) in clone.take_effects() {
        let pending = clone.begin_effect(&operation.read_core(), saved);
        let completed = execute_template_effect(pending);
        clone.commit_effect(&mut operation.write_core(), source, completed);
    }
    let mut core = operation.write_core();
    let cloned = track_clone_api::commit_clone_track(&mut core, clone)?;
    Ok(UiTrackClone {
        state: UiApplicationState::from(core.app_state.clone()),
        skipped: cloned.skipped,
    })
}

/// Swaps the generator of a MIDI track for another one by its registry ID, keeping the track's
/// clips, mixer channel, and routing. Returns the updated track.
///
/// Automation of the replaced generator is removed. The swap is undoable only when both
/// generators are built-in.
pub async fn replace_track_generator(
    ctx: &DawContext,
    track_id: u64,
    registry_id: u32,
) -> Result<UiTrack, String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginInstall, JobClass::Control),
        move |_| replace_track_generator_blocking(&ctx, track_id, registry_id),
    )
    .await
}

fn replace_track_generator_blocking(
    ctx: &DawContext,
    track_id: u64,
    registry_id: u32,
) -> Result<UiTrack, String> {
    let operation = ctx.begin_project_operation();
    let track_id = TrackId::from_u64(track_id);
    let (current_external, replacement_external) = {
        let core = operation.read_core();
        let current_external = core
            .app_state
            .tracks
            .get(track_id)
            .and_then(|track| track.generator.as_ref())
            .is_some_and(|generator| {
                descriptor(&core, PluginTarget::Generator(generator.id)).is_some()
            });
        (
            current_external,
            core.plugin_catalog.external(registry_id).is_some(),
        )
    };

    // A hosted generator is retired on its own first; the replacement then goes on a track
    // without a generator.
    if current_external {
        let pending = {
            let core = operation.read_core();
            begin_remove_generator(&core, track_id).map_err(|error| error.to_string())?
        };
        let completed = execute_removal(pending).map_err(|error| error.to_string())?;
        commit_removal(&mut operation.write_core(), completed);
    }

    if !replacement_external {
        let mut core = operation.write_core();
        let track = track_api::replace_track_generator(&mut core, track_id, registry_id)
            .map_err(|error| error.to_string())?;
        return Ok(UiTrack::from_track(&track, &core.app_state));
    }

    let pending = {
        let core = operation.read_core();
        begin_replace_instrument(&core, track_id, registry_id).map_err(|error| error.to_string())?
    };
    let completed = execute_install(pending).map_err(|error| error.to_string())?;
    let mut core = operation.write_core();
    match commit_install(&mut core, completed) {
        InstalledPlugin::Instrument(track) => Ok(UiTrack::from_track(&track, &core.app_state)),
        InstalledPlugin::Effect(_) => {
            Err("External instrument transaction returned an effect".into())
        }
    }
}

pub fn get_clip(ctx: &DawContext, track_id: u64, clip_id: u64) -> Result<UiClip, String> {
    read_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    clip_api::get_clip(
        ctx,
        TrackId::from_u64(track_id),
        ClipId::from_u64(clip_id),
        |c| UiClip::new(c, scale),
    )
    .map_err(|e| e.to_string())
}

// Alternatively, fetching the whole Track is often useful too and still cheaper than all tracks
pub fn get_track(ctx: &DawContext, track_id: u64) -> Option<UiTrack> {
    read_ctx!(ctx);
    track_api::get_track(ctx, TrackId::from_u64(track_id), |t| {
        UiTrack::from_track(t, &ctx.app_state)
    })
}

// =====================================
// API for multiple actions at once
// =====================================

/// move clips in batch
pub fn move_clip_batch(
    ctx: &DawContext,
    source_track_id: u64,
    clip_ids: Vec<u64>,
    delta_ticks: i64,
    new_track_id: Option<u64>,
) -> Result<Vec<UiClip>, String> {
    project_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    let source_track_id = TrackId::from_u64(source_track_id);
    let target_track_id = new_track_id
        .map(TrackId::from_u64)
        .unwrap_or(source_track_id);
    let clip_ids: Vec<ClipId> = clip_ids.into_iter().map(ClipId::from_u64).collect();

    let res =
        clip_api::batch_move_clips(ctx, source_track_id, target_track_id, clip_ids, delta_ticks)
            .map_err(|e| format!("{}", e))?;

    Ok(res.iter().map(|clip| UiClip::new(clip, scale)).collect())
}

/// Resize clips in batch by a delta amount. With `stretch` (the timeline's stretch mode),
/// audio clips stretch their audio to the new length instead of trimming it.
pub fn resize_clip_batch(
    ctx: &DawContext,
    track_id: u64,
    clip_ids: Vec<u64>,
    edge: UiResizeEdge,
    delta_ticks: i64,
    stretch: bool,
) -> Result<Vec<UiClip>, String> {
    let scale = project_scale(&ctx.project_write().app_state);
    let track_id = TrackId::from_u64(track_id);
    let clip_ids: Vec<ClipId> = clip_ids.into_iter().map(ClipId::from_u64).collect();
    let core_edge: ResizeEdge = edge.into();
    let res = clip_api::batch_resize_clips(
        &mut ctx.project_write(),
        track_id,
        clip_ids,
        core_edge,
        delta_ticks,
        stretch,
    )
    .map_err(|e| format!("{}", e))?;
    if stretch {
        // A stretching resize changes the source tempo; render it in the background.
        schedule_source_renders(ctx, false);
    }

    Ok(res.iter().map(|clip| UiClip::new(clip, scale)).collect())
}

/// Atomically duplicate a selected clip group at predetermined start times.
/// Start times use timeline ticks. Unlike copy/paste, this never changes
/// ClipboardContent.
pub fn duplicate_clip_groups(
    ctx: &DawContext,
    track_id: u64,
    clip_ids: Vec<u64>,
    group_start_times: Vec<u64>,
) -> Result<Vec<UiClip>, String> {
    project_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    let track_id = TrackId::from_u64(track_id);
    let clip_ids = clip_ids.into_iter().map(ClipId::from_u64).collect();
    let duplicated =
        clip_api::batch_duplicate_clip_groups(ctx, track_id, clip_ids, group_start_times)
            .map_err(|error| error.to_string())?;

    Ok(duplicated
        .iter()
        .map(|clip| UiClip::new(clip, scale))
        .collect())
}

/// Clips of one track in a timeline selection.
#[derive(Clone, Debug)]
pub struct UiSelectedClips {
    pub track_id: u64,
    pub clip_ids: Vec<u64>,
}

/// Automation regions of one lane in a timeline selection.
#[derive(Clone, Debug)]
pub struct UiSelectedRegions {
    pub lane_id: u64,
    pub region_ids: Vec<u64>,
}

/// `clips` as the core lists them.
#[frb(ignore)]
pub fn selected_clips(clips: Vec<UiSelectedClips>) -> Vec<(TrackId, Vec<ClipId>)> {
    clips
        .into_iter()
        .map(|group| {
            (
                TrackId::from_u64(group.track_id),
                group.clip_ids.into_iter().map(ClipId::from_u64).collect(),
            )
        })
        .collect()
}

fn timeline_selection(
    clips: Vec<UiSelectedClips>,
    regions: Vec<UiSelectedRegions>,
) -> TimelineSelection {
    TimelineSelection {
        clips: selected_clips(clips),
        regions: regions
            .into_iter()
            .map(|group| {
                (
                    AutomationId::from_u64(group.lane_id),
                    group
                        .region_ids
                        .into_iter()
                        .map(AutomationRegionId::from_u64)
                        .collect(),
                )
            })
            .collect(),
    }
}

/// Moves selected clips and automation regions on their own tracks and lanes as one undo step.
/// Regions stop at the regions they would run into. Returns the move applied.
pub fn move_selection(
    ctx: &DawContext,
    clips: Vec<UiSelectedClips>,
    regions: Vec<UiSelectedRegions>,
    delta_ticks: i64,
) -> Result<i64, String> {
    project_ctx!(ctx);
    timeline_selection_api::move_selection(ctx, &timeline_selection(clips, regions), delta_ticks)
        .map_err(|error| error.to_string())
}

/// Resizes one edge of selected clips and automation regions as one undo step. With `stretch`,
/// audio clips stretch their audio. Returns the resize applied.
pub fn resize_selection(
    ctx: &DawContext,
    clips: Vec<UiSelectedClips>,
    regions: Vec<UiSelectedRegions>,
    edge: UiResizeEdge,
    delta_ticks: i64,
    stretch: bool,
) -> Result<i64, String> {
    let applied = timeline_selection_api::resize_selection(
        &mut ctx.project_write(),
        &timeline_selection(clips, regions),
        ResizeEdge::from(&edge),
        delta_ticks,
        stretch,
    )
    .map_err(|error| error.to_string())?;
    if stretch {
        // A stretching resize changes the source tempo; render it in the background.
        schedule_source_renders(ctx, false);
    }
    Ok(applied)
}

/// Deletes selected clips and automation regions as one undo step.
pub fn delete_selection(
    ctx: &DawContext,
    clips: Vec<UiSelectedClips>,
    regions: Vec<UiSelectedRegions>,
) -> Result<(), String> {
    project_ctx!(ctx);
    timeline_selection_api::delete_selection(ctx, &timeline_selection(clips, regions))
        .map_err(|error| error.to_string())
}

/// Cuts the listed clips and automation regions at `at_tick` as one undo step. List only what
/// the tick cuts through.
pub fn slice_selection(
    ctx: &DawContext,
    clips: Vec<UiSelectedClips>,
    regions: Vec<UiSelectedRegions>,
    at_tick: u32,
) -> Result<(), String> {
    project_ctx!(ctx);
    timeline_selection_api::slice_selection(ctx, &timeline_selection(clips, regions), at_tick)
        .map_err(|error| error.to_string())
}

/// Delete clips in batch
pub fn delete_clip_batch(
    ctx: &DawContext,
    track_id: u64,
    clip_ids: Vec<u64>,
) -> Result<(), String> {
    project_ctx!(ctx);
    let track_id = TrackId::from_u64(track_id);
    let clip_ids: Vec<ClipId> = clip_ids.into_iter().map(ClipId::from_u64).collect();
    clip_api::batch_delete_clips(ctx, track_id, clip_ids)
        .map_err(|e| format!("Failed to delete clips: {}", e))?;

    Ok(())
}

fn retime_clips(
    ctx: &DawContext,
    track_id: u64,
    clip_ids: Vec<u64>,
    timing: ClipRetiming,
) -> Result<Vec<UiClip>, String> {
    project_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    let track_id = TrackId::from_u64(track_id);
    let clip_ids: Vec<ClipId> = clip_ids.into_iter().map(ClipId::from_u64).collect();
    let changed = clip_api::retime_clips(ctx, track_id, &clip_ids, timing)
        .map_err(|error| error.to_string())?;

    Ok(changed
        .iter()
        .map(|clip| UiClip::new(clip, scale))
        .collect())
}

/// Snaps clip starts and ends to multiples of `step_ticks`, as one undo step. Returns the
/// clips that changed.
pub fn quantize_clips(
    ctx: &DawContext,
    track_id: u64,
    clip_ids: Vec<u64>,
    step_ticks: u64,
) -> Result<Vec<UiClip>, String> {
    retime_clips(
        ctx,
        track_id,
        clip_ids,
        ClipRetiming::Quantize { step_ticks },
    )
}

/// Snaps clip starts to multiples of `step_ticks`, keeping lengths, as one undo step.
/// Returns the clips that changed.
pub fn quantize_clip_starts(
    ctx: &DawContext,
    track_id: u64,
    clip_ids: Vec<u64>,
    step_ticks: u64,
) -> Result<Vec<UiClip>, String> {
    retime_clips(
        ctx,
        track_id,
        clip_ids,
        ClipRetiming::QuantizeStart { step_ticks },
    )
}

/// Makes each clip end where the next of `clip_ids` starts, as one undo step. Returns the
/// clips that changed.
pub fn legato_clips(
    ctx: &DawContext,
    track_id: u64,
    clip_ids: Vec<u64>,
) -> Result<Vec<UiClip>, String> {
    retime_clips(ctx, track_id, clip_ids, ClipRetiming::Legato)
}

pub fn change_track_name(ctx: &DawContext, track_id: u64, new_name: &str) -> Result<(), String> {
    project_ctx!(ctx);
    track_api::change_track_name(ctx, TrackId::from_u64(track_id), new_name)
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Change the track header's color to a new color specified by a hex string (e.g. "#RRGGBB" or "#RRGGBBAA").
pub fn change_track_color(ctx: &DawContext, track_id: u64, new_color: &str) -> Result<(), String> {
    project_ctx!(ctx);
    track_api::change_track_color(ctx, TrackId::from_u64(track_id), new_color)
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Sets the device input an audio track records and monitors, returning the updated track.
pub fn set_track_input(
    ctx: &DawContext,
    track_id: u64,
    input: UiTrackInput,
) -> Result<UiTrack, String> {
    project_ctx!(ctx);
    let track = track_api::set_track_input(ctx, TrackId::from_u64(track_id), input.into())
        .map_err(|e| e.to_string())?;
    Ok(UiTrack::from_track(&track, &ctx.app_state))
}

/// Delete a track from the timeline. This function returns a string which will be
/// "audio", "midi", or "automation"
pub async fn delete_track(ctx: &DawContext, track_id: u64) -> Result<String, String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginRemoval, JobClass::Control),
        move |_| delete_track_blocking(&ctx, track_id),
    )
    .await
}

fn delete_track_blocking(ctx: &DawContext, track_id: u64) -> Result<String, String> {
    let operation = ctx.begin_project_operation();
    let track_id = TrackId::from_u64(track_id);
    let external = {
        let core = operation.read_core();
        track_targets(&core, track_id)
            .iter()
            .any(|target| descriptor(&core, *target).is_some())
    };
    let removed_track_type = if external {
        let pending = {
            let core = operation.read_core();
            begin_delete_track(&core, track_id).map_err(|error| error.to_string())?
        };
        let completed = execute_removal(pending).map_err(|error| error.to_string())?;
        match commit_removal(&mut operation.write_core(), completed) {
            RemovedProjectItem::Track(removed) => removed,
            _ => return Err("Track removal transaction returned an incompatible result".into()),
        }
    } else {
        track_api::delete_track(&mut operation.write_core(), track_id)
            .map_err(|error| error.to_string())?
    };
    let type_string = match removed_track_type {
        TrackType::Audio => "audio",
        TrackType::Midi => "midi",
        TrackType::Automation => "automation",
    };

    Ok(type_string.into())
}

/// Update track order in the timeline
pub fn update_track_order(ctx: &DawContext, track_id: u64, new_idx: usize) -> Result<(), String> {
    project_ctx!(ctx);
    track_api::update_track_order(ctx, TrackId::from_u64(track_id), new_idx)
        .map_err(|e| e.to_string())
}

/// Rename clip. Could result in error if [new_name]
/// does not meet the required constraint or the clip not found
pub fn rename_clip(ctx: &DawContext, clip_id: u64, new_name: &str) -> Result<(), String> {
    project_ctx!(ctx);
    clip_api::rename_clip(ctx, ClipId::from_u64(clip_id), new_name).map_err(|e| e.to_string())
}

/// Result of making clips unique: the changed clips and the content created for them.
#[frb(dart_metadata=("freezed"))]
pub struct UiMadeUnique {
    /// Clips now referencing their own content.
    pub clips: Vec<UiClip>,
    /// Patterns created for MIDI clips, keyed by pattern ID.
    pub patterns: HashMap<u64, UiPattern>,
    /// Waveform envelopes of the audio sources created for audio clips, keyed by source ID.
    pub source_envelopes: HashMap<u64, UiGainEnvelope>,
}

/// Gives the selected clips their own copies of the waveforms or patterns they share with other
/// clips (hard copy). Clips whose content is already unique are left unchanged.
pub fn make_clips_unique(
    ctx: &DawContext,
    track_id: u64,
    clip_ids: Vec<u64>,
) -> Result<UiMadeUnique, String> {
    project_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    let clip_ids = clip_ids.into_iter().map(ClipId::from_u64).collect();
    let made = clip_api::make_clips_unique(ctx, TrackId::from_u64(track_id), clip_ids)
        .map_err(|error| error.to_string())?;

    let app = &ctx.app_state;
    Ok(UiMadeUnique {
        clips: made
            .clips
            .iter()
            .map(|clip| UiClip::new(clip, scale))
            .collect(),
        patterns: made
            .patterns
            .iter()
            .filter_map(|id| Some((id.to_u64(), UiPattern::from(app.pattern_pool.get(*id)?))))
            .collect(),
        source_envelopes: made
            .sources
            .iter()
            .filter_map(|id| {
                let waveform = app.asset_library.source_map.get(*id)?;
                Some((id.to_u64(), UiGainEnvelope::from(&waveform.envelope)))
            })
            .collect(),
    })
}

/// Replaces an audio clip's own gain envelope, stacked on top of its waveform envelope.
pub fn set_clip_envelope(
    ctx: &DawContext,
    clip_id: u64,
    envelope: UiGainEnvelope,
) -> Result<UiClip, String> {
    project_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    let clip_id = ClipId::from_u64(clip_id);
    // Dart counts samples at the project tempo; a tempo-following clip keeps subticks.
    let envelope = match ctx.app_state.clips_pool.get(clip_id) {
        Some(clip) => clip.envelope_from_samples(envelope.into(), scale),
        None => envelope.into(),
    };
    let clip =
        clip_api::set_clip_envelope(ctx, clip_id, envelope).map_err(|error| error.to_string())?;
    Ok(UiClip::new(&clip, scale))
}

/// Replaces an audio clip's pan and pitch curves and loop.
pub fn set_clip_modulation(
    ctx: &DawContext,
    clip_id: u64,
    modulation: UiClipModulation,
) -> Result<UiClip, String> {
    project_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    let clip_id = ClipId::from_u64(clip_id);
    // Dart counts samples at the project tempo; a tempo-following clip keeps subticks.
    let modulation = match ctx.app_state.clips_pool.get(clip_id) {
        Some(clip) => clip.modulation_from_samples(modulation.into(), scale),
        None => modulation.into(),
    };
    let clip = clip_api::set_clip_modulation(ctx, clip_id, modulation)
        .map_err(|error| error.to_string())?;
    Ok(UiClip::new(&clip, scale))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "fixtures fail immediately on a broken project"
)]
mod tempo_audio_tests {
    use std::sync::Arc;

    use super::*;
    use crate::sync::check_random;
    use karbeat_audio::context::DawContext as CoreDawContext;
    use karbeat_core::core::project::{
        AudioWaveform, Clip, ClipLoop, ClipModulation, ClipTimeUnit, DawSource, EnvelopePoint,
        GainEnvelope, SUBTICKS_PER_TICK, TickScale, audio_waveform::AudioSampleMode,
    };
    use karbeat_utils::audio::Linear;

    const S: u64 = SUBTICKS_PER_TICK;

    /// 120 BPM at 48 kHz: 25 samples a tick, so 256 / 25 subticks a sample.
    fn scale() -> TickScale {
        TickScale::new(120.0, 48_000)
    }

    fn envelope_at(position: u64) -> GainEnvelope {
        GainEnvelope {
            points: vec![EnvelopePoint {
                position,
                gain: Linear::new(0.5),
                ..EnvelopePoint::default()
            }],
            ..GainEnvelope::default()
        }
    }

    fn looping(time: u64) -> ClipModulation {
        ClipModulation::new(
            Vec::new(),
            Vec::new(),
            ClipLoop {
                enabled: true,
                time,
                curve: Vec::new(),
            },
        )
    }

    #[test]
    fn dart_sees_tempo_audio_in_samples_at_the_project_tempo() {
        let clip = Clip {
            time: ClipTimeUnit::TempoAudio {
                start_tick: 960,
                loop_length: 1_920 * S,
                offset_start: 96 * S,
            },
            envelope: Some(Arc::new(envelope_at(96 * S))),
            modulation: Some(Arc::new(looping(48 * S))),
            ..Clip::default()
        };
        let ui = UiClip::new(&clip, scale());
        assert_eq!(ui.start_time, 960);
        assert_eq!(ui.loop_length, 48_000);
        assert_eq!(ui.offset_start, 2_400);
        assert!(ui.is_sample_based);
        assert_eq!(ui.envelope.unwrap().points[0].position, 2_400);
        assert_eq!(ui.modulation.unwrap().looping.time, 1_200);

        // At another project tempo the same subticks are other samples.
        let ui = UiClip::new(&clip, TickScale::new(60.0, 48_000));
        assert_eq!(ui.loop_length, 96_000);
    }

    #[test]
    fn dart_sees_other_audio_as_stored() {
        let clip = Clip {
            time: ClipTimeUnit::Audio {
                start_tick: 960,
                loop_length: 48_000,
                offset_start: 2_400,
            },
            envelope: Some(Arc::new(envelope_at(1_000))),
            ..Clip::default()
        };
        let ui = UiClip::new(&clip, TickScale::new(60.0, 48_000));
        assert_eq!((ui.loop_length, ui.offset_start), (48_000, 2_400));
        assert_eq!(ui.envelope.unwrap().points[0].position, 1_000);
    }

    /// A session with a stretched clip, two beats long, counted in subticks.
    fn session() -> (DawContext, u64) {
        let session = DawContext::new(CoreDawContext::new());
        let clip = {
            let mut guard = session.project_write();
            let app = guard.app_state.unrecorded();
            app.transport.bpm = 120.0;
            app.audio_config.sample_rate = 48_000;
            let track = app.add_new_audio_track().id;
            let source = app.asset_library.source_map.insert_with_key(|id| {
                Arc::new(AudioWaveform {
                    id: Some(id),
                    sample_mode: AudioSampleMode::Stretch,
                    original_bpm: Some(120.0),
                    ..AudioWaveform::default()
                })
            });
            let clip = app.clips_pool.insert_with_key(|id| Clip {
                id,
                source: Some(DawSource::Audio(source)),
                time: ClipTimeUnit::TempoAudio {
                    start_tick: 0,
                    loop_length: 1_920 * S,
                    offset_start: 0,
                },
                ..Clip::default()
            });
            app.tracks[track]
                .add_clip(clip, &app.clips_pool)
                .expect("track takes the clip");
            clip
        };
        (session, clip.to_u64())
    }

    #[test]
    fn an_envelope_from_dart_is_stored_in_subticks() {
        check_random(
            || {
                let (session, clip) = session();
                let ui =
                    set_clip_envelope(&session, clip, UiGainEnvelope::from(&envelope_at(2_400)))
                        .unwrap();
                assert_eq!(ui.envelope.unwrap().points[0].position, 2_400);
                let guard = session.project_write();
                let stored = guard.app_state.clips_pool[ClipId::from_u64(clip)]
                    .envelope
                    .clone()
                    .unwrap();
                assert_eq!(
                    stored.points[0].position,
                    scale().samples_to_subticks(2_400)
                );
            },
            1,
        );
    }

    #[test]
    fn modulation_from_dart_is_stored_in_subticks() {
        check_random(
            || {
                let (session, clip) = session();
                let ui =
                    set_clip_modulation(&session, clip, UiClipModulation::from(&looping(1_200)))
                        .unwrap();
                assert_eq!(ui.modulation.unwrap().looping.time, 1_200);
                let guard = session.project_write();
                let stored = guard.app_state.clips_pool[ClipId::from_u64(clip)]
                    .modulation
                    .clone()
                    .unwrap();
                assert_eq!(stored.looping.time, 48 * S);
            },
            1,
        );
    }

    #[test]
    fn an_envelope_for_a_missing_clip_is_refused() {
        check_random(
            || {
                let (session, _) = session();
                assert!(
                    set_clip_envelope(&session, 9_999, UiGainEnvelope::from(&envelope_at(1)))
                        .is_err()
                );
            },
            1,
        );
    }
}
