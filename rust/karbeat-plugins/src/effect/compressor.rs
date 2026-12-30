//! The compressor and the multiband compressor as plugins. The algorithms are in
//! `karbeat_dsp::compressor`; this file connects them to the engine and to their meters.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    reason = "sample counts of a few seconds fit every integer type, and slices end where the shorter channel does"
)]

use karbeat_dsp::{
    compressor::{Compressor, GainMeter, MultibandCompressor},
    crossover::MAX_BANDS,
    frame::FRAME_CHANNELS,
};
use karbeat_macros::{auto_param, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::hash::hash_str;

use super::telemetry::Telemetry;

const DEFAULT_SAMPLE_RATE: f32 = 48_000.0;

/// Name the UI asks for the meters by.
const METERS: &str = "meters";

/// Level that silence reads as on a meter.
const METER_FLOOR: Db<f32> = Db::new(-100.0);

const METER_UPDATES_PER_SECOND: f32 = 50.0;

/// Copies the main input to the main output, and returns the output's channels.
fn copied_output<'a, 'b>(buffers: &'a mut AudioBuffers<'b>) -> Option<&'a mut [&'b mut [f32]]> {
    let input = buffers.main_inputs.first()?;
    let output = buffers.main_outputs.first_mut()?;

    for (source, destination) in input
        .channel_data
        .iter()
        .zip(output.channel_data.iter_mut())
    {
        let frames = source.len().min(destination.len());
        destination[..frames].copy_from_slice(&source[..frames]);
    }

    let channels = input
        .channel_data
        .len()
        .min(output.channel_data.len())
        .min(FRAME_CHANNELS);
    output.channel_data.get_mut(..channels)
}

// =====================================
// Meters
// =====================================

/// Shows the input level and the gain reduction of up to `BANDS` bands: two numbers per band,
/// in decibels.
#[derive(Clone, Debug)]
struct GainMeters<const BANDS: usize> {
    telemetry: Telemetry,

    /// Frames until the next update.
    remaining: usize,
}

impl<const BANDS: usize> Default for GainMeters<BANDS> {
    fn default() -> Self {
        let mut meters = Self {
            telemetry: Telemetry::new(BANDS * 2),
            remaining: 0,
        };
        meters.clear();
        meters
    }
}

impl<const BANDS: usize> GainMeters<BANDS> {
    /// Publishes the meters when an update is due. `read` returns the meter of a band and
    /// starts it over.
    fn advance(&mut self, frames: usize, sample_rate: f32, read: impl FnMut(usize) -> GainMeter) {
        self.remaining = self.remaining.saturating_sub(frames);
        if self.remaining > 0 {
            return;
        }
        self.remaining = (sample_rate / METER_UPDATES_PER_SECOND) as usize;
        self.publish(read);
    }

    /// Shows silence.
    fn clear(&mut self) {
        self.publish(|_| GainMeter::default());
    }

    fn publish(&mut self, mut read: impl FnMut(usize) -> GainMeter) {
        // A missed update is not worth waiting for: the next one is 20 ms away.
        self.telemetry.publish(|numbers| {
            for (band, numbers) in numbers.chunks_exact_mut(2).enumerate() {
                let meter = read(band);
                numbers.copy_from_slice(&[
                    meter.level.to_db(METER_FLOOR).get(),
                    meter.reduction.get(),
                ]);
            }
        });
    }
}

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
        (name == METERS).then(|| self.meters.telemetry.latest())?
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
        (name == METERS).then(|| self.meters.telemetry.latest())?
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

#[cfg(test)]
mod tests {
    use super::*;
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
    fn a_new_lookahead_is_reported_once_and_keeps_the_plugin_running_longer() {
        let plugins: [(&mut dyn AudioPlugin, &str); 2] = [
            (&mut DigidawCompressor::default(), "compressor/lookahead"),
            (&mut DigidawMultibandCompressor::default(), "lookahead"),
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
    }
}
