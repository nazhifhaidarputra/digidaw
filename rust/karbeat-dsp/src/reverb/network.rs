//! The feedback delay network that makes the reverb tail.
//!
//! ```text
//!   input --+--> delay 1 ---> loop filter 1 ---+--> matrix --+--> output
//!           +--> delay 2 ---> loop filter 2 ---+             |
//!           |       ...             ...        |             |
//!           +--> delay 16 --> loop filter 16 --+             |
//!           ^                                                |
//!           +------------------------------------------------+
//! ```
//!
//! A comb filter repeats an echo alone, at a fixed rate, which is heard as a metallic tone.
//! Here the matrix hands every echo to all the lines, each of which makes sixteen new ones, so
//! the echoes soon get too dense to be told apart.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "line numbers stay below the fixed line count, and delays below the prepared length"
)]

use std::{array::from_fn, f64::consts::TAU};

use super::{
    filters::{DecaySettings, LoopFilter},
    next_prime,
};
use crate::delay::ModulatedDelayLine;

/// More lines are smoother and cost more. The matrix needs a power of two.
pub(super) const LINE_COUNT: usize = 16;

/// Sound from the lines, one value per line.
type Lines = [f64; LINE_COUNT];

/// Delay lengths of a network, before its size is applied.
#[derive(Clone, Copy, Debug)]
pub(super) struct LineLengths {
    pub shortest: f64,
    pub longest: f64,

    /// Largest size, and largest distance in samples the modulation moves a delay.
    pub max_size: f64,
    pub max_modulation: f64,
}

/// The parts of each line are kept apart, because they are processed one after the other.
#[derive(Clone, Debug)]
pub(super) struct FeedbackDelayNetwork {
    delays: [ModulatedDelayLine; LINE_COUNT],
    filters: [LoopFilter; LINE_COUNT],
    lengths: Lines,

    /// Where each line is in the turn of the modulation, as a sine and a cosine.
    phases: [(f64, f64); LINE_COUNT],

    /// Current angle of the modulation, from 0.0 to 1.0.
    angle: f64,
}

impl FeedbackDelayNetwork {
    /// Builds the delay lines. Allocates, so never call it while processing audio.
    pub fn new(lengths: LineLengths) -> Self {
        let ratio = lengths.longest / lengths.shortest;
        let line_lengths = from_fn(|index| {
            // Even ratios rather than even steps, so few multiples of the lengths meet.
            let place = index as f64 / (LINE_COUNT - 1) as f64;

            next_prime((lengths.shortest * ratio.powf(place)) as usize) as f64
        });

        Self {
            delays: line_lengths.map(|length| {
                ModulatedDelayLine::new(length * lengths.max_size + lengths.max_modulation)
            }),
            filters: [LoopFilter::default(); LINE_COUNT],
            lengths: line_lengths,
            phases: from_fn(|index| (TAU * index as f64 / LINE_COUNT as f64).sin_cos()),
            angle: 0.0,
        }
    }

    pub fn set_decay(&mut self, size: f64, settings: &DecaySettings, sample_rate: f64) {
        for (filter, length) in self.filters.iter_mut().zip(&self.lengths) {
            filter.set_decay(length * size, settings, sample_rate);
        }
    }

    /// Clears the tail without allocating.
    pub fn reset(&mut self) {
        self.delays.iter_mut().for_each(ModulatedDelayLine::reset);
        self.filters.iter_mut().for_each(LoopFilter::reset);
        self.angle = 0.0;
    }

    /// Moves the modulation on by `turns` of its circle.
    #[inline]
    fn advance_modulation(&mut self, turns: f64) -> (f64, f64) {
        self.angle += turns;
        if self.angle >= 1.0 {
            self.angle -= 1.0;
        }

        (self.angle * TAU).sin_cos()
    }

    /// Sends one sample per line through the network. The delays move by up to `depth` samples
    /// at `turns` circles per sample. Every value returned mixes all the lines in its own way.
    #[inline]
    pub fn process(&mut self, input: &Lines, size: f64, depth: f64, turns: f64) -> Lines {
        let (sine, cosine) = self.advance_modulation(turns);

        // One step after the other for all lines, which computers do faster than all steps line
        // by line.
        let delays: Lines = from_fn(|index| {
            // Every line is at another point of the circle, so the shifts in pitch cancel out
            // and only the blur remains.
            let (line_sine, line_cosine) = self.phases[index];
            let shift = sine * line_cosine + cosine * line_sine;

            self.lengths[index] * size + shift * depth
        });
        let mut mixed: Lines = from_fn(|index| self.delays[index].read(delays[index]));
        for (filter, echo) in self.filters.iter_mut().zip(&mut mixed) {
            *echo = filter.process(*echo);
        }
        hadamard(&mut mixed);

        for ((delay, fresh), echo) in self.delays.iter_mut().zip(input).zip(&mixed) {
            delay.write(fresh + echo);
        }

        mixed
    }
}

/// Mixes every line into all the others and keeps their total energy, so that only the loop
/// filters make the sound fade.
///
/// This is the Hadamard matrix, whose entries are all +1 or -1, in its fast form: sums and
/// differences of pairs that are 1, 2, 4, and then 8 lines apart.
#[inline]
fn hadamard(lines: &mut Lines) {
    let mut distance = 1;
    while distance < LINE_COUNT {
        for block in lines.chunks_exact_mut(distance * 2) {
            let (first, second) = block.split_at_mut(distance);
            for (a, b) in first.iter_mut().zip(second) {
                (*a, *b) = (*a + *b, *a - *b);
            }
        }
        distance *= 2;
    }

    let scale = (LINE_COUNT as f64).sqrt().recip();
    lines.iter_mut().for_each(|line| *line *= scale);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_matrix_keeps_the_energy_and_reaches_every_line() {
        for index in 0..LINE_COUNT {
            let mut lines = [0.0; LINE_COUNT];
            lines[index] = 1.0;

            hadamard(&mut lines);

            assert!(lines.iter().all(|line| (line.abs() - 0.25).abs() < 1e-12));
        }

        let mut lines: Lines = from_fn(|index| index as f64 - 3.0);
        let before: f64 = lines.iter().map(|line| line * line).sum();
        hadamard(&mut lines);
        let after: f64 = lines.iter().map(|line| line * line).sum();
        assert!((before - after).abs() < 1e-9);
    }

    #[test]
    fn delay_lengths_are_different_primes_within_the_range() {
        let network = FeedbackDelayNetwork::new(LineLengths {
            shortest: 480.0,
            longest: 1_920.0,
            max_size: 1.5,
            max_modulation: 48.0,
        });
        let lengths = network.lengths;

        assert!(lengths.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(lengths[0] >= 480.0 && lengths[LINE_COUNT - 1] < 1_960.0);
    }
}
