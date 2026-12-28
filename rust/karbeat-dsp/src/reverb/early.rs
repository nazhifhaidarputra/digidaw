//! The first, separate reflections of a space, before its tail builds up.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_precision_loss,
    reason = "reflection and channel numbers are small"
)]

use std::array::from_fn;

use karbeat_plugin_types::Linear;

pub(super) const REFLECTION_COUNT: usize = 8;

/// Each further channel hears the walls this much later, so left and right differ.
const CHANNEL_STRETCH: f64 = 0.07;

/// Channels beyond this one repeat the timing of the first ones.
const DISTINCT_CHANNELS: usize = 8;

/// One wall the sound comes back from.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Reflection {
    pub delay: f64,
    pub gain: Linear<f64>,

    /// Whether it comes from the neighbouring channel, as from a wall across the room.
    pub crosses: bool,
}

/// The longest delay any channel's reflections have.
pub(super) fn longest_reflection(delays: &[f64; REFLECTION_COUNT]) -> f64 {
    let longest = delays.iter().copied().fold(0.0, f64::max);

    longest * (1.0 + CHANNEL_STRETCH * DISTINCT_CHANNELS as f64)
}

/// The reflections one channel hears. Later ones are quieter, and all together are as loud as
/// the sound itself.
pub(super) fn reflections(
    delays: &[f64; REFLECTION_COUNT],
    channel: usize,
) -> [Reflection; REFLECTION_COUNT] {
    let stretch = 1.0 + CHANNEL_STRETCH * (channel % DISTINCT_CHANNELS) as f64;
    let strength = |index: usize| (delays[0] / delays[index]).sqrt();
    let energy: f64 = (0..REFLECTION_COUNT)
        .map(|index| strength(index) * strength(index))
        .sum();

    from_fn(|index| {
        // Changing signs in pairs keeps the reflections from adding up at low frequencies.
        let sign = if index % 4 < 2 { 1.0 } else { -1.0 };

        Reflection {
            delay: delays[index] * stretch,
            gain: Linear::new(sign * strength(index) / energy.sqrt()),
            crosses: index % 2 == 1,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reflections_get_quieter_and_keep_the_energy() {
        let delays = [3.0, 5.0, 8.0, 12.0, 15.0, 19.0, 24.0, 32.0];

        for channel in [0, 1, 9] {
            let walls = reflections(&delays, channel);
            let energy: f64 = walls.iter().map(|wall| wall.gain.get().powi(2)).sum();

            assert!((energy - 1.0).abs() < 1e-12);
            assert!(
                walls
                    .windows(2)
                    .all(|pair| pair[0].gain.get().abs() > pair[1].gain.get().abs())
            );
            assert!(
                walls
                    .iter()
                    .all(|wall| wall.delay <= longest_reflection(&delays))
            );
        }
    }
}
