//! Finds tracks, buses, plugins, and parameters by the names a request gives.

use anyhow::{Context, anyhow, bail, ensure};
use karbeat_audio::{
    builtin_plugin::restore_builtin_plugin, commands::MixerChannelTarget, context::DawContext,
    event::PluginTarget,
};
use karbeat_core::{
    core::project::{
        EffectInstance, GeneratorInstanceType, MixerChannel, PluginInstance, RoutingNode,
    },
    shared::id::{AudioSourceId, BusId, GeneratorId, PatternId, TrackId},
};
use karbeat_core_api::plugin_api::{get_available_effects, get_available_generators};
use karbeat_plugin_types::{ParameterSpec, ParameterValueType};
use karbeat_plugins::generator::wavi::WAVI_ID;
use karbeat_utils::hash::hash_str;
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;

/// Letters and digits of a name in lower case, without the maker's name in front.
fn simplified(name: &str) -> String {
    let letters: String = name
        .chars()
        .filter(|letter| letter.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    let short = letters
        .strip_prefix("digidaw")
        .or_else(|| letters.strip_prefix("digi"))
        .unwrap_or(&letters);
    short.to_owned()
}

/// The one item called `name`. Items are also found as `id:` and their number.
fn named<Id: Copy>(
    what: &str,
    name: &str,
    items: impl Iterator<Item = (Id, u64, String)>,
) -> anyhow::Result<Id> {
    let wanted_id = name
        .strip_prefix("id:")
        .and_then(|number| number.trim().parse::<u64>().ok());
    let mut found = Vec::new();
    let mut names = Vec::new();
    for (id, number, item_name) in items {
        if wanted_id == Some(number) {
            return Ok(id);
        }
        if item_name.eq_ignore_ascii_case(name) {
            found.push((id, number));
        }
        names.push(item_name);
    }
    match found.as_slice() {
        [(id, _)] => Ok(*id),
        [] => bail!("There is no {what} {name}. There are: {}", names.join(", ")),
        _ => {
            let ids: Vec<_> = found
                .iter()
                .map(|(_, number)| format!("id:{number}"))
                .collect();
            bail!(
                "Several are called {name}. Choose one of {}",
                ids.join(", ")
            )
        }
    }
}

// =====================================
// Tracks and mixer channels
// =====================================

pub fn track(ctx: &DawContext, name: &str) -> anyhow::Result<TrackId> {
    let tracks = ctx.app_state.tracks.iter();
    named(
        "track",
        name,
        tracks.map(|(id, track)| (id, id.to_u64(), track.name.clone())),
    )
}

pub fn bus(ctx: &DawContext, name: &str) -> anyhow::Result<BusId> {
    let buses = ctx.app_state.mixer.buses.iter();
    named(
        "bus",
        name,
        buses.map(|(id, bus)| (id, id.to_u64(), bus.name.clone())),
    )
}

/// A mixer channel: `master`, `track:Name`, `bus:Name`, or just the name.
pub fn channel(ctx: &DawContext, name: &str) -> anyhow::Result<MixerChannelTarget> {
    if name.eq_ignore_ascii_case("master") {
        return Ok(MixerChannelTarget::Master);
    }
    if let Some(name) = name.strip_prefix("track:") {
        return Ok(MixerChannelTarget::Track(track(ctx, name)?));
    }
    if let Some(name) = name.strip_prefix("bus:") {
        return Ok(MixerChannelTarget::Bus(bus(ctx, name)?));
    }
    match (track(ctx, name), bus(ctx, name)) {
        (Ok(_), Ok(_)) => bail!("{name} is a track and a bus. Write track:{name} or bus:{name}"),
        (Ok(id), Err(_)) => Ok(MixerChannelTarget::Track(id)),
        (Err(_), Ok(id)) => Ok(MixerChannelTarget::Bus(id)),
        (Err(no_track), Err(no_bus)) => bail!("{no_track}. {no_bus}"),
    }
}

pub fn mixer_channel(
    ctx: &DawContext,
    target: MixerChannelTarget,
) -> anyhow::Result<&MixerChannel> {
    let mixer = &ctx.app_state.mixer;
    match target {
        MixerChannelTarget::Track(id) => mixer.channels.get(id).map(|track| &track.channel),
        MixerChannelTarget::Bus(id) => mixer.buses.get(id).map(|bus| &bus.channel),
        MixerChannelTarget::Master => Some(&*mixer.master_bus),
    }
    .context("The mixer channel is gone")
}

pub fn channel_name(ctx: &DawContext, target: MixerChannelTarget) -> String {
    let app = &ctx.app_state;
    match target {
        MixerChannelTarget::Track(id) => app.tracks.get(id).map(|track| track.name.clone()),
        MixerChannelTarget::Bus(id) => app
            .mixer
            .buses
            .get(id)
            .map(|bus| format!("bus:{}", bus.name)),
        MixerChannelTarget::Master => Some("master".to_owned()),
    }
    .unwrap_or_else(|| "unknown".to_owned())
}

pub fn routing_node(target: MixerChannelTarget) -> RoutingNode {
    match target {
        MixerChannelTarget::Track(id) => RoutingNode::Track(id),
        MixerChannelTarget::Bus(id) => RoutingNode::Bus(id),
        MixerChannelTarget::Master => RoutingNode::Master,
    }
}

// =====================================
// Plugins
// =====================================

/// What kind of built-in plugin to look for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginKind {
    Instrument,
    Effect,
}

/// Registry numbers and names of the built-in plugins.
pub fn registry(ctx: &DawContext, kind: PluginKind) -> Vec<(u32, String)> {
    let mut plugins: Vec<_> = match kind {
        PluginKind::Instrument => {
            get_available_generators(ctx, |plugin| (plugin.id, plugin.name.clone()))
        }
        PluginKind::Effect => get_available_effects(ctx, |plugin| (plugin.id, plugin.name.clone())),
    };
    plugins.sort_by(|a, b| a.1.cmp(&b.1));
    plugins
}

/// Registry number of a built-in plugin. `Delay` finds "DigiDAW Delay" too.
pub fn registry_id(ctx: &DawContext, kind: PluginKind, name: &str) -> anyhow::Result<u32> {
    let plugins = registry(ctx, kind);
    let wanted = simplified(name);
    plugins
        .iter()
        .find(|(_, plugin)| simplified(plugin) == wanted)
        .map(|(id, _)| *id)
        .ok_or_else(|| {
            let names: Vec<_> = plugins.iter().map(|(_, name)| name.as_str()).collect();
            anyhow!(
                "There is no {kind:?} {name}. There are: {}",
                names.join(", ")
            )
        })
}

fn is_effect(effect: &EffectInstance, index: usize, name: &str) -> bool {
    if let Ok(number) = name.parse::<usize>() {
        return number.checked_sub(1) == Some(index);
    }
    let names = [
        Some(&effect.instance.name),
        effect.instance.display_name.as_ref(),
    ];
    names
        .into_iter()
        .flatten()
        .any(|effect| simplified(effect) == simplified(name))
}

/// A plugin: the track name for its instrument, or `channel/effect`, where the effect is its
/// name or its place in the chain, counted from 1.
pub fn plugin(ctx: &DawContext, name: &str) -> anyhow::Result<PluginTarget> {
    let Some((channel_name, effect_name)) = name.rsplit_once('/') else {
        return Ok(PluginTarget::Generator(generator(ctx, name)?));
    };
    let target = channel(ctx, channel_name)?;
    let effects = &mixer_channel(ctx, target)?.effects;
    let found: Vec<_> = effects
        .iter()
        .enumerate()
        .filter(|(index, effect)| is_effect(effect, *index, effect_name))
        .map(|(_, effect)| effect.id)
        .collect();
    let effect = match found.as_slice() {
        [effect] => *effect,
        [] => {
            let names: Vec<_> = effects
                .iter()
                .map(|effect| effect.instance.name.as_str())
                .collect();
            bail!(
                "{channel_name} has no effect {effect_name}. It has: {}",
                names.join(", ")
            )
        }
        _ => bail!("{channel_name} has several {effect_name}. Use the place in the chain"),
    };
    Ok(match target {
        MixerChannelTarget::Track(id) => PluginTarget::TrackEffect(id, effect),
        MixerChannelTarget::Bus(id) => PluginTarget::BusEffect(id, effect),
        MixerChannelTarget::Master => PluginTarget::MasterEffect(effect),
    })
}

/// The instrument of a track.
pub fn generator(ctx: &DawContext, track_name: &str) -> anyhow::Result<GeneratorId> {
    let id = track(ctx, track_name)?;
    ctx.app_state
        .tracks
        .get(id)
        .and_then(|track| track.generator.as_ref())
        .map(|generator| generator.id)
        .with_context(|| format!("{track_name} has no instrument"))
}

/// The Wavi of a track.
pub fn wavi(ctx: &DawContext, track_name: &str) -> anyhow::Result<GeneratorId> {
    let id = generator(ctx, track_name)?;
    let instance = plugin_instance(ctx, PluginTarget::Generator(id))?;
    ensure!(
        instance.registry_id == hash_str(WAVI_ID),
        "{track_name} plays {}, not Wavi",
        instance.name
    );
    Ok(id)
}

pub fn plugin_instance(ctx: &DawContext, target: PluginTarget) -> anyhow::Result<&PluginInstance> {
    let app = &ctx.app_state;
    let (channel, effect) = match target {
        PluginTarget::Generator(id) => {
            let generator = app.generator_pool.get(id).context("The plugin is gone")?;
            let GeneratorInstanceType::Plugin(instance) = &generator.instance_type;
            return Ok(instance);
        }
        PluginTarget::TrackEffect(track, effect) => (MixerChannelTarget::Track(track), effect),
        PluginTarget::BusEffect(bus, effect) => (MixerChannelTarget::Bus(bus), effect),
        PluginTarget::MasterEffect(effect) => (MixerChannelTarget::Master, effect),
    };
    mixer_channel(ctx, channel)?
        .effects
        .iter()
        .find(|item| item.id == effect)
        .map(|item| &item.instance)
        .context("The effect is gone")
}

// =====================================
// Parameters
// =====================================

/// Parameters of a plugin, with the values the user gave them.
pub fn parameters(
    ctx: &DawContext,
    target: PluginTarget,
) -> anyhow::Result<Vec<(ParameterSpec, f32)>> {
    let instance = plugin_instance(ctx, target)?;
    let (factory, _) = ctx
        .plugin_registry
        .create_plugin_by_id(instance.registry_id)
        .with_context(|| format!("{} is not a built-in plugin", instance.name))?;
    let specs = ctx
        .plugin_registry
        .get_plugin_parameter_specs_by_id(instance.registry_id)
        .unwrap_or_default();
    let saved = restore_builtin_plugin(factory, instance);
    Ok(specs
        .into_iter()
        .map(|spec| {
            let value = ctx
                .plugin_controls
                .value(target, spec.id)
                .unwrap_or_else(|| saved.get_parameter(spec.id));
            (spec, value)
        })
        .collect())
}

/// The parameter with this path, such as `filter0/cutoff`, this group and name, such as
/// `Filter 1/Cutoff`, or this name, if only one has it.
pub fn parameter<'a, T>(
    parameters: &'a [(ParameterSpec, T)],
    name: &str,
) -> anyhow::Result<&'a ParameterSpec> {
    let full_name = |spec: &ParameterSpec| format!("{}/{}", spec.group, spec.name);
    let specs = || parameters.iter().map(|(spec, _)| spec);
    if let Some(exact) = specs().find(|spec| {
        spec.path.eq_ignore_ascii_case(name) || full_name(spec).eq_ignore_ascii_case(name)
    }) {
        return Ok(exact);
    }

    let named: Vec<_> = specs()
        .filter(|spec| spec.name.eq_ignore_ascii_case(name))
        .collect();
    if let [only] = named.as_slice() {
        return Ok(only);
    }
    let wanted = simplified(name);
    let similar: Vec<_> = specs()
        .filter(|spec| {
            simplified(&spec.path).contains(&wanted)
                || simplified(&full_name(spec)).contains(&wanted)
        })
        .take(12)
        .map(|spec| spec.path.as_str())
        .collect();
    if similar.is_empty() {
        bail!("There is no parameter {name}. parameters_get lists them");
    }
    bail!(
        "{name} is not one parameter. Similar: {}",
        similar.join(", ")
    )
}

/// A parameter value: a number in the units of the parameter, `true` or `false` for a switch,
/// or the name of a choice.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Value {
    Switch(bool),
    Number(f64),
    Choice(String),
}

impl Value {
    /// The number `spec` stores for this value.
    pub fn for_parameter(&self, spec: &ParameterSpec) -> anyhow::Result<f64> {
        let value = match self {
            Self::Switch(on) => f64::from(u8::from(*on)),
            Self::Number(value) => *value,
            Self::Choice(name) => {
                let wanted = simplified(name);
                let index = spec
                    .choices
                    .iter()
                    .position(|choice| simplified(choice) == wanted)
                    .with_context(|| {
                        format!(
                            "{} has no choice {name}. Choices: {}",
                            spec.path,
                            spec.choices.join(", ")
                        )
                    })?;
                f64::from(u32::try_from(index)?)
            }
        };
        // Limits are stored as 32-bit numbers, so 0.7 may be a little more than its own limit.
        let slack = (spec.max - spec.min).abs() * 1e-6;
        ensure!(
            value >= spec.min - slack && value <= spec.max + slack,
            "{} goes from {} to {}, so it cannot be {value}",
            spec.path,
            spec.min,
            spec.max
        );
        Ok(value.clamp(spec.min, spec.max))
    }
}

/// Name of a choice, or `None` for a parameter that is a plain number or switch.
pub fn choice_of(spec: &ParameterSpec, value: f32) -> Option<&str> {
    if !matches!(spec.value_type, ParameterValueType::Choice) {
        return None;
    }
    spec.choices
        .iter()
        .zip(0_u16..)
        .find(|(_, index)| (f32::from(*index) - value).abs() < 0.5)
        .map(|(name, _)| name.as_str())
}

// =====================================
// Patterns and audio sources
// =====================================

pub fn pattern(ctx: &DawContext, name: &str) -> anyhow::Result<PatternId> {
    let patterns = ctx.app_state.pattern_pool.iter();
    named(
        "pattern",
        name,
        patterns.map(|(id, pattern)| (id, id.to_u64(), pattern.name.clone())),
    )
}

pub fn source(ctx: &DawContext, name: &str) -> anyhow::Result<AudioSourceId> {
    let sources = ctx.app_state.asset_library.source_map.iter();
    named(
        "audio source",
        name,
        sources.map(|(id, source)| (id, id.to_u64(), source.name.clone())),
    )
}
