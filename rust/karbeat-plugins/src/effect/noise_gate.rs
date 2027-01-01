//! The noise gate as a plugin. The algorithm is in `karbeat_dsp::compressor`.

#![allow(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "sample counts of a few seconds fit every integer type"
)]

use karbeat_dsp::compressor::NoiseGate;
use karbeat_macros::{auto_param, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::hash::hash_str;

use super::{
    buffers::copied_output,
    telemetry::{GainMeters, METERS},
};

/// Registry identifier string of the noise gate.
pub const NOISE_GATE_ID: &str = "effect_noise_gate";

/// Turns the signal down while it is quiet.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct DigidawNoiseGate {
    #[nested(prefix = "")]
    pub gate: NoiseGate,

    meters: GainMeters<1>,
    sample_rate: f32,
    reported_latency: u32,
}

impl Default for DigidawNoiseGate {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.sample_rate = 48_000.0;
        plugin
    }
}

#[auto_param]
impl AudioPlugin for DigidawNoiseGate {
    fn name(&self) -> &str {
        "DigiDAW Noise Gate"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate;
        self.gate.prepare(f64::from(sample_rate));
        self.reported_latency = self.latency_samples();
    }

    fn settle_parameters(&mut self) {
        self.gate.settle_parameters();
    }

    fn reset(&mut self) {
        self.gate.reset();
        self.meters.clear();
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn latency_samples(&self) -> u32 {
        self.gate.latency_samples() as u32
    }

    fn has_latency_changed(&mut self) -> bool {
        let latency = self.latency_samples();
        let changed = latency != self.reported_latency;
        self.reported_latency = latency;
        changed
    }

    /// Keeps the plugin running until the gate is closed.
    fn tail_samples(&self) -> u32 {
        self.gate.tail_samples() as u32
    }

    fn process(&mut self, buffers: &mut AudioBuffers, _context: &ProcessContext) {
        let Some(channels) = copied_output(buffers) else {
            return;
        };
        self.gate.process(channels);

        let frames = channels.first().map_or(0, |channel| channel.len());
        self.meters
            .advance(frames, self.sample_rate, |_| self.gate.take_meter());
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        (name == METERS).then(|| self.meters.latest())?
    }
}

impl AudioPluginBuilder for DigidawNoiseGate {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DigidawNoiseGate {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str(NOISE_GATE_ID),
            id_string: NOISE_GATE_ID.to_owned(),
            name: "DigiDAW Noise Gate".to_owned(),
            internal_type: "DigidawNoiseGate".to_owned(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effect::test_support::{
        SAMPLE_RATE, assert_parameters_are_saved, noise, play, set, telemetry,
    };

    fn at_level(level: f32) -> [Vec<f32>; 2] {
        [noise(1, 48_000), noise(2, 48_000)].map(|it| it.iter().map(|it| it * level).collect())
    }

    #[test]
    fn the_meters_show_how_far_the_gate_is_closed() {
        let mut plugin = DigidawNoiseGate::default();
        set(&mut plugin, "range", 30.0);
        play(&mut plugin, &at_level(0.5), 512);
        let meters = telemetry(&plugin, METERS);
        assert!(meters[0] > -7.0 && meters[1] == 0.0, "{meters:?}");

        play(&mut plugin, &at_level(0.001), 512);
        let meters = telemetry(&plugin, METERS);
        assert!(
            meters[0] < -59.0 && (meters[1] - 30.0).abs() < 0.1,
            "{meters:?}"
        );
    }

    #[test]
    fn a_new_lookahead_is_reported_once() {
        let mut plugin = DigidawNoiseGate::default();
        plugin.prepare(SAMPLE_RATE, 512);
        let tail = plugin.tail_samples();
        set(&mut plugin, "lookahead", 5.0);

        assert_eq!(plugin.latency_samples(), 240);
        assert!(plugin.has_latency_changed());
        assert!(!plugin.has_latency_changed());
        assert_eq!(plugin.tail_samples(), tail + 240);
    }

    #[test]
    fn every_parameter_is_saved() {
        assert_parameters_are_saved(
            &mut DigidawNoiseGate::default(),
            &mut DigidawNoiseGate::default(),
        );
    }
}
