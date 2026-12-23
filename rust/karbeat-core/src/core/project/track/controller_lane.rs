//! Controller lanes of a pattern: the sustain pedal, pitch bend, and MIDI control changes.
//!
//! A lane drives one controller over the pattern. Its points either hold their value until the
//! next point or ramp to it. Values are normalized, and become MIDI messages only here, so the
//! engine and the editor agree on what a lane plays.

use std::{iter::from_fn, mem::replace, ops::Range};

use karbeat_utils::types::NormalizedF32;
use serde::{Deserialize, Serialize};

use crate::{
    core::{
        history::actions::ControllerLaneChanged,
        project::{ApplicationState, track::midi::Pattern},
    },
    shared::id::PatternId,
};

/// Control change number of the sustain (damper) pedal.
pub const SUSTAIN_PEDAL: u8 = 64;

/// Ticks between two messages of a ramp, about 4 ms at 120 BPM.
///
/// Counted from the ramp's first point, so what a ramp plays does not depend on where audio
/// blocks fall, and an export matches playback.
pub const RAMP_STEP_TICKS: u64 = 8;

/// Largest 14-bit pitch bend value.
const BEND_MAX: f32 = 16_383.0;
/// 14-bit value of a centered pitch wheel.
const BEND_CENTER: i32 = 8_192;

/// Number of a MIDI control change, 0 to 119. Numbers from 120 are channel mode messages, such
/// as "all notes off", which a lane must not send.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct ControllerNumber(u8);

impl ControllerNumber {
    /// Highest control change number.
    pub const MAX: u8 = 119;

    /// The control change number.
    pub fn get(self) -> u8 {
        self.0
    }
}

impl TryFrom<u8> for ControllerNumber {
    type Error = String;

    fn try_from(number: u8) -> Result<Self, Self::Error> {
        if number <= Self::MAX {
            Ok(Self(number))
        } else {
            Err(format!(
                "Controller number must be 0-{}, got {number}",
                Self::MAX
            ))
        }
    }
}

impl From<ControllerNumber> for u8 {
    fn from(number: ControllerNumber) -> Self {
        number.0
    }
}

/// What a controller lane drives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ControllerTarget {
    /// The channel's pitch wheel.
    PitchBend,
    /// A control change.
    Control(ControllerNumber),
}

impl ControllerTarget {
    /// The sustain pedal.
    pub const SUSTAIN: Self = Self::Control(ControllerNumber(SUSTAIN_PEDAL));

    /// Whether the controller is a pedal or switch, either on or off.
    pub fn is_switch(self) -> bool {
        matches!(self, Self::Control(number) if matches!(number.get(), 64..=69))
    }

    /// Whether the controller keeps released notes sounding: the sustain, sostenuto, and
    /// hold 2 pedals. Left on, it leaves notes hanging.
    pub fn holds_notes(self) -> bool {
        matches!(self, Self::Control(number) if matches!(number.get(), 64 | 66 | 69))
    }

    /// Value of the controller while no lane drives it.
    pub fn neutral(self) -> NormalizedF32 {
        NormalizedF32::new(match self {
            Self::PitchBend => 0.5,
            Self::Control(number) => match number.get() {
                // Volume, expression, and brightness are fully open.
                7 | 11 | 74 => 1.0,
                // Balance, pan, and the other sound controllers rest in the middle.
                8 | 10 | 70..=79 => 64.0 / 127.0,
                _ => 0.0,
            },
        })
    }

    /// The MIDI value sent for `value`: 0 to 127 for a control change, and -8192 to 8191 for
    /// pitch bend.
    pub fn message(self, value: NormalizedF32) -> i16 {
        match self {
            Self::PitchBend => {
                let bend = (value.get() * BEND_MAX).round() as i32 - BEND_CENTER;
                i16::try_from(bend).unwrap_or(0)
            }
            Self::Control(_) => (value.get() * 127.0).round() as i16,
        }
    }

    /// The lane value of a MIDI message value, the inverse of [`Self::message`].
    pub fn value_of(self, message: i16) -> NormalizedF32 {
        NormalizedF32::new(match self {
            Self::PitchBend if message == 0 => 0.5,
            Self::PitchBend => (i32::from(message) + BEND_CENTER) as f32 / BEND_MAX,
            Self::Control(_) => f32::from(message) / 127.0,
        })
    }
}

/// How a lane gets from one point to the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ControllerShape {
    /// The value stays until the next point.
    #[default]
    Hold,
    /// The value moves to the next point in a straight line.
    Ramp,
}

/// A value of a controller at one tick of the pattern.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ControllerPoint {
    /// Position in the pattern, in ticks.
    pub tick: u64,
    /// Controller value: 0 is its lowest message and 1 its highest.
    pub value: NormalizedF32,
    /// How the value reaches the next point.
    #[serde(default)]
    pub shape: ControllerShape,
}

/// One controller over the length of a pattern.
///
/// Before its first point, a lane plays the controller's [neutral](ControllerTarget::neutral)
/// value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControllerLane {
    target: ControllerTarget,
    /// Points at strictly rising ticks.
    points: Vec<ControllerPoint>,
}

impl ControllerLane {
    /// A lane through `points` in any order. Of several points on one tick, the last is kept.
    /// Switches always hold, as they have nothing between on and off.
    pub fn new(target: ControllerTarget, mut points: Vec<ControllerPoint>) -> Self {
        points.sort_by_key(|point| point.tick);
        // `dedup_by` keeps the earlier of two equal elements, so the later one is moved into it.
        points.dedup_by(|later, kept| {
            let same = later.tick == kept.tick;
            if same {
                *kept = *later;
            }
            same
        });
        if target.is_switch() {
            for point in &mut points {
                point.shape = ControllerShape::Hold;
            }
        }
        Self { target, points }
    }

    /// The controller the lane drives.
    pub fn target(&self) -> ControllerTarget {
        self.target
    }

    /// The lane's points, in time order.
    pub fn points(&self) -> &[ControllerPoint] {
        &self.points
    }

    /// Index of the point in effect at `tick`, or `None` before the first point.
    fn point_at(&self, tick: u64) -> Option<usize> {
        self.points
            .partition_point(|point| point.tick <= tick)
            .checked_sub(1)
    }

    /// The MIDI value in effect at `tick`. A ramp moves in steps of [`RAMP_STEP_TICKS`].
    pub fn message_at(&self, tick: u64) -> i16 {
        let value = self
            .point_at(tick)
            .and_then(|index| self.value_from(index, tick))
            .unwrap_or_else(|| self.target.neutral());
        self.target.message(value)
    }

    /// Value at `tick`, which the point at `index` is in effect for.
    fn value_from(&self, index: usize, tick: u64) -> Option<NormalizedF32> {
        let point = self.points.get(index)?;
        let next = self.points.get(index.saturating_add(1));
        let (ControllerShape::Ramp, Some(next)) = (point.shape, next) else {
            return Some(point.value);
        };
        let elapsed = tick.saturating_sub(point.tick);
        let stepped = elapsed.saturating_sub(elapsed % RAMP_STEP_TICKS);
        let length = next.tick.saturating_sub(point.tick).max(1);
        let progress = (stepped as f64 / length as f64) as f32;
        let (from, to) = (point.value.get(), next.value.get());
        Some(NormalizedF32::new(from + (to - from) * progress))
    }

    /// The ticks of `range` where the lane may change value, with the MIDI value from there on.
    ///
    /// Does not allocate, so the audio thread can walk it.
    pub fn messages(&self, range: Range<u64>) -> impl Iterator<Item = (u64, i16)> + '_ {
        let first = self.point_at(range.start).unwrap_or(0);
        let Range { start, end } = range;
        self.points
            .iter()
            .enumerate()
            .skip(first)
            .take_while(move |(_, point)| point.tick < end)
            .flat_map(move |(index, point)| {
                let next = self.points.get(index.saturating_add(1));
                let (stop, step) = match (point.shape, next) {
                    (ControllerShape::Ramp, Some(next)) => (next.tick.min(end), RAMP_STEP_TICKS),
                    _ => (point.tick.saturating_add(1), 1),
                };
                let skipped = start.saturating_sub(point.tick).div_ceil(step);
                let mut tick = point.tick.saturating_add(skipped.saturating_mul(step));
                from_fn(move || {
                    if tick >= stop {
                        return None;
                    }
                    let at = tick;
                    tick = tick.saturating_add(step);
                    let value = self.value_from(index, at)?;
                    Some((at, self.target.message(value)))
                })
            })
    }
}

impl Pattern {
    /// The lane that drives `target`, when the pattern has one.
    pub fn controller_lane(&self, target: ControllerTarget) -> Option<&ControllerLane> {
        self.controller_lanes
            .iter()
            .find(|lane| lane.target() == target)
    }

    /// Puts `lane` in the place of the lane for `target`, or removes that lane when `lane` is
    /// `None` or has no points. Returns the lane that was there.
    pub fn replace_controller_lane(
        &mut self,
        target: ControllerTarget,
        lane: Option<ControllerLane>,
    ) -> Option<ControllerLane> {
        let lane = lane.filter(|lane| !lane.points().is_empty());
        let index = self
            .controller_lanes
            .iter()
            .position(|existing| existing.target() == target);
        match (
            index.and_then(|index| self.controller_lanes.get_mut(index)),
            lane,
        ) {
            (Some(existing), Some(lane)) => Some(replace(existing, lane)),
            (Some(_), None) => index.map(|index| self.controller_lanes.remove(index)),
            (None, Some(lane)) => {
                self.controller_lanes.push(lane);
                None
            }
            (None, None) => None,
        }
    }
}

impl ApplicationState {
    /// Replaces the points of the lane for `target` in `pattern_id`. No points remove the lane.
    /// Returns the history record that reverses the edit, or `None` when nothing changed.
    pub fn set_controller_lane(
        &mut self,
        pattern_id: PatternId,
        target: ControllerTarget,
        points: Vec<ControllerPoint>,
    ) -> anyhow::Result<Option<ControllerLaneChanged>> {
        let pattern = self
            .pattern_pool
            .get_mut(pattern_id)
            .ok_or_else(|| anyhow::anyhow!("Pattern {} not found", pattern_id.to_u32()))?;
        let lane = (!points.is_empty()).then(|| ControllerLane::new(target, points));
        if pattern.controller_lane(target) == lane.as_ref() {
            return Ok(None);
        }
        let before = pattern.replace_controller_lane(target, lane);
        Ok(Some(ControllerLaneChanged::new(pattern_id, target, before)))
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "lane tests fail immediately when their fixtures are invalid"
)]
mod tests {
    use super::*;
    use crate::core::history::{EngineSync, HistoryAction};

    fn cc(number: u8) -> ControllerTarget {
        ControllerTarget::Control(ControllerNumber::try_from(number).expect("controller"))
    }

    fn point(tick: u64, value: f32, shape: ControllerShape) -> ControllerPoint {
        ControllerPoint {
            tick,
            value: NormalizedF32::new(value),
            shape,
        }
    }

    #[test]
    fn messages_convert_both_ways() {
        for bend in [-8_192, -4_096, -1, 0, 1, 4_096, 8_191] {
            let target = ControllerTarget::PitchBend;
            assert_eq!(target.message(target.value_of(bend)), bend);
        }
        for value in 0..=127 {
            assert_eq!(cc(1).message(cc(1).value_of(value)), value);
        }
        assert_eq!(cc(10).message(cc(10).neutral()), 64);
        let bend = ControllerTarget::PitchBend;
        assert_eq!(bend.message(bend.neutral()), 0);
    }

    #[test]
    fn channel_mode_messages_are_not_controllers() {
        assert!(ControllerNumber::try_from(119).is_ok());
        assert!(ControllerNumber::try_from(120).is_err());
        assert!(serde_json::from_str::<ControllerNumber>("123").is_err());
    }

    #[test]
    fn a_lane_sorts_its_points_and_keeps_the_last_of_a_tick() {
        let hold = ControllerShape::Hold;
        let lane = ControllerLane::new(
            cc(1),
            vec![
                point(480, 0.1, hold),
                point(0, 0.2, hold),
                point(480, 0.3, hold),
                point(480, 0.4, hold),
            ],
        );
        assert_eq!(lane.points(), [point(0, 0.2, hold), point(480, 0.4, hold)]);
    }

    #[test]
    fn a_lane_is_neutral_before_its_first_point_and_holds_its_last() {
        let lane = ControllerLane::new(cc(7), vec![point(100, 0.5, ControllerShape::Hold)]);
        assert_eq!(lane.message_at(99), 127);
        assert_eq!(lane.message_at(100), 64);
        assert_eq!(lane.message_at(1_000_000), 64);
    }

    #[test]
    fn pedals_never_ramp() {
        let lane = ControllerLane::new(
            ControllerTarget::SUSTAIN,
            vec![
                point(0, 1.0, ControllerShape::Ramp),
                point(960, 0.0, ControllerShape::Hold),
            ],
        );
        assert_eq!(lane.message_at(959), 127);
        assert_eq!(lane.messages(0..960).collect::<Vec<_>>(), [(0, 127)]);
    }

    #[test]
    fn a_ramp_steps_evenly_wherever_it_is_read_from() {
        let lane = ControllerLane::new(
            cc(1),
            vec![
                point(3, 0.0, ControllerShape::Ramp),
                point(83, 1.0, ControllerShape::Hold),
            ],
        );
        let all: Vec<_> = lane.messages(0..200).collect();
        assert_eq!(all.len(), 11, "ten steps and the last point");
        assert_eq!(all.first(), Some(&(3, 0)));
        assert_eq!(all.last(), Some(&(83, 127)));
        for start in 0..100 {
            let expected: Vec<_> = all.iter().copied().filter(|(t, _)| *t >= start).collect();
            assert_eq!(lane.messages(start..200).collect::<Vec<_>>(), expected);
        }
        for (tick, value) in all {
            assert_eq!(lane.message_at(tick), value);
        }
    }

    #[test]
    fn setting_a_lane_is_undone_and_no_points_remove_it() {
        let mut app = ApplicationState::default();
        let id = app.pattern_pool.insert_with_key(|id| Pattern {
            id,
            ..Pattern::default()
        });
        let target = ControllerTarget::SUSTAIN;
        let points = vec![point(0, 1.0, ControllerShape::Hold)];
        let mut added = app
            .set_controller_lane(id, target, points.clone())
            .expect("set")
            .expect("changed");
        assert!(
            app.set_controller_lane(id, target, points)
                .expect("set")
                .is_none(),
            "the same lane again is no edit"
        );
        let mut removed = app
            .set_controller_lane(id, target, Vec::new())
            .expect("clear")
            .expect("changed");
        assert!(app.pattern_pool[id].controller_lanes.is_empty());

        let sync = EngineSync::track_graph();
        assert_eq!(removed.undo(&mut app).expect("undo"), sync);
        assert!(app.pattern_pool[id].controller_lane(target).is_some());
        assert_eq!(added.undo(&mut app).expect("undo"), sync);
        assert!(app.pattern_pool[id].controller_lanes.is_empty());
        assert_eq!(added.redo(&mut app).expect("redo"), sync);
        assert!(app.pattern_pool[id].controller_lane(target).is_some());
    }

    #[test]
    fn patterns_round_trip_and_older_ones_load_without_lanes() {
        let pattern = Pattern {
            controller_lanes: vec![
                ControllerLane::new(
                    ControllerTarget::PitchBend,
                    vec![point(0, 0.75, ControllerShape::Ramp)],
                ),
                ControllerLane::new(cc(74), vec![point(10, 0.25, ControllerShape::Hold)]),
            ],
            ..Pattern::default()
        };
        let json = serde_json::to_vec(&pattern).expect("json");
        assert_eq!(
            serde_json::from_slice::<Pattern>(&json).expect("json"),
            pattern
        );

        // Format 1 wrote patterns by position, ending with the next note ID.
        let old = (pattern.id, "Old", 960_u64, Vec::<u8>::new(), 4_u32);
        let bytes = rmp_serde::to_vec(&old).expect("msgpack");
        let loaded: Pattern = rmp_serde::from_slice(&bytes).expect("msgpack");
        assert_eq!(loaded.next_note_id, 4);
        assert!(loaded.controller_lanes.is_empty());
    }
}
