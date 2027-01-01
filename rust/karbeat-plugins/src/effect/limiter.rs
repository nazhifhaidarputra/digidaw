//! The limiter as a plugin. The algorithm is in `karbeat_dsp::limiter`; this file connects it to
//! the engine and to its meter.

#![allow(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "sample counts of a few seconds fit every integer type"
)]

use karbeat_dsp::limiter::Limiter;
use karbeat_macros::{auto_param, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::hash::hash_str;

use super::{
    buffers::{copied_output, in_stereo},
    telemetry::{GainMeters, METERS},
};

const DEFAULT_SAMPLE_RATE: f32 = 48_000.0;

/// Keeps every sample below a ceiling.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct DigidawLimiter {
    #[nested(prefix = "")]
    pub limiter: Limiter,

    meters: GainMeters<1>,
    sample_rate: f32,
    reported_latency: u32,
}

impl Default for DigidawLimiter {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.sample_rate = DEFAULT_SAMPLE_RATE;
        plugin.reported_latency = plugin.latency_samples();
        plugin
    }
}

#[auto_param]
impl AudioPlugin for DigidawLimiter {
    fn name(&self) -> &str {
        "DigiDAW Limiter"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate.max(1.0);
        self.limiter.prepare(f64::from(self.sample_rate));
        self.reported_latency = self.latency_samples();
    }

    fn settle_parameters(&mut self) {
        self.limiter.settle_parameters();
    }

    fn reset(&mut self) {
        self.limiter.reset();
        self.meters.clear();
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn latency_samples(&self) -> u32 {
        self.limiter.latency_samples() as u32
    }

    fn has_latency_changed(&mut self) -> bool {
        let latency = self.latency_samples();
        let changed = latency != self.reported_latency;
        self.reported_latency = latency;
        changed
    }

    fn tail_samples(&self) -> u32 {
        self.limiter.tail_samples() as u32
    }

    fn process(&mut self, buffers: &mut AudioBuffers, _context: &ProcessContext) {
        let Some(channels) = copied_output(buffers) else {
            return;
        };
        in_stereo(channels, |left, right| self.limiter.process(left, right));

        let frames = channels.first().map_or(0, |channel| channel.len());
        self.meters
            .advance(frames, self.sample_rate, |_| self.limiter.take_meter());
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        (name == METERS).then(|| self.meters.latest())?
    }
}

impl AudioPluginBuilder for DigidawLimiter {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DigidawLimiter {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str("effect_limiter"),
            id_string: "effect_limiter".to_string(),
            name: "DigiDAW Limiter".to_string(),
            internal_type: "DigidawLimiter".to_string(),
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

    #[test]
    fn one_and_two_channels_stay_below_the_ceiling_at_any_block_size() {
        let ceiling = Db::new(-6.0_f64).to_linear().get() as f32;
        let mut results = Vec::new();

        for block in [64, 480, 4_800] {
            let mut plugin = DigidawLimiter::default();
            plugin.prepare(SAMPLE_RATE, block);
            set(&mut plugin, "ceiling", -6.0);
            set(&mut plugin, "input", 12.0);
            plugin.settle_parameters();
            let output = play(&mut plugin, &[noise(1, 9_600), noise(2, 9_600)], block);

            assert!(output.iter().flatten().all(|it| it.abs() <= ceiling));
            let meters = telemetry(&plugin, METERS);
            assert!(meters[0] > 11.0 && meters[1] > 17.0, "{meters:?}");
            results.push(output);
        }
        assert!(results[0] == results[1] && results[1] == results[2]);

        let mut plugin = DigidawLimiter::default();
        let mono = play(&mut plugin, &[noise(1, 9_600)], 512);
        assert!(mono[0].iter().any(|it| it.abs() > 0.5));
    }

    #[test]
    fn a_new_lookahead_is_reported_once() {
        let mut plugin = DigidawLimiter::default();
        plugin.prepare(SAMPLE_RATE, 512);
        assert!(!plugin.has_latency_changed());

        set(&mut plugin, "true_peak", 0.0);
        set(&mut plugin, "lookahead", 5.0);
        assert_eq!(plugin.latency_samples(), 239);
        assert!(plugin.has_latency_changed());
        assert!(!plugin.has_latency_changed());
    }

    #[test]
    fn every_parameter_is_saved() {
        assert_parameters_are_saved(
            &mut DigidawLimiter::default(),
            &mut DigidawLimiter::default(),
        );
    }
}
