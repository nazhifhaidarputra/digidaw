use karbeat_audio::context::DawContext;
use karbeat_core::core::history::Edit;
use karbeat_core::core::project::{CueMarker, LoopRegion, PunchRegion};
use karbeat_core::shared::id::CueMarkerId;
use karbeat_utils::color::Color;

/// Sets the song loop region, or clears it with `None`, and queues it to the audio thread.
///
/// Setting the region it already has records nothing.
pub fn set_loop_region(ctx: &mut DawContext, region: Option<(u64, u64)>) -> anyhow::Result<()> {
    let region = region
        .map(|(start, end)| LoopRegion::new(start, end))
        .transpose()?;
    ctx.edit_dragged("Change Loop Region", 0, |edit| {
        edit.timeline.loop_region = region;
        Ok(())
    })
}

/// Sets the part of the song that takes record while punching, or clears it with `None`, and
/// queues it to the audio thread.
///
/// Setting the region it already has records nothing.
pub fn set_punch_region(ctx: &mut DawContext, region: Option<(u64, u64)>) -> anyhow::Result<()> {
    let region = region
        .map(|(punch_in, punch_out)| PunchRegion::new(punch_in, punch_out))
        .transpose()?;
    ctx.edit_dragged("Change Punch Region", 0, |edit| {
        edit.timeline.punch_region = region;
        Ok(())
    })
}

/// Adds a cue marker at `tick`. Without a name it is numbered after the existing markers.
pub fn add_cue_marker(
    ctx: &mut DawContext,
    tick: u64,
    name: Option<String>,
) -> anyhow::Result<CueMarkerId> {
    ctx.edit("Add Cue Marker", |edit| {
        let timeline = &mut edit.timeline;
        let name =
            name.unwrap_or_else(|| format!("Marker {}", timeline.markers.len().saturating_add(1)));
        Ok(timeline.add_marker(CueMarker {
            name,
            tick,
            ..CueMarker::default()
        })?)
    })
}

/// Replaces a cue marker's name, position, and color (`#RRGGBB` or `#RRGGBBAA`).
///
/// An edit that only changes the position is recorded as a move, so dragging a marker undoes
/// in one step.
pub fn update_cue_marker(
    ctx: &mut DawContext,
    id: CueMarkerId,
    name: String,
    tick: u64,
    color: &str,
) -> anyhow::Result<()> {
    let color = Color::new_from_string(color).ok_or_else(|| {
        anyhow::anyhow!("Invalid color format. Use hex string like #RRGGBB or #RRGGBBAA")
    })?;
    let current = ctx
        .app_state
        .timeline
        .markers
        .get(id)
        .ok_or_else(|| anyhow::anyhow!("Cue marker not found"))?;
    let updated = CueMarker { name, tick, color };
    let only_moved = current.name == updated.name.trim() && current.color == updated.color;
    let change = |edit: &mut Edit<'_>| Ok(edit.timeline.update_marker(id, updated)?);
    if only_moved {
        ctx.edit_dragged("Move Cue Marker", id.to_u64(), change)
    } else {
        ctx.edit("Edit Cue Marker", change)
    }
}

/// Removes a cue marker.
pub fn remove_cue_marker(ctx: &mut DawContext, id: CueMarkerId) -> anyhow::Result<()> {
    ctx.edit("Remove Cue Marker", |edit| {
        edit.timeline.remove_marker(id)?;
        Ok(())
    })
}
