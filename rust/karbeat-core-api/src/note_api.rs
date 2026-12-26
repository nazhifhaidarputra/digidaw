use karbeat_audio::context::DawContext;
use karbeat_core::core::project::track::midi::Pattern;
use karbeat_core::core::project::track::note_transform::{self, NoteEdit, NoteParams};
use karbeat_core::core::project::{Note, NoteId};
use karbeat_core::shared::id::*;

/// Adds a note to a MIDI pattern, records history, and republishes the track graph.
pub fn add_note(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    key: u8,
    start_tick: u64,
    duration: Option<u64>,
) -> anyhow::Result<Note> {
    ctx.edit("Add Note", |edit| {
        edit.add_note_to_pattern(pattern_id, key, start_tick, duration)
    })
}

/// Removes one note from a MIDI pattern and records the removed note for undo.
pub fn delete_note(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_id: NoteId,
) -> anyhow::Result<Note> {
    ctx.edit("Delete Note", |edit| {
        edit.delete_note_from_pattern(pattern_id, note_id)
    })
}

/// Changes a note's start tick and key while preserving its remaining parameters.
pub fn move_note(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_id: NoteId,
    new_start_tick: u64,
    new_key: u8,
) -> anyhow::Result<Note> {
    ctx.edit("Move Notes", |edit| {
        let (note, ..) = edit.move_note_in_pattern(pattern_id, note_id, new_start_tick, new_key)?;
        Ok(note)
    })
}

/// Changes a note's duration and records its previous duration for undo.
pub fn resize_note(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_id: NoteId,
    new_duration: u64,
) -> anyhow::Result<Note> {
    ctx.edit("Resize Notes", |edit| {
        let (note, _) = edit.resize_note_in_pattern(pattern_id, note_id, new_duration)?;
        Ok(note)
    })
}

/// Updates optional velocity, release velocity, and mute values for one note.
pub fn change_note_params(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_id: NoteId,
    velocity: Option<u8>,
    probability: Option<f32>,
    micro_offset: Option<i8>,
    mute: Option<bool>,
) -> anyhow::Result<Note> {
    ctx.edit("Change Note Parameters", |edit| {
        edit.change_note_params_in_pattern(
            pattern_id,
            note_id,
            velocity,
            probability,
            micro_offset,
            mute,
        )
    })
}

/// Add notes in batch
///
/// ## Parameters
/// * pattern_id: [PatternId]
/// * new_notes: Vector of tuples that contains (key, start_tick, duration)
pub fn add_notes_batch(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    notes_data: Vec<(u8, u64, Option<u64>)>,
) -> anyhow::Result<Vec<Note>> {
    ctx.edit("Add Notes", |edit| {
        edit.add_notes_to_pattern_batch(pattern_id, &notes_data)
    })
}

/// Removes selected notes from one pattern as a single history action.
pub fn delete_notes_batch(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_ids: Vec<NoteId>,
) -> anyhow::Result<()> {
    ctx.edit("Delete Notes", |edit| {
        edit.delete_notes_from_pattern_batch(pattern_id, &note_ids)?;
        Ok(())
    })
}

/// Updates is Vec of (note_id, new_tick, new_key)
pub fn move_notes_batch(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    updates: Vec<(NoteId, u64, u8)>, // (note_id, new_tick, new_key)
) -> anyhow::Result<Vec<Note>> {
    ctx.edit("Move Notes", |edit| {
        let moved = edit.move_notes_in_pattern_batch(pattern_id, &updates)?;
        Ok(moved.into_iter().map(|(note, ..)| note).collect())
    })
}

/// updates is Vec of (note id, new size)
pub fn resize_notes_batch(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    updates: Vec<(NoteId, u64)>, // (note_id, new_duration)
) -> anyhow::Result<Vec<Note>> {
    ctx.edit("Resize Notes", |edit| {
        let resized = edit.resize_notes_in_pattern_batch(pattern_id, &updates)?;
        Ok(resized.into_iter().map(|(note, _)| note).collect())
    })
}

// ==============================================================================
// Piano-roll transforms
// ==============================================================================
//
// Each transform applies to the given notes, or to the whole pattern when `note_ids` is empty,
// commits as one undo step, and returns the resulting pattern.

fn commit_note_edit(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    label: &'static str,
    note_edit: NoteEdit,
) -> anyhow::Result<Pattern> {
    ctx.edit(label, |edit| edit.apply_note_edit(pattern_id, note_edit))?;
    ctx.app_state
        .pattern_pool
        .get(pattern_id)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("Pattern {} not found", pattern_id.to_u32()))
}

fn transform_notes(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    label: &'static str,
    note_ids: &[NoteId],
    transform: impl FnOnce(&[Note]) -> anyhow::Result<NoteEdit>,
) -> anyhow::Result<Pattern> {
    let notes = ctx.app_state.pattern_notes_for(pattern_id, note_ids)?;
    let edit = transform(&notes)?;
    commit_note_edit(ctx, pattern_id, label, edit)
}

/// Snaps note starts and ends to the nearest multiple of `step_ticks`.
pub fn quantize_notes(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_ids: &[NoteId],
    step_ticks: u64,
) -> anyhow::Result<Pattern> {
    anyhow::ensure!(step_ticks > 0, "Quantize step must be positive");
    transform_notes(ctx, pattern_id, "Quantize Notes", note_ids, |notes| {
        Ok(note_transform::quantize(notes, step_ticks))
    })
}

/// Snaps only note starts to the nearest multiple of `step_ticks`, keeping lengths.
pub fn quantize_note_starts(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_ids: &[NoteId],
    step_ticks: u64,
) -> anyhow::Result<Pattern> {
    anyhow::ensure!(step_ticks > 0, "Quantize step must be positive");
    transform_notes(ctx, pattern_id, "Quantize Note Starts", note_ids, |notes| {
        Ok(note_transform::quantize_start(notes, step_ticks))
    })
}

/// Stretches each note to the start of the next note so the line plays legato.
pub fn legato_notes(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_ids: &[NoteId],
) -> anyhow::Result<Pattern> {
    transform_notes(ctx, pattern_id, "Legato Notes", note_ids, |notes| {
        Ok(note_transform::legato(notes))
    })
}

/// Randomizes note timing by up to `timing_ticks` and velocity by up to `velocity_amount`.
/// The same `seed` reproduces the same result.
pub fn humanize_notes(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_ids: &[NoteId],
    timing_ticks: u64,
    velocity_amount: u8,
    seed: u64,
) -> anyhow::Result<Pattern> {
    transform_notes(ctx, pattern_id, "Humanize Notes", note_ids, |notes| {
        Ok(note_transform::humanize(
            notes,
            timing_ticks,
            velocity_amount,
            seed,
        ))
    })
}

/// Splits notes into pieces at every multiple of `step_ticks`.
pub fn chop_notes(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_ids: &[NoteId],
    step_ticks: u64,
) -> anyhow::Result<Pattern> {
    anyhow::ensure!(step_ticks > 0, "Chop step must be positive");
    transform_notes(ctx, pattern_id, "Chop Notes", note_ids, |notes| {
        Ok(note_transform::chop(notes, step_ticks))
    })
}

/// Cuts one note in two at `at_tick`.
pub fn slice_note(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_id: NoteId,
    at_tick: u64,
) -> anyhow::Result<Pattern> {
    transform_notes(ctx, pattern_id, "Slice Note", &[note_id], |notes| {
        let note = notes
            .first()
            .ok_or_else(|| anyhow::anyhow!("Note {} not found", note_id.to_u32()))?;
        Ok(note_transform::slice(note, at_tick))
    })
}

/// Transposes notes by `semitones`; fails if any note would leave the MIDI range.
pub fn transpose_notes(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_ids: &[NoteId],
    semitones: i32,
) -> anyhow::Result<Pattern> {
    transform_notes(ctx, pattern_id, "Transpose Notes", note_ids, |notes| {
        note_transform::transpose(notes, semitones)
    })
}

/// Scales the selection in time around its earliest note start. Starts and
/// durations both scale, so later notes travel and grow further.
pub fn stretch_notes(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_ids: &[NoteId],
    factor: f64,
) -> anyhow::Result<Pattern> {
    anyhow::ensure!(
        factor.is_finite() && factor > 0.0,
        "Stretch factor must be positive"
    );
    transform_notes(ctx, pattern_id, "Stretch Notes", note_ids, |notes| {
        Ok(note_transform::stretch(notes, factor))
    })
}

/// Moves notes by `delta_ticks` in time, stopping the group at tick 0.
pub fn shift_notes(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_ids: &[NoteId],
    delta_ticks: i64,
) -> anyhow::Result<Pattern> {
    transform_notes(ctx, pattern_id, "Shift Notes", note_ids, |notes| {
        Ok(note_transform::shift(notes, delta_ticks))
    })
}

/// Copies notes after themselves so the earliest copy starts at `start_tick`,
/// keeping their relative timing and parameters. Does not touch the clipboard.
pub fn duplicate_notes(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    note_ids: &[NoteId],
    start_tick: u64,
) -> anyhow::Result<Pattern> {
    transform_notes(ctx, pattern_id, "Duplicate Notes", note_ids, |notes| {
        Ok(note_transform::duplicate(notes, start_tick))
    })
}

/// Sets velocity, pan, and fine pitch per note, as one undo step.
pub fn set_note_params_batch(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    updates: &[(NoteId, NoteParams)],
) -> anyhow::Result<Pattern> {
    let ids: Vec<NoteId> = updates.iter().map(|(id, _)| *id).collect();
    if ids.is_empty() {
        return commit_note_edit(
            ctx,
            pattern_id,
            "Change Note Parameters",
            NoteEdit::default(),
        );
    }
    transform_notes(ctx, pattern_id, "Change Note Parameters", &ids, |notes| {
        Ok(NoteEdit {
            updates: notes
                .iter()
                .filter_map(|note| {
                    let (_, params) = updates.iter().find(|(id, _)| *id == note.id)?;
                    Some(note_transform::with_params(note, *params))
                })
                .collect(),
            additions: Vec::new(),
        })
    })
}

/// Inserts complete notes, keeping each one's velocity, pan, and pitch, such as when the draw
/// tool stamps copies of the selected notes.
pub fn add_note_copies(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    notes: Vec<Note>,
) -> anyhow::Result<Pattern> {
    commit_note_edit(
        ctx,
        pattern_id,
        "Duplicate Notes",
        NoteEdit {
            updates: Vec::new(),
            additions: notes,
        },
    )
}
