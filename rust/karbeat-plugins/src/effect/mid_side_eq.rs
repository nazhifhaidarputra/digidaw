//! An equalizer with bands for the middle of the stereo image and others for its sides.
//!
//! The middle is what both channels share, and the sides are what they differ by. Mono
//! playback loses the sides.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    reason = "samples are single precision, the tail is a short time, and both channels of a chunk are equally long"
)]

use karbeat_dsp::{
    filter_bank::FilterBank,
    frame::{CHUNK, Frame, glide, glide_coefficient},
};
use karbeat_macros::{auto_param, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::hash::hash_str;
use serde_json::Value;

use super::eq::{DigiParametricEQFilterNode, EqDisplay, default_bands};

const DEFAULT_SAMPLE_RATE: f32 = 48_000.0;

/// Channels of the filter bank.
const MID: usize = 0;
const SIDE: usize = 1;

/// Time that narrow bands ring on for, as in the parametric EQ.
const TAIL_SECONDS: f32 = 0.05;

/// The bands and the gain of the mid or of the side signal.
#[karbeat_plugin]
#[derive(Clone)]
pub struct EqSection {
    #[nested(prefix = "band")]
    pub nodes: Vec<DigiParametricEQFilterNode>,

    #[param(
        id = "base_gain",
        name = "Base Gain",
        group = "Master",
        min = -60.0,
        max = 24.0,
        default = 0.0,
        step = 0.1
    )]
    pub base_gain: Db<f32>,

    gain: ParameterSmoother,
    display: EqDisplay,
}

impl Default for EqSection {
    fn default() -> Self {
        Self::new("")
    }
}

impl EqSection {
    /// Creates flat bands. Automation lanes tell them from the other section's by `name`.
    fn new(name: &str) -> Self {
        let mut section = Self::base_default();
        section.base_gain.group = name.to_string();
        section.nodes = default_bands();

        for (node, number) in section.nodes.iter_mut().zip(1..) {
            let group = format!("{name} Band {number}");
            node.freq.group.clone_from(&group);
            node.gain.group.clone_from(&group);
            node.q.group.clone_from(&group);
            node.active.group.clone_from(&group);
            node.filter_type.group.clone_from(&group);
            node.order.group = group;

            // Each band returns to its own frequency and type.
            node.freq.set_default(node.freq.get_base());
            node.filter_type.set_default(node.filter_type.get_base());
            // The filter bank has the state of every channel.
            node.ensure_channels(0);
        }
        section
    }

    /// Tunes every filter of `channel`, whether its band changed or not. New bands already
    /// have their coefficients, so [`update`](Self::update) would skip them.
    fn load(&mut self, bank: &mut FilterBank, channel: usize, sample_rate: f32) {
        for (index, node) in self.nodes.iter_mut().enumerate() {
            node.update_coefficients(sample_rate);
            let (coefficients, stages) = node.stages();
            bank.set_band(index, channel, coefficients, stages);
        }
        self.display
            .refresh_curve(&self.nodes, true, self.base_gain.get(), sample_rate);
    }

    /// Updates the filters of `channel` and the curve after a parameter changed.
    fn update(&mut self, bank: &mut FilterBank, channel: usize, sample_rate: f32) {
        let mut changed = false;

        for (index, node) in self.nodes.iter_mut().enumerate() {
            if node.update_coefficients(sample_rate) {
                let (coefficients, stages) = node.stages();
                bank.set_band(index, channel, coefficients, stages);
                changed = true;
            }
        }
        self.display
            .refresh_curve(&self.nodes, changed, self.base_gain.get(), sample_rate);
    }

    fn target_gain(&self) -> f64 {
        f64::from(self.base_gain.get().to_linear().get())
    }

    fn handle_command(&mut self, command: &str, payload: &Value, sample_rate: f32) {
        if self.display.handle_command(command, payload) {
            self.display
                .draw_curve(&self.nodes, self.base_gain.get(), sample_rate);
        }
    }
}

/// Parametric EQ with eight bands for the mid and eight for the side signal.
#[karbeat_plugin]
#[derive(Clone)]
pub struct DigidawMidSideEQ {
    #[nested(prefix = "mid/")]
    pub mid: EqSection,

    #[nested(prefix = "side/")]
    pub side: EqSection,

    bank: FilterBank,
    sample_rate: f32,
}

impl Default for DigidawMidSideEQ {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.mid = EqSection::new("Mid");
        plugin.side = EqSection::new("Side");
        plugin.bank = FilterBank::new(plugin.mid.nodes.len());
        plugin.prepare(DEFAULT_SAMPLE_RATE, 0);
        plugin
    }
}

impl DigidawMidSideEQ {
    fn update_filters(&mut self) {
        self.mid.update(&mut self.bank, MID, self.sample_rate);
        self.side.update(&mut self.bank, SIDE, self.sample_rate);
    }

    /// Filters the chunk between `left` and `right`, in place.
    fn process_chunk(&mut self, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len();
        let (mid_target, side_target) = (self.mid.target_gain(), self.side.target_gain());
        let mid_gain = glide(&mut self.mid.gain, mid_target, frames);
        let side_gain = glide(&mut self.side.gain, side_target, frames);

        let mut audio = [Frame::ZERO; CHUNK];
        let audio = &mut audio[..frames];
        for (index, frame) in audio.iter_mut().enumerate() {
            *frame = Frame::from([
                (left[index] + right[index]) * 0.5 * mid_gain[index],
                (left[index] - right[index]) * 0.5 * side_gain[index],
                0.0,
                0.0,
            ]);
        }

        self.bank.process(audio);

        for ((left, right), frame) in left.iter_mut().zip(right).zip(&*audio) {
            let [mid, side, ..] = frame.to_array();
            *left = mid + side;
            *right = mid - side;
        }

        for (section, channel) in [(&mut self.mid, MID), (&mut self.side, SIDE)] {
            if section.display.shows_spectrum() {
                for frame in &*audio {
                    section.display.push(frame.to_array()[channel]);
                }
            }
            section.display.advance(frames);
        }
    }
}

#[auto_param(on_change = "self.update_filters()")]
impl AudioPlugin for DigidawMidSideEQ {
    fn name(&self) -> &str {
        "DigiDAW Mid/Side EQ"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate;

        for section in [&mut self.mid, &mut self.side] {
            let coefficient = glide_coefficient(f64::from(sample_rate));
            section.gain.set_coefficient(coefficient);
            section.display.prepare(sample_rate);
        }
        self.mid.load(&mut self.bank, MID, sample_rate);
        self.side.load(&mut self.bank, SIDE, sample_rate);
        self.settle_parameters();
    }

    fn settle_parameters(&mut self) {
        for section in [&mut self.mid, &mut self.side] {
            section.gain.reset(section.target_gain());
        }
    }

    fn reset(&mut self) {
        self.bank.reset();
        self.mid.display.clear();
        self.side.display.clear();
        self.side.display.stagger();
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn tail_samples(&self) -> u32 {
        (self.sample_rate * TAIL_SECONDS) as u32
    }

    fn process(&mut self, buffers: &mut AudioBuffers, _context: &ProcessContext) {
        let (Some(input), Some(output)) = (
            buffers.main_inputs.first(),
            buffers.main_outputs.first_mut(),
        ) else {
            return;
        };
        for (source, destination) in input
            .channel_data
            .iter()
            .zip(output.channel_data.iter_mut())
        {
            let frames = source.len().min(destination.len());
            destination[..frames].copy_from_slice(&source[..frames]);
        }

        // A mono signal is all middle.
        let mut no_right = [0.0; CHUNK];
        match &mut *output.channel_data {
            [left, right, ..] => {
                for (left, right) in left.chunks_mut(CHUNK).zip(right.chunks_mut(CHUNK)) {
                    self.process_chunk(left, right);
                }
            }
            [only] => {
                for only in only.chunks_mut(CHUNK) {
                    let right = &mut no_right[..only.len()];
                    right.copy_from_slice(only);
                    self.process_chunk(only, right);
                }
            }
            [] => {}
        }
    }

    fn execute_custom_command(&mut self, command: &str, payload: &Value) -> Option<Value> {
        self.mid.handle_command(command, payload, self.sample_rate);
        self.side.handle_command(command, payload, self.sample_rate);
        if command == "SET_SPECTRUM_ACTIVE" {
            self.side.display.stagger();
        }
        None
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        match name {
            "mid" => self.mid.display.latest(),
            "side" => self.side.display.latest(),
            _ => None,
        }
    }
}

impl AudioPluginBuilder for DigidawMidSideEQ {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DigidawMidSideEQ {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str("effect_mid_side_eq"),
            id_string: "effect_mid_side_eq".to_string(),
            name: "DigiDAW Mid/Side EQ".to_string(),
            internal_type: "DigidawMidSideEQ".to_string(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effect::{
        parametric_eq::DigiParametricEQ,
        test_support::{SAMPLE_RATE, assert_parameters_are_saved, noise, play, set, telemetry},
    };

    const FRAMES: usize = 4_800;

    fn stereo_noise() -> [Vec<f32>; 2] {
        [noise(1, FRAMES), noise(2, FRAMES)]
    }

    /// Gives a boost, a steep cut, and a shelf to the bands behind `prefix`.
    fn shape(plugin: &mut dyn AudioPlugin, prefix: &str) {
        for (path, value) in [
            ("band0/gain", 6.0),
            ("band1/type", 4.0),
            ("band1/slope", 3.0),
            ("band4/gain", -9.0),
            ("band4/q", 4.0),
            ("band5/active", 0.0),
            ("band5/gain", 12.0),
            ("base_gain", -3.0),
        ] {
            set(plugin, &format!("{prefix}{path}"), value);
        }
    }

    fn assert_close(actual: &[f32], expected: &[f32]) {
        let furthest = actual
            .iter()
            .zip(expected)
            .map(|(actual, expected)| (actual - expected).abs())
            .fold(0.0, f32::max);
        assert!(furthest < 1.0e-4, "off by up to {furthest}");
    }

    #[test]
    fn with_the_same_bands_on_both_it_sounds_like_the_parametric_eq() {
        for sample_rate in [44_100.0, SAMPLE_RATE] {
            let mut mid_side = DigidawMidSideEQ::default();
            let mut standard = DigiParametricEQ::default();
            mid_side.prepare(sample_rate, 512);
            standard.prepare(sample_rate, 512);
            shape(&mut mid_side, "mid/");
            shape(&mut mid_side, "side/");
            shape(&mut standard, "");
            mid_side.settle_parameters();

            let actual = play(&mut mid_side, &stereo_noise(), 512);
            let expected = play(&mut standard, &stereo_noise(), 512);
            assert_close(&actual[0], &expected[0]);
            assert_close(&actual[1], &expected[1]);
        }
    }

    #[test]
    fn side_bands_leave_the_mono_sum_alone() {
        let mut plugin = DigidawMidSideEQ::default();
        shape(&mut plugin, "side/");
        plugin.settle_parameters();
        let input = stereo_noise();
        let output = play(&mut plugin, &input, 512);

        let mono = |channels: &[Vec<f32>]| -> Vec<f32> {
            channels[0]
                .iter()
                .zip(&channels[1])
                .map(|(left, right)| left + right)
                .collect()
        };
        assert_close(&mono(&output), &mono(&input));
        assert_ne!(output[0], input[0]);
    }

    #[test]
    fn a_mono_bus_uses_the_mid_bands() {
        let mut plugin = DigidawMidSideEQ::default();
        let mut standard = DigiParametricEQ::default();
        shape(&mut plugin, "mid/");
        shape(&mut standard, "");
        plugin.settle_parameters();

        let input = [noise(1, FRAMES)];
        let actual = play(&mut plugin, &input, 512);
        assert_close(&actual[0], &play(&mut standard, &input, 512)[0]);
    }

    #[test]
    fn the_block_size_does_not_change_the_output() {
        let render = |block: usize| {
            let mut plugin = DigidawMidSideEQ::default();
            // The gain still glides when the audio starts.
            shape(&mut plugin, "mid/");
            play(&mut plugin, &stereo_noise(), block)
        };

        let whole = render(FRAMES);
        for block in [1, 7, 100] {
            assert!(render(block) == whole, "blocks of {block}");
        }
    }

    #[test]
    fn each_window_buffer_shows_its_own_signal() {
        let mut plugin = DigidawMidSideEQ::default();
        for command in ["SET_SPECTRUM_ACTIVE", "SET_MAGNITUDE_ACTIVE"] {
            plugin.execute_custom_command(command, &serde_json::json!({ "active": true }));
        }
        set(&mut plugin, "mid/band4/gain", 12.0);
        // The same noise on both channels has no sides.
        play(&mut plugin, &[noise(1, FRAMES), noise(1, FRAMES)], 512);

        // Highest level of the spectrum and of the curve.
        let peaks = |name: &str| {
            let numbers = telemetry(&plugin, name);
            let (spectrum, curve) = numbers[2..].split_at(numbers[0] as usize);
            assert_eq!(curve.len(), numbers[1] as usize);

            [spectrum, curve].map(|points| {
                points
                    .chunks(2)
                    .map(|point| point[1])
                    .fold(f32::MIN, f32::max)
            })
        };

        let [mid_spectrum, mid_curve] = peaks("mid");
        assert!(mid_spectrum > -60.0, "{mid_spectrum}");
        assert!((mid_curve - 12.0).abs() < 0.1, "{mid_curve}");
        let [side_spectrum, side_curve] = peaks("side");
        assert_eq!(side_spectrum, -100.0);
        assert!(side_curve.abs() < 0.01, "{side_curve}");
    }

    #[test]
    fn every_parameter_is_saved() {
        assert_parameters_are_saved(
            &mut DigidawMidSideEQ::default(),
            &mut DigidawMidSideEQ::default(),
        );
    }
}
