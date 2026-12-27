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

use crate::helper::{compressor_gain_reduction, knee_overshoot};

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

/// Standard compressor DSP Module with lookahead delay
#[derive(Clone)]
#[karbeat_plugin]
pub struct Compressor {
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
    #[param(id = "ratio", name = "Ratio", default = 1.0, max = 24.0, step = 0.1)]
    pub ratio: f64,
    #[param(
        id = "threshold",
        name = "Threshold",
        default = 0.0,
        min = -80.0,
        max = 24.0,
        step = 0.1
    )]
    pub threshold: Db<f64>,
    #[param(
        id = "delay",
        name = "Delay",
        default = 5,
        min = 0,
        max = 100,
        step = 1
    )]
    pub delay_ms: i32, // Lookahead delay
    #[param(id = "knee", name = "Knee", default = 0.0, max = 24.0, step = 0.1)]
    pub knee: Db<f64>,
    #[param(
        id = "makeup_gain",
        name = "MakeUp Gain",
        default = 0.0,
        max = 24.0,
        step = 0.1
    )]
    pub makeup_gain_db: Db<f64>,
    #[param(id = "wet_mix", name = "Wet Mix", default = 0.0, max = 1.0, step = 0.1)]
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
    envelope_db: Db<f64>,   // Tracks the smoothed gain reduction
    delay_buffer: Vec<f64>, // Ring buffer for lookahead
    delay_index: usize,
}

impl Compressor {
    pub fn prepare(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.envelope_db = Db::UNITY;
        self.update_delay_buffer();
    }

    /// Resizes the delay buffer gracefully if the user changes the delay time
    #[inline(always)]
    fn update_delay_buffer(&mut self) {
        let delay_samples =
            (self.delay_ms.get() as f64 * 0.001 * self.sample_rate).max(0.0) as usize;

        if self.delay_buffer.len() != delay_samples {
            // Using resize prevents completely dropping the backing allocation
            // if the buffer is shrinking, which is safer for the audio thread.
            self.delay_buffer.resize(delay_samples, 0.0);
            if self.delay_index >= delay_samples {
                self.delay_index = 0;
            }
        }
    }

    // WE use f32 because CPAL only accepts f32 as the highest audio buffer stream
    pub fn process_sample(&mut self, input: f32) -> f32 {
        let input_f64 = input as f64;

        // Ensure lookahead buffer matches current automated delay parameter
        self.update_delay_buffer();

        let threshold = self.threshold.get();
        let knee = self.knee.get();
        let ratio = self.ratio.get().max(1.0);
        let attack_ms = self.attack_ms.get().max(1) as f64;
        let release_ms = self.release_ms.get().max(1) as f64;
        let makeup_gain = self.makeup_gain_db.get();
        let wet_mix = self.wet_mix.get();
        let dry_mix = self.dry_mix.get();

        let input_db = detect_level(input_f64);

        let gain_reduction_target_db = compressor_gain_reduction(input_db, threshold, ratio, knee);

        let attack_coef = (-1.0 / (attack_ms * 0.001 * self.sample_rate)).exp();
        let release_coef = (-1.0 / (release_ms * 0.001 * self.sample_rate)).exp();

        if gain_reduction_target_db > self.envelope_db {
            // Attack phase (compressing more)
            self.envelope_db =
                smooth_reduction(self.envelope_db, gain_reduction_target_db, attack_coef);
        } else {
            // Release phase (compressing less)
            self.envelope_db =
                smooth_reduction(self.envelope_db, gain_reduction_target_db, release_coef);
        }

        let delayed_sample = if self.delay_buffer.is_empty() {
            input_f64
        } else {
            let out = self.delay_buffer[self.delay_index];
            self.delay_buffer[self.delay_index] = input_f64;
            self.delay_index = (self.delay_index + 1) % self.delay_buffer.len();
            out
        };

        let linear_gain = (makeup_gain - self.envelope_db).to_linear();
        let out = delayed_sample * dry_mix + delayed_sample * (wet_mix * linear_gain);

        out as f32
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

    /// Resizes the delay buffer gracefully if the user changes the delay time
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
