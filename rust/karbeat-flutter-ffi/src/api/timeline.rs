//! api/timeline.rs
//! Song loop region, punch region, and cue markers. Every edit returns the whole timeline, which is small.

use std::collections::HashMap;

use flutter_rust_bridge::frb;
use karbeat_core::core::project::{ApplicationState, LoopRegion, PunchRegion, TimelineState};
use karbeat_core::shared::id::CueMarkerId;
use karbeat_core_api::{time_rift_api, timeline_api};

use crate::api::{automation::AutomationLaneDto, context::DawContext, project::UiTrack};

#[derive(Clone, Copy)]
#[frb(dart_metadata=("freezed"))]
pub struct UiLoopRegion {
    pub start_tick: u64,
    pub end_tick: u64,
}

impl From<LoopRegion> for UiLoopRegion {
    fn from(region: LoopRegion) -> Self {
        Self {
            start_tick: region.start_tick,
            end_tick: region.end_tick,
        }
    }
}

/// Part of the song that takes record while punching is on.
#[derive(Clone, Copy)]
#[frb(dart_metadata=("freezed"))]
pub struct UiPunchRegion {
    pub in_tick: u64,
    pub out_tick: u64,
}

impl From<PunchRegion> for UiPunchRegion {
    fn from(region: PunchRegion) -> Self {
        Self {
            in_tick: region.in_tick,
            out_tick: region.out_tick,
        }
    }
}

#[derive(Clone)]
#[frb(dart_metadata=("freezed"))]
pub struct UiCueMarker {
    pub id: u64,
    pub name: String,
    pub tick: u64,
    /// Hex color, `#RRGGBBAA`.
    pub color: String,
}

#[derive(Clone, Default)]
#[frb(dart_metadata=("freezed"))]
pub struct UiTimelineState {
    pub loop_region: Option<UiLoopRegion>,
    pub punch_region: Option<UiPunchRegion>,
    /// Markers ordered by position.
    pub markers: Vec<UiCueMarker>,
}

impl From<&TimelineState> for UiTimelineState {
    fn from(timeline: &TimelineState) -> Self {
        Self {
            loop_region: timeline.loop_region.map(UiLoopRegion::from),
            punch_region: timeline.punch_region.map(UiPunchRegion::from),
            markers: timeline
                .markers_by_tick()
                .into_iter()
                .map(|(id, marker)| UiCueMarker {
                    id: id.to_u64(),
                    name: marker.name.clone(),
                    tick: marker.tick,
                    color: marker.color.to_string(),
                })
                .collect(),
        }
    }
}

/// Current loop region, punch region, and cue markers.
pub fn get_timeline_state(ctx: &DawContext) -> UiTimelineState {
    UiTimelineState::from(&*ctx.read().app_state.timeline)
}

/// Sets the song loop region, or clears it with `None`.
pub fn set_loop_region(
    ctx: &DawContext,
    region: Option<UiLoopRegion>,
) -> Result<UiTimelineState, String> {
    let mut ctx = ctx.project_write();
    timeline_api::set_loop_region(
        &mut ctx,
        region.map(|region| (region.start_tick, region.end_tick)),
    )
    .map_err(|e| e.to_string())?;
    Ok(UiTimelineState::from(&*ctx.app_state.timeline))
}

/// Sets the part of the song that takes record while punching, or clears it with `None`.
pub fn set_punch_region(
    ctx: &DawContext,
    region: Option<UiPunchRegion>,
) -> Result<UiTimelineState, String> {
    let mut ctx = ctx.project_write();
    timeline_api::set_punch_region(
        &mut ctx,
        region.map(|region| (region.in_tick, region.out_tick)),
    )
    .map_err(|e| e.to_string())?;
    Ok(UiTimelineState::from(&*ctx.app_state.timeline))
}

/// Adds a cue marker at `tick`; without a name it is numbered.
pub fn add_cue_marker(
    ctx: &DawContext,
    tick: u64,
    name: Option<String>,
) -> Result<UiTimelineState, String> {
    let mut ctx = ctx.project_write();
    timeline_api::add_cue_marker(&mut ctx, tick, name).map_err(|e| e.to_string())?;
    Ok(UiTimelineState::from(&*ctx.app_state.timeline))
}

/// Replaces a cue marker's name, position, and color (`#RRGGBB` or `#RRGGBBAA`).
pub fn update_cue_marker(
    ctx: &DawContext,
    id: u64,
    name: String,
    tick: u64,
    color: String,
) -> Result<UiTimelineState, String> {
    let mut ctx = ctx.project_write();
    timeline_api::update_cue_marker(&mut ctx, CueMarkerId::from_u64(id), name, tick, &color)
        .map_err(|e| e.to_string())?;
    Ok(UiTimelineState::from(&*ctx.app_state.timeline))
}

/// Removes a cue marker.
pub fn remove_cue_marker(ctx: &DawContext, id: u64) -> Result<UiTimelineState, String> {
    let mut ctx = ctx.project_write();
    timeline_api::remove_cue_marker(&mut ctx, CueMarkerId::from_u64(id))
        .map_err(|e| e.to_string())?;
    Ok(UiTimelineState::from(&*ctx.app_state.timeline))
}

/// Everything placed on the timeline, as it is after a time rift.
pub struct UiArrangement {
    pub tracks: HashMap<u64, UiTrack>,
    pub automation_lanes: HashMap<u64, AutomationLaneDto>,
    pub timeline: UiTimelineState,
}

impl From<&ApplicationState> for UiArrangement {
    fn from(app: &ApplicationState) -> Self {
        Self {
            tracks: app
                .tracks
                .iter()
                .map(|(id, track)| (id.to_u64(), UiTrack::from_track(track, app)))
                .collect(),
            automation_lanes: app
                .automation_pool
                .iter()
                .map(|(id, lane)| (id.to_u64(), AutomationLaneDto::from(lane)))
                .collect(),
            timeline: UiTimelineState::from(&*app.timeline),
        }
    }
}

/// Opens `length_ticks` of empty room at `at_tick` on every track and automation lane, as one
/// undo step. What spans the tick is cut there, and everything after it moves later.
pub fn open_time_rift(
    ctx: &DawContext,
    at_tick: u64,
    length_ticks: u64,
) -> Result<UiArrangement, String> {
    let mut ctx = ctx.project_write();
    time_rift_api::open_time_rift(&mut ctx, at_tick, length_ticks).map_err(|e| e.to_string())?;
    Ok(UiArrangement::from(&*ctx.app_state))
}
