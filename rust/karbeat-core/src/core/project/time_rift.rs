//! Time rifts: empty room torn open across the whole arrangement.
//!
//! Everything at or after the rift's tick moves later by its length. Clips and automation
//! regions that span the tick are cut there first, so the opened room is really empty.
//!
//! Clips move in one linear pass. Their starts are gathered from the clip pool into a dense
//! column, shifted by a branch-free loop the compiler vectorizes, and written back in the same
//! order, so no step looks a clip up by its key.

use std::collections::HashSet;

use karbeat_utils::types::NormalizedF64;
use slotmap::SlotMap;
use thiserror::Error;

use super::{
    ApplicationState, Clip, CueMarker, LoopRegion, PunchRegion, TickScale,
    automation::{AutomationCurveType, AutomationLane, AutomationPoint, interpolate_points},
};
use crate::shared::id::{ClipId, CueMarkerId, TrackId};

/// Rejected time rift.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum TimeRiftError {
    /// The rift would not open any room.
    #[error("A time rift must be at least one tick long")]
    Empty,
    /// Something would move past the last tick the timeline can address.
    #[error("The time rift would push the arrangement past the end of the timeline")]
    OutOfRange,
}

/// Empty room to open at a tick. Never empty, and it ends on a tick the timeline can address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeRift {
    at: u32,
    length: u32,
}

impl TimeRift {
    /// A rift of `length` ticks starting at tick `at`.
    pub fn new(at: u64, length: u64) -> Result<Self, TimeRiftError> {
        if length == 0 {
            return Err(TimeRiftError::Empty);
        }
        let tick = |value| u32::try_from(value).map_err(|_| TimeRiftError::OutOfRange);
        tick(at.saturating_add(length))?;
        Ok(Self {
            at: tick(at)?,
            length: tick(length)?,
        })
    }

    /// First tick of the opened room.
    pub fn at(self) -> u32 {
        self.at
    }

    /// First tick after the opened room.
    fn end(self) -> u32 {
        self.at.saturating_add(self.length)
    }

    /// Where a position at `tick` goes: later when it is at or after the rift.
    fn shift(self, tick: u64) -> u64 {
        if tick >= u64::from(self.at) {
            tick.saturating_add(u64::from(self.length))
        } else {
            tick
        }
    }

    /// Where the end of a span goes. A span that ends right at the rift stays before it.
    fn shift_end(self, tick: u64) -> u64 {
        if tick > u64::from(self.at) {
            tick.saturating_add(u64::from(self.length))
        } else {
            tick
        }
    }

    /// `region` after the rift; it grows when the rift opens inside it.
    #[must_use]
    pub fn shift_loop(self, region: LoopRegion) -> LoopRegion {
        LoopRegion {
            start_tick: self.shift(region.start_tick),
            end_tick: self.shift_end(region.end_tick),
        }
    }

    /// `region` after the rift; it grows when the rift opens inside it.
    #[must_use]
    pub fn shift_punch(self, region: PunchRegion) -> PunchRegion {
        PunchRegion {
            in_tick: self.shift(region.in_tick),
            out_tick: self.shift_end(region.out_tick),
        }
    }

    /// Moves the markers at or after the rift.
    pub fn shift_markers(self, markers: &mut SlotMap<CueMarkerId, CueMarker>) {
        for marker in markers.values_mut() {
            marker.tick = self.shift(marker.tick);
        }
    }
}

/// Start ticks of the pooled clips, in pool order. Legacy clips placed in samples are left out.
struct ClipStarts {
    ticks: Vec<u32>,
}

impl ClipStarts {
    /// Gathers the starts of every clip in `pool`.
    fn gather(pool: &SlotMap<ClipId, Clip>) -> Self {
        let mut ticks = Vec::with_capacity(pool.len());
        ticks.extend(
            pool.values()
                .filter_map(|clip| clip.time.start_tick())
                .map(|tick| u32::try_from(tick).unwrap_or(u32::MAX)),
        );
        Self { ticks }
    }

    /// Writes the starts back to the clips they were gathered from.
    fn scatter(self, pool: &mut SlotMap<ClipId, Clip>) {
        let placed = pool
            .values_mut()
            .filter(|clip| clip.time.start_tick().is_some());
        for (clip, tick) in placed.zip(self.ticks) {
            clip.time.set_start_tick(tick);
        }
    }
}

/// Adds `delta`, wrapping, to every tick at or after `from`.
///
/// Free of branches and calls, so it compiles to SIMD on every target we ship.
fn shift_from(ticks: &mut [u32], from: u32, delta: u32) {
    for tick in ticks {
        let moves = u32::from(*tick >= from).wrapping_neg();
        *tick = tick.wrapping_add(delta & moves);
    }
}

impl ApplicationState {
    /// Checks that everything `rift` moves stays on the timeline.
    pub fn check_rift_room(&self, rift: TimeRift) -> Result<(), TimeRiftError> {
        let scale = TickScale::new(self.transport.bpm, self.audio_config.sample_rate);
        let clips = self
            .clips_pool
            .values()
            .filter_map(|clip| clip.time.end_tick(scale));
        let points = self
            .automation_pool
            .values()
            .filter_map(|lane| lane.points.last())
            .map(|point| u64::from(point.time_ticks));
        let regions = self
            .automation_pool
            .values()
            .filter_map(|lane| lane.regions.last())
            .map(|region| u64::from(region.end_ticks()));
        let last = clips.chain(points).chain(regions).max().unwrap_or(0);
        if rift.shift(last) > u64::from(u32::MAX) {
            return Err(TimeRiftError::OutOfRange);
        }
        Ok(())
    }

    /// Clips that span the tick `rift` opens at and have to be cut there, with their tracks.
    pub fn clips_cut_by(&self, rift: TimeRift) -> Vec<(TrackId, ClipId)> {
        let scale = TickScale::new(self.transport.bpm, self.audio_config.sample_rate);
        let at = u64::from(rift.at);
        let cut: HashSet<ClipId> = self
            .clips_pool
            .iter()
            .filter(|(_, clip)| clip.time.is_cut_by(at, scale))
            .map(|(id, _)| id)
            .collect();
        if cut.is_empty() {
            return Vec::new();
        }
        self.tracks
            .iter()
            .flat_map(|(track_id, track)| track.clips.iter().map(move |clip| (track_id, *clip)))
            .filter(|(_, clip)| cut.contains(clip))
            .collect()
    }

    /// Whether any clip starts at or after `rift`.
    pub fn has_clips_after(&self, rift: TimeRift) -> bool {
        self.clips_pool
            .values()
            .filter_map(|clip| clip.time.start_tick())
            .any(|start| start >= u64::from(rift.at))
    }

    /// Moves every clip at or after `rift` later by its length. Track clip lists stay sorted,
    /// because clips keep their order.
    pub(crate) fn open_rift_in_clips(&mut self, rift: TimeRift) {
        self.shift_clips(rift.at, rift.length);
    }

    /// Moves the clips behind an open `rift` back, undoing [`Self::open_rift_in_clips`].
    pub(crate) fn close_rift_in_clips(&mut self, rift: TimeRift) {
        self.shift_clips(rift.end(), rift.length.wrapping_neg());
    }

    fn shift_clips(&mut self, from: u32, delta: u32) {
        let mut starts = ClipStarts::gather(&self.clips_pool);
        shift_from(&mut starts.ticks, from, delta);
        starts.scatter(self.clips_pool.unrecorded());
    }
}

impl AutomationLane {
    /// Whether `rift` moves any point or region of the lane.
    pub fn is_changed_by(&self, rift: TimeRift) -> bool {
        self.points
            .last()
            .is_some_and(|point| point.time_ticks >= rift.at)
            || self
                .regions
                .last()
                .is_some_and(|region| region.end_ticks() > rift.at)
    }

    /// Moves the points and regions at or after `rift` later by its length and cuts the region
    /// it opens in. Where a curve crosses the rift, the opened room holds the value it had
    /// there, so the curve before the rift does not stretch into the room.
    pub fn open_rift(&mut self, rift: TimeRift) {
        let crossing = self.crossing_at(rift.at);

        let crossed = self
            .region_at(rift.at)
            .filter(|region| region.start_ticks < rift.at)
            .map(|region| region.id);
        if let Some(id) = crossed
            && let Err(error) = self.slice_region(id, rift.at)
        {
            tracing::error!("Could not cut an automation region for a time rift: {error}");
        }
        let first_region = self
            .regions
            .partition_point(|region| region.start_ticks < rift.at);
        for region in self.regions.iter_mut().skip(first_region) {
            region.start_ticks = region.start_ticks.saturating_add(rift.length);
        }
        let first_point = self
            .points
            .partition_point(|point| point.time_ticks < rift.at);
        for point in self.points.iter_mut().skip(first_point) {
            point.time_ticks = point.time_ticks.saturating_add(rift.length);
        }

        let Some(crossing) = crossing else {
            return;
        };
        self.add_point(AutomationPoint::new(rift.at, crossing.value));
        if let Some(resumed) = crossing.resumed {
            // A region right behind the rift keeps its points as they are: the curve resumes on
            // the last tick before it.
            let region_follows = self
                .regions
                .iter()
                .any(|region| region.start_ticks == rift.end());
            self.add_point(AutomationPoint {
                time_ticks: rift.end().saturating_sub(u32::from(region_follows)),
                ..resumed
            });
        }
    }

    /// The curve segment that crosses or ends at `tick`, or `None` when the lane holds one value
    /// from the point before `tick` to the point after it, whatever the distance between them.
    fn crossing_at(&self, tick: u32) -> Option<CurveCrossing> {
        let next = self.points.partition_point(|point| point.time_ticks < tick);
        let before = self.points.get(next.checked_sub(1)?)?;
        let after = self.points.get(next)?;
        let is_flat =
            before.curve_type == AutomationCurveType::Linear && before.value == after.value;
        if is_flat || before.curve_type == AutomationCurveType::Step {
            return None;
        }
        if after.time_ticks == tick {
            return Some(CurveCrossing {
                value: after.value,
                resumed: None,
            });
        }
        let value = interpolate_points(&self.points, tick)?;
        Some(CurveCrossing {
            value,
            resumed: Some(AutomationPoint {
                value,
                // Handles describe the whole segment, not the part after the cut.
                handles: None,
                ..before.clone()
            }),
        })
    }
}

/// Where a rift cuts a curve segment.
struct CurveCrossing {
    /// Value of the curve at the cut.
    value: NormalizedF64,
    /// Point that continues the segment behind the rift, unless a point is already there.
    resumed: Option<AutomationPoint>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rifts_are_never_empty_and_stay_on_the_timeline() {
        assert_eq!(TimeRift::new(960, 0), Err(TimeRiftError::Empty));
        assert_eq!(
            TimeRift::new(u64::from(u32::MAX), 1),
            Err(TimeRiftError::OutOfRange)
        );
        assert_eq!(TimeRift::new(0, u64::MAX), Err(TimeRiftError::OutOfRange));
        assert!(TimeRift::new(u64::from(u32::MAX) - 1, 1).is_ok());
    }

    #[test]
    fn the_vectorized_shift_matches_a_plain_one_at_every_length() {
        // Lengths around the vector widths, so both the vector body and its tail run.
        for length in 0..40_u32 {
            let original: Vec<u32> = (0..length).map(|index| index * 7_919 % 4_000).collect();
            let expected: Vec<u32> = original
                .iter()
                .map(|tick| if *tick >= 1_920 { tick + 3_840 } else { *tick })
                .collect();
            let mut ticks = original.clone();
            shift_from(&mut ticks, 1_920, 3_840);
            assert_eq!(ticks, expected);
            shift_from(&mut ticks, 1_920 + 3_840, 3_840_u32.wrapping_neg());
            assert_eq!(ticks, original);
        }
    }

    #[test]
    fn regions_that_end_or_start_at_the_rift_do_not_grow() -> Result<(), TimeRiftError> {
        let rift = TimeRift::new(960, 480)?;
        let region = |start_tick, end_tick| LoopRegion {
            start_tick,
            end_tick,
        };
        assert_eq!(rift.shift_loop(region(0, 960)), region(0, 960));
        assert_eq!(rift.shift_loop(region(960, 1_920)), region(1_440, 2_400));
        assert_eq!(rift.shift_loop(region(480, 1_920)), region(480, 2_400));
        Ok(())
    }
}
