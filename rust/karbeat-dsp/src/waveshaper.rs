//! A distortion stage around any transfer curve: drive, bias, a filter, oversampling, and the
//! mix with the dry sound.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    reason = "a chunk is never longer than its buffers, and samples are single precision"
)]

use std::f64::consts::TAU;

use karbeat_macros::{EnumParam, karbeat_plugin};
use karbeat_plugin_types::Db;
use karbeat_utils::types::NormalizedF32;
use serde::{Deserialize, Serialize};

use crate::{
    frame::{CHUNK, Glides},
    helper::dc_blocker,
    interpolation::lerp,
    oversampling::{Oversampler, Oversampling},
    voice_filter::{VoiceFilter, VoiceFilterSettings, VoiceFilterType},
};

/// Cutoff of the filter that takes out the offset of lopsided curves.
const DC_CUTOFF_HZ: f64 = 5.0;

/// How long a sound goes on inside after the input ends, in seconds.
const TAIL_SECONDS: f64 = 0.25;

/// Samples of dry sound that wait for the distorted ones: more than the highest latency and a
/// chunk together.
const DRY_LENGTH: usize = 128;

/// Level below which memory is cleared, to keep the processor out of slow denormal numbers.
const SILENCE: f64 = 1.0e-12;

/// Where the filter is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum FilterPosition {
    #[default]
    Off,
    Before,
    After,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum ToneFilterType {
    #[default]
    LowPass,
    HighPass,
    BandPass,
}

/// Filter in front of a distortion or behind it.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct ToneFilter {
    #[param(
        id = "position",
        name = "Position",
        group = "Filter",
        default = FilterPosition::Off
    )]
    pub position: FilterPosition,

    #[param(
        id = "type",
        name = "Type",
        group = "Filter",
        default = ToneFilterType::LowPass
    )]
    pub kind: ToneFilterType,

    #[param(
        id = "cutoff",
        name = "Cutoff",
        group = "Filter",
        min = 20.0,
        max = 20000.0,
        default = 4000.0,
        step = 1.0
    )]
    pub cutoff_hz: f32,

    #[param(
        id = "resonance",
        name = "Resonance",
        group = "Filter",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.01
    )]
    pub resonance: f32,
}

impl Default for ToneFilter {
    fn default() -> Self {
        Self::base_default()
    }
}

/// Lowest and highest input sample since the last look.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InputRange {
    pub lowest: f32,
    pub highest: f32,
}

#[derive(Clone, Debug)]
struct ShaperChannel {
    oversampler: Oversampler,
    dry: [f32; DRY_LENGTH],
    dc_output: f64,
    dc_input: f64,
}

impl ShaperChannel {
    fn new() -> Self {
        Self {
            oversampler: Oversampler::new(),
            dry: [0.0; DRY_LENGTH],
            dc_output: 0.0,
            dc_input: 0.0,
        }
    }

    fn reset(&mut self) {
        self.oversampler.reset();
        self.dry.fill(0.0);
        self.dc_output = 0.0;
        self.dc_input = 0.0;
    }
}

/// Distorts both channels with a curve that the caller provides.
#[derive(Clone, Debug)]
#[karbeat_plugin]
pub struct WaveShaper {
    /// Gain in front of the curve.
    #[param(
        id = "drive",
        name = "Drive",
        group = "Distortion",
        min = 0.0,
        max = 48.0,
        default = 0.0,
        step = 0.1
    )]
    pub drive: Db<f64>,

    /// Moves the sound along the curve, so that its halves are distorted differently.
    #[param(
        id = "bias",
        name = "Bias",
        group = "Distortion",
        min = -1.0,
        max = 1.0,
        default = 0.0,
        step = 0.01
    )]
    pub bias: f64,

    #[nested(prefix = "filter/")]
    pub filter: ToneFilter,

    #[param(
        id = "output",
        name = "Output",
        group = "Output",
        min = -36.0,
        max = 12.0,
        default = 0.0,
        step = 0.1
    )]
    pub output: Db<f64>,

    /// 0.0 is the dry sound, 1.0 the distorted one.
    #[param(
        id = "mix",
        name = "Mix",
        group = "Output",
        min = 0.0,
        max = 1.0,
        default = 1.0,
        step = 0.01
    )]
    pub mix: f64,

    #[param(
        id = "oversampling",
        name = "Oversampling",
        group = "Output",
        default = Oversampling::X4
    )]
    pub oversampling: Oversampling,

    channels: Vec<ShaperChannel>,
    tone: VoiceFilter,
    /// Drive, bias, output, mix, and cutoff in octaves.
    glides: Glides<5>,
    dry_position: usize,
    dc_pole: f64,
    input: InputRange,
    sample_rate: f64,
}

impl Default for WaveShaper {
    fn default() -> Self {
        let mut shaper = Self::base_default();
        shaper.prepare(48_000.0);
        shaper
    }
}

impl WaveShaper {
    /// Reserves the memory for a sample rate. Not for the audio thread.
    pub fn prepare(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate.max(1.0);
        self.channels = vec![ShaperChannel::new(); 2];
        self.tone = VoiceFilter::new(self.sample_rate as f32);
        self.glides = Glides::new(self.sample_rate);
        self.dc_pole = (-TAU * DC_CUTOFF_HZ / self.sample_rate).exp();
        self.dry_position = 0;
    }

    /// Forgets the sound so far, without allocating.
    pub fn reset(&mut self) {
        self.channels.iter_mut().for_each(ShaperChannel::reset);
        self.tone.reset();
        self.settle_parameters();
        self.input = InputRange::default();
    }

    /// Lets the next block start at the current settings.
    pub fn settle_parameters(&mut self) {
        self.glides.reset();
    }

    pub fn latency_samples(&self) -> usize {
        self.oversampling.get().latency_samples()
    }

    pub fn tail_samples(&self) -> usize {
        self.latency_samples() + (TAIL_SECONDS * self.sample_rate) as usize
    }

    /// Reads the range of the input, before the drive, and starts it over.
    pub fn take_input_range(&mut self) -> InputRange {
        std::mem::take(&mut self.input)
    }

    /// Distorts both channels in place. `curve` gets the input after drive and bias.
    pub fn process(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        curve: impl Fn(f32) -> f32 + Copy,
    ) {
        for (left, right) in left.chunks_mut(CHUNK).zip(right.chunks_mut(CHUNK)) {
            self.process_chunk([left, right], curve);
        }
    }

    fn process_chunk(&mut self, mut sides: [&mut [f32]; 2], curve: impl Fn(f32) -> f32 + Copy) {
        let frames = sides[0].len().min(sides[1].len());
        self.glides.aim([
            self.drive.get().to_linear().get(),
            self.bias.get(),
            self.output.get().to_linear().get(),
            self.mix.get(),
            f64::from(self.filter.cutoff_hz.get().max(1.0).log2()),
        ]);
        let mut levels = [[0.0_f32; 5]; CHUNK];
        for levels in &mut levels[..frames] {
            *levels = self.glides.advance().map(|level| level as f32);
        }

        let position = self.filter.position.get();
        let [.., octaves] = levels[frames.saturating_sub(1)];
        self.tone.set(&VoiceFilterSettings {
            kind: match self.filter.kind.get() {
                ToneFilterType::LowPass => VoiceFilterType::Lp12,
                ToneFilterType::HighPass => VoiceFilterType::Hp12,
                ToneFilterType::BandPass => VoiceFilterType::Bp12,
            },
            cutoff_hz: octaves.exp2(),
            resonance: NormalizedF32::new(self.filter.resonance.get()),
            drive: Db::new(0.0),
        });

        let rate = self.oversampling.get();
        let latency = rate.latency_samples();
        let start = self.dry_position;
        for (state, samples) in self.channels.iter_mut().zip(&mut sides) {
            for (index, sample) in samples.iter().enumerate() {
                self.input.lowest = self.input.lowest.min(*sample);
                self.input.highest = self.input.highest.max(*sample);
                state.dry[(start + index) % DRY_LENGTH] = *sample;
            }
        }
        if position == FilterPosition::Before {
            let [left, right] = &mut sides;
            self.tone.process(left, right);
        }

        for (state, samples) in self.channels.iter_mut().zip(&mut sides) {
            for (sample, [drive, bias, ..]) in samples.iter_mut().zip(levels) {
                *sample = *sample * drive + bias;
            }
            state.oversampler.process(rate, samples, curve);

            // A curve that is not even around the bias adds an offset.
            for (sample, [_, bias, ..]) in samples.iter_mut().zip(levels) {
                let centred = f64::from(*sample - curve(bias));
                let clean = dc_blocker(
                    centred,
                    &mut state.dc_output,
                    &mut state.dc_input,
                    self.dc_pole,
                );
                if clean.abs() < SILENCE {
                    state.dc_output = 0.0;
                }
                *sample = clean as f32;
            }
        }
        if position == FilterPosition::After {
            let [left, right] = &mut sides;
            self.tone.process(left, right);
        }

        for (state, samples) in self.channels.iter().zip(&mut sides) {
            for (index, (sample, [_, _, output, mix, _])) in
                samples.iter_mut().zip(levels).enumerate()
            {
                let dry = state.dry[(start + DRY_LENGTH + index - latency) % DRY_LENGTH];
                *sample = lerp(mix, dry, *sample * output);
            }
        }
        self.dry_position = (start + frames) % DRY_LENGTH;
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;
    use crate::distortion::TransferShape;

    fn tone(level: f32) -> Vec<f32> {
        (0..24_000_u16)
            .map(|index| level * (TAU * 220.0 * f32::from(index) / 48_000.0).sin())
            .collect()
    }

    fn run(shaper: &mut WaveShaper, input: &[f32], shape: TransferShape) -> Vec<f32> {
        let (mut left, mut right) = (input.to_vec(), input.to_vec());
        shaper.process(&mut left, &mut right, shape.function());
        assert_eq!(left, right);
        left
    }

    #[test]
    fn the_dry_sound_is_only_delayed() {
        for rate in [Oversampling::Off, Oversampling::X2, Oversampling::X8] {
            let mut shaper = WaveShaper::default();
            shaper.oversampling.set_base(rate);
            shaper.drive.set_base(Db::new(30.0));
            shaper.mix.set_base(0.0);
            let input = tone(0.5);
            let output = run(&mut shaper, &input, TransferShape::HardClip);
            let latency = shaper.latency_samples();
            assert_eq!(
                output[latency..],
                input[..input.len() - latency],
                "{rate:?}"
            );
        }
    }

    #[test]
    fn a_clean_curve_lines_up_with_the_dry_sound() {
        let mut shaper = WaveShaper::default();
        let input = tone(0.5);
        let output = run(&mut shaper, &input, TransferShape::HardClip);
        let latency = shaper.latency_samples();
        for (output, input) in output[latency..].iter().zip(&input).skip(9_600) {
            assert!((output - input).abs() < 0.02, "{output} instead of {input}");
        }
    }

    #[test]
    fn lopsided_curves_and_bias_leave_no_offset() {
        for shape in [TransferShape::FullRectify, TransferShape::Tube] {
            let mut shaper = WaveShaper::default();
            shaper.drive.set_base(Db::new(12.0));
            shaper.bias.set_base(0.5);
            let output = run(&mut shaper, &tone(0.8), shape);
            // Whole periods of 220 Hz fit into 2400 samples.
            let last = &output[output.len() - 2_400..];
            let offset = last.iter().sum::<f32>() / 2_400.0;
            assert!(offset.abs() < 0.01, "{shape:?}: {offset}");
        }
    }

    #[test]
    fn silence_stays_silent_with_bias() {
        let mut shaper = WaveShaper::default();
        shaper.bias.set_base(0.7);
        run(&mut shaper, &tone(0.5), TransferShape::SoftClip);
        run(&mut shaper, &[0.0; 24_000], TransferShape::SoftClip);
        let output = run(&mut shaper, &[0.0; 4_800], TransferShape::SoftClip);
        assert!(output.iter().all(|sample| sample.abs() < 1.0e-4));
    }

    #[test]
    fn the_block_size_does_not_change_the_sound() {
        let input = tone(0.5);
        let mut whole = WaveShaper::default();
        let mut parts = WaveShaper::default();
        for shaper in [&mut whole, &mut parts] {
            shaper.drive.set_base(Db::new(18.0));
        }
        let expected = run(&mut whole, &input, TransferShape::SineFold);
        let output: Vec<f32> = input
            .chunks(64)
            .flat_map(|block| run(&mut parts, block, TransferShape::SineFold))
            .collect();
        assert_eq!(output, expected);
    }
}
