//! What Wavi saves besides its parameters: drawn waves and shapes, clips, and the effect rack.
//!
//! Changing any of it means preparing new tables or effects, so the project stores the new
//! patch and installs a freshly built synth instead of telling the playing one.

#![allow(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "samples are clamped before they are stored in 16 bits"
)]

use std::array::from_fn;

pub use karbeat_dsp::{
    convolution::BuiltinImpulse,
    modulation_lfo::LfoPoint,
    wavetable::{BuiltinTable, FRAME_SIZE, harmonics_of},
};
use karbeat_dsp::{
    modulation_lfo::MAX_LFO_POINTS,
    wavetable::{MAX_FRAMES, Wavetable},
};
use karbeat_macros::EnumParam;
use serde::{Deserialize, Serialize};

use super::{
    matrix::{EFFECT_CHAINS, EFFECT_SLOTS, OSCILLATORS},
    sequencer::{ArpStep, CLIP_COUNT, MAX_ARP_STEPS, NoteClip},
};

/// Longest name of a table, in characters.
const MAX_NAME: usize = 64;

/// A wavetable the user drew or loaded.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
pub struct TableData {
    pub name: String,
    /// Frames of [`FRAME_SIZE`] samples in a row, 16 bits each, lowest byte first.
    #[serde(with = "karbeat_utils::base64_bytes")]
    samples: Vec<u8>,
}

impl TableData {
    /// Stores frames of [`FRAME_SIZE`] samples from -1.0 to 1.0. Whole frames are kept, up to
    /// [`MAX_FRAMES`].
    pub fn new(name: &str, samples: &[f32]) -> Self {
        Self {
            name: name.chars().take(MAX_NAME).collect(),
            samples: samples
                .as_chunks::<FRAME_SIZE>()
                .0
                .iter()
                .take(MAX_FRAMES)
                .flatten()
                .flat_map(|sample| {
                    let limited = if sample.is_finite() {
                        sample.clamp(-1.0, 1.0)
                    } else {
                        0.0
                    };
                    ((limited * f32::from(i16::MAX)).round() as i16).to_le_bytes()
                })
                .collect(),
        }
    }

    pub fn samples(&self) -> Vec<f32> {
        self.samples
            .as_chunks::<2>()
            .0
            .iter()
            .map(|bytes| f32::from(i16::from_le_bytes(*bytes)) / f32::from(i16::MAX))
            .collect()
    }

    /// The playable table, or `None` when there is no whole frame.
    pub fn build(&self) -> Option<Wavetable> {
        let samples = self.samples();
        let whole = samples.as_chunks::<FRAME_SIZE>().0.len();
        let frames = samples.get(..whole.checked_mul(FRAME_SIZE)?)?;
        Wavetable::from_samples(frames, FRAME_SIZE).ok()
    }
}

/// The drawings of one LFO. Each mode keeps its own, so switching modes loses nothing.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct LfoDrawing {
    pub shape: Vec<LfoPoint>,
    pub path: Vec<LfoPoint>,
}

impl Default for LfoDrawing {
    fn default() -> Self {
        let point = |x, y| LfoPoint { x, y, tension: 0.0 };
        Self {
            shape: vec![point(0.0, -1.0), point(0.5, 1.0), point(1.0, -1.0)],
            path: vec![
                point(0.5, 0.0),
                point(1.0, 0.5),
                point(0.5, 1.0),
                point(0.0, 0.5),
            ],
        }
    }
}

/// An effect of the rack.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum EffectKind {
    #[default]
    Empty,
    Distortion,
    BitCrusher,
    Chorus,
    Flanger,
    Phaser,
    Delay,
    Reverb,
    Convolution,
    FrequencyShifter,
    Filter,
    Equalizer,
    Compressor,
    /// Level, pan, and stereo width.
    Utility,
    /// Splits the sound for the effects after it: lows and highs.
    SplitBands,
    /// Splits the sound for the effects after it: middle and sides.
    SplitMidSide,
    /// Splits the sound for the effects after it: left and right.
    SplitLeftRight,
}

/// Part of a split sound an effect works on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum SplitPart {
    /// The whole sound: the parts are put together again before the effect.
    #[default]
    Both,
    /// Lows, middle, or left.
    First,
    /// Highs, sides, or right.
    Second,
}

/// One place in the rack.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
pub struct RackSlot {
    pub kind: EffectKind,
    #[serde(default)]
    pub part: SplitPart,
    /// Response of a convolution without an audio source.
    #[serde(default)]
    pub impulse: BuiltinImpulse,
    /// Project audio source a convolution uses as its response.
    #[serde(default)]
    pub impulse_source: Option<u64>,
}

/// A row of effects.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct RackChain {
    pub slots: [RackSlot; EFFECT_SLOTS],
    /// Slots in playing order. Moving an effect changes only this, so its knobs, automation,
    /// and modulation stay with it.
    pub order: [usize; EFFECT_SLOTS],
}

impl Default for RackChain {
    fn default() -> Self {
        Self {
            slots: [RackSlot::default(); EFFECT_SLOTS],
            order: from_fn(|index| index),
        }
    }
}

/// Everything besides the parameters.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct WaviPatch {
    /// Name of the preset the patch came from.
    pub preset: Option<String>,
    /// Tables that take the place of the built-in ones.
    pub tables: [Option<TableData>; OSCILLATORS],
    /// Project audio sources of granular and spectral oscillators.
    pub sources: [Option<u64>; OSCILLATORS],
    pub lfos: [LfoDrawing; 4],
    pub arp_steps: Vec<ArpStep>,
    pub clips: Vec<NoteClip>,
    pub rack: [RackChain; EFFECT_CHAINS],
    /// Start of everything random, so that a project always sounds the same.
    pub seed: u32,
}

impl Default for WaviPatch {
    fn default() -> Self {
        Self {
            preset: None,
            tables: from_fn(|_| None),
            sources: [None; OSCILLATORS],
            lfos: from_fn(|_| LfoDrawing::default()),
            arp_steps: vec![ArpStep::default(); 16],
            clips: vec![NoteClip::default(); CLIP_COUNT],
            rack: from_fn(|_| RackChain::default()),
            seed: 0x5741_5649,
        }
    }
}

impl WaviPatch {
    /// Brings a loaded or edited patch into the limits the synth relies on.
    pub fn sanitize(&mut self) {
        for drawing in &mut self.lfos {
            for (points, lowest) in [(&mut drawing.shape, -1.0), (&mut drawing.path, 0.0)] {
                points.retain(|point| {
                    point.x.is_finite() && point.y.is_finite() && point.tension.is_finite()
                });
                points.truncate(MAX_LFO_POINTS);
                for point in points {
                    point.x = point.x.clamp(0.0, 1.0);
                    point.y = point.y.clamp(lowest, 1.0);
                    point.tension = point.tension.clamp(-1.0, 1.0);
                }
            }
        }
        self.arp_steps.truncate(MAX_ARP_STEPS);
        for step in &mut self.arp_steps {
            step.level = if step.level.is_finite() {
                step.level.clamp(0.0, 1.0)
            } else {
                1.0
            };
            step.transpose = step.transpose.clamp(-48, 48);
        }
        self.clips.resize_with(CLIP_COUNT, NoteClip::default);
        self.clips.iter_mut().for_each(NoteClip::sanitize);
        for chain in &mut self.rack {
            let mut sorted = chain.order;
            sorted.sort_unstable();
            if sorted != from_fn(|index| index) {
                chain.order = RackChain::default().order;
            }
        }
    }

    /// Every project audio source the patch needs.
    pub fn audio_sources(&self) -> impl Iterator<Item = u64> + '_ {
        let impulses = self
            .rack
            .iter()
            .flat_map(|chain| &chain.slots)
            .filter(|slot| slot.kind == EffectKind::Convolution)
            .filter_map(|slot| slot.impulse_source);
        self.sources.iter().flatten().copied().chain(impulses)
    }

    /// Replaces every handle that [`Self::audio_sources`] lists with what `map` returns for it.
    /// Effects that do not play their impulse lose it.
    pub fn map_sources(&mut self, map: &mut dyn FnMut(u64) -> Option<u64>) {
        for source in &mut self.sources {
            *source = source.and_then(&mut *map);
        }
        for slot in self.rack.iter_mut().flat_map(|chain| &mut chain.slots) {
            slot.impulse_source = slot
                .impulse_source
                .filter(|_| slot.kind == EffectKind::Convolution)
                .and_then(&mut *map);
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "the patches in these tests are valid")]
mod tests {
    use super::*;
    use crate::generator::wavi::sequencer::ClipNote;

    fn edited() -> WaviPatch {
        let mut patch = WaviPatch::default();
        let ramp: Vec<f32> = (0..FRAME_SIZE)
            .map(|index| index as f32 / FRAME_SIZE as f32 - 0.5)
            .collect();
        patch.tables[1] = Some(TableData::new("Ramp", &ramp));
        patch.sources[2] = Some(u64::MAX);
        patch.clips[3].notes.push(ClipNote {
            beat: 0.5,
            beats: 1.0,
            key: 64,
            velocity: 90,
        });
        patch.rack[0].slots[2] = RackSlot {
            kind: EffectKind::Convolution,
            impulse_source: Some(7),
            ..RackSlot::default()
        };
        patch.rack[0].order = [2, 0, 1, 3, 4, 5, 6, 7];
        patch
    }

    #[test]
    fn a_patch_survives_saving_in_both_formats() {
        let patch = edited();
        let packed = rmp_serde::to_vec_named(&patch).unwrap();
        assert_eq!(rmp_serde::from_slice::<WaviPatch>(&packed).unwrap(), patch);
        let json = serde_json::to_vec(&patch).unwrap();
        assert_eq!(serde_json::from_slice::<WaviPatch>(&json).unwrap(), patch);
        let sources: Vec<u64> = patch.audio_sources().collect();
        assert_eq!(sources, [u64::MAX, 7]);
    }

    #[test]
    fn an_older_patch_loads_with_defaults() {
        let patch: WaviPatch = serde_json::from_str(r#"{"seed": 3}"#).unwrap();
        assert_eq!(
            patch,
            WaviPatch {
                seed: 3,
                ..WaviPatch::default()
            }
        );
    }

    #[test]
    fn a_damaged_patch_is_repaired() {
        let mut patch = edited();
        patch.clips.clear();
        patch.rack[0].order = [9, 9, 9, 9, 9, 9, 9, 9];
        patch.arp_steps = vec![
            ArpStep {
                level: f32::NAN,
                ..ArpStep::default()
            };
            100
        ];
        patch.lfos[0].shape[0].y = -40.0;
        patch.sanitize();
        assert_eq!(patch.clips.len(), CLIP_COUNT);
        assert_eq!(patch.rack[0].order, [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(patch.arp_steps.len(), MAX_ARP_STEPS);
        assert!(patch.arp_steps.iter().all(|step| step.level == 1.0));
        assert_eq!(patch.lfos[0].shape[0].y, -1.0);
    }

    #[test]
    fn a_table_keeps_its_wave() {
        let patch = edited();
        let table = patch.tables[1].as_ref().unwrap();
        let samples = table.samples();
        assert_eq!(samples.len(), FRAME_SIZE);
        assert!((samples[512] + 0.25).abs() < 1.0e-4);
        assert_eq!(table.build().unwrap().frames(), 1);
        assert!(TableData::new("Short", &[0.0; 100]).build().is_none());
    }
}
