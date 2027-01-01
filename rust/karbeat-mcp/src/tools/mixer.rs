//! Tracks, buses, channel strips, routing, and effects.

use anyhow::{Context, bail, ensure};
use karbeat_audio::{commands::MixerChannelTarget, context::DawContext, event::PluginTarget};
use karbeat_core::core::project::{
    EffectId, MixerChannelParams, RoutingConnection, RoutingNode, RoutingTap,
};
use karbeat_core_api::{mixer_api, track_api};
use karbeat_utils::{
    audio::{Db, Linear},
    types::NormalizedF32,
};
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

use crate::{
    lookup::{self, PluginKind},
    session::Session,
    tools::plugins,
};

/// Lowest and highest level of a fader, in decibels.
const FADER: (f32, f32) = (-60.0, 6.0);

fn ensure_within(what: &str, value: f32, (from, to): (f32, f32)) -> anyhow::Result<()> {
    ensure!(
        (from..=to).contains(&value),
        "{what} goes from {from} to {to}, so it cannot be {value}"
    );
    Ok(())
}

// =====================================
// Tracks and buses
// =====================================

/// Look and levels of a channel. Settings left out stay as they are.
#[derive(Debug, Default, Deserialize, JsonSchema)]
pub struct ChannelSettings {
    /// New name.
    pub name: Option<String>,
    /// Color as #RRGGBB.
    pub color: Option<String>,
    /// Fader level, from -60 to 6 dB.
    pub volume_db: Option<f32>,
    /// From -1 (left) to 1 (right).
    pub pan: Option<f32>,
    pub mute: Option<bool>,
    pub solo: Option<bool>,
    pub invert_phase: Option<bool>,
    /// Where the channel plays into: `master` or a bus.
    pub output: Option<String>,
}

fn apply(
    ctx: &mut DawContext,
    target: MixerChannelTarget,
    settings: &ChannelSettings,
) -> anyhow::Result<()> {
    if let Some(level) = settings.volume_db {
        ensure_within("The fader", level, FADER)?;
    }
    if let Some(pan) = settings.pan {
        ensure_within("The pan", pan, (-1.0, 1.0))?;
    }

    match target {
        MixerChannelTarget::Track(id) => {
            if let Some(name) = &settings.name {
                track_api::change_track_name(ctx, id, name)?;
            }
            if let Some(color) = &settings.color {
                track_api::change_track_color(ctx, id, color)?;
            }
        }
        MixerChannelTarget::Bus(id) => {
            if let Some(name) = &settings.name {
                mixer_api::rename_bus(ctx, id, name)?;
            }
            if let Some(color) = &settings.color {
                mixer_api::change_bus_color(ctx, id, color)?;
            }
        }
        MixerChannelTarget::Master => ensure!(
            settings.name.is_none() && settings.color.is_none() && settings.output.is_none(),
            "The master keeps its name, color, and output"
        ),
    }

    let params = [
        settings
            .volume_db
            .map(|level| MixerChannelParams::Volume(Db::new(level))),
        settings.pan.map(MixerChannelParams::Pan),
        settings.mute.map(MixerChannelParams::Mute),
        settings.solo.map(MixerChannelParams::Solo),
        settings.invert_phase.map(MixerChannelParams::InvertedPhase),
    ];
    for param in params.into_iter().flatten() {
        mixer_api::set_mixer_channel_param(ctx, target, param);
    }

    if let Some(output) = &settings.output {
        let output = lookup::channel(ctx, output)?;
        mixer_api::update_routing(
            ctx,
            RoutingConnection::new(lookup::routing_node(target), lookup::routing_node(output)),
        )?;
    }
    Ok(())
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddTrack {
    /// Name of the track. Names have to differ, since tools find tracks by name.
    pub name: String,
    /// Instrument that plays the notes, such as `Wavi`. Without it the track holds audio clips.
    pub instrument: Option<String>,
    #[serde(default)]
    pub channel: ChannelSettings,
    /// Values for parameters of the instrument, by path or name.
    #[serde(default)]
    pub parameters: BTreeMap<String, lookup::Value>,
}

pub fn add_track(session: &mut Session, request: &AddTrack) -> anyhow::Result<Value> {
    ensure!(
        lookup::track(&session.ctx, &request.name).is_err(),
        "There is a track {} already",
        request.name
    );
    ensure!(
        request.channel.name.is_none(),
        "The name goes beside the channel, not in it"
    );
    let instrument = request
        .instrument
        .as_ref()
        .map(|name| lookup::registry_id(&session.ctx, PluginKind::Instrument, name))
        .transpose()?;
    ensure!(
        instrument.is_some() || request.parameters.is_empty(),
        "An audio track has no instrument to set parameters of"
    );

    session.make_room(request.parameters.len().saturating_add(64))?;
    let id = session.ctx.edit_together("Add Track", |ctx| {
        let track = match instrument {
            Some(id) => track_api::add_midi_track_with_generator_id(ctx, id)?,
            None => track_api::add_new_audio_track(ctx),
        };
        track_api::change_track_name(ctx, track.id, &request.name)?;
        apply(ctx, MixerChannelTarget::Track(track.id), &request.channel)?;
        if let Some(generator) = &track.generator {
            plugins::set(
                ctx,
                PluginTarget::Generator(generator.id),
                &request.parameters,
            )?;
        }
        Ok(track.id)
    })?;
    Ok(json!({ "track": request.name, "id": id.to_u64() }))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddBus {
    pub name: String,
    #[serde(default)]
    pub channel: ChannelSettings,
}

pub fn add_bus(session: &mut Session, request: &AddBus) -> anyhow::Result<Value> {
    ensure!(
        lookup::bus(&session.ctx, &request.name).is_err(),
        "There is a bus {} already",
        request.name
    );
    session.make_room(64)?;
    let id = session.ctx.edit_together("Add Bus", |ctx| {
        let id = mixer_api::create_bus(ctx, request.name.clone());
        let target = MixerChannelTarget::Bus(id);
        // A bus plays into the master until told otherwise.
        let is_routed = ctx
            .app_state
            .mixer
            .routing
            .iter()
            .any(|route| route.source == RoutingNode::Bus(id) && !route.is_send);
        if !is_routed {
            let route = RoutingConnection::new(RoutingNode::Bus(id), RoutingNode::Master);
            mixer_api::update_routing(ctx, route)?;
        }
        apply(ctx, target, &request.channel)?;
        Ok(id)
    })?;
    Ok(json!({ "bus": request.name, "id": id.to_u64() }))
}

/// A mixer channel by name.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ChannelName {
    /// Name of a track or bus. `track:Name` and `bus:Name` tell them apart.
    pub channel: String,
}

pub fn remove_channel(session: &mut Session, request: &ChannelName) -> anyhow::Result<Value> {
    session.make_room(1_024)?;
    session.clear_feedback();
    match lookup::channel(&session.ctx, &request.channel)? {
        MixerChannelTarget::Track(id) => {
            track_api::delete_track(&mut session.ctx, id)?;
        }
        MixerChannelTarget::Bus(id) => mixer_api::delete_bus(&mut session.ctx, id)?,
        MixerChannelTarget::Master => bail!("The master cannot be removed"),
    }
    Ok(json!({ "removed": request.channel }))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetChannel {
    /// `master`, or the name of a track or bus.
    pub channel: String,
    pub settings: ChannelSettings,
}

pub fn set_channel(session: &mut Session, request: &SetChannel) -> anyhow::Result<Value> {
    session.make_room(64)?;
    let target = lookup::channel(&session.ctx, &request.channel)?;
    session.ctx.edit_together("Change Channel", |ctx| {
        apply(ctx, target, &request.settings)
    })?;
    Ok(json!({ "changed": lookup::channel_name(&session.ctx, target) }))
}

// =====================================
// Sends and sidechains
// =====================================

/// Level of a send or sidechain, at most 0 dB.
fn send_level(level_db: Option<f32>) -> anyhow::Result<Linear<f32>> {
    let level = level_db.unwrap_or(0.0);
    ensure_within("The send level", level, (FADER.0, 0.0))?;
    Ok(Db::new(level).to_linear())
}

fn tap(pre_fader: bool) -> RoutingTap {
    if pre_fader {
        RoutingTap::PreFader
    } else {
        RoutingTap::PostFader
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetSend {
    /// Track or bus the sound comes from.
    pub from: String,
    /// Bus that gets a copy of it.
    pub to: String,
    /// From -60 to 0 dB, 0 if left out.
    pub level_db: Option<f32>,
    /// Takes the sound before the fader.
    #[serde(default)]
    pub pre_fader: bool,
    /// Removes the send.
    #[serde(default)]
    pub remove: bool,
}

pub fn set_send(session: &mut Session, request: &SetSend) -> anyhow::Result<Value> {
    session.make_room(16)?;
    let ctx = &mut session.ctx;
    let from = lookup::routing_node(lookup::channel(ctx, &request.from)?);
    let to = lookup::routing_node(lookup::channel(ctx, &request.to)?);
    if request.remove {
        mixer_api::remove_routing(ctx, from, to, true)?;
    } else {
        let mut connection = RoutingConnection::new_send(from, to, send_level(request.level_db)?);
        connection.tap = tap(request.pre_fader);
        mixer_api::update_routing(ctx, connection)?;
    }
    Ok(json!({ "from": request.from, "to": request.to, "removed": request.remove }))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetSidechain {
    /// Plugin that listens, as `channel/effect`.
    pub plugin: String,
    /// Track or bus it listens to.
    pub from: String,
    /// From -60 to 0 dB, 0 if left out.
    pub level_db: Option<f32>,
    /// Takes the sound before the fader.
    #[serde(default)]
    pub pre_fader: bool,
    /// Stops listening.
    #[serde(default)]
    pub remove: bool,
}

pub fn set_sidechain(session: &mut Session, request: &SetSidechain) -> anyhow::Result<Value> {
    session.make_room(16)?;
    let ctx = &mut session.ctx;
    let plugin = lookup::plugin(ctx, &request.plugin)?;
    let from = lookup::routing_node(lookup::channel(ctx, &request.from)?);
    let level = if request.remove {
        None
    } else {
        Some(send_level(request.level_db)?)
    };
    mixer_api::set_sidechain_source(ctx, plugin, from, level, tap(request.pre_fader))?;
    Ok(json!({ "plugin": request.plugin, "from": request.from, "removed": request.remove }))
}

// =====================================
// Effects
// =====================================

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddEffect {
    /// `master`, or the name of a track or bus.
    pub channel: String,
    /// Name of the effect, such as `Delay`. plugin_list has them all.
    pub effect: String,
    /// Place in the chain, counted from 1. Last if left out.
    pub position: Option<usize>,
    /// Dry and wet mix of the whole effect, from 0 to 1.
    pub mix: Option<f32>,
    /// Values for its parameters, by path or name.
    #[serde(default)]
    pub parameters: BTreeMap<String, lookup::Value>,
    /// Track or bus its sidechain listens to.
    pub sidechain: Option<String>,
}

fn set_mix(
    ctx: &mut DawContext,
    channel: MixerChannelTarget,
    effect: EffectId,
    mix: f32,
) -> anyhow::Result<()> {
    ensure_within("The mix", mix, (0.0, 1.0))?;
    mixer_api::set_effect_mix(ctx, channel, effect, NormalizedF32::new(mix))
}

fn move_to(
    ctx: &mut DawContext,
    channel: MixerChannelTarget,
    effect: EffectId,
    position: usize,
) -> anyhow::Result<()> {
    let index = position
        .checked_sub(1)
        .context("Places in the chain are counted from 1")?;
    mixer_api::move_effect_order(ctx, channel, effect, index)
}

pub fn add_effect(session: &mut Session, request: &AddEffect) -> anyhow::Result<Value> {
    let channel = lookup::channel(&session.ctx, &request.channel)?;
    let registry_id = lookup::registry_id(&session.ctx, PluginKind::Effect, &request.effect)?;
    session.make_room(request.parameters.len().saturating_add(64))?;

    let effect = session.ctx.edit_together("Add Effect", |ctx| {
        match channel {
            MixerChannelTarget::Track(id) => {
                mixer_api::add_effect_to_mixer_channel_by_id(ctx, id, registry_id)?;
            }
            MixerChannelTarget::Bus(id) => mixer_api::add_effect_to_bus(ctx, id, registry_id)?,
            MixerChannelTarget::Master => mixer_api::add_effect_to_master_bus(ctx, registry_id)?,
        }
        let effect = lookup::mixer_channel(ctx, channel)?
            .effects
            .iter()
            .last()
            .map(|effect| effect.id)
            .context("The effect was not added")?;
        let target = match channel {
            MixerChannelTarget::Track(id) => PluginTarget::TrackEffect(id, effect),
            MixerChannelTarget::Bus(id) => PluginTarget::BusEffect(id, effect),
            MixerChannelTarget::Master => PluginTarget::MasterEffect(effect),
        };

        plugins::set(ctx, target, &request.parameters)?;
        if let Some(mix) = request.mix {
            set_mix(ctx, channel, effect, mix)?;
        }
        if let Some(from) = &request.sidechain {
            let from = lookup::routing_node(lookup::channel(ctx, from)?);
            let level = Some(Linear::UNITY);
            mixer_api::set_sidechain_source(ctx, target, from, level, RoutingTap::PostFader)?;
        }
        if let Some(position) = request.position {
            move_to(ctx, channel, effect, position)?;
        }
        Ok(effect)
    })?;

    let place = lookup::mixer_channel(&session.ctx, channel)?
        .effects
        .position(effect)
        .and_then(|index| index.checked_add(1))
        .context("The effect is gone")?;
    Ok(json!({ "plugin": format!("{}/{place}", request.channel) }))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ChangeEffect {
    /// The effect, as `channel/effect`.
    pub plugin: String,
    /// New place in the chain, counted from 1.
    pub position: Option<usize>,
    pub bypass: Option<bool>,
    /// Dry and wet mix of the whole effect, from 0 to 1.
    pub mix: Option<f32>,
    /// Takes the effect off the channel.
    #[serde(default)]
    pub remove: bool,
}

pub fn change_effect(session: &mut Session, request: &ChangeEffect) -> anyhow::Result<Value> {
    session.make_room(1_024)?;
    session.clear_feedback();
    let (channel, effect) = match lookup::plugin(&session.ctx, &request.plugin)? {
        PluginTarget::TrackEffect(id, effect) => (MixerChannelTarget::Track(id), effect),
        PluginTarget::BusEffect(id, effect) => (MixerChannelTarget::Bus(id), effect),
        PluginTarget::MasterEffect(effect) => (MixerChannelTarget::Master, effect),
        PluginTarget::Generator(_) => bail!("Write the effect as channel/effect"),
    };
    session.ctx.edit_together("Change Effect", |ctx| {
        if request.remove {
            mixer_api::remove_effect_from_target_mixer_channel(ctx, channel, effect)?;
            return Ok(());
        }
        if let Some(bypass) = request.bypass {
            mixer_api::set_effect_bypass(ctx, channel, effect, bypass)?;
        }
        if let Some(mix) = request.mix {
            set_mix(ctx, channel, effect, mix)?;
        }
        if let Some(position) = request.position {
            move_to(ctx, channel, effect, position)?;
        }
        Ok(())
    })?;
    Ok(json!({ "changed": request.plugin, "removed": request.remove }))
}
