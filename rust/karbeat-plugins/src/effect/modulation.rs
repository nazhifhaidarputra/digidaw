//! The chorus, flanger, and phaser as plugins. The algorithms are in `karbeat_dsp`; this file
//! connects them to the engine, to the tempo, and to their screens.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "tails are limited to seconds, and screens show single precision"
)]

use std::f32::consts::PI;

use karbeat_dsp::{
    chorus::{Chorus, ChorusSettings},
    flanger::{FLANGER_SWEEP_MS, Flanger, FlangerSettings, MAX_FLANGER_FEEDBACK},
    lfo::{BeatDivision, MAX_SWEEP_HZ},
    phaser::{MAX_PHASER_FEEDBACK, PHASER_OCTAVES, Phaser, PhaserSettings},
};
use karbeat_macros::{auto_param, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::{
    hash::{FNV_OFFSET, hash_str},
    types::{BipolarF32, NormalizedF32},
};

use super::{
    buffers::{copied_output, in_stereo},
    telemetry::TimedTelemetry,
};
use crate::labels::with_labels;

const DEFAULT_SAMPLE_RATE: f32 = 48_000.0;

/// Name the UI asks for the place in the movement by, in turns from 0.0 to 1.0.
const SWEEP: &str = "sweep";

/// Time in which a movement catches up with the song, in seconds.
const CATCH_UP_SECONDS: f64 = 0.2;

/// Share of its level at which a repeating echo counts as gone.
const ECHO_FLOOR: f32 = 0.001;

/// Longest time a plugin keeps running after its input, in seconds.
const LONGEST_TAIL_SECONDS: f32 = 10.0;

/// Time that `seconds` long echoes need to fade, in samples.
fn echo_tail(seconds: f32, feedback: f32, sample_rate: f32) -> u32 {
    let feedback = feedback.abs();
    let echoes = if feedback > ECHO_FLOOR {
        1.0 + ECHO_FLOOR.ln() / feedback.ln()
    } else {
        1.0
    };
    ((seconds * echoes).min(LONGEST_TAIL_SECONDS) * sample_rate).ceil() as u32
}

// =====================================
// Speed
// =====================================

/// How fast the effect moves: in Hz, or once per note length in time with the song.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct SweepRate {
    #[param(id = "sync", name = "Tempo Sync", group = "Sweep", default = false)]
    pub synced: bool,

    #[param(
        id = "division",
        name = "Division",
        group = "Sweep",
        default = BeatDivision::Bar
    )]
    pub division: BeatDivision,

    #[param(
        id = "rate",
        name = "Rate",
        group = "Sweep",
        min = 0.01,
        max = 10.0,
        default = 0.5,
        step = 0.01
    )]
    pub rate_hz: f32,

    /// Whether the next block may jump to the place of the song, because nothing sounds yet.
    fresh: bool,
}

impl Default for SweepRate {
    fn default() -> Self {
        let mut rate = Self::base_default();
        rate.fresh = true;
        rate
    }
}

/// Where a block starts in the movement, and how fast it goes on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sweep {
    phase: f64,
    rate_hz: f32,
}

impl SweepRate {
    fn with_hertz(hertz: f32) -> Self {
        let mut rate = Self::default();
        rate.rate_hz.set_default(hertz);
        rate
    }

    fn reset(&mut self) {
        self.fresh = true;
    }

    /// The movement of the next block after the last one ended at `phase`. While the song plays,
    /// a synced movement follows its position, so the same bar always sounds the same. It runs
    /// faster or slower to get there, because a jump would click.
    fn next(&mut self, phase: f64, context: &ProcessContext) -> Sweep {
        let fresh = std::mem::take(&mut self.fresh);
        if !self.synced.get() {
            return Sweep {
                phase,
                rate_hz: self.rate_hz.get(),
            };
        }

        let beats = self.division.get().beats();
        let hertz = context.bpm / 60.0 / beats;
        let place = (context.beat_position / beats).rem_euclid(1.0);
        let follows = context.is_playing && hertz < f64::from(MAX_SWEEP_HZ);
        if !follows {
            return Sweep {
                phase,
                rate_hz: hertz as f32,
            };
        }
        if fresh {
            return Sweep {
                phase: place,
                rate_hz: hertz as f32,
            };
        }
        // The shorter way round, from half a turn back to half a turn ahead.
        let behind = (place - phase + 0.5).rem_euclid(1.0) - 0.5;
        Sweep {
            phase,
            rate_hz: (hertz + behind / CATCH_UP_SECONDS).max(0.0) as f32,
        }
    }
}

fn show_phase(display: &mut TimedTelemetry, frames: usize, sample_rate: f32, phase: f64) {
    display.advance(frames, sample_rate, |numbers| numbers.fill(phase as f32));
}

// =====================================
// Chorus
// =====================================

/// Adds copies of the sound whose pitch drifts, as in a group of players.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct DigidawChorus {
    #[nested(prefix = "")]
    pub rate: SweepRate,

    #[param(
        id = "depth",
        name = "Depth",
        group = "Sweep",
        min = 0.0,
        max = 1.0,
        default = 0.4,
        step = 0.01
    )]
    pub depth: f32,

    /// How far the movements of the left and right channel are apart.
    #[param(
        id = "stereo",
        name = "Stereo",
        group = "Sweep",
        min = 0.0,
        max = 1.0,
        default = 0.5,
        step = 0.01
    )]
    pub stereo: f32,

    #[param(
        id = "voices",
        name = "Voices",
        group = "Voices",
        min = 1,
        max = 6,
        default = 3,
        step = 1
    )]
    pub voices: i32,

    /// Delay that the voices move around, in milliseconds.
    #[param(
        id = "delay",
        name = "Delay",
        group = "Voices",
        min = 2.0,
        max = 30.0,
        default = 12.0,
        step = 0.1
    )]
    pub delay_ms: f32,

    #[param(
        id = "mix",
        name = "Mix",
        group = "Output",
        min = 0.0,
        max = 1.0,
        default = 0.5,
        step = 0.01
    )]
    pub mix: f32,

    effect: Chorus,
    display: TimedTelemetry,
    sample_rate: f32,
}

impl Default for DigidawChorus {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.rate = SweepRate::with_hertz(0.8);
        plugin.display = TimedTelemetry::new(1);
        plugin.sample_rate = DEFAULT_SAMPLE_RATE;
        plugin
    }
}

impl DigidawChorus {
    fn settings(&self, rate_hz: f32) -> ChorusSettings {
        ChorusSettings {
            rate_hz,
            depth: NormalizedF32::new(self.depth.get()),
            delay_ms: self.delay_ms.get(),
            voices: self.voices.get().max(1) as usize,
            spread: NormalizedF32::new(self.stereo.get()),
            mix: NormalizedF32::new(self.mix.get()),
        }
    }
}

#[auto_param]
impl AudioPlugin for DigidawChorus {
    fn name(&self) -> &str {
        "DigiDAW Chorus"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn get_parameter_specs(&self) -> Vec<ParameterSpec> {
        with_labels(self.auto_get_parameter_specs(FNV_OFFSET, ""))
    }

    fn static_parameter_specs() -> Vec<ParameterSpec> {
        Self::default().get_parameter_specs()
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate.max(1.0);
        self.effect = Chorus::new(self.sample_rate);
        self.rate.reset();
    }

    fn reset(&mut self) {
        self.effect.reset();
        self.rate.reset();
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn tail_samples(&self) -> u32 {
        echo_tail(0.05, 0.0, self.sample_rate)
    }

    fn process(&mut self, buffers: &mut AudioBuffers, context: &ProcessContext) {
        let Some(channels) = copied_output(buffers) else {
            return;
        };
        let sweep = self.rate.next(self.effect.phase(), context);
        self.effect.set_phase(sweep.phase);
        let settings = self.settings(sweep.rate_hz);
        in_stereo(channels, |left, right| {
            self.effect.process(&settings, left, right);
        });

        let frames = channels.first().map_or(0, |channel| channel.len());
        show_phase(
            &mut self.display,
            frames,
            self.sample_rate,
            self.effect.phase(),
        );
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        (name == SWEEP).then(|| self.display.latest())?
    }
}

impl AudioPluginBuilder for DigidawChorus {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DigidawChorus {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str("effect_chorus"),
            id_string: "effect_chorus".to_string(),
            name: "DigiDAW Chorus".to_string(),
            internal_type: "DigidawChorus".to_string(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

// =====================================
// Flanger
// =====================================

/// Mixes the sound with a copy whose short delay moves, which sweeps a row of notches.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct DigidawFlanger {
    #[nested(prefix = "")]
    pub rate: SweepRate,

    #[param(
        id = "depth",
        name = "Depth",
        group = "Sweep",
        min = 0.0,
        max = 1.0,
        default = 0.5,
        step = 0.01
    )]
    pub depth: f32,

    /// How far the movements of the left and right channel are apart.
    #[param(
        id = "stereo",
        name = "Stereo",
        group = "Sweep",
        min = 0.0,
        max = 1.0,
        default = 0.5,
        step = 0.01
    )]
    pub stereo: f32,

    /// Shortest delay of the sweep, in milliseconds.
    #[param(
        id = "delay",
        name = "Delay",
        group = "Comb",
        min = 0.1,
        max = 10.0,
        default = 0.5,
        step = 0.01
    )]
    pub delay_ms: f32,

    /// Share of the copy that goes round again. Negative values swap peaks and notches.
    #[param(
        id = "feedback",
        name = "Feedback",
        group = "Comb",
        min = -1.0,
        max = 1.0,
        default = 0.4,
        step = 0.01
    )]
    pub feedback: f32,

    #[param(
        id = "mix",
        name = "Mix",
        group = "Output",
        min = 0.0,
        max = 1.0,
        default = 1.0,
        step = 0.01
    )]
    pub mix: f32,

    effect: Flanger,
    display: TimedTelemetry,
    sample_rate: f32,
}

impl Default for DigidawFlanger {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.rate = SweepRate::with_hertz(0.2);
        plugin.display = TimedTelemetry::new(1);
        plugin.sample_rate = DEFAULT_SAMPLE_RATE;
        plugin
    }
}

impl DigidawFlanger {
    fn settings(&self, rate_hz: f32) -> FlangerSettings {
        FlangerSettings {
            rate_hz,
            depth: NormalizedF32::new(self.depth.get()),
            delay_ms: self.delay_ms.get(),
            feedback: BipolarF32::new(self.feedback.get()),
            spread: NormalizedF32::new(self.stereo.get()),
            mix: NormalizedF32::new(self.mix.get()),
        }
    }
}

#[auto_param]
impl AudioPlugin for DigidawFlanger {
    fn name(&self) -> &str {
        "DigiDAW Flanger"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn get_parameter_specs(&self) -> Vec<ParameterSpec> {
        with_labels(self.auto_get_parameter_specs(FNV_OFFSET, ""))
    }

    fn static_parameter_specs() -> Vec<ParameterSpec> {
        Self::default().get_parameter_specs()
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate.max(1.0);
        self.effect = Flanger::new(self.sample_rate);
        self.rate.reset();
    }

    fn reset(&mut self) {
        self.effect.reset();
        self.rate.reset();
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn tail_samples(&self) -> u32 {
        let longest_ms = self.delay_ms.get() + FLANGER_SWEEP_MS * self.depth.get();
        let feedback = MAX_FLANGER_FEEDBACK * self.feedback.get();
        echo_tail(longest_ms / 1_000.0, feedback, self.sample_rate)
    }

    fn process(&mut self, buffers: &mut AudioBuffers, context: &ProcessContext) {
        let Some(channels) = copied_output(buffers) else {
            return;
        };
        let sweep = self.rate.next(self.effect.phase(), context);
        self.effect.set_phase(sweep.phase);
        let settings = self.settings(sweep.rate_hz);
        in_stereo(channels, |left, right| {
            self.effect.process(&settings, left, right);
        });

        let frames = channels.first().map_or(0, |channel| channel.len());
        show_phase(
            &mut self.display,
            frames,
            self.sample_rate,
            self.effect.phase(),
        );
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        (name == SWEEP).then(|| self.display.latest())?
    }
}

impl AudioPluginBuilder for DigidawFlanger {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DigidawFlanger {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str("effect_flanger"),
            id_string: "effect_flanger".to_string(),
            name: "DigiDAW Flanger".to_string(),
            internal_type: "DigidawFlanger".to_string(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

// =====================================
// Phaser
// =====================================

/// Mixes the sound with a copy whose phase is turned, which sweeps one notch per two stages.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct DigidawPhaser {
    #[nested(prefix = "")]
    pub rate: SweepRate,

    #[param(
        id = "depth",
        name = "Depth",
        group = "Sweep",
        min = 0.0,
        max = 1.0,
        default = 0.5,
        step = 0.01
    )]
    pub depth: f32,

    /// How far the movements of the left and right channel are apart.
    #[param(
        id = "stereo",
        name = "Stereo",
        group = "Sweep",
        min = 0.0,
        max = 1.0,
        default = 0.5,
        step = 0.01
    )]
    pub stereo: f32,

    #[param(
        id = "stages",
        name = "Stages",
        group = "Notches",
        min = 2,
        max = 12,
        default = 6,
        step = 2
    )]
    pub stages: i32,

    /// Frequency that the notches move around.
    #[param(
        id = "centre",
        name = "Centre",
        group = "Notches",
        min = 50.0,
        max = 10000.0,
        default = 800.0,
        step = 1.0
    )]
    pub centre_hz: f32,

    /// Share of the copy that goes round again, which sharpens the peaks between the notches.
    #[param(
        id = "feedback",
        name = "Feedback",
        group = "Notches",
        min = -1.0,
        max = 1.0,
        default = 0.3,
        step = 0.01
    )]
    pub feedback: f32,

    #[param(
        id = "mix",
        name = "Mix",
        group = "Output",
        min = 0.0,
        max = 1.0,
        default = 1.0,
        step = 0.01
    )]
    pub mix: f32,

    effect: Phaser,
    display: TimedTelemetry,
    sample_rate: f32,
}

impl Default for DigidawPhaser {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.rate = SweepRate::with_hertz(0.4);
        plugin.display = TimedTelemetry::new(1);
        plugin.sample_rate = DEFAULT_SAMPLE_RATE;
        plugin
    }
}

impl DigidawPhaser {
    /// Automation can land on an odd number, which would leave half a notch.
    fn even_stages(&self) -> i32 {
        (self.stages.get() / 2).max(1) * 2
    }

    fn settings(&self, rate_hz: f32) -> PhaserSettings {
        PhaserSettings {
            stages: self.even_stages() as usize,
            rate_hz,
            centre_hz: self.centre_hz.get(),
            depth: NormalizedF32::new(self.depth.get()),
            feedback: BipolarF32::new(self.feedback.get()),
            spread: NormalizedF32::new(self.stereo.get()),
            mix: NormalizedF32::new(self.mix.get()),
        }
    }
}

#[auto_param]
impl AudioPlugin for DigidawPhaser {
    fn name(&self) -> &str {
        "DigiDAW Phaser"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn get_parameter_specs(&self) -> Vec<ParameterSpec> {
        with_labels(self.auto_get_parameter_specs(FNV_OFFSET, ""))
    }

    fn static_parameter_specs() -> Vec<ParameterSpec> {
        Self::default().get_parameter_specs()
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate.max(1.0);
        self.effect = Phaser::new(self.sample_rate);
        self.rate.reset();
    }

    fn reset(&mut self) {
        self.effect.reset();
        self.rate.reset();
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn tail_samples(&self) -> u32 {
        // A stage holds low sounds back for this long.
        let lowest = self.centre_hz.get() * (-PHASER_OCTAVES * self.depth.get()).exp2();
        let stage = 1.0 / (PI * lowest.max(20.0));
        let feedback = MAX_PHASER_FEEDBACK * self.feedback.get();
        echo_tail(
            stage * self.even_stages() as f32,
            feedback,
            self.sample_rate,
        )
    }

    fn process(&mut self, buffers: &mut AudioBuffers, context: &ProcessContext) {
        let Some(channels) = copied_output(buffers) else {
            return;
        };
        let sweep = self.rate.next(self.effect.phase(), context);
        self.effect.set_phase(sweep.phase);
        let settings = self.settings(sweep.rate_hz);
        in_stereo(channels, |left, right| {
            self.effect.process(&settings, left, right);
        });

        let frames = channels.first().map_or(0, |channel| channel.len());
        show_phase(
            &mut self.display,
            frames,
            self.sample_rate,
            self.effect.phase(),
        );
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        (name == SWEEP).then(|| self.display.latest())?
    }
}

impl AudioPluginBuilder for DigidawPhaser {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DigidawPhaser {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str("effect_phaser"),
            id_string: "effect_phaser".to_string(),
            name: "DigiDAW Phaser".to_string(),
            internal_type: "DigidawPhaser".to_string(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effect::test_support::{
        SAMPLE_RATE, assert_parameters_are_saved, context, noise, play, set, telemetry,
    };

    fn plugins() -> [Box<dyn AudioPlugin>; 3] {
        [
            Box::new(DigidawChorus::default()),
            Box::new(DigidawFlanger::default()),
            Box::new(DigidawPhaser::default()),
        ]
    }

    #[test]
    fn effects_change_the_sound_in_stereo_and_mono() {
        for mut plugin in plugins() {
            plugin.prepare(SAMPLE_RATE, 512);
            let input = noise(1, 9_600);
            let output = play(plugin.as_mut(), &[input.clone(), input.clone()], 512);
            assert_ne!(output[0], input, "{}", plugin.name());
            // The channels move apart.
            assert_ne!(output[0], output[1], "{}", plugin.name());

            plugin.reset();
            let mono = play(plugin.as_mut(), &[input], 512);
            assert_eq!(mono[0], output[0], "{}", plugin.name());
        }
    }

    #[test]
    fn a_mix_of_zero_is_the_dry_sound() {
        for mut plugin in plugins() {
            set(plugin.as_mut(), "mix", 0.0);
            let input = [noise(1, 4_800), noise(2, 4_800)];
            assert_eq!(play(plugin.as_mut(), &input, 512), input);
        }
    }

    #[test]
    fn tails_last_until_the_sound_is_gone() {
        for mut plugin in plugins() {
            plugin.prepare(SAMPLE_RATE, 512);
            if plugin.name() != "DigiDAW Chorus" {
                set(plugin.as_mut(), "feedback", 1.0);
            }
            let loud = noise(1, 4_800);
            play(plugin.as_mut(), &[loud.clone(), loud], 512);
            let tail = plugin.tail_samples() as usize;
            let silence = vec![0.0; tail + 480];
            let output = play(plugin.as_mut(), &[silence.clone(), silence], 512);
            let left = output[0][tail..]
                .iter()
                .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
            assert!(left < 0.01, "{} still sounds at {left}", plugin.name());
        }
    }

    #[test]
    fn a_synced_sweep_follows_the_song() {
        let mut rate = SweepRate::default();
        rate.synced.set_base(true);
        rate.division.set_base(BeatDivision::Bar);
        // One bar at 120 BPM takes two seconds.
        let mut song = context();
        song.beat_position = 5.0;
        let start = Sweep {
            phase: 0.25,
            rate_hz: 0.5,
        };
        assert_eq!(rate.next(0.9, &song), start);

        // It is late after that, so it speeds up, the short way round.
        let late = rate.next(0.15, &song);
        assert!((late.phase - 0.15).abs() < 1.0e-9 && late.rate_hz > 0.5);
        let early = rate.next(0.3, &song);
        assert!(early.rate_hz < 0.5);

        // Without the song it goes on at the same speed.
        song.is_playing = false;
        assert_eq!(
            rate.next(0.9, &song),
            Sweep {
                phase: 0.9,
                rate_hz: 0.5
            }
        );
    }

    #[test]
    fn screens_get_the_place_in_the_movement() {
        for mut plugin in plugins() {
            plugin.prepare(SAMPLE_RATE, 480);
            set(plugin.as_mut(), "rate", 5.0);
            play(plugin.as_mut(), &[vec![0.0; 2_400], vec![0.0; 2_400]], 480);
            let phase = telemetry(plugin.as_ref(), SWEEP);
            assert_eq!(phase.len(), 1);
            assert!(phase[0] > 0.1 && phase[0] < 0.3, "{phase:?}");
        }
    }

    #[test]
    fn every_parameter_is_saved() {
        for (mut plugin, mut new) in plugins().into_iter().zip(plugins()) {
            assert_parameters_are_saved(plugin.as_mut(), new.as_mut());
        }
    }
}
