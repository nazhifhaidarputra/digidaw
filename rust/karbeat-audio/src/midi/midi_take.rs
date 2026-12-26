//! Turns the events of a MIDI take into notes and controller lanes.
//!
//! The engine sends events with the frame that was heard when they were played, and marks that
//! place engine frames on the timeline. A note therefore lands where it was heard being played,
//! whatever the output latency, and stays on its beat when the tempo changes.

use std::{mem::take, sync::Arc, time::Instant};

use karbeat_core::{
    core::{
        file_manager::midi::recorded_lane_target,
        project::track::controller_lane::{
            ControllerLane, ControllerPoint, ControllerShape, ControllerTarget,
        },
    },
    shared::constants::f64::PPQ,
};
use rtrb::Consumer;

use super::MidiInputMessage;
use crate::{
    engine::{MidiTakeItem, TakeShared},
    playback_sync::OutputClock,
};

/// Ticks a note may be played before the take starts and still belong to its first beat.
const EARLY_TICKS: f64 = PPQ / 4.0;

/// A note of a MIDI take. Ticks count from the start of the take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordedMidiNote {
    pub key: u8,
    pub velocity: u8,
    pub start_tick: u64,
    pub duration: u64,
}

/// What a finished MIDI take recorded.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordedMidi {
    /// Timeline tick the take starts at.
    pub start_tick: u64,
    /// Length of the take in ticks.
    pub length_ticks: u64,
    /// Notes in the order they ended.
    pub notes: Vec<RecordedMidiNote>,
    pub controller_lanes: Vec<ControllerLane>,
}

/// Notes a MIDI take recorded since the last read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MidiTakeProgress {
    /// Index of the first note of `notes` within the take.
    pub note_offset: usize,
    /// Notes that ended since the last read.
    pub notes: Vec<RecordedMidiNote>,
    /// Notes still held, as long as they are so far.
    pub held: Vec<RecordedMidiNote>,
}

/// Where engine frames lie on the timeline from `frame` on.
#[derive(Clone, Copy, Debug)]
struct Mark {
    frame: u64,
    tick: f64,
    ticks_per_frame: f64,
}

/// A note whose key is still down. The tick counts from the start of the take and is negative
/// for a note played before it.
#[derive(Clone, Copy, Debug)]
struct HeldNote {
    key: u8,
    velocity: u8,
    start: f64,
}

/// Collects a MIDI take from its ring.
pub(crate) struct MidiTakeRecorder {
    items: Consumer<MidiTakeItem>,
    shared: Arc<TakeShared>,
    clock: Arc<OutputClock>,
    marks: Vec<Mark>,
    /// Events played before the take started, until it does.
    waiting: Vec<(u64, MidiInputMessage)>,
    held: Vec<HeldNote>,
    notes: Vec<RecordedMidiNote>,
    /// Values each controller was set to, and the ticks they were set at.
    controllers: Vec<(ControllerTarget, Vec<(f64, i16)>)>,
    reported_notes: usize,
}

impl MidiTakeRecorder {
    pub(crate) fn new(
        items: Consumer<MidiTakeItem>,
        shared: Arc<TakeShared>,
        clock: Arc<OutputClock>,
    ) -> Self {
        Self {
            items,
            shared,
            clock,
            marks: Vec::new(),
            waiting: Vec::new(),
            held: Vec::new(),
            notes: Vec::new(),
            controllers: Vec::new(),
            reported_notes: 0,
        }
    }

    /// Whether the engine has let go of the take, so its ring gets nothing more.
    pub(crate) fn is_ended(&self) -> bool {
        self.shared.ended() || self.items.is_abandoned()
    }

    /// Reads what the engine sent. Tells it to stop once the punch-out has been heard.
    pub(crate) fn drain(&mut self) {
        while let Ok(item) = self.items.pop() {
            match item {
                MidiTakeItem::Mark {
                    frame,
                    tick,
                    ticks_per_frame,
                } => {
                    let is_start = self.marks.is_empty();
                    self.marks.push(Mark {
                        frame,
                        tick,
                        ticks_per_frame,
                    });
                    if is_start {
                        for (frame, message) in take(&mut self.waiting) {
                            self.record(frame, message);
                        }
                    }
                }
                MidiTakeItem::Event { frame, message } if self.marks.is_empty() => {
                    self.waiting.push((frame, message));
                }
                MidiTakeItem::Event { frame, message } => self.record(frame, message),
            }
        }
        if let (Some(start), Some(limit)) = (self.shared.start(), self.shared.length_limit())
            && self
                .clock
                .heard_engine_frame(Instant::now())
                .is_some_and(|heard| heard >= start.render_frame.saturating_add(limit))
        {
            self.shared.complete();
        }
    }

    /// What was recorded since the last call.
    pub(crate) fn progress(&mut self) -> MidiTakeProgress {
        self.drain();
        let end = self.length();
        let note_offset = self.reported_notes;
        self.reported_notes = self.notes.len();
        MidiTakeProgress {
            note_offset,
            notes: self.notes.get(note_offset..).unwrap_or_default().to_vec(),
            held: self
                .held
                .iter()
                .filter_map(|held| held.ended_at(end, end))
                .collect(),
        }
    }

    /// Everything the take recorded, or `None` when nothing was played in it. Notes still held
    /// end with the take.
    pub(crate) fn finish(mut self) -> Option<RecordedMidi> {
        self.drain();
        let dropped = self.shared.dropped_frames();
        if dropped > 0 {
            tracing::warn!("A MIDI take lost {dropped} events because they were not read in time");
        }
        let start = self.marks.first()?;
        let start_tick = start.tick.round() as u64;
        let length = self.length();
        for held in take(&mut self.held) {
            self.notes.extend(held.ended_at(length, length));
        }
        let notes: Vec<RecordedMidiNote> = self
            .notes
            .into_iter()
            .filter_map(|note| note.cut_to(length.round() as u64))
            .collect();
        let controller_lanes: Vec<ControllerLane> = self
            .controllers
            .into_iter()
            .filter_map(|(target, values)| lane(target, &values, length))
            .collect();
        let length_ticks = length.round() as u64;
        let is_empty = notes.is_empty() && controller_lanes.is_empty();
        (!is_empty && length_ticks > 0).then_some(RecordedMidi {
            start_tick,
            length_ticks,
            notes,
            controller_lanes,
        })
    }

    /// Timeline tick of engine frame `frame`, once the take has started.
    fn tick_at(&self, frame: u64) -> Option<f64> {
        let index = self
            .marks
            .partition_point(|mark| mark.frame <= frame)
            .saturating_sub(1);
        let mark = self.marks.get(index)?;
        let elapsed = frame as f64 - mark.frame as f64;
        Some(mark.tick + elapsed * mark.ticks_per_frame)
    }

    /// Ticks from the start of the take to engine frame `frame`; negative before it.
    fn take_tick(&self, frame: u64) -> Option<f64> {
        Some(self.tick_at(frame)? - self.marks.first()?.tick)
    }

    /// Ticks the take is long so far, cut to its punch-out.
    fn length(&self) -> f64 {
        let Some(start) = self.shared.start() else {
            return 0.0;
        };
        let frames = self
            .shared
            .length_limit()
            .unwrap_or(u64::MAX)
            .min(self.shared.frames());
        self.take_tick(start.render_frame.saturating_add(frames))
            .unwrap_or(0.0)
    }

    fn record(&mut self, frame: u64, message: MidiInputMessage) {
        let Some(tick) = self.take_tick(frame) else {
            return;
        };
        match message {
            MidiInputMessage::NoteOn { key, velocity } => {
                // Struck again before it was let go, as two inputs can.
                self.release(key.get(), tick);
                self.held.push(HeldNote {
                    key: key.get(),
                    velocity: velocity.get(),
                    start: tick,
                });
            }
            MidiInputMessage::NoteOff { key } => self.release(key.get(), tick),
            MidiInputMessage::Controller { target, value } => {
                if !recorded_lane_target(target) {
                    return;
                }
                match self.controllers.iter_mut().find(|(to, _)| *to == target) {
                    Some((_, values)) => values.push((tick, value)),
                    None => self.controllers.push((target, vec![(tick, value)])),
                }
            }
            MidiInputMessage::ReleaseAll => {
                for held in take(&mut self.held) {
                    self.notes.extend(held.ended_at(tick, f64::MAX));
                }
            }
        }
    }

    fn release(&mut self, key: u8, tick: f64) {
        if let Some(index) = self.held.iter().position(|held| held.key == key) {
            let held = self.held.remove(index);
            self.notes.extend(held.ended_at(tick, f64::MAX));
        }
    }
}

impl HeldNote {
    /// The note once it ends at `end`, cut to `limit`. `None` when it does not belong to the
    /// take: it ended before the take started, or was already sounding well before.
    fn ended_at(self, end: f64, limit: f64) -> Option<RecordedMidiNote> {
        if self.start < -EARLY_TICKS || end <= 0.0 || self.start >= limit {
            return None;
        }
        let start_tick = self.start.max(0.0).round() as u64;
        let end_tick = end.min(limit).round() as u64;
        Some(RecordedMidiNote {
            key: self.key,
            velocity: self.velocity,
            start_tick,
            duration: end_tick.saturating_sub(start_tick).max(1),
        })
    }
}

impl RecordedMidiNote {
    /// The note without what lies past `limit`, or `None` when all of it does.
    fn cut_to(self, limit: u64) -> Option<Self> {
        let room = limit
            .checked_sub(self.start_tick)
            .filter(|room| *room > 0)?;
        Some(Self {
            duration: self.duration.min(room),
            ..self
        })
    }
}

/// The lane through `values`, or `None` when the controller never left its neutral value. What
/// it was set to when the take started counts from the start.
fn lane(target: ControllerTarget, values: &[(f64, i16)], length: f64) -> Option<ControllerLane> {
    let neutral = target.message(target.neutral());
    let mut points: Vec<(u64, i16)> = Vec::new();
    for (tick, value) in values.iter().filter(|(tick, _)| *tick < length) {
        let tick = tick.max(0.0).round() as u64;
        match points.last_mut() {
            Some((last_tick, last_value)) if *last_tick == tick => *last_value = *value,
            Some((_, last_value)) if last_value == value => {}
            _ => points.push((tick, *value)),
        }
    }
    if points.iter().all(|(_, value)| *value == neutral) {
        return None;
    }
    let points = points
        .into_iter()
        .map(|(tick, value)| ControllerPoint {
            tick,
            value: target.value_of(value),
            shape: ControllerShape::Hold,
        })
        .collect();
    Some(ControllerLane::new(target, points))
}
