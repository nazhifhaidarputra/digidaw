//! The queue that takes live MIDI from its inputs to the engine.
//!
//! Many threads send and the engine alone receives. Sending and receiving never block: a full
//! queue refuses the message, and an empty one says so. The slots are allocated once, up front.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use thingbuf::mpsc::{Receiver, Sender, channel};

use super::{MidiDestination, MidiInputMessage, MidiInputSource};

/// Messages waiting for the engine at most. A block of audio drains them all, and a MIDI cable
/// carries about a thousand a second.
pub(crate) const QUEUE_CAPACITY: usize = 256;

/// A message on its way to the engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveMidiEvent {
    pub source: MidiInputSource,
    pub destination: MidiDestination,
    pub message: MidiInputMessage,
    /// Engine frame that was heard when the message was played, or `None` while no audio plays.
    pub heard_frame: Option<u64>,
}

/// Sends live MIDI to the engine. Clone it for each thread that sends.
#[derive(Clone)]
pub struct LiveMidiSender {
    queue: Sender<Option<LiveMidiEvent>>,
    overflowed: Arc<AtomicBool>,
}

impl LiveMidiSender {
    /// Queues `event`. When the queue is full the event is lost, which may be the end of a
    /// note, so the engine then lets go of everything live. Never blocks.
    pub fn send(&self, event: LiveMidiEvent) -> bool {
        let is_sent = self.queue.try_send(Some(event)).is_ok();
        if !is_sent {
            self.overflowed.store(true, Ordering::Release);
        }
        is_sent
    }
}

/// The engine's end of the queue. There is only one.
pub struct LiveMidiReceiver {
    queue: Receiver<Option<LiveMidiEvent>>,
    overflowed: Arc<AtomicBool>,
}

impl LiveMidiReceiver {
    /// The next message, or `None` when none is waiting. Real-time safe.
    pub fn try_next(&self) -> Option<LiveMidiEvent> {
        self.queue.try_recv().ok().flatten()
    }

    /// Whether messages were lost since the last call. Real-time safe.
    pub fn take_overflow(&self) -> bool {
        self.overflowed.load(Ordering::Acquire) && self.overflowed.swap(false, Ordering::AcqRel)
    }
}

/// A queue with nothing in it.
pub fn live_midi_queue() -> (LiveMidiSender, LiveMidiReceiver) {
    let (sender, receiver) = channel(QUEUE_CAPACITY);
    let overflowed = Arc::new(AtomicBool::new(false));
    (
        LiveMidiSender {
            queue: sender,
            overflowed: Arc::clone(&overflowed),
        },
        LiveMidiReceiver {
            queue: receiver,
            overflowed,
        },
    )
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "queue tests fail immediately when a thread panics"
)]
mod tests {
    use super::*;
    use crate::midi::SevenBit;
    use std::{iter::from_fn, thread::spawn};

    fn event(source: MidiInputSource, key: u8) -> LiveMidiEvent {
        LiveMidiEvent {
            source,
            destination: MidiDestination::Follow,
            message: MidiInputMessage::NoteOff {
                key: SevenBit::new(key),
            },
            heard_frame: None,
        }
    }

    #[test]
    fn both_inputs_reach_the_one_receiver_in_the_order_each_sent() {
        let (sender, receiver) = live_midi_queue();
        let inputs = [
            MidiInputSource::VirtualKeyboard,
            MidiInputSource::Controller(1),
        ];
        let producers = inputs.map(|source| {
            let sender = sender.clone();
            spawn(move || (0..100).for_each(|key| assert!(sender.send(event(source, key)))))
        });
        for producer in producers {
            producer.join().unwrap();
        }
        let received: Vec<_> = from_fn(|| receiver.try_next()).collect();
        for source in inputs {
            let sent: Vec<_> = (0..100).map(|key| event(source, key)).collect();
            let of_source: Vec<_> = received
                .iter()
                .copied()
                .filter(|event| event.source == source)
                .collect();
            assert_eq!(of_source, sent);
        }
        assert!(!receiver.take_overflow());
    }

    #[test]
    fn a_full_queue_refuses_messages_and_reports_it_once() {
        let (sender, receiver) = live_midi_queue();
        let event = event(MidiInputSource::VirtualKeyboard, 1);
        assert_eq!(
            (0..QUEUE_CAPACITY + 10)
                .filter(|_| sender.send(event))
                .count(),
            QUEUE_CAPACITY
        );
        assert!(receiver.take_overflow());
        assert!(!receiver.take_overflow());
        assert_eq!(from_fn(|| receiver.try_next()).count(), QUEUE_CAPACITY);
        assert!(sender.send(event), "there is room again");
    }
}
