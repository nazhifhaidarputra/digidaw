//! The distortion with ready-made curves, and the wave shaper with a drawn one. The stage around
//! the curve is in `karbeat_dsp::waveshaper`; this file connects it to the engine and its screens.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    reason = "latencies and tails fit every integer type, and points are counted into their array"
)]

use karbeat_dsp::{
    distortion::TransferShape,
    modulation_lfo::{LfoPoint, LfoShape},
    waveshaper::{InputRange, WaveShaper},
};
use karbeat_macros::{auto_param, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::hash::{FNV_OFFSET, hash_str};

use super::{
    buffers::{copied_output, in_stereo},
    telemetry::TimedTelemetry,
};
use crate::labels::with_labels;

const DEFAULT_SAMPLE_RATE: f32 = 48_000.0;

/// Name the UI asks for the lowest and highest input sample by.
const INPUT: &str = "input";

/// Points of a drawn curve.
pub const CURVE_POINTS: usize = 16;

fn write_range(numbers: &mut [f32], range: InputRange) {
    numbers.copy_from_slice(&[range.lowest, range.highest]);
}

// =====================================
// Distortion
// =====================================

/// Distorts the sound with one of several curves.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct DigidawDistortion {
    #[param(
        id = "type",
        name = "Type",
        group = "Distortion",
        default = TransferShape::SoftClip
    )]
    pub shape: TransferShape,

    #[nested(prefix = "")]
    pub shaper: WaveShaper,

    input: TimedTelemetry,
    sample_rate: f32,
    reported_latency: u32,
}

impl Default for DigidawDistortion {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.shaper.drive.set_default(Db::new(12.0));
        plugin.shaper.output.set_default(Db::new(-6.0));
        plugin.input = TimedTelemetry::new(2);
        plugin.sample_rate = DEFAULT_SAMPLE_RATE;
        plugin.reported_latency = plugin.latency_samples();
        plugin
    }
}

#[auto_param]
impl AudioPlugin for DigidawDistortion {
    fn name(&self) -> &str {
        "DigiDAW Distortion"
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
        self.shaper.prepare(f64::from(self.sample_rate));
        self.reported_latency = self.latency_samples();
    }

    fn settle_parameters(&mut self) {
        self.shaper.settle_parameters();
    }

    fn reset(&mut self) {
        self.shaper.reset();
        self.input.show(|numbers| numbers.fill(0.0));
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn latency_samples(&self) -> u32 {
        self.shaper.latency_samples() as u32
    }

    fn has_latency_changed(&mut self) -> bool {
        let latency = self.latency_samples();
        let changed = latency != self.reported_latency;
        self.reported_latency = latency;
        changed
    }

    fn tail_samples(&self) -> u32 {
        self.shaper.tail_samples() as u32
    }

    fn process(&mut self, buffers: &mut AudioBuffers, _context: &ProcessContext) {
        let Some(channels) = copied_output(buffers) else {
            return;
        };
        let curve = self.shape.get().function();
        in_stereo(channels, |left, right| {
            self.shaper.process(left, right, curve);
        });

        let frames = channels.first().map_or(0, |channel| channel.len());
        self.input.advance(frames, self.sample_rate, |numbers| {
            write_range(numbers, self.shaper.take_input_range());
        });
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        (name == INPUT).then(|| self.input.latest())?
    }
}

impl AudioPluginBuilder for DigidawDistortion {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DigidawDistortion {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str("effect_distortion"),
            id_string: "effect_distortion".to_string(),
            name: "DigiDAW Distortion".to_string(),
            internal_type: "DigidawDistortion".to_string(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

// =====================================
// Drawn curve
// =====================================

/// A point of the drawn curve. The curve is flat before the first point and after the last.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct CurvePoint {
    #[param(id = "on", name = "On", group = "Point", default = false)]
    pub on: bool,

    /// Level going in.
    #[param(
        id = "x",
        name = "Input",
        group = "Point",
        min = -1.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub x: f32,

    /// Level coming out.
    #[param(
        id = "y",
        name = "Output",
        group = "Point",
        min = -1.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub y: f32,

    /// Bend of the line to the next point.
    #[param(
        id = "bend",
        name = "Bend",
        group = "Point",
        min = -1.0,
        max = 1.0,
        default = 0.0,
        step = 0.01
    )]
    pub bend: f32,
}

impl Default for CurvePoint {
    fn default() -> Self {
        Self::base_default()
    }
}

/// The points of a new wave shaper. Two are on, and make a line that changes nothing.
fn default_points() -> Vec<CurvePoint> {
    (1..=CURVE_POINTS)
        .map(|number| {
            let mut point = CurvePoint::default();
            let group = format!("Point {number}");
            point.on.group.clone_from(&group);
            point.x.group.clone_from(&group);
            point.y.group.clone_from(&group);
            point.bend.group = group;

            let end = match number {
                1 => -1.0,
                2 => 1.0,
                _ => return point,
            };
            point.on.set_default(true);
            point.x.set_default(end);
            point.y.set_default(end);
            point
        })
        .collect()
}

const ORIGIN: LfoPoint = LfoPoint {
    x: 0.0,
    y: 0.0,
    tension: 0.0,
};

/// The points as a table, which is only drawn again when they changed.
#[derive(Clone, Debug)]
struct DrawnCurve {
    shape: LfoShape,
    points: [LfoPoint; CURVE_POINTS],
    count: usize,
}

impl Default for DrawnCurve {
    fn default() -> Self {
        Self {
            shape: LfoShape::new(&[]),
            points: [ORIGIN; CURVE_POINTS],
            count: 0,
        }
    }
}

impl DrawnCurve {
    fn update(&mut self, source: &[CurvePoint]) {
        let mut points = [ORIGIN; CURVE_POINTS];
        let mut count = 0;
        let used = source.iter().filter(|point| point.on.get());
        for (place, point) in points.iter_mut().zip(used) {
            *place = LfoPoint {
                // The table goes from 0.0 to 1.0.
                x: 0.5 * (point.x.get() + 1.0),
                y: point.y.get(),
                tension: point.bend.get(),
            };
            count += 1;
        }
        // Points at the same input keep their order, which makes a vertical step. The list is
        // short and nearly sorted, and a stable sort from the library may allocate.
        for end in 1..count {
            for place in (0..end).rev() {
                if points[place].x <= points[place + 1].x {
                    break;
                }
                points.swap(place, place + 1);
            }
        }

        if count != self.count || points != self.points {
            self.points = points;
            self.count = count;
            self.shape.redraw(&points[..count]);
        }
    }

    fn at(&self, sample: f32) -> f32 {
        self.shape.at(0.5 * (sample + 1.0))
    }

    /// Uses the upper half of the curve for both halves of the sound.
    fn mirrored_at(&self, sample: f32) -> f32 {
        let value = self.at(sample.abs());
        if sample < 0.0 { -value } else { value }
    }
}

// =====================================
// Wave shaper
// =====================================

/// Distorts the sound with a curve of up to [`CURVE_POINTS`] points.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct DigidawWaveShaper {
    #[nested(prefix = "point")]
    pub points: Vec<CurvePoint>,

    /// Uses the upper half of the curve for the lower half too.
    #[param(id = "mirror", name = "Mirror", group = "Curve", default = false)]
    pub mirror: bool,

    #[nested(prefix = "")]
    pub shaper: WaveShaper,

    curve: DrawnCurve,
    input: TimedTelemetry,
    sample_rate: f32,
    reported_latency: u32,
}

impl Default for DigidawWaveShaper {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.points = default_points();
        plugin.input = TimedTelemetry::new(2);
        plugin.sample_rate = DEFAULT_SAMPLE_RATE;
        plugin.reported_latency = plugin.latency_samples();
        plugin
    }
}

#[auto_param]
impl AudioPlugin for DigidawWaveShaper {
    fn name(&self) -> &str {
        "DigiDAW Wave Shaper"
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
        self.shaper.prepare(f64::from(self.sample_rate));
        self.reported_latency = self.latency_samples();
    }

    fn settle_parameters(&mut self) {
        self.shaper.settle_parameters();
    }

    fn reset(&mut self) {
        self.shaper.reset();
        self.input.show(|numbers| numbers.fill(0.0));
    }

    fn set_io_layout(&mut self, _inputs: &[BusConfig], _outputs: &[BusConfig]) {}

    fn latency_samples(&self) -> u32 {
        self.shaper.latency_samples() as u32
    }

    fn has_latency_changed(&mut self) -> bool {
        let latency = self.latency_samples();
        let changed = latency != self.reported_latency;
        self.reported_latency = latency;
        changed
    }

    fn tail_samples(&self) -> u32 {
        self.shaper.tail_samples() as u32
    }

    fn process(&mut self, buffers: &mut AudioBuffers, _context: &ProcessContext) {
        let Some(channels) = copied_output(buffers) else {
            return;
        };
        self.curve.update(&self.points);

        let (curve, mirror) = (&self.curve, self.mirror.get());
        in_stereo(channels, |left, right| {
            if mirror {
                self.shaper
                    .process(left, right, |sample| curve.mirrored_at(sample));
            } else {
                self.shaper.process(left, right, |sample| curve.at(sample));
            }
        });

        let frames = channels.first().map_or(0, |channel| channel.len());
        self.input.advance(frames, self.sample_rate, |numbers| {
            write_range(numbers, self.shaper.take_input_range());
        });
    }

    fn get_zero_copy_buffer(&self, name: &str) -> Option<SharedBuffer> {
        (name == INPUT).then(|| self.input.latest())?
    }
}

impl AudioPluginBuilder for DigidawWaveShaper {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DigidawWaveShaper {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str("effect_wave_shaper"),
            id_string: "effect_wave_shaper".to_string(),
            name: "DigiDAW Wave Shaper".to_string(),
            internal_type: "DigidawWaveShaper".to_string(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

#[cfg(test)]
mod tests {
    use karbeat_plugin_types::EnumParam;

    use super::*;
    use crate::effect::test_support::{
        SAMPLE_RATE, assert_parameters_are_saved, noise, play, set, telemetry,
    };

    /// Sets the whole curve: input, output, and bend of each point.
    fn draw(plugin: &mut DigidawWaveShaper, points: &[[f32; 3]]) {
        for index in 0..CURVE_POINTS {
            let point = points.get(index);
            let on = if point.is_some() { 1.0 } else { 0.0 };
            set(plugin, &format!("point{index}/on"), on);
            for (name, value) in ["x", "y", "bend"].iter().zip(point.into_iter().flatten()) {
                set(plugin, &format!("point{index}/{name}"), *value);
            }
        }
    }

    fn curve(points: &[[f32; 3]]) -> DrawnCurve {
        let mut plugin = DigidawWaveShaper::default();
        draw(&mut plugin, points);
        plugin.curve.update(&plugin.points);
        plugin.curve
    }

    #[test]
    fn every_type_sounds_different() {
        let input = [noise(1, 4_800), noise(2, 4_800)];
        let sounds: Vec<Vec<f32>> = (0_u8..)
            .take(TransferShape::variants().len())
            .map(|index| {
                let mut plugin = DigidawDistortion::default();
                set(&mut plugin, "type", f32::from(index));
                play(&mut plugin, &input, 512).swap_remove(0)
            })
            .collect();
        for (index, sound) in sounds.iter().enumerate() {
            assert!(sound.iter().all(|sample| sample.abs() < 2.0), "{index}");
            assert!(!sounds[index + 1..].contains(sound), "{index}");
        }
    }

    #[test]
    fn a_new_wave_shaper_changes_nothing() {
        let curve = curve(&[[-1.0, -1.0, 0.0], [1.0, 1.0, 0.0]]);
        for sample in [-1.0, -0.3, 0.0, 0.001, 0.77, 1.0] {
            assert!((curve.at(sample) - sample).abs() < 1.0e-6, "{sample}");
        }
        // Beyond the ends the curve is flat.
        assert_eq!([curve.at(-3.0), curve.at(3.0)], [-1.0, 1.0]);
    }

    #[test]
    fn points_are_sorted_and_keep_vertical_steps() {
        let curve = curve(&[
            [0.5, 0.25, 0.0],
            [-1.0, -0.5, 0.0],
            [0.5, 1.0, 0.0],
            [1.0, 1.0, 0.0],
        ]);
        assert!((curve.at(-0.25) + 0.125).abs() < 1.0e-5);
        assert!((curve.at(0.49) - 0.245).abs() < 1.0e-3);
        assert_eq!(curve.at(0.51), 1.0);
    }

    #[test]
    fn mirroring_uses_the_upper_half_for_both() {
        let curve = curve(&[[-1.0, 0.3, 0.0], [0.0, 0.0, 0.5], [1.0, 0.8, 0.0]]);
        for sample in [0.1, 0.5, 1.0] {
            assert_eq!(curve.mirrored_at(sample), curve.at(sample));
            assert_eq!(curve.mirrored_at(-sample), -curve.at(sample));
        }
    }

    #[test]
    fn a_curve_without_points_is_silent() {
        let mut plugin = DigidawWaveShaper::default();
        draw(&mut plugin, &[]);
        let output = play(&mut plugin, &[noise(1, 2_400), noise(2, 2_400)], 512);
        assert!(output[0].iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn the_curve_follows_automation_while_it_plays() {
        let mut plugin = DigidawWaveShaper::default();
        let input = [noise(1, 4_800), noise(2, 4_800)];
        let clean = play(&mut plugin, &input, 512);
        plugin.reset();
        plugin.points[1].y.apply_automation(0.1);
        assert_ne!(play(&mut plugin, &input, 512), clean);
    }

    #[test]
    fn oversampling_sets_the_latency() {
        let plugins: [&mut dyn AudioPlugin; 2] = [
            &mut DigidawDistortion::default(),
            &mut DigidawWaveShaper::default(),
        ];
        for plugin in plugins {
            plugin.prepare(SAMPLE_RATE, 512);
            assert!(!plugin.has_latency_changed());
            for (index, latency) in [(0.0, 0), (1.0, 31), (2.0, 36), (3.0, 38)] {
                set(plugin, "oversampling", index);
                assert_eq!(plugin.latency_samples(), latency);
                assert!(plugin.has_latency_changed());
                assert!(!plugin.has_latency_changed());
            }
        }
    }

    #[test]
    fn screens_get_the_range_of_the_input() {
        let plugins: [&mut dyn AudioPlugin; 2] = [
            &mut DigidawDistortion::default(),
            &mut DigidawWaveShaper::default(),
        ];
        for plugin in plugins {
            let wave: Vec<f32> = [0.5, -0.25].into_iter().cycle().take(2_400).collect();
            play(plugin, &[wave.clone(), wave], 480);
            assert_eq!(telemetry(plugin, INPUT), [-0.25, 0.5]);
            plugin.reset();
            assert_eq!(telemetry(plugin, INPUT), [0.0, 0.0]);
        }
    }

    #[test]
    fn every_parameter_is_saved() {
        assert_parameters_are_saved(
            &mut DigidawDistortion::default(),
            &mut DigidawDistortion::default(),
        );
        assert_parameters_are_saved(
            &mut DigidawWaveShaper::default(),
            &mut DigidawWaveShaper::default(),
        );
    }
}
