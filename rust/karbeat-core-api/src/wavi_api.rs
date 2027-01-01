//! Edits of what Wavi saves besides its parameters: presets, wavetables, drawn LFOs, steps,
//! clips, and the effect rack.

use anyhow::{Context, anyhow, ensure};
use karbeat_audio::{context::DawContext, event::PluginTarget};
use karbeat_core::{
    core::{
        history::actions::GeneratorStateChanged,
        project::{AudioWaveform, GeneratorId, PluginInstance, generator::GeneratorInstanceType},
    },
    shared::id::AudioSourceId,
};
use karbeat_dsp::wavetable::BuiltinTable;
use karbeat_plugin_api::traits::AudioPlugin;
use karbeat_plugin_types::EnumParam;
use karbeat_plugins::generator::wavi::{
    WAVI_ID, Wavi,
    matrix::{MATRIX_SLOTS, describe},
    params::{MatrixSlotParams, ModulationSource},
    patch::{EffectKind, LfoDrawing, RackSlot, TableData, WaviPatch},
    patch_of_state,
    sequencer::{ArpStep, NoteClip},
    state_of_preset,
    table_editor::{self, TableEdit},
};
use karbeat_utils::hash::hash_str;

use super::{plugin_api::set_plugin_parameter, project_api::capture_live_state};

// =====================================
// Reading and replacing the state
// =====================================

/// The plugin of generator `generator_id` as the project saves it, if it is a Wavi.
fn wavi_instance(ctx: &DawContext, generator_id: GeneratorId) -> anyhow::Result<&PluginInstance> {
    let generator = ctx
        .app_state
        .generator_pool
        .get(generator_id)
        .ok_or_else(|| anyhow!("Generator {generator_id} not found"))?;
    let GeneratorInstanceType::Plugin(plugin) = &generator.instance_type;
    ensure!(
        plugin.registry_id == hash_str(WAVI_ID) && plugin.external.is_none(),
        "Generator {generator_id} is not a Wavi"
    );
    Ok(plugin)
}

/// Everything the Wavi of generator `generator_id` saves besides its parameters.
pub fn wavi_patch(ctx: &DawContext, generator_id: GeneratorId) -> anyhow::Result<WaviPatch> {
    patch_of_state(&wavi_instance(ctx, generator_id)?.plugin_state).map_err(|error| anyhow!(error))
}

/// The Wavi of generator `generator_id` with its live settings.
fn live_wavi(ctx: &mut DawContext, generator_id: GeneratorId) -> anyhow::Result<Wavi> {
    wavi_instance(ctx, generator_id)?;
    if let Err(error) = capture_live_state(ctx, &[PluginTarget::Generator(generator_id)], &[]) {
        tracing::warn!("Editing Wavi without its live settings: {error:#}");
    }
    let mut wavi = Wavi::default();
    wavi.set_state(&wavi_instance(ctx, generator_id)?.plugin_state);
    Ok(wavi)
}

/// Replaces the saved state and installs a Wavi that plays it. Sounding notes stop.
fn replace_state(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    label: &'static str,
    after: Vec<u8>,
) -> anyhow::Result<()> {
    let before = wavi_instance(ctx, generator_id)?.plugin_state.clone();
    if before == after {
        return Ok(());
    }
    let change = GeneratorStateChanged::new(generator_id, label, before, after);
    let sync = change.apply(ctx.app_state.unrecorded())?;
    ctx.apply_engine_sync(sync);
    ctx.push_history(change);
    Ok(())
}

/// Changes the Wavi of generator `generator_id` as one undoable step named `label`.
pub fn edit_wavi<T>(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    label: &'static str,
    edit: impl FnOnce(&mut Wavi) -> anyhow::Result<T>,
) -> anyhow::Result<T> {
    let mut wavi = live_wavi(ctx, generator_id)?;
    let before = wavi.get_state();
    let result = edit(&mut wavi)?;
    let after = wavi.get_state();
    if after != before {
        replace_state(ctx, generator_id, label, after)?;
    }
    Ok(result)
}

/// Changes the patch of a Wavi as one undoable step named `label`.
pub fn edit_wavi_patch<T>(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    label: &'static str,
    edit: impl FnOnce(&mut WaviPatch) -> anyhow::Result<T>,
) -> anyhow::Result<T> {
    edit_wavi(ctx, generator_id, label, |wavi| {
        let mut patch = wavi.patch().clone();
        let result = edit(&mut patch)?;
        wavi.set_patch(patch).map_err(|error| anyhow!(error))?;
        Ok(result)
    })
}

/// Replaces all settings with factory preset `index`.
pub fn load_wavi_preset(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    index: usize,
) -> anyhow::Result<()> {
    let state = state_of_preset(index).ok_or_else(|| anyhow!("Wavi has no preset {index}"))?;
    live_wavi(ctx, generator_id)?;
    replace_state(ctx, generator_id, "Load Preset", state)
}

// =====================================
// Oscillators
// =====================================

fn audio_source(ctx: &DawContext, source: AudioSourceId) -> anyhow::Result<&AudioWaveform> {
    ctx.app_state
        .asset_library
        .source_map
        .get(source)
        .map(|source| &**source)
        .ok_or_else(|| anyhow!("Audio source {source} not found"))
}

/// Sets the audio source oscillator `oscillator` plays in granular and spectral mode.
pub fn set_wavi_source(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    oscillator: usize,
    source: Option<AudioSourceId>,
) -> anyhow::Result<()> {
    if let Some(source) = source {
        audio_source(ctx, source)?;
    }
    edit_wavi_patch(ctx, generator_id, "Change Oscillator Source", |patch| {
        *patch
            .sources
            .get_mut(oscillator)
            .context("Wavi has three oscillators")? = source.map(AudioSourceId::to_u64);
        Ok(())
    })
}

/// The wavetable of an oscillator: its own, or a copy of the built-in one it plays.
pub fn wavi_table(
    ctx: &DawContext,
    generator_id: GeneratorId,
    oscillator: usize,
    builtin: BuiltinTable,
) -> anyhow::Result<TableData> {
    let patch = wavi_patch(ctx, generator_id)?;
    let own = patch
        .tables
        .into_iter()
        .nth(oscillator)
        .context("Wavi has three oscillators")?;
    Ok(own.unwrap_or_else(|| table_editor::copy_of(builtin)))
}

/// Gives an oscillator its own wavetable, or the built-in ones back for `None`.
pub fn set_wavi_table(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    oscillator: usize,
    table: Option<TableData>,
) -> anyhow::Result<()> {
    edit_wavi_patch(ctx, generator_id, "Change Wavetable", |patch| {
        *patch
            .tables
            .get_mut(oscillator)
            .context("Wavi has three oscillators")? = table;
        Ok(())
    })
}

/// Edits the wavetable of an oscillator. An oscillator that plays a built-in table gets its own
/// copy first.
pub fn edit_wavi_table(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    oscillator: usize,
    change: &TableEdit,
) -> anyhow::Result<()> {
    edit_wavi(ctx, generator_id, "Edit Wavetable", |wavi| {
        let builtin = wavi
            .oscillators
            .get(oscillator)
            .map(|oscillator| oscillator.table.get())
            .context("Wavi has three oscillators")?;
        let mut patch = wavi.patch().clone();
        if let Some(table) = patch.tables.get_mut(oscillator) {
            let current = table
                .take()
                .unwrap_or_else(|| table_editor::copy_of(builtin));
            *table = Some(table_editor::edit(&current, change)?);
        }
        wavi.set_patch(patch).map_err(|error| anyhow!(error))
    })
}

/// Cuts an audio source of the project into a wavetable. `cycle` is the length of one frame in
/// samples; it is detected when it is `None`.
pub fn load_wavi_table(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    oscillator: usize,
    source: AudioSourceId,
    cycle: Option<usize>,
) -> anyhow::Result<()> {
    let source = audio_source(ctx, source)?;
    let samples = source
        .active_samples()
        .context("The audio of this source is missing")?;
    let table =
        table_editor::from_recording(&source.name, samples, usize::from(source.channels), cycle)?;
    set_wavi_table(ctx, generator_id, oscillator, Some(table))
}

// =====================================
// LFOs, steps, and clips
// =====================================

/// Replaces the drawn shape and path of LFO `lfo`.
pub fn set_wavi_lfo(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    lfo: usize,
    drawing: LfoDrawing,
) -> anyhow::Result<()> {
    edit_wavi_patch(ctx, generator_id, "Draw LFO", |patch| {
        *patch.lfos.get_mut(lfo).context("Wavi has four LFOs")? = drawing;
        Ok(())
    })
}

/// Replaces the steps of the arpeggiator's pattern.
pub fn set_wavi_arp_steps(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    steps: Vec<ArpStep>,
) -> anyhow::Result<()> {
    ensure!(!steps.is_empty(), "A pattern needs at least one step");
    edit_wavi_patch(ctx, generator_id, "Edit Arpeggiator Steps", |patch| {
        patch.arp_steps = steps;
        Ok(())
    })
}

/// Replaces clip `index` of the clip player.
pub fn set_wavi_clip(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    index: usize,
    clip: NoteClip,
) -> anyhow::Result<()> {
    edit_wavi_patch(ctx, generator_id, "Edit Wavi Clip", |patch| {
        *patch.clips.get_mut(index).context("Wavi has 12 clips")? = clip;
        Ok(())
    })
}

// =====================================
// Effect rack
// =====================================

/// Adds an effect with its usual settings after the others of chain `chain` (the main one, then
/// the buses), and returns its slot.
pub fn add_wavi_effect(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    chain: usize,
    kind: EffectKind,
) -> anyhow::Result<usize> {
    ensure!(kind != EffectKind::Empty, "Choose an effect to add");
    edit_wavi(ctx, generator_id, "Add Wavi Effect", |wavi| {
        wavi.add_effect(chain, kind).map_err(|error| anyhow!(error))
    })
}

/// Replaces the effect in slot `slot` of chain `chain` with another one and its usual settings.
/// [`EffectKind::Empty`] removes it.
pub fn set_wavi_effect(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    chain: usize,
    slot: usize,
    kind: EffectKind,
) -> anyhow::Result<()> {
    let label = if kind == EffectKind::Empty {
        "Remove Wavi Effect"
    } else {
        "Replace Wavi Effect"
    };
    edit_wavi(ctx, generator_id, label, |wavi| {
        wavi.set_effect(chain, slot, kind)
            .map_err(|error| anyhow!(error))
    })
}

/// Changes what an effect works on, or the response of a convolution. The kind stays.
pub fn set_wavi_effect_options(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    chain: usize,
    slot: usize,
    options: RackSlot,
) -> anyhow::Result<()> {
    if let Some(source) = options.impulse_source {
        audio_source(ctx, AudioSourceId::from_u64(source))?;
    }
    edit_wavi_patch(ctx, generator_id, "Change Wavi Effect", |patch| {
        let place = patch
            .rack
            .get_mut(chain)
            .and_then(|chain| chain.slots.get_mut(slot))
            .context("There is no such place in the effect rack")?;
        *place = RackSlot {
            kind: place.kind,
            ..options
        };
        Ok(())
    })
}

/// Moves the effect at place `from` of a chain's playing order to place `to`.
pub fn move_wavi_effect(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    chain: usize,
    from: usize,
    to: usize,
) -> anyhow::Result<()> {
    edit_wavi_patch(ctx, generator_id, "Move Wavi Effect", |patch| {
        let moved = patch
            .rack
            .get_mut(chain)
            .and_then(|chain| chain.order.get_mut(from.min(to)..=from.max(to)))
            .context("There is no such place in the effect rack")?;
        if from < to {
            moved.rotate_left(1);
        } else {
            moved.rotate_right(1);
        }
        Ok(())
    })
}

// =====================================
// Modulation
// =====================================

/// The matrix row for a source and destination: the one that has both already, or a free one.
fn matrix_row(
    rows: &[MatrixSlotParams; MATRIX_SLOTS],
    source: ModulationSource,
    destination: usize,
) -> Option<usize> {
    let target = i32::try_from(destination).ok()?;
    rows.iter()
        .position(|row| row.source.get() == source && row.destination.get() == target)
        .or_else(|| {
            rows.iter().position(|row| {
                row.source.get() == ModulationSource::None || row.destination.get() == 0
            })
        })
}

/// Lets `source` move the control with index `destination`, and returns the matrix row used.
/// `amount` is the share of the control's range, from -1.0 to 1.0. Sounding notes go on.
pub fn assign_wavi_modulation(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    source: ModulationSource,
    destination: usize,
    amount: f32,
) -> anyhow::Result<usize> {
    ensure!(source != ModulationSource::None, "Choose a source first");
    ensure!(
        describe(destination).is_some(),
        "Wavi has no destination {destination}"
    );
    ensure!(amount.is_finite(), "The amount is not a number");
    let wavi = live_wavi(ctx, generator_id)?;
    let row = matrix_row(&wavi.slots, source, destination)
        .context("All 32 rows of the matrix are in use")?;
    let is_new = wavi
        .slots
        .get(row)
        .is_some_and(|slot| slot.source.get() != source);

    let target = PluginTarget::Generator(generator_id);
    ctx.edit_together("Assign Modulation", |ctx| {
        let mut set = |name: &str, value: f32| {
            set_plugin_parameter(ctx, &target, hash_str(&format!("mod{row}/{name}")), value)
        };
        if is_new {
            set("scale", ModulationSource::None.to_index() as f32)?;
        }
        set("on", 1.0)?;
        set("source", source.to_index() as f32)?;
        set("destination", destination as f32)?;
        set("amount", amount.clamp(-1.0, 1.0))
    })?;
    Ok(row)
}
