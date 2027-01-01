//! Turns the signal down while it is quiet.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    reason = "a chunk is never longer than its buffers, and samples are single precision"
)]

use std::mem::take;

use karbeat_macros::karbeat_plugin;
use karbeat_plugin_types::{Db, Linear};

use super::gain::{GainMeter, Lookahead, kept_per_sample, samples_of};
use crate::{
    crossover::{Section, SectionTuning},
    frame::{CHUNK, Frame, frame_peak, load_frames, store_frames},
};

/// The attack and the release are the times for 95% of the way, which is three time constants.
const TIME_CONSTANTS: f64 = 3.0;

/// Time constants until even the widest range is covered.
const TIME_CONSTANTS_TO_SETTLE: f64 = 12.0;

/// A gain this close to its target has arrived.
const ARRIVED: f64 = 1.0e-6;

/// Lets a signal through while it is louder than the threshold, and turns it down by the range
/// otherwise. The loudest channel decides for all of them, which keeps the stereo image in place.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct NoiseGate {
    /// Level at which the gate opens.
    #[param(
        id = "threshold",
        name = "Threshold",
        group = "Gate",
        default = -40.0,
        min = -80.0,
        max = 0.0,
        step = 0.1
    )]
    pub threshold: Db<f64>,

    /// How far below the threshold the level has to fall before the gate closes. A level that
    /// wavers around the threshold then does not open and close it all the time.
    #[param(
        id = "hysteresis",
        name = "Hysteresis",
        group = "Gate",
        default = 4.0,
        min = 0.0,
        max = 24.0,
        step = 0.1
    )]
    pub hysteresis: Db<f64>,

    /// How much a closed gate turns down.
    #[param(
        id = "range",
        name = "Range",
        group = "Gate",
        default = 80.0,
        min = 0.0,
        max = 100.0,
        step = 0.5
    )]
    pub range: Db<f64>,

    #[param(
        id = "attack",
        name = "Attack",
        group = "Timing",
        default = 1.0,
        min = 0.05,
        max = 100.0,
        step = 0.05
    )]
    pub attack_ms: f64,

    /// How long the gate stays open after the level has fallen. The peaks of a 50 Hz wave are
    /// 10 ms apart, so a shorter hold would close the gate in the middle of low notes.
    #[param(
        id = "hold",
        name = "Hold",
        group = "Timing",
        default = 50.0,
        min = 10.0,
        max = 1000.0,
        step = 1.0
    )]
    pub hold_ms: f64,

    #[param(
        id = "release",
        name = "Release",
        group = "Timing",
        default = 150.0,
        min = 5.0,
        max = 2000.0,
        step = 1.0
    )]
    pub release_ms: f64,

    /// How far the gate runs ahead of the audio, so it is open before a sound begins.
    #[param(
        id = "lookahead",
        name = "Lookahead",
        group = "Timing",
        default = 0.0,
        min = 0.0,
        max = 20.0,
        step = 0.1
    )]
    pub lookahead_ms: f64,

    /// Frequencies below this do not open the gate. They are still heard.
    #[param(
        id = "low_cut",
        name = "Low Cut",
        group = "Detector",
        default = 20.0,
        min = 20.0,
        max = 2000.0,
        step = 1.0
    )]
    pub low_cut: f64,

    sample_rate: f64,
    low_cut_filter: Section,
    lookahead: Lookahead,

    open: bool,

    /// Samples the gate stays open for without another loud one.
    held: usize,

    /// Current gain, from the range to 1.
    gain: f64,

    meter: GateMeter,
}

impl Default for NoiseGate {
    fn default() -> Self {
        let mut gate = Self::base_default();
        gate.prepare(48_000.0);
        gate
    }
}

/// Loudest detector level and lowest gain since they were last read.
#[derive(Clone, Copy, Debug)]
struct GateMeter {
    level: f32,
    gain: f64,
}

impl Default for GateMeter {
    fn default() -> Self {
        Self {
            level: 0.0,
            gain: 1.0,
        }
    }
}

/// The settings in the form the gain is calculated from.
struct GateTuning {
    opens_at: f32,
    closes_below: f32,
    closed_gain: f64,

    /// Share of the distance to the target that is left after each sample.
    attack: f64,
    release: f64,

    hold: usize,
    low_cut: SectionTuning,
}

impl NoiseGate {
    /// Reserves the memory for a sample rate. Not for the audio thread.
    pub fn prepare(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.lookahead.prepare(sample_rate);
        self.reset();
    }

    /// Forgets the audio and closes the gate, without allocating.
    pub fn reset(&mut self) {
        self.low_cut_filter = Section::default();
        self.lookahead.reset();
        self.open = false;
        self.held = 0;
        self.gain = self.closed_gain();
        self.meter = GateMeter::default();
    }

    /// Gain of the closed gate.
    fn closed_gain(&self) -> f64 {
        (-self.range.get()).to_linear().get()
    }

    /// Moves a gate that is at rest to its new range at once.
    pub fn settle_parameters(&mut self) {
        if !self.open {
            self.gain = self.closed_gain();
        }
    }

    pub fn latency_samples(&self) -> usize {
        samples_of(self.lookahead_ms.get(), self.sample_rate)
    }

    /// Samples until the audio in the lookahead has left and the gate is closed.
    pub fn tail_samples(&self) -> usize {
        let closing = self.release_ms.get() / TIME_CONSTANTS * TIME_CONSTANTS_TO_SETTLE;

        self.latency_samples() + samples_of(self.hold_ms.get() + closing, self.sample_rate)
    }

    /// Reads the meter and starts it over.
    pub fn take_meter(&mut self) -> GainMeter {
        let meter = take(&mut self.meter);

        GainMeter {
            level: Linear::new(meter.level),
            reduction: Db::new((-20.0 * meter.gain.max(ARRIVED).log10()).max(0.0) as f32),
        }
    }

    fn tuning(&self) -> GateTuning {
        let threshold = self.threshold.get();
        let kept =
            |milliseconds: f64| kept_per_sample(milliseconds / TIME_CONSTANTS, self.sample_rate);

        GateTuning {
            opens_at: threshold.to_linear().get() as f32,
            closes_below: (threshold - self.hysteresis.get()).to_linear().get() as f32,
            closed_gain: self.closed_gain(),
            attack: kept(self.attack_ms.get()),
            release: kept(self.release_ms.get()),
            hold: samples_of(self.hold_ms.get(), self.sample_rate),
            low_cut: SectionTuning::new(self.low_cut.get(), self.sample_rate),
        }
    }

    /// Gates `channels`, up to four of equal length, in place.
    pub fn process(&mut self, channels: &mut [&mut [f32]]) {
        let total = channels
            .iter()
            .map(|channel| channel.len())
            .min()
            .unwrap_or(0);
        let tuning = self.tuning();
        self.lookahead.set_delay(self.latency_samples());

        let mut audio = [Frame::ZERO; CHUNK];
        for start in (0..total).step_by(CHUNK) {
            let audio = &mut audio[..CHUNK.min(total - start)];
            load_frames(channels, start, audio);

            let gains = self.gains(&tuning, audio);
            self.lookahead.process(audio);

            for (frame, gain) in audio.iter_mut().zip(gains) {
                *frame *= Frame::splat(gain);
            }
            store_frames(audio, channels, start);
        }
        self.low_cut_filter.silence_faded();
    }

    fn gains(&mut self, tuning: &GateTuning, audio: &[Frame]) -> [f32; CHUNK] {
        let mut gains = [0.0; CHUNK];

        for (output, frame) in gains.iter_mut().zip(audio) {
            let level = self.detect(tuning, *frame);
            self.decide(tuning, level);
            *output = self.advance(tuning) as f32;
        }
        gains
    }

    /// Level of a frame without what the low cut takes away.
    #[inline(always)]
    fn detect(&mut self, tuning: &GateTuning, frame: Frame) -> f32 {
        let (low, all) = self.low_cut_filter.process(frame, &tuning.low_cut);
        let level = frame_peak((frame + all) * Frame::splat(0.5) - low);

        if !level.is_finite() {
            // Broken input would stay in the filter for good.
            self.low_cut_filter = Section::default();
            return 0.0;
        }
        self.meter.level = self.meter.level.max(level);
        level
    }

    /// Opens or closes the gate.
    #[inline(always)]
    fn decide(&mut self, tuning: &GateTuning, level: f32) {
        let loud_enough = if self.open {
            tuning.closes_below
        } else {
            tuning.opens_at
        };

        if level >= loud_enough {
            self.open = true;
            self.held = tuning.hold;
        } else if self.held > 0 {
            self.held -= 1;
        } else {
            self.open = false;
        }
    }

    /// The next gain on the way to the open or the closed gate.
    #[inline(always)]
    fn advance(&mut self, tuning: &GateTuning) -> f64 {
        let (target, kept) = if self.open {
            (1.0, tuning.attack)
        } else {
            (tuning.closed_gain, tuning.release)
        };

        self.gain = target + (self.gain - target) * kept;
        if (self.gain - target).abs() < ARRIVED {
            self.gain = target;
        }
        self.meter.gain = self.meter.gain.min(self.gain);
        self.gain
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;

    const RATE: f64 = 48_000.0;

    fn gate(edit: impl FnOnce(&mut NoiseGate)) -> NoiseGate {
        let mut gate = NoiseGate::default();
        edit(&mut gate);
        gate.prepare(RATE);
        gate
    }

    fn sine(hertz: f32, level: f32, frames: usize) -> Vec<f32> {
        (0..frames)
            .map(|frame| level * (TAU * hertz * frame as f32 / RATE as f32).sin())
            .collect()
    }

    fn run(gate: &mut NoiseGate, input: &[f32]) -> Vec<f32> {
        let mut output = input.to_vec();
        gate.process(&mut [&mut output]);
        output
    }

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0, |peak, it| peak.max(it.abs()))
    }

    #[test]
    fn loud_sounds_pass_and_quiet_ones_are_turned_down_by_the_range() {
        let mut gate = gate(|gate| gate.range.set_base(Db::new(20.0)));

        let loud = sine(1_000.0, 0.5, 9_600);
        assert_eq!(run(&mut gate, &loud)[4_800..], loud[4_800..]);

        // Long enough for the hold and the release.
        let quiet = run(&mut gate, &sine(1_000.0, 0.001, 96_000));
        assert!((peak(&quiet[90_000..]) - 0.0001).abs() < 1.0e-6);
    }

    #[test]
    fn the_gate_stays_open_inside_the_hysteresis_and_for_the_hold() {
        let mut gate = gate(|gate| {
            gate.threshold.set_base(Db::new(-20.0));
            gate.hysteresis.set_base(Db::new(6.0));
            gate.hold_ms.set_base(100.0);
        });
        let level = |db: f64| Db::new(db).to_linear().get() as f32;

        // -23 dB does not open the gate, but it keeps it open.
        let between = sine(1_000.0, level(-23.0), 48_000);
        assert!(peak(&run(&mut gate, &between)) < 1.0e-3);
        run(&mut gate, &sine(1_000.0, level(-10.0), 4_800));
        assert_eq!(run(&mut gate, &between), between);

        let below = sine(1_000.0, level(-30.0), 48_000);
        let output = run(&mut gate, &below);
        assert_eq!(output[..4_700], below[..4_700]);
        assert!(peak(&output[24_000..]) < 1.0e-4);
    }

    #[test]
    fn low_notes_do_not_make_the_gate_flutter() {
        let mut gate = gate(|gate| {
            gate.hold_ms.set_base(10.0);
            gate.hysteresis.set_base(Db::UNITY);
        });
        let bass = sine(55.0, 0.5, 48_000);
        assert_eq!(run(&mut gate, &bass)[9_600..], bass[9_600..]);
    }

    #[test]
    fn the_low_cut_ignores_rumble_without_removing_it() {
        let mut gate = gate(|gate| gate.low_cut.set_base(1_000.0));
        let rumble = sine(50.0, 0.1, 48_000);
        assert!(peak(&run(&mut gate, &rumble)) < 1.0e-3);

        let mixed: Vec<f32> = rumble
            .iter()
            .zip(sine(4_000.0, 0.3, 48_000))
            .map(|(low, high)| low + high)
            .collect();
        assert_eq!(run(&mut gate, &mixed)[4_800..], mixed[4_800..]);
    }

    #[test]
    fn the_lookahead_opens_the_gate_before_the_sound() {
        let mut gate = gate(|gate| gate.lookahead_ms.set_base(5.0));
        let mut input = vec![0.0; 4_800];
        input.extend(sine(1_000.0, 0.5, 4_800).iter().map(|it| it + 0.25));

        let latency = gate.latency_samples();
        let output = run(&mut gate, &input);
        assert_eq!(latency, 240);
        for (index, sample) in output.iter().enumerate().skip(4_800 + latency) {
            assert!((sample - input[index - latency]).abs() < 1.0e-3, "{index}");
        }
    }

    #[test]
    fn the_size_of_the_blocks_changes_nothing() {
        let input: Vec<f32> = [sine(300.0, 0.4, 5_000), sine(300.0, 0.001, 20_000)].concat();
        let whole = run(&mut gate(|_| ()), &input);

        let mut parted = gate(|_| ());
        let pieces: Vec<f32> = input
            .chunks(77)
            .flat_map(|piece| run(&mut parted, piece))
            .collect();
        assert_eq!(pieces, whole);
    }

    #[test]
    fn broken_input_does_not_break_the_gate() {
        let mut gate = gate(|_| ());
        run(&mut gate, &[f32::NAN, f32::INFINITY, 0.5]);

        let tone = sine(1_000.0, 0.5, 9_600);
        assert_eq!(run(&mut gate, &tone)[4_800..], tone[4_800..]);
        assert!(gate.take_meter().level.get() > 0.4);
    }
}
