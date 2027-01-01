//! karbeat-dsp/comppressor.rs
//!
//! DSP module for commonly used compressor
//! as a component or building block for
//! DSP implementation

#![allow(
    clippy::as_conversions,
    reason = "compressor sample-domain conversions intentionally narrow bounded DSP values"
)]

use karbeat_macros::{EnumParam, karbeat_plugin};
use karbeat_plugin_types::{Db, Linear};
use serde::{Deserialize, Serialize};

use crate::{
    frame::{CHUNK, Frame, load_frames, store_frames},
    helper::{compressor_gain_reduction, knee_overshoot},
};

mod gain;
mod gate;
mod multiband;
mod ott;

pub use gain::{CompressorMix, CompressorSettings, GainMeter, MAX_LOOKAHEAD_MS};
pub use gate::NoiseGate;
pub use multiband::{CompressorBand, Crossovers, MultibandCompressor, SplitFrequency};
pub use ott::{OttAmount, OttBand, OttCompressor};

use gain::{GainCurve, GainFollower, Lookahead, samples_of};

/// Level the detectors read silence as.
const DETECTOR_FLOOR: Db<f64> = Db::new(-120.0);

/// Peak level of one detector sample.
#[inline(always)]
fn detect_level(sample: f64) -> Db<f64> {
    Linear::new(sample.abs()).to_db(DETECTOR_FLOOR)
}

/// Moves a gain reduction towards `target`, keeping `coefficient` of the old one.
#[inline(always)]
fn smooth_reduction(current: Db<f64>, target: Db<f64>, coefficient: f64) -> Db<f64> {
    current * coefficient + target * (1.0 - coefficient)
}

/// Turns down what is louder than the threshold, the same amount in every channel.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct Compressor {
    #[nested(prefix = "")]
    pub settings: CompressorSettings,

    /// How far the gain runs ahead of the audio.
    #[param(
        id = "lookahead",
        name = "Lookahead",
        group = "Compressor",
        default = 0.0,
        min = 0.0,
        max = 20.0,
        step = 0.1
    )]
    pub lookahead_ms: f64,

    #[nested(prefix = "")]
    pub mix: CompressorMix,

    sample_rate: f64,
    follower: GainFollower,
    lookahead: Lookahead,
}

impl Default for Compressor {
    fn default() -> Self {
        let mut compressor = Self::base_default();
        compressor.prepare(48_000.0);
        compressor
    }
}

impl Compressor {
    /// Reserves the memory for a sample rate. Not for the audio thread.
    pub fn prepare(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.mix.prepare(sample_rate);
        self.follower.prepare(sample_rate);
        self.lookahead.prepare(sample_rate);
        self.settle_parameters();
    }

    /// Forgets the audio and the gain reduction, without allocating.
    pub fn reset(&mut self) {
        self.follower.reset();
        self.lookahead.reset();
    }

    pub fn settle_parameters(&mut self) {
        self.mix.settle();
        self.follower
            .settle(&GainCurve::new(&self.settings, self.sample_rate));
    }

    pub fn latency_samples(&self) -> usize {
        samples_of(self.lookahead_ms.get(), self.sample_rate)
    }

    /// Samples until the audio in the lookahead has left and the gain is back to normal.
    pub fn tail_samples(&self) -> usize {
        self.latency_samples()
            + samples_of(self.settings.settling_seconds() * 1_000.0, self.sample_rate)
    }

    /// Reads the meter and starts it over.
    pub fn take_meter(&mut self) -> GainMeter {
        self.follower.take_meter()
    }

    /// Compresses `channels`, up to four of equal length, in place.
    #[allow(
        clippy::arithmetic_side_effects,
        clippy::indexing_slicing,
        reason = "a chunk is never longer than its buffers"
    )]
    pub fn process(&mut self, channels: &mut [&mut [f32]]) {
        let total = channels
            .iter()
            .map(|channel| channel.len())
            .min()
            .unwrap_or(0);
        let curve = GainCurve::new(&self.settings, self.sample_rate);
        self.lookahead.set_delay(self.latency_samples());

        let mut audio = [Frame::ZERO; CHUNK];
        for start in (0..total).step_by(CHUNK) {
            let audio = &mut audio[..CHUNK.min(total - start)];
            load_frames(channels, start, audio);

            let gains = self.follower.gains(&curve, audio);
            let (wet, dry) = self.mix.next(audio.len());
            self.lookahead.process(audio);

            for (index, frame) in audio.iter_mut().enumerate() {
                *frame *= Frame::splat(dry[index] + wet[index] * gains[index]);
            }
            store_frames(audio, channels, start);
        }
    }
}

/// Sidechain compressor DSP Module.
/// Listens to an auxiliary sidechain input to duck the main input.
#[derive(Clone)]
#[karbeat_plugin]
pub struct SidechainCompressor {
    #[param(
        id = "attack",
        name = "Attack",
        default = 5,
        min = 1,
        max = 1000,
        step = 1
    )]
    pub attack_ms: i32,

    #[param(
        id = "release",
        name = "Release",
        default = 5,
        min = 1,
        max = 1000,
        step = 1
    )]
    pub release_ms: i32,

    #[param(
        id = "ratio",
        name = "Ratio",
        default = 4.0,
        min = 1.0,
        max = 24.0,
        step = 0.1
    )]
    pub ratio: f64,

    #[param(id = "threshold", name = "Threshold", default = -18.0, min = -60.0, max = 0.0, step = 0.1)]
    pub threshold: Db<f64>,

    #[param(
        id = "delay",
        name = "Delay",
        default = 0,
        min = 0,
        max = 100,
        step = 1
    )]
    pub delay_ms: i32, // Lookahead delay applied to the MAIN input

    #[param(
        id = "knee",
        name = "Knee",
        default = 6.0,
        min = 0.0,
        max = 24.0,
        step = 0.1
    )]
    pub knee: Db<f64>,

    #[param(
        id = "makeup_gain",
        name = "MakeUp Gain",
        default = 0.0,
        min = -24.0,
        max = 24.0,
        step = 0.1,
    )]
    pub makeup_gain_db: Db<f64>,

    #[param(
        id = "wet_mix",
        name = "Wet Mix",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub wet_mix: Linear<f64>,

    #[param(
        id = "dry_mix",
        name = "Dry mix",
        default = 0.0,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub dry_mix: Linear<f64>,

    sample_rate: f64,
    envelope_db: Db<f64>,   // Tracks the smoothed gain reduction
    delay_buffer: Vec<f64>, // Ring buffer for lookahead (stores main input)
    delay_index: usize,
    delay_samples: usize,
    cached_attack_ms: i32,
    cached_release_ms: i32,
    cached_delay_ms: i32,
    attack_coefficient: f64,
    release_coefficient: f64,
}

impl Default for SidechainCompressor {
    fn default() -> Self {
        Self::base_default()
    }
}

impl SidechainCompressor {
    pub fn prepare(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.envelope_db = Db::UNITY;
        self.cached_attack_ms = 0;
        self.cached_release_ms = 0;
        self.cached_delay_ms = -1;
        self.delay_samples = 0;
        self.delay_buffer
            .resize((sample_rate * 0.1).ceil() as usize, 0.0);
        self.refresh_configuration();
    }

    #[inline(always)]
    fn refresh_configuration(&mut self) {
        let attack_ms = self.attack_ms.get().max(1);
        if attack_ms != self.cached_attack_ms {
            self.cached_attack_ms = attack_ms;
            self.attack_coefficient =
                (-1.0 / (f64::from(attack_ms) * 0.001 * self.sample_rate)).exp();
        }
        let release_ms = self.release_ms.get().max(1);
        if release_ms != self.cached_release_ms {
            self.cached_release_ms = release_ms;
            self.release_coefficient =
                (-1.0 / (f64::from(release_ms) * 0.001 * self.sample_rate)).exp();
        }
        let delay_ms = self.delay_ms.get().max(0);
        if delay_ms != self.cached_delay_ms {
            self.cached_delay_ms = delay_ms;
            let delay_samples = (f64::from(delay_ms) * 0.001 * self.sample_rate).max(0.0) as usize;
            if delay_samples > self.delay_samples {
                self.delay_buffer[self.delay_samples..delay_samples].fill(0.0);
            }
            self.delay_samples = delay_samples;
            if self.delay_index >= delay_samples {
                self.delay_index = 0;
            }
        }
    }

    /// Processes a single sample using an external sidechain signal to drive the envelope.
    pub fn process_sample(&mut self, main_input: f32, sidechain_input: f32) -> f32 {
        let main_f64 = main_input as f64;
        let sc_f64 = sidechain_input as f64;

        self.refresh_configuration();

        let threshold = self.threshold.get();
        let knee = self.knee.get();
        let ratio = self.ratio.get().max(1.0);
        let makeup_gain = self.makeup_gain_db.get();
        let wet_mix = self.wet_mix.get();
        let dry_mix = self.dry_mix.get();

        // Level Detection (Peak) -> DRIVEN BY SIDECHAIN INPUT
        let sc_db = detect_level(sc_f64);

        // Gain Computer (Soft Knee)
        let gain_reduction_target_db = compressor_gain_reduction(sc_db, threshold, ratio, knee);

        // Envelope Smoothing (Ballistics)
        if gain_reduction_target_db > self.envelope_db {
            // Attack phase (compressing more)
            self.envelope_db = smooth_reduction(
                self.envelope_db,
                gain_reduction_target_db,
                self.attack_coefficient,
            );
        } else {
            // Release phase (compressing less)
            self.envelope_db = smooth_reduction(
                self.envelope_db,
                gain_reduction_target_db,
                self.release_coefficient,
            );
        }

        // Lookahead Delay Line -> APPLIED TO MAIN INPUT
        let delayed_main_sample = if self.delay_samples == 0 {
            main_f64
        } else {
            let out = self.delay_buffer[self.delay_index];
            self.delay_buffer[self.delay_index] = main_f64;
            self.delay_index = (self.delay_index + 1) % self.delay_samples;
            out
        };

        // Parallel dry/wet mix. With the defaults (dry = 0, wet = 1), a
        // silent sidechain is transparent instead of doubling the signal.
        let linear_gain = (makeup_gain - self.envelope_db).to_linear();
        let dry_signal = delayed_main_sample * dry_mix;
        let wet_signal = delayed_main_sample * linear_gain * wet_mix;
        let out = dry_signal + wet_signal;

        out as f32
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, EnumParam, Deserialize, Serialize)]
pub enum DynamicsMode {
    #[default]
    Compressor = 0,
    DownwardExpander = 1,
    NoiseGate = 2,
}

/// Unified Dynamics DSP Module with lookahead delay
#[derive(Clone)]
#[karbeat_plugin]
pub struct DynamicsProcessor {
    #[param(id = "mode", name = "Mode", default = 0.0)]
    pub mode: DynamicsMode,
    #[param(
        id = "attack",
        name = "Attack",
        default = 5,
        min = 1,
        max = 1000,
        step = 1
    )]
    pub attack_ms: i32,
    #[param(
        id = "release",
        name = "Release",
        default = 100,
        min = 1,
        max = 2000,
        step = 1
    )]
    pub release_ms: i32,
    #[param(
        id = "ratio",
        name = "Ratio",
        default = 4.0,
        min = 1.0,
        max = 100.0,
        step = 0.1
    )]
    pub ratio: f64,
    #[param(id = "threshold", name = "Threshold", default = 0.0, min = -80.0, max = 24.0, step = 0.1)]
    pub threshold: Db<f64>,
    #[param(
        id = "delay",
        name = "Delay",
        default = 0,
        min = 0,
        max = 100,
        step = 1
    )]
    pub delay_ms: i32, // Lookahead delay applied to the MAIN input
    #[param(
        id = "knee",
        name = "Knee",
        default = 6.0,
        min = 0.0,
        max = 24.0,
        step = 0.1
    )]
    pub knee: Db<f64>,
    #[param(id = "makeup_gain", name = "MakeUp Gain", default = 0.0, min = -24.0, max = 24.0, step = 0.1)]
    pub makeup_gain_db: Db<f64>,
    #[param(
        id = "wet_mix",
        name = "Wet Mix",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub wet_mix: Linear<f64>,

    #[param(
        id = "dry_mix",
        name = "Dry mix",
        default = 1.0,
        min = 0.0,
        max = 1.0,
        step = 0.01
    )]
    pub dry_mix: Linear<f64>,

    sample_rate: f64,
    envelope_db: Db<f64>, // Tracks the smoothed gain reduction (positive value = reduction)
    delay_buffer: Vec<f64>, // Ring buffer for lookahead (stores main input)
    delay_index: usize,
}

impl DynamicsProcessor {
    pub fn prepare(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.envelope_db = Db::UNITY;
        self.update_delay_buffer();
    }

    /// Resizes the delay buffer when the user changes the delay time
    #[inline(always)]
    fn update_delay_buffer(&mut self) {
        let delay_samples =
            (self.delay_ms.get() as f64 * 0.001 * self.sample_rate).max(0.0) as usize;

        if self.delay_buffer.len() != delay_samples {
            self.delay_buffer.resize(delay_samples, 0.0);
            if self.delay_index >= delay_samples {
                self.delay_index = 0;
            }
        }
    }

    /// Processes a single sample.
    /// - For standard dynamics: pass the same audio to `main_input` and `detector_input`.
    /// - For sidechain dynamics: pass the sidechain signal to `detector_input`.
    pub fn process_sample(&mut self, main_input: f32, detector_input: f32) -> f32 {
        let main_f64 = main_input as f64;
        let det_f64 = detector_input as f64;

        self.update_delay_buffer();

        let threshold = self.threshold.get();
        let knee = self.knee.get();
        let ratio = self.ratio.get().max(1.0);
        let attack_ms = self.attack_ms.get().max(1) as f64;
        let release_ms = self.release_ms.get().max(1) as f64;
        let makeup_gain = self.makeup_gain_db.get();
        let wet_mix = self.wet_mix.get();
        let dry_mix = self.dry_mix.get();
        let mode = self.mode.get();

        // Level Detection (Peak)
        let det_db = detect_level(det_f64);

        // Gain Computer
        let gain_reduction_target_db = match mode {
            DynamicsMode::Compressor => compressor_gain_reduction(det_db, threshold, ratio, knee),
            // Ratio 2.0 pushes each dB below the threshold down an EXTRA 1 dB.
            DynamicsMode::DownwardExpander => {
                knee_overshoot(threshold - det_db, knee) * (ratio - 1.0)
            }
            // A gate is basically an expander with a massive ratio (e.g., 100:1)
            DynamicsMode::NoiseGate => knee_overshoot(threshold - det_db, knee) * 100.0,
        };

        // Envelope Smoothing (Ballistics)
        let attack_coef = (-1.0 / (attack_ms * 0.001 * self.sample_rate)).exp();
        let release_coef = (-1.0 / (release_ms * 0.001 * self.sample_rate)).exp();

        if gain_reduction_target_db > self.envelope_db {
            // Attack phase: The envelope is catching up to a higher reduction target
            self.envelope_db =
                smooth_reduction(self.envelope_db, gain_reduction_target_db, attack_coef);
        } else {
            // Release phase: The envelope is dropping back down to a lower reduction target
            self.envelope_db =
                smooth_reduction(self.envelope_db, gain_reduction_target_db, release_coef);
        }

        // Lookahead Delay Line (Applied ONLY to the main signal)
        let delayed_main_sample = if self.delay_buffer.is_empty() {
            main_f64
        } else {
            let out = self.delay_buffer[self.delay_index];
            self.delay_buffer[self.delay_index] = main_f64;
            self.delay_index = (self.delay_index + 1) % self.delay_buffer.len();
            out
        };

        let linear_gain = (makeup_gain - self.envelope_db).to_linear();
        let out = delayed_main_sample * dry_mix + delayed_main_sample * (wet_mix * linear_gain);

        out as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_RATE: f64 = 48_000.0;

    fn compressor(ratio: f64, attack_ms: f64) -> Compressor {
        let mut compressor = Compressor::default();
        compressor.settings.threshold.set_base(Db::new(-20.0));
        compressor.settings.knee.set_base(Db::UNITY);
        compressor.settings.ratio.set_base(ratio);
        compressor.settings.attack_ms.set_base(attack_ms);
        compressor
    }

    /// Runs a constant level, which every sample reads as its peak.
    fn hold(compressor: &mut Compressor, level: Db<f64>, samples: usize) -> Vec<f64> {
        let amplitude = level.to_linear().get() as f32;
        let mut channel = vec![amplitude; samples];
        compressor.process(&mut [&mut channel]);

        channel
            .iter()
            .map(|sample| Linear::new(f64::from(*sample)).to_db(DETECTOR_FLOOR).get())
            .collect()
    }

    #[test]
    fn the_output_settles_at_the_level_the_ratio_gives() {
        // 20 dB over the threshold at 4:1 leaves 5 dB over.
        let output = hold(&mut compressor(4.0, 1.0), Db::UNITY, 4_800);
        assert!((output[4_799] + 15.0).abs() < 0.01, "{}", output[4_799]);

        let quiet = hold(&mut compressor(4.0, 1.0), Db::new(-30.0), 4_800);
        assert!((quiet[4_799] + 30.0).abs() < 0.001);
    }

    #[test]
    fn attack_and_release_take_their_time() {
        let mut compressor = compressor(4.0, 10.0);
        compressor.settings.release_ms.set_base(100.0);

        // After its time, an exponential has covered 63 % of the way: 9.48 of 15 dB.
        let attack = hold(&mut compressor, Db::UNITY, 48_000);
        assert!((attack[479] + 9.48).abs() < 0.02, "{}", attack[479]);

        let release = hold(&mut compressor, Db::new(-40.0), 4_800);
        let expected = -40.0 - 15.0 * (-1.0_f64).exp();
        assert!((release[4_799] - expected).abs() < 0.02);
    }

    #[test]
    fn the_louder_channel_turns_down_both() {
        let mut left = vec![1.0; 4_800];
        let mut right = vec![0.01; 4_800];
        compressor(4.0, 1.0).process(&mut [&mut left, &mut right]);

        assert!((left[4_799] / right[4_799] - 100.0).abs() < 0.01);
        assert!(right[4_799] < 0.002);
    }

    #[test]
    fn lookahead_lowers_the_gain_before_the_hit() {
        let hit = |lookahead_ms: f64| {
            let mut compressor = compressor(20.0, 0.5);
            compressor.lookahead_ms.set_base(lookahead_ms);
            let mut audio = vec![0.0; 960];
            audio[480..].fill(1.0);
            compressor.process(&mut [&mut audio]);

            assert_eq!(audio[479 + compressor.latency_samples()], 0.0);
            audio[480 + compressor.latency_samples()]
        };

        assert!(hit(0.0) > 0.8);
        assert!(hit(5.0) < 0.12);
    }

    #[test]
    fn the_block_size_does_not_change_the_output() {
        let audio: Vec<f32> = (0..9_600)
            .map(|index| {
                let swell = if index % 2_400 < 700 { 0.9 } else { 0.05 };
                (index as f32 * 0.05).sin() * swell
            })
            .collect();

        let render = |block: usize| {
            let mut single = Compressor::default();
            single.lookahead_ms.set_base(1.3);
            let mut multiband = MultibandCompressor::default();
            multiband.crossovers.band_count.set_base(6);
            multiband.settle_parameters();
            // Both start with something that glides.
            single.settings.makeup.set_base(Db::new(6.0));
            multiband.crossovers.splits[1].hertz.set_base(900.0);

            let mut compressed = audio.clone();
            let mut split = audio.clone();
            for (compressed, split) in compressed.chunks_mut(block).zip(split.chunks_mut(block)) {
                single.process(&mut [compressed]);
                multiband.process(&mut [split]);
            }
            (compressed, split)
        };

        let whole = render(audio.len());
        for block in [1, 7, 64, 100] {
            assert!(render(block) == whole, "blocks of {block}");
        }
    }

    #[test]
    fn wet_and_dry_add_up() {
        let mut compressor = compressor(4.0, 1.0);
        compressor.mix.dry.set_base(Linear::UNITY);
        compressor.mix.wet.set_base(Linear::SILENCE);
        compressor.prepare(SAMPLE_RATE);

        let output = hold(&mut compressor, Db::UNITY, 960);
        assert!(output.iter().all(|level| level.abs() < 1.0e-6));
    }
}
