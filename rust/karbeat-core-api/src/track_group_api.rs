//! Track groups. Every change is one undo step; see [`karbeat_core::core::project::TrackGroup`]
//! for what a group does.

use anyhow::Context;
use karbeat_audio::{commands::MixerChannelTarget, context::DawContext, event::PluginTarget};
use karbeat_core::{
    core::project::TrackGroupError,
    shared::id::{BusId, TrackGroupId, TrackId},
};
use karbeat_utils::color::Color;

use crate::{
    external_plugin_api::{
        begin_delete_tracks, commit_removal, descriptor, execute_removal, track_targets,
    },
    project_api::capture_live_state,
};

/// Puts tracks into a new group where the first of them is. They leave the groups they were in.
pub fn create_track_group(
    ctx: &mut DawContext,
    name: &str,
    track_ids: &[TrackId],
) -> anyhow::Result<TrackGroupId> {
    ctx.edit("Group Tracks", |edit| {
        Ok(edit.create_track_group(name, track_ids)?)
    })
}

/// Moves a track to the end of a group, or out of its group when `group` is `None`.
pub fn set_track_group(
    ctx: &mut DawContext,
    track_id: TrackId,
    group: Option<TrackGroupId>,
) -> anyhow::Result<()> {
    let label = if group.is_some() {
        "Move Track to Group"
    } else {
        "Remove Track from Group"
    };
    ctx.edit(label, |edit| Ok(edit.set_track_group(track_id, group)?))
}

/// Renames a group.
pub fn rename_track_group(
    ctx: &mut DawContext,
    group: TrackGroupId,
    name: &str,
) -> anyhow::Result<()> {
    ctx.edit("Rename Group", |edit| {
        Ok(edit.rename_track_group(group, name)?)
    })
}

/// Colors a group and all of its tracks from a `#RRGGBB` or `#RRGGBBAA` hex string.
pub fn change_track_group_color(
    ctx: &mut DawContext,
    group: TrackGroupId,
    color: &str,
) -> anyhow::Result<()> {
    let color = Color::new_from_string(color)
        .context("Invalid color format. Use hex string like #RRGGBB or #RRGGBBAA")?;
    ctx.edit("Change Group Color", |edit| {
        Ok(edit.set_track_group_color(group, &color)?)
    })
}

/// Mutes or unmutes every track of a group, leaving the tracks' own mutes as they are.
pub fn set_track_group_mute(
    ctx: &mut DawContext,
    group: TrackGroupId,
    mute: bool,
) -> anyhow::Result<()> {
    ctx.edit("Mute Group", |edit| {
        edit.track_groups
            .get_mut(group)
            .ok_or(TrackGroupError::NotFound)?
            .mute = mute;
        Ok(())
    })
}

/// Solos or unsolos every track of a group, leaving the tracks' own solos as they are.
pub fn set_track_group_solo(
    ctx: &mut DawContext,
    group: TrackGroupId,
    solo: bool,
) -> anyhow::Result<()> {
    ctx.edit("Solo Group", |edit| {
        edit.track_groups
            .get_mut(group)
            .ok_or(TrackGroupError::NotFound)?
            .solo = solo;
        Ok(())
    })
}

/// Moves a whole group. `new_idx` counts the tracks that end up above it.
pub fn move_track_group(
    ctx: &mut DawContext,
    group: TrackGroupId,
    new_idx: usize,
) -> anyhow::Result<()> {
    ctx.edit("Move Group", |edit| {
        Ok(edit.move_track_group(group, new_idx)?)
    })
}

/// Sends the main output of every track in the group to `bus`, or to a new bus named after the
/// group when it is `None`. Returns the bus.
pub fn route_track_group_to_bus(
    ctx: &mut DawContext,
    group: TrackGroupId,
    bus: Option<BusId>,
) -> anyhow::Result<BusId> {
    ctx.edit("Route Group to Bus", |edit| {
        let name = &edit
            .track_groups
            .get(group)
            .ok_or(TrackGroupError::NotFound)?
            .name;
        let bus = match bus {
            Some(bus) => bus,
            None => {
                let name = name.clone();
                edit.mixer.create_bus(name)
            }
        };
        edit.route_track_group_to_bus(group, bus)?;
        Ok(bus)
    })
}

/// Deletes a group and keeps its tracks.
pub fn delete_track_group(ctx: &mut DawContext, group: TrackGroupId) -> anyhow::Result<()> {
    ctx.edit("Delete Group", |edit| Ok(edit.remove_track_group(group)?))
}

/// The tracks of a group and whether any of them hosts an external plugin, in which case they are
/// deleted through [`begin_delete_tracks`] and cannot be brought back.
pub fn track_group_removal(
    ctx: &DawContext,
    group: TrackGroupId,
) -> anyhow::Result<(Vec<TrackId>, bool)> {
    let tracks = ctx.app_state.track_group_members(group);
    anyhow::ensure!(!tracks.is_empty(), TrackGroupError::NotFound);
    let hosted = tracks
        .iter()
        .flat_map(|track| track_targets(ctx, *track))
        .any(|target| descriptor(ctx, target).is_some());
    Ok((tracks, hosted))
}

/// Deletes a group together with its tracks and everything on them.
pub fn delete_track_group_with_tracks(
    ctx: &mut DawContext,
    group: TrackGroupId,
) -> anyhow::Result<()> {
    let (tracks, hosted) = track_group_removal(ctx, group)?;
    if hosted {
        let completed = execute_removal(begin_delete_tracks(ctx, &tracks)?)?;
        commit_removal(ctx, completed);
        return Ok(());
    }

    let plugins: Vec<PluginTarget> = tracks
        .iter()
        .flat_map(|track| track_targets(ctx, *track))
        .collect();
    let channels: Vec<MixerChannelTarget> = tracks
        .iter()
        .map(|track| MixerChannelTarget::Track(*track))
        .collect();
    if let Err(error) = capture_live_state(ctx, &plugins, &channels) {
        tracing::warn!("Deleting tracks without their live plugin state: {error:#}");
    }
    ctx.edit("Delete Group and Tracks", |edit| {
        for track in tracks {
            edit.remove_track(track)?;
        }
        Ok(())
    })
}
