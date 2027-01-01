//! The effect rack: a row of effects, with splits that send parts of the sound through
//! different effects.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "stretches are never longer than their buffers, and controls go from 0.0 to 1.0"
)]

use std::{array::from_fn, sync::Arc};

use karbeat_dsp::{
    bit_crush::{BitCrusher, BitCrusherSettings},
    chorus::{Chorus, ChorusSettings},
    compressor::Compressor,
    convolution::{Convolver, ImpulseResponse},
    crossover::{BandSplitter, MAX_BANDS, MAX_SPLITS},
    delay::{DelayDsp, SimpleDelayMode},
    distortion::TransferShape,
    filter::{BiquadFilterType, FilterMode},
    filter_bank::FilterBank,
    flanger::{Flanger, FlangerSettings},
    frame::{CHUNK, Frame},
    frequency_shifter::{FrequencyShifter, FrequencyShifterSettings},
    phaser::{Phaser, PhaserSettings},
    reverb::FdnReverb,
    voice_filter::{VoiceFilter, VoiceFilterSettings, VoiceFilterType},
};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::types::{BipolarF32, NormalizedF32};

use super::{
    controls::{fader_gain, pan_gains},
    matrix::{EFFECT_CONTROLS, EFFECT_SLOTS},
    params::{BeatDivision, EffectSlotParams},
    patch::{EffectKind, RackChain, SplitPart},
    voice::CONTROL,
};

/// Knobs of an effect, besides its mix.
pub const KNOBS: usize = 4;

/// Below this level a chain counts as silent.
const SILENCE: f32 = 1.0e-6;

/// Silence after which a chain rests. Longer than the pause between two echoes.
const REST_SECONDS: f32 = 6.0;

/// Phaser stages.
const PHASER_STAGES: usize = 6;

// =====================================
// Knobs
// =====================================

/// How a knob turns into a value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    Linear(f32, f32),
    /// Equal turns multiply the value by equal amounts.
    Exponential(f32, f32),
    /// From minus to plus this value, finer around the middle.
    Centred(f32),
    Choice(&'static [&'static str]),
}

/// A knob of an effect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knob {
    pub name: &'static str,
    pub unit: &'static str,
    pub scale: Scale,
    /// Value of a newly added effect.
    pub usual: f32,
}

impl Knob {
    const fn new(name: &'static str, unit: &'static str, scale: Scale, usual: f32) -> Self {
        Self {
            name,
            unit,
            scale,
            usual,
        }
    }

    /// Value of the knob at `turn`, from 0.0 to 1.0. A choice gives its index.
    pub fn value(&self, turn: f32) -> f32 {
        let turn = turn.clamp(0.0, 1.0);
        match self.scale {
            Scale::Linear(from, to) => from + turn * (to - from),
            Scale::Exponential(from, to) => from * (to / from).powf(turn),
            Scale::Centred(most) => {
                let side = 2.0 * turn - 1.0;
                most * side * side.abs()
            }
            Scale::Choice(names) => (turn * names.len().saturating_sub(1) as f32).round(),
        }
    }

    /// The turn that gives `value`, the opposite of [`Self::value`].
    pub fn turn(&self, value: f32) -> f32 {
        let turn = match self.scale {
            Scale::Linear(from, to) => (value - from) / (to - from),
            Scale::Exponential(from, to) => (value.max(from) / from).ln() / (to / from).ln(),
            Scale::Centred(most) => {
                let side = (value.abs() / most).sqrt().copysign(value);
                0.5 * (side + 1.0)
            }
            Scale::Choice(names) => value / names.len().saturating_sub(1).max(1) as f32,
        };
        turn.clamp(0.0, 1.0)
    }
}

const RATE: Knob = Knob::new("Rate", "Hz", Scale::Exponential(0.02, 10.0), 0.5);
const DEPTH: Knob = Knob::new("Depth", "%", Scale::Linear(0.0, 100.0), 50.0);
const FEEDBACK: Knob = Knob::new("Feedback", "%", Scale::Linear(-95.0, 95.0), 30.0);

const DISTORTIONS: &[&str] = &["Soft", "Hard", "Fold", "Rectify"];
const DELAY_MODES: &[&str] = &["Feedback", "Ping-Pong", "Multi-Tap"];
const FILTERS: &[&str] = &[
    "Low 12", "Low 24", "High 12", "High 24", "Band 12", "Band 24", "Notch", "Comb", "Formant",
    "Ladder", "Acid", "Diffuser",
];
const DIVISIONS: &[&str] = &[
    "8 bars", "4 bars", "2 bars", "1 bar", "1/2", "1/2T", "1/4.", "1/4", "1/4T", "1/8.", "1/8",
    "1/8T", "1/16.", "1/16", "1/16T", "1/32", "1/64",
];

impl EffectKind {
    /// Knobs of the effect in the order of its controls.
    pub fn knobs(self) -> &'static [Knob] {
        match self {
            Self::Empty | Self::SplitMidSide | Self::SplitLeftRight => &[],
            Self::Distortion => {
                &const {
                    [
                        Knob::new("Drive", "dB", Scale::Linear(0.0, 48.0), 12.0),
                        Knob::new("Shape", "", Scale::Choice(DISTORTIONS), 0.0),
                        Knob::new("Tone", "Hz", Scale::Exponential(200.0, 20_000.0), 20_000.0),
                        Knob::new("Output", "dB", Scale::Linear(-24.0, 12.0), -3.0),
                    ]
                }
            }
            Self::BitCrusher => {
                &const {
                    [
                        Knob::new("Bits", "bits", Scale::Linear(1.0, 16.0), 8.0),
                        Knob::new("Rate", "Hz", Scale::Exponential(200.0, 48_000.0), 12_000.0),
                    ]
                }
            }
            Self::Chorus => &[RATE, DEPTH],
            Self::Flanger => &[RATE, DEPTH, FEEDBACK],
            Self::Phaser => {
                &const {
                    [
                        RATE,
                        DEPTH,
                        FEEDBACK,
                        Knob::new("Centre", "Hz", Scale::Exponential(100.0, 8_000.0), 800.0),
                    ]
                }
            }
            Self::Delay => {
                &const {
                    [
                        Knob::new("Time", "", Scale::Choice(DIVISIONS), 9.0),
                        Knob::new("Feedback", "%", Scale::Linear(0.0, 95.0), 35.0),
                        Knob::new("Mode", "", Scale::Choice(DELAY_MODES), 0.0),
                    ]
                }
            }
            Self::Reverb => {
                &const {
                    [
                        Knob::new("Time", "s", Scale::Exponential(0.2, 15.0), 1.8),
                        Knob::new("Size", "%", Scale::Linear(50.0, 150.0), 100.0),
                        Knob::new(
                            "Damping",
                            "Hz",
                            Scale::Exponential(500.0, 20_000.0),
                            8_000.0,
                        ),
                        Knob::new("Pre-Delay", "ms", Scale::Linear(0.0, 250.0), 15.0),
                    ]
                }
            }
            Self::Convolution => {
                &const { [Knob::new("Level", "dB", Scale::Linear(-24.0, 24.0), 0.0)] }
            }
            Self::FrequencyShifter => {
                &const { [Knob::new("Shift", "Hz", Scale::Centred(5_000.0), 50.0)] }
            }
            Self::Filter => {
                &const {
                    [
                        Knob::new("Cutoff", "Hz", Scale::Exponential(20.0, 20_000.0), 2_000.0),
                        Knob::new("Resonance", "%", Scale::Linear(0.0, 100.0), 20.0),
                        Knob::new("Drive", "dB", Scale::Linear(0.0, 36.0), 0.0),
                        Knob::new("Type", "", Scale::Choice(FILTERS), 1.0),
                    ]
                }
            }
            Self::Equalizer => {
                &const {
                    [
                        Knob::new("Low", "dB", Scale::Linear(-18.0, 18.0), 0.0),
                        Knob::new("Mid", "dB", Scale::Linear(-18.0, 18.0), 0.0),
                        Knob::new(
                            "Mid Freq",
                            "Hz",
                            Scale::Exponential(100.0, 10_000.0),
                            1_000.0,
                        ),
                        Knob::new("High", "dB", Scale::Linear(-18.0, 18.0), 0.0),
                    ]
                }
            }
            Self::Compressor => {
                &const {
                    [
                        Knob::new("Threshold", "dB", Scale::Linear(-60.0, 0.0), -18.0),
                        Knob::new("Ratio", ":1", Scale::Exponential(1.0, 20.0), 4.0),
                        Knob::new("Attack", "ms", Scale::Exponential(0.1, 300.0), 10.0),
                        Knob::new("Makeup", "dB", Scale::Linear(-24.0, 24.0), 0.0),
                    ]
                }
            }
            Self::Utility => {
                &const {
                    [
                        Knob::new("Level", "dB", Scale::Linear(-60.0, 12.0), 0.0),
                        Knob::new("Pan", "%", Scale::Linear(-100.0, 100.0), 0.0),
                        Knob::new("Width", "%", Scale::Linear(0.0, 200.0), 100.0),
                    ]
                }
            }
            Self::SplitBands => {
                &const {
                    [Knob::new(
                        "Frequency",
                        "Hz",
                        Scale::Exponential(40.0, 16_000.0),
                        200.0,
                    )]
                }
            }
        }
    }

    /// Mix of a newly added effect.
    pub fn usual_mix(self) -> f32 {
        match self {
            Self::Chorus | Self::Flanger | Self::Phaser => 0.5,
            Self::Delay | Self::Convolution => 0.3,
            Self::Reverb => 0.25,
            _ => 1.0,
        }
    }

    fn is_split(self) -> bool {
        matches!(
            self,
            Self::SplitBands | Self::SplitMidSide | Self::SplitLeftRight
        )
    }
}

impl EffectSlotParams {
    /// Sets the controls for an effect of this kind. Knobs without a value get their usual one.
    pub fn set_up(&mut self, kind: EffectKind, mix: f32, values: &[f32]) {
        self.enabled.set_base(true);
        self.mix.set_base(mix);
        let params = [
            &mut self.first,
            &mut self.second,
            &mut self.third,
            &mut self.fourth,
        ];
        for (index, (param, knob)) in params.into_iter().zip(kind.knobs()).enumerate() {
            let value = values.get(index).copied().unwrap_or(knob.usual);
            param.set_base(knob.turn(value));
        }
    }
}

// =====================================
// Effects
// =====================================

type Values = [f32; KNOBS];

/// An effect that works on a stretch of at most [`CONTROL`] samples.
trait Effect: Send {
    /// Takes over changed knobs, already in their own units.
    fn set(&mut self, _values: &Values, _bpm: f64) {}

    fn process(&mut self, left: &mut [f32], right: &mut [f32]);

    /// Forgets the sound so far, without allocating.
    fn reset(&mut self) {}

    /// Moves gliding settings straight to where they are going.
    fn settle(&mut self) {}
}

fn percent(value: f32) -> NormalizedF32 {
    NormalizedF32::new(value / 100.0)
}

fn full() -> NormalizedF32 {
    NormalizedF32::new(1.0)
}

/// These effects are strongest with as much dry sound as moved sound.
fn half() -> NormalizedF32 {
    NormalizedF32::new(0.5)
}

struct Distortion {
    drive: f32,
    shape: TransferShape,
    output: f32,
    tone: VoiceFilter,
}

impl Effect for Distortion {
    fn set(&mut self, values: &Values, _bpm: f64) {
        let [drive, shape, tone, output] = *values;
        self.drive = Db::new(drive).to_linear().get();
        self.shape = match shape as usize {
            0 => TransferShape::SoftClip,
            1 => TransferShape::HardClip,
            2 => TransferShape::LinearFold,
            _ => TransferShape::FullRectify,
        };
        self.output = Db::new(output).to_linear().get();
        self.tone.set(&VoiceFilterSettings {
            kind: VoiceFilterType::Lp12,
            cutoff_hz: tone,
            resonance: NormalizedF32::new(0.0),
            drive: Db::new(0.0),
        });
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        let shape = self.shape.function();
        for sample in left.iter_mut().chain(right.iter_mut()) {
            *sample = shape(*sample * self.drive) * self.output;
        }
        self.tone.process(left, right);
    }

    fn reset(&mut self) {
        self.tone.reset();
    }
}

struct Crusher {
    effect: BitCrusher,
    settings: BitCrusherSettings,
}

impl Effect for Crusher {
    fn set(&mut self, values: &Values, _bpm: f64) {
        [self.settings.bits, self.settings.rate_hz, ..] = *values;
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.effect.process(&self.settings, left, right);
    }

    fn reset(&mut self) {
        self.effect.reset();
    }
}

struct ChorusUnit {
    effect: Chorus,
    settings: ChorusSettings,
}

impl Effect for ChorusUnit {
    fn set(&mut self, values: &Values, _bpm: f64) {
        self.settings.rate_hz = values[0];
        self.settings.depth = percent(values[1]);
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.effect.process(&self.settings, left, right);
    }

    fn reset(&mut self) {
        self.effect.reset();
    }
}

struct FlangerUnit {
    effect: Flanger,
    settings: FlangerSettings,
}

impl Effect for FlangerUnit {
    fn set(&mut self, values: &Values, _bpm: f64) {
        self.settings.rate_hz = values[0];
        self.settings.depth = percent(values[1]);
        self.settings.feedback = BipolarF32::new(values[2] / 100.0);
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.effect.process(&self.settings, left, right);
    }

    fn reset(&mut self) {
        self.effect.reset();
    }
}

struct PhaserUnit {
    effect: Phaser,
    settings: PhaserSettings,
}

impl Effect for PhaserUnit {
    fn set(&mut self, values: &Values, _bpm: f64) {
        self.settings.rate_hz = values[0];
        self.settings.depth = percent(values[1]);
        self.settings.feedback = BipolarF32::new(values[2] / 100.0);
        self.settings.centre_hz = values[3];
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.effect.process(&self.settings, left, right);
    }

    fn reset(&mut self) {
        self.effect.reset();
    }
}

struct DelayUnit(DelayDsp<SimpleDelayMode>);

impl Effect for DelayUnit {
    fn set(&mut self, values: &Values, bpm: f64) {
        let division = BeatDivision::from_index(values[0] as usize);
        let beat_ms = 60_000.0 / bpm.max(1.0);
        self.0.delay_ms.set_base(division.beats() * beat_ms);
        self.0.feedback.set_base(f64::from(values[1]) / 100.0);
        self.0
            .delay_type
            .set_base(SimpleDelayMode::from_index(values[2] as usize));
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len();
        let mut wide = [[0.0_f64; CONTROL]; 2];
        for (wide, samples) in wide.iter_mut().zip([&*left, &*right]) {
            for (wide, sample) in wide.iter_mut().zip(samples) {
                *wide = f64::from(*sample);
            }
        }
        let [wide_left, wide_right] = &mut wide;
        self.0
            .process_block(&mut [&mut wide_left[..frames], &mut wide_right[..frames]]);
        for (wide, samples) in wide.iter().zip([left, right]) {
            for (wide, sample) in wide.iter().zip(samples) {
                *sample = *wide as f32;
            }
        }
    }

    fn reset(&mut self) {
        self.0.reset();
    }

    fn settle(&mut self) {
        self.0.settle_parameters();
    }
}

impl Effect for FdnReverb {
    fn set(&mut self, values: &Values, _bpm: f64) {
        let [seconds, size, damping, pre_delay] = values.map(f64::from);
        self.decay.seconds.set_base(seconds);
        self.space.size.set_base(size / 100.0);
        self.decay.damping_hz.set_base(damping);
        self.space.pre_delay_ms.set_base(pre_delay);
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (left, right) in left.iter_mut().zip(right) {
            let mut frame = [f64::from(*left), f64::from(*right)];
            self.process_frame(&mut frame);
            [*left, *right] = frame.map(|sample| sample as f32);
        }
    }

    fn reset(&mut self) {
        Self::reset(self);
    }

    fn settle(&mut self) {
        self.settle_parameters();
    }
}

struct ConvolutionUnit {
    convolver: Convolver,
    impulse: Arc<ImpulseResponse>,
    gain: f32,
}

impl Effect for ConvolutionUnit {
    fn set(&mut self, values: &Values, _bpm: f64) {
        self.gain = Db::new(values[0]).to_linear().get();
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.convolver.process(&self.impulse, full(), left, right);
        for sample in left.iter_mut().chain(right) {
            *sample *= self.gain;
        }
    }

    fn reset(&mut self) {
        self.convolver.reset();
    }
}

struct ShifterUnit {
    effect: FrequencyShifter,
    settings: FrequencyShifterSettings,
}

impl Effect for ShifterUnit {
    fn set(&mut self, values: &Values, _bpm: f64) {
        self.settings.shift_hz = values[0];
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.effect.process(&self.settings, left, right);
    }

    fn reset(&mut self) {
        self.effect.reset();
    }
}

struct FilterUnit(VoiceFilter);

impl Effect for FilterUnit {
    fn set(&mut self, values: &Values, _bpm: f64) {
        self.0.set(&VoiceFilterSettings {
            kind: VoiceFilterType::from_index(values[3] as usize),
            cutoff_hz: values[0],
            resonance: percent(values[1]),
            drive: Db::new(values[2]),
        });
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.0.process(left, right);
    }

    fn reset(&mut self) {
        self.0.reset();
    }
}

struct EqualizerUnit {
    bank: FilterBank,
    sample_rate: f32,
}

impl Effect for EqualizerUnit {
    fn set(&mut self, values: &Values, _bpm: f64) {
        let [low, mid, mid_hertz, high] = *values;
        for (band, (kind, hertz, gain)) in [
            (BiquadFilterType::LowShelf, 150.0, low),
            (BiquadFilterType::Peaking, mid_hertz, mid),
            (BiquadFilterType::HighShelf, 5_000.0, high),
        ]
        .into_iter()
        .enumerate()
        {
            let hertz = f32::min(hertz, self.sample_rate * 0.45);
            let coefficients = kind.get_coefficients(hertz, 0.8, Db::new(gain), self.sample_rate);
            for channel in 0..2 {
                self.bank.set_band(band, channel, &coefficients, 1);
            }
        }
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        let mut frames = [Frame::ZERO; CONTROL];
        let frames = &mut frames[..left.len()];
        load(left, right, frames);
        self.bank.process(frames);
        store(frames, left, right);
    }

    fn reset(&mut self) {
        self.bank.reset();
    }
}

impl Effect for Compressor {
    fn set(&mut self, values: &Values, _bpm: f64) {
        let [threshold, ratio, attack, makeup] = values.map(f64::from);
        self.settings.threshold.set_base(Db::new(threshold));
        self.settings.ratio.set_base(ratio);
        self.settings.attack_ms.set_base(attack);
        self.settings.makeup.set_base(Db::new(makeup));
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        Self::process(self, &mut [left, right]);
    }

    fn reset(&mut self) {
        Self::reset(self);
    }

    fn settle(&mut self) {
        self.settle_parameters();
    }
}

#[derive(Default)]
struct Utility {
    gains: [f32; 2],
    width: f32,
}

impl Effect for Utility {
    fn set(&mut self, values: &Values, _bpm: f64) {
        let gain = fader_gain(values[0]);
        self.gains = pan_gains(values[1] / 100.0).map(|side| side * gain);
        self.width = values[2] / 100.0;
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (left, right) in left.iter_mut().zip(right) {
            let middle = 0.5 * (*left + *right);
            let side = 0.5 * (*left - *right) * self.width;
            *left = (middle + side) * self.gains[0];
            *right = (middle - side) * self.gains[1];
        }
    }
}

fn load(left: &[f32], right: &[f32], frames: &mut [Frame]) {
    for ((frame, left), right) in frames.iter_mut().zip(left).zip(right) {
        *frame = Frame::from([*left, *right, 0.0, 0.0]);
    }
}

fn store(frames: &[Frame], left: &mut [f32], right: &mut [f32]) {
    for ((frame, left), right) in frames.iter().zip(left).zip(right) {
        let lanes = frame.to_array();
        (*left, *right) = (lanes[0], lanes[1]);
    }
}

/// Builds an effect. Allocates. `impulse` is the response of a convolution.
fn build(
    kind: EffectKind,
    impulse: Option<Arc<ImpulseResponse>>,
    sample_rate: f32,
) -> Option<Box<dyn Effect>> {
    let rate = f64::from(sample_rate);
    Some(match kind {
        EffectKind::Distortion => Box::new(Distortion {
            drive: 1.0,
            shape: TransferShape::SoftClip,
            output: 1.0,
            tone: VoiceFilter::new(sample_rate),
        }),
        EffectKind::BitCrusher => Box::new(Crusher {
            effect: BitCrusher::new(sample_rate),
            settings: BitCrusherSettings {
                bits: 16.0,
                rate_hz: sample_rate,
                mix: full(),
            },
        }),
        EffectKind::Chorus => Box::new(ChorusUnit {
            effect: Chorus::new(sample_rate),
            settings: ChorusSettings {
                rate_hz: 0.5,
                depth: half(),
                delay_ms: 12.0,
                voices: 3,
                spread: half(),
                mix: half(),
            },
        }),
        EffectKind::Flanger => Box::new(FlangerUnit {
            effect: Flanger::new(sample_rate),
            settings: FlangerSettings {
                rate_hz: 0.5,
                depth: half(),
                delay_ms: 0.5,
                feedback: BipolarF32::new(0.0),
                spread: half(),
                mix: half(),
            },
        }),
        EffectKind::Phaser => Box::new(PhaserUnit {
            effect: Phaser::new(sample_rate),
            settings: PhaserSettings {
                stages: PHASER_STAGES,
                rate_hz: 0.5,
                centre_hz: 1_000.0,
                depth: half(),
                feedback: BipolarF32::new(0.0),
                spread: half(),
                mix: half(),
            },
        }),
        EffectKind::Delay => {
            let mut delay = DelayDsp::default();
            delay.dry_mix.set_base(Linear::new(0.0));
            delay.wet_mix.set_base(Linear::new(1.0));
            delay.prepare(sample_rate as u32, 2);
            Box::new(DelayUnit(delay))
        }
        EffectKind::Reverb => {
            let mut reverb = FdnReverb::hall();
            reverb.levels.dry.set_base(Linear::new(0.0));
            reverb.levels.early.set_base(Linear::new(0.4));
            reverb.levels.wet.set_base(Linear::new(0.8));
            reverb.prepare(rate, 2);
            Box::new(reverb)
        }
        EffectKind::Convolution => Box::new(ConvolutionUnit {
            convolver: Convolver::new(sample_rate),
            impulse: impulse?,
            gain: 1.0,
        }),
        EffectKind::FrequencyShifter => Box::new(ShifterUnit {
            effect: FrequencyShifter::new(sample_rate),
            settings: FrequencyShifterSettings {
                shift_hz: 0.0,
                mix: full(),
            },
        }),
        EffectKind::Filter => Box::new(FilterUnit(VoiceFilter::new(sample_rate))),
        EffectKind::Equalizer => Box::new(EqualizerUnit {
            bank: FilterBank::new(3),
            sample_rate,
        }),
        EffectKind::Compressor => {
            let mut compressor = Compressor::default();
            compressor.prepare(rate);
            Box::new(compressor)
        }
        EffectKind::Utility => Box::new(Utility::default()),
        EffectKind::Empty
        | EffectKind::SplitBands
        | EffectKind::SplitMidSide
        | EffectKind::SplitLeftRight => return None,
    })
}

// =====================================
// Chain
// =====================================

/// Controls of one place in the rack: whether it is on, its mix, and its knobs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotControls {
    pub enabled: bool,
    pub turns: [f32; EFFECT_CONTROLS],
}

struct Slot {
    kind: EffectKind,
    part: SplitPart,
    effect: Option<Box<dyn Effect>>,
    splitter: Option<Box<BandSplitter>>,
    enabled: bool,
    mix: f32,
    /// Knobs and tempo the effect is set to.
    applied: Option<(Values, f64)>,
}

/// Effects in playing order.
pub struct Chain {
    slots: [Slot; EFFECT_SLOTS],
    order: [usize; EFFECT_SLOTS],
    in_use: bool,
    silent_samples: usize,
    rest_after: usize,
}

impl Chain {
    /// Allocates; only for preparing. `impulse` gives the response for the convolution at a
    /// place.
    pub fn new(
        layout: &RackChain,
        sample_rate: f32,
        impulse: impl Fn(usize) -> Option<Arc<ImpulseResponse>>,
    ) -> Self {
        let rest_after = (REST_SECONDS * sample_rate) as usize;
        Self {
            slots: from_fn(|index| {
                let slot = &layout.slots[index];
                let splitter = (slot.kind == EffectKind::SplitBands).then(|| {
                    let mut splitter = BandSplitter::default();
                    splitter.prepare(f64::from(sample_rate));
                    Box::new(splitter)
                });
                Slot {
                    kind: slot.kind,
                    part: slot.part,
                    effect: build(slot.kind, impulse(index), sample_rate),
                    splitter,
                    enabled: false,
                    mix: 0.0,
                    applied: None,
                }
            }),
            order: layout.order,
            in_use: layout
                .slots
                .iter()
                .any(|slot| slot.kind != EffectKind::Empty),
            silent_samples: rest_after,
            rest_after,
        }
    }

    /// Silences every effect, without allocating.
    pub fn reset(&mut self) {
        self.settle();
        for slot in &mut self.slots {
            if let Some(effect) = &mut slot.effect {
                effect.reset();
            }
            if let Some(splitter) = &mut slot.splitter {
                splitter.reset();
            }
        }
        self.silent_samples = self.rest_after;
    }

    /// Lets the knobs jump to their next setting instead of gliding there.
    pub fn settle(&mut self) {
        self.slots.iter_mut().for_each(|slot| slot.applied = None);
    }

    pub fn is_in_use(&self) -> bool {
        self.in_use
    }

    /// Whether echoes and reverb may still be heard.
    pub fn is_resting(&self) -> bool {
        !self.in_use || self.silent_samples >= self.rest_after
    }

    pub fn set(&mut self, index: usize, controls: &SlotControls, bpm: f64) {
        let slot = &mut self.slots[index];
        if slot.kind == EffectKind::Empty {
            return;
        }
        let first = slot.applied.is_none();
        slot.enabled = controls.enabled;
        let [mix, turns @ ..] = controls.turns;
        slot.mix = mix.clamp(0.0, 1.0);

        let mut values = [0.0; KNOBS];
        for ((value, knob), turn) in values.iter_mut().zip(slot.kind.knobs()).zip(turns) {
            *value = knob.value(turn);
        }
        if slot.applied == Some((values, bpm)) {
            return;
        }
        slot.applied = Some((values, bpm));
        if let Some(effect) = &mut slot.effect {
            effect.set(&values, bpm);
            if first {
                effect.settle();
            }
        }
        if let Some(splitter) = &mut slot.splitter {
            splitter.configure(2, [f64::from(values[0]); MAX_SPLITS]);
            if first {
                splitter.settle();
            }
        }
    }

    /// Runs at most [`CONTROL`] samples through the effects.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        if !self.in_use {
            return;
        }
        let silent_input = is_silent(left) && is_silent(right);
        if silent_input && self.silent_samples >= self.rest_after {
            left.fill(0.0);
            right.fill(0.0);
            return;
        }

        // While the sound is split, `second` holds its second part.
        let mut second = [[0.0; CONTROL]; 2];
        let frames = left.len();
        let mut split = false;
        for index in self.order {
            let slot = &mut self.slots[index];
            if slot.kind == EffectKind::Empty || !slot.enabled {
                continue;
            }
            let [second_left, second_right] = &mut second;
            let second_left = &mut second_left[..frames];
            let second_right = &mut second_right[..frames];

            if split && (slot.kind.is_split() || slot.part == SplitPart::Both) {
                join(left, second_left);
                join(right, second_right);
                split = false;
            }
            if slot.kind.is_split() {
                slot.split([&mut *left, &mut *right], [second_left, second_right]);
                split = true;
            } else if split && slot.part == SplitPart::Second {
                slot.process(second_left, second_right);
            } else {
                slot.process(left, right);
            }
        }
        if split {
            join(left, &mut second[0][..frames]);
            join(right, &mut second[1][..frames]);
        }

        if silent_input && is_silent(left) && is_silent(right) {
            self.silent_samples += frames;
        } else {
            self.silent_samples = 0;
        }
    }
}

impl Slot {
    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        let Some(effect) = &mut self.effect else {
            return;
        };
        let mut dry = [[0.0; CONTROL]; 2];
        dry[0][..left.len()].copy_from_slice(left);
        dry[1][..right.len()].copy_from_slice(right);
        effect.process(left, right);

        for (dry, wet) in dry.iter().zip([left, right]) {
            for (dry, wet) in dry.iter().zip(wet) {
                *wet = dry + self.mix * (*wet - dry);
            }
        }
    }

    /// Leaves the first part of a sound where it is and writes the other one to `second`. The
    /// two always add up to the whole.
    fn split(&mut self, [left, right]: [&mut [f32]; 2], second: [&mut [f32]; 2]) {
        let [second_left, second_right] = second;
        match (self.kind, &mut self.splitter) {
            (EffectKind::SplitBands, Some(splitter)) => {
                let mut from = 0;
                while from < left.len() {
                    let frames = splitter.next_frames().min(left.len() - from);
                    let to = from + frames;
                    let mut bands = [[Frame::ZERO; CHUNK]; MAX_BANDS];
                    load(&left[from..to], &right[from..to], &mut bands[0]);
                    splitter.split(&mut bands, frames);
                    store(&bands[0], &mut left[from..to], &mut right[from..to]);
                    store(
                        &bands[1],
                        &mut second_left[from..to],
                        &mut second_right[from..to],
                    );
                    from = to;
                }
            }
            (EffectKind::SplitMidSide, _) => {
                for index in 0..left.len() {
                    let middle = 0.5 * (left[index] + right[index]);
                    second_left[index] = left[index] - middle;
                    second_right[index] = right[index] - middle;
                    left[index] = middle;
                    right[index] = middle;
                }
            }
            _ => {
                second_left.fill(0.0);
                second_right.copy_from_slice(right);
                right.fill(0.0);
            }
        }
    }
}

fn join(target: &mut [f32], part: &mut [f32]) {
    for (target, part) in target.iter_mut().zip(part) {
        *target += *part;
    }
}

fn is_silent(samples: &[f32]) -> bool {
    samples.iter().all(|sample| sample.abs() < SILENCE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generator::wavi::patch::RackSlot;
    use karbeat_dsp::{convolution::BuiltinImpulse, granular::SourceAudio, noise::NoiseGenerator};

    const RATE: f32 = 48_000.0;

    fn noise(seed: u32, frames: usize) -> Vec<f32> {
        let mut generator = NoiseGenerator::new(seed);
        (0..frames).map(|_| generator.uniform()).collect()
    }

    fn chain(slots: &[(EffectKind, SplitPart)]) -> Chain {
        let mut layout = RackChain::default();
        for (slot, (kind, part)) in layout.slots.iter_mut().zip(slots) {
            *slot = RackSlot {
                kind: *kind,
                part: *part,
                ..RackSlot::default()
            };
        }
        let samples = BuiltinImpulse::Room.render(RATE);
        let source = SourceAudio {
            samples: &samples,
            channels: 2,
            sample_rate: RATE,
        };
        let impulse = ImpulseResponse::new(&source, RATE).map(Arc::new);
        Chain::new(&layout, RATE, |_| impulse.clone())
    }

    fn turn(chain: &mut Chain, turns: [f32; EFFECT_CONTROLS]) {
        for index in 0..EFFECT_SLOTS {
            let controls = SlotControls {
                enabled: true,
                turns,
            };
            chain.set(index, &controls, 120.0);
        }
    }

    fn play(chain: &mut Chain, input: &[f32], other: &[f32], block: usize) -> [Vec<f32>; 2] {
        let mut left = input.to_vec();
        let mut right = other.to_vec();
        for (left, right) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
            chain.process(left, right);
        }
        [left, right]
    }

    fn all_kinds() -> impl Iterator<Item = EffectKind> {
        (0..EffectKind::variants().len()).map(EffectKind::from_index)
    }

    #[test]
    fn every_effect_stays_finite_and_ignores_the_block_size() {
        let left = noise(1, 24_000);
        let right = noise(2, 24_000);
        for kind in all_kinds() {
            for knobs in [0.0, 0.5, 1.0] {
                let run = |block| {
                    let mut chain = chain(&[(kind, SplitPart::Both)]);
                    turn(&mut chain, [1.0, knobs, knobs, knobs, knobs]);
                    play(&mut chain, &left, &right, block)
                };
                let whole = run(CONTROL);
                let loudest = whole
                    .iter()
                    .flatten()
                    .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
                assert!(loudest.is_finite() && loudest < 300.0, "{kind:?} {loudest}");
                assert!(
                    run(7) == whole,
                    "{kind:?} at {knobs} depends on the block size"
                );
            }
        }
    }

    #[test]
    fn a_turn_and_its_value_belong_together() {
        for knob in all_kinds().flat_map(EffectKind::knobs) {
            for turn in [0.0, 0.25, 0.5, 1.0] {
                let value = knob.value(turn);
                let again = knob.value(knob.turn(value));
                let allowed = 1.0e-3 * value.abs().max(1.0);
                assert!((again - value).abs() < allowed, "{knob:?} at {turn}");
            }
        }
    }

    #[test]
    fn the_parts_of_a_split_add_up() {
        let left = noise(3, 9_600);
        let right = noise(4, 9_600);
        for kind in [EffectKind::SplitMidSide, EffectKind::SplitLeftRight] {
            let mut chain = chain(&[(kind, SplitPart::Both)]);
            turn(&mut chain, [1.0, 0.5, 0.5, 0.5, 0.5]);
            let output = play(&mut chain, &left, &right, CONTROL);
            for (output, input) in output.iter().flatten().zip(left.iter().chain(&right)) {
                assert!((output - input).abs() < 1.0e-5, "{kind:?}");
            }
        }
    }

    #[test]
    fn an_effect_works_on_its_part_only() {
        // The utility at its lowest level removes the part it works on.
        let left = noise(5, 960);
        let right = noise(6, 960);
        let silenced = |part| {
            let mut chain = chain(&[
                (EffectKind::SplitLeftRight, SplitPart::Both),
                (EffectKind::Utility, part),
            ]);
            turn(&mut chain, [1.0, 0.0, 0.5, 0.5, 0.5]);
            play(&mut chain, &left, &right, CONTROL).map(|channel| is_silent(&channel))
        };
        assert_eq!(silenced(SplitPart::First), [true, false]);
        assert_eq!(silenced(SplitPart::Second), [false, true]);
        assert_eq!(silenced(SplitPart::Both), [true, true]);
    }

    #[test]
    fn a_silent_chain_rests_and_wakes_up() {
        let mut chain = chain(&[(EffectKind::Reverb, SplitPart::Both)]);
        turn(&mut chain, [1.0, 0.0, 0.5, 0.5, 0.0]);
        let silence = vec![0.0; (RATE * 8.0) as usize];
        let sound = noise(7, 4_800);
        play(&mut chain, &sound, &sound, CONTROL);
        assert!(!chain.is_resting());
        play(&mut chain, &silence, &silence, CONTROL);
        assert!(chain.is_resting());
        let [left, _] = play(&mut chain, &sound, &sound, CONTROL);
        assert!(!is_silent(&left));
        assert!(!chain.is_resting());
    }
}
