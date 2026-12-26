use karbeat_audio::context::DawContext;
use karbeat_core::core::project::clip::{
    Clip, ClipSourceType, ClipTimeUnit, MadeUnique, ResizeEdge, SUBTICKS_PER_TICK,
};
use karbeat_core::core::project::clip_modulation::ClipModulation;
use karbeat_core::core::project::envelope::GainEnvelope;
use karbeat_core::core::project::{ApplicationState, LaneClips};
use karbeat_core::shared::id::*;

use crate::audio_analysis_api;

/// Resolves a clip through its track and maps the borrowed clip value.
pub fn get_clip<T, F>(
    ctx: &DawContext,
    track_id: TrackId,
    clip_id: ClipId,
    mapper: F,
) -> anyhow::Result<T>
where
    F: FnOnce(&Clip) -> T,
{
    let app = &ctx.app_state;
    let clip = app
        .get_clip(&track_id, &clip_id)
        .ok_or_else(|| anyhow::anyhow!("Clip {:?} not found in track {:?}", clip_id, track_id))?;

    Ok(mapper(&clip))
}

/// Creates a clip on a compatible track, records history, and updates the render graph.
pub fn add_clip(
    ctx: &mut DawContext,
    source_id: Option<u64>,
    source_type: ClipSourceType,
    track_id: TrackId,
    start_time: u32,
) -> anyhow::Result<Clip> {
    ctx.edit("Add Clip", |edit| {
        edit.create_new_clip(source_id, source_type, track_id, start_time)
    })
    .inspect_err(|error| tracing::error!("Error creating clip: {error:?}"))
}

#[inline(always)]
/// Renames an existing clip and records the reversible project mutation.
pub fn rename_clip(ctx: &mut DawContext, clip_id: ClipId, new_name: &str) -> anyhow::Result<()> {
    ctx.edit("Rename Clip", |edit| edit.rename_clip(clip_id, new_name))
}

/// Removes a clip from its track and project pool, recording enough state for undo.
pub fn delete_clip(
    ctx: &mut DawContext,
    track_id: TrackId,
    clip_id: ClipId,
) -> anyhow::Result<Clip> {
    ctx.edit("Delete Clip", |edit| {
        edit.delete_clip_from_track(track_id, clip_id)
    })
}

/// Moves a clip to a compatible track and start tick as one reversible operation.
pub fn move_clip(
    ctx: &mut DawContext,
    source_track_id: TrackId,
    target_track_id: TrackId,
    clip_id: ClipId,
    new_start_time: u64,
) -> anyhow::Result<Clip> {
    ctx.app_state
        .get_clip(&source_track_id, &clip_id)
        .ok_or_else(|| anyhow::anyhow!("Clip {clip_id} not found in track {source_track_id}"))?;
    ctx.edit("Move Clip", |edit| {
        edit.move_clip(source_track_id, target_track_id, clip_id, new_start_time)
    })
}

/// Changes a clip boundary while preserving the clip type's source/pattern semantics.
///
/// With `stretch`, an audio clip's audio is stretched to the new length instead of trimmed,
/// like the timeline's stretch mode; other clips resize as usual.
pub fn resize_clip(
    ctx: &mut DawContext,
    track_id: TrackId,
    clip_id: ClipId,
    edge: ResizeEdge,
    new_time_val: u64,
    stretch: bool,
) -> anyhow::Result<Clip> {
    let clip = ctx
        .app_state
        .get_clip(&track_id, &clip_id)
        .ok_or_else(|| anyhow::anyhow!("Clip {:?} not found in track {:?}", clip_id, track_id))?;
    if stretch && audio_analysis_api::is_audio_clip(&ctx.app_state, clip_id) {
        let delta = resize_delta(&clip.time, edge, new_time_val, &ctx.app_state);
        let stretched =
            audio_analysis_api::stretch_resize_clips(ctx, track_id, &[clip_id], edge, delta)?;
        // Nothing to stretch when the length did not change.
        return Ok(stretched.into_iter().next().unwrap_or(clip));
    }
    ctx.edit("Resize Clip", |edit| {
        edit.resize_clip(track_id, clip_id, edge, new_time_val)
    })
}

/// Splits a clip at an interior project tick and returns the newly created right-hand clip.
pub fn slice_clip(
    ctx: &mut DawContext,
    track_id: TrackId,
    clip_id: ClipId,
    cut_point: u64,
) -> anyhow::Result<(Clip, Clip)> {
    ctx.app_state
        .get_clip(&track_id, &clip_id)
        .ok_or_else(|| anyhow::anyhow!("Clip {:?} not found in track {:?}", clip_id, track_id))?;
    ctx.edit("Slice Clip", |edit| {
        edit.slice_clip(&track_id, &clip_id, cut_point)
    })
}

/// Deletes selected clips in one history entry and returns the clips actually removed.
pub fn batch_delete_clips(
    ctx: &mut DawContext,
    track_id: TrackId,
    clip_ids: Vec<ClipId>,
) -> anyhow::Result<()> {
    ctx.edit("Delete Clips", |edit| {
        for clip_id in clip_ids {
            // Clips that are already gone are skipped.
            drop(edit.delete_clip_from_track(track_id, clip_id));
        }
        Ok(())
    })
}

/// Applies a common track/tick movement to selected clips as one reversible mutation.
pub fn batch_move_clips(
    ctx: &mut DawContext,
    source_track_id: TrackId,
    target_track_id: TrackId,
    clip_ids: Vec<ClipId>,
    delta_ticks: i64,
) -> anyhow::Result<Vec<Clip>> {
    ctx.edit("Move Clips", |edit| {
        edit.move_clip_batch(source_track_id, target_track_id, clip_ids, delta_ticks)
            .map_err(anyhow::Error::msg)
    })
}

/// Resizes selected clips as one reversible mutation and republishes the track graph once.
///
/// With `stretch`, audio clips stretch their audio to the new length; the rest are trimmed
/// or extended.
pub fn batch_resize_clips(
    ctx: &mut DawContext,
    track_id: TrackId,
    clip_ids: Vec<ClipId>,
    edge: ResizeEdge,
    delta_ticks: i64,
    stretch: bool,
) -> anyhow::Result<Vec<Clip>> {
    let (stretching, clip_ids): (Vec<ClipId>, Vec<ClipId>) = clip_ids
        .into_iter()
        .partition(|id| stretch && audio_analysis_api::is_audio_clip(&ctx.app_state, *id));
    ctx.edit_together("Resize Clips", |ctx| {
        let mut resized = if stretching.is_empty() {
            Vec::new()
        } else {
            audio_analysis_api::stretch_resize_clips(ctx, track_id, &stretching, edge, delta_ticks)?
        };
        if !clip_ids.is_empty() {
            resized.extend(ctx.edit("Resize Clips", |edit| {
                edit.resize_clip_batch(track_id, clip_ids, edge, delta_ticks)
                    .map_err(anyhow::Error::msg)
            })?);
        }
        Ok(resized)
    })
}

/// Start and length of `time` on the timeline. Legacy sample-based clips report samples.
fn timeline_span(time: &ClipTimeUnit, app: &ApplicationState) -> (u64, u64) {
    match *time {
        ClipTimeUnit::Audio {
            start_tick,
            loop_length,
            ..
        } => (
            start_tick,
            ClipTimeUnit::samples_to_ticks(
                loop_length,
                app.transport.bpm,
                app.audio_config.sample_rate,
            ),
        ),
        ClipTimeUnit::TempoAudio {
            start_tick,
            loop_length,
            ..
        } => (start_tick, loop_length.div_ceil(SUBTICKS_PER_TICK)),
        ClipTimeUnit::Samples {
            start_time,
            loop_length,
            ..
        } => (start_time, loop_length),
        ClipTimeUnit::Ticks {
            start_time,
            loop_length,
            ..
        } => (u64::from(start_time), u64::from(loop_length)),
    }
}

/// Tick distance from the dragged edge of `time` to `new_time_val`, the edge's new position.
fn resize_delta(
    time: &ClipTimeUnit,
    edge: ResizeEdge,
    new_time_val: u64,
    app: &ApplicationState,
) -> i64 {
    let (start, length) = timeline_span(time, app);
    let edge_position = match edge {
        ResizeEdge::Right => start + length,
        ResizeEdge::Left => start,
    };
    new_time_val as i64 - edge_position as i64
}

/// Atomically duplicate a selected clip group at predetermined native-unit
/// start positions. This operation does not read or modify the clipboard.
pub fn batch_duplicate_clip_groups(
    ctx: &mut DawContext,
    track_id: TrackId,
    clip_ids: Vec<ClipId>,
    group_start_times: Vec<u64>,
) -> anyhow::Result<Vec<Clip>> {
    ctx.edit("Duplicate Clips", |edit| {
        edit.duplicate_clip_groups(track_id, &clip_ids, &group_start_times)
            .map_err(anyhow::Error::msg)
    })
}

/// Duplicates clips of several tracks `delta_ticks` later, each on its own track, as one
/// reversible operation. This operation does not read or modify the clipboard.
///
/// A clip that is not on the track it is listed under fails the whole operation with
/// [`ClipLaneError`](karbeat_core::core::project::ClipLaneError).
pub fn duplicate_clip_lanes(
    ctx: &mut DawContext,
    lanes: &[(TrackId, Vec<ClipId>)],
    delta_ticks: u64,
) -> anyhow::Result<Vec<LaneClips>> {
    ctx.edit("Duplicate Clips", |edit| {
        edit.duplicate_clip_lanes(lanes, delta_ticks)
    })
}

/// Gives selected clips their own copies of the waveforms or patterns they share (hard copy),
/// as one reversible operation. Clips whose content is already unique are left unchanged.
pub fn make_clips_unique(
    ctx: &mut DawContext,
    track_id: TrackId,
    clip_ids: Vec<ClipId>,
) -> anyhow::Result<MadeUnique> {
    ctx.edit("Make Clips Unique", |edit| {
        edit.make_clips_unique(track_id, &clip_ids)
    })
}

/// Replaces an audio clip's own gain envelope as one reversible operation.
pub fn set_clip_envelope(
    ctx: &mut DawContext,
    clip_id: ClipId,
    envelope: GainEnvelope,
) -> anyhow::Result<Clip> {
    ctx.edit("Edit Clip Envelope", |edit| {
        edit.set_clip_envelope(clip_id, envelope)
    })
}

/// Replaces an audio clip's pan and pitch curves and loop as one reversible operation.
pub fn set_clip_modulation(
    ctx: &mut DawContext,
    clip_id: ClipId,
    modulation: ClipModulation,
) -> anyhow::Result<Clip> {
    ctx.edit("Edit Clip Modulation", |edit| {
        edit.set_clip_modulation(clip_id, modulation)
    })
}

/// How [`retime_clips`] moves the start and end of each clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipRetiming {
    /// Snaps starts and ends to the nearest multiple of the step; clips keep at least one step.
    Quantize { step_ticks: u64 },
    /// Snaps starts to the nearest multiple of the step, keeping lengths.
    QuantizeStart { step_ticks: u64 },
    /// Makes each clip end where the next later clip among the given clips starts. Clips at
    /// the last start keep their length.
    Legato,
}

impl ClipRetiming {
    fn label(self) -> &'static str {
        match self {
            Self::Quantize { .. } => "Quantize Clips",
            Self::QuantizeStart { .. } => "Quantize Clip Starts",
            Self::Legato => "Legato Clips",
        }
    }
}

/// `tick` rounded to the nearest multiple of `step`, which is positive.
fn snap(tick: u64, step: u64) -> u64 {
    tick.saturating_add(step / 2)
        .checked_div(step)
        .map_or(tick, |steps| steps.saturating_mul(step))
}

/// The new `(start, end)` tick span of each of `spans` under `timing`, in the same order.
fn retimed_spans(spans: &[(u64, u64)], timing: ClipRetiming) -> Vec<(u64, u64)> {
    match timing {
        ClipRetiming::Quantize { step_ticks } => spans
            .iter()
            .map(|&(start, end)| {
                let start = snap(start, step_ticks);
                (
                    start,
                    snap(end, step_ticks).max(start.saturating_add(step_ticks)),
                )
            })
            .collect(),
        ClipRetiming::QuantizeStart { step_ticks } => spans
            .iter()
            .map(|&(start, end)| {
                let snapped = snap(start, step_ticks);
                (snapped, snapped.saturating_add(end.saturating_sub(start)))
            })
            .collect(),
        ClipRetiming::Legato => {
            let mut starts: Vec<u64> = spans.iter().map(|&(start, _)| start).collect();
            starts.sort_unstable();
            starts.dedup();
            spans
                .iter()
                .map(|&(start, end)| {
                    let next = starts.iter().copied().find(|&next| next > start);
                    (start, next.unwrap_or(end))
                })
                .collect()
        }
    }
}

/// Quantizes or legatos clips of one track as one reversible operation and returns the clips
/// that changed. Audio clips are trimmed or extended, never stretched. Legacy sample-based
/// clips are left unchanged.
pub fn retime_clips(
    ctx: &mut DawContext,
    track_id: TrackId,
    clip_ids: &[ClipId],
    timing: ClipRetiming,
) -> anyhow::Result<Vec<Clip>> {
    if let ClipRetiming::Quantize { step_ticks } | ClipRetiming::QuantizeStart { step_ticks } =
        timing
    {
        anyhow::ensure!(step_ticks > 0, "Quantize step must be positive");
    }
    let mut ids = Vec::with_capacity(clip_ids.len());
    let mut spans = Vec::with_capacity(clip_ids.len());
    for &clip_id in clip_ids {
        let clip = ctx
            .app_state
            .get_clip(&track_id, &clip_id)
            .ok_or_else(|| anyhow::anyhow!("Clip {clip_id:?} not found in track {track_id:?}"))?;
        if matches!(clip.time, ClipTimeUnit::Samples { .. }) {
            continue;
        }
        let (start, length) = timeline_span(&clip.time, &ctx.app_state);
        ids.push(clip_id);
        spans.push((start, start.saturating_add(length)));
    }

    ctx.edit(timing.label(), |edit| {
        let mut changed = Vec::new();
        for ((clip_id, (start, end)), (new_start, new_end)) in ids
            .into_iter()
            .zip(spans.iter().copied())
            .zip(retimed_spans(&spans, timing))
        {
            let mut clip = None;
            if new_start != start {
                clip = Some(edit.move_clip(track_id, track_id, clip_id, new_start)?);
            }
            if new_end.saturating_sub(new_start) != end.saturating_sub(start) {
                clip = Some(edit.resize_clip(track_id, clip_id, ResizeEdge::Right, new_end)?);
            }
            changed.extend(clip);
        }
        Ok(changed)
    })
}
