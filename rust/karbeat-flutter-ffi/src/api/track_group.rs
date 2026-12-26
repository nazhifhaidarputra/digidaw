//! Track groups: tracks that are muted, soloed, colored, moved, and folded together. Groups carry
//! no audio; each track keeps its own mixer channel and routing.

use std::collections::HashMap;

use flutter_rust_bridge::frb;
use karbeat_core::{
    core::project::{ApplicationState, TrackGroup},
    shared::id::{BusId, TrackGroupId, TrackId},
};
use karbeat_core_api::{
    external_plugin_api::{begin_delete_tracks, commit_removal, execute_removal},
    jobs::{JobClass, JobKind, JobSpec},
    track_group_api,
};

use crate::api::{
    context::{project_ctx, read_ctx},
    jobs::run_job,
    project::{DawContext, UiApplicationState},
};

/// A named set of neighboring tracks. Its tracks are those with its ID as `group_id`.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiTrackGroup {
    pub id: u64,
    pub name: String,
    pub color: String,
    /// Silences every track of the group, on top of the tracks' own mutes.
    pub mute: bool,
    /// Solos every track of the group, on top of the tracks' own solos.
    pub solo: bool,
}

impl From<&TrackGroup> for UiTrackGroup {
    fn from(group: &TrackGroup) -> Self {
        Self {
            id: group.id.to_u64(),
            name: group.name.clone(),
            color: group.color.to_string(),
            mute: group.mute,
            solo: group.solo,
        }
    }
}

/// Every group of `app` by its ID.
#[frb(ignore)]
pub fn ui_track_groups(app: &ApplicationState) -> HashMap<u64, UiTrackGroup> {
    app.track_groups
        .iter()
        .map(|(id, group)| (id.to_u64(), UiTrackGroup::from(group)))
        .collect()
}

/// Every track group of the project by its ID.
pub fn get_track_groups(ctx: &DawContext) -> HashMap<u64, UiTrackGroup> {
    read_ctx!(ctx);
    ui_track_groups(&ctx.app_state)
}

/// Puts tracks into a new group where the first of them is, and returns the group's ID. They
/// leave the groups they were in.
pub fn create_track_group(
    ctx: &DawContext,
    name: &str,
    track_ids: Vec<u64>,
) -> Result<u64, String> {
    project_ctx!(ctx);
    let tracks: Vec<TrackId> = track_ids.into_iter().map(TrackId::from_u64).collect();
    track_group_api::create_track_group(ctx, name, &tracks)
        .map(|group| group.to_u64())
        .map_err(|error| error.to_string())
}

/// Moves a track to the end of a group, or out of its group when `group_id` is null.
pub fn set_track_group(
    ctx: &DawContext,
    track_id: u64,
    group_id: Option<u64>,
) -> Result<(), String> {
    project_ctx!(ctx);
    let group = group_id.map(TrackGroupId::from_u64);
    track_group_api::set_track_group(ctx, TrackId::from_u64(track_id), group)
        .map_err(|error| error.to_string())
}

/// Renames a group.
pub fn rename_track_group(ctx: &DawContext, group_id: u64, name: &str) -> Result<(), String> {
    project_ctx!(ctx);
    track_group_api::rename_track_group(ctx, TrackGroupId::from_u64(group_id), name)
        .map_err(|error| error.to_string())
}

/// Colors a group and its tracks from a hex string ("#RRGGBB" or "#RRGGBBAA").
pub fn change_track_group_color(
    ctx: &DawContext,
    group_id: u64,
    new_color: &str,
) -> Result<(), String> {
    project_ctx!(ctx);
    track_group_api::change_track_group_color(ctx, TrackGroupId::from_u64(group_id), new_color)
        .map_err(|error| error.to_string())
}

/// Mutes or unmutes every track of a group. The tracks' own mutes stay as they are.
pub fn set_track_group_mute(ctx: &DawContext, group_id: u64, mute: bool) -> Result<(), String> {
    project_ctx!(ctx);
    track_group_api::set_track_group_mute(ctx, TrackGroupId::from_u64(group_id), mute)
        .map_err(|error| error.to_string())
}

/// Solos or unsolos every track of a group. The tracks' own solos stay as they are.
pub fn set_track_group_solo(ctx: &DawContext, group_id: u64, solo: bool) -> Result<(), String> {
    project_ctx!(ctx);
    track_group_api::set_track_group_solo(ctx, TrackGroupId::from_u64(group_id), solo)
        .map_err(|error| error.to_string())
}

/// Moves a whole group. `new_idx` counts the tracks that end up above it.
pub fn move_track_group(ctx: &DawContext, group_id: u64, new_idx: usize) -> Result<(), String> {
    project_ctx!(ctx);
    track_group_api::move_track_group(ctx, TrackGroupId::from_u64(group_id), new_idx)
        .map_err(|error| error.to_string())
}

/// Sends the main output of every track in the group to a bus, or to a new bus named after the
/// group when `bus_id` is null. Returns the bus ID.
pub fn route_track_group_to_bus(
    ctx: &DawContext,
    group_id: u64,
    bus_id: Option<u64>,
) -> Result<u64, String> {
    project_ctx!(ctx);
    let bus = bus_id.map(BusId::from_u64);
    track_group_api::route_track_group_to_bus(ctx, TrackGroupId::from_u64(group_id), bus)
        .map(|bus| bus.to_u64())
        .map_err(|error| error.to_string())
}

/// Deletes a group and keeps its tracks.
pub fn delete_track_group(ctx: &DawContext, group_id: u64) -> Result<(), String> {
    project_ctx!(ctx);
    track_group_api::delete_track_group(ctx, TrackGroupId::from_u64(group_id))
        .map_err(|error| error.to_string())
}

/// Deletes a group with its tracks and everything on them, and returns the project without them.
///
/// Undone as one step when the tracks have only built-in plugins; external plugins cannot be
/// undone and clear the undo history.
pub async fn delete_track_group_with_tracks(
    ctx: &DawContext,
    group_id: u64,
) -> Result<UiApplicationState, String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PluginRemoval, JobClass::Control),
        move |_| {
            delete_group_blocking(&ctx, TrackGroupId::from_u64(group_id))
                .map_err(|error| format!("{error:#}"))
        },
    )
    .await
}

fn delete_group_blocking(
    ctx: &DawContext,
    group: TrackGroupId,
) -> anyhow::Result<UiApplicationState> {
    let operation = ctx.begin_project_operation();
    let (tracks, hosted) = track_group_api::track_group_removal(&operation.read_core(), group)?;
    if hosted {
        // The plugins are torn down without holding the project, as the UI keeps reading it.
        let pending = begin_delete_tracks(&operation.read_core(), &tracks)?;
        let completed = execute_removal(pending)?;
        commit_removal(&mut operation.write_core(), completed);
    } else {
        track_group_api::delete_track_group_with_tracks(&mut operation.write_core(), group)?;
    }
    Ok(UiApplicationState::from(
        operation.read_core().app_state.clone(),
    ))
}
