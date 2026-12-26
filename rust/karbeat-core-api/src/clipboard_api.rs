use karbeat_audio::context::DawContext;
use karbeat_core::{
    core::project::{Clip, ClipboardContent, Note, clip::ClipTimeUnit},
    shared::{ClipId, NoteId, PatternId, TrackId},
};

/// Maps the current project clipboard without exposing mutable clipboard state.
pub fn get_clipboard_contents<T, F>(ctx: &DawContext, mapper: F) -> T
where
    F: FnOnce(&ClipboardContent) -> T,
{
    let app = &ctx.app_state;
    mapper(&app.clipboard)
}

/// Copies selected notes from a pattern into the project clipboard and maps the copied payload.
pub fn copy_pattern_notes<T, F>(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_ids: Vec<NoteId>,
    mapper: F,
) -> anyhow::Result<T>
where
    F: FnOnce(&ClipboardContent) -> T,
{
    let app = ctx.app_state.unrecorded();

    app.copy_pattern_notes_batch(pattern_id, &note_ids)?;

    // Pass the internal reference to the closure before the lock drops
    Ok(mapper(&app.clipboard))
}

/// Pastes clipboard notes into a target pattern at the requested tick/key anchor.
pub fn paste_notes<T, F>(
    ctx: &mut DawContext,
    target_pattern_id: PatternId,
    playhead_tick: u64,
    target_key: Option<u8>,
    mapper: F,
) -> anyhow::Result<Vec<T>>
where
    F: Fn(&Note) -> T,
{
    let inserted_notes = ctx.edit("Paste Notes", |edit| {
        edit.paste_pattern_notes_batch(&target_pattern_id, playhead_tick, target_key)
    })?;
    Ok(inserted_notes.iter().map(mapper).collect())
}

/// Copies selected notes to the clipboard and removes them in one reversible operation.
pub fn cut_notes(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_ids: Vec<NoteId>,
) -> anyhow::Result<()> {
    if note_ids.is_empty() {
        return Ok(());
    }
    ctx.edit("Cut Notes", |edit| {
        edit.cut_pattern_notes_batch(pattern_id, &note_ids)?;
        Ok(())
    })
}

/// Copies clips from one track into the project clipboard without changing the timeline.
pub fn copy_clips(ctx: &mut DawContext, source_track_id: TrackId, clip_ids: &[ClipId]) {
    if clip_ids.is_empty() {
        return;
    }

    let app = ctx.app_state.unrecorded();
    let _ = app.copy_clip_batch(source_track_id, clip_ids);
}

/// Copies clips into the clipboard, removes them from the source track, and updates history.
pub fn cut_clips(ctx: &mut DawContext, source_track_id: TrackId, clip_ids: Vec<ClipId>) {
    if clip_ids.is_empty() {
        return;
    }
    ctx.edit_always("Cut Clips", |edit| {
        edit.cut_clipboard_clip_batch(source_track_id, &clip_ids);
    });
}

/// Pastes clipboard clips relative to a destination track and timeline anchor.
pub fn paste_clips(
    ctx: &mut DawContext,
    target_track_id: TrackId,
    paste_start_time: ClipTimeUnit,
) -> anyhow::Result<Vec<Clip>> {
    ctx.edit("Paste Clips", |edit| {
        edit.paste_clip_batch(target_track_id, paste_start_time)
    })
}
