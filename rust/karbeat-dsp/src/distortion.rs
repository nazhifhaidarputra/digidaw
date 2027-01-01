use std::f32::consts::FRAC_PI_2;

use karbeat_macros::EnumParam;
use karbeat_utils::types::NormalizedF32;
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Debug, Copy, Deserialize, Serialize, EnumParam)]
pub enum DistortionType {
    None,
    Sync,
    FormantWarp,
    Bend,
    Squeeze,
    Fold,
    PulseWidth,
}

/// Most cycles [`DistortionType::Sync`] and [`DistortionType::FormantWarp`] fit into one.
const MAX_RATIO: f32 = 16.0;

/// Shortest share of a cycle that a squeezed or pulsed wave plays in.
const MIN_WIDTH: f32 = 0.03;

/// Most gain [`DistortionType::Fold`] drives a wave into the folder with.
const MAX_FOLD_GAIN: f32 = 8.0;

/// A warp set to an amount: how an oscillator bends the phase it reads a wave at, or the value
/// it read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warp {
    kind: DistortionType,
    amount: f32,
}

impl Warp {
    pub fn new(kind: DistortionType, amount: NormalizedF32) -> Self {
        Self {
            kind,
            amount: amount.get(),
        }
    }

    fn ratio(self) -> f32 {
        MAX_RATIO.powf(self.amount)
    }

    fn width(self) -> f32 {
        1.0 - self.amount * (1.0 - MIN_WIDTH)
    }

    /// How many times faster than unwarped the wave is read at most. An oscillator picks its
    /// wavetable copy for this speed, which keeps the warped harmonics below Nyquist.
    pub fn speed(self) -> f32 {
        match self.kind {
            DistortionType::None => 1.0,
            DistortionType::Sync | DistortionType::FormantWarp => self.ratio(),
            DistortionType::Bend => 1.0 + 2.0 * self.amount,
            DistortionType::Squeeze | DistortionType::PulseWidth => 1.0 / self.width(),
            DistortionType::Fold => 1.0 + (MAX_FOLD_GAIN - 1.0) * self.amount,
        }
    }

    /// Where to read the wave for an oscillator at `phase`, both in cycles from 0.0 to 1.0.
    #[inline]
    pub fn phase(self, phase: f32) -> f32 {
        match self.kind {
            DistortionType::None | DistortionType::Fold => phase,
            DistortionType::Sync | DistortionType::FormantWarp => (phase * self.ratio()).fract(),
            // Fast at both ends of the cycle and slow in the middle, or as drawn at zero.
            DistortionType::Bend => {
                let centred = 2.0 * phase - 1.0;
                let bent = centred * (1.0 + self.amount * (centred * centred - 1.0));
                0.5 * (bent + 1.0)
            }
            // Plays the whole wave around the middle of the cycle and rests at its ends.
            DistortionType::Squeeze => ((phase - 0.5) / self.width() + 0.5).clamp(0.0, 1.0),
            // Plays the whole wave at the start of the cycle and rests after it.
            DistortionType::PulseWidth => (phase / self.width()).min(1.0),
        }
    }

    /// The value heard for `sample`, which was read for an oscillator at `phase`.
    #[inline]
    pub fn shape(self, sample: f32, phase: f32) -> f32 {
        match self.kind {
            // Fades every repeat out towards the end of the cycle, which hides the restart.
            DistortionType::FormantWarp => {
                let fade = (4.0 * (1.0 - phase)).min(1.0);
                let blend = (self.amount * 8.0).min(1.0);
                sample * (1.0 + blend * (fade - 1.0))
            }
            DistortionType::Fold => fold(sample * self.speed()),
            _ => sample,
        }
    }
}

// =====================================
// Transfer shapes
// =====================================

/// Steps between silence and full level of [`TransferShape::Staircase`].
const STAIRS: f32 = 8.0;

/// How a distortion turns the level of each sample into another. Full level is 1.0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum TransferShape {
    /// Rounds the peaks off.
    #[default]
    SoftClip,
    /// Cuts the peaks off.
    HardClip,
    /// Rounds the upper half off earlier than the lower one, which adds even harmonics.
    Tube,
    /// Limits the upper half to half the level and squeezes the lower one.
    Diode,
    /// Reflects what passes full level in straight lines.
    LinearFold,
    /// Reflects what passes full level along a sine.
    SineFold,
    /// Turns the lower half up.
    FullRectify,
    /// Mutes the lower half.
    HalfRectify,
    /// Rounds the level to steps.
    Staircase,
}

impl TransferShape {
    /// The curve itself, for loops that choose the shape once.
    pub fn function(self) -> fn(f32) -> f32 {
        match self {
            Self::SoftClip => f32::tanh,
            Self::HardClip => |sample| sample.clamp(-1.0, 1.0),
            Self::Tube => |sample| {
                if sample > 0.0 {
                    1.0 - (-sample).exp()
                } else {
                    sample.tanh()
                }
            },
            Self::Diode => |sample| {
                if sample > 0.0 {
                    0.5 * (2.0 * sample).tanh()
                } else {
                    sample / (1.0 - sample)
                }
            },
            Self::LinearFold => fold,
            Self::SineFold => |sample| (FRAC_PI_2 * sample).sin(),
            Self::FullRectify => |sample| sample.abs().tanh(),
            Self::HalfRectify => |sample| sample.max(0.0).tanh(),
            Self::Staircase => |sample| ((sample * STAIRS).round() / STAIRS).clamp(-1.0, 1.0),
        }
    }
}

/// Reflects a value back into -1.0 to 1.0 each time it passes an end.
#[inline]
pub fn fold(sample: f32) -> f32 {
    let turned = (0.25 * (sample + 1.0)).rem_euclid(1.0);
    1.0 - (4.0 * turned - 2.0).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [DistortionType; 7] = [
        DistortionType::None,
        DistortionType::Sync,
        DistortionType::FormantWarp,
        DistortionType::Bend,
        DistortionType::Squeeze,
        DistortionType::Fold,
        DistortionType::PulseWidth,
    ];

    fn steps() -> impl Iterator<Item = f32> {
        (0..1000_u16).map(|step| f32::from(step) / 1000.0)
    }

    #[test]
    fn a_warp_at_zero_changes_nothing() {
        for kind in KINDS {
            let warp = Warp::new(kind, NormalizedF32::new(0.0));
            assert!((warp.speed() - 1.0).abs() < 1.0e-6, "{kind:?}");
            for phase in steps() {
                assert!((warp.phase(phase) - phase).abs() < 1.0e-5, "{kind:?}");
                let sample = 2.0 * phase - 1.0;
                let shaped = warp.shape(sample, phase);
                assert!((shaped - sample).abs() < 1.0e-5, "{kind:?} at {phase}");
            }
        }
    }

    /// The screen of the distortion draws the same numbers, see
    /// `test/features/plugins/transfer_curve_test.dart`.
    #[test]
    fn transfer_shapes_keep_their_curves() {
        let expected = [
            (TransferShape::SoftClip, [-0.9640, -0.4621, 0.4621, 0.9640]),
            (TransferShape::HardClip, [-1.0, -0.5, 0.5, 1.0]),
            (TransferShape::Tube, [-0.9640, -0.4621, 0.3935, 0.8647]),
            (TransferShape::Diode, [-0.6667, -0.3333, 0.3808, 0.4997]),
            (TransferShape::LinearFold, [0.0, -0.5, 0.5, 0.0]),
            (TransferShape::SineFold, [0.0, -0.7071, 0.7071, 0.0]),
            (TransferShape::FullRectify, [0.9640, 0.4621, 0.4621, 0.9640]),
            (TransferShape::HalfRectify, [0.0, 0.0, 0.4621, 0.9640]),
            (TransferShape::Staircase, [-1.0, -0.5, 0.5, 1.0]),
        ];
        for (shape, values) in expected {
            let curve = shape.function();
            for (input, value) in [-2.0, -0.5, 0.5, 2.0].into_iter().zip(values) {
                let output = curve(input);
                assert!(
                    (output - value).abs() < 1.0e-4,
                    "{shape:?} {input}: {output}"
                );
            }
            assert!(
                curve(0.0).abs() < 1.0e-6,
                "{shape:?} makes noise from silence"
            );
            assert!(
                [-1.0e3, 1.0e3]
                    .iter()
                    .all(|input| curve(*input).abs() <= 1.0)
            );
        }
    }

    #[test]
    fn warps_stay_in_range_and_within_their_speed() {
        for kind in KINDS {
            for amount in [0.1, 0.5, 1.0] {
                let warp = Warp::new(kind, NormalizedF32::new(amount));
                let mut previous = warp.phase(0.0);
                for phase in steps().skip(1) {
                    let read = warp.phase(phase);
                    assert!((0.0..=1.0).contains(&read), "{kind:?} {amount} {phase}");
                    let moved = (read - previous).abs();
                    let wrapped = moved.min(1.0 - moved);
                    let limit = warp.speed() * 0.001 + 1.0e-4;
                    assert!(wrapped <= limit, "{kind:?} {amount} {phase}: {wrapped}");
                    assert!(warp.shape(1.0, phase).abs() <= 1.0 + 1.0e-6);
                    previous = read;
                }
            }
        }
    }
}
