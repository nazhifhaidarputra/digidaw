use karbeat_plugin_api::traits::AudioPlugin;
use karbeat_plugin_types::ParameterSpec;
use karbeat_plugins::{
    generator::sampler::{SAMPLER_ID, SET_SOURCE_COMMAND},
    registry::PluginInfo,
};

use karbeat_audio::{
    builtin_plugin::restore_builtin_plugin,
    commands::{AudioCommand, EffectTarget, retiring},
    context::DawContext,
    engine::PluginTelemetrySnapshot,
    event::PluginTarget,
    message::TelemetryHub,
};
use karbeat_core::{
    core::{
        history::actions::{ControlValue, SamplerSourceChanged},
        project::{
            AutomationTarget, EffectAutomationTarget, GeneratorId, GeneratorInstance,
            MasterAutomationTarget, MixerChannelParamTarget, TrackAutomationTarget, TrackId,
            generator::GeneratorInstanceType, mixer::EffectInstance,
        },
    },
    shared::id::*,
};
use karbeat_utils::hash::hash_str;

use super::{
    external_plugin_api::{descriptor, plugin_instance as external_plugin_api_plugin_instance},
    project_api::capture_live_state,
};
use serde_json::json;
use std::sync::atomic::{AtomicU32, Ordering};

// ============================================================================
// PARAMETER ID RESOLVER
// ============================================================================

/// Helper trait to allow the API to accept either raw u32 hashes or UI string paths.
pub trait IntoParamId {
    /// Resolves this value to the stable numeric parameter identifier used by the audio engine.
    fn into_id(self) -> u32;
}

impl IntoParamId for u32 {
    #[inline(always)]
    fn into_id(self) -> u32 {
        self
    }
}

impl IntoParamId for &str {
    fn into_id(self) -> u32 {
        hash_str(self)
    }
}

impl IntoParamId for String {
    fn into_id(self) -> u32 {
        hash_str(&self)
    }
}

/// Maps and collects catalog entries identified as instrument generators.
pub fn get_available_generators<C, U, M>(ctx: &DawContext, mapper: M) -> C
where
    M: Fn(&PluginInfo) -> U,
    C: FromIterator<U>,
{
    ctx.plugin_catalog
        .list()
        .iter()
        .filter(|plugin| plugin.is_synth)
        .map(mapper)
        .collect()
}

/// Maps and collects catalog entries identified as audio effects.
pub fn get_available_effects<C, U, M>(ctx: &DawContext, mapper: M) -> C
where
    M: Fn(&PluginInfo) -> U,
    C: FromIterator<U>,
{
    ctx.plugin_catalog
        .list()
        .iter()
        .filter(|plugin| !plugin.is_synth)
        .map(mapper)
        .collect()
}

/// Converts and collects every built-in plugin catalog entry.
pub fn get_available_plugins<P, C>(ctx: &DawContext) -> C
where
    P: From<PluginInfo>,
    C: FromIterator<P>,
{
    ctx.plugin_catalog
        .list()
        .into_iter()
        .map(|p| P::from(p))
        .collect()
}

/// Sets or clears the name a plugin generator is shown under, as one reversible operation. A
/// blank name restores the plugin's own name. Returns the generator as it is after the edit.
pub fn rename_generator(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    display_name: Option<&str>,
) -> anyhow::Result<GeneratorInstance> {
    ctx.edit("Rename Generator", |edit| {
        edit.rename_generator(generator_id, display_name)?;
        edit.generator_pool
            .get(generator_id)
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("Generator {generator_id} not found"))
    })
}

/// Maps a generator instance when `generator_id` exists in the project pool.
pub fn get_generator<M, U>(ctx: &DawContext, generator_id: &GeneratorId, mapper: M) -> Option<U>
where
    M: FnOnce(&GeneratorInstance) -> U,
{
    let generator = ctx.app_state.generator_pool.get(*generator_id)?;
    Some(mapper(generator))
}

/// Maps an effect from a track's mixer channel, returning `None` for either missing identifier.
pub fn get_effect<M, U>(
    ctx: &DawContext,
    track_id: &TrackId,
    effect_id: &EffectId,
    mapper: M,
) -> Option<U>
where
    M: FnOnce(&EffectInstance) -> U,
{
    let app = &ctx.app_state;

    let channel = app.mixer.channels.get(*track_id)?;

    let effect = channel
        .channel
        .effects
        .iter()
        .find(|e| e.id == *effect_id)?;

    Some(mapper(effect))
}

/// Maps an effect in the master bus when the effect identifier exists.
pub fn get_effect_from_master<M, U>(ctx: &DawContext, effect_id: &EffectId, mapper: M) -> Option<U>
where
    M: FnOnce(&EffectInstance) -> U,
{
    let channel = &ctx.app_state.mixer.master_bus;
    let effect = channel.effects.iter().find(|e| e.id == *effect_id)?;
    Some(mapper(effect))
}

/// Maps and collects a track's ordered effect chain, or returns `None` if the track has no channel.
pub fn get_effects_from_track<C, U, M>(ctx: &DawContext, track_id: &TrackId, mapper: M) -> Option<C>
where
    M: Fn(&EffectInstance) -> U,
    C: FromIterator<U>,
{
    let channel = ctx.app_state.mixer.channels.get(*track_id)?;

    Some(channel.channel.effects.iter().map(mapper).collect())
}

/// Maps and collects the master bus's ordered effect chain.
pub fn get_master_effects<C, U, M>(ctx: &DawContext, mapper: M) -> C
where
    M: Fn(&EffectInstance) -> U,
    C: FromIterator<U>,
{
    let channel = &ctx.app_state.mixer.master_bus;
    channel.effects.iter().map(mapper).collect()
}

/// Returns mapped parameter specifications for a plugin generator.
///
/// External instances use their captured specifications; built-in instances use registry metadata.
/// The value passed to `mapper` is the parameter's default value, not live telemetry.
pub fn get_generator_parameter_specs<F, T>(
    ctx: &DawContext,
    generator_id: &GeneratorId,
    mapper: F,
) -> Result<Vec<T>, String>
where
    F: Fn(ParameterSpec, f32) -> T,
{
    let target = PluginTarget::Generator(*generator_id);
    if descriptor(ctx, target).is_some() {
        return get_plugin_parameter_specs(ctx, &target, mapper).map_err(|error| error.to_string());
    }
    let generator_arc = ctx
        .app_state
        .generator_pool
        .get(*generator_id)
        .ok_or_else(|| format!("Generator {} not found", generator_id))?;

    let generator = generator_arc;

    let GeneratorInstanceType::Plugin(ref plugin_instance) = generator.instance_type;
    let specs = ctx
        .plugin_registry
        .get_plugin_parameter_specs_by_id(plugin_instance.registry_id);

    if let Some(specs) = specs {
        let result: Vec<T> = specs
            .into_iter()
            .map(|p| {
                let value = p.default_value as f32;
                mapper(p, value)
            })
            .collect();
        Ok(result)
    } else {
        Err(format!(
            "Generator '{}' (registry_id={}) not found in registry",
            plugin_instance.name, plugin_instance.registry_id
        ))
    }
}

/// Returns mapped parameter specifications for an effect on a track, bus, or master channel.
///
/// The value passed to `mapper` is each specification's default value. Missing channels, effects,
/// or registry entries are reported as descriptive strings.
pub fn get_effect_parameter_specs<F, T>(
    ctx: &DawContext,
    target: &EffectTarget,
    effect_id: &EffectId,
    mapper: F,
) -> Result<Vec<T>, String>
where
    F: Fn(ParameterSpec, f32) -> T,
{
    let plugin_target = match target {
        EffectTarget::Track(id) => PluginTarget::TrackEffect(*id, *effect_id),
        EffectTarget::Bus(id) => PluginTarget::BusEffect(*id, *effect_id),
        EffectTarget::Master => PluginTarget::MasterEffect(*effect_id),
    };
    if descriptor(ctx, plugin_target).is_some() {
        return get_plugin_parameter_specs(ctx, &plugin_target, mapper)
            .map_err(|error| error.to_string());
    }
    let (plugin_name, plugin_registry_id) = match target {
        EffectTarget::Track(track_id) => {
            let channel = ctx
                .app_state
                .mixer
                .channels
                .get(*track_id)
                .ok_or_else(|| format!("Track channel {} not found", track_id))?;
            let effect = channel
                .channel
                .effects
                .iter()
                .find(|e| e.id == *effect_id)
                .ok_or_else(|| format!("Effect {} not found", effect_id))?;
            (effect.instance.name.clone(), effect.instance.registry_id)
        }
        EffectTarget::Bus(bus_id) => {
            let bus = ctx
                .app_state
                .mixer
                .buses
                .get(*bus_id)
                .ok_or_else(|| format!("Bus {} not found", bus_id))?;
            let effect = bus
                .channel
                .effects
                .iter()
                .find(|e| e.id == *effect_id)
                .ok_or_else(|| format!("Effect {} not found", effect_id))?;
            (effect.instance.name.clone(), effect.instance.registry_id)
        }
        EffectTarget::Master => {
            let effect = ctx
                .app_state
                .mixer
                .master_bus
                .effects
                .iter()
                .find(|e| e.id == *effect_id)
                .ok_or_else(|| format!("Effect {} not found", effect_id))?;
            (effect.instance.name.clone(), effect.instance.registry_id)
        }
    };

    let specs = ctx
        .plugin_registry
        .get_plugin_parameter_specs_by_id(plugin_registry_id);

    if let Some(specs) = specs {
        let result: Vec<T> = specs
            .into_iter()
            .map(|p| {
                let value = p.default_value as f32;
                mapper(p, value)
            })
            .collect();
        Ok(result)
    } else {
        Err(format!(
            "Effect '{}' (registry_id={}) not found in registry",
            plugin_name, plugin_registry_id
        ))
    }
}

// ============================================================================
// UNIFIED PLUGIN STATE & PARAMETER SPECS
// ============================================================================

/// Unified method to get parameter specs for ANY plugin type
pub fn get_plugin_parameter_specs<F, T>(
    ctx: &DawContext,
    target: &PluginTarget,
    mapper: F,
) -> anyhow::Result<Vec<T>>
where
    F: Fn(ParameterSpec, f32) -> T,
{
    if let Some(plugin) =
        external_plugin_api_plugin_instance(ctx, *target).filter(|plugin| plugin.external.is_some())
    {
        return Ok(plugin
            .parameter_specs
            .iter()
            .cloned()
            .map(|spec| {
                #[allow(
                    clippy::as_conversions,
                    reason = "normalized parameter defaults fit in the engine's f32 value range"
                )]
                let value = spec.default_value as f32;
                mapper(spec, value)
            })
            .collect());
    }
    let (plugin_name, plugin_registry_id) = match target {
        PluginTarget::Generator(gen_id) => {
            let generator = ctx
                .app_state
                .generator_pool
                .get(*gen_id)
                .ok_or_else(|| anyhow::anyhow!("Generator {} not found", gen_id))?;

            let GeneratorInstanceType::Plugin(ref p) = generator.instance_type;
            (p.name.clone(), p.registry_id)
        }
        PluginTarget::TrackEffect(track_id, effect_id) => {
            let channel = ctx
                .app_state
                .mixer
                .channels
                .get(*track_id)
                .ok_or_else(|| anyhow::anyhow!("Track {} not found", track_id))?;
            let effect = channel
                .channel
                .effects
                .iter()
                .find(|e| e.id == *effect_id)
                .ok_or_else(|| anyhow::anyhow!("Effect {} not found", effect_id))?;
            (effect.instance.name.clone(), effect.instance.registry_id)
        }
        PluginTarget::BusEffect(bus_id, effect_id) => {
            let bus = ctx
                .app_state
                .mixer
                .buses
                .get(*bus_id)
                .ok_or_else(|| anyhow::anyhow!("Bus {} not found", bus_id))?;
            let effect = bus
                .channel
                .effects
                .iter()
                .find(|e| e.id == *effect_id)
                .ok_or_else(|| anyhow::anyhow!("Effect {} not found", effect_id))?;
            (effect.instance.name.clone(), effect.instance.registry_id)
        }
        PluginTarget::MasterEffect(effect_id) => {
            let effect = ctx
                .app_state
                .mixer
                .master_bus
                .effects
                .iter()
                .find(|e| e.id == *effect_id)
                .ok_or_else(|| anyhow::anyhow!("Effect {} not found", effect_id))?;
            (effect.instance.name.clone(), effect.instance.registry_id)
        }
    };

    let specs = ctx
        .plugin_registry
        .get_plugin_parameter_specs_by_id(plugin_registry_id)
        .ok_or_else(|| {
            anyhow::anyhow!(
                "Plugin '{}' (registry_id={}) not found in registry",
                plugin_name,
                plugin_registry_id
            )
        })?;

    let result: Vec<T> = specs
        .into_iter()
        .map(|p| {
            let value = p.default_value as f32;
            mapper(p, value)
        })
        .collect();

    Ok(result)
}

/// Returns only plugin parameters that explicitly support automation.
pub fn get_automatable_plugin_parameter_specs<F, T>(
    ctx: &DawContext,
    target: &PluginTarget,
    mapper: F,
) -> anyhow::Result<Vec<T>>
where
    F: Fn(ParameterSpec, f32) -> T,
{
    let specs = get_plugin_parameter_specs(ctx, target, |spec, value| (spec, value))?;
    Ok(specs
        .into_iter()
        .filter(|(spec, _)| spec.automatable)
        .map(|(spec, value)| mapper(spec, value))
        .collect())
}

// ============================================================================
// UNIFIED PARAMETER MUTATIONS
// ============================================================================

/// Unified method to set a parameter for ANY plugin type
pub fn set_plugin_parameter(
    ctx: &mut DawContext,
    target: &PluginTarget,
    param_id: impl IntoParamId,
    value: f32,
) -> anyhow::Result<()> {
    let param_id = param_id.into_id();
    learn_parameters(ctx, *target);
    learn_hosted_parameter(ctx, *target, param_id);
    ctx.send_audio_command(AudioCommand::SetParameter {
        target: *target,
        param_id,
        value,
    })?;
    ctx.record_control(
        "Change Plugin Parameter",
        ControlValue::Plugin {
            target: *target,
            param_id,
            value,
        },
    );
    Ok(())
}

/// Finds out the values a built-in plugin has before the user moves its first control, from its
/// saved settings.
fn learn_parameters(ctx: &mut DawContext, target: PluginTarget) {
    if ctx.plugin_controls.knows(target) {
        return;
    }
    let Some(plugin) =
        external_plugin_api_plugin_instance(ctx, target).filter(|plugin| plugin.external.is_none())
    else {
        return;
    };
    let Some((factory, _)) = ctx.plugin_registry.create_plugin_by_id(plugin.registry_id) else {
        return;
    };
    let restored = restore_builtin_plugin(factory, plugin);
    let values: Vec<_> = restored
        .get_parameter_specs()
        .into_iter()
        .map(|spec| (spec.id, restored.get_parameter(spec.id)))
        .collect();
    ctx.plugin_controls.learn(target, values);
}

/// Finds out the value a parameter of an external plugin has before the app changes it.
pub fn learn_hosted_parameter(ctx: &mut DawContext, target: PluginTarget, param_id: u32) {
    if !ctx.hosted_targets.contains_key(&target)
        || ctx.plugin_controls.value(target, param_id).is_some()
    {
        return;
    }
    let value = ctx.telemetry.plugin_snapshot(target).and_then(|snapshot| {
        let mut parameters = snapshot.parameters.into_iter();
        parameters.find(|(id, _)| *id == param_id)
    });
    ctx.plugin_controls.learn(target, value);
}

/// Signals the start of a parameter edit gesture, such as grabbing a knob. What it moves until
/// [`end_plugin_parameter_edit`] undoes as one step.
pub fn begin_plugin_parameter_edit(
    ctx: &mut DawContext,
    target: &PluginTarget,
    param_id: impl IntoParamId,
) -> anyhow::Result<()> {
    let param_id = param_id.into_id();
    let history = &mut ctx.history;
    ctx.plugin_controls
        .begin_drag(*target, param_id, || history.begin_series());
    ctx.send_audio_command(AudioCommand::BeginEdit {
        target: map_target_to_automation(target, param_id),
    })
}

/// Signals the end of a parameter edit gesture, such as releasing a knob.
pub fn end_plugin_parameter_edit(
    ctx: &mut DawContext,
    target: &PluginTarget,
    param_id: impl IntoParamId,
) -> anyhow::Result<()> {
    let param_id = param_id.into_id();
    ctx.plugin_controls.end_drag(*target, param_id);
    ctx.send_audio_command(AudioCommand::EndEdit {
        target: map_target_to_automation(target, param_id),
    })
}

fn map_target_to_automation(target: &PluginTarget, param_id: u32) -> AutomationTarget {
    match target {
        PluginTarget::Generator(id) => AutomationTarget::Generator {
            generator_id: *id,
            param_id,
        },
        PluginTarget::TrackEffect(track_id, effect_id) => AutomationTarget::Track {
            track_id: *track_id,
            track_target: TrackAutomationTarget::MixerChannel(MixerChannelParamTarget::Plugin {
                effect_id: *effect_id,
                target: EffectAutomationTarget::PluginParam { param_id },
            }),
        },
        PluginTarget::BusEffect(bus_id, effect_id) => AutomationTarget::Bus {
            bus_id: *bus_id,
            mix_target: MixerChannelParamTarget::Plugin {
                effect_id: *effect_id,
                target: EffectAutomationTarget::PluginParam { param_id },
            },
        },
        PluginTarget::MasterEffect(effect_id) => AutomationTarget::Master(
            MasterAutomationTarget::MixerChannel(MixerChannelParamTarget::Plugin {
                effect_id: *effect_id,
                target: EffectAutomationTarget::PluginParam { param_id },
            }),
        ),
    }
}

// ============================================================================
// UNIFIED PLUGIN COMMANDS (MAIN THREAD & AUDIO THREAD)
// ============================================================================

/// Executes a command on an uninstantiated plugin straight from the registry
pub fn execute_plugin_command_by_registry_id(
    ctx: &mut DawContext,
    registry_id: u32,
    command: &str,
    payload_value: &serde_json::Value,
) -> Option<serde_json::Value> {
    let (plugin_factory, _) = ctx.plugin_registry.create_plugin_by_id(registry_id)?;
    plugin_factory().execute_custom_command(command, payload_value)
}

/// Executes a command synchronously on the main thread using an instantiated plugin's saved state
pub fn execute_plugin_instance_command(
    ctx: &DawContext,
    target: &PluginTarget,
    command: &str,
    payload_value: &serde_json::Value,
) -> anyhow::Result<serde_json::Value> {
    let (plugin_name, plugin_registry_id, plugin_state) = match target {
        PluginTarget::Generator(gen_id) => {
            let generator = ctx
                .app_state
                .generator_pool
                .get(*gen_id)
                .ok_or_else(|| anyhow::anyhow!("Generator {} not found", gen_id))?;
            let GeneratorInstanceType::Plugin(p) = &generator.instance_type;
            (p.name.clone(), p.registry_id, p.plugin_state.clone())
        }
        PluginTarget::TrackEffect(t_id, e_id) => {
            let ch = ctx
                .app_state
                .mixer
                .channels
                .get(*t_id)
                .ok_or_else(|| anyhow::anyhow!("Track not found"))?;
            let ef = ch
                .channel
                .effects
                .iter()
                .find(|e| e.id == *e_id)
                .ok_or_else(|| anyhow::anyhow!("Effect not found"))?;
            (
                ef.instance.name.clone(),
                ef.instance.registry_id,
                ef.instance.plugin_state.clone(),
            )
        }
        PluginTarget::BusEffect(b_id, e_id) => {
            let bus = ctx
                .app_state
                .mixer
                .buses
                .get(*b_id)
                .ok_or_else(|| anyhow::anyhow!("Bus not found"))?;
            let ef = bus
                .channel
                .effects
                .iter()
                .find(|e| e.id == *e_id)
                .ok_or_else(|| anyhow::anyhow!("Effect not found"))?;
            (
                ef.instance.name.clone(),
                ef.instance.registry_id,
                ef.instance.plugin_state.clone(),
            )
        }
        PluginTarget::MasterEffect(e_id) => {
            let ef = ctx
                .app_state
                .mixer
                .master_bus
                .effects
                .iter()
                .find(|e| e.id == *e_id)
                .ok_or_else(|| anyhow::anyhow!("Effect not found"))?;
            (
                ef.instance.name.clone(),
                ef.instance.registry_id,
                ef.instance.plugin_state.clone(),
            )
        }
    };

    let mut temp_plugin = (ctx
        .plugin_registry
        .create_plugin_by_id(plugin_registry_id)
        .map(|(p, _)| p))
    .ok_or_else(|| anyhow::anyhow!("Plugin '{}' not found in registry", plugin_name))?(
    );

    if !plugin_state.is_empty() {
        temp_plugin.set_state(&plugin_state);
    }

    temp_plugin
        .execute_custom_command(command, payload_value)
        .ok_or_else(|| anyhow::anyhow!("Command '{}' not supported by '{}'", command, plugin_name))
}

/// Monotonically increasing counter used to generate unique request IDs.
static PLUGIN_COMMAND_REQUEST_ID: AtomicU32 = AtomicU32::new(1);

/// Dispatches a custom command to a live plugin instance running on the audio thread.
pub fn execute_live_plugin_command(
    ctx: &mut DawContext,
    target: PluginTarget,
    command: String,
    payload: serde_json::Value,
) -> anyhow::Result<u32> {
    let request_id = PLUGIN_COMMAND_REQUEST_ID.fetch_add(1, Ordering::Relaxed);

    ctx.send_audio_command(AudioCommand::ExecutePluginCommand {
        target,
        command,
        payload,
        request_id,
    })?;

    Ok(request_id)
}

// ============================================================================
// SAMPLER
// ============================================================================

/// The sampler plugin of generator `generator_id`, restored from project state.
fn sampler_from_project(
    ctx: &DawContext,
    generator_id: GeneratorId,
) -> anyhow::Result<Box<dyn AudioPlugin>> {
    let generator = ctx
        .app_state
        .generator_pool
        .get(generator_id)
        .ok_or_else(|| anyhow::anyhow!("Generator {generator_id} not found"))?;
    let GeneratorInstanceType::Plugin(plugin) = &generator.instance_type;
    let registry_id = hash_str(SAMPLER_ID);
    anyhow::ensure!(
        plugin.registry_id == registry_id && plugin.external.is_none(),
        "Generator {generator_id} is not a sampler"
    );
    let (factory, _) = ctx
        .plugin_registry
        .create_plugin_by_id(registry_id)
        .ok_or_else(|| anyhow::anyhow!("The sampler is not registered"))?;
    let mut sampler = factory();
    sampler.set_state(&plugin.plugin_state);
    Ok(sampler)
}

/// The audio source the sampler of generator `generator_id` plays; `None` when it plays its
/// built-in tone.
pub fn sampler_source(
    ctx: &DawContext,
    generator_id: GeneratorId,
) -> anyhow::Result<Option<AudioSourceId>> {
    let sampler = sampler_from_project(ctx, generator_id)?;
    Ok(sampler.audio_source().map(AudioSourceId::from_u64))
}

/// Makes the sampler of generator `generator_id` play the project audio source `source`, or
/// its built-in tone for `None`. Its sounding notes stop.
pub fn set_sampler_source(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    source: Option<AudioSourceId>,
) -> anyhow::Result<()> {
    if let Some(source) = source {
        anyhow::ensure!(
            ctx.app_state.asset_library.source_map.contains_key(source),
            "Audio source {source} not found"
        );
    }
    let target = PluginTarget::Generator(generator_id);
    // The project copy of the state is written below, so take the live settings first.
    if let Err(error) = capture_live_state(ctx, &[target], &[]) {
        tracing::warn!("Setting the sampler source without its live state: {error:#}");
    }
    let mut sampler = sampler_from_project(ctx, generator_id)?;
    let before = sampler.audio_source().map(AudioSourceId::from_u64);
    if before == source {
        return Ok(());
    }
    let state_before = sampler.get_state();
    let payload = json!({ "source": source.map(AudioSourceId::to_u64) });
    sampler.execute_custom_command(SET_SOURCE_COMMAND, &payload);
    let state = sampler.get_state();

    let app = ctx.app_state.unrecorded();
    for generator in app
        .tracks
        .values_mut()
        .filter_map(|track| track.generator.as_mut())
        .filter(|generator| generator.id == generator_id)
        .chain(app.generator_pool.get_mut(generator_id))
    {
        let GeneratorInstanceType::Plugin(plugin) = &mut generator.instance_type;
        plugin.plugin_state.clone_from(&state);
    }
    // Without an audio stream the engine installs the sampler from the project state later.
    if let Err(error) =
        execute_live_plugin_command(ctx, target, SET_SOURCE_COMMAND.to_owned(), payload)
    {
        tracing::debug!("The live sampler keeps its source until it is reinstalled: {error:#}");
    }
    ctx.push_history(SamplerSourceChanged::new(
        generator_id,
        before,
        source,
        state_before,
    ));
    Ok(())
}

// ============================================================================
// ZERO-QUEUE / LOCK-FREE TELEMETRY
// ============================================================================

/// Toggles whether the audio thread should generate and pack telemetry data for this plugin.
pub fn set_plugin_telemetry_subs(
    ctx: &mut DawContext,
    target: PluginTarget,
    buffers: Vec<String>,
    active: bool,
) -> anyhow::Result<()> {
    ctx.send_audio_command(AudioCommand::SetPluginTelemetrySubscription {
        target,
        // Built here so the audio thread can adopt the set without allocating.
        buffers: retiring(buffers.into_iter().collect()),
        active,
    })
}

/// Signals the end of a parameter edit gesture (e.g., user releases a knob).
pub fn end_generator_parameter_edit(
    ctx: &mut DawContext,
    generator_id: &GeneratorId,
    param_id: impl IntoParamId,
) -> anyhow::Result<()> {
    let param_id = param_id.into_id();

    let target = AutomationTarget::Generator {
        generator_id: *generator_id,
        param_id,
    };

    ctx.send_audio_command(AudioCommand::EndEdit { target })
}

// =============================================================
// ========= Shared pointer plugin telemetry getter ========
// =============================================================

/// Synchronously fetches the parameters and buffers for a specific plugin.
///
/// Takes the telemetry hub rather than the context, so callers read it without the core lock.
pub fn get_plugin_telemetry_sync(
    telemetry: &TelemetryHub,
    target: PluginTarget,
) -> Option<PluginTelemetrySnapshot> {
    telemetry.plugin_snapshot(target)
}
