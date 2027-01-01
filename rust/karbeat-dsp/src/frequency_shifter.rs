//! Frequency shifter after Harald Bode: moves every frequency by the same distance in Hz, so
//! harmonics stop being multiples of each other.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    reason = "indices are of fixed-size arrays"
)]

use std::f64::consts::TAU;

use karbeat_utils::types::NormalizedF32;

use crate::interpolation::lerp;

/// Largest shift up or down, in Hz.
pub const MAX_SHIFT_HZ: f32 = 5_000.0;

/// Squared coefficients of two allpass chains whose outputs stay a quarter turn apart from
/// about 20 Hz to just below Nyquist. Design by Olli Niemitalo.
const CHAINS: [[f64; 4]; 2] = [
    [
        0.692_387_8 * 0.692_387_8,
        0.936_065_432_295_9 * 0.936_065_432_295_9,
        0.988_229_522_686 * 0.988_229_522_686,
        0.998_748_845_273_7 * 0.998_748_845_273_7,
    ],
    [
        0.402_192_116_242_6 * 0.402_192_116_242_6,
        0.856_171_088_242 * 0.856_171_088_242,
        0.972_290_954_565_1 * 0.972_290_954_565_1,
        0.995_288_479_127_8 * 0.995_288_479_127_8,
    ],
];

/// Settings of a [`FrequencyShifter`].
#[derive(Clone, Copy, Debug)]
pub struct FrequencyShifterSettings {
    pub shift_hz: f32,
    pub mix: NormalizedF32,
}

/// Two input and two output samples of one allpass.
#[derive(Clone, Copy, Debug, Default)]
struct Allpass {
    inputs: [f64; 2],
    outputs: [f64; 2],
}

impl Allpass {
    #[inline]
    fn process(&mut self, input: f64, squared: f64) -> f64 {
        let output = squared * (input + self.outputs[1]) - self.inputs[1];
        self.inputs = [input, self.inputs[0]];
        self.outputs = [output, self.outputs[0]];
        output
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct ShifterChannel {
    chains: [[Allpass; 4]; 2],
    /// The first chain needs one more sample of delay to line up with the second.
    held: f64,
}

/// A stereo frequency shifter.
#[derive(Clone, Debug)]
pub struct FrequencyShifter {
    channels: [ShifterChannel; 2],
    phase: f64,
    sample_rate: f64,
}

impl FrequencyShifter {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            channels: [ShifterChannel::default(); 2],
            phase: 0.0,
            sample_rate: f64::from(sample_rate.max(1.0)),
        }
    }

    pub fn reset(&mut self) {
        self.channels = [ShifterChannel::default(); 2];
        self.phase = 0.0;
    }

    pub fn process(
        &mut self,
        settings: &FrequencyShifterSettings,
        left: &mut [f32],
        right: &mut [f32],
    ) {
        let shift = settings.shift_hz.clamp(-MAX_SHIFT_HZ, MAX_SHIFT_HZ);
        let step = f64::from(shift) / self.sample_rate;
        for (left, right) in left.iter_mut().zip(right.iter_mut()) {
            let (sin, cos) = (TAU * self.phase).sin_cos();
            for (state, sample) in self.channels.iter_mut().zip([left, right]) {
                let input = f64::from(*sample);
                let [first, second] = &mut state.chains;
                let run = |chain: &mut [Allpass; 4], squared: &[f64; 4]| {
                    chain
                        .iter_mut()
                        .zip(squared)
                        .fold(input, |signal, (stage, squared)| {
                            stage.process(signal, *squared)
                        })
                };
                let ahead = run(first, &CHAINS[0]);
                let quarter = run(second, &CHAINS[1]);
                let straight = state.held;
                state.held = ahead;
                let shifted = straight * cos + quarter * sin;
                *sample = lerp(settings.mix.get(), *sample, shifted as f32);
            }
            self.phase = (self.phase + step).rem_euclid(1.0);
        }
        for state in &mut self.channels {
            let quiet = state
                .chains
                .iter()
                .flatten()
                .all(|stage| stage.outputs.iter().all(|value| value.abs() < 1.0e-15));
            if quiet {
                *state = ShifterChannel::default();
            }
        }
    }
}
