//! Notes Wavi plays by itself: the arpeggiator and the clip player.
//!
//! Both follow the song position. A step belongs to a beat of the song, so playback from any
//! place hears the same steps. While the transport stands still, a clock starts with the first
//! key instead.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "steps and sample offsets are bounded by the block, and keys are clamped to MIDI range"
)]

use karbeat_macros::EnumParam;
use serde::{Deserialize, Serialize};

/// Most keys held at once. More are ignored.
pub const MAX_HELD_KEYS: usize = 32;

/// Most steps in the arpeggiator's pattern.
pub const MAX_ARP_STEPS: usize = 32;

/// Clips the clip player holds.
pub const CLIP_COUNT: usize = 12;

/// Most notes in a clip.
pub const MAX_CLIP_NOTES: usize = 256;

/// Longest clip, in beats.
pub const MAX_CLIP_BEATS: f64 = 64.0;

/// Most notes a sequencer keeps sounding.
const MAX_SOUNDING: usize = 64;

/// Samples that a key may come after a step or a clip note and still take part in it. Positions
/// in the song are rounded to samples, so a key on the same beat can be a sample late.
const EARLY: usize = 2;

/// Samples that the first key may come after a step and still play it.
const GRACE: i64 = 48;

/// Key that plays a clip as it was drawn.
const CLIP_ROOT: i32 = 60;

/// A note starting or ending within a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoteEvent {
    pub offset: usize,
    pub key: u8,
    /// Zero ends the note.
    pub velocity: u8,
}

/// Where a block lies in the song.
#[derive(Clone, Copy, Debug)]
pub struct BlockClock {
    /// Beat of the first sample.
    pub beat: f64,
    pub beats_per_sample: f64,
}

impl BlockClock {
    fn beat_at(&self, offset: usize) -> f64 {
        self.beat + offset as f64 * self.beats_per_sample
    }

    /// The sample closest to `beat`, counted from the start of the block.
    fn offset_of(&self, beat: f64) -> i64 {
        ((beat - self.beat) / self.beats_per_sample).round() as i64
    }
}

/// Gives sequencers a running clock while the transport stands still.
#[derive(Clone, Copy, Debug, Default)]
pub struct FreeClock {
    beat: Option<f64>,
}

impl FreeClock {
    /// The clock of a block of `frames` samples. `song_beat` is `None` while the transport
    /// stands still; the clock then runs for as long as `active` holds, from zero at sample
    /// `first_key`.
    pub fn next(
        &mut self,
        song_beat: Option<f64>,
        active: bool,
        first_key: usize,
        beats_per_sample: f64,
        frames: usize,
    ) -> BlockClock {
        if let Some(beat) = song_beat {
            self.beat = None;
            return BlockClock {
                beat,
                beats_per_sample,
            };
        }
        let beat = self.beat.filter(|_| active).unwrap_or_else(|| {
            // Adding zero turns a negative zero into a plain one.
            -(first_key as f64) * beats_per_sample + 0.0
        });
        self.beat = active.then_some(beat + frames as f64 * beats_per_sample);
        BlockClock {
            beat,
            beats_per_sample,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct HeldKey {
    key: u8,
    velocity: u8,
}

/// Held keys in the order they were pressed.
#[derive(Clone, Debug, Default)]
struct HeldKeys {
    keys: [HeldKey; MAX_HELD_KEYS],
    count: usize,
}

impl HeldKeys {
    fn as_slice(&self) -> &[HeldKey] {
        &self.keys[..self.count]
    }

    fn apply(&mut self, event: NoteEvent) {
        if let Some(place) = self
            .as_slice()
            .iter()
            .position(|held| held.key == event.key)
        {
            self.keys.copy_within(place + 1..self.count, place);
            self.count -= 1;
        }
        if event.velocity > 0 && self.count < MAX_HELD_KEYS {
            self.keys[self.count] = HeldKey {
                key: event.key,
                velocity: event.velocity,
            };
            self.count += 1;
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Sounding {
    key: u8,
    end_beat: f64,
}

/// Notes that were started and still have to end.
#[derive(Clone, Debug)]
struct SoundingNotes {
    notes: Vec<Sounding>,
}

impl Default for SoundingNotes {
    fn default() -> Self {
        Self {
            notes: Vec::with_capacity(MAX_SOUNDING),
        }
    }
}

impl SoundingNotes {
    /// Starts a note. One that sounds on the same key ends first.
    fn start(&mut self, note: NoteEvent, end_beat: f64, output: &mut Vec<NoteEvent>) {
        self.end_where(note.offset, output, |sounding| sounding.key == note.key);
        if self.notes.len() < MAX_SOUNDING && push(output, note) {
            self.notes.push(Sounding {
                key: note.key,
                end_beat,
            });
        }
    }

    fn end_where(
        &mut self,
        offset: usize,
        output: &mut Vec<NoteEvent>,
        ends: impl Fn(&Sounding) -> bool,
    ) {
        self.notes.retain(|sounding| {
            let end = NoteEvent {
                offset,
                key: sounding.key,
                velocity: 0,
            };
            // A note whose end does not fit into the output stays, and ends in the next block.
            !(ends(sounding) && push(output, end))
        });
    }

    fn end_all(&mut self, offset: usize, output: &mut Vec<NoteEvent>) {
        self.end_where(offset, output, |_| true);
    }

    /// Ends the notes whose time is over before sample `to`.
    fn end_due(&mut self, clock: &BlockClock, from: usize, to: usize, output: &mut Vec<NoteEvent>) {
        self.notes.retain(|sounding| {
            let due = clock.offset_of(sounding.end_beat);
            if due >= to as i64 {
                return true;
            }
            let end = NoteEvent {
                offset: due.max(from as i64) as usize,
                key: sounding.key,
                velocity: 0,
            };
            !push(output, end)
        });
    }
}

/// Adds an event unless the output is full: growing it would allocate on the audio thread.
fn push(output: &mut Vec<NoteEvent>, event: NoteEvent) -> bool {
    let fits = output.len() < output.capacity();
    if fits {
        output.push(event);
    }
    fits
}

/// Puts events in playing order. At the same sample, ends come before starts.
fn sort(events: &mut [NoteEvent]) {
    events.sort_unstable_by_key(|event| (event.offset, event.velocity > 0, event.key));
}

/// Finds the steps that start in a stretch of samples, each exactly once.
#[derive(Clone, Copy, Debug, Default)]
struct StepCounter {
    last: Option<i64>,
    next_beat: f64,
    /// Samples that the next step may lie in the past.
    grace: i64,
}

impl StepCounter {
    /// Forgets the last step after a jump in the song. Returns whether there was one.
    fn follow(&mut self, clock: &BlockClock, frames: usize) -> bool {
        let jumped = (clock.beat - self.next_beat).abs() > 2.0 * clock.beats_per_sample;
        if jumped {
            self.last = None;
        }
        self.next_beat = clock.beat_at(frames);
        jumped
    }

    /// Lets a step that has just started play again, for a key that came a little late.
    fn forgive(&mut self) {
        self.last = None;
        self.grace = GRACE;
    }

    /// Earliest sample a step may have started at to play in a stretch from sample `from`.
    fn earliest(&self, from: usize) -> i64 {
        // Rounding may place a step one sample before the stretch it belongs to.
        let slack = if self.last.is_some() { 1 } else { self.grace };
        from as i64 - slack
    }

    /// Next step that starts before sample `to`, and the sample it starts at. `start` tells the
    /// beat of a step, and `length` is the average length of one in beats.
    fn next(
        &mut self,
        clock: &BlockClock,
        from: usize,
        to: usize,
        length: f64,
        start: impl Fn(i64) -> f64,
    ) -> Option<(i64, usize)> {
        let first = (clock.beat_at(from) / length).floor() as i64 - 1;
        let first = self.last.map_or(first, |last| first.max(last + 1));
        for step in first.. {
            let offset = clock.offset_of(start(step));
            if offset >= to as i64 {
                return None;
            }
            if offset >= self.earliest(from) {
                self.last = Some(step);
                return Some((step, offset.max(from as i64) as usize));
            }
        }
        None
    }
}

// =====================================
// Arpeggiator
// =====================================

/// Order in which the arpeggiator plays held keys.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum ArpMode {
    #[default]
    Up,
    Down,
    UpDown,
    Random,
    Chord,
    AsPlayed,
}

/// One step of the arpeggiator's pattern.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct ArpStep {
    pub enabled: bool,
    /// Loudness against the held key, from 0.0 to 1.0.
    pub level: f32,
    /// Semitones added to the step's notes.
    pub transpose: i8,
}

impl Default for ArpStep {
    fn default() -> Self {
        Self {
            enabled: true,
            level: 1.0,
            transpose: 0,
        }
    }
}

/// Settings of the arpeggiator for one block.
#[derive(Clone, Copy, Debug)]
pub struct ArpSettings<'a> {
    pub mode: ArpMode,
    /// Beats per step.
    pub step_beats: f64,
    pub octaves: usize,
    /// Length of a note as a share of its step.
    pub gate: f64,
    /// How late every second step starts, from 0.0 (even) to 1.0 (half a step).
    pub swing: f64,
    pub seed: u32,
    /// Repeats for as long as keys are held. Empty plays every step.
    pub pattern: &'a [ArpStep],
}

#[derive(Clone, Debug, Default)]
pub struct Arpeggiator {
    held: HeldKeys,
    sounding: SoundingNotes,
    steps: StepCounter,
}

impl Arpeggiator {
    pub fn is_active(&self) -> bool {
        self.held.count > 0
    }

    /// Lets go of everything, for switching the arpeggiator off.
    pub fn stop(&mut self, output: &mut Vec<NoteEvent>) {
        self.held = HeldKeys::default();
        self.sounding.end_all(0, output);
        self.steps.last = None;
    }

    /// Turns the held keys in `input`, which is in playing order, into steps.
    pub fn process(
        &mut self,
        settings: &ArpSettings<'_>,
        clock: &BlockClock,
        frames: usize,
        input: &[NoteEvent],
        output: &mut Vec<NoteEvent>,
    ) {
        if self.steps.follow(clock, frames) {
            self.sounding.end_all(0, output);
        }
        let mut from = 0;
        for event in input {
            let offset = event.offset.min(frames).saturating_sub(EARLY).max(from);
            self.run(settings, clock, from, offset, output);
            from = offset;
            let first = self.held.count == 0;
            self.held.apply(*event);
            if first {
                self.steps.forgive();
            }
        }
        self.run(settings, clock, from, frames, output);
        self.sounding.end_due(clock, 0, frames, output);
        sort(output);
    }

    fn run(
        &mut self,
        settings: &ArpSettings<'_>,
        clock: &BlockClock,
        from: usize,
        to: usize,
        output: &mut Vec<NoteEvent>,
    ) {
        if from >= to {
            return;
        }
        let length = settings.step_beats.max(1.0 / 64.0);
        let late = 0.5 * settings.swing.clamp(0.0, 1.0);
        let start = |step: i64| {
            let swung = if step.rem_euclid(2) == 1 { late } else { 0.0 };
            (step as f64 + swung) * length
        };
        while let Some((step, offset)) = self.steps.next(clock, from, to, length, start) {
            // Notes that end before the step make room for it.
            self.sounding.end_due(clock, 0, offset + 1, output);
            self.play(settings, step, start(step), offset, length, output);
        }
        self.steps.grace = 0;
    }

    fn play(
        &mut self,
        settings: &ArpSettings<'_>,
        step: i64,
        beat: f64,
        offset: usize,
        length: f64,
        output: &mut Vec<NoteEvent>,
    ) {
        let count = self.held.count;
        if count == 0 {
            return;
        }
        let pattern = if settings.pattern.is_empty() {
            ArpStep::default()
        } else {
            settings.pattern[step.rem_euclid(settings.pattern.len() as i64) as usize]
        };
        if !pattern.enabled {
            return;
        }
        let mut keys = self.held.keys;
        let keys = &mut keys[..count];
        if settings.mode != ArpMode::AsPlayed {
            keys.sort_unstable_by_key(|held| held.key);
        }

        let octaves = settings.octaves.clamp(1, 8);
        let notes = (count * octaves) as i64;
        let place = match settings.mode {
            ArpMode::Up | ArpMode::AsPlayed => step.rem_euclid(notes),
            ArpMode::Down => notes - 1 - step.rem_euclid(notes),
            ArpMode::UpDown => {
                let turn = step.rem_euclid((2 * notes - 2).max(1));
                turn.min(2 * notes - 2 - turn).max(0)
            }
            ArpMode::Random => i64::from(scramble(settings.seed, step)) % notes,
            ArpMode::Chord => step.rem_euclid(octaves as i64) * count as i64,
        } as usize;
        let played = match settings.mode {
            ArpMode::Chord => &keys[..],
            _ => &keys[place % count..=place % count],
        };

        let end_beat = beat + length * settings.gate.clamp(0.01, 1.0);
        for held in played {
            let key =
                i32::from(held.key) + 12 * (place / count) as i32 + i32::from(pattern.transpose);
            let velocity = f32::from(held.velocity) * pattern.level.clamp(0.0, 1.0);
            let note = NoteEvent {
                offset,
                key: key.clamp(0, 127) as u8,
                velocity: (velocity.round() as u8).clamp(1, 127),
            };
            self.sounding.start(note, end_beat, output);
        }
    }
}

/// A number that looks random but depends on nothing except the seed and the step.
pub fn scramble(seed: u32, step: i64) -> u32 {
    let mut mixed = (step as u32).wrapping_add(seed.wrapping_mul(0x9e37_79b9));
    mixed = (mixed ^ (mixed >> 16)).wrapping_mul(0x85eb_ca6b);
    mixed = (mixed ^ (mixed >> 13)).wrapping_mul(0xc2b2_ae35);
    mixed ^ (mixed >> 16)
}

// =====================================
// Clip player
// =====================================

/// A note of a clip.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct ClipNote {
    pub beat: f64,
    pub beats: f64,
    pub key: u8,
    pub velocity: u8,
}

/// A short, looping phrase.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct NoteClip {
    pub beats: f64,
    pub notes: Vec<ClipNote>,
}

impl Default for NoteClip {
    fn default() -> Self {
        Self {
            beats: 4.0,
            notes: Vec::new(),
        }
    }
}

impl NoteClip {
    /// Brings the clip into the limits the player relies on, and sorts its notes.
    pub fn sanitize(&mut self) {
        self.beats = if self.beats.is_finite() {
            self.beats.clamp(0.25, MAX_CLIP_BEATS)
        } else {
            4.0
        };
        let length = self.beats;
        self.notes.retain(|note| {
            note.beat.is_finite()
                && note.beats.is_finite()
                && (0.0..length).contains(&note.beat)
                && note.beats > 0.0
                && note.velocity > 0
        });
        self.notes.truncate(MAX_CLIP_NOTES);
        for note in &mut self.notes {
            note.key = note.key.min(127);
            note.velocity = note.velocity.min(127);
            note.beats = note.beats.min(length);
        }
        self.notes.sort_by(|a, b| a.beat.total_cmp(&b.beat));
    }
}

/// Plays a clip for as long as a key is held, transposed to that key.
#[derive(Clone, Debug, Default)]
pub struct ClipPlayer {
    held: HeldKeys,
    sounding: SoundingNotes,
    steps: StepCounter,
}

impl ClipPlayer {
    pub fn is_active(&self) -> bool {
        self.held.count > 0
    }

    /// Prepares for another clip, which held keys then play.
    pub fn switch(&mut self, output: &mut Vec<NoteEvent>) {
        self.sounding.end_all(0, output);
        self.steps.last = None;
    }

    /// Lets go of everything, for switching the player off.
    pub fn stop(&mut self, output: &mut Vec<NoteEvent>) {
        self.held = HeldKeys::default();
        self.sounding.end_all(0, output);
        self.steps.last = None;
    }

    pub fn process(
        &mut self,
        clip: &NoteClip,
        clock: &BlockClock,
        frames: usize,
        input: &[NoteEvent],
        output: &mut Vec<NoteEvent>,
    ) {
        if self.steps.follow(clock, frames) {
            self.sounding.end_all(0, output);
        }
        let mut from = 0;
        for event in input {
            let offset = event.offset.min(frames).saturating_sub(EARLY).max(from);
            self.run(clip, clock, from, offset, output);
            self.sounding.end_due(clock, 0, offset, output);
            from = offset;
            let first = self.held.count == 0;
            self.held.apply(*event);
            if first {
                self.steps.forgive();
            }
            if self.held.count == 0 {
                self.sounding.end_all(event.offset.min(frames), output);
            }
        }
        self.run(clip, clock, from, frames, output);
        self.sounding.end_due(clock, 0, frames, output);
        sort(output);
    }

    /// Every note of every repeat counts as one step.
    fn run(
        &mut self,
        clip: &NoteClip,
        clock: &BlockClock,
        from: usize,
        to: usize,
        output: &mut Vec<NoteEvent>,
    ) {
        let count = clip.notes.len() as i64;
        if count == 0 || from >= to {
            return;
        }
        let start = |step: i64| {
            let note = &clip.notes[step.rem_euclid(count) as usize];
            step.div_euclid(count) as f64 * clip.beats + note.beat
        };
        // Notes lie unevenly in a clip, so the search starts one repeat early.
        let repeat = (clock.beat_at(from) / clip.beats).floor() as i64;
        let first = repeat * count;
        let first = self.steps.last.map_or(first, |last| first.max(last + 1));
        for step in first.. {
            let offset = clock.offset_of(start(step));
            if offset >= to as i64 {
                break;
            }
            if offset < self.steps.earliest(from) {
                continue;
            }
            self.steps.last = Some(step);
            let Some(held) = self.held.as_slice().last().copied() else {
                continue;
            };
            let offset = offset.max(from as i64) as usize;
            // Notes that end before this one make room for it.
            self.sounding.end_due(clock, 0, offset + 1, output);
            let note = &clip.notes[step.rem_euclid(count) as usize];
            let key = i32::from(note.key) + i32::from(held.key) - CLIP_ROOT;
            let velocity = u16::from(note.velocity) * u16::from(held.velocity) / 127;
            let played = NoteEvent {
                offset,
                key: key.clamp(0, 127) as u8,
                velocity: velocity.clamp(1, 127) as u8,
            };
            self.sounding
                .start(played, start(step) + note.beats, output);
        }
        self.steps.grace = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 120 BPM at 48 kHz.
    const BEATS_PER_SAMPLE: f64 = 2.0 / 48_000.0;

    fn press(offset: usize, key: u8) -> NoteEvent {
        NoteEvent {
            offset,
            key,
            velocity: 100,
        }
    }

    fn release(offset: usize, key: u8) -> NoteEvent {
        NoteEvent {
            offset,
            key,
            velocity: 0,
        }
    }

    fn settings(mode: ArpMode, pattern: &[ArpStep]) -> ArpSettings<'_> {
        ArpSettings {
            mode,
            step_beats: 0.25,
            octaves: 1,
            gate: 0.5,
            swing: 0.0,
            seed: 1,
            pattern,
        }
    }

    /// Runs `process` over the song from `start_beat` in blocks and returns the events with
    /// their sample from the start of the run.
    fn song(
        start_beat: f64,
        frames: usize,
        block: usize,
        input: &[NoteEvent],
        mut process: impl FnMut(&BlockClock, usize, &[NoteEvent], &mut Vec<NoteEvent>),
    ) -> Vec<NoteEvent> {
        let mut events = Vec::new();
        let mut from = 0;
        while from < frames {
            let length = block.min(frames - from);
            let clock = BlockClock {
                beat: start_beat + from as f64 * BEATS_PER_SAMPLE,
                beats_per_sample: BEATS_PER_SAMPLE,
            };
            let input: Vec<NoteEvent> = input
                .iter()
                .filter(|event| (from..from + length).contains(&event.offset))
                .map(|event| NoteEvent {
                    offset: event.offset - from,
                    ..*event
                })
                .collect();
            // Room for a whole song in one block.
            let mut output = Vec::with_capacity(1_024);
            process(&clock, length, &input, &mut output);
            events.extend(output.iter().map(|event| {
                assert!(event.offset < length, "{event:?} in {length}");
                NoteEvent {
                    offset: event.offset + from,
                    ..*event
                }
            }));
            from += length;
        }
        events
    }

    fn arp(settings: &ArpSettings<'_>, frames: usize, block: usize) -> Vec<NoteEvent> {
        let input = [press(0, 64), press(0, 60), press(0, 67)];
        let mut arp = Arpeggiator::default();
        song(
            0.0,
            frames,
            block,
            &input,
            |clock, length, input, output| {
                arp.process(settings, clock, length, input, output);
            },
        )
    }

    fn started(events: &[NoteEvent]) -> Vec<(usize, u8)> {
        events
            .iter()
            .filter(|event| event.velocity > 0)
            .map(|event| (event.offset, event.key))
            .collect()
    }

    #[test]
    fn every_mode_plays_its_order_on_the_grid() {
        // A step of a sixteenth note takes 6000 samples.
        for (mode, keys) in [
            (ArpMode::Up, [60, 64, 67, 60, 64, 67]),
            (ArpMode::Down, [67, 64, 60, 67, 64, 60]),
            (ArpMode::UpDown, [60, 64, 67, 64, 60, 64]),
            (ArpMode::AsPlayed, [64, 60, 67, 64, 60, 67]),
        ] {
            let expected: Vec<(usize, u8)> = keys
                .iter()
                .enumerate()
                .map(|(step, key)| (step * 6_000, *key))
                .collect();
            assert_eq!(
                started(&arp(&settings(mode, &[]), 36_000, 512)),
                expected,
                "{mode:?}"
            );
        }
        assert_eq!(
            started(&arp(&settings(ArpMode::Chord, &[]), 6_000, 512)),
            [(0, 60), (0, 64), (0, 67)]
        );
    }

    #[test]
    fn blocks_do_not_change_the_notes() {
        let pattern = [
            ArpStep::default(),
            ArpStep {
                enabled: false,
                ..ArpStep::default()
            },
            ArpStep {
                transpose: 12,
                ..ArpStep::default()
            },
        ];
        for mode in [ArpMode::Up, ArpMode::Random, ArpMode::Chord] {
            let settings = ArpSettings {
                octaves: 2,
                swing: 0.6,
                step_beats: 1.0 / 6.0,
                ..settings(mode, &pattern)
            };
            let whole = arp(&settings, 200_000, 200_000);
            assert!(started(&whole).len() > 20);
            for block in [1, 61, 256, 4_001] {
                let split = arp(&settings, 200_000, block);
                let differs = split.iter().zip(&whole).position(|(a, b)| a != b);
                assert_eq!(differs, None, "{mode:?}, {block}");
                assert_eq!(split.len(), whole.len(), "{mode:?}, {block}");
            }
        }
    }

    #[test]
    fn every_started_note_ends() {
        let input = [
            press(10, 60),
            press(400, 64),
            release(20_000, 60),
            release(20_000, 64),
        ];
        let settings = settings(ArpMode::Random, &[]);
        let mut arp = Arpeggiator::default();
        let events = song(3.1, 60_000, 333, &input, |clock, length, input, output| {
            arp.process(&settings, clock, length, input, output);
        });
        let starts = started(&events).len();
        assert!(starts > 2);
        assert_eq!(events.len(), 2 * starts);
    }

    #[test]
    fn a_key_that_is_a_sample_late_changes_with_the_step() {
        // The chord changes on the step at sample 6000, but its events come a sample later.
        let input = [press(1, 60), release(6_001, 60), press(6_001, 65)];
        let settings = settings(ArpMode::Up, &[]);
        for block in [128, 12_000] {
            let mut arp = Arpeggiator::default();
            let events = song(
                0.0,
                12_000,
                block,
                &input,
                |clock, length, input, output| {
                    arp.process(&settings, clock, length, input, output);
                },
            );
            assert_eq!(started(&events), [(0, 60), (6_000, 65)], "{block}");
        }
    }

    fn clip() -> NoteClip {
        let note = |beat, beats, key| ClipNote {
            beat,
            beats,
            key,
            velocity: 127,
        };
        let mut clip = NoteClip {
            beats: 1.0,
            notes: vec![note(0.5, 0.25, 63), note(0.0, 0.5, 60), note(7.0, 1.0, 60)],
        };
        clip.sanitize();
        clip
    }

    #[test]
    fn a_clip_loops_transposed_and_stops_with_its_key() {
        let clip = clip();
        assert_eq!(clip.notes.len(), 2);
        let input = [press(0, 65), release(50_000, 65)];
        let run = |block| {
            let mut player = ClipPlayer::default();
            song(
                8.0,
                96_000,
                block,
                &input,
                |clock, length, input, output| {
                    player.process(&clip, clock, length, input, output);
                },
            )
        };
        let events = run(512);
        assert_eq!(
            started(&events),
            [
                (0, 65),
                (12_000, 68),
                (24_000, 65),
                (36_000, 68),
                (48_000, 65)
            ]
        );
        assert_eq!(events.last(), Some(&release(50_000, 65)));
        assert_eq!(run(7), events);
        assert_eq!(run(96_000), events);
    }

    #[test]
    fn a_jump_in_the_song_ends_sounding_notes_and_carries_on() {
        let settings = settings(ArpMode::Up, &[]);
        let mut arp = Arpeggiator::default();
        let mut output = Vec::with_capacity(16);
        let clock = |beat| BlockClock {
            beat,
            beats_per_sample: BEATS_PER_SAMPLE,
        };
        arp.process(&settings, &clock(4.0), 512, &[press(0, 60)], &mut output);
        assert_eq!(output, [press(0, 60)]);
        output.clear();
        arp.process(&settings, &clock(0.0), 512, &[], &mut output);
        assert_eq!(output, [release(0, 60), press(0, 60)]);
    }

    #[test]
    fn the_free_clock_starts_with_the_first_key() {
        let mut clock = FreeClock::default();
        assert_eq!(clock.next(None, false, 0, 0.001, 100).beat, 0.0);
        let first = clock.next(None, true, 30, 0.001, 100);
        assert_eq!(first.offset_of(0.0), 30);
        assert_eq!(clock.next(None, true, 0, 0.001, 100).offset_of(0.0), -70);
        assert_eq!(clock.next(Some(7.5), true, 0, 0.001, 100).beat, 7.5);
        assert_eq!(clock.next(None, true, 0, 0.001, 100).beat, 0.0);
    }
}
