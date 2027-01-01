//! LFOs for modulation matrices: a drawn shape, random steps, chaotic orbits, or a path on a
//! plane. Every mode is reproducible, so an export moves exactly as playback did.
//!
//! [`crate::lfo::Lfo`] is the simple LFO with a fixed waveform.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "table indices come from phases between 0.0 and 1.0, and cycle counts only seed noise"
)]

use karbeat_macros::EnumParam;
use serde::{Deserialize, Serialize};

use crate::{envelope::AdvancedEnvelopeSettings, interpolation::lerp, noise::NoiseGenerator};

/// Points a shape or path holds at most.
pub const MAX_LFO_POINTS: usize = 64;

/// Samples a shape is stored as.
const TABLE_SIZE: usize = 512;

/// Longest step the chaotic orbits are computed with. Longer ones fly apart.
const MAX_CHAOS_STEP: f32 = 0.01;

/// Most steps per update, which bounds the cost at any rate.
const MAX_CHAOS_STEPS: usize = 32;

/// What drives an LFO.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum LfoMode {
    /// The drawn shape.
    #[default]
    Shape,
    /// A new random value each cycle, held until the next.
    SampleAndHold,
    /// The Lorenz attractor: circles two centres and jumps between them.
    Lorenz,
    /// The Rössler attractor: circles one centre with sudden bursts.
    Rossler,
    /// A drawn path on a plane, travelled once per cycle.
    Path,
}

/// One point of a drawn shape or path.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct LfoPoint {
    /// From 0.0 (start of the cycle, or left) to 1.0.
    pub x: f32,
    /// From -1.0 to 1.0 in a shape, and from 0.0 to 1.0 in a path.
    pub y: f32,
    /// Bend of the line to the next point, from -1.0 to 1.0.
    pub tension: f32,
}

/// A drawn shape, stored so that reading it costs the same for any number of points.
#[derive(Clone, Debug)]
pub struct LfoShape {
    values: Vec<f32>,
}

impl LfoShape {
    /// Allocates; call it off the audio thread. Points are sorted by `x`. Before the first and
    /// after the last point the shape is flat.
    pub fn new(points: &[LfoPoint]) -> Self {
        let mut points: Vec<LfoPoint> = points
            .iter()
            .filter(|point| point.x.is_finite() && point.y.is_finite() && point.tension.is_finite())
            .take(MAX_LFO_POINTS)
            .copied()
            .collect();
        points.sort_by(|a, b| a.x.total_cmp(&b.x));
        let mut shape = Self {
            values: vec![0.0; TABLE_SIZE + 1],
        };
        shape.redraw(&points);
        shape
    }

    /// Draws other points, which must already be sorted by `x`. Does not allocate.
    pub fn redraw(&mut self, points: &[LfoPoint]) {
        for (index, value) in self.values.iter_mut().enumerate() {
            *value = curve(points, index as f32 / TABLE_SIZE as f32).clamp(-1.0, 1.0);
        }
    }

    /// A triangle that starts at its lowest point.
    pub fn triangle() -> Self {
        let point = |x, y| LfoPoint { x, y, tension: 0.0 };
        Self::new(&[point(0.0, -1.0), point(0.5, 1.0), point(1.0, -1.0)])
    }

    #[inline]
    pub fn at(&self, phase: f32) -> f32 {
        let place = phase.clamp(0.0, 1.0) * TABLE_SIZE as f32;
        let index = (place as usize).min(TABLE_SIZE - 1);
        lerp(
            place - index as f32,
            self.values[index],
            self.values[index + 1],
        )
    }
}

fn curve(points: &[LfoPoint], x: f32) -> f32 {
    let next = points.partition_point(|point| point.x <= x);
    let (Some(to), Some(from)) = (
        points.get(next).or(points.last()),
        points.get(next.saturating_sub(1)),
    ) else {
        return 0.0;
    };
    let width = to.x - from.x;
    if x <= from.x || width <= 0.0 {
        return from.y;
    }
    let progress = ((x - from.x) / width).min(1.0);
    let bent = AdvancedEnvelopeSettings::apply_tension(progress, from.tension.clamp(-1.0, 1.0));
    from.y + (to.y - from.y) * bent
}

/// A drawn path on a plane, travelled at an even speed and closed back to its start.
#[derive(Clone, Debug)]
pub struct LfoPath {
    values: Vec<[f32; 2]>,
}

impl LfoPath {
    /// Allocates; call it off the audio thread. The points keep their order.
    pub fn new(points: &[LfoPoint]) -> Self {
        let corners: Vec<[f32; 2]> = points
            .iter()
            .filter(|point| point.x.is_finite() && point.y.is_finite())
            .take(MAX_LFO_POINTS)
            .map(|point| [point.x, point.y].map(|value| 2.0 * value.clamp(0.0, 1.0) - 1.0))
            .collect();
        let Some(start) = corners.first() else {
            return Self {
                values: vec![[0.0; 2]; TABLE_SIZE + 1],
            };
        };

        let ends = corners.iter().skip(1).chain([start]);
        let sides: Vec<_> = corners
            .iter()
            .zip(ends)
            .map(|(from, to)| (*from, *to, (to[0] - from[0]).hypot(to[1] - from[1])))
            .collect();
        let total: f32 = sides.iter().map(|(.., length)| length).sum();
        let values = (0..=TABLE_SIZE)
            .map(|index| {
                let mut left = total * index as f32 / TABLE_SIZE as f32;
                for (from, to, length) in &sides {
                    if left <= *length && *length > 0.0 {
                        let share = left / length;
                        return [lerp(share, from[0], to[0]), lerp(share, from[1], to[1])];
                    }
                    left -= length;
                }
                *start
            })
            .collect();
        Self { values }
    }

    #[inline]
    fn at(&self, phase: f32) -> [f32; 2] {
        let place = phase.clamp(0.0, 1.0) * TABLE_SIZE as f32;
        let index = (place as usize).min(TABLE_SIZE - 1);
        let share = place - index as f32;
        let (from, to) = (self.values[index], self.values[index + 1]);
        [lerp(share, from[0], to[0]), lerp(share, from[1], to[1])]
    }
}

/// Where one LFO is in its movement.
#[derive(Clone, Copy, Debug)]
pub struct LfoState {
    /// Cycles since the start, whole ones included.
    cycles: f64,
    orbit: [f32; 3],
    seed: u32,
}

impl LfoState {
    /// Starts `phase` cycles into the movement. The same seed repeats the same movement.
    pub fn new(seed: u32, phase: f64) -> Self {
        let mut noise = NoiseGenerator::new(seed);
        // Lets the seed take effect: neighbouring seeds start with similar numbers.
        for _ in 0..8 {
            noise.uniform();
        }
        Self {
            cycles: phase,
            orbit: [1.0 + noise.uniform(), 1.0 + noise.uniform(), 1.0],
            seed,
        }
    }

    /// Moves to an exact number of cycles, to follow the song position.
    pub fn set_cycles(&mut self, cycles: f64) {
        self.cycles = cycles;
    }

    /// Moves on by `cycles`. `once` stops at the end of the first cycle.
    pub fn advance(&mut self, mode: LfoMode, cycles: f64, once: bool) {
        self.cycles += cycles;
        if once {
            self.cycles = self.cycles.min(1.0);
        }
        let derivative: fn([f32; 3]) -> [f32; 3] = match mode {
            LfoMode::Lorenz => {
                |[x, y, z]| [10.0 * (y - x), x * (28.0 - z) - y, x * y - 8.0 / 3.0 * z]
            }
            // Eight times its natural speed, so both orbits circle about once per cycle.
            LfoMode::Rossler => {
                |[x, y, z]| [-y - z, x + 0.2 * y, 0.2 + z * (x - 5.7)].map(|change| 8.0 * change)
            }
            _ => return,
        };
        let time = cycles.max(0.0) as f32 * 0.75;
        let steps = ((time / MAX_CHAOS_STEP).ceil() as usize).clamp(1, MAX_CHAOS_STEPS);
        let step = (time / steps as f32).min(MAX_CHAOS_STEP);
        for _ in 0..steps {
            self.orbit = midpoint_step(self.orbit, step, derivative);
        }
    }

    /// The two outputs, each from -1.0 to 1.0. Modes with one output give it twice.
    pub fn value(&self, mode: LfoMode, shape: &LfoShape, path: &LfoPath) -> [f32; 2] {
        // The end of a one-shot is the end of the shape, not its start.
        let phase = if self.cycles == 1.0 {
            1.0
        } else {
            self.cycles.rem_euclid(1.0) as f32
        };
        match mode {
            LfoMode::Shape => [shape.at(phase); 2],
            LfoMode::SampleAndHold => [random_step(self.seed, self.cycles.floor() as i64); 2],
            LfoMode::Lorenz => {
                let [x, y, _] = self.orbit;
                [(x / 20.0).clamp(-1.0, 1.0), (y / 27.0).clamp(-1.0, 1.0)]
            }
            LfoMode::Rossler => {
                let [x, y, _] = self.orbit;
                [(x / 11.5).clamp(-1.0, 1.0), (y / 11.0).clamp(-1.0, 1.0)]
            }
            LfoMode::Path => path.at(phase),
        }
    }
}

fn midpoint_step(from: [f32; 3], step: f32, derivative: fn([f32; 3]) -> [f32; 3]) -> [f32; 3] {
    let start = derivative(from);
    let middle = derivative([0, 1, 2].map(|axis| from[axis] + 0.5 * step * start[axis]));
    [0, 1, 2].map(|axis| from[axis] + step * middle[axis])
}

/// Random value of one cycle. It depends on nothing before that cycle, so playback started
/// anywhere in the song hears the same steps.
fn random_step(seed: u32, cycle: i64) -> f32 {
    let mut mixed = (cycle as u64)
        .wrapping_add(u64::from(seed) << 32)
        .wrapping_add(0x9e37_79b9_7f4a_7c15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    let top = ((mixed ^ (mixed >> 31)) >> 40) as f32;
    top / 8_388_608.0 - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODES: [LfoMode; 5] = [
        LfoMode::Shape,
        LfoMode::SampleAndHold,
        LfoMode::Lorenz,
        LfoMode::Rossler,
        LfoMode::Path,
    ];

    fn point(x: f32, y: f32) -> LfoPoint {
        LfoPoint { x, y, tension: 0.0 }
    }

    fn square_path() -> LfoPath {
        LfoPath::new(&[
            point(0.0, 0.0),
            point(1.0, 0.0),
            point(1.0, 1.0),
            point(0.0, 1.0),
        ])
    }

    #[test]
    fn a_shape_passes_through_its_points() {
        let shape = LfoShape::new(&[point(0.75, 1.0), point(0.25, -0.5)]);
        for (phase, expected) in [
            (0.0, -0.5),
            (0.25, -0.5),
            (0.5, 0.25),
            (0.75, 1.0),
            (1.0, 1.0),
        ] {
            let value = shape.at(phase);
            assert!((value - expected).abs() < 0.01, "at {phase}: {value}");
        }
        assert_eq!(LfoShape::new(&[]).at(0.5), 0.0);
    }

    #[test]
    fn a_path_visits_its_corners_and_returns() {
        let path = square_path();
        for (phase, expected) in [
            (0.0, [-1.0, -1.0]),
            (0.25, [1.0, -1.0]),
            (0.5, [1.0, 1.0]),
            (0.75, [-1.0, 1.0]),
            (1.0, [-1.0, -1.0]),
        ] {
            let [x, y] = path.at(phase);
            assert!((x - expected[0]).abs() < 0.02, "at {phase}: {x}");
            assert!((y - expected[1]).abs() < 0.02, "at {phase}: {y}");
        }
    }

    #[test]
    fn every_mode_repeats_moves_and_stays_in_range() {
        let (shape, path) = (LfoShape::triangle(), square_path());
        for mode in MODES {
            for cycles in [0.0005, 0.02, 0.9] {
                let (mut first, mut second) = (LfoState::new(9, 0.0), LfoState::new(9, 0.0));
                let (mut low, mut high) = (1.0_f32, -1.0_f32);
                for _ in 0..40_000 {
                    first.advance(mode, cycles, false);
                    second.advance(mode, cycles, false);
                    let value = first.value(mode, &shape, &path);
                    assert_eq!(value, second.value(mode, &shape, &path));
                    assert!(value.iter().all(|value| value.abs() <= 1.0), "{mode:?}");
                    low = low.min(value[0]);
                    high = high.max(value[0]);
                }
                assert!(low < -0.5 && high > 0.5, "{mode:?}: {low} to {high}");
            }
        }
    }

    #[test]
    fn random_steps_depend_on_the_cycle_and_the_seed_only() {
        let (shape, path) = (LfoShape::triangle(), square_path());
        let value = |seed, cycles| {
            let mut state = LfoState::new(seed, 0.0);
            state.set_cycles(cycles);
            state.value(LfoMode::SampleAndHold, &shape, &path)[0]
        };
        assert_eq!(value(1, 5.1), value(1, 5.9));
        assert_ne!(value(1, 5.0), value(1, 6.0));
        assert_ne!(value(1, 5.0), value(2, 5.0));
    }

    #[test]
    fn a_single_run_ends_on_the_last_value() {
        let shape = LfoShape::new(&[point(0.0, -1.0), point(1.0, 1.0)]);
        let mut state = LfoState::new(1, 0.0);
        for _ in 0..30 {
            state.advance(LfoMode::Shape, 0.1, true);
        }
        assert_eq!(state.value(LfoMode::Shape, &shape, &square_path())[0], 1.0);
    }
}
