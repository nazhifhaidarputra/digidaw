//! The compressor, the multiband compressor and the OTT compressor as plugins. The algorithms are in
//! `karbeat_dsp::compressor`; this file connects them to the engine and to their meters.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    reason = "sample counts of a few seconds fit every integer type, and slices end where the shorter channel does"
)]

use karbeat_dsp::{
    compressor::{Compressor, MultibandCompressor, OttCompressor},
    crossover::MAX_BANDS,
};
use karbeat_macros::{auto_param, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::hash::hash_str;

use super::{
    buffers::copied_output,
    telemetry::{GainMeters, METERS},
};

const DEFAULT_SAMPLE_RATE: f32 = 48_000.0;

// =====================================
// Compressor
// =====================================

/// Turns down what is louder than the threshold.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct DigidawCompressor {
    #[nested(prefix = "compressor/")]
    pub compressor: Compressor,

    meters: GainMeters<1>,
    sample_rate: f32,
    reported_latency: u32,
}

impl Default for DigidawCompressor {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.sample_rate = DEFAULT_SAMPLE_RATE;
        plugin
    }
}

#[auto_param]
impl AudioPlugin for DigidawCompressor {
    fn name(&self) -> &str {
        "DigiDAW Compressor"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate;
        self.compressor.prepare(f64::from(sample_rate));
        self.reported_latency = self.latency_samples();
    }

    fn settle_parameters(&mut self) {
        self.compressor.settle_parameters();
    }

    fn reset(&mut self) {
        self.compressor.reset();
        self.meters.clear();
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn latency_samples(&self) -> u32 {
        self.compressor.latency_samples() as u32
    }

    fn has_latency_changed(&mut self) -> bool {
        let latency = self.latency_samples();
        let changed = latency != self.reported_latency;
        self.reported_latency = latency;
        changed
    }

    /// Keeps the plugin running until the gain is back to normal, so a short silence does not
    /// cut the release off.
    fn tail_samples(&self) -> u32 {
        self.compressor.tail_samples() as u32
    }

    fn process(&mut self, buffers: &mut AudioBuffers, _context: &ProcessContext) {
        let Some(channels) = copied_output(buffers) else {
            return;
        };
        self.compressor.process(channels);

        let frames = channels.first().map_or(0, |channel| channel.len());
        self.meters
            .advance(frames, self.sample_rate, |_| self.compressor.take_meter());
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        (name == METERS).then(|| self.meters.latest())?
    }
}

impl AudioPluginBuilder for DigidawCompressor {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DigidawCompressor {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str("effect_compressor"),
            id_string: "effect_compressor".to_string(),
            name: "DigiDAW Compressor".to_string(),
            internal_type: "DigidawCompressor".to_string(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

// =====================================
// Multiband compressor
// =====================================

/// Compresses two to six parts of the spectrum on their own.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct DigidawMultibandCompressor {
    #[nested(prefix = "")]
    pub compressor: MultibandCompressor,

    meters: GainMeters<MAX_BANDS>,
    sample_rate: f32,
    reported_latency: u32,
}

impl Default for DigidawMultibandCompressor {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.sample_rate = DEFAULT_SAMPLE_RATE;
        plugin
    }
}

#[auto_param]
impl AudioPlugin for DigidawMultibandCompressor {
    fn name(&self) -> &str {
        "DigiDAW Multiband Compressor"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate;
        self.compressor.prepare(f64::from(sample_rate));
        self.reported_latency = self.latency_samples();
    }

    fn settle_parameters(&mut self) {
        self.compressor.settle_parameters();
    }

    fn reset(&mut self) {
        self.compressor.reset();
        self.meters.clear();
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn latency_samples(&self) -> u32 {
        self.compressor.latency_samples() as u32
    }

    fn has_latency_changed(&mut self) -> bool {
        let latency = self.latency_samples();
        let changed = latency != self.reported_latency;
        self.reported_latency = latency;
        changed
    }

    /// Keeps the plugin running until every gain is back to normal, so a short silence does
    /// not cut the release off.
    fn tail_samples(&self) -> u32 {
        self.compressor.tail_samples() as u32
    }

    fn process(&mut self, buffers: &mut AudioBuffers, _context: &ProcessContext) {
        let Some(channels) = copied_output(buffers) else {
            return;
        };
        self.compressor.process(channels);

        let frames = channels.first().map_or(0, |channel| channel.len());
        self.meters.advance(frames, self.sample_rate, |band| {
            self.compressor.take_meter(band)
        });
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        (name == METERS).then(|| self.meters.latest())?
    }
}

impl AudioPluginBuilder for DigidawMultibandCompressor {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DigidawMultibandCompressor {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str("effect_multiband_compressor"),
            id_string: "effect_multiband_compressor".to_string(),
            name: "DigiDAW Multiband Compressor".to_string(),
            internal_type: "DigidawMultibandCompressor".to_string(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

// =====================================
// OTT compressor
// =====================================

/// Pushes two to six parts of the spectrum towards a fixed level, from above and from below.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct DigidawOttCompressor {
    #[nested(prefix = "")]
    pub compressor: OttCompressor,

    meters: GainMeters<MAX_BANDS>,
    sample_rate: f32,
    reported_latency: u32,
}

impl Default for DigidawOttCompressor {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.sample_rate = DEFAULT_SAMPLE_RATE;
        plugin
    }
}

#[auto_param]
impl AudioPlugin for DigidawOttCompressor {
    fn name(&self) -> &str {
        "DigiDAW OTT Compressor"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate;
        self.compressor.prepare(f64::from(sample_rate));
        self.reported_latency = self.latency_samples();
    }

    fn settle_parameters(&mut self) {
        self.compressor.settle_parameters();
    }

    fn reset(&mut self) {
        self.compressor.reset();
        self.meters.clear();
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn latency_samples(&self) -> u32 {
        self.compressor.latency_samples() as u32
    }

    fn has_latency_changed(&mut self) -> bool {
        let latency = self.latency_samples();
        let changed = latency != self.reported_latency;
        self.reported_latency = latency;
        changed
    }

    /// Keeps the plugin running until every gain is back to normal, so a short silence does
    /// not cut the release off.
    fn tail_samples(&self) -> u32 {
        self.compressor.tail_samples() as u32
    }

    fn process(&mut self, buffers: &mut AudioBuffers, _context: &ProcessContext) {
        let Some(channels) = copied_output(buffers) else {
            return;
        };
        self.compressor.process(channels);

        let frames = channels.first().map_or(0, |channel| channel.len());
        self.meters.advance(frames, self.sample_rate, |band| {
            self.compressor.take_meter(band)
        });
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        (name == METERS).then(|| self.meters.latest())?
    }
}

impl AudioPluginBuilder for DigidawOttCompressor {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DigidawOttCompressor {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str("effect_ott_compressor"),
            id_string: "effect_ott_compressor".to_string(),
            name: "DigiDAW OTT Compressor".to_string(),
            internal_type: "DigidawOttCompressor".to_string(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effect::telemetry::METER_FLOOR;
    use crate::effect::test_support::{
        SAMPLE_RATE, assert_parameters_are_saved, noise, play, set, telemetry,
    };

    fn loud() -> [Vec<f32>; 2] {
        [noise(1, 9_600), noise(2, 9_600)]
    }

    #[test]
    fn meters_show_the_level_and_the_reduction_until_a_reset() {
        let mut plugin = DigidawCompressor::default();
        play(&mut plugin, &loud(), 512);
        let meters = telemetry(&plugin, METERS);
        assert!(meters[0] > -1.0 && meters[1] > 6.0, "{meters:?}");

        plugin.reset();
        assert_eq!(telemetry(&plugin, METERS), [METER_FLOOR.get(), 0.0]);
    }

    #[test]
    fn every_band_has_its_meters() {
        let mut plugin = DigidawMultibandCompressor::default();
        set(&mut plugin, "bands", 6.0);
        set(&mut plugin, "band2/threshold", 0.0);
        play(&mut plugin, &loud(), 512);

        let meters = telemetry(&plugin, METERS);
        assert_eq!(meters.len(), MAX_BANDS * 2);
        for (band, meter) in meters.chunks(2).enumerate() {
            assert!(meter[0] > -40.0, "level of band {band}: {}", meter[0]);
        }
        assert!(meters[5] < 1.0 && meters[7] > 1.0, "{meters:?}");
    }

    #[test]
    fn a_band_that_is_turned_up_shows_a_negative_reduction() {
        let mut plugin = DigidawOttCompressor::default();
        let scaled = |level: f32| loud().map(|it| it.iter().map(|it| it * level).collect());
        play(&mut plugin, &scaled(1.0), 512);
        let meters = telemetry(&plugin, METERS);
        assert!(meters[3] > 6.0 && meters[5] > 6.0, "{meters:?}");

        plugin.reset();
        play(&mut plugin, &scaled(0.001), 512);
        let meters = telemetry(&plugin, METERS);
        assert!(meters[3] < -6.0 && meters[5] < -6.0, "{meters:?}");
        assert_eq!(meters[6..], [METER_FLOOR.get(), 0.0].repeat(3));
    }

    #[test]
    fn a_new_lookahead_is_reported_once_and_keeps_the_plugin_running_longer() {
        let plugins: [(&mut dyn AudioPlugin, &str); 3] = [
            (&mut DigidawCompressor::default(), "compressor/lookahead"),
            (&mut DigidawMultibandCompressor::default(), "lookahead"),
            (&mut DigidawOttCompressor::default(), "lookahead"),
        ];

        for (plugin, path) in plugins {
            plugin.prepare(SAMPLE_RATE, 512);
            assert!(!plugin.has_latency_changed());
            let tail = plugin.tail_samples();

            set(plugin, path, 5.0);
            assert_eq!(plugin.latency_samples(), 240);
            assert!(plugin.has_latency_changed());
            assert!(!plugin.has_latency_changed());
            assert_eq!(plugin.tail_samples(), tail + 240);
        }
    }

    #[test]
    fn every_parameter_is_saved() {
        assert_parameters_are_saved(
            &mut DigidawCompressor::default(),
            &mut DigidawCompressor::default(),
        );
        assert_parameters_are_saved(
            &mut DigidawMultibandCompressor::default(),
            &mut DigidawMultibandCompressor::default(),
        );
        assert_parameters_are_saved(
            &mut DigidawOttCompressor::default(),
            &mut DigidawOttCompressor::default(),
        );
    }
}
