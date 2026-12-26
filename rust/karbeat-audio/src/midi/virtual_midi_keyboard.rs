//! The on-screen MIDI keyboard.

use super::{MidiDestination, MidiInputMessage, midi::MidiInputPort};

/// Input of the on-screen keyboard. It can play a generator of its own choice, unlike hardware
/// controllers, which follow the armed or selected track.
pub struct VirtualMidiKeyboard {
    port: MidiInputPort,
}

impl VirtualMidiKeyboard {
    pub(super) fn new(port: MidiInputPort) -> Self {
        Self { port }
    }

    /// Plays `message` on `destination`. Cheap enough for the UI thread.
    pub fn play(&self, destination: MidiDestination, message: MidiInputMessage) {
        self.port.send(destination, message);
    }
}
