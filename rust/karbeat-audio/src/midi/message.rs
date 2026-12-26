//! What every live MIDI input can say.

use karbeat_core::core::project::track::controller_lane::{ControllerNumber, ControllerTarget};

/// A MIDI data value, 0 to 127.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SevenBit(u8);

impl SevenBit {
    /// `value`, limited to 127.
    pub fn new(value: u8) -> Self {
        Self(value.min(127))
    }

    /// The value.
    pub fn get(self) -> u8 {
        self.0
    }
}

/// One thing played on a live MIDI input.
///
/// Channels are merged: every message plays on the channel patterns play on, so a recorded take
/// sounds as it was played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MidiInputMessage {
    /// A key was struck.
    NoteOn { key: SevenBit, velocity: SevenBit },
    /// A key was let go.
    NoteOff { key: SevenBit },
    /// A controller moved to a [message value](ControllerTarget::message) of its target.
    Controller {
        target: ControllerTarget,
        value: i16,
    },
    /// Everything the input holds is let go: it was disconnected, or asked for silence.
    ReleaseAll,
}

impl MidiInputMessage {
    /// Reads one complete MIDI message. Returns `None` for messages live input does not play,
    /// such as aftertouch, program changes, clock, and system exclusive data.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let (&status, data) = bytes.split_first()?;
        let first = SevenBit::new(*data.first()?);
        let second = SevenBit::new(*data.get(1)?);
        match status & 0xF0 {
            // A note-on without velocity is a note-off.
            0x90 if second.get() > 0 => Some(Self::NoteOn {
                key: first,
                velocity: second,
            }),
            0x80 | 0x90 => Some(Self::NoteOff { key: first }),
            0xB0 => match ControllerNumber::try_from(first.get()) {
                Ok(number) => Some(Self::Controller {
                    target: ControllerTarget::Control(number),
                    value: i16::from(second.get()),
                }),
                // All sound off and all notes off, among the channel mode messages.
                Err(_) => matches!(first.get(), 120 | 123).then_some(Self::ReleaseAll),
            },
            0xE0 => {
                let bend = (i16::from(second.get()) << 7) | i16::from(first.get());
                Some(Self::Controller {
                    target: ControllerTarget::PitchBend,
                    value: bend.saturating_sub(8_192),
                })
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn control(number: u8, value: i16) -> Option<MidiInputMessage> {
        ControllerNumber::try_from(number)
            .ok()
            .map(|number| MidiInputMessage::Controller {
                target: ControllerTarget::Control(number),
                value,
            })
    }

    #[test]
    fn reads_the_messages_a_controller_sends() {
        let key = SevenBit::new(60);
        let note_on = MidiInputMessage::NoteOn {
            key,
            velocity: SevenBit::new(100),
        };
        assert_eq!(MidiInputMessage::parse(&[0x90, 60, 100]), Some(note_on));
        assert_eq!(MidiInputMessage::parse(&[0x9F, 60, 100]), Some(note_on));
        let note_off = Some(MidiInputMessage::NoteOff { key });
        assert_eq!(MidiInputMessage::parse(&[0x90, 60, 0]), note_off);
        assert_eq!(MidiInputMessage::parse(&[0x83, 60, 64]), note_off);
        assert_eq!(MidiInputMessage::parse(&[0xB0, 64, 127]), control(64, 127));
        assert_eq!(
            MidiInputMessage::parse(&[0xB0, 123, 0]),
            Some(MidiInputMessage::ReleaseAll)
        );
    }

    #[test]
    fn pitch_bend_covers_its_whole_range() {
        let bend = |bytes| match MidiInputMessage::parse(bytes) {
            Some(MidiInputMessage::Controller {
                target: ControllerTarget::PitchBend,
                value,
            }) => Some(value),
            _ => None,
        };
        assert_eq!(bend(&[0xE0, 0, 0]), Some(-8_192));
        assert_eq!(bend(&[0xE0, 0, 64]), Some(0));
        assert_eq!(bend(&[0xE0, 127, 127]), Some(8_191));
    }

    #[test]
    fn skips_what_live_input_does_not_play() {
        for bytes in [
            &[][..],
            &[0x90, 60],
            &[0xF8],
            &[0xF0, 1, 2, 0xF7],
            &[0xD0, 90],
            &[0xA0, 60, 90],
            &[0xB0, 121, 0],
        ] {
            assert_eq!(MidiInputMessage::parse(bytes), None, "{bytes:?}");
        }
    }
}
