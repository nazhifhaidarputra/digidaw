//! Opening empty room in the arrangement.

use karbeat_audio::context::DawContext;
use karbeat_core::{
    core::{
        history::{Edit, actions::ClipsRifted},
        project::TimeRift,
    },
    shared::id::AutomationId,
};

/// Tears the arrangement apart at `at_tick` and opens `length_ticks` of empty room there, as one
/// undo step.
///
/// Clips and automation regions that span the tick are cut at it. Everything at or after it
/// moves later on every track and automation lane, with the cue markers, the loop region, and
/// the punch region. Nothing is recorded when there is nothing after the tick, and nothing changes
/// when the rift fails.
pub fn open_time_rift(ctx: &mut DawContext, at_tick: u64, length_ticks: u64) -> anyhow::Result<()> {
    let rift = TimeRift::new(at_tick, length_ticks)?;
    ctx.app_state.check_rift_room(rift)?;
    ctx.edit("Time Rift", |edit| {
        for (track, clip) in edit.clips_cut_by(rift) {
            edit.slice_clip(&track, &clip, u64::from(rift.at()))?;
        }
        if edit.has_clips_after(rift) {
            edit.apply(ClipsRifted::new(rift))?;
        }
        shift_lanes(edit, rift);
        shift_markers_and_regions(edit, rift);
        Ok(())
    })
}

fn shift_lanes(edit: &mut Edit<'_>, rift: TimeRift) {
    let changed: Vec<AutomationId> = edit
        .automation_pool
        .iter()
        .filter(|(_, lane)| lane.is_changed_by(rift))
        .map(|(id, _)| id)
        .collect();
    for id in changed {
        if let Some(lane) = edit.automation_pool.get_mut(id) {
            lane.open_rift(rift);
        }
    }
}

fn shift_markers_and_regions(edit: &mut Edit<'_>, rift: TimeRift) {
    let timeline = &mut *edit.timeline;
    rift.shift_markers(&mut timeline.markers);
    timeline.loop_region = timeline.loop_region.map(|region| rift.shift_loop(region));
    timeline.punch_region = timeline.punch_region.map(|region| rift.shift_punch(region));
}
