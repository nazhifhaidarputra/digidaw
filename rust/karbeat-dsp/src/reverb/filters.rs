//! Filters inside the feedback loops of the reverbs. They decide how fast each part of the
//! spectrum fades.

use std::f64::consts::TAU;

use karbeat_plugin_types::{Db, Linear};

/// Damping at this frequency is switched off.
pub const MAX_DAMPING_HZ: f64 = 20_000.0;

/// How far the reverb falls within the decay time. This is what "RT60" means.
const DECAY_AMOUNT: Db<f64> = Db::new(-60.0);

/// Highest frequency the filters are tuned to, as a share of the sample rate.
const MAX_TUNING: f64 = 0.49;

/// Gain of one trip around a loop of `trip_samples` that falls by 60 dB in `decay_samples`.
///
/// A longer trip therefore loses more, and loops of all lengths fade together.
pub(super) fn gain_per_trip(trip_samples: f64, decay_samples: f64) -> Linear<f64> {
    (DECAY_AMOUNT * (trip_samples / decay_samples)).to_linear()
}

/// A gentle low-pass filter: `y[n] = (1 - p) * x[n] + p * y[n - 1]`.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct OnePole {
    /// 0.0 lets everything through. Closer to 1.0 is duller.
    pole: f64,
    state: f64,
}

impl OnePole {
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        self.state = input + (self.state - input) * self.pole;

        self.state
    }

    pub fn reset(&mut self) {
        self.state = 0.0;
    }

    /// Tunes the filter to split the spectrum at `hertz`, where it is 3 dB down.
    pub fn set_cutoff(&mut self, hertz: f64, sample_rate: f64) {
        self.pole = (-TAU * hertz / sample_rate).exp();
    }

    /// Makes the sound at `hertz` fade twice as fast as the lows, and higher ones faster still.
    ///
    /// `trip_gain` is what the lows keep on one trip around the loop. At `hertz` the filter has
    /// to take away as much again, so its own gain there is `trip_gain` too:
    ///
    /// ```text
    /// (1 - p)² / (1 - 2 p cos(w) + p²) = g²
    /// ```
    ///
    /// Tuned this way, short and long loops still fade together at every frequency. The same
    /// cutoff everywhere would dull the short ones sooner, as sound passes them more often.
    pub fn set_damping(&mut self, hertz: f64, trip_gain: Linear<f64>, sample_rate: f64) {
        let loss = 1.0 - trip_gain.get() * trip_gain.get();
        if hertz >= MAX_DAMPING_HZ || loss <= 0.0 {
            self.pole = 0.0;
            return;
        }

        let angle = TAU * hertz.min(sample_rate * MAX_TUNING) / sample_rate;
        let half_sum = (1.0 - (1.0 - loss) * angle.cos()) / loss;

        // The smaller solution of p² - 2 * half_sum * p + 1 = 0. The other one is above 1.0,
        // where the filter would grow without end.
        self.pole = half_sum - (half_sum * half_sum - 1.0).sqrt();
    }
}

/// How fast the parts of the spectrum fade, with decay times in samples.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DecaySettings {
    pub decay_samples: f64,

    /// Decay time of the bass, as a multiple of the decay time.
    pub bass: f64,

    /// The bass is what lies below this frequency.
    pub crossover_hz: f64,

    /// Here the sound fades twice as fast.
    pub damping_hz: f64,
}

/// Loses in one trip around a loop what the decay time asks for, separately for the bass, the
/// mids, and the highs.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct LoopFilter {
    mid_gain: Linear<f64>,

    /// What the bass gets on top of the mids. Negative when the bass fades sooner.
    bass_boost: f64,

    bass: OnePole,
    damping: OnePole,
}

impl LoopFilter {
    pub fn set_decay(&mut self, trip_samples: f64, settings: &DecaySettings, sample_rate: f64) {
        self.mid_gain = gain_per_trip(trip_samples, settings.decay_samples);
        let bass_gain = gain_per_trip(trip_samples, settings.decay_samples * settings.bass);

        self.bass_boost = bass_gain.get() - self.mid_gain.get();
        self.bass.set_cutoff(settings.crossover_hz, sample_rate);
        self.damping
            .set_damping(settings.damping_hz, self.mid_gain, sample_rate);
    }

    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        let shelved = input * self.mid_gain + self.bass.process(input) * self.bass_boost;

        self.damping.process(shelved)
    }

    pub fn reset(&mut self) {
        self.bass.reset();
        self.damping.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_RATE: f64 = 48_000.0;

    /// Gain of a filter for a steady tone, measured once it has settled.
    fn gain_at(hertz: f64, mut process: impl FnMut(f64) -> f64) -> f64 {
        let (mut input_energy, mut output_energy) = (0.0, 0.0);
        for index in 0..96_000_u32 {
            let input = (TAU * hertz * f64::from(index) / SAMPLE_RATE).sin();
            let output = process(input);
            if index >= 48_000 {
                input_energy += input * input;
                output_energy += output * output;
            }
        }
        (output_energy / input_energy).sqrt()
    }

    #[test]
    fn damping_doubles_the_loss_at_its_frequency() {
        for trip_gain in [0.5, 0.9, 0.99] {
            for hertz in [500.0, 4_000.0, 12_000.0] {
                let mut filter = OnePole::default();
                filter.set_damping(hertz, Linear::new(trip_gain), SAMPLE_RATE);

                let gain = gain_at(hertz, |input| filter.process(input));

                assert!(
                    (gain - trip_gain).abs() < 1e-3,
                    "{gain} instead of {trip_gain} at {hertz} Hz"
                );
            }
        }
    }

    #[test]
    fn the_highest_damping_frequency_lets_everything_through() {
        let mut filter = OnePole::default();
        filter.set_damping(MAX_DAMPING_HZ, Linear::new(0.5), SAMPLE_RATE);

        assert_eq!(filter.process(0.7), 0.7);
        assert_eq!(filter.process(-0.2), -0.2);
    }

    #[test]
    fn the_loop_never_amplifies() {
        for bass in [0.25, 1.0, 4.0] {
            for decay_seconds in [0.1, 20.0] {
                let mut filter = LoopFilter::default();
                let settings = DecaySettings {
                    decay_samples: decay_seconds * SAMPLE_RATE,
                    bass,
                    crossover_hz: 250.0,
                    damping_hz: 5_000.0,
                };
                filter.set_decay(480.0, &settings, SAMPLE_RATE);

                for hertz in [20.0, 100.0, 250.0, 1_000.0, 8_000.0] {
                    assert!(gain_at(hertz, |input| filter.process(input)) < 1.0);
                }
            }
        }
    }
}
