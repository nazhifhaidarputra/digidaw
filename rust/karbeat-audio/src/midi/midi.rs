//! The contract every live MIDI input follows, and the manager that queues what they play.

use std::{sync::Arc, time::Instant};

use karbeat_core::shared::GeneratorId;
use parking_lot::Mutex;

use super::{
    LiveMidiEvent, LiveMidiReceiver, LiveMidiSender, MidiControllers, MidiInputMessage,
    VirtualMidiKeyboard, live_midi_queue,
};
use crate::playback_sync::OutputClock;

/// Which input a message was played on. Notes held on one input are let go by that input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MidiInputSource {
    /// The on-screen keyboard.
    VirtualKeyboard,
    /// A hardware controller, by the number its connection got.
    Controller(u32),
}

/// Where a message is played.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MidiDestination {
    /// The armed MIDI tracks, or the selected one while none is armed.
    #[default]
    Follow,
    /// The track of one generator.
    Generator(GeneratorId),
}

/// Hands what one input plays to the engine. Every input sends through this.
#[derive(Clone)]
pub(super) struct MidiInputPort {
    source: MidiInputSource,
    sender: LiveMidiSender,
    clock: Arc<OutputClock>,
}

impl MidiInputPort {
    /// Queues `message` for the engine, stamped with what is heard now. Never blocks on the
    /// engine.
    pub(super) fn send(&self, destination: MidiDestination, message: MidiInputMessage) {
        let is_sent = self.sender.send(LiveMidiEvent {
            source: self.source,
            destination,
            message,
            heard_frame: self.clock.heard_engine_frame(Instant::now()),
        });
        if !is_sent {
            tracing::warn!("The live MIDI queue is full; a message was dropped");
        }
    }
}

/// Owns the live MIDI inputs and the queue that takes what they play to the engine.
pub struct MidiInputManager {
    sender: LiveMidiSender,
    /// The engine's end of the queue, until an engine takes it.
    receiver: Mutex<Option<LiveMidiReceiver>>,
    clock: Arc<OutputClock>,
    keyboard: VirtualMidiKeyboard,
    controllers: MidiControllers,
}

impl MidiInputManager {
    /// A manager whose messages are timed by what `clock` says is heard.
    pub fn new(clock: Arc<OutputClock>) -> Self {
        let (sender, receiver) = live_midi_queue();
        Self {
            keyboard: VirtualMidiKeyboard::new(MidiInputPort {
                source: MidiInputSource::VirtualKeyboard,
                sender: sender.clone(),
                clock: Arc::clone(&clock),
            }),
            sender,
            receiver: Mutex::new(Some(receiver)),
            clock,
            controllers: MidiControllers::default(),
        }
    }

    /// The engine's end of the queue. There is one, so later calls return `None`.
    pub fn take_receiver(&self) -> Option<LiveMidiReceiver> {
        self.receiver.lock().take()
    }

    /// The on-screen keyboard.
    pub fn keyboard(&self) -> &VirtualMidiKeyboard {
        &self.keyboard
    }

    /// The hardware controllers.
    pub fn controllers(&self) -> &MidiControllers {
        &self.controllers
    }

    /// Connects hardware controllers that were plugged in and drops those that are gone.
    /// Returns whether [`MidiControllers::list`] changed. Blocks on the system's MIDI service.
    pub fn scan_controllers(&self) -> bool {
        self.controllers.scan(|number| MidiInputPort {
            source: MidiInputSource::Controller(number),
            sender: self.sender.clone(),
            clock: Arc::clone(&self.clock),
        })
    }
}
