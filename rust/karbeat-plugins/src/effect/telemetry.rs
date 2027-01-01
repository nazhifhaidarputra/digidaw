//! Numbers that an effect shows on its screen while it plays.

use std::{array::from_fn, sync::Arc};

use karbeat_dsp::compressor::GainMeter;
use karbeat_plugin_api::{prelude::Db, types::SharedBuffer};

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

const UPDATES_PER_SECOND: f32 = 50.0;

/// [`Telemetry`] that is updated about as often as a screen can show it.
#[derive(Clone, Debug, Default)]
pub struct TimedTelemetry {
    telemetry: Telemetry,

    /// Frames until the next update.
    remaining: usize,
}

impl TimedTelemetry {
    pub fn new(length: usize) -> Self {
        Self {
            telemetry: Telemetry::new(length),
            remaining: 0,
        }
    }

    /// Publishes what `write` puts into the buffer when an update is due.
    pub fn advance(&mut self, frames: usize, sample_rate: f32, write: impl FnOnce(&mut [f32])) {
        self.remaining = self.remaining.saturating_sub(frames);
        if self.remaining > 0 {
            return;
        }
        self.remaining = frames_between_updates(sample_rate);
        self.show(write);
    }

    /// Publishes without waiting for the next update.
    pub fn show(&mut self, write: impl FnOnce(&mut [f32])) {
        // A missed update is not worth waiting for: the next one is 20 ms away.
        self.telemetry.publish(write);
    }

    pub fn latest(&self) -> Option<SharedBuffer> {
        self.telemetry.latest()
    }
}

#[allow(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a fiftieth of a sample rate fits every integer type"
)]
fn frames_between_updates(sample_rate: f32) -> usize {
    (sample_rate / UPDATES_PER_SECOND) as usize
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

// =====================================
// Gain meters
// =====================================

/// Name the UI asks for the meters by.
pub const METERS: &str = "meters";

/// Level that silence reads as on a meter.
pub const METER_FLOOR: Db<f32> = Db::new(-100.0);

/// Shows the input level and the gain reduction of up to `BANDS` bands: two numbers per band,
/// in decibels.
#[derive(Clone, Debug)]
pub struct GainMeters<const BANDS: usize> {
    telemetry: TimedTelemetry,
}

impl<const BANDS: usize> Default for GainMeters<BANDS> {
    fn default() -> Self {
        let mut meters = Self {
            telemetry: TimedTelemetry::new(BANDS * 2),
        };
        meters.clear();
        meters
    }
}

impl<const BANDS: usize> GainMeters<BANDS> {
    /// Publishes the meters when an update is due. `read` returns the meter of a band and
    /// starts it over.
    pub fn advance(
        &mut self,
        frames: usize,
        sample_rate: f32,
        read: impl FnMut(usize) -> GainMeter,
    ) {
        self.telemetry
            .advance(frames, sample_rate, |numbers| write_meters(numbers, read));
    }

    /// Shows silence.
    pub fn clear(&mut self) {
        self.telemetry
            .show(|numbers| write_meters(numbers, |_| GainMeter::default()));
    }

    pub fn latest(&self) -> Option<SharedBuffer> {
        self.telemetry.latest()
    }
}

fn write_meters(numbers: &mut [f32], mut read: impl FnMut(usize) -> GainMeter) {
    for (band, numbers) in numbers.chunks_exact_mut(2).enumerate() {
        let meter = read(band);
        numbers.copy_from_slice(&[meter.level.to_db(METER_FLOOR).get(), meter.reduction.get()]);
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
