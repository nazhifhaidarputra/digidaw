//! The parts of a Wavi sound that are not plain parameters.

use anyhow::{Context, bail, ensure};
use karbeat_audio::{context::DawContext, event::PluginTarget};
use karbeat_core::shared::id::GeneratorId;
use karbeat_core_api::{plugin_api, wavi_api};
use karbeat_dsp::modulation_lfo::LfoPoint;
use karbeat_plugin_types::EnumParam;
use karbeat_plugins::{
    generator::wavi::{
        matrix::{EFFECT_SLOTS, LAST_DESTINATION, describe},
        params::ModulationSource,
        patch::{BuiltinImpulse, EffectKind, LfoDrawing, RackSlot, SplitPart},
        presets::PRESETS,
        rack::{Knob, Scale},
        sequencer::{ArpStep, ClipNote, NoteClip},
        table_editor::TableEdit,
    },
    labels::label,
};
use karbeat_utils::hash::hash_str;
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

use crate::{lookup, session::Session, time::Key};

// =====================================
// What there is to choose from
// =====================================

fn variants<T: EnumParam>() -> Vec<String> {
    T::variants().iter().map(|name| label(name)).collect()
}

fn letters(text: &str) -> String {
    text.chars()
        .filter(|letter| letter.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The variant a request names, by its label or its name in the code.
fn variant<T: EnumParam>(what: &str, name: &str) -> anyhow::Result<T> {
    let wanted = letters(name);
    T::variants()
        .iter()
        .position(|variant| letters(variant) == wanted || letters(&label(variant)) == wanted)
        .map(T::from_index)
        .with_context(|| {
            format!(
                "There is no {what} {name}. There are: {}",
                variants::<T>().join(", ")
            )
        })
}

fn knob(knob: &Knob) -> Value {
    let range = match knob.scale {
        Scale::Linear(from, to) | Scale::Exponential(from, to) => json!([from, to]),
        Scale::Centred(most) => json!([-most, most]),
        Scale::Choice(names) => json!(names),
    };
    json!({ "name": knob.name, "unit": knob.unit, "range": range, "usual": knob.usual })
}

/// Presets, effects with their knobs, and modulation sources and destinations.
pub fn catalog() -> Value {
    let effects: Vec<_> = EffectKind::variants()
        .iter()
        .enumerate()
        .skip(1)
        .map(|(index, name)| {
            let knobs: Vec<_> = EffectKind::from_index(index)
                .knobs()
                .iter()
                .map(knob)
                .collect();
            json!({ "name": label(name), "knobs": knobs })
        })
        .collect();
    let destinations: Vec<_> = (0..=LAST_DESTINATION)
        .filter_map(describe)
        .filter(|(_, path)| !path.starts_with("fx"))
        .map(|(_, path)| path)
        .collect();
    let presets: Vec<_> = PRESETS
        .iter()
        .map(|preset| format!("{} ({})", preset.name, preset.category))
        .collect();
    json!({
        "presets": presets,
        "effects": effects,
        "impulses": variants::<BuiltinImpulse>(),
        "sources": variants::<ModulationSource>(),
        "destinations": destinations,
        "effect_destinations": "fx0/mix to fx23/p4, where the number is chain times 8 plus slot",
    })
}

// =====================================
// Presets and modulation
// =====================================

#[derive(Debug, Deserialize, JsonSchema)]
pub struct LoadPreset {
    /// Track with a Wavi.
    pub track: String,
    /// Name of the preset, such as `Growl Bass`. It replaces the whole sound.
    pub preset: String,
}

pub fn load_preset(session: &mut Session, request: &LoadPreset) -> anyhow::Result<Value> {
    session.make_room(64)?;
    let wavi = lookup::wavi(&session.ctx, &request.track)?;
    let wanted = letters(&request.preset);
    let index = PRESETS
        .iter()
        .position(|preset| letters(preset.name) == wanted)
        .with_context(|| {
            let names: Vec<_> = PRESETS.iter().map(|preset| preset.name).collect();
            format!(
                "Wavi has no preset {}. There are: {}",
                request.preset,
                names.join(", ")
            )
        })?;
    wavi_api::load_wavi_preset(&mut session.ctx, wavi, index)?;
    Ok(json!({ "track": request.track, "preset": request.preset }))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct Modulate {
    /// Track with a Wavi.
    pub track: String,
    /// What moves the parameter, such as `LFO 1` or `Envelope 2`.
    pub source: String,
    /// Path of the parameter, such as `filter0/cutoff` or `osc0/wt_pos`.
    pub destination: String,
    /// From -1 to 1. 0 takes the connection away.
    pub amount: f32,
}

pub fn modulate(session: &mut Session, request: &Modulate) -> anyhow::Result<Value> {
    session.make_room(64)?;
    let wavi = lookup::wavi(&session.ctx, &request.track)?;
    let source = variant::<ModulationSource>("modulation source", &request.source)?;
    ensure!(
        (-1.0..=1.0).contains(&request.amount),
        "The amount goes from -1 to 1"
    );
    let destination = (0..=LAST_DESTINATION)
        .find(|index| describe(*index).is_some_and(|(_, path)| path == request.destination))
        .with_context(|| {
            format!(
                "{} is not a modulation destination. wavi_catalog lists them",
                request.destination
            )
        })?;
    let row = wavi_api::assign_wavi_modulation(
        &mut session.ctx,
        wavi,
        source,
        destination,
        request.amount,
    )?;
    if request.amount == 0.0 {
        let target = PluginTarget::Generator(wavi);
        let id = hash_str(&format!("mod{row}/source"));
        plugin_api::set_plugin_parameter(&mut session.ctx, &target, id, 0.0)?;
    }
    Ok(json!({ "row": row }))
}

// =====================================
// Effect rack
// =====================================

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddWaviEffect {
    /// Track with a Wavi.
    pub track: String,
    /// Name of the effect, such as `Distortion`. wavi_catalog has them all with their knobs.
    pub effect: String,
    /// 0 is the main chain, 1 and 2 are the buses.
    #[serde(default)]
    pub chain: usize,
    /// Values by knob name, in the units of the knob.
    #[serde(default)]
    pub knobs: BTreeMap<String, lookup::Value>,
    /// Dry and wet mix, from 0 to 1.
    pub mix: Option<f32>,
    /// What a split effect before it passes on: `Both`, `First`, or `Second`.
    pub split_part: Option<String>,
    /// Response of a convolution.
    pub impulse: Option<String>,
}

/// Turn of a knob from 0 to 1 for the value a request gives.
fn turn_of(knob: &Knob, value: &lookup::Value) -> anyhow::Result<f32> {
    let value = match (value, knob.scale) {
        (lookup::Value::Choice(name), Scale::Choice(names)) => {
            let index = names
                .iter()
                .position(|choice| letters(choice) == letters(name));
            let index =
                index.with_context(|| format!("{} is one of: {}", knob.name, names.join(", ")))?;
            f32::from(u8::try_from(index)?)
        }
        (lookup::Value::Number(number), _) => narrowed(*number),
        _ => bail!("{} needs a number", knob.name),
    };
    let (from, to) = match knob.scale {
        Scale::Linear(from, to) | Scale::Exponential(from, to) => (from, to),
        Scale::Centred(most) => (-most, most),
        Scale::Choice(names) => (0.0, f32::from(u8::try_from(names.len())?) - 1.0),
    };
    ensure!(
        (from..=to).contains(&value),
        "{} goes from {from} to {to}, so it cannot be {value}",
        knob.name
    );
    Ok(knob.turn(value))
}

#[allow(
    clippy::as_conversions,
    reason = "knobs are 32-bit numbers, and the value is checked against their limits"
)]
fn narrowed(value: f64) -> f32 {
    value as f32
}

pub fn add_effect(session: &mut Session, request: &AddWaviEffect) -> anyhow::Result<Value> {
    session.make_room(64)?;
    let wavi = lookup::wavi(&session.ctx, &request.track)?;
    let kind = variant::<EffectKind>("Wavi effect", &request.effect)?;
    let part = request
        .split_part
        .as_ref()
        .map(|name| variant::<SplitPart>("split part", name))
        .transpose()?;
    let impulse = request
        .impulse
        .as_ref()
        .map(|name| variant::<BuiltinImpulse>("impulse", name))
        .transpose()?;
    let mut turns = Vec::new();
    for (name, value) in &request.knobs {
        let (index, knob) = kind
            .knobs()
            .iter()
            .enumerate()
            .find(|(_, knob)| letters(knob.name) == letters(name))
            .with_context(|| {
                let names: Vec<_> = kind.knobs().iter().map(|knob| knob.name).collect();
                format!("{} has: {}", request.effect, names.join(", "))
            })?;
        turns.push((
            format!("p{}", index.saturating_add(1)),
            turn_of(knob, value)?,
        ));
    }
    if let Some(mix) = request.mix {
        ensure!((0.0..=1.0).contains(&mix), "The mix goes from 0 to 1");
        turns.push(("mix".to_owned(), mix));
    }

    let place = session.ctx.edit_together("Add Wavi Effect", |ctx| {
        let slot = wavi_api::add_wavi_effect(ctx, wavi, request.chain, kind)?;
        if part.is_some() || impulse.is_some() {
            let options = RackSlot {
                kind,
                part: part.unwrap_or_default(),
                impulse: impulse.unwrap_or_default(),
                impulse_source: None,
            };
            wavi_api::set_wavi_effect_options(ctx, wavi, request.chain, slot, options)?;
        }
        let place = request
            .chain
            .checked_mul(EFFECT_SLOTS)
            .and_then(|first| first.checked_add(slot))
            .context("There is no such chain")?;
        set_turns(ctx, wavi, place, &turns)?;
        Ok(place)
    })?;
    Ok(json!({ "parameters": format!("fx{place}/") }))
}

fn set_turns(
    ctx: &mut DawContext,
    wavi: GeneratorId,
    place: usize,
    turns: &[(String, f32)],
) -> anyhow::Result<()> {
    let target = PluginTarget::Generator(wavi);
    for (name, turn) in turns {
        let id = hash_str(&format!("fx{place}/{name}"));
        plugin_api::set_plugin_parameter(ctx, &target, id, *turn)?;
    }
    Ok(())
}

// =====================================
// Drawings, steps, and wavetables
// =====================================

/// A point of a drawn LFO.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
pub struct ShapePoint {
    /// Time in the cycle, from 0 to 1.
    pub x: f32,
    /// From -1 to 1.
    pub y: f32,
    /// Bend of the line to the next point, from -1 to 1.
    #[serde(default)]
    pub tension: f32,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct Step {
    /// A step that is off is a rest.
    pub on: bool,
    /// From 0 to 1, 1 if left out.
    pub level: Option<f32>,
    /// Semitones added to the step.
    #[serde(default)]
    pub transpose: i8,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PhraseNote {
    pub beat: f64,
    pub length: f64,
    pub key: Key,
    pub velocity: Option<u8>,
}

/// A phrase a held key plays.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct Phrase {
    /// Number of the clip, from 1 to 12.
    pub clip: usize,
    /// Length of the loop in beats.
    pub beats: f64,
    /// Notes as played by C4. Other keys move them.
    pub notes: Vec<PhraseNote>,
}

/// A wavetable made from a formula.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct Formula {
    /// Oscillator from 0 to 2.
    pub oscillator: usize,
    /// Formula of x (-1 to 1 over a cycle) and z (0 to 1 over the table), such as
    /// `sin(pi*x*(1+6*z))`.
    pub formula: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct Shape {
    /// LFO from 0 to 3.
    pub lfo: usize,
    /// At least two points, from x 0 to x 1.
    pub points: Vec<ShapePoint>,
}

/// Changes to a Wavi. Parts left out stay as they are.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct DrawWavi {
    /// Track with a Wavi.
    pub track: String,
    #[serde(default)]
    pub lfos: Vec<Shape>,
    /// Steps of the arpeggiator.
    pub arp_steps: Option<Vec<Step>>,
    #[serde(default)]
    pub clips: Vec<Phrase>,
    #[serde(default)]
    pub wavetables: Vec<Formula>,
}

fn phrase(phrase: &Phrase) -> anyhow::Result<NoteClip> {
    let notes = phrase
        .notes
        .iter()
        .map(|note| {
            Ok(ClipNote {
                beat: note.beat,
                beats: note.length,
                key: note.key.number()?,
                velocity: note.velocity.unwrap_or(100),
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    Ok(NoteClip {
        beats: phrase.beats,
        notes,
    })
}

pub fn draw(session: &mut Session, request: &DrawWavi) -> anyhow::Result<Value> {
    session.make_room(64)?;
    let wavi = lookup::wavi(&session.ctx, &request.track)?;
    session.ctx.edit_together("Draw Wavi", |ctx| {
        for shape in &request.lfos {
            ensure!(shape.points.len() >= 2, "A shape needs at least two points");
            let current = wavi_api::wavi_patch(ctx, wavi)?;
            let old = current.lfos.get(shape.lfo).context("LFOs go from 0 to 3")?;
            let points = shape.points.iter().map(|point| LfoPoint {
                x: point.x,
                y: point.y,
                tension: point.tension,
            });
            let drawing = LfoDrawing {
                shape: points.collect(),
                path: old.path.clone(),
            };
            wavi_api::set_wavi_lfo(ctx, wavi, shape.lfo, drawing)?;
        }
        if let Some(steps) = &request.arp_steps {
            let steps = steps.iter().map(|step| ArpStep {
                enabled: step.on,
                level: step.level.unwrap_or(1.0),
                transpose: step.transpose,
            });
            wavi_api::set_wavi_arp_steps(ctx, wavi, steps.collect())?;
        }
        for clip in &request.clips {
            let index = clip.clip.checked_sub(1).context("Clips go from 1 to 12")?;
            wavi_api::set_wavi_clip(ctx, wavi, index, phrase(clip)?)?;
        }
        for table in &request.wavetables {
            let edit = TableEdit::Formula {
                frame: None,
                text: table.formula.clone(),
            };
            wavi_api::edit_wavi_table(ctx, wavi, table.oscillator, &edit)?;
        }
        Ok(())
    })?;
    Ok(json!({ "track": request.track }))
}
