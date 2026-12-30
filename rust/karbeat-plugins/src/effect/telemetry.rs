//! Numbers that an effect shows on its screen while it plays.

use std::{array::from_fn, sync::Arc};

use karbeat_plugin_api::types::SharedBuffer;

/// The engine, its channel to the UI, and the screen each hold on to a few of the latest
/// buffers. With this many, one is normally free to write to.
const BUFFER_COUNT: usize = 8;

/// Hands numbers to the UI without allocating on the audio thread.
///
/// It writes to a buffer that nobody reads any more, so a reader never sees one change.
#[derive(Debug)]
pub struct Telemetry {
    buffers: [Arc<[f32]>; BUFFER_COUNT],
    latest: usize,
}

impl Telemetry {
    /// Reserves buffers of `length` numbers, all 0.
    pub fn new(length: usize) -> Self {
        Self {
            buffers: from_fn(|_| vec![0.0; length].into()),
            latest: 0,
        }
    }

    /// Publishes what `write` puts into the buffer, which still holds older numbers. Returns
    /// false, and publishes nothing, while every buffer is being read.
    pub fn publish(&mut self, write: impl FnOnce(&mut [f32])) -> bool {
        let latest = self.latest;
        let free = self
            .buffers
            .iter_mut()
            .enumerate()
            .filter(|(index, _)| *index != latest)
            .find_map(|(index, buffer)| Arc::get_mut(buffer).map(|numbers| (index, numbers)));

        let Some((index, numbers)) = free else {
            return false;
        };
        write(numbers);
        self.latest = index;
        true
    }

    pub fn latest(&self) -> Option<SharedBuffer> {
        self.buffers
            .get(self.latest)
            .map(|buffer| SharedBuffer::Float32(Arc::clone(buffer)))
    }
}

/// A copy gets its own buffers. If it shared them, neither could write.
impl Clone for Telemetry {
    fn clone(&self) -> Self {
        let mut copy = Self::new(self.buffers.first().map_or(0, |buffer| buffer.len()));

        if let Some(latest) = self.buffers.get(self.latest) {
            copy.publish(|numbers| numbers.copy_from_slice(latest));
        }
        copy
    }
}

impl Default for Telemetry {
    fn default() -> Self {
        Self::new(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(buffer: Option<SharedBuffer>) -> Arc<[f32]> {
        match buffer {
            Some(SharedBuffer::Float32(numbers)) => numbers,
            _ => Arc::new([]),
        }
    }

    #[test]
    fn a_buffer_never_changes_while_it_is_read() {
        let mut telemetry = Telemetry::new(1);
        let mut held = Vec::new();

        for value in [1.0, 2.0, 3.0] {
            assert!(telemetry.publish(|numbers| numbers.fill(value)));
            held.push(numbers(telemetry.latest()));
        }

        let read: Vec<f32> = held.iter().map(|numbers| numbers[0]).collect();
        assert_eq!(read, [1.0, 2.0, 3.0]);
    }

    #[test]
    fn publishing_waits_for_a_free_buffer() {
        let mut telemetry = Telemetry::new(1);
        let mut held = vec![numbers(telemetry.latest())];
        while telemetry.publish(|_| ()) {
            held.push(numbers(telemetry.latest()));
        }
        assert_eq!(held.len(), BUFFER_COUNT);

        held.remove(0);
        assert!(telemetry.publish(|numbers| numbers.fill(5.0)));
        assert_eq!(numbers(telemetry.latest())[0], 5.0);
    }

    #[test]
    fn a_copy_publishes_on_its_own() {
        let mut original = Telemetry::new(1);
        original.publish(|numbers| numbers.fill(1.0));
        let mut copy = original.clone();
        assert_eq!(numbers(copy.latest())[0], 1.0);

        assert!(copy.publish(|numbers| numbers.fill(2.0)));
        assert_eq!(numbers(original.latest())[0], 1.0);
    }
}
