//! Measures the rate a device really runs at.
//!
//! PipeWire's JACK server says 48000 Hz until a client runs, tells it about another rate once,
//! and says nothing when it returns to the first one. An input and an output can even run at
//! different rates for a moment, so each callback measures its own.

use std::time::{Duration, Instant};

/// Finds the standard rate that the callbacks of one device run at. Real-time safe.
#[derive(Default)]
pub(crate) struct RateProbe {
    /// When the current segment began, and the frames since.
    segment: Option<(Instant, usize)>,
    /// Rate of the latest segments, and how many of them agree on it.
    candidate: Option<u32>,
    agreeing: u32,
}

impl RateProbe {
    /// Long enough for the jitter of callbacks not to matter.
    const SEGMENT: Duration = Duration::from_millis(100);
    /// A dropout spoils one segment, and is not to be taken for a slower device.
    const SEGMENTS: u32 = 4;
    /// Furthest a segment may be from a standard rate. The closest ones are 8 % apart.
    const TOLERANCE: f64 = 0.02;
    const STANDARD_RATES: [u32; 11] = [
        8_000, 16_000, 22_050, 32_000, 44_100, 48_000, 88_200, 96_000, 176_400, 192_000, 384_000,
    ];

    /// Takes a callback of `frames`, the first of which is played or was captured at `at`.
    /// Returns the rate while the latest segments agree on it.
    pub fn record(&mut self, frames: usize, at: Instant) -> Option<u32> {
        let Some((start, before)) = self.segment else {
            self.segment = Some((at, frames));
            return None;
        };
        let elapsed = at.saturating_duration_since(start);
        if elapsed < Self::SEGMENT {
            self.segment = Some((start, before + frames));
            return None;
        }
        self.segment = Some((at, frames));

        let measured = before as f64 / elapsed.as_secs_f64();
        let rate = Self::STANDARD_RATES
            .into_iter()
            .find(|rate| (measured / f64::from(*rate) - 1.0).abs() < Self::TOLERANCE);
        if rate == self.candidate {
            self.agreeing += 1;
        } else {
            self.candidate = rate;
            self.agreeing = 1;
        }

        rate.filter(|_| self.agreeing >= Self::SEGMENTS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs callbacks of 1024 frames for a second, and returns every rate it settled on.
    fn settled(probe: &mut RateProbe, now: &mut Instant, rate: u32) -> Vec<u32> {
        let mut rates = Vec::new();
        for callback in 0..rate / 1_024 {
            // Callbacks are up to a millisecond late.
            let late = Duration::from_micros(u64::from(callback * 379 % 1_000));
            rates.extend(probe.record(1_024, *now + late));
            *now += Duration::from_secs_f64(1_024.0 / f64::from(rate));
        }
        rates.dedup();
        rates
    }

    #[test]
    fn every_change_of_rate_is_noticed() {
        let (mut probe, mut now) = (RateProbe::default(), Instant::now());

        for rate in [44_100, 48_000, 44_100, 96_000] {
            let rates = settled(&mut probe, &mut now, rate);

            assert_eq!(rates.last(), Some(&rate));
        }
    }

    #[test]
    fn dropouts_are_not_taken_for_a_slower_device() {
        let (mut probe, mut now) = (RateProbe::default(), Instant::now());

        for _ in 0..10 {
            assert_eq!(settled(&mut probe, &mut now, 48_000), [48_000]);
            now += Duration::from_millis(9);
        }
    }
}
