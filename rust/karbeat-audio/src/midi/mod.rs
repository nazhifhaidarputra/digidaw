//! Live MIDI input: the on-screen keyboard and hardware controllers.
//!
//! Every input hands its messages to the [`MidiInputManager`], which queues them for the engine.
//! The queue has many producers, the UI thread and one callback thread per controller, and one
//! consumer, the engine on the DSP thread. The engine decides which tracks a message plays and
//! copies it into their takes.

mod message;
#[allow(
    clippy::module_inception,
    reason = "the manager is the module's namesake and is re-exported from here"
)]
mod midi;
mod midi_controller;
mod midi_queue;
mod midi_take;
mod virtual_midi_keyboard;

pub use message::{MidiInputMessage, SevenBit};
pub use midi::{MidiDestination, MidiInputManager, MidiInputSource};
pub use midi_controller::{MidiControllerInfo, MidiControllers};
pub use midi_queue::{LiveMidiEvent, LiveMidiReceiver, LiveMidiSender, live_midi_queue};
pub(crate) use midi_take::MidiTakeRecorder;
pub use midi_take::{MidiTakeProgress, RecordedMidi, RecordedMidiNote};
pub use virtual_midi_keyboard::VirtualMidiKeyboard;
