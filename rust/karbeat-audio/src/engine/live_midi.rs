//! Plays live MIDI: decides which tracks a message goes to, and copies it into their takes.
//!
//! Live input plays every armed MIDI track, or the selected one while none is armed. What is
//! held remembers its track, so letting go of a key or pedal reaches the track it was pressed
//! on even when another one was armed or selected in between.

use karbeat_core::{
    core::project::track::controller_lane::ControllerTarget,
    shared::{GeneratorId, TrackId},
};
use karbeat_plugin_api::types::{MidiEvent, MidiMessage};
use smallvec::SmallVec;

use super::{controllers::controller_message, engine::AudioEngine, record::MAX_RECORD_TAKES};
use crate::midi::{
    LiveMidiEvent, LiveMidiReceiver, MidiDestination, MidiInputMessage, MidiInputSource, SevenBit,
};

/// Keys and controllers held at most, over all inputs and tracks.
const MAX_HELD: usize = 512;
/// Messages played per block at most, so a flood cannot hold the block up.
const MAX_BLOCK_EVENTS: usize = 256;

type Tracks = SmallVec<[TrackId; MAX_RECORD_TAKES]>;

/// A key held on `source` that sounds on `track`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HeldKey {
    source: MidiInputSource,
    track: TrackId,
    key: u8,
}

/// A controller `source` moved away from its neutral value on `track`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HeldController {
    source: MidiInputSource,
    track: TrackId,
    target: ControllerTarget,
}

/// The engine's side of live MIDI. Nothing here allocates while it plays.
#[derive(Default)]
pub(super) struct LiveMidi {
    receiver: Option<LiveMidiReceiver>,
    selected_track: Option<TrackId>,
    keys: Vec<HeldKey>,
    controllers: Vec<HeldController>,
}

impl LiveMidi {
    /// Selects the track played while no MIDI track is armed.
    pub fn select_track(&mut self, track_id: Option<TrackId>) {
        self.selected_track = track_id;
    }

    /// Whether a pedal is held down on `track`.
    fn holds_pedal(&self, track: TrackId) -> bool {
        self.controllers
            .iter()
            .any(|held| held.track == track && held.target.holds_notes())
    }

    /// Removes one held key that `is_released` picks.
    fn take_key(&mut self, is_released: impl Fn(&HeldKey) -> bool) -> Option<HeldKey> {
        let index = self.keys.iter().position(is_released)?;
        Some(self.keys.swap_remove(index))
    }

    /// Removes one held controller that `is_released` picks.
    fn take_controller(
        &mut self,
        is_released: impl Fn(&HeldController) -> bool,
    ) -> Option<HeldController> {
        let index = self.controllers.iter().position(is_released)?;
        Some(self.controllers.swap_remove(index))
    }
}

impl AudioEngine {
    /// Installs the engine's end of the live MIDI queue. Allocates; call from setup.
    pub fn attach_midi(&mut self, receiver: LiveMidiReceiver) {
        self.live_midi.receiver = Some(receiver);
        self.live_midi.keys.reserve(MAX_HELD);
        self.live_midi.controllers.reserve(MAX_HELD);
    }

    /// Plays the live MIDI that arrived since the last block, at the start of this one.
    /// Real-time safe.
    pub(super) fn play_live_midi(&mut self) {
        let Some(receiver) = &self.live_midi.receiver else {
            return;
        };
        if receiver.take_overflow() {
            // The lost messages may have let go of anything.
            self.release_live(None, self.transport.render_frame);
        }
        for _ in 0..MAX_BLOCK_EVENTS {
            let next = self.live_midi.receiver.as_ref();
            let Some(event) = next.and_then(LiveMidiReceiver::try_next) else {
                break;
            };
            self.play_live_event(event);
        }
    }

    fn play_live_event(&mut self, event: LiveMidiEvent) {
        let source = event.source;
        let frame = event.heard_frame.unwrap_or(self.transport.render_frame);
        match event.message {
            MidiInputMessage::NoteOn { key, .. } => {
                for track in self.live_tracks(event.destination) {
                    let held = HeldKey {
                        source,
                        track,
                        key: key.get(),
                    };
                    if !self.live_midi.keys.contains(&held) {
                        // A key that could not be let go again is not played.
                        if self.live_midi.keys.len() >= MAX_HELD {
                            continue;
                        }
                        self.live_midi.keys.push(held);
                    }
                    self.play_live_message(track, frame, event.message);
                }
            }
            MidiInputMessage::NoteOff { key } => {
                self.release_live_keys(frame, |held| {
                    held.source == source && held.key == key.get()
                });
            }
            MidiInputMessage::Controller { target, value } => {
                let tracks = self.live_tracks(event.destination);
                // Tracks it no longer plays would keep the pedal down or the pitch bent.
                self.release_live_controllers(frame, |held| {
                    held.source == source && held.target == target && !tracks.contains(&held.track)
                });
                let is_neutral = value == target.message(target.neutral());
                for track in tracks {
                    let held = HeldController {
                        source,
                        track,
                        target,
                    };
                    if is_neutral {
                        self.live_midi.take_controller(|other| *other == held);
                    } else if !self.live_midi.controllers.contains(&held) {
                        if self.live_midi.controllers.len() >= MAX_HELD {
                            continue;
                        }
                        self.live_midi.controllers.push(held);
                    }
                    self.play_live_message(track, frame, event.message);
                }
            }
            MidiInputMessage::ReleaseAll => self.release_live(Some(source), frame),
        }
    }

    /// Tracks a message for `destination` plays.
    fn live_tracks(&self, destination: MidiDestination) -> Tracks {
        match destination {
            MidiDestination::Follow => {
                let mut tracks: Tracks = self.record.midi_tracks().collect();
                if tracks.is_empty() {
                    tracks.extend(self.live_midi.selected_track);
                }
                tracks
            }
            MidiDestination::Generator(id) => self
                .plugin_state
                .get_generator(id)
                .map(|generator| generator.track_id)
                .into_iter()
                .collect(),
        }
    }

    /// Lets go of everything `source` holds, or every input when it is `None`.
    fn release_live(&mut self, source: Option<MidiInputSource>, frame: u64) {
        let is_released = |held: MidiInputSource| source.is_none_or(|source| source == held);
        self.release_live_keys(frame, |held| is_released(held.source));
        self.release_live_controllers(frame, |held| is_released(held.source));
    }

    fn release_live_keys(&mut self, frame: u64, is_released: impl Fn(&HeldKey) -> bool) {
        while let Some(released) = self.live_midi.take_key(&is_released) {
            // Another input may still hold the same key.
            let still_held = self
                .live_midi
                .keys
                .iter()
                .any(|held| held.track == released.track && held.key == released.key);
            if !still_held {
                let key = SevenBit::new(released.key);
                self.play_live_message(released.track, frame, MidiInputMessage::NoteOff { key });
            }
        }
    }

    fn release_live_controllers(
        &mut self,
        frame: u64,
        is_released: impl Fn(&HeldController) -> bool,
    ) {
        while let Some(HeldController { track, target, .. }) =
            self.live_midi.take_controller(&is_released)
        {
            let value = target.message(target.neutral());
            self.play_live_message(track, frame, MidiInputMessage::Controller { target, value });
        }
    }

    /// Plays `message` on the generator of `track` and records it in the track's take.
    fn play_live_message(&mut self, track: TrackId, frame: u64, message: MidiInputMessage) {
        self.record.push_midi(track, frame, message);
        let Some(generator_id) = self.generator_of(track) else {
            return;
        };
        let data = match message {
            MidiInputMessage::NoteOn { key, velocity } => MidiMessage::NoteOn {
                note_id: None,
                channel: 0,
                key: key.get(),
                velocity: velocity.get(),
            },
            MidiInputMessage::NoteOff { key } => MidiMessage::NoteOff {
                note_id: None,
                channel: 0,
                key: key.get(),
            },
            MidiInputMessage::Controller { target, value } => controller_message(target, value),
            MidiInputMessage::ReleaseAll => return,
        };
        let event = MidiEvent {
            sample_offset: 0,
            data,
        };
        self.voices
            .queue_generator_event(&self.plugin_state, generator_id, event);
        let is_pedal_down = self.live_midi.holds_pedal(track);
        if let Some(voice) = self
            .voices
            .active_generators
            .iter_mut()
            .find(|voice| voice.id == generator_id)
        {
            voice.controllers.set_live_pedal(is_pedal_down);
        }
    }

    fn generator_of(&self, track: TrackId) -> Option<GeneratorId> {
        self.plugin_state
            .generators
            .iter()
            .find(|(_, generator)| generator.track_id == track)
            .map(|(_, generator)| generator.id)
    }
}
