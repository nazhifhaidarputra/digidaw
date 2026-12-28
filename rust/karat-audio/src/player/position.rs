//! Which part of the source is heard.

use std::collections::VecDeque;

use rtrb::Consumer;

/// From this rendered frame on, the source plays from here, until the next anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Anchor {
    /// Seek that the audio belongs to.
    pub seek: u64,
    pub rendered: u64,
    pub source: u64,
    /// Whether it moves on from there; otherwise it is paused, starved, or over.
    pub moving: bool,
    pub finished: bool,
}

impl Anchor {
    pub fn source_at(&self, rendered: u64) -> u64 {
        if self.moving {
            self.source + rendered.saturating_sub(self.rendered)
        } else {
            self.source
        }
    }
}

/// Follows the anchors that the audio thread leaves, as they are heard.
pub(super) struct PositionTracker {
    incoming: Consumer<Anchor>,
    /// Anchors not replaced by a later one yet, oldest first. The first may be heard already.
    anchors: VecDeque<Anchor>,
    /// Latest seek, and where it leads.
    seek: u64,
    target: u64,
}

impl PositionTracker {
    pub fn new(incoming: Consumer<Anchor>) -> Self {
        Self {
            incoming,
            anchors: VecDeque::new(),
            seek: 0,
            target: 0,
        }
    }

    /// Notes a seek and returns its number.
    pub fn seek_to(&mut self, frame: u64) -> u64 {
        self.seek += 1;
        self.target = frame;
        self.seek
    }

    /// The source frame heard when the output has got to rendered frame `heard`.
    pub fn at(&mut self, heard: Option<u64>) -> u64 {
        match self.current(heard) {
            Some(anchor) => anchor.source_at(heard.unwrap_or(anchor.rendered)),
            // The audio of a seek is on its way. Until it is heard, show where it leads.
            None => self.target,
        }
    }

    pub fn finished(&mut self, heard: Option<u64>) -> bool {
        self.current(heard).is_some_and(|anchor| anchor.finished)
    }

    fn current(&mut self, heard: Option<u64>) -> Option<Anchor> {
        while let Ok(anchor) = self.incoming.pop() {
            self.anchors.push_back(anchor);
        }
        let heard = heard.unwrap_or(0);
        while self
            .anchors
            .get(1)
            .is_some_and(|next| next.rendered <= heard)
        {
            self.anchors.pop_front();
        }

        self.anchors
            .front()
            .filter(|anchor| anchor.rendered <= heard && anchor.seek == self.seek)
            .copied()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "the ring has room for every anchor")]
mod tests {
    use super::*;
    use rtrb::RingBuffer;

    #[test]
    fn the_position_follows_what_is_heard_across_jumps_and_seeks() {
        let (mut producer, consumer) = RingBuffer::new(8);
        let mut tracker = PositionTracker::new(consumer);
        let anchor = |seek, rendered, source, moving| Anchor {
            seek,
            rendered,
            source,
            moving,
            finished: false,
        };
        assert_eq!(tracker.at(Some(0)), 0);

        producer.push(anchor(0, 100, 0, true)).unwrap();
        producer.push(anchor(0, 600, 50, true)).unwrap();
        assert_eq!(tracker.at(Some(50)), 0, "not heard yet");
        assert_eq!(tracker.at(Some(400)), 300);
        assert_eq!(tracker.at(Some(610)), 60, "after the jump of a loop");

        let seek = tracker.seek_to(9_000);
        assert_eq!(tracker.at(Some(620)), 9_000, "its audio is on the way");
        producer.push(anchor(seek, 700, 9_000, true)).unwrap();
        assert_eq!(tracker.at(Some(650)), 9_000);
        assert_eq!(tracker.at(Some(710)), 9_010);

        producer.push(anchor(seek, 800, 9_100, false)).unwrap();
        assert_eq!(tracker.at(Some(5_000)), 9_100, "paused");
    }
}
