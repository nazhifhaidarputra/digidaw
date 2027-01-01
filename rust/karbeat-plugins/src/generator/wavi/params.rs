//! Wavi's parameters: everything that automation and the matrix can move.
//!
//! What cannot be moved, such as drawn waves and the order of effects, is in
//! [`super::patch::WaviPatch`].

pub use karbeat_dsp::lfo::BeatDivision;
use karbeat_dsp::{
    distortion::DistortionType, modulation_lfo::LfoMode, noise::NoiseColor,
    voice_filter::VoiceFilterType, wavetable::BuiltinTable, wavetable_oscillator::CrossModulation,
};
use karbeat_macros::{EnumParam, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use serde::{Deserialize, Serialize};

use super::sequencer::ArpMode;

/// What a main oscillator plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum OscillatorMode {
    #[default]
    Wavetable,
    /// Grains of an audio source.
    Granular,
    /// Spectra of an audio source.
    Spectral,
}

/// The oscillator that modulates another one. Oscillators count in a circle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum CrossSource {
    #[default]
    Next,
    Previous,
    Sub,
    Noise,
}

/// Wave of the sub oscillator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum SubWaveform {
    #[default]
    Sine,
    Triangle,
    Saw,
    Square,
}

/// Filters an oscillator is sent to. `None` skips both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum FilterDestination {
    None,
    #[default]
    Filter1,
    Filter2,
    Both,
}

/// How the two filters are connected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum FilterRouting {
    /// The first filter feeds the second.
    Serial,
    #[default]
    Parallel,
}

/// When a note glides from the one before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum PortamentoMode {
    #[default]
    Off,
    Always,
    /// Only while another key is held.
    Legato,
}

/// How many notes play at once, and whether a tied note starts anew.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum Voicing {
    #[default]
    Poly,
    Mono,
    /// One voice whose envelopes carry on when notes overlap.
    Legato,
}

/// When an LFO starts its cycle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum LfoTrigger {
    /// Runs with the song, the same for every note.
    Free,
    /// Starts with every note.
    #[default]
    Retrigger,
    /// Starts with every note and stops after one cycle, like an envelope.
    Once,
}

/// What a row of the matrix takes its movement from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, EnumParam, Deserialize, Serialize)]
pub enum ModulationSource {
    #[default]
    None,
    Envelope1,
    Envelope2,
    Envelope3,
    Envelope4,
    Lfo1,
    /// Second output of an LFO in path or chaos mode.
    Lfo1Y,
    Lfo2,
    Lfo2Y,
    Lfo3,
    Lfo3Y,
    Lfo4,
    Lfo4Y,
    Macro1,
    Macro2,
    Macro3,
    Macro4,
    Macro5,
    Macro6,
    Macro7,
    Macro8,
    Velocity,
    Key,
    /// A random number per note.
    Random,
    ModWheel,
    PitchBend,
    Pressure,
}

/// One of the three main oscillators.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct OscillatorParams {
    #[param(id = "on", name = "On", group = "Oscillator", default = false)]
    pub enabled: bool,

    #[param(
        id = "mode",
        name = "Mode",
        group = "Oscillator",
        default = OscillatorMode::Wavetable
    )]
    pub mode: OscillatorMode,

    /// Built-in table. A table drawn or loaded by the user takes its place.
    #[param(
        id = "table",
        name = "Wavetable",
        group = "Oscillator",
        default = BuiltinTable::BasicShapes
    )]
    pub table: BuiltinTable,

    /// Place in the wavetable or the audio source.
    #[param(
        id = "wt_pos",
        name = "Position",
        group = "Oscillator",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub position: f32,

    #[param(
        id = "level_db",
        name = "Level",
        group = "Oscillator",
        min = -60.0,
        max = 6.0,
        default = -6.0,
        step = 0.1
    )]
    pub level_db: Db<f32>,

    #[param(
        id = "pan",
        name = "Pan",
        group = "Oscillator",
        min = -1.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub pan: f32,

    #[param(
        id = "coarse",
        name = "Coarse Tune",
        group = "Pitch",
        min = -48.0,
        max = 48.0,
        default = 0.0,
        step = 1.0
    )]
    pub coarse_tune: i32,

    #[param(
        id = "fine",
        name = "Fine Tune",
        group = "Pitch",
        min = -100.0,
        max = 100.0,
        default = 0.0,
        step = 0.01
    )]
    pub fine_tune: f32,

    #[param(
        id = "key_track",
        name = "Key Track",
        group = "Pitch",
        min = 0.0,
        max = 1.0,
        default = 1.0,
        step = 0.001
    )]
    pub key_track: f32,

    #[param(
        id = "unison_voices",
        name = "Unison Voices",
        group = "Unison",
        min = 1.0,
        max = 16.0,
        default = 1.0,
        step = 1.0
    )]
    pub unison_voices: i32,

    #[param(
        id = "unison_detune",
        name = "Unison Detune",
        group = "Unison",
        min = 0.0,
        max = 1.0,
        default = 0.2,
        step = 0.001
    )]
    pub unison_detune: f32,

    #[param(
        id = "unison_blend",
        name = "Unison Blend",
        group = "Unison",
        min = 0.0,
        max = 1.0,
        default = 0.75,
        step = 0.001
    )]
    pub unison_blend: f32,

    #[param(
        id = "stereo_spread",
        name = "Stereo Spread",
        group = "Unison",
        min = 0.0,
        max = 1.0,
        default = 0.5,
        step = 0.001
    )]
    pub stereo_spread: f32,

    #[param(
        id = "phase",
        name = "Phase",
        group = "Phase",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub phase: f32,

    #[param(
        id = "random_phase",
        name = "Random Phase",
        group = "Phase",
        min = 0.0,
        max = 1.0,
        default = 1.0,
        step = 0.001
    )]
    pub random_phase: f32,

    #[param(
        id = "warp1_type",
        name = "Warp 1",
        group = "Warp",
        default = DistortionType::None
    )]
    pub first_warp: DistortionType,

    #[param(
        id = "warp1_amount",
        name = "Warp 1 Amount",
        group = "Warp",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub first_warp_amount: f32,

    #[param(
        id = "warp2_type",
        name = "Warp 2",
        group = "Warp",
        default = DistortionType::None
    )]
    pub second_warp: DistortionType,

    #[param(
        id = "warp2_amount",
        name = "Warp 2 Amount",
        group = "Warp",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub second_warp_amount: f32,

    #[param(
        id = "cross_mode",
        name = "Modulation",
        group = "Modulation",
        default = CrossModulation::Off
    )]
    pub cross_mode: CrossModulation,

    /// Which oscillator modulates this one.
    #[param(
        id = "cross_source",
        name = "Modulation Source",
        group = "Modulation",
        default = CrossSource::Next
    )]
    pub cross_source: CrossSource,

    #[param(
        id = "cross_amount",
        name = "Modulation Amount",
        group = "Modulation",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub cross_amount: f32,

    /// Key that plays the audio source at its recorded pitch.
    #[param(
        id = "root_note",
        name = "Root Note",
        group = "Source",
        min = 0.0,
        max = 127.0,
        default = 60.0,
        step = 1.0
    )]
    pub root_note: i32,

    /// How fast the position moves. 1.0 is the recorded speed.
    #[param(
        id = "scan",
        name = "Scan Speed",
        group = "Source",
        min = -2.0,
        max = 2.0,
        default = 0.0,
        step = 0.001
    )]
    pub scan: f32,

    #[param(
        id = "grain_ms",
        name = "Grain Size",
        group = "Granular",
        min = 5.0,
        max = 500.0,
        default = 80.0,
        step = 0.1
    )]
    pub grain_ms: f32,

    #[param(
        id = "grain_density",
        name = "Grain Density",
        group = "Granular",
        min = 1.0,
        max = 200.0,
        default = 40.0,
        step = 0.1
    )]
    pub grain_density: f32,

    #[param(
        id = "grain_spray",
        name = "Grain Spray",
        group = "Granular",
        min = 0.0,
        max = 1.0,
        default = 0.02,
        step = 0.001
    )]
    pub grain_spray: f32,

    #[param(
        id = "grain_reverse",
        name = "Reversed Grains",
        group = "Granular",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub grain_reverse: f32,

    #[param(
        id = "grain_spread",
        name = "Grain Spread",
        group = "Granular",
        min = 0.0,
        max = 1.0,
        default = 0.3,
        step = 0.001
    )]
    pub grain_spread: f32,

    #[param(
        id = "spectral_shift",
        name = "Spectral Shift",
        group = "Spectral",
        min = -2000.0,
        max = 2000.0,
        default = 0.0,
        step = 0.1
    )]
    pub spectral_shift_hz: f32,

    #[param(
        id = "spectral_low",
        name = "Spectral Low Cut",
        group = "Spectral",
        min = 20.0,
        max = 20000.0,
        default = 20.0,
        step = 1.0
    )]
    pub spectral_low_hz: f32,

    #[param(
        id = "spectral_high",
        name = "Spectral High Cut",
        group = "Spectral",
        min = 20.0,
        max = 20000.0,
        default = 20000.0,
        step = 1.0
    )]
    pub spectral_high_hz: f32,

    #[param(
        id = "spectral_smear",
        name = "Spectral Smear",
        group = "Spectral",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub spectral_smear: f32,

    #[param(
        id = "destination",
        name = "Filter Destination",
        group = "Routing",
        default = FilterDestination::Filter1
    )]
    pub destination: FilterDestination,
}

impl Default for OscillatorParams {
    fn default() -> Self {
        Self::base_default()
    }
}

/// The sub oscillator.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct SubParams {
    #[param(id = "on", name = "Sub On", group = "Sub", default = false)]
    pub enabled: bool,

    #[param(
        id = "waveform",
        name = "Sub Waveform",
        group = "Sub",
        default = SubWaveform::Sine
    )]
    pub waveform: SubWaveform,

    #[param(
        id = "octave",
        name = "Sub Octave",
        group = "Sub",
        min = -4.0,
        max = 2.0,
        default = -1.0,
        step = 1.0
    )]
    pub octave: i32,

    #[param(
        id = "level_db",
        name = "Sub Level",
        group = "Sub",
        min = -60.0,
        max = 6.0,
        default = -6.0,
        step = 0.1
    )]
    pub level_db: Db<f32>,

    #[param(
        id = "pan",
        name = "Sub Pan",
        group = "Sub",
        min = -1.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub pan: f32,

    #[param(
        id = "destination",
        name = "Sub Filter Destination",
        group = "Sub",
        default = FilterDestination::None
    )]
    pub destination: FilterDestination,
}

impl Default for SubParams {
    fn default() -> Self {
        Self::base_default()
    }
}

/// The noise oscillator.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct NoiseParams {
    #[param(id = "on", name = "Noise On", group = "Noise", default = false)]
    pub enabled: bool,

    #[param(
        id = "color",
        name = "Noise Color",
        group = "Noise",
        default = NoiseColor::White
    )]
    pub color: NoiseColor,

    #[param(
        id = "level_db",
        name = "Noise Level",
        group = "Noise",
        min = -60.0,
        max = 6.0,
        default = -18.0,
        step = 0.1
    )]
    pub level_db: Db<f32>,

    #[param(
        id = "pan",
        name = "Noise Pan",
        group = "Noise",
        min = -1.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub pan: f32,

    #[param(
        id = "destination",
        name = "Noise Filter Destination",
        group = "Noise",
        default = FilterDestination::Filter1
    )]
    pub destination: FilterDestination,
}

impl Default for NoiseParams {
    fn default() -> Self {
        Self::base_default()
    }
}

/// One of the two filters.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct FilterParams {
    #[param(id = "on", name = "On", group = "Filter", default = false)]
    pub enabled: bool,

    #[param(
        id = "type",
        name = "Type",
        group = "Filter",
        default = VoiceFilterType::Lp24
    )]
    pub kind: VoiceFilterType,

    /// Cutoff as a MIDI note, which makes equal steps sound equal.
    #[param(
        id = "cutoff",
        name = "Cutoff",
        group = "Filter",
        min = 15.0,
        max = 136.0,
        default = 100.0,
        step = 0.01
    )]
    pub cutoff_note: f32,

    #[param(
        id = "resonance",
        name = "Resonance",
        group = "Filter",
        min = 0.0,
        max = 1.0,
        default = 0.1,
        step = 0.001
    )]
    pub resonance: f32,

    #[param(
        id = "drive",
        name = "Drive",
        group = "Filter",
        min = 0.0,
        max = 36.0,
        default = 0.0,
        step = 0.01
    )]
    pub drive_db: Db<f32>,

    #[param(
        id = "mix",
        name = "Mix",
        group = "Filter",
        min = 0.0,
        max = 1.0,
        default = 1.0,
        step = 0.001
    )]
    pub mix: f32,

    /// How far the cutoff follows the played key.
    #[param(
        id = "key_track",
        name = "Key Track",
        group = "Filter",
        min = -1.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub key_track: f32,
}

impl Default for FilterParams {
    fn default() -> Self {
        Self::base_default()
    }
}

/// One of the four LFOs.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct LfoParams {
    #[param(
        id = "mode",
        name = "Mode",
        group = "LFO",
        default = LfoMode::Shape
    )]
    pub mode: LfoMode,

    #[param(
        id = "trigger",
        name = "Trigger",
        group = "LFO",
        default = LfoTrigger::Retrigger
    )]
    pub trigger: LfoTrigger,

    #[param(id = "sync", name = "Tempo Sync", group = "LFO", default = true)]
    pub synced: bool,

    #[param(
        id = "division",
        name = "Division",
        group = "LFO",
        default = BeatDivision::Quarter
    )]
    pub division: BeatDivision,

    #[param(
        id = "rate",
        name = "Rate",
        group = "LFO",
        min = 0.01,
        max = 40.0,
        default = 2.0,
        step = 0.01
    )]
    pub rate_hz: f32,

    #[param(
        id = "phase",
        name = "Phase",
        group = "LFO",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub phase: f32,

    /// Time the LFO takes to reach its full depth.
    #[param(
        id = "rise",
        name = "Rise",
        group = "LFO",
        min = 0.0,
        max = 5000.0,
        default = 0.0,
        step = 1.0
    )]
    pub rise_ms: f32,
}

impl Default for LfoParams {
    fn default() -> Self {
        Self::base_default()
    }
}

/// One row of the modulation matrix.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct MatrixSlotParams {
    #[param(id = "on", name = "On", group = "Matrix", default = true)]
    pub enabled: bool,

    #[param(
        id = "source",
        name = "Source",
        group = "Matrix",
        default = ModulationSource::None
    )]
    pub source: ModulationSource,

    /// Index that `matrix::describe` explains; 0 is none.
    #[param(
        id = "destination",
        name = "Destination",
        group = "Matrix",
        min = 0.0,
        max = 292.0,
        default = 0.0,
        step = 1.0
    )]
    pub destination: i32,

    #[param(
        id = "amount",
        name = "Amount",
        group = "Matrix",
        min = -1.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub amount: f32,

    /// Second source that scales the amount.
    #[param(
        id = "scale",
        name = "Scaled By",
        group = "Matrix",
        default = ModulationSource::None
    )]
    pub scale: ModulationSource,
}

impl Default for MatrixSlotParams {
    fn default() -> Self {
        Self::base_default()
    }
}

/// The arpeggiator.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct ArpParams {
    #[param(
        id = "on",
        name = "Arpeggiator On",
        group = "Arpeggiator",
        default = false
    )]
    pub enabled: bool,

    #[param(
        id = "mode",
        name = "Arpeggiator Mode",
        group = "Arpeggiator",
        default = ArpMode::Up
    )]
    pub mode: ArpMode,

    #[param(
        id = "division",
        name = "Arpeggiator Rate",
        group = "Arpeggiator",
        default = BeatDivision::Sixteenth
    )]
    pub division: BeatDivision,

    #[param(
        id = "octaves",
        name = "Arpeggiator Octaves",
        group = "Arpeggiator",
        min = 1.0,
        max = 4.0,
        default = 1.0,
        step = 1.0
    )]
    pub octaves: i32,

    #[param(
        id = "gate",
        name = "Arpeggiator Gate",
        group = "Arpeggiator",
        min = 0.0,
        max = 1.0,
        default = 0.5,
        step = 0.001
    )]
    pub gate: f32,

    #[param(
        id = "swing",
        name = "Arpeggiator Swing",
        group = "Arpeggiator",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub swing: f32,
}

impl Default for ArpParams {
    fn default() -> Self {
        Self::base_default()
    }
}

/// The clip player.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct ClipParams {
    #[param(id = "on", name = "Clips On", group = "Clips", default = false)]
    pub enabled: bool,

    #[param(
        id = "selected",
        name = "Selected Clip",
        group = "Clips",
        min = 1.0,
        max = 12.0,
        default = 1.0,
        step = 1.0
    )]
    pub selected: i32,
}

impl Default for ClipParams {
    fn default() -> Self {
        Self::base_default()
    }
}

/// Controls of one place in the effect rack. What the four knobs do depends on the effect.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct EffectSlotParams {
    #[param(id = "on", name = "On", group = "Effects", default = true)]
    pub enabled: bool,

    #[param(
        id = "mix",
        name = "Mix",
        group = "Effects",
        min = 0.0,
        max = 1.0,
        default = 1.0,
        step = 0.001
    )]
    pub mix: f32,

    #[param(
        id = "p1",
        name = "Control 1",
        group = "Effects",
        min = 0.0,
        max = 1.0,
        default = 0.5,
        step = 0.001
    )]
    pub first: f32,

    #[param(
        id = "p2",
        name = "Control 2",
        group = "Effects",
        min = 0.0,
        max = 1.0,
        default = 0.5,
        step = 0.001
    )]
    pub second: f32,

    #[param(
        id = "p3",
        name = "Control 3",
        group = "Effects",
        min = 0.0,
        max = 1.0,
        default = 0.5,
        step = 0.001
    )]
    pub third: f32,

    #[param(
        id = "p4",
        name = "Control 4",
        group = "Effects",
        min = 0.0,
        max = 1.0,
        default = 0.5,
        step = 0.001
    )]
    pub fourth: f32,
}

impl Default for EffectSlotParams {
    fn default() -> Self {
        Self::base_default()
    }
}

/// Knobs that only drive the matrix.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct MacroParams {
    #[param(
        id = "m1",
        name = "Macro 1",
        group = "Macros",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub macro_1: f32,

    #[param(
        id = "m2",
        name = "Macro 2",
        group = "Macros",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub macro_2: f32,

    #[param(
        id = "m3",
        name = "Macro 3",
        group = "Macros",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub macro_3: f32,

    #[param(
        id = "m4",
        name = "Macro 4",
        group = "Macros",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub macro_4: f32,

    #[param(
        id = "m5",
        name = "Macro 5",
        group = "Macros",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub macro_5: f32,

    #[param(
        id = "m6",
        name = "Macro 6",
        group = "Macros",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub macro_6: f32,

    #[param(
        id = "m7",
        name = "Macro 7",
        group = "Macros",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub macro_7: f32,

    #[param(
        id = "m8",
        name = "Macro 8",
        group = "Macros",
        min = 0.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub macro_8: f32,
}

impl Default for MacroParams {
    fn default() -> Self {
        Self::base_default()
    }
}

/// Settings of the whole instrument.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct MasterParams {
    #[param(
        id = "volume",
        name = "Master Volume",
        group = "Master",
        min = -60.0,
        max = 12.0,
        default = -6.0,
        step = 0.01
    )]
    pub volume_db: Db<f32>,

    #[param(
        id = "pan",
        name = "Master Pan",
        group = "Master",
        min = -1.0,
        max = 1.0,
        default = 0.0,
        step = 0.001
    )]
    pub pan: f32,

    #[param(
        id = "polyphony",
        name = "Polyphony",
        group = "Master",
        min = 1.0,
        max = 16.0,
        default = 8.0,
        step = 1.0
    )]
    pub polyphony: i32,

    #[param(
        id = "voicing",
        name = "Voicing",
        group = "Master",
        default = Voicing::Poly
    )]
    pub voicing: Voicing,

    #[param(
        id = "glide_time",
        name = "Glide Time",
        group = "Master",
        min = 0.0,
        max = 5.0,
        default = 0.0,
        step = 0.001
    )]
    pub glide_seconds: f32,

    #[param(
        id = "glide_mode",
        name = "Glide Mode",
        group = "Master",
        default = PortamentoMode::Off
    )]
    pub glide_mode: PortamentoMode,

    #[param(
        id = "pitch_bend_range",
        name = "Pitch Bend Range",
        group = "Master",
        min = 0.0,
        max = 48.0,
        default = 2.0,
        step = 1.0
    )]
    pub pitch_bend_range: i32,

    #[param(
        id = "velocity_sens",
        name = "Velocity Sensitivity",
        group = "Master",
        min = 0.0,
        max = 1.0,
        default = 1.0,
        step = 0.001
    )]
    pub velocity_sensitivity: f32,

    #[param(
        id = "filter_routing",
        name = "Filter Routing",
        group = "Master",
        default = FilterRouting::Parallel
    )]
    pub filter_routing: FilterRouting,

    #[param(
        id = "bus1_send",
        name = "Bus 1 Send",
        group = "Master",
        min = -60.0,
        max = 6.0,
        default = -60.0,
        step = 0.1
    )]
    pub first_send_db: Db<f32>,

    #[param(
        id = "bus2_send",
        name = "Bus 2 Send",
        group = "Master",
        min = -60.0,
        max = 6.0,
        default = -60.0,
        step = 0.1
    )]
    pub second_send_db: Db<f32>,
}

impl Default for MasterParams {
    fn default() -> Self {
        Self::base_default()
    }
}
