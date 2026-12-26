//! Plays the controller lanes of patterns: the sustain pedal, pitch bend, and control changes.
//!
//! Notes are events, but a controller is state: what it is set to matters even when the message
//! that set it lies before the playhead. The engine therefore remembers what each generator last
//! received, and every block sends only what differs from what the lanes ask for. Starting in the
//! middle of a clip, cutting a clip, editing a lane while it plays, and unmuting a track all send
//! the values they need this way, without cases of their own.

use std::ops::Range;

use karbeat_core::core::project::track::controller_lane::{ControllerLane, ControllerTarget};
use karbeat_plugin_api::types::{MidiEvent, MidiMessage};
use smallvec::SmallVec;

/// Where a clip plays its pattern, in ticks.
#[derive(Clone, Copy, Debug)]
pub(super) struct ClipTicks {
    /// Timeline tick the clip starts on.
    pub start: u64,
    /// Timeline tick the clip ends on, exclusive.
    pub end: u64,
    /// Pattern tick the clip starts playing from.
    pub offset: u64,
}

impl ClipTicks {
    /// A pattern played on its own, from its first tick.
    pub const PATTERN: Self = Self {
        start: 0,
        end: u64::MAX,
        offset: 0,
    };

    /// The part of the clip inside `ticks`, when they meet.
    fn within(self, ticks: &Range<u64>) -> Option<Range<u64>> {
        let part = self.start.max(ticks.start)..self.end.min(ticks.end);
        (!part.is_empty()).then_some(part)
    }
}

/// One controller a lane has driven on a generator.
#[derive(Clone, Copy, Debug)]
struct TrackedController {
    target: ControllerTarget,
    /// MIDI value the plugin last received; `None` when it is not known.
    delivered: Option<i16>,
    /// MIDI value the plugin has once it receives what is queued.
    queued: Option<i16>,
    /// Tick the last clip driving the controller in this block ends on.
    driven_until: Option<u64>,
}

impl TrackedController {
    /// Whether a lane left the controller away from its neutral value.
    fn is_displaced(&self) -> bool {
        self.queued
            .is_some_and(|value| value != self.target.message(self.target.neutral()))
    }
}

/// A controller message waiting to be merged into the block's MIDI events.
#[derive(Clone, Copy, Debug)]
struct QueuedController {
    sample_offset: usize,
    target: ControllerTarget,
    value: i16,
}

impl QueuedController {
    fn event(self) -> MidiEvent {
        MidiEvent {
            sample_offset: self.sample_offset,
            data: controller_message(self.target, self.value),
        }
    }
}

/// The message that sets `target` to `value`. Pattern notes and live MIDI play on channel 0.
pub(super) fn controller_message(target: ControllerTarget, value: i16) -> MidiMessage {
    match target {
        ControllerTarget::PitchBend => MidiMessage::PitchBend { channel: 0, value },
        ControllerTarget::Control(number) => MidiMessage::ControlChange {
            channel: 0,
            controller: number.get(),
            value: u8::try_from(value).unwrap_or(0),
        },
    }
}

/// The controllers lanes drive on one generator.
///
/// The buffers keep their capacity between blocks, so once warm a block does not allocate.
#[derive(Debug, Default)]
pub struct ControllerTracker {
    controllers: SmallVec<[TrackedController; 8]>,
    queue: SmallVec<[QueuedController; 32]>,
    /// Whether a live player is holding a pedal down.
    live_pedal: bool,
}

impl ControllerTracker {
    /// Whether no lane has ever driven a controller here, so a block without lanes has nothing
    /// to do.
    pub fn is_idle(&self) -> bool {
        self.controllers.is_empty()
    }

    /// Whether a pedal is keeping released notes sounding.
    pub fn holds_notes(&self) -> bool {
        self.live_pedal
            || self
                .controllers
                .iter()
                .any(|controller| controller.target.holds_notes() && controller.is_displaced())
    }

    /// Notes whether a live player holds a pedal down. Lanes keep driving their controllers:
    /// what is played live lasts until the lane's next change.
    pub fn set_live_pedal(&mut self, is_down: bool) {
        self.live_pedal = is_down;
    }

    /// Starts scheduling a block. Follow with [`Self::play`] for every lane in the block, then
    /// [`Self::settle`] and [`Self::merge_into`].
    pub fn begin_block(&mut self) {
        self.queue.clear();
        for controller in &mut self.controllers {
            controller.driven_until = None;
        }
    }

    /// Queues what `lane` plays in the clip `clip` on the block's `ticks`. `offset` gives the
    /// frame of a tick. Clips come in the order they start.
    pub(super) fn play(
        &mut self,
        lane: &ControllerLane,
        clip: ClipTicks,
        ticks: &Range<u64>,
        offset: impl Fn(u64) -> usize,
    ) {
        if clip.start >= ticks.end || clip.end < ticks.start {
            return;
        }
        let target = lane.target();
        let index = self.track(target);
        let Some(controller) = self.controllers.get_mut(index) else {
            return;
        };
        let previous_end = controller.driven_until;
        controller.driven_until = Some(previous_end.map_or(clip.end, |end| end.max(clip.end)));
        // The pedal lifts between clips, even when both hold it, or the notes of the first
        // would ring on through the second.
        if let Some(end) = previous_end
            && target.holds_notes()
            && end <= clip.start
        {
            self.set(index, offset(end), target.message(target.neutral()));
        }
        let Some(part) = clip.within(ticks) else {
            return;
        };
        let content = |tick: u64| tick.saturating_sub(clip.start).saturating_add(clip.offset);
        self.set(
            index,
            offset(part.start),
            lane.message_at(content(part.start)),
        );
        for (tick, value) in lane.messages(content(part.start)..content(part.end)) {
            let tick = tick.saturating_sub(clip.offset).saturating_add(clip.start);
            self.set(index, offset(tick), value);
        }
    }

    /// Returns controllers no clip drives any more to their neutral value.
    ///
    /// A pedal lifts where its clip ends, so no note hangs. Anything else keeps its value for
    /// the release of the clip's last notes, until another clip plays without driving it.
    pub(super) fn settle(
        &mut self,
        clips: impl Iterator<Item = ClipTicks> + Clone,
        ticks: &Range<u64>,
        offset: impl Fn(u64) -> usize,
    ) {
        for index in 0..self.controllers.len() {
            let Some(controller) = self.controllers.get(index).copied() else {
                break;
            };
            if !controller.is_displaced() {
                continue;
            }
            let free_from = controller.driven_until.unwrap_or(0).max(ticks.start);
            let release = if controller.target.holds_notes() {
                (free_from < ticks.end).then_some(free_from)
            } else {
                clips
                    .clone()
                    .filter_map(|clip| {
                        let part = clip.within(ticks)?;
                        let from = part.start.max(free_from);
                        (from < part.end).then_some(from)
                    })
                    .min()
            };
            if let Some(tick) = release {
                let neutral = controller.target.message(controller.target.neutral());
                self.set(index, offset(tick), neutral);
            }
        }
    }

    /// Adds the queued messages to `events`, which are in time order.
    ///
    /// On one frame, notes end first, then controllers change, then notes start: a note ending
    /// as the pedal goes down is not held by it, and a new note starts with its controllers set.
    pub fn merge_into(&mut self, events: &mut SmallVec<[MidiEvent; 4]>) {
        self.queue.sort_by_key(|queued| queued.sample_offset);
        for queued in self.queue.drain(..) {
            let mut position = events.partition_point(|e| e.sample_offset <= queued.sample_offset);
            while let Some(previous) = position.checked_sub(1)
                && events.get(previous).is_some_and(|event| {
                    event.sample_offset == queued.sample_offset
                        && matches!(
                            event.data,
                            MidiMessage::NoteOn { .. } | MidiMessage::NoteExpression { .. }
                        )
                })
            {
                position = previous;
            }
            events.insert(position, queued.event());
        }
    }

    /// Queues the neutral value of every controller a lane left away from it, at the start of
    /// the next block. Used when playback stops or jumps.
    pub fn release(&mut self, events: &mut SmallVec<[MidiEvent; 4]>) {
        for controller in &mut self.controllers {
            if controller.is_displaced() {
                let value = controller.target.message(controller.target.neutral());
                controller.queued = Some(value);
                events.push(
                    QueuedController {
                        sample_offset: 0,
                        target: controller.target,
                        value,
                    }
                    .event(),
                );
            }
        }
    }

    /// Ends a block. When the generator did not run, its queued messages were dropped, so the
    /// next block compares against what it really received.
    pub fn finish_block(&mut self, delivered: bool) {
        for controller in &mut self.controllers {
            if delivered {
                controller.delivered = controller.queued;
            } else {
                controller.queued = controller.delivered;
            }
        }
    }

    /// Forgets what the plugin received, when another one takes its place.
    pub fn forget(&mut self) {
        self.controllers.clear();
        self.queue.clear();
    }

    /// Index of the entry for `target`, added when a lane drives it for the first time.
    fn track(&mut self, target: ControllerTarget) -> usize {
        self.controllers
            .iter()
            .position(|controller| controller.target == target)
            .unwrap_or_else(|| {
                self.controllers.push(TrackedController {
                    target,
                    delivered: None,
                    queued: None,
                    driven_until: None,
                });
                self.controllers.len().saturating_sub(1)
            })
    }

    /// Queues `value` for the controller at `index`, unless it is set to that already.
    fn set(&mut self, index: usize, sample_offset: usize, value: i16) {
        if let Some(controller) = self.controllers.get_mut(index)
            && controller.queued != Some(value)
        {
            controller.queued = Some(value);
            self.queue.push(QueuedController {
                sample_offset,
                target: controller.target,
                value,
            });
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "controller tests fail immediately when their fixtures are invalid"
)]
mod tests {
    use super::{ClipTicks, ControllerTracker};
    use karbeat_core::core::project::track::controller_lane::{
        ControllerLane, ControllerNumber, ControllerPoint, ControllerShape, ControllerTarget,
    };
    use karbeat_plugin_api::types::{MidiEvent, MidiMessage};
    use karbeat_utils::types::NormalizedF32;
    use smallvec::SmallVec;
    use std::ops::Range;

    const BEND: ControllerTarget = ControllerTarget::PitchBend;
    const PEDAL: ControllerTarget = ControllerTarget::SUSTAIN;

    fn lane(target: ControllerTarget, points: &[(u64, f32)]) -> ControllerLane {
        let point = |&(tick, value)| ControllerPoint {
            tick,
            value: NormalizedF32::new(value),
            shape: ControllerShape::Hold,
        };
        ControllerLane::new(target, points.iter().map(point).collect())
    }

    fn clip(start: u64, end: u64, offset: u64) -> ClipTicks {
        ClipTicks { start, end, offset }
    }

    fn note(sample_offset: usize, on: bool) -> MidiEvent {
        let (note_id, channel, key) = (None, 0, 60);
        MidiEvent {
            sample_offset,
            data: if on {
                MidiMessage::NoteOn {
                    note_id,
                    channel,
                    key,
                    velocity: 100,
                }
            } else {
                MidiMessage::NoteOff {
                    note_id,
                    channel,
                    key,
                }
            },
        }
    }

    /// Frame and content of each event: a note edge, a pedal, a bend, or a control change.
    fn describe(events: &[MidiEvent]) -> Vec<(usize, &'static str, i16)> {
        events
            .iter()
            .map(|event| {
                let (kind, value) = match event.data {
                    MidiMessage::NoteOn { .. } => ("on", 0),
                    MidiMessage::NoteOff { .. } => ("off", 0),
                    MidiMessage::ControlChange {
                        controller: 64,
                        value,
                        ..
                    } => ("pedal", i16::from(value)),
                    MidiMessage::ControlChange { value, .. } => ("cc", i16::from(value)),
                    MidiMessage::PitchBend { value, .. } => ("bend", value),
                    MidiMessage::NoteExpression { .. } => ("expression", 0),
                };
                (event.sample_offset, kind, value)
            })
            .collect()
    }

    /// One block of `ticks`, one frame a tick, merged into `events`.
    fn block(
        tracker: &mut ControllerTracker,
        clips: &[(ClipTicks, &[ControllerLane])],
        ticks: Range<u64>,
        events: Vec<MidiEvent>,
    ) -> Vec<(usize, &'static str, i16)> {
        let mut events = SmallVec::from_iter(events);
        let start = ticks.start;
        let offset = |tick: u64| usize::try_from(tick.saturating_sub(start)).unwrap_or(0);
        tracker.begin_block();
        for (time, lanes) in clips {
            for lane in *lanes {
                tracker.play(lane, *time, &ticks, offset);
            }
        }
        tracker.settle(clips.iter().map(|(time, _)| *time), &ticks, offset);
        tracker.merge_into(&mut events);
        tracker.finish_block(true);
        describe(&events)
    }

    #[test]
    fn starting_inside_a_clip_sends_the_value_in_effect() {
        let lanes = [lane(PEDAL, &[(0, 1.0), (900, 0.0)])];
        let mut tracker = ControllerTracker::default();
        let placed = [(clip(1_000, 2_000, 0), &lanes[..])];
        assert_eq!(
            block(&mut tracker, &placed, 1_500..1_600, vec![]),
            [(0, "pedal", 127)]
        );
        assert!(tracker.holds_notes());
        // Nothing changes until the pedal lifts.
        assert_eq!(block(&mut tracker, &placed, 1_600..1_700, vec![]), []);
        assert_eq!(
            block(&mut tracker, &placed, 1_850..1_950, vec![]),
            [(50, "pedal", 0)]
        );
        assert!(!tracker.holds_notes());
    }

    #[test]
    fn a_cut_clip_plays_its_part_of_the_lane() {
        let lanes = [lane(BEND, &[(0, 0.75), (480, 0.25)])];
        let mut tracker = ControllerTracker::default();
        let placed = [(clip(0, 960, 300), &lanes[..])];
        assert_eq!(
            block(&mut tracker, &placed, 0..960, vec![]),
            [(0, "bend", 4_095), (180, "bend", -4_096)]
        );
    }

    #[test]
    fn the_pedal_lifts_between_clips_that_both_hold_it() {
        let lanes = [lane(PEDAL, &[(0, 1.0)])];
        let mut tracker = ControllerTracker::default();
        let placed = [
            (clip(0, 100, 0), &lanes[..]),
            (clip(100, 200, 0), &lanes[..]),
        ];
        let notes = vec![note(0, true), note(100, false), note(100, true)];
        // The first clip's note ends and is let go before the second clip's note starts.
        assert_eq!(
            block(&mut tracker, &placed, 0..150, notes),
            [
                (0, "pedal", 127),
                (0, "on", 0),
                (100, "off", 0),
                (100, "pedal", 0),
                (100, "pedal", 127),
                (100, "on", 0)
            ]
        );
        assert_eq!(
            block(&mut tracker, &placed[1..], 150..250, vec![]),
            [(50, "pedal", 0)]
        );
    }

    #[test]
    fn a_bend_outlives_its_clip_until_another_clip_plays() {
        let bent = [lane(BEND, &[(0, 1.0)])];
        let mut tracker = ControllerTracker::default();
        let first = (clip(0, 100, 0), &bent[..]);
        let second = (clip(300, 400, 0), &[][..]);
        assert_eq!(
            block(&mut tracker, &[first], 0..150, vec![]),
            [(0, "bend", 8_191)]
        );
        // The release of the last note keeps its pitch.
        assert_eq!(block(&mut tracker, &[], 150..250, vec![]), []);
        assert_eq!(
            block(&mut tracker, &[second], 250..350, vec![note(50, true)]),
            [(50, "bend", 0), (50, "on", 0)]
        );
    }

    #[test]
    fn removing_a_lane_while_it_plays_returns_its_controller() {
        let lanes = [
            lane(PEDAL, &[(0, 1.0)]),
            lane(
                ControllerTarget::Control(ControllerNumber::try_from(1).expect("modulation")),
                &[(0, 1.0)],
            ),
        ];
        let mut tracker = ControllerTracker::default();
        let time = clip(0, 1_000, 0);
        block(&mut tracker, &[(time, &lanes[..])], 0..100, vec![]);
        assert_eq!(
            block(&mut tracker, &[(time, &[][..])], 100..200, vec![]),
            [(0, "pedal", 0), (0, "cc", 0)]
        );
    }

    #[test]
    fn undelivered_values_are_sent_again() {
        let lanes = [lane(PEDAL, &[(0, 1.0)])];
        let mut tracker = ControllerTracker::default();
        let ticks = 0..100;
        for _ in 0..2 {
            let mut events = SmallVec::new();
            tracker.begin_block();
            tracker.play(&lanes[0], clip(0, 1_000, 0), &ticks, |_| 0);
            tracker.merge_into(&mut events);
            tracker.finish_block(false);
            assert_eq!(describe(&events), [(0, "pedal", 127)]);
        }
        assert!(!tracker.holds_notes(), "the plugin never got the pedal");
    }

    #[test]
    fn a_loop_presses_the_pedal_again_after_letting_go() {
        let lanes = [lane(PEDAL, &[(0, 1.0)])];
        let mut tracker = ControllerTracker::default();
        block(
            &mut tracker,
            &[(ClipTicks::PATTERN, &lanes[..])],
            0..100,
            vec![],
        );
        // Jumping back releases the held note and the pedal, then the pattern starts over.
        let mut events = SmallVec::from_iter([note(0, false)]);
        tracker.release(&mut events);
        events.push(note(0, true));
        assert_eq!(
            block(
                &mut tracker,
                &[(ClipTicks::PATTERN, &lanes[..])],
                0..100,
                events.into_iter().collect()
            ),
            [
                (0, "off", 0),
                (0, "pedal", 0),
                (0, "pedal", 127),
                (0, "on", 0)
            ]
        );
    }

    #[test]
    fn blocks_of_any_size_play_a_ramp_the_same() {
        let ramp = ControllerLane::new(
            BEND,
            [(13, 0.1), (977, 0.9)]
                .map(|(tick, value)| ControllerPoint {
                    tick,
                    value: NormalizedF32::new(value),
                    shape: ControllerShape::Ramp,
                })
                .to_vec(),
        );
        let lanes = [ramp];
        let placed = [(clip(40, 1_200, 7), &lanes[..])];
        let play = |size: usize| {
            let mut tracker = ControllerTracker::default();
            let mut played = Vec::new();
            for start in (0..1_300_u64).step_by(size) {
                let end = start.saturating_add(size as u64);
                played.extend(
                    block(&mut tracker, &placed, start..end, vec![])
                        .into_iter()
                        .map(|(frame, _, value)| (start as usize + frame, value)),
                );
            }
            played
        };
        let whole = play(1_300);
        assert!(whole.len() > 100, "only {} messages", whole.len());
        for size in [1, 5, 64, 333] {
            assert_eq!(play(size), whole, "blocks of {size}");
        }
    }
}
