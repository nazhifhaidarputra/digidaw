//! Track groups: tracks that are muted, soloed, moved, and collapsed together.
//!
//! A track names its group in [`AudioTrack::group`], so it is in one group at most and any mix of
//! track types fits into one. The members of a group are always next to each other in the
//! arrangement; every method here that places tracks keeps it so. Groups do not take part in
//! routing: each member goes on to its own output.

use karbeat_utils::color::Color;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::AudioTrack;
use crate::{
    core::project::{
        ApplicationState, RoutingConnection, RoutingNode,
    },
    shared::id::{BusId, TrackGroupId, TrackId},
};

/// Most characters a group name can have, as for tracks.
pub const MAX_GROUP_NAME_CHARS: usize = 20;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
/// Tracks that are muted, soloed, moved, and collapsed together.
pub struct TrackGroup {
    /// Stable group identity.
    pub id: TrackGroupId,
    /// User-facing name, never empty.
    pub name: String,
    /// Color of the group's header.
    pub color: Color,
    /// Silences every member, on top of their own mute.
    pub mute: bool,
    /// Solos every member, on top of their own solo.
    pub solo: bool,
}

impl Default for TrackGroup {
    fn default() -> Self {
        Self {
            id: TrackGroupId::default(),
            name: String::new(),
            color: Color::new_from_rgb(255, 255, 255),
            mute: false,
            solo: false,
        }
    }
}

impl TrackGroup {
    /// What the group adds to its members' own switches.
    pub fn switches(&self) -> GroupSwitches {
        GroupSwitches {
            mute: self.mute,
            solo: self.solo,
        }
    }
}

/// Mute and solo a track gets from its group, on top of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupSwitches {
    /// The group is muted.
    pub mute: bool,
    /// The group is soloed.
    pub solo: bool,
}

/// Why a change to a track group was refused.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum TrackGroupError {
    /// The group does not exist.
    #[error("Track group not found")]
    NotFound,
    /// A track to group does not exist.
    #[error("Track not found")]
    TrackNotFound,
    /// A group needs a member.
    #[error("Select at least one track to group")]
    NoTracks,
    /// The trimmed name is empty.
    #[error("Group name cannot be empty")]
    EmptyName,
    /// The name is longer than [`MAX_GROUP_NAME_CHARS`].
    #[error("Group name cannot exceed {MAX_GROUP_NAME_CHARS} characters")]
    NameTooLong,
}

fn valid_name(name: &str) -> Result<String, TrackGroupError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(TrackGroupError::EmptyName);
    }
    if name.chars().count() > MAX_GROUP_NAME_CHARS {
        return Err(TrackGroupError::NameTooLong);
    }
    Ok(name.to_owned())
}

/// `order` without `taken`.
fn without(order: &[TrackId], taken: &[TrackId]) -> Vec<TrackId> {
    order
        .iter()
        .copied()
        .filter(|id| !taken.contains(id))
        .collect()
}

/// `rest` with `block` put in at `position`.
fn with_block(mut rest: Vec<TrackId>, position: usize, block: &[TrackId]) -> Vec<TrackId> {
    let tail = rest.split_off(position.min(rest.len()));
    rest.extend_from_slice(block);
    rest.extend(tail);
    rest
}

impl ApplicationState {
    /// The members of `group`, in arrangement order.
    pub fn track_group_members(&self, group: TrackGroupId) -> Vec<TrackId> {
        self.ordered_track_ids()
            .into_iter()
            .filter(|id| self.group_of(*id) == Some(group))
            .collect()
    }

    /// Puts `track_ids` into a new group where the first of them is, in arrangement order. They
    /// leave the groups they were in.
    pub fn create_track_group(
        &mut self,
        name: &str,
        track_ids: &[TrackId],
    ) -> Result<TrackGroupId, TrackGroupError> {
        let name = valid_name(name)?;
        if track_ids.iter().any(|id| !self.tracks.contains_key(*id)) {
            return Err(TrackGroupError::TrackNotFound);
        }
        let order = self.ordered_track_ids();
        let members: Vec<TrackId> = order
            .iter()
            .copied()
            .filter(|id| track_ids.contains(id))
            .collect();
        let (first, color) = members
            .first()
            .and_then(|first| Some((*first, self.tracks.get(*first)?.color.clone())))
            .ok_or(TrackGroupError::NoTracks)?;

        let group = self.track_groups.insert_with_key(|id| TrackGroup {
            id,
            name,
            color,
            ..TrackGroup::default()
        });
        for id in &members {
            self.set_group(*id, Some(group));
        }

        let before = order.iter().take_while(|id| **id != first).count();
        let rest = without(&order, &members);
        let position = self.free_position(&rest, before, None);
        self.apply_track_order(&with_block(rest, position, &members));
        self.drop_empty_track_groups();
        Ok(group)
    }

    /// Moves a track to the end of `group`, or out of its group when `group` is `None`.
    pub fn set_track_group(
        &mut self,
        track_id: TrackId,
        group: Option<TrackGroupId>,
    ) -> Result<(), TrackGroupError> {
        let current = self
            .tracks
            .get(track_id)
            .ok_or(TrackGroupError::TrackNotFound)?
            .group;
        if group.is_some_and(|group| !self.track_groups.contains_key(group)) {
            return Err(TrackGroupError::NotFound);
        }
        if current == group {
            return Ok(());
        }

        let order = self.ordered_track_ids();
        let rest = without(&order, &[track_id]);
        let position = match group {
            Some(group) => rest
                .iter()
                .rposition(|id| self.group_of(*id) == Some(group))
                .map_or(rest.len(), |last| last.saturating_add(1)),
            None => {
                let before = order.iter().take_while(|id| **id != track_id).count();
                self.free_position(&rest, before, None)
            }
        };
        self.set_group(track_id, group);
        self.apply_track_order(&with_block(rest, position, &[track_id]));
        self.drop_empty_track_groups();
        Ok(())
    }

    /// Renames a group.
    pub fn rename_track_group(
        &mut self,
        group: TrackGroupId,
        name: &str,
    ) -> Result<(), TrackGroupError> {
        let name = valid_name(name)?;
        self.track_groups
            .get_mut(group)
            .ok_or(TrackGroupError::NotFound)?
            .name = name;
        Ok(())
    }

    /// Colors a group and every member. Members can still be recolored one by one afterwards.
    pub fn set_track_group_color(
        &mut self,
        group: TrackGroupId,
        color: &Color,
    ) -> Result<(), TrackGroupError> {
        self.track_groups
            .get_mut(group)
            .ok_or(TrackGroupError::NotFound)?
            .color = color.clone();
        for id in self.track_group_members(group) {
            if let Some(track) = self.tracks.get_mut(id) {
                track.color = color.clone();
            }
        }
        Ok(())
    }

    /// Moves a whole group so that its first member has the arrangement position `new_idx`,
    /// counted without the group. A position inside another group becomes one beside it.
    pub fn move_track_group(
        &mut self,
        group: TrackGroupId,
        new_idx: usize,
    ) -> Result<(), TrackGroupError> {
        let members = self.track_group_members(group);
        let first = *members.first().ok_or(TrackGroupError::NotFound)?;
        let order = self.ordered_track_ids();
        let current = order.iter().take_while(|id| **id != first).count();
        let rest = without(&order, &members);
        let position = self.free_position(&rest, new_idx, Some(current));
        self.apply_track_order(&with_block(rest, position, &members));
        Ok(())
    }

    /// Deletes a group and leaves its tracks where they are, with their own mute and solo.
    pub fn remove_track_group(&mut self, group: TrackGroupId) -> Result<(), TrackGroupError> {
        if !self.track_groups.contains_key(group) {
            return Err(TrackGroupError::NotFound);
        }
        for id in self.track_group_members(group) {
            self.set_group(id, None);
        }
        self.track_groups.detach(group);
        Ok(())
    }

    /// Sends the main output of every member to `bus` in place of where it went. Sends stay, and
    /// each member can be routed elsewhere again on its own.
    pub fn route_track_group_to_bus(
        &mut self,
        group: TrackGroupId,
        bus: BusId,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(self.mixer.buses.contains_key(bus), "Bus not found");
        let members = self.track_group_members(group);
        anyhow::ensure!(!members.is_empty(), TrackGroupError::NotFound);
        for id in members {
            let source = RoutingNode::Track(id);
            self.mixer
                .routing
                .retain(|route| route.is_send || route.source != source);
            self.mixer.add_routing(
                RoutingConnection::new(source, RoutingNode::Bus(bus)),
                &self.tracks,
            )?;
        }
        Ok(())
    }

    /// The mute and solo a track gets from its group. The track's own switches are separate, so
    /// they are back as they were once the group lets go.
    pub fn group_switches_of(&self, track: TrackId) -> GroupSwitches {
        self.group_of(track)
            .and_then(|group| self.track_groups.get(group))
            .map(TrackGroup::switches)
            .unwrap_or_default()
    }

    /// Makes groups read from a file consistent: tracks leave groups that do not exist, members
    /// come next to each other, and groups without members go.
    pub fn repair_track_groups(&mut self) {
        let stray: Vec<TrackId> = self
            .tracks
            .iter()
            .filter(|(_, track)| {
                track
                    .group
                    .is_some_and(|group| !self.track_groups.contains_key(group))
            })
            .map(|(id, _)| id)
            .collect();
        for id in stray {
            self.set_group(id, None);
        }

        let order = self.ordered_track_ids();
        let mut gathered: Vec<TrackId> = Vec::with_capacity(order.len());
        for id in &order {
            if gathered.contains(id) {
                continue;
            }
            match self.group_of(*id) {
                Some(group) => gathered.extend(self.track_group_members(group)),
                None => gathered.push(*id),
            }
        }
        if gathered != order {
            self.apply_track_order(&gathered);
        }
        self.drop_empty_track_groups();
    }

    /// Removes the groups no track is in any more.
    pub(super) fn drop_empty_track_groups(&mut self) {
        let empty: Vec<TrackGroupId> = self
            .track_groups
            .keys()
            .filter(|group| {
                self.tracks
                    .values()
                    .all(|track| track.group != Some(*group))
            })
            .collect();
        for group in empty {
            self.track_groups.detach(group);
        }
    }

    /// Every track, in arrangement order.
    pub(super) fn ordered_track_ids(&self) -> Vec<TrackId> {
        let mut tracks: Vec<&AudioTrack> = self.tracks.values().collect();
        tracks.sort_by_key(|track| track.order_idx);
        tracks.into_iter().map(|track| track.id).collect()
    }

    /// Numbers the tracks as `order` lists them.
    pub(super) fn apply_track_order(&mut self, order: &[TrackId]) {
        for (index, id) in order.iter().enumerate() {
            if self
                .tracks
                .get(*id)
                .is_some_and(|track| track.order_idx != index)
                && let Some(track) = self.tracks.get_mut(*id)
            {
                track.set_order_idx(index);
            }
        }
    }

    /// Where a track taken out of `rest` can go back in when it is dropped at `wanted`: members
    /// stay inside their group and other tracks stay out of it. `current` is where it came from.
    pub(super) fn position_for_track(
        &self,
        track_id: TrackId,
        rest: &[TrackId],
        wanted: usize,
        current: usize,
    ) -> usize {
        let group = self.group_of(track_id);
        let is_member = |id: &TrackId| group.is_some() && self.group_of(*id) == group;
        match (
            rest.iter().position(is_member),
            rest.iter().rposition(is_member),
        ) {
            (Some(first), Some(last)) => wanted.clamp(first, last.saturating_add(1)),
            // On its own, or the only member, which takes its group along.
            _ => self.free_position(rest, wanted, Some(current)),
        }
    }

    /// The position nearest to `wanted` in `rest` that is not inside a group. When that is
    /// `current`, where the moved tracks came from, it is the other side of the group instead, so
    /// moving past a group always gets somewhere.
    fn free_position(&self, rest: &[TrackId], wanted: usize, current: Option<usize>) -> usize {
        let wanted = wanted.min(rest.len());
        let group_at = |index: usize| rest.get(index).and_then(|id| self.group_of(*id));
        let Some(group) = wanted
            .checked_sub(1)
            .and_then(group_at)
            .filter(|group| group_at(wanted) == Some(*group))
        else {
            return wanted;
        };

        let is_member = |id: &TrackId| self.group_of(*id) == Some(group);
        let start = rest.iter().position(is_member).unwrap_or(wanted);
        let end = rest
            .iter()
            .rposition(is_member)
            .map_or(wanted, |last| last.saturating_add(1));
        let (nearest, farthest) = if wanted.abs_diff(start) < wanted.abs_diff(end) {
            (start, end)
        } else {
            (end, start)
        };
        if current == Some(nearest) {
            farthest
        } else {
            nearest
        }
    }

    fn group_of(&self, track: TrackId) -> Option<TrackGroupId> {
        self.tracks.get(track)?.group
    }

    fn set_group(&mut self, track: TrackId, group: Option<TrackGroupId>) {
        if let Some(track) = self.tracks.get_mut(track) {
            track.group = group;
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "group tests fail immediately when a deterministic fixture breaks"
)]
mod tests {
    use super::*;
    use crate::core::project::TrackType;
    use karbeat_utils::audio::Linear;

    /// A project with `count` audio tracks, in order.
    fn project(count: usize) -> (ApplicationState, Vec<TrackId>) {
        let mut app = ApplicationState::default();
        let tracks = (0..count).map(|_| app.add_new_audio_track().id).collect();
        (app, tracks)
    }

    #[test]
    fn grouping_gathers_mixed_tracks_at_the_first_and_leaves_the_old_group() {
        let (mut app, t) = project(5);
        app.tracks[t[3]].track_type = TrackType::Midi;
        let old = app
            .create_track_group("Old", &[t[3], t[4]])
            .expect("groups");
        let group = app
            .create_track_group("  Drums ", &[t[3], t[1]])
            .expect("groups");

        assert_eq!(app.ordered_track_ids(), [t[0], t[1], t[3], t[2], t[4]]);
        assert_eq!(app.track_group_members(group), [t[1], t[3]]);
        assert_eq!(app.track_group_members(old), [t[4]]);
        assert_eq!(app.track_groups[group].name, "Drums");
        assert!(app.tracks[t[0]].group.is_none(), "ungrouped by default");

        app.set_track_group(t[4], None).expect("leaves");
        assert!(!app.track_groups.contains_key(old), "empty groups go");
    }

    #[test]
    fn invalid_groups_change_nothing() {
        let (mut app, t) = project(2);
        assert_eq!(
            app.create_track_group(" ", &t),
            Err(TrackGroupError::EmptyName)
        );
        assert_eq!(
            app.create_track_group(&"x".repeat(21), &t),
            Err(TrackGroupError::NameTooLong)
        );
        assert_eq!(
            app.create_track_group("G", &[]),
            Err(TrackGroupError::NoTracks)
        );
        assert_eq!(
            app.create_track_group("G", &[TrackId::from(99_u32)]),
            Err(TrackGroupError::TrackNotFound)
        );
        assert!(app.track_groups.is_empty());
    }

    #[test]
    fn members_stay_inside_their_group_and_others_outside() {
        let (mut app, t) = project(5);
        app.create_track_group("G", &t[1..4]).expect("groups");

        app.update_track_order(t[1], 4).expect("moves");
        assert_eq!(app.ordered_track_ids(), [t[0], t[2], t[3], t[1], t[4]]);

        // One step down from above the group goes past it, and one step up comes back.
        app.update_track_order(t[0], 1).expect("moves");
        assert_eq!(app.ordered_track_ids(), [t[2], t[3], t[1], t[0], t[4]]);
        app.update_track_order(t[0], 2).expect("moves");
        assert_eq!(app.ordered_track_ids(), [t[0], t[2], t[3], t[1], t[4]]);
        assert!(app.tracks[t[0]].group.is_none());
    }

    #[test]
    fn a_group_moves_as_a_block_past_other_groups() {
        let (mut app, t) = project(5);
        let a = app.create_track_group("A", &t[0..2]).expect("groups");
        app.create_track_group("B", &t[2..4]).expect("groups");

        app.move_track_group(a, 1).expect("moves");
        assert_eq!(app.ordered_track_ids(), [t[2], t[3], t[0], t[1], t[4]]);
        app.move_track_group(a, 3).expect("moves");
        assert_eq!(app.ordered_track_ids(), [t[2], t[3], t[4], t[0], t[1]]);
        app.move_track_group(a, 0).expect("moves");
        assert_eq!(app.ordered_track_ids(), t);
    }

    #[test]
    fn joining_and_leaving_keep_the_group_together() {
        let (mut app, t) = project(4);
        let group = app.create_track_group("G", &t[0..3]).expect("groups");
        app.set_track_group(t[1], None).expect("leaves");
        assert_eq!(app.ordered_track_ids(), [t[0], t[2], t[1], t[3]]);
        app.set_track_group(t[3], Some(group)).expect("joins");
        assert_eq!(app.ordered_track_ids(), [t[0], t[2], t[3], t[1]]);
        assert_eq!(app.track_group_members(group), [t[0], t[2], t[3]]);
    }

    #[test]
    fn members_get_the_group_switches_and_keep_their_own() {
        let (mut app, t) = project(2);
        let group = app.create_track_group("G", &t[0..1]).expect("groups");
        app.track_groups[group].mute = true;
        let muted = GroupSwitches {
            mute: true,
            solo: false,
        };
        assert_eq!(app.group_switches_of(t[0]), muted);
        assert_eq!(app.group_switches_of(t[1]), GroupSwitches::default());
        assert!(!app.mixer.channels[t[0]].channel.mute);
    }

    #[test]
    fn routing_to_a_bus_replaces_main_outputs_and_keeps_sends() {
        let (mut app, t) = project(3);
        let group = app.create_track_group("G", &t[0..2]).expect("groups");
        let bus = app.mixer.create_bus("Drums".into());
        let other = app.mixer.create_bus("Reverb".into());
        let send =
            RoutingConnection::new_send(RoutingNode::Track(t[0]), RoutingNode::Bus(other), Linear::new(0.5));
        app.mixer
            .add_routing(send.clone(), &app.tracks)
            .expect("send");

        for _ in 0..2 {
            app.route_track_group_to_bus(group, bus).expect("routes");
        }
        let outputs = |id: TrackId| {
            app.mixer
                .routing
                .iter()
                .filter(|route| route.source == RoutingNode::Track(id) && !route.is_send)
                .map(|route| route.destination)
                .collect::<Vec<_>>()
        };
        assert_eq!(outputs(t[0]), [RoutingNode::Bus(bus)]);
        assert_eq!(outputs(t[1]), [RoutingNode::Bus(bus)]);
        assert_eq!(outputs(t[2]), [RoutingNode::Master]);
        assert!(app.mixer.routing.contains(&send));
    }

    #[test]
    fn deleting_a_group_keeps_its_tracks_and_deleting_the_tracks_drops_it() {
        let (mut app, t) = project(3);
        let group = app.create_track_group("G", &t[0..2]).expect("groups");
        app.remove_track_group(group).expect("deletes");
        assert_eq!(app.ordered_track_ids(), t);
        assert!(app.tracks.values().all(|track| track.group.is_none()));

        let group = app.create_track_group("G", &t[0..1]).expect("groups");
        app.remove_track(t[0]).expect("deletes");
        assert!(!app.track_groups.contains_key(group));
    }

    #[test]
    fn repair_clears_strays_and_gathers_scattered_members() {
        let (mut app, t) = project(4);
        let group = app.create_track_group("G", &t[0..1]).expect("groups");
        app.tracks[t[2]].group = Some(group);
        app.tracks[t[3]].group = Some(TrackGroupId::from(77_u32));
        app.repair_track_groups();
        assert_eq!(app.ordered_track_ids(), [t[0], t[2], t[1], t[3]]);
        assert!(app.tracks[t[3]].group.is_none());
    }
}
