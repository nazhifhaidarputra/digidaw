use crate::api::context::DawContext;
use crate::api::track::{UiResizeEdge, UiSelectedClips, selected_clips};
use crate::api::{
    audio_analysis::schedule_source_renders,
    context::{project_ctx, read_ctx},
    project::{UiApplicationState, project_scale},
};
use crate::api::{pattern::UiNote, project::UiClip};
use crate::plugin_events::record_changed_plugins;
use flutter_rust_bridge::frb;
use karbeat_audio::context::DawContext as CoreDawContext;
use karbeat_core::core::project::TickScale;
use karbeat_core::core::project::clip::ClipTimeUnit;
use karbeat_core::core::project::clipboard::{ClipLaneError, ClipboardContent, LaneClips};
use karbeat_core::core::project::{NoteId, PatternId};
use karbeat_core_api::{
    self as api, clip_api, clipboard_api, note_api,
    plugin_history_api::{
        begin_restores, begin_state_checks_before_undo, commit_restores, execute_restores,
    },
};

use karbeat_core::shared::id::*;

// =======================================
// Data type definition
// =======================================

#[derive(Clone, Default)]

/// UI-compatible representation of [ClipboardContent](karbeat_core::core::project::clipboard::ClipboardContent)
pub enum UiClipboardContent {
    #[default]
    Empty,
    Notes(Vec<UiNote>), // A list of notes (for Pattern View)
    Clips(Vec<UiClip>), // A list of clips (for Track View)
}

impl UiClipboardContent {
    /// `clipboard` as Dart sees it, audio clip content in samples at `scale`, the project
    /// tempo.
    #[frb(ignore)]
    pub fn new(clipboard: &ClipboardContent, scale: TickScale) -> Self {
        match clipboard {
            ClipboardContent::Empty => UiClipboardContent::Empty,
            ClipboardContent::Notes(notes) => {
                let ui_notes = notes.iter().map(UiNote::from).collect();
                UiClipboardContent::Notes(ui_notes)
            }
            ClipboardContent::Clips(lanes) => {
                let ui_clips = lanes
                    .iter()
                    .flat_map(|lane| &lane.clips)
                    .map(|clip| UiClip::new(clip, scale))
                    .collect();
                UiClipboardContent::Clips(ui_clips)
            }
        }
    }
}

// Note: Session state (clip selection, preview generator) is now managed
// entirely in the Flutter frontend. Only clipboard and editing APIs remain here.

/// Undo the last action.
pub fn undo(ctx: &DawContext) -> Result<UiApplicationState, String> {
    step_through_history(ctx, api::undo)
}

/// Redo the last undone action.
pub fn redo(ctx: &DawContext) -> Result<UiApplicationState, String> {
    step_through_history(ctx, api::redo)
}

fn step_through_history(
    ctx: &DawContext,
    step: impl FnOnce(&mut CoreDawContext) -> Result<(), String>,
) -> Result<UiApplicationState, String> {
    let state = {
        let operation = ctx.begin_project_operation();
        // A change made in a plugin just now comes before the step that is asked for.
        record_changed_plugins(&operation, begin_state_checks_before_undo);
        let restores = {
            let mut core = operation.write_core();
            step(&mut core)?;
            begin_restores(&mut core)
        };
        if let Some(restores) = restores {
            let completed = execute_restores(restores);
            commit_restores(&mut operation.write_core(), completed)?;
        }
        UiApplicationState::from(operation.read_core().app_state.clone())
    };
    // The step may have changed the tempo; stretched sources follow it.
    schedule_source_renders(ctx, true);
    Ok(state)
}

// =============================================
// Pattern Note Actions
// =============================================

/// Copy selected pattern notes to the clipboard.
pub fn copy_pattern_notes(
    ctx: &DawContext,
    pattern_id: u64,
    note_ids: Vec<u32>,
) -> Result<UiClipboardContent, String> {
    project_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    let pattern_id = PatternId::from_u64(pattern_id);
    let note_ids: Vec<NoteId> = note_ids.into_iter().map(NoteId::from).collect();

    clipboard_api::copy_pattern_notes(ctx, pattern_id, note_ids, |clipboard| {
        UiClipboardContent::new(clipboard, scale)
    })
    .map_err(|e| e.to_string())
}

/// Cut pattern notes: copies them to clipboard then deletes with history.
pub fn cut_pattern_notes(
    ctx: &DawContext,
    pattern_id: u64,
    note_ids: Vec<u32>,
) -> Result<(), String> {
    project_ctx!(ctx);
    clipboard_api::cut_notes(
        ctx,
        PatternId::from_u64(pattern_id),
        note_ids.into_iter().map(|note_id| note_id.into()).collect(),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Paste: Reads clipboard, creates new notes, creates Batch Add action
pub fn paste_pattern_notes(
    ctx: &DawContext,
    target_pattern_id: u64,
    playhead_tick: u64,
    target_key: Option<u8>,
) -> Result<Vec<UiNote>, String> {
    project_ctx!(ctx);
    let notes = clipboard_api::paste_notes(
        ctx,
        PatternId::from_u64(target_pattern_id),
        playhead_tick,
        target_key,
        |note| UiNote::from(note),
    )
    .map_err(|e| format!("{}", e))?;
    Ok(notes)
}

/// Delete notes in group. useful for range and group deletion
pub fn delete_pattern_notes(
    ctx: &DawContext,
    pattern_id: u64,
    note_ids: Vec<u32>,
) -> Result<(), String> {
    project_ctx!(ctx);
    let note_ids_typed = note_ids.into_iter().map(NoteId::from).collect();
    note_api::delete_notes_batch(ctx, PatternId::from_u64(pattern_id), note_ids_typed)
        .map_err(|e| format!("{}", e))?;

    Ok(())
}

// =============================================
// Clip Actions
// =============================================

/// Clips of one track that a paste or duplicate added.
#[frb(dart_metadata=("freezed"))]
pub struct UiLaneClips {
    pub track_id: u64,
    pub clips: Vec<UiClip>,
}

/// Why clips were not pasted or duplicated.
pub enum UiClipCloneError {
    /// Clips of several tracks can only be cloned within their own tracks.
    OtherLanes,
    /// Any other reason, in words.
    Failed(String),
}

impl From<anyhow::Error> for UiClipCloneError {
    fn from(error: anyhow::Error) -> Self {
        if error.is::<ClipLaneError>() {
            Self::OtherLanes
        } else {
            Self::Failed(error.to_string())
        }
    }
}

fn lane_clips_to_ui(lanes: &[LaneClips], scale: TickScale) -> Vec<UiLaneClips> {
    lanes
        .iter()
        .map(|lane| UiLaneClips {
            track_id: lane.track_id.to_u64(),
            clips: lane
                .clips
                .iter()
                .map(|clip| UiClip::new(clip, scale))
                .collect(),
        })
        .collect()
}

/// Copies the selected clips of any number of tracks to the clipboard.
pub fn copy_clips(ctx: &DawContext, clips: Vec<UiSelectedClips>) {
    project_ctx!(ctx);
    clipboard_api::copy_clips(ctx, &selected_clips(clips))
}

/// Copies the selected clips of any number of tracks to the clipboard and deletes them, as one
/// undo step.
pub fn cut_clips(ctx: &DawContext, clips: Vec<UiSelectedClips>) {
    project_ctx!(ctx);
    clipboard_api::cut_clips(ctx, &selected_clips(clips));
}

/// Pastes the clipboard clips with the earliest at `paste_start_tick`, keeping their spacing.
///
/// Clips copied from one track go to the target track. Clips of several tracks each go to their
/// own track, so the target must be one of those.
pub fn paste_clips(
    ctx: &DawContext,
    target_track_id: u64,
    paste_start_tick: u32,
) -> Result<Vec<UiLaneClips>, UiClipCloneError> {
    project_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    let start = ClipTimeUnit::Ticks {
        start_time: paste_start_tick,
        loop_length: 0,
        offset_start: 0,
    };
    let pasted = clipboard_api::paste_clips(ctx, TrackId::from_u64(target_track_id), &start)?;
    Ok(lane_clips_to_ui(&pasted, scale))
}

/// Duplicates the selected clips `delta_ticks` later, each on its own track, as one undo step.
/// The clipboard stays as it is.
pub fn duplicate_clips(
    ctx: &DawContext,
    clips: Vec<UiSelectedClips>,
    delta_ticks: u64,
) -> Result<Vec<UiLaneClips>, UiClipCloneError> {
    project_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    let duplicated = clip_api::duplicate_clip_lanes(ctx, &selected_clips(clips), delta_ticks)?;
    Ok(lane_clips_to_ui(&duplicated, scale))
}

/// Delete specified clips from a track with history support.
pub fn delete_clips(ctx: &DawContext, track_id: u64, clip_ids: Vec<u64>) -> Result<(), String> {
    project_ctx!(ctx);
    let clip_ids_typed = clip_ids.into_iter().map(ClipId::from_u64).collect();
    clip_api::batch_delete_clips(ctx, TrackId::from_u64(track_id), clip_ids_typed)
        .map_err(|e| format!("{}", e))?;

    Ok(())
}

/// Move a clip to a new timeline start tick, optionally changing tracks.
pub fn move_clip(
    ctx: &DawContext,
    old_track_id: u64,
    new_track_id: u64,
    clip_id: u64,
    new_start_time: u64,
) -> Result<(), String> {
    project_ctx!(ctx);
    clip_api::move_clip(
        ctx,
        TrackId::from_u64(old_track_id),
        TrackId::from_u64(new_track_id),
        ClipId::from_u64(clip_id),
        new_start_time,
    )
    .map_err(|e| format!("{}", e))?;

    Ok(())
}

/// Resize a clip at a timeline tick, updating sample dimensions for audio.
/// Supports both left (slip edit) and right edge resizing with history support.
pub fn resize_clip(
    ctx: &DawContext,
    track_id: u64,
    clip_id: u64,
    edge: UiResizeEdge,
    new_time_val: u64,
) -> Result<(), String> {
    project_ctx!(ctx);
    clip_api::resize_clip(
        ctx,
        TrackId::from_u64(track_id),
        ClipId::from_u64(clip_id),
        edge.into(),
        new_time_val,
        false,
    )
    .map_err(|e| format!("{}", e))?;

    Ok(())
}

// ==================================
// Getters
// ==================================

pub fn get_clipboard_contents(ctx: &DawContext) -> UiClipboardContent {
    read_ctx!(ctx);
    let scale = project_scale(&ctx.app_state);
    clipboard_api::get_clipboard_contents(ctx, |clipboard_ref| {
        UiClipboardContent::new(clipboard_ref, scale)
    })
}
