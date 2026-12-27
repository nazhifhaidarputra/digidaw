//! Loudness (ITU-R BS.1770-4, EBU R 128) and peak metering of a stereo signal.
//!
//! The meter keeps a fixed amount of state, so it can run for hours on the audio thread: the
//! integrated loudness is gated over a histogram of block loudnesses instead of every block.

use karbeat_plugin_types::{Db, Linear};
use std::f64::consts::PI;

/// Channels the meter measures; further ones are ignored.
pub const METER_CHANNELS: usize = 2;

/// Loudness steps per second: one every 100 ms, which overlaps 400 ms blocks by 75 %.
const STEPS_PER_SECOND: u32 = 10;
/// Steps in the momentary window of 400 ms.
const MOMENTARY_STEPS: usize = 4;
/// Steps in the short-term window of 3 s.
const SHORT_TERM_STEPS: usize = 30;
/// Loudness below which a block never counts towards the integrated loudness.
const ABSOLUTE_GATE: f64 = -70.0;
/// How far below the ungated loudness a block still counts.
const RELATIVE_GATE: f64 = -10.0;
/// Histogram bins per loudness unit.
const BINS_PER_LU: f64 = 10.0;
/// Bins from the absolute gate to +10 LUFS; louder blocks go in the last one.
const BINS: usize = 800;
/// How fast the peak reading falls, in decibels per second.
const PEAK_FALL: Db<f32> = Db::new(20.0);

/// What the meter reads. Loudness values are `f32::NEG_INFINITY` for silence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoudnessReading {
    /// Loudness of the last 400 ms, in LUFS.
    pub momentary: f32,
    /// Loudness of the last 3 seconds, in LUFS.
    pub short_term: f32,
    /// Gated loudness since the last reset, in LUFS.
    pub integrated: f32,
    /// Sample peak of each channel, falling after it is reached.
    pub peak: [Linear<f32>; METER_CHANNELS],
    /// Highest sample peak of any channel since the last reset.
    pub max_peak: Linear<f32>,
}

impl Default for LoudnessReading {
    fn default() -> Self {
        Self {
            momentary: f32::NEG_INFINITY,
            short_term: f32::NEG_INFINITY,
            integrated: f32::NEG_INFINITY,
            peak: [Linear::SILENCE; METER_CHANNELS],
            max_peak: Linear::SILENCE,
        }
    }
}

/// Transposed direct form II biquad.
#[derive(Clone, Copy, Debug, Default)]
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    state: [f64; 2],
}

impl Biquad {
    fn process(&mut self, input: f64) -> f64 {
        let [b0, b1, b2] = self.b;
        let [a1, a2] = self.a;
        let [first, second] = self.state;
        let output = b0.mul_add(input, first);
        self.state = [b1 * input - a1 * output + second, b2 * input - a2 * output];
        output
    }
}

/// The K-weighting of BS.1770: a high shelf for the head, then a high pass.
#[derive(Clone, Copy, Debug, Default)]
struct KWeighting {
    shelf: Biquad,
    high_pass: Biquad,
}

impl KWeighting {
    /// The standard gives coefficients at 48 kHz; these are the analog filters behind them, so
    /// every sample rate is weighted alike.
    fn new(sample_rate: f64) -> Self {
        let (frequency, gain, q) = (
            1_681.974_450_955_533,
            3.999_843_853_973_347,
            0.707_175_236_955_419_6,
        );
        let k = (PI * frequency / sample_rate).tan();
        let high: f64 = Db::new(gain).to_linear().get();
        let band = high.powf(0.499_666_774_154_541_6);
        let a0 = 1.0 + k / q + k * k;
        let shelf = Biquad {
            b: [
                (high + band * k / q + k * k) / a0,
                2.0 * (k * k - high) / a0,
                (high - band * k / q + k * k) / a0,
            ],
            a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
            state: [0.0; 2],
        };

        let (frequency, q) = (38.135_470_876_024_44, 0.500_327_037_323_877_3);
        let k = (PI * frequency / sample_rate).tan();
        let a0 = 1.0 + k / q + k * k;
        let high_pass = Biquad {
            b: [1.0, -2.0, 1.0],
            a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
            state: [0.0; 2],
        };
        Self { shelf, high_pass }
    }

    fn process(&mut self, input: f64) -> f64 {
        self.high_pass.process(self.shelf.process(input))
    }
}

/// Blocks of one loudness range.
#[derive(Clone, Copy, Debug, Default)]
struct Bin {
    blocks: u64,
    energy: f64,
}

/// Measures the loudness and peak of an interleaved signal. [`Self::process`] never allocates.
#[derive(Debug)]
pub struct LoudnessMeter {
    sample_rate: u32,
    weighting: [KWeighting; METER_CHANNELS],
    /// Weighted energy of the step being filled, summed over the channels.
    step_energy: f64,
    step_frames: u32,
    /// Mean energy of the latest steps, a ring.
    steps: [f64; SHORT_TERM_STEPS],
    next_step: usize,
    /// Steps completed since the last reset, up to a full momentary window.
    filled_steps: usize,
    histogram: Box<[Bin]>,
    reading: LoudnessReading,
}

impl Default for LoudnessMeter {
    fn default() -> Self {
        Self::new(48_000)
    }
}

impl LoudnessMeter {
    /// A meter for `sample_rate`. Allocates.
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            weighting: [KWeighting::new(f64::from(sample_rate.max(1))); METER_CHANNELS],
            step_energy: 0.0,
            step_frames: 0,
            steps: [0.0; SHORT_TERM_STEPS],
            next_step: 0,
            filled_steps: 0,
            histogram: vec![Bin::default(); BINS].into_boxed_slice(),
            reading: LoudnessReading::default(),
        }
    }

    /// Current readings.
    pub fn reading(&self) -> LoudnessReading {
        self.reading
    }

    /// Forgets everything measured so far.
    pub fn reset(&mut self) {
        self.weighting = [KWeighting::new(f64::from(self.sample_rate.max(1))); METER_CHANNELS];
        self.step_energy = 0.0;
        self.step_frames = 0;
        self.steps = [0.0; SHORT_TERM_STEPS];
        self.next_step = 0;
        self.filled_steps = 0;
        self.histogram.fill(Bin::default());
        self.reading = LoudnessReading::default();
    }

    /// Measures interleaved frames of `channels` channels at `sample_rate`. A new sample rate
    /// starts the measurement over.
    pub fn process(&mut self, interleaved: &[f32], channels: usize, sample_rate: u32) {
        if channels == 0 || sample_rate == 0 || interleaved.is_empty() {
            return;
        }
        if sample_rate != self.sample_rate {
            self.sample_rate = sample_rate;
            self.reset();
        }
        let frames = interleaved.len() / channels;
        let seconds = frames as f32 / sample_rate as f32;
        let fall = (-PEAK_FALL * seconds).to_linear();
        for peak in &mut self.reading.peak {
            *peak *= fall;
        }
        let step_length = (sample_rate / STEPS_PER_SECOND).max(1);
        for frame in interleaved.chunks_exact(channels) {
            for ((sample, weighting), peak) in frame
                .iter()
                .zip(&mut self.weighting)
                .zip(&mut self.reading.peak)
            {
                // One bad sample would otherwise stay in the filters for good.
                let sample = if sample.is_finite() { *sample } else { 0.0 };
                *peak = peak.max(Linear::new(sample.abs()));
                let weighted = weighting.process(f64::from(sample));
                self.step_energy += weighted * weighted;
            }
            self.step_frames += 1;
            if self.step_frames == step_length {
                self.finish_step();
            }
        }
        for peak in self.reading.peak {
            self.reading.max_peak = self.reading.max_peak.max(peak);
        }
    }

    /// Adds the filled step to the windows and updates the loudness readings.
    fn finish_step(&mut self) {
        let energy = self.step_energy / f64::from(self.step_frames.max(1));
        self.step_energy = 0.0;
        self.step_frames = 0;
        if let Some(step) = self.steps.get_mut(self.next_step) {
            *step = energy;
        }
        self.next_step = (self.next_step + 1) % SHORT_TERM_STEPS;
        self.filled_steps = (self.filled_steps + 1).min(MOMENTARY_STEPS);

        let momentary = self.window_energy(MOMENTARY_STEPS);
        self.reading.momentary = loudness(momentary) as f32;
        self.reading.short_term = loudness(self.window_energy(SHORT_TERM_STEPS)) as f32;
        if self.filled_steps == MOMENTARY_STEPS {
            self.gate_block(momentary);
        }
    }

    /// Mean energy of the latest `length` steps.
    fn window_energy(&self, length: usize) -> f64 {
        let newest_first = self
            .steps
            .iter()
            .rev()
            .cycle()
            .skip(SHORT_TERM_STEPS - self.next_step);
        newest_first.take(length).sum::<f64>() / length as f64
    }

    /// Counts a 400 ms block of `energy` towards the integrated loudness.
    fn gate_block(&mut self, energy: f64) {
        let level = loudness(energy);
        if level < ABSOLUTE_GATE {
            return;
        }
        let bin = ((level - ABSOLUTE_GATE) * BINS_PER_LU) as usize;
        if let Some(bin) = self.histogram.get_mut(bin.min(BINS - 1)) {
            bin.blocks += 1;
            bin.energy += energy;
        }
        let gate = loudness(mean_energy(&self.histogram)) + RELATIVE_GATE;
        let first = ((gate - ABSOLUTE_GATE) * BINS_PER_LU).max(0.0) as usize;
        let gated = self.histogram.get(first..).unwrap_or_default();
        self.reading.integrated = loudness(mean_energy(gated)) as f32;
    }
}

fn mean_energy(bins: &[Bin]) -> f64 {
    let (blocks, energy) = bins.iter().fold((0_u64, 0.0), |(blocks, energy), bin| {
        (blocks + bin.blocks, energy + bin.energy)
    });
    if blocks == 0 {
        0.0
    } else {
        energy / blocks as f64
    }
}

/// Loudness of a mean weighted energy in LUFS, minus infinity for silence.
fn loudness(energy: f64) -> f64 {
    if energy > 0.0 {
        -0.691 + 10.0 * energy.log10()
    } else {
        f64::NEG_INFINITY
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    /// `seconds` of a 997 Hz stereo sine peaking at `dbfs`.
    fn sine(sample_rate: u32, dbfs: f32, seconds: f32) -> Vec<f32> {
        let gain = Db::new(dbfs).to_linear().get();
        let frames = (sample_rate as f32 * seconds) as usize;
        (0..frames)
            .flat_map(|frame| {
                let cycles = (frame as f64 * 997.0 / f64::from(sample_rate)).fract() as f32;
                [gain * (cycles * TAU).sin(); 2]
            })
            .collect()
    }

    fn measure(meter: &mut LoudnessMeter, signal: &[f32], sample_rate: u32) {
        for block in signal.chunks(2 * 441) {
            meter.process(block, 2, sample_rate);
        }
    }

    #[test]
    fn a_stereo_sine_reads_its_level_at_every_sample_rate() {
        // EBU Tech 3341 case 1: a stereo sine at -23 dBFS reads -23 LUFS.
        for sample_rate in [44_100, 48_000, 96_000] {
            let mut meter = LoudnessMeter::new(sample_rate);
            measure(&mut meter, &sine(sample_rate, -23.0, 5.0), sample_rate);
            let reading = meter.reading();
            for value in [reading.momentary, reading.short_term, reading.integrated] {
                assert!(
                    (value + 23.0).abs() < 0.1,
                    "{value} LUFS at {sample_rate} Hz"
                );
            }
            assert!((reading.max_peak.to_db(Db::new(-120.0)).get() + 23.0).abs() < 0.05);
        }
    }

    #[test]
    fn quiet_parts_are_gated_out_of_the_integrated_loudness() {
        // EBU Tech 3341 case 3, shortened: the -36 dBFS parts are below the relative gate.
        let mut meter = LoudnessMeter::new(48_000);
        for (level, seconds) in [(-36.0, 4.0), (-23.0, 24.0), (-36.0, 4.0)] {
            measure(&mut meter, &sine(48_000, level, seconds), 48_000);
        }
        let reading = meter.reading();
        assert!((reading.integrated + 23.0).abs() < 0.1, "{reading:?}");
        assert!((reading.short_term + 36.0).abs() < 0.1, "{reading:?}");
    }

    #[test]
    fn silence_after_music_keeps_the_integrated_loudness_and_drops_the_rest() {
        let mut meter = LoudnessMeter::new(48_000);
        measure(&mut meter, &sine(48_000, -20.0, 4.0), 48_000);
        let before = meter.reading();
        measure(&mut meter, &vec![0.0; 48_000 * 2 * 4], 48_000);
        let after = meter.reading();
        assert!((after.integrated - before.integrated).abs() < 0.5);
        assert!(after.momentary < -70.0);
        assert!(after.peak.iter().all(|peak| peak.get() < 0.001));
        assert!((after.max_peak.get() - before.max_peak.get()).abs() < f32::EPSILON);

        meter.reset();
        assert_eq!(meter.reading(), LoudnessReading::default());
    }

    #[test]
    fn a_bad_sample_does_not_stick() {
        let mut meter = LoudnessMeter::new(48_000);
        meter.process(&[f32::NAN, f32::INFINITY], 2, 48_000);
        measure(&mut meter, &sine(48_000, -23.0, 4.0), 48_000);
        assert!((meter.reading().integrated + 23.0).abs() < 0.1);
    }
}
