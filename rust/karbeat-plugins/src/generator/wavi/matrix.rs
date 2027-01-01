//! The modulation matrix: which source moves which control, and how far.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "destination indices are checked when a row is compiled"
)]

use karbeat_dsp::modulation_lfo::LfoMode;

use super::params::{MatrixSlotParams, ModulationSource};

/// Rows of the matrix.
pub const MATRIX_SLOTS: usize = 32;

/// Main oscillators.
pub const OSCILLATORS: usize = 3;

/// Chains of the effect rack: the main one and two buses.
pub const EFFECT_CHAINS: usize = 3;

/// Places for effects per chain.
pub const EFFECT_SLOTS: usize = 8;

/// Controls of an effect that can be modulated: its mix and four knobs.
pub const EFFECT_CONTROLS: usize = 5;

// Saved projects store destinations by index, so these numbers must never change. Each group
// has spare room for new controls.
const OSCILLATOR_BASE: usize = 1;
const OSCILLATOR_STRIDE: usize = 16;
const SUB_LEVEL: usize = 49;
const FILTER_BASE: usize = 53;
const FILTER_STRIDE: usize = 8;
const LFO_BASE: usize = 69;
const MASTER_BASE: usize = 73;
const EFFECT_BASE: usize = 101;
const EFFECT_STRIDE: usize = 8;

/// Highest index of a destination.
pub const LAST_DESTINATION: usize = EFFECT_BASE + EFFECT_CHAINS * EFFECT_SLOTS * EFFECT_STRIDE - 1;

/// Destinations inside a voice. The ones after them belong to the effects.
pub const VOICE_DESTINATIONS: usize = EFFECT_BASE;

/// Controls of an oscillator that can be modulated, in index order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OscillatorTarget {
    Position,
    Level,
    Pan,
    Pitch,
    FirstWarp,
    SecondWarp,
    CrossAmount,
    Detune,
    GrainSize,
    GrainDensity,
    SpectralShift,
    Smear,
}

/// Name and parameter of each oscillator target, in index order.
const OSCILLATOR_TARGETS: [(&str, &str); 12] = [
    ("Position", "wt_pos"),
    ("Level", "level_db"),
    ("Pan", "pan"),
    ("Pitch", "coarse"),
    ("Warp 1", "warp1_amount"),
    ("Warp 2", "warp2_amount"),
    ("Modulation", "cross_amount"),
    ("Detune", "unison_detune"),
    ("Grain Size", "grain_ms"),
    ("Grain Density", "grain_density"),
    ("Spectral Shift", "spectral_shift"),
    ("Smear", "spectral_smear"),
];

/// Name and full path of the single controls, in index order from [`SUB_LEVEL`].
const SOURCE_TARGETS: [(&str, &str); 4] = [
    ("Sub Level", "sub/level_db"),
    ("Sub Pan", "sub/pan"),
    ("Noise Level", "noise/level_db"),
    ("Noise Pan", "noise/pan"),
];

/// Controls of a filter that can be modulated, in index order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterTarget {
    Cutoff,
    Resonance,
    Drive,
    Mix,
}

const FILTER_TARGETS: [(&str, &str); 4] = [
    ("Cutoff", "cutoff"),
    ("Resonance", "resonance"),
    ("Drive", "drive"),
    ("Mix", "mix"),
];

/// Controls of the whole instrument that can be modulated, in index order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MasterTarget {
    Volume,
    Pan,
    FirstSend,
    SecondSend,
}

const MASTER_TARGETS: [(&str, &str); 4] = [
    ("Volume", "master/volume"),
    ("Master Pan", "master/pan"),
    ("Bus 1 Send", "master/bus1_send"),
    ("Bus 2 Send", "master/bus2_send"),
];

const EFFECT_TARGETS: [(&str, &str); EFFECT_CONTROLS] = [
    ("Mix", "mix"),
    ("Control 1", "p1"),
    ("Control 2", "p2"),
    ("Control 3", "p3"),
    ("Control 4", "p4"),
];

/// Index of an oscillator's control.
pub const fn oscillator(index: usize, target: OscillatorTarget) -> usize {
    OSCILLATOR_BASE + index * OSCILLATOR_STRIDE + target as usize
}

pub const SUB_LEVEL_TARGET: usize = SUB_LEVEL;
pub const SUB_PAN_TARGET: usize = SUB_LEVEL + 1;
pub const NOISE_LEVEL_TARGET: usize = SUB_LEVEL + 2;
pub const NOISE_PAN_TARGET: usize = SUB_LEVEL + 3;

/// Index of a filter's control.
pub const fn filter(index: usize, target: FilterTarget) -> usize {
    FILTER_BASE + index * FILTER_STRIDE + target as usize
}

/// Index of an LFO's rate.
pub const fn lfo_rate(index: usize) -> usize {
    LFO_BASE + index
}

/// Index of a control of the whole instrument.
pub const fn master(target: MasterTarget) -> usize {
    MASTER_BASE + target as usize
}

/// Index of an effect's control: 0 is the mix, 1 to 4 are the knobs.
pub const fn effect(chain: usize, slot: usize, control: usize) -> usize {
    EFFECT_BASE + (chain * EFFECT_SLOTS + slot) * EFFECT_STRIDE + control
}

/// Name of a destination and the path of the parameter it moves, or `None` for an index that
/// is not in use.
pub fn describe(index: usize) -> Option<(String, String)> {
    let grouped = |base: usize, stride: usize, groups: usize| {
        let offset = index.checked_sub(base)?;
        (offset < groups * stride).then_some((offset / stride, offset % stride))
    };
    if let Some((group, target)) = grouped(OSCILLATOR_BASE, OSCILLATOR_STRIDE, OSCILLATORS) {
        let (name, id) = OSCILLATOR_TARGETS.get(target)?;
        let letter = ["A", "B", "C"][group];
        return Some((format!("Osc {letter} {name}"), format!("osc{group}/{id}")));
    }
    if let Some((_, target)) = grouped(SUB_LEVEL, SOURCE_TARGETS.len(), 1) {
        let (name, path) = SOURCE_TARGETS[target];
        return Some((name.to_owned(), path.to_owned()));
    }
    if let Some((group, target)) = grouped(FILTER_BASE, FILTER_STRIDE, 2) {
        let (name, id) = FILTER_TARGETS.get(target)?;
        return Some((
            format!("Filter {} {name}", group + 1),
            format!("filter{group}/{id}"),
        ));
    }
    if let Some((_, target)) = grouped(LFO_BASE, 4, 1) {
        return Some((
            format!("LFO {} Rate", target + 1),
            format!("lfo{target}/rate"),
        ));
    }
    if let Some((_, target)) = grouped(MASTER_BASE, MASTER_TARGETS.len(), 1) {
        let (name, path) = MASTER_TARGETS[target];
        return Some((name.to_owned(), path.to_owned()));
    }
    let (place, target) = grouped(EFFECT_BASE, EFFECT_STRIDE, EFFECT_CHAINS * EFFECT_SLOTS)?;
    let (name, id) = EFFECT_TARGETS.get(target)?;
    let chain = ["Main", "Bus 1", "Bus 2"][place / EFFECT_SLOTS];
    let slot = place % EFFECT_SLOTS + 1;
    Some((
        format!("{chain} FX {slot} {name}"),
        format!("fx{place}/{id}"),
    ))
}

/// Current value of every source. Envelopes, macros, velocity, the wheel, and pressure go from
/// 0.0 to 1.0, the others from -1.0 to 1.0.
#[derive(Clone, Copy, Debug, Default)]
pub struct SourceValues {
    pub envelopes: [f32; 4],
    pub lfos: [[f32; 2]; 4],
    pub macros: [f32; 8],
    pub velocity: f32,
    pub key: f32,
    pub random: f32,
    pub mod_wheel: f32,
    pub pitch_bend: f32,
    pub pressure: f32,
}

impl SourceValues {
    fn get(&self, source: ModulationSource) -> f32 {
        use ModulationSource as Source;
        match source {
            Source::None => 0.0,
            Source::Envelope1 => self.envelopes[0],
            Source::Envelope2 => self.envelopes[1],
            Source::Envelope3 => self.envelopes[2],
            Source::Envelope4 => self.envelopes[3],
            Source::Lfo1 => self.lfos[0][0],
            Source::Lfo1Y => self.lfos[0][1],
            Source::Lfo2 => self.lfos[1][0],
            Source::Lfo2Y => self.lfos[1][1],
            Source::Lfo3 => self.lfos[2][0],
            Source::Lfo3Y => self.lfos[2][1],
            Source::Lfo4 => self.lfos[3][0],
            Source::Lfo4Y => self.lfos[3][1],
            Source::Macro1 => self.macros[0],
            Source::Macro2 => self.macros[1],
            Source::Macro3 => self.macros[2],
            Source::Macro4 => self.macros[3],
            Source::Macro5 => self.macros[4],
            Source::Macro6 => self.macros[5],
            Source::Macro7 => self.macros[6],
            Source::Macro8 => self.macros[7],
            Source::Velocity => self.velocity,
            Source::Key => self.key,
            Source::Random => self.random,
            Source::ModWheel => self.mod_wheel,
            Source::PitchBend => self.pitch_bend,
            Source::Pressure => self.pressure,
        }
    }
}

/// Whether an LFO mode has a second output of its own.
pub fn has_second_output(mode: LfoMode) -> bool {
    matches!(mode, LfoMode::Lorenz | LfoMode::Rossler | LfoMode::Path)
}

#[derive(Clone, Copy, Debug, Default)]
struct Row {
    source: ModulationSource,
    scale: ModulationSource,
    destination: usize,
    amount: f32,
}

/// The rows in use, picked once per block.
#[derive(Clone, Debug)]
pub struct Matrix {
    rows: [Row; MATRIX_SLOTS],
    count: usize,
}

impl Default for Matrix {
    fn default() -> Self {
        Self {
            rows: [Row::default(); MATRIX_SLOTS],
            count: 0,
        }
    }
}

impl Matrix {
    pub fn compile(&mut self, slots: &[MatrixSlotParams; MATRIX_SLOTS]) {
        self.count = 0;
        for slot in slots {
            let source = slot.source.get();
            let amount = slot.amount.get();
            let destination = slot.destination.get().max(0) as usize;
            let used = slot.enabled.get()
                && source != ModulationSource::None
                && amount != 0.0
                && (1..=LAST_DESTINATION).contains(&destination);
            if used {
                self.rows[self.count] = Row {
                    source,
                    scale: slot.scale.get(),
                    destination,
                    amount,
                };
                self.count += 1;
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Sums up how far each destination moves, as a share of its range. `output` covers the
    /// destinations from index `first` on.
    pub fn apply(&self, sources: &SourceValues, first: usize, output: &mut [f32]) {
        output.fill(0.0);
        for row in &self.rows[..self.count] {
            let place = row.destination.wrapping_sub(first);
            if let Some(sum) = output.get_mut(place) {
                let scale = match row.scale {
                    ModulationSource::None => 1.0,
                    scale => sources.get(scale),
                };
                *sum += sources.get(row.source) * scale * row.amount;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hashbrown::HashSet;

    #[test]
    fn indices_and_descriptions_agree() {
        let path = |index| describe(index).map(|(_, path)| path);
        assert_eq!(describe(0), None);
        assert_eq!(
            path(oscillator(1, OscillatorTarget::Smear)),
            Some("osc1/spectral_smear".into())
        );
        assert_eq!(path(SUB_PAN_TARGET), Some("sub/pan".into()));
        assert_eq!(path(NOISE_LEVEL_TARGET), Some("noise/level_db".into()));
        assert_eq!(
            path(filter(1, FilterTarget::Mix)),
            Some("filter1/mix".into())
        );
        assert_eq!(path(lfo_rate(3)), Some("lfo3/rate".into()));
        assert_eq!(
            path(master(MasterTarget::SecondSend)),
            Some("master/bus2_send".into())
        );
        assert_eq!(path(effect(2, 7, 4)), Some("fx23/p4".into()));
        assert_eq!(describe(LAST_DESTINATION + 1), None);

        let paths: Vec<String> = (0..=LAST_DESTINATION).filter_map(path).collect();
        let unique: HashSet<&String> = paths.iter().collect();
        assert_eq!(unique.len(), paths.len());
        assert_eq!(paths.len(), 3 * 12 + 4 + 2 * 4 + 4 + 4 + 24 * 5);
    }

    #[test]
    fn rows_add_up_and_scale() {
        let mut slots = [(); MATRIX_SLOTS].map(|()| MatrixSlotParams::default());
        let cutoff = filter(0, FilterTarget::Cutoff);
        for (slot, source, scale, amount) in [
            (0, ModulationSource::Envelope2, ModulationSource::None, 0.5),
            (5, ModulationSource::Lfo1, ModulationSource::Macro1, -1.0),
            (9, ModulationSource::Velocity, ModulationSource::None, 0.0),
        ] {
            slots[slot].source.set_base(source);
            slots[slot].scale.set_base(scale);
            slots[slot].destination.set_base(cutoff as i32);
            slots[slot].amount.set_base(amount);
        }
        let mut matrix = Matrix::default();
        matrix.compile(&slots);
        let mut sources = SourceValues::default();
        sources.envelopes[1] = 0.8;
        sources.lfos[0] = [0.5, 0.0];
        sources.macros[0] = 0.2;
        let mut output = [9.0; VOICE_DESTINATIONS];
        matrix.apply(&sources, 0, &mut output);
        assert!((output[cutoff] - (0.4 - 0.1)).abs() < 1.0e-6);
        assert_eq!(output.iter().filter(|value| **value != 0.0).count(), 1);

        slots[0].enabled.set_base(false);
        slots[5].enabled.set_base(false);
        matrix.compile(&slots);
        assert!(matrix.is_empty());
    }
}
