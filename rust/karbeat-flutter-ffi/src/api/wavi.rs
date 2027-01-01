//! Presets, wavetables, drawn LFOs, steps, clips, effects, and modulation of the Wavi synth.

use flutter_rust_bridge::frb;
use karbeat_core::{
    plugin_types::EnumParam,
    shared::id::{AudioSourceId, GeneratorId},
};
use karbeat_core_api::wavi_api;
use karbeat_plugins::{
    generator::wavi::{
        matrix::{LAST_DESTINATION, describe},
        params::ModulationSource,
        patch::{
            BuiltinImpulse, BuiltinTable, EffectKind, FRAME_SIZE, LfoDrawing, LfoPoint, RackChain,
            RackSlot, SplitPart, TableData, WaviPatch, harmonics_of,
        },
        presets::PRESETS,
        rack::{Knob, Scale},
        sequencer::{ArpStep, ClipNote, NoteClip},
        table_editor::{EDITED_HARMONICS, TableEdit},
    },
    labels::label,
};
use karbeat_utils::hash::hash_str;

use crate::api::context::{DawContext, project_ctx, read_ctx};

/// Points per frame in the overview of a wavetable.
const OVERVIEW_POINTS: usize = 128;

// =====================================
// What Wavi offers
// =====================================

/// A sound that comes with Wavi.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviPreset {
    pub name: String,
    pub category: String,
}

/// How the knob of an effect turns into a value.
#[derive(Clone, Debug)]
pub enum UiWaviScale {
    Linear {
        from: f32,
        to: f32,
    },
    Exponential {
        from: f32,
        to: f32,
    },
    /// From minus to plus `most`, finer around the middle.
    Centred {
        most: f32,
    },
    Choice {
        names: Vec<String>,
    },
}

#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviKnob {
    pub name: String,
    pub unit: String,
    pub scale: UiWaviScale,
}

impl From<&Knob> for UiWaviKnob {
    fn from(knob: &Knob) -> Self {
        Self {
            name: knob.name.to_owned(),
            unit: knob.unit.to_owned(),
            scale: match knob.scale {
                Scale::Linear(from, to) => UiWaviScale::Linear { from, to },
                Scale::Exponential(from, to) => UiWaviScale::Exponential { from, to },
                Scale::Centred(most) => UiWaviScale::Centred { most },
                Scale::Choice(names) => UiWaviScale::Choice {
                    names: names.iter().map(|name| (*name).to_owned()).collect(),
                },
            },
        }
    }
}

/// An effect of the rack. Its index in the catalog is its kind.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviEffectKind {
    pub name: String,
    pub knobs: Vec<UiWaviKnob>,
    /// Names of the two parts a split makes. Empty for other effects.
    pub parts: Vec<String>,
}

/// A control the modulation matrix can move.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviDestination {
    pub index: u32,
    pub name: String,
    pub param_id: u32,
}

/// Everything there is to choose from. It never changes.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviCatalog {
    pub presets: Vec<UiWaviPreset>,
    /// The first one is an empty place.
    pub effects: Vec<UiWaviEffectKind>,
    pub impulses: Vec<String>,
    /// Modulation sources. The first one is none.
    pub sources: Vec<String>,
    pub destinations: Vec<UiWaviDestination>,
}

fn labels<T: EnumParam>() -> Vec<String> {
    T::variants().iter().map(|name| label(name)).collect()
}

fn part_names(kind: EffectKind) -> Vec<String> {
    let names: &[&str] = match kind {
        EffectKind::SplitBands => &["Lows", "Highs"],
        EffectKind::SplitMidSide => &["Mid", "Side"],
        EffectKind::SplitLeftRight => &["Left", "Right"],
        _ => &[],
    };
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// What the Wavi screen lets the user choose from.
#[frb(sync)]
pub fn wavi_catalog() -> UiWaviCatalog {
    let effects = labels::<EffectKind>()
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            let kind = EffectKind::from_index(index);
            UiWaviEffectKind {
                name,
                knobs: kind.knobs().iter().map(UiWaviKnob::from).collect(),
                parts: part_names(kind),
            }
        })
        .collect();
    let destinations = (0..=LAST_DESTINATION)
        .filter_map(|index| {
            let (name, path) = describe(index)?;
            Some(UiWaviDestination {
                index: u32::try_from(index).ok()?,
                name,
                param_id: hash_str(&path),
            })
        })
        .collect();
    UiWaviCatalog {
        presets: PRESETS
            .iter()
            .map(|preset| UiWaviPreset {
                name: preset.name.to_owned(),
                category: preset.category.to_owned(),
            })
            .collect(),
        effects,
        impulses: labels::<BuiltinImpulse>(),
        sources: labels::<ModulationSource>(),
        destinations,
    }
}

// =====================================
// The patch
// =====================================

/// One point of a drawn LFO.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviPoint {
    /// From 0.0 to 1.0.
    pub x: f32,
    /// From -1.0 to 1.0 in a shape, and from 0.0 to 1.0 in a path.
    pub y: f32,
    /// Bend of the line to the next point, from -1.0 to 1.0.
    pub tension: f32,
}

impl From<LfoPoint> for UiWaviPoint {
    fn from(point: LfoPoint) -> Self {
        Self {
            x: point.x,
            y: point.y,
            tension: point.tension,
        }
    }
}

impl From<UiWaviPoint> for LfoPoint {
    fn from(point: UiWaviPoint) -> Self {
        Self {
            x: point.x,
            y: point.y,
            tension: point.tension,
        }
    }
}

/// The drawings of one LFO.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviLfo {
    pub shape: Vec<UiWaviPoint>,
    pub path: Vec<UiWaviPoint>,
}

impl From<LfoDrawing> for UiWaviLfo {
    fn from(drawing: LfoDrawing) -> Self {
        Self {
            shape: drawing.shape.into_iter().map(Into::into).collect(),
            path: drawing.path.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<UiWaviLfo> for LfoDrawing {
    fn from(drawing: UiWaviLfo) -> Self {
        Self {
            shape: drawing.shape.into_iter().map(Into::into).collect(),
            path: drawing.path.into_iter().map(Into::into).collect(),
        }
    }
}

/// One step of the arpeggiator's pattern.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviStep {
    pub enabled: bool,
    pub level: f32,
    /// Semitones added to the step's notes.
    pub transpose: i32,
}

impl From<ArpStep> for UiWaviStep {
    fn from(step: ArpStep) -> Self {
        Self {
            enabled: step.enabled,
            level: step.level,
            transpose: i32::from(step.transpose),
        }
    }
}

impl From<UiWaviStep> for ArpStep {
    fn from(step: UiWaviStep) -> Self {
        Self {
            enabled: step.enabled,
            level: step.level,
            transpose: i8::try_from(step.transpose.clamp(-48, 48)).unwrap_or_default(),
        }
    }
}

/// A note of a clip.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviNote {
    pub beat: f64,
    pub beats: f64,
    pub key: u8,
    pub velocity: u8,
}

/// A short, looping phrase.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviClip {
    pub beats: f64,
    pub notes: Vec<UiWaviNote>,
}

impl From<NoteClip> for UiWaviClip {
    fn from(clip: NoteClip) -> Self {
        Self {
            beats: clip.beats,
            notes: clip
                .notes
                .into_iter()
                .map(|note| UiWaviNote {
                    beat: note.beat,
                    beats: note.beats,
                    key: note.key,
                    velocity: note.velocity,
                })
                .collect(),
        }
    }
}

impl From<UiWaviClip> for NoteClip {
    fn from(clip: UiWaviClip) -> Self {
        Self {
            beats: clip.beats,
            notes: clip
                .notes
                .into_iter()
                .map(|note| ClipNote {
                    beat: note.beat,
                    beats: note.beats,
                    key: note.key,
                    velocity: note.velocity,
                })
                .collect(),
        }
    }
}

/// One place in the effect rack.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviEffect {
    /// Index into the effects of the catalog.
    pub kind: u32,
    /// Part of a split sound it works on: 0 is the whole sound, then the first and second part.
    pub split_part: u32,
    /// Index into the impulses of the catalog, for a convolution without an audio source.
    pub impulse: u32,
    pub impulse_source: Option<u64>,
}

/// A row of effects.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviChain {
    pub effects: Vec<UiWaviEffect>,
    /// Places in playing order.
    pub order: Vec<u32>,
}

/// Index of an enum variant as the interface gets it.
fn index_of<T: EnumParam>(value: T) -> u32 {
    u32::try_from(value.to_index()).unwrap_or_default()
}

/// The enum variant of an index from the interface.
fn variant_of<T: EnumParam>(index: u32) -> Result<T, String> {
    usize::try_from(index)
        .ok()
        .filter(|index| *index < T::variants().len())
        .map(T::from_index)
        .ok_or_else(|| format!("There is no choice {index}"))
}

fn place(index: u32) -> usize {
    usize::try_from(index).unwrap_or(usize::MAX)
}

impl From<RackSlot> for UiWaviEffect {
    fn from(slot: RackSlot) -> Self {
        Self {
            kind: index_of(slot.kind),
            split_part: index_of(slot.part),
            impulse: index_of(slot.impulse),
            impulse_source: slot.impulse_source,
        }
    }
}

impl From<RackChain> for UiWaviChain {
    fn from(chain: RackChain) -> Self {
        Self {
            effects: chain.slots.into_iter().map(Into::into).collect(),
            order: chain
                .order
                .into_iter()
                .filter_map(|slot| u32::try_from(slot).ok())
                .collect(),
        }
    }
}

/// Everything Wavi saves besides its parameters. Wavetables are only named here.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviPatch {
    pub preset: Option<String>,
    /// Name of each oscillator's own wavetable; `None` while it plays a built-in one.
    pub tables: Vec<Option<String>>,
    /// Audio sources of granular and spectral oscillators.
    pub sources: Vec<Option<u64>>,
    pub lfos: Vec<UiWaviLfo>,
    pub steps: Vec<UiWaviStep>,
    pub clips: Vec<UiWaviClip>,
    pub rack: Vec<UiWaviChain>,
}

impl From<WaviPatch> for UiWaviPatch {
    fn from(patch: WaviPatch) -> Self {
        Self {
            preset: patch.preset,
            tables: patch
                .tables
                .into_iter()
                .map(|table| table.map(|table| table.name))
                .collect(),
            sources: patch.sources.to_vec(),
            lfos: patch.lfos.into_iter().map(Into::into).collect(),
            steps: patch.arp_steps.into_iter().map(Into::into).collect(),
            clips: patch.clips.into_iter().map(Into::into).collect(),
            rack: patch.rack.into_iter().map(Into::into).collect(),
        }
    }
}

pub fn get_wavi_patch(ctx: &DawContext, generator_id: u64) -> Result<UiWaviPatch, String> {
    read_ctx!(ctx);
    wavi_api::wavi_patch(ctx, GeneratorId::from_u64(generator_id))
        .map(Into::into)
        .map_err(|error| error.to_string())
}

/// Replaces all settings with factory preset `index` of the catalog.
pub fn load_wavi_preset(ctx: &DawContext, generator_id: u64, index: u32) -> Result<(), String> {
    project_ctx!(ctx);
    wavi_api::load_wavi_preset(ctx, GeneratorId::from_u64(generator_id), place(index))
        .map_err(|error| error.to_string())
}

/// Sets the audio source an oscillator plays in granular and spectral mode.
pub fn set_wavi_source(
    ctx: &DawContext,
    generator_id: u64,
    oscillator: u32,
    source_id: Option<u64>,
) -> Result<(), String> {
    project_ctx!(ctx);
    wavi_api::set_wavi_source(
        ctx,
        GeneratorId::from_u64(generator_id),
        place(oscillator),
        source_id.map(AudioSourceId::from_u64),
    )
    .map_err(|error| error.to_string())
}

pub fn set_wavi_lfo(
    ctx: &DawContext,
    generator_id: u64,
    lfo: u32,
    drawing: UiWaviLfo,
) -> Result<(), String> {
    project_ctx!(ctx);
    wavi_api::set_wavi_lfo(
        ctx,
        GeneratorId::from_u64(generator_id),
        place(lfo),
        drawing.into(),
    )
    .map_err(|error| error.to_string())
}

pub fn set_wavi_steps(
    ctx: &DawContext,
    generator_id: u64,
    steps: Vec<UiWaviStep>,
) -> Result<(), String> {
    project_ctx!(ctx);
    let steps = steps.into_iter().map(Into::into).collect();
    wavi_api::set_wavi_arp_steps(ctx, GeneratorId::from_u64(generator_id), steps)
        .map_err(|error| error.to_string())
}

pub fn set_wavi_clip(
    ctx: &DawContext,
    generator_id: u64,
    index: u32,
    clip: UiWaviClip,
) -> Result<(), String> {
    project_ctx!(ctx);
    wavi_api::set_wavi_clip(
        ctx,
        GeneratorId::from_u64(generator_id),
        place(index),
        clip.into(),
    )
    .map_err(|error| error.to_string())
}

// =====================================
// Effect rack
// =====================================

/// Adds an effect of the catalog after the others of a chain, and returns its slot.
pub fn add_wavi_effect(
    ctx: &DawContext,
    generator_id: u64,
    chain: u32,
    kind: u32,
) -> Result<u32, String> {
    project_ctx!(ctx);
    let slot = wavi_api::add_wavi_effect(
        ctx,
        GeneratorId::from_u64(generator_id),
        place(chain),
        variant_of(kind)?,
    )
    .map_err(|error| error.to_string())?;
    u32::try_from(slot).map_err(|error| error.to_string())
}

/// Replaces the effect in a slot with another one of the catalog. Kind 0 empties the slot.
pub fn set_wavi_effect(
    ctx: &DawContext,
    generator_id: u64,
    chain: u32,
    slot: u32,
    kind: u32,
) -> Result<(), String> {
    project_ctx!(ctx);
    wavi_api::set_wavi_effect(
        ctx,
        GeneratorId::from_u64(generator_id),
        place(chain),
        place(slot),
        variant_of(kind)?,
    )
    .map_err(|error| error.to_string())
}

/// Changes the part an effect works on and the response of a convolution.
pub fn set_wavi_effect_options(
    ctx: &DawContext,
    generator_id: u64,
    chain: u32,
    slot: u32,
    options: UiWaviEffect,
) -> Result<(), String> {
    project_ctx!(ctx);
    let options = RackSlot {
        kind: variant_of(options.kind)?,
        part: variant_of::<SplitPart>(options.split_part)?,
        impulse: variant_of(options.impulse)?,
        impulse_source: options.impulse_source,
    };
    wavi_api::set_wavi_effect_options(
        ctx,
        GeneratorId::from_u64(generator_id),
        place(chain),
        place(slot),
        options,
    )
    .map_err(|error| error.to_string())
}

/// Moves an effect from one place of the playing order to another.
pub fn move_wavi_effect(
    ctx: &DawContext,
    generator_id: u64,
    chain: u32,
    from: u32,
    to: u32,
) -> Result<(), String> {
    project_ctx!(ctx);
    wavi_api::move_wavi_effect(
        ctx,
        GeneratorId::from_u64(generator_id),
        place(chain),
        place(from),
        place(to),
    )
    .map_err(|error| error.to_string())
}

// =====================================
// Modulation
// =====================================

/// Lets a source move a control, and returns the row of the matrix. `amount` is a share of the
/// control's range, from -1.0 to 1.0.
pub fn assign_wavi_modulation(
    ctx: &DawContext,
    generator_id: u64,
    source: u32,
    destination: u32,
    amount: f32,
) -> Result<u32, String> {
    project_ctx!(ctx);
    let row = wavi_api::assign_wavi_modulation(
        ctx,
        GeneratorId::from_u64(generator_id),
        variant_of(source)?,
        place(destination),
        amount,
    )
    .map_err(|error| error.to_string())?;
    u32::try_from(row).map_err(|error| error.to_string())
}

// =====================================
// Wavetables
// =====================================

/// A wavetable as the screen draws it.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviTable {
    pub name: String,
    pub frames: u32,
    /// `points` samples of each frame, frame after frame.
    pub overview: Vec<f32>,
    pub points: u32,
}

impl From<TableData> for UiWaviTable {
    fn from(table: TableData) -> Self {
        let samples = table.samples();
        let step = FRAME_SIZE.checked_div(OVERVIEW_POINTS).unwrap_or(1).max(1);
        Self {
            name: table.name,
            frames: u32::try_from(samples.as_chunks::<FRAME_SIZE>().0.len()).unwrap_or(u32::MAX),
            overview: samples.into_iter().step_by(step).collect(),
            points: u32::try_from(OVERVIEW_POINTS).unwrap_or(u32::MAX),
        }
    }
}

/// One frame of a wavetable, for the editor.
#[derive(Clone, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiWaviFrame {
    pub samples: Vec<f32>,
    /// Amplitudes of the harmonics, from the fundamental up.
    pub harmonics: Vec<f32>,
}

/// One change to a wavetable.
#[derive(Clone, Debug)]
pub enum UiWaviTableEdit {
    /// Replaces the wave of a frame.
    Draw {
        frame: u32,
        samples: Vec<f32>,
    },
    /// Calculates a frame, or all of them for `None`.
    Formula {
        frame: Option<u32>,
        text: String,
    },
    /// Sets the lowest harmonics of a frame.
    Harmonics {
        frame: u32,
        amplitudes: Vec<f32>,
    },
    Duplicate {
        frame: u32,
    },
    Remove {
        frame: u32,
    },
    Move {
        from: u32,
        to: u32,
    },
}

impl From<UiWaviTableEdit> for TableEdit {
    fn from(edit: UiWaviTableEdit) -> Self {
        match edit {
            UiWaviTableEdit::Draw { frame, samples } => Self::Draw {
                frame: place(frame),
                samples,
            },
            UiWaviTableEdit::Formula { frame, text } => Self::Formula {
                frame: frame.map(place),
                text,
            },
            UiWaviTableEdit::Harmonics { frame, amplitudes } => Self::Harmonics {
                frame: place(frame),
                amplitudes,
            },
            UiWaviTableEdit::Duplicate { frame } => Self::Duplicate {
                frame: place(frame),
            },
            UiWaviTableEdit::Remove { frame } => Self::Remove {
                frame: place(frame),
            },
            UiWaviTableEdit::Move { from, to } => Self::Move {
                from: place(from),
                to: place(to),
            },
        }
    }
}

fn table(
    ctx: &DawContext,
    generator_id: u64,
    oscillator: u32,
    builtin: u32,
) -> Result<TableData, String> {
    read_ctx!(ctx);
    wavi_api::wavi_table(
        ctx,
        GeneratorId::from_u64(generator_id),
        place(oscillator),
        variant_of::<BuiltinTable>(builtin)?,
    )
    .map_err(|error| error.to_string())
}

/// The wavetable of an oscillator. `builtin` is the value of its table parameter, and counts
/// when the oscillator has no table of its own.
pub fn get_wavi_table(
    ctx: &DawContext,
    generator_id: u64,
    oscillator: u32,
    builtin: u32,
) -> Result<UiWaviTable, String> {
    table(ctx, generator_id, oscillator, builtin).map(Into::into)
}

/// One frame of the table that [`get_wavi_table`] shows.
pub fn get_wavi_frame(
    ctx: &DawContext,
    generator_id: u64,
    oscillator: u32,
    builtin: u32,
    frame: u32,
) -> Result<UiWaviFrame, String> {
    let samples = table(ctx, generator_id, oscillator, builtin)?.samples();
    let samples = samples
        .as_chunks::<FRAME_SIZE>()
        .0
        .get(place(frame))
        .ok_or("The wavetable has no such frame")?
        .to_vec();
    Ok(UiWaviFrame {
        harmonics: harmonics_of(&samples, EDITED_HARMONICS),
        samples,
    })
}

/// Changes the wavetable of an oscillator. A built-in table is copied first.
pub fn edit_wavi_table(
    ctx: &DawContext,
    generator_id: u64,
    oscillator: u32,
    edit: UiWaviTableEdit,
) -> Result<(), String> {
    project_ctx!(ctx);
    wavi_api::edit_wavi_table(
        ctx,
        GeneratorId::from_u64(generator_id),
        place(oscillator),
        &edit.into(),
    )
    .map_err(|error| error.to_string())
}

/// Cuts an audio source of the project into a wavetable. `cycle` is the length of a frame in
/// samples; `None` detects it.
pub fn load_wavi_table(
    ctx: &DawContext,
    generator_id: u64,
    oscillator: u32,
    source_id: u64,
    cycle: Option<u32>,
) -> Result<(), String> {
    project_ctx!(ctx);
    wavi_api::load_wavi_table(
        ctx,
        GeneratorId::from_u64(generator_id),
        place(oscillator),
        AudioSourceId::from_u64(source_id),
        cycle.map(place),
    )
    .map_err(|error| error.to_string())
}

/// Gives an oscillator the built-in wavetables back.
pub fn reset_wavi_table(
    ctx: &DawContext,
    generator_id: u64,
    oscillator: u32,
) -> Result<(), String> {
    project_ctx!(ctx);
    wavi_api::set_wavi_table(
        ctx,
        GeneratorId::from_u64(generator_id),
        place(oscillator),
        None,
    )
    .map_err(|error| error.to_string())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test fixtures")]
mod tests {
    use super::*;
    use crate::sync::check_random;
    use karbeat_audio::context::DawContext as CoreDawContext;
    use karbeat_core_api::track_api::add_midi_track_with_generator_id;
    use karbeat_plugins::generator::wavi::WAVI_ID;

    #[test]
    fn the_catalog_matches_the_synth() {
        let catalog = wavi_catalog();
        assert_eq!(catalog.presets.len(), PRESETS.len());
        assert_eq!(catalog.effects.len(), EffectKind::variants().len());
        assert!(catalog.effects[0].knobs.is_empty());
        assert_eq!(catalog.sources[0], "None");
        assert_eq!(catalog.destinations[0].name, "Osc A Position");
        assert_eq!(catalog.destinations[0].param_id, hash_str("osc0/wt_pos"));
    }

    #[test]
    fn edits_reach_the_project() {
        check_random(
            || {
                let mut core = CoreDawContext::new();
                let track = add_midi_track_with_generator_id(&mut core, hash_str(WAVI_ID)).unwrap();
                let wavi = core.app_state.tracks[track.id]
                    .generator
                    .as_ref()
                    .unwrap()
                    .id
                    .to_u64();
                let ctx = DawContext::new(core);

                let before = get_wavi_table(&ctx, wavi, 0, 0).unwrap();
                assert_eq!(before.overview.len(), before.frames as usize * 128);
                let edit = UiWaviTableEdit::Duplicate { frame: 0 };
                edit_wavi_table(&ctx, wavi, 0, edit).unwrap();
                let after = get_wavi_table(&ctx, wavi, 0, 0).unwrap();
                assert_eq!(after.frames, before.frames + 1);
                let frame = get_wavi_frame(&ctx, wavi, 0, 0, 1).unwrap();
                assert_eq!((frame.samples.len(), frame.harmonics.len()), (2_048, 128));
                assert!(get_wavi_frame(&ctx, wavi, 0, 0, 999).is_err());

                set_wavi_effect(&ctx, wavi, 0, 2, 1).unwrap();
                assert!(set_wavi_effect(&ctx, wavi, 0, 2, 99).is_err());
                let patch = get_wavi_patch(&ctx, wavi).unwrap();
                assert_eq!(patch.rack[0].effects[2].kind, 1);
                assert!(patch.tables[0].is_some());
                reset_wavi_table(&ctx, wavi, 0).unwrap();
                assert!(get_wavi_patch(&ctx, wavi).unwrap().tables[0].is_none());
            },
            1,
        );
    }
}
