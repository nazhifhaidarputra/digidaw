//! Opening empty room in the arrangement.

use std::mem::replace;

use karbeat_audio::context::DawContext;
use karbeat_core::{
    core::{
        history::{
            EngineSync,
            actions::{
                AutomationChanged, ClipEditRecorder, ClipsRifted, CueMarkersChanged,
                LoopRegionChanged, PunchRegionChanged,
            },
        },
        project::TimeRift,
    },
    shared::{ClipId, TrackId},
};

use crate::timeline_selection_api::as_one_step;

const LABEL: &str = "Time Rift";

/// Tears the arrangement apart at `at_tick` and opens `length_ticks` of empty room there, as one
/// undo step.
///
/// Clips and automation regions that span the tick are cut at it. Everything at or after it
/// moves later on every track and automation lane, with the cue markers, the loop region, and
/// the punch region. Nothing is recorded when there is nothing after the tick.
pub fn open_time_rift(ctx: &mut DawContext, at_tick: u64, length_ticks: u64) -> anyhow::Result<()> {
    let rift = TimeRift::new(at_tick, length_ticks)?;
    ctx.app_state.check_rift_room(rift)?;
    let sync = as_one_step(ctx, LABEL, |ctx| {
        cut_clips(ctx, rift)?;
        Ok(shift_arrangement(ctx, rift))
    })?;
    ctx.apply_engine_sync(sync);
    Ok(())
}

/// Cuts the clips that span the rift, so their second halves start at it.
fn cut_clips(ctx: &mut DawContext, rift: TimeRift) -> anyhow::Result<()> {
    let cuts = ctx.app_state.clips_cut_by(rift);
    if cuts.is_empty() {
        return Ok(());
    }
    let (tracks, clips): (Vec<TrackId>, Vec<ClipId>) = cuts.iter().copied().unzip();
    let recorder = ClipEditRecorder::begin(&ctx.app_state, LABEL, &tracks, &clips);
    let cut = cuts.iter().try_for_each(|(track, clip)| {
        ctx.app_state
            .slice_clip(track, clip, u64::from(rift.at()))
            .map(|_| ())
    });
    // Recorded even when a cut fails, so undo reverts the ones before it.
    let action = recorder.finish(&mut ctx.app_state);
    ctx.push_history(action);
    cut
}

/// Moves everything at or after the rift and returns what the engine must republish.
fn shift_arrangement(ctx: &mut DawContext, rift: TimeRift) -> EngineSync {
    let mut sync = EngineSync::none();

    if ctx.app_state.has_clips_after(rift) {
        ctx.app_state.open_rift_in_clips(rift);
        ctx.push_history(ClipsRifted::new(rift));
        sync.merge(EngineSync::track_graph());
    }

    let mut lanes = Vec::new();
    for (id, lane) in &mut ctx.app_state.automation_pool {
        if lane.is_changed_by(rift) {
            lanes.push((id, lane.clone()));
            lane.open_rift(rift);
            sync.merge(EngineSync::lane(id));
        }
    }
    if !lanes.is_empty() {
        ctx.push_history(AutomationChanged::of_lanes(LABEL, lanes));
    }

    let timeline = &mut ctx.app_state.timeline;
    let previous_markers = timeline.markers.clone();
    rift.shift_markers(&mut timeline.markers);
    let markers_moved = timeline
        .markers
        .values()
        .zip(previous_markers.values())
        .any(|(marker, previous)| marker.tick != previous.tick);
    let loop_region = timeline.loop_region.map(|region| rift.shift_loop(region));
    let previous_loop = replace(&mut timeline.loop_region, loop_region);
    let punch_region = timeline.punch_region.map(|region| rift.shift_punch(region));
    let previous_punch = replace(&mut timeline.punch_region, punch_region);

    if markers_moved {
        ctx.push_history(CueMarkersChanged::new(previous_markers, LABEL));
    }
    if previous_loop != loop_region {
        ctx.push_history(LoopRegionChanged::new(previous_loop));
        sync.merge(EngineSync::loop_region());
    }
    if previous_punch != punch_region {
        ctx.push_history(PunchRegionChanged::new(previous_punch));
        sync.merge(EngineSync::punch_region());
    }
    sync
}
