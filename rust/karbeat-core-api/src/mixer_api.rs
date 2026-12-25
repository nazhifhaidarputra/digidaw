use super::{
    external_plugin_api::{
        CompletedPluginInstall, PendingPluginInstall, add_effect, begin_add_template_effect,
        bus_targets, commit_install, delete_bus as external_plugin_api_delete_bus, descriptor,
        execute_install, remove_effect,
    },
    project_api::{begin_save_channel_template, capture_live_state, execute_save_channel_template},
};
use anyhow::Context;
use karbeat_audio::{
    commands::{AudioCommand, EffectTarget, MixerChannelTarget, retiring},
    context::DawContext,
    engine::MixerTelemetrySnapshot,
    event::PluginTarget,
    message::{MasterScopeView, TelemetryHub},
};
use karbeat_core::{
    core::{
        file_manager::channel_template::load_channel_template as load_channel_template_file,
        history::{
            EngineSync, HistoryAction, PluginSync,
            actions::{
                AutomationRecorder, Batch, BusRecolored, BusRenamed, EffectBypassed, EffectMoved,
                EffectToggled, RoutingRecorder, StructureRecorder,
            },
        },
        project::{
            AutomationTarget, EffectAutomationTarget, MasterAutomationTarget,
            MixerChannelParamTarget, RemovedModulations, SidechainRoute, TrackAutomationTarget,
            TrackId,
            mixer::{
                BusMixerChannel, EffectInstance, MixerChannel, MixerChannelParams, MixerState,
                RoutingConnection, RoutingNode, RoutingTap,
            },
            plugin::PluginInstance,
        },
    },
    shared::id::*,
};
pub use karbeat_dsp::loudness::LoudnessReading;
use karbeat_plugin_types::ParameterSpec;
use karbeat_utils::{color::Color, types::NormalizedF32};
use std::{mem::take, path::Path};

#[derive(Clone, Debug)]
/// A track or bus that can feed a plugin's sidechain input.
pub struct SidechainSource {
    /// Routing node that will become the send's source.
    pub source: RoutingNode,
    /// User-facing track or bus name.
    pub name: String,
    /// Existing send gain, or `None` when this source is available but not connected.
    pub send_level: Option<f32>,
    /// Tap of the existing send, or the post-fader default when not connected.
    pub tap: RoutingTap,
}

/// **GETTER: Fetch the mixer state from application state and map it to T value**
pub fn get_mixer_state<T, F>(ctx: &DawContext, mapper: F) -> T
where
    F: FnOnce(&MixerState) -> T,
{
    mapper(&ctx.app_state.mixer)
}

/// **GETTER: Get Specific Mixer Channel and map it to T value
pub fn get_mixer_channel<T, F>(ctx: &DawContext, track_id: TrackId, mapper: F) -> anyhow::Result<T>
where
    F: Fn(&MixerChannel) -> T,
{
    let mixer_state = &ctx.app_state.mixer;
    let channel = mixer_state.channels.get(track_id);
    channel
        .ok_or_else(|| anyhow::anyhow!("Channel not found"))
        .map(|c| mapper(&c.channel))
}

/// Get track channel's parameter specs
pub fn get_track_mixer_channel_specs<C, U, M>(
    ctx: &DawContext,
    track_id: &TrackId,
    mapper: M,
) -> Option<C>
where
    M: Fn(&ParameterSpec) -> U,
    C: FromIterator<U>,
{
    let mix_channel = &ctx.app_state.mixer.channels.get(*track_id)?;
    Some(
        mix_channel
            .channel
            .get_channel_specs()
            .iter()
            .map(mapper)
            .collect(),
    )
}

/// Get bus channel's parameter specs
pub fn get_bus_mixer_channel_specs<C, U, M>(
    ctx: &DawContext,
    bus_id: &BusId,
    mapper: M,
) -> Option<C>
where
    M: Fn(&ParameterSpec) -> U,
    C: FromIterator<U>,
{
    let bus_channel = &ctx.app_state.mixer.buses.get(*bus_id)?;
    Some(
        bus_channel
            .channel
            .get_channel_specs()
            .iter()
            .map(mapper)
            .collect(),
    )
}

/// get master channel's parameter specs
pub fn get_master_channel_specs<C, U, M>(ctx: &DawContext, mapper: M) -> C
where
    M: Fn(&ParameterSpec) -> U,
    C: FromIterator<U>,
{
    ctx.app_state
        .mixer
        .master_bus
        .get_channel_specs()
        .iter()
        .map(mapper)
        .collect()
}

/// Maps a track mixer channel and separately maps its ordered effect instances.
///
/// Returns an error when the track has no mixer channel.
pub fn get_mixer_channel_populated<C, MC, EI, MixChanF, EffInstF>(
    ctx: &DawContext,
    track_id: TrackId,
    mixer_mapper: MixChanF,
    instance_mapper: EffInstF,
) -> anyhow::Result<(MC, C)>
where
    MixChanF: FnOnce(&MixerChannel) -> MC,
    EffInstF: Fn(&EffectInstance) -> EI,
    C: FromIterator<EI>,
{
    let channel = &ctx
        .app_state
        .mixer
        .channels
        .get(track_id)
        .ok_or_else(|| anyhow::anyhow!("Channel not found"))?;

    let mapped_channel = mixer_mapper(&channel.channel);

    let mapped_effects: C = channel
        .channel
        .effects
        .iter()
        .map(|e| instance_mapper(e))
        .collect();

    Ok((mapped_channel, mapped_effects))
}

/// Borrows the master mixer channel from project state.
pub fn get_master_bus(ctx: &DawContext) -> &MixerChannel {
    &ctx.app_state.mixer.master_bus
}

/// Maps and collects the master bus's ordered effects.
pub fn get_master_bus_populated<C, T, F>(ctx: &DawContext, mapper: F) -> C
where
    F: Fn(&EffectInstance) -> T,
    C: FromIterator<T>,
{
    ctx.app_state
        .mixer
        .master_bus
        .effects
        .iter()
        .map(|e| mapper(e))
        .collect::<C>()
}

/// **GETTER: Fetch all buses**
pub fn get_buses<C, T, F>(ctx: &DawContext, mut mapper: F) -> C
where
    F: FnMut(&BusId, &BusMixerChannel) -> T,
    C: FromIterator<T>,
{
    ctx.app_state
        .mixer
        .buses
        .iter()
        .map(|(id, bus)| mapper(&id, bus))
        .collect()
}

/// **GETTER: Fetch the routing matrix**
pub fn get_routing_matrix<C, T, F>(ctx: &DawContext, mut mapper: F) -> C
where
    F: FnMut(&RoutingConnection) -> T,
    C: FromIterator<T>,
{
    ctx.app_state
        .mixer
        .routing
        .iter()
        .map(|conn| mapper(conn))
        .collect()
}

/// **GETTER: Fetch the routing destinations for a specific source channel**
pub fn get_destinations_of_mixer_channel<C, T, F>(
    ctx: &DawContext,
    source: &RoutingNode,
    mut mapper: F,
) -> C
where
    F: FnMut(&RoutingConnection) -> T,
    C: FromIterator<T>,
{
    ctx.app_state
        .mixer
        .routing
        .iter()
        .filter(|conn| conn.source == *source)
        .map(|conn| mapper(conn))
        .collect()
}

// ======================================
// Mixer Channel DSP Parameter Commands
// ======================================

/// Push a single DSP parameter change for a mixer channel into the audio thread
/// via the ring buffer. The audio thread is the sole owner of these values;
/// AppState is only updated during save_project.
pub fn set_mixer_channel_param(
    ctx: &mut DawContext,
    target: MixerChannelTarget,
    param: MixerChannelParams,
) {
    if let Some(target) = mixer_automation_target(&target, &param) {
        let _ = ctx.send_audio_command(AudioCommand::MarkParameterManual { target });
    }
    let _ = ctx.send_audio_command(AudioCommand::SetMixerChannelParameter { target, param });
    ctx.mark_project_modified();
}

/// Maps a user-editable mixer control to the automation target it drives.
fn mixer_automation_target(
    target: &MixerChannelTarget,
    param: &MixerChannelParams,
) -> Option<AutomationTarget> {
    let mix_target = match param {
        MixerChannelParams::Volume(_) => MixerChannelParamTarget::Volume,
        MixerChannelParams::Pan(_) => MixerChannelParamTarget::Pan,
        MixerChannelParams::Mute(_)
        | MixerChannelParams::Solo(_)
        | MixerChannelParams::InvertedPhase(_) => return None,
    };
    Some(channel_automation_target(target, mix_target))
}

/// The automation target of `mix_target` on the channel `target`.
fn channel_automation_target(
    target: &MixerChannelTarget,
    mix_target: MixerChannelParamTarget,
) -> AutomationTarget {
    match target {
        MixerChannelTarget::Track(track_id) => AutomationTarget::Track {
            track_id: *track_id,
            track_target: TrackAutomationTarget::MixerChannel(mix_target),
        },
        MixerChannelTarget::Bus(bus_id) => AutomationTarget::Bus {
            bus_id: *bus_id,
            mix_target,
        },
        MixerChannelTarget::Master => {
            AutomationTarget::Master(MasterAutomationTarget::MixerChannel(mix_target))
        }
    }
}

/// Ask the audio thread to emit a full MixerChannelSnapshot for the given
/// channel. Poll the result with `poll_mixer_channel_feedback`.
pub fn query_mixer_channel(ctx: &mut DawContext, target: MixerChannelTarget) {
    let _ = ctx.send_audio_command(AudioCommand::QueryMixerChannel {
        target,
        request_id: None,
    });
}

// ======================================
// Effect Chain (structural, still AppState-backed)
// ======================================

/// Appends a built-in or external effect to a track mixer channel.
///
/// Built-in effects are installed asynchronously after the project mutation. External effects use
/// the transactional hosted-plugin lifecycle and propagate installation failures.
pub fn add_effect_to_mixer_channel_by_id(
    ctx: &mut DawContext,
    track_id: TrackId,
    registry_id: u32,
) -> anyhow::Result<()> {
    if ctx.plugin_catalog.external(registry_id).is_some() {
        return add_effect(ctx, EffectTarget::Track(track_id), registry_id).map(|_| ());
    }
    let app = &mut ctx.app_state;
    app.mixer
        .add_effect_descriptor_by_id(&mut ctx.plugin_registry, &track_id, registry_id)?;
    let effect_id = app
        .mixer
        .channels
        .get(track_id)
        .and_then(|ch| ch.channel.effects.last())
        .map(|e| e.id)
        .ok_or_else(|| anyhow::anyhow!("Effect not found after insertion"))?;

    if let Some(plugin) = ctx.get_plugin_factory(registry_id) {
        let (plugin, telemetry) = ctx.prepare_plugin_install(plugin);
        let _ = ctx.send_audio_command(AudioCommand::InstallEffect {
            target: EffectTarget::Track(track_id),
            effect_id,
            registry_id,
            plugin,
            telemetry: Some(telemetry),
        });
    } else {
        tracing::warn!(
            "[mixer_api] Could not instantiate effect plugin {:?} for audio thread",
            registry_id
        );
    }
    record_effect_added(ctx, EffectTarget::Track(track_id), effect_id);
    Ok(())
}

/// Removes an effect from a track together with its automation. See
/// [`remove_effect_from_target_mixer_channel`].
pub fn remove_effect_from_mixer_channel(
    ctx: &mut DawContext,
    track_id: TrackId,
    effect_instance_id: EffectId,
) -> anyhow::Result<RemovedModulations> {
    remove_effect_from_target_mixer_channel(
        ctx,
        MixerChannelTarget::Track(track_id),
        effect_instance_id,
    )
}

/// Appends an effect to the master bus and installs its processor on the audio thread.
pub fn add_effect_to_master_bus(ctx: &mut DawContext, registry_id: u32) -> anyhow::Result<()> {
    if ctx.plugin_catalog.external(registry_id).is_some() {
        return add_effect(ctx, EffectTarget::Master, registry_id).map(|_| ());
    }
    let app = &mut ctx.app_state;
    app.mixer
        .add_effect_to_master_bus(&mut ctx.plugin_registry, registry_id)?;
    let effect_id = app
        .mixer
        .master_bus
        .effects
        .last()
        .map(|e| e.id)
        .ok_or_else(|| anyhow::anyhow!("Effect not found after insertion"))?;

    if let Some(plugin) = ctx.get_plugin_factory(registry_id) {
        let (plugin, telemetry) = ctx.prepare_plugin_install(plugin);
        let _ = ctx.send_audio_command(AudioCommand::InstallEffect {
            target: EffectTarget::Master,
            effect_id,
            registry_id,
            plugin,
            telemetry: Some(telemetry),
        });
    } else {
        tracing::warn!(
            "[mixer_api] Could not instantiate master effect plugin {:?}",
            registry_id
        );
    }
    record_effect_added(ctx, EffectTarget::Master, effect_id);
    Ok(())
}

/// Moves an effect within a channel's ordered chain and publishes the new order to the audio thread.
pub fn move_effect_order(
    ctx: &mut DawContext,
    mixer_channel_target: MixerChannelTarget,
    effect_id: EffectId,
    new_position: usize,
) -> anyhow::Result<()> {
    let effect_target = effect_target_from_mixer_target(&mixer_channel_target);
    let previous_position = ctx
        .app_state
        .get_mixer_channel_from_target(mixer_channel_target.clone())
        .and_then(|channel| channel.effects.position(effect_id));
    ctx.app_state
        .get_mixer_channel_from_target_mut(mixer_channel_target)
        .with_context(|| "Cannot find the target mixer channel")?
        .move_and_shift_effect_chain(effect_id, new_position)?;
    let _ = ctx.send_audio_command(AudioCommand::MoveEffect {
        target: effect_target,
        effect_id,
        new_position,
    });
    if let Some(previous) = previous_position {
        ctx.push_history(EffectMoved::new(effect_target, effect_id, previous));
    }
    Ok(())
}

/// Enables or bypasses an effect slot, persisting the flag and publishing it to the audio thread.
pub fn set_effect_bypass(
    ctx: &mut DawContext,
    mixer_channel_target: MixerChannelTarget,
    effect_id: EffectId,
    bypass: bool,
) -> anyhow::Result<()> {
    let effect_target = effect_target_from_mixer_target(&mixer_channel_target);
    let exists = ctx
        .app_state
        .get_mixer_channel_from_target_mut(mixer_channel_target.clone())
        .with_context(|| "Cannot find the target mixer channel")?
        .effects
        .get(effect_id)
        .is_some();
    anyhow::ensure!(exists, "Effect {effect_id:?} not found");
    let previous_bypass = ctx
        .app_state
        .get_mixer_channel_from_target(mixer_channel_target.clone())
        .and_then(|channel| channel.effects.get(effect_id))
        .map(|effect| effect.instance.bypass);

    // Publish first so a rejected command leaves project state unchanged.
    ctx.send_audio_command(AudioCommand::SetEffectBypass {
        target: effect_target,
        effect_id,
        bypass,
    })?;
    if let Some(effect) = ctx
        .app_state
        .get_mixer_channel_from_target_mut(mixer_channel_target)
        .and_then(|channel| channel.effects.get_mut(effect_id))
    {
        effect.instance.bypass = bypass;
    }
    if let Some(previous) = previous_bypass {
        ctx.push_history(EffectBypassed::new(effect_target, effect_id, previous));
    }
    Ok(())
}

/// Sets the host dry/wet mix of an effect slot, persisting it and publishing it to the audio
/// thread. Works for every effect, including plugins without a mix control of their own.
///
/// Like the channel faders, a mix change is not an undo step: a knob drag sends many. The edit
/// takes over from the slot's mix automation until the transport moves.
pub fn set_effect_mix(
    ctx: &mut DawContext,
    mixer_channel_target: MixerChannelTarget,
    effect_id: EffectId,
    mix: NormalizedF32,
) -> anyhow::Result<()> {
    let effect_target = effect_target_from_mixer_target(&mixer_channel_target);
    let exists = ctx
        .app_state
        .get_mixer_channel_from_target(mixer_channel_target.clone())
        .and_then(|channel| channel.effects.get(effect_id))
        .is_some();
    anyhow::ensure!(exists, "Effect {effect_id:?} not found");

    let mix_param = MixerChannelParamTarget::Plugin {
        effect_id,
        target: EffectAutomationTarget::Mix,
    };
    let _ = ctx.send_audio_command(AudioCommand::MarkParameterManual {
        target: channel_automation_target(&mixer_channel_target, mix_param),
    });
    // Publish first so a rejected command leaves project state unchanged.
    ctx.send_audio_command(AudioCommand::SetEffectMix {
        target: effect_target,
        effect_id,
        mix,
    })?;
    if let Some(effect) = ctx
        .app_state
        .get_mixer_channel_from_target_mut(mixer_channel_target)
        .and_then(|channel| channel.effects.get_mut(effect_id))
    {
        effect.instance.mix.set_base(mix.get());
    }
    ctx.mark_project_modified();
    Ok(())
}

/// Removes an effect and every automation lane that drives it as one transaction.
///
/// The mixer change is staged on a copy first, then a single `RemoveEffect` command removes the
/// processor and its modulations on the audio thread in the same block. Project state is only
/// committed once that command is accepted, so a failure at any step leaves both sides intact.
/// Returns the removed automation so the UI can prune the same entries.
pub fn remove_effect_from_target_mixer_channel(
    ctx: &mut DawContext,
    mixer_channel_target: MixerChannelTarget,
    effect_instance_id: EffectId,
) -> anyhow::Result<RemovedModulations> {
    let plugin_target = match &mixer_channel_target {
        MixerChannelTarget::Track(id) => PluginTarget::TrackEffect(*id, effect_instance_id),
        MixerChannelTarget::Bus(id) => PluginTarget::BusEffect(*id, effect_instance_id),
        MixerChannelTarget::Master => PluginTarget::MasterEffect(effect_instance_id),
    };
    let effect_target = effect_target_from_mixer_target(&mixer_channel_target);
    if descriptor(ctx, plugin_target).is_some() {
        return remove_effect(ctx, effect_target, effect_instance_id);
    }

    if let Err(error) = capture_live_state(ctx, &[plugin_target], &[]) {
        tracing::warn!("Removing effect without its live state: {error:#}");
    }
    let automation_before = AutomationRecorder::begin(&ctx.app_state);
    let (index, removed_effect) = ctx
        .app_state
        .get_mixer_channel_from_target(mixer_channel_target.clone())
        .and_then(|channel| {
            Some((
                channel.effects.position(effect_instance_id)?,
                channel.effects.get(effect_instance_id)?.clone(),
            ))
        })
        .ok_or_else(|| anyhow::anyhow!("Effect {effect_instance_id:?} not found"))?;
    let mut staged_mixer = ctx.app_state.mixer.clone();
    match mixer_channel_target {
        MixerChannelTarget::Track(track_id) => {
            staged_mixer.remove_effect_by_id(&track_id, effect_instance_id)?;
        }
        MixerChannelTarget::Bus(bus_id) => {
            staged_mixer.remove_effect_from_bus(bus_id, effect_instance_id)?;
        }
        MixerChannelTarget::Master => {
            staged_mixer.remove_effect_from_master_bus(effect_instance_id)?;
        }
    }

    publish_to_engine(
        ctx,
        AudioCommand::RemoveEffect {
            target: effect_target,
            effect_id: effect_instance_id,
        },
    )?;

    ctx.app_state.mixer = staged_mixer;
    let removed = ctx.app_state.remove_modulations_for_plugin(plugin_target);
    let automation = automation_before.finish(&ctx.app_state, "Remove Effect");
    ctx.push_history(EffectToggled::removed(
        effect_target,
        effect_instance_id,
        index,
        removed_effect,
        automation,
    ));
    Ok(removed)
}

/// Sends `command` when an audio engine is running. Without one, project state is the only copy
/// and there is nothing to keep in sync.
fn publish_to_engine(ctx: &mut DawContext, command: AudioCommand) -> anyhow::Result<()> {
    if ctx.command_sender.lock().is_none() {
        return Ok(());
    }
    ctx.send_audio_command(command)
}

fn effect_target_from_mixer_target(target: &MixerChannelTarget) -> EffectTarget {
    match target {
        MixerChannelTarget::Track(track_id) => EffectTarget::Track(*track_id),
        MixerChannelTarget::Bus(bus_id) => EffectTarget::Bus(*bus_id),
        MixerChannelTarget::Master => EffectTarget::Master,
    }
}

/// Removes an effect from the master bus together with its automation. See
/// [`remove_effect_from_target_mixer_channel`].
pub fn remove_effect_from_master_bus(
    ctx: &mut DawContext,
    effect_instance_id: EffectId,
) -> anyhow::Result<RemovedModulations> {
    remove_effect_from_target_mixer_channel(ctx, MixerChannelTarget::Master, effect_instance_id)
}

/// Creates a project bus and asynchronously mirrors it into the engine graph.
pub fn create_bus(ctx: &mut DawContext, name: String) -> BusId {
    let structure_before = StructureRecorder::begin(&ctx.app_state, &[], &[]);
    let bus_id = ctx.app_state.mixer.create_bus(name.clone());
    let _ = ctx.send_audio_command(AudioCommand::AddBus { bus_id, name });
    let action = structure_before.finish(&ctx.app_state, "Create Bus");
    ctx.push_history(action);
    bus_id
}

/// Deletes a bus, using hosted lifecycle cleanup when it contains external effects.
pub fn delete_bus(ctx: &mut DawContext, bus_id: BusId) -> anyhow::Result<()> {
    if bus_targets(ctx, bus_id)
        .iter()
        .any(|target| descriptor(ctx, *target).is_some())
    {
        return external_plugin_api_delete_bus(ctx, bus_id);
    }

    let plugins = bus_targets(ctx, bus_id);
    if let Err(error) = capture_live_state(ctx, &plugins, &[MixerChannelTarget::Bus(bus_id)]) {
        tracing::warn!("Deleting bus without its live plugin state: {error:#}");
    }
    let structure_before = StructureRecorder::begin(&ctx.app_state, &[], &[bus_id]);
    ctx.app_state.mixer.remove_bus(bus_id)?;
    let _ = ctx.send_audio_command(AudioCommand::RemoveBus { bus_id });
    // Removing the bus relinks its orphaned inputs to master.
    let routing = ctx.app_state.mixer.routing.clone().into_boxed_slice();
    let _ = ctx.send_audio_command(AudioCommand::UpdateRouting {
        routing: retiring(routing),
    });
    let action = structure_before.finish(&ctx.app_state, "Delete Bus");
    ctx.push_history(action);
    Ok(())
}

/// Appends an effect to a bus and installs the corresponding audio processor.
pub fn add_effect_to_bus(
    ctx: &mut DawContext,
    bus_id: BusId,
    registry_id: u32,
) -> anyhow::Result<()> {
    if ctx.plugin_catalog.external(registry_id).is_some() {
        return add_effect(ctx, EffectTarget::Bus(bus_id), registry_id).map(|_| ());
    }
    let app = &mut ctx.app_state;
    app.mixer
        .add_effect_to_bus(&mut ctx.plugin_registry, bus_id, registry_id)?;
    let effect_id = app
        .mixer
        .buses
        .get(bus_id)
        .and_then(|b| b.channel.effects.last())
        .map(|e| e.id)
        .ok_or_else(|| anyhow::anyhow!("Effect not found after insertion"))?;

    if let Some(plugin) = ctx.get_plugin_factory(registry_id) {
        let (plugin, telemetry) = ctx.prepare_plugin_install(plugin);
        let _ = ctx.send_audio_command(AudioCommand::InstallEffect {
            target: EffectTarget::Bus(bus_id),
            effect_id,
            registry_id,
            plugin,
            telemetry: Some(telemetry),
        });
    } else {
        tracing::warn!(
            "[mixer_api] Could not instantiate bus effect plugin {:?}",
            registry_id
        );
    }
    record_effect_added(ctx, EffectTarget::Bus(bus_id), effect_id);
    Ok(())
}

/// Renames a bus in serialized project state.
pub fn rename_bus(ctx: &mut DawContext, bus_id: BusId, new_name: &str) -> anyhow::Result<()> {
    let previous = ctx
        .app_state
        .mixer
        .buses
        .get(bus_id)
        .map(|bus| bus.name.clone())
        .ok_or_else(|| anyhow::anyhow!("Bus {:?} not found", bus_id))?;
    ctx.app_state.mixer.rename_bus(bus_id, new_name)?;
    ctx.push_history(BusRenamed::new(bus_id, previous));
    Ok(())
}

/// Changes a bus color from a `#RRGGBB` or `#RRGGBBAA` hex string.
pub fn change_bus_color(
    ctx: &mut DawContext,
    bus_id: BusId,
    new_color: &str,
) -> anyhow::Result<()> {
    let color = Color::new_from_string(new_color).ok_or_else(|| {
        anyhow::anyhow!("Invalid color format. Use hex string like #RRGGBB or #RRGGBBAA")
    })?;
    let previous = ctx
        .app_state
        .mixer
        .buses
        .get(bus_id)
        .map(|bus| bus.color.clone())
        .ok_or_else(|| anyhow::anyhow!("Bus {:?} not found", bus_id))?;
    ctx.app_state.mixer.change_bus_color(bus_id, color)?;
    ctx.push_history(BusRecolored::new(bus_id, previous));
    Ok(())
}

/// Adds a validated routing connection and publishes the complete routing matrix to the engine.
pub fn set_routing(ctx: &mut DawContext, conn: RoutingConnection) -> anyhow::Result<()> {
    let routing_before = RoutingRecorder::begin(&ctx.app_state);
    let app = &mut ctx.app_state;
    app.mixer.add_routing(conn, &app.tracks)?;
    let routing = app.mixer.routing.clone().into_boxed_slice();
    let _ = ctx.send_audio_command(AudioCommand::UpdateRouting {
        routing: retiring(routing),
    });
    let action = routing_before.finish(&ctx.app_state, "Add Route");
    ctx.push_history(action);
    Ok(())
}

/// Removes the matching normal route or send and publishes the resulting routing matrix.
pub fn remove_routing(
    ctx: &mut DawContext,
    source: RoutingNode,
    destination: RoutingNode,
    is_send: bool,
) -> anyhow::Result<()> {
    let routing_before = RoutingRecorder::begin(&ctx.app_state);
    let app = &mut ctx.app_state;
    app.mixer.remove_routing(source, destination, is_send)?;
    let routing = app.mixer.routing.clone().into_boxed_slice();
    let _ = ctx.send_audio_command(AudioCommand::UpdateRouting {
        routing: retiring(routing),
    });
    let action = routing_before.finish(&ctx.app_state, "Remove Route");
    ctx.push_history(action);
    Ok(())
}

/// Replaces a matching route's properties, or validates and inserts it when absent.
pub fn update_routing(ctx: &mut DawContext, conn: RoutingConnection) -> anyhow::Result<()> {
    let routing_before = RoutingRecorder::begin(&ctx.app_state);
    let app = &mut ctx.app_state;
    let routing = app.mixer.update_routing(conn, &app.tracks)?;
    let _ = ctx.send_audio_command(AudioCommand::UpdateRouting {
        routing: retiring(routing),
    });
    let action = routing_before.finish(&ctx.app_state, "Change Route");
    ctx.push_history(action);
    Ok(())
}

// ===========================================
// ======= Mixer shared pointer API ======
// ===========================================

/// Reads the latest lock-free mixer telemetry snapshot.
///
/// Takes the telemetry hub rather than the context, so callers read it without the core lock.
/// Pending plugin telemetry registrations are applied first. If no engine is attached, an empty
/// default snapshot is returned.
pub fn get_mixer_telemetry_sync(telemetry: &TelemetryHub) -> MixerTelemetrySnapshot {
    telemetry.mixer_snapshot()
}

/// Enables or disables mixer telemetry production on the audio thread.
pub fn set_mixer_telemetry_subs(ctx: &mut DawContext, active: bool) -> anyhow::Result<()> {
    ctx.send_audio_command(AudioCommand::SetMixerTelemetrySubscription { active })
}

/// Reads the latest master scope: its last `waveform_frames` mono frames and `bands` spectrum
/// levels. Like [`get_mixer_telemetry_sync`] it never takes the core lock. `None` until the
/// engine publishes a scope, which it does only while subscribed.
pub fn get_master_scope_sync(
    telemetry: &TelemetryHub,
    waveform_frames: usize,
    bands: usize,
) -> Option<MasterScopeView> {
    telemetry.master_scope(waveform_frames, bands)
}

/// Reads the latest loudness and peak of the master mix without the core lock. `None` until the
/// engine publishes a reading, which it does only while subscribed.
pub fn get_master_loudness_sync(telemetry: &TelemetryHub) -> Option<LoudnessReading> {
    telemetry.master_loudness()
}

/// Enables or disables metering of the master mix. Enabling starts a new measurement.
pub fn set_master_loudness_subs(ctx: &mut DawContext, active: bool) -> anyhow::Result<()> {
    ctx.send_audio_command(AudioCommand::SetLoudnessSubscription { active })
}

/// Starts the integrated loudness and highest peak of the master mix over.
pub fn reset_master_loudness(ctx: &mut DawContext) -> anyhow::Result<()> {
    ctx.send_audio_command(AudioCommand::ResetLoudness)
}

/// Enables or disables master scope production on the audio thread.
pub fn set_master_scope_subs(ctx: &mut DawContext, active: bool) -> anyhow::Result<()> {
    ctx.send_audio_command(AudioCommand::SetMasterScopeSubscription { active })
}

// =================================================
// SIDECHAIN getter and updater
// =================================================

/// Get all track channels and bus channels, and also
/// its current sidechain properties
pub fn get_sidechain_sources(
    ctx: &DawContext,
    sidechain_plugin: PluginTarget,
) -> Vec<SidechainSource> {
    let sidechain_route = SidechainRoute::from(sidechain_plugin);
    let destination = RoutingNode::PluginSidechain(sidechain_route);
    let owner = sidechain_route.owner_node(&ctx.app_state.tracks);

    let mut available_sources = Vec::new();

    let get_existing = |source: RoutingNode| {
        ctx.app_state
            .mixer
            .routing
            .iter()
            .find(|connection| connection.source == source && connection.destination == destination)
            .map(|connection| (connection.send_level, connection.tap))
    };

    let can_add_source = |source: RoutingNode| {
        let mut mixer = ctx.app_state.mixer.clone();
        mixer
            .add_routing(
                RoutingConnection::new_send(source, destination, 1.0),
                &ctx.app_state.tracks,
            )
            .is_ok()
    };

    for (track_id, track) in &ctx.app_state.tracks {
        let source = RoutingNode::Track(track_id);
        if owner == Some(source) {
            continue;
        }

        let existing = get_existing(source);
        if existing.is_some() || can_add_source(source) {
            available_sources.push(SidechainSource {
                source,
                name: track.name.clone(),
                send_level: existing.map(|(level, _)| level),
                tap: existing.map_or_else(RoutingTap::default, |(_, tap)| tap),
            });
        }
    }

    for (bus_id, bus) in &ctx.app_state.mixer.buses {
        let source = RoutingNode::Bus(bus_id);
        if owner == Some(source) {
            continue;
        }

        let existing = get_existing(source);
        if existing.is_some() || can_add_source(source) {
            available_sources.push(SidechainSource {
                source,
                name: bus.name.clone(),
                send_level: existing.map(|(level, _)| level),
                tap: existing.map_or_else(RoutingTap::default, |(_, tap)| tap),
            });
        }
    }

    available_sources.sort_by(|a, b| a.name.cmp(&b.name));
    available_sources
}

/// Add/update a sidechain send tapped at `tap` when `send_level` is `Some`, or remove it when
/// `send_level` is `None`.
pub fn set_sidechain_source(
    ctx: &mut DawContext,
    this_plugin: PluginTarget,
    from: RoutingNode,
    send_level: Option<f32>,
    tap: RoutingTap,
) -> anyhow::Result<()> {
    let routing_before = RoutingRecorder::begin(&ctx.app_state);
    let sidechain_route = SidechainRoute::from(this_plugin);
    let routing_node_dest = RoutingNode::PluginSidechain(sidechain_route);

    if sidechain_route.owner_node(&ctx.app_state.tracks) == Some(from) {
        return Err(anyhow::anyhow!(
            "A plugin cannot use its own mixer channel as a sidechain source"
        ));
    }
    if matches!(from, RoutingNode::Master | RoutingNode::PluginSidechain(_)) {
        return Err(anyhow::anyhow!("Invalid sidechain source"));
    }

    match send_level {
        Some(level) => {
            anyhow::ensure!(level.is_finite(), "Send level must be a finite number");
            let mut connection =
                RoutingConnection::new_send(from, routing_node_dest, level.clamp(0.0, 1.0));
            connection.tap = tap;
            ctx.app_state
                .mixer
                .update_routing(connection, &ctx.app_state.tracks)?;
        }
        None => {
            let exists = ctx.app_state.mixer.routing.iter().any(|connection| {
                connection.source == from
                    && connection.destination == routing_node_dest
                    && connection.is_send
            });
            if exists {
                ctx.app_state
                    .mixer
                    .remove_routing(from, routing_node_dest, true)?;
            }
        }
    }

    let routings = ctx.app_state.mixer.routing.clone().into_boxed_slice();
    let _ = ctx.send_audio_command(AudioCommand::UpdateRouting {
        routing: retiring(routings),
    });
    let action = routing_before.finish(&ctx.app_state, "Change Sidechain");
    ctx.push_history(action);
    Ok(())
}

/// Records a first-party effect that was just appended to `target`'s chain.
fn record_effect_added(ctx: &mut DawContext, target: EffectTarget, effect_id: EffectId) {
    let index = ctx
        .app_state
        .get_mixer_channel_from_target(target.into())
        .and_then(|channel| channel.effects.position(effect_id));
    if let Some(index) = index {
        ctx.push_history(EffectToggled::added(target, effect_id, index));
    }
}

/// Serialize channel template (list of placed effect chains on a channel)
///
/// The template are stored as .effch (effect channel) file
/// This action does not modify any project structure, so it is not pushed into the action history
///
/// Waits for the engine and plugin hosts while holding `ctx`. Callers that share the project
/// across threads should use the `project_api` begin and execute steps instead.
pub fn save_channel_template(
    ctx: &DawContext,
    source_channel: MixerChannelTarget,
    path: impl Into<String>,
) -> anyhow::Result<()> {
    let pending = begin_save_channel_template(ctx, source_channel, &path.into())?;
    execute_save_channel_template(pending)
}

/// Appends a channel template's effects to the target channel, after any effects it already has.
/// Returns the names of the plugins that were skipped, such as external plugins that are not on
/// this machine.
///
/// Waits on plugin hosts while holding `ctx`. Callers that share the project across threads should
/// run the begin, execute, and commit steps themselves and hold the project only for begin and
/// commit.
pub fn load_channel_template(
    ctx: &mut DawContext,
    target_channel: MixerChannelTarget,
    path: impl Into<String>,
) -> anyhow::Result<Vec<String>> {
    let mut load = begin_load_channel_template(ctx, target_channel, &path.into())?;
    for saved in load.take_effects() {
        let pending = begin_template_effect(ctx, &load, saved);
        let completed = execute_template_effect(pending);
        commit_template_effect(ctx, &mut load, completed);
    }
    Ok(commit_load_channel_template(ctx, load))
}

/// A channel template being loaded onto a channel.
///
/// Each external install stages a copy of the project, so every effect needs its own begin,
/// execute, and commit, in order, after the previous effect has been committed.
pub struct PendingChannelTemplateLoad {
    target: EffectTarget,
    effects: Vec<PluginInstance>,
    undoable: Vec<Box<dyn HistoryAction>>,
    skipped: Vec<String>,
}

impl PendingChannelTemplateLoad {
    /// Loads `effects` onto `target`, which must exist, as if they came from a template file.
    pub(crate) fn from_effects(target: EffectTarget, effects: Vec<PluginInstance>) -> Self {
        Self {
            target,
            effects,
            undoable: Vec::new(),
            skipped: Vec::new(),
        }
    }

    /// Ends the load without recording it, for a caller that records the whole edit itself.
    /// Returns the names of the plugins that were skipped.
    pub(crate) fn into_skipped(self) -> Vec<String> {
        self.skipped
    }

    /// Hands over the effects for the caller to run through the per-effect steps.
    pub fn take_effects(&mut self) -> Vec<PluginInstance> {
        take(&mut self.effects)
    }
}

pub struct PendingTemplateEffect {
    name: String,
    install: anyhow::Result<PendingTemplateInstall>,
}

enum PendingTemplateInstall {
    External(Box<PendingPluginInstall>),
    BuiltIn(Box<PluginInstance>),
}

pub struct CompletedTemplateEffect {
    name: String,
    install: anyhow::Result<CompletedTemplateInstall>,
}

enum CompletedTemplateInstall {
    External(Box<CompletedPluginInstall>),
    BuiltIn(Box<PluginInstance>),
}

/// Reads a template file and checks that its target channel exists.
pub fn begin_load_channel_template(
    ctx: &DawContext,
    target_channel: MixerChannelTarget,
    path: &str,
) -> anyhow::Result<PendingChannelTemplateLoad> {
    let template = load_channel_template_file(Path::new(path))?;
    anyhow::ensure!(
        ctx.app_state
            .get_mixer_channel_from_target(target_channel)
            .is_some(),
        "Cannot find the target mixer channel"
    );
    Ok(PendingChannelTemplateLoad::from_effects(
        effect_target_from_mixer_target(&target_channel),
        template.effects,
    ))
}

/// Prepares one effect of a template. A failure is carried to [`commit_template_effect`], which
/// skips the effect so the rest of the template still loads.
pub fn begin_template_effect(
    ctx: &DawContext,
    load: &PendingChannelTemplateLoad,
    saved: PluginInstance,
) -> PendingTemplateEffect {
    let name = saved.name.clone();
    let install = if saved.external.is_some() {
        begin_add_template_effect(ctx, load.target, &saved)
            .map(|pending| PendingTemplateInstall::External(Box::new(pending)))
    } else {
        Ok(PendingTemplateInstall::BuiltIn(Box::new(saved)))
    };
    PendingTemplateEffect { name, install }
}

/// Starts an external effect on its plugin host. Run this without holding the project.
pub fn execute_template_effect(pending: PendingTemplateEffect) -> CompletedTemplateEffect {
    let PendingTemplateEffect { name, install } = pending;
    let install = install.and_then(|install| match install {
        PendingTemplateInstall::External(pending) => execute_install(*pending)
            .map(|completed| CompletedTemplateInstall::External(Box::new(completed))),
        PendingTemplateInstall::BuiltIn(saved) => Ok(CompletedTemplateInstall::BuiltIn(saved)),
    });
    CompletedTemplateEffect { name, install }
}

/// Adds one effect to the channel, or records it as skipped if any step failed.
pub fn commit_template_effect(
    ctx: &mut DawContext,
    load: &mut PendingChannelTemplateLoad,
    completed: CompletedTemplateEffect,
) {
    let CompletedTemplateEffect { name, install } = completed;
    let added = install.and_then(|install| match install {
        CompletedTemplateInstall::External(completed) => {
            commit_install(ctx, *completed);
            // Committing an external install clears the history, including this template's
            // earlier effects.
            load.undoable.clear();
            Ok(())
        }
        CompletedTemplateInstall::BuiltIn(saved) => {
            let action = add_built_in_template_effect(ctx, load.target, *saved)?;
            load.undoable.push(Box::new(action));
            Ok(())
        }
    });
    if let Err(error) = added {
        tracing::warn!("Skipped {name} while loading a channel template: {error:#}");
        load.skipped.push(name);
    }
}

/// Records the undo step and returns the names of the plugins that were skipped.
///
/// Built-in effects undo as one step. Installing an external effect clears the undo history, so
/// only the effects loaded after the last external one can be undone.
pub fn commit_load_channel_template(
    ctx: &mut DawContext,
    load: PendingChannelTemplateLoad,
) -> Vec<String> {
    if !load.undoable.is_empty() {
        ctx.push_history(Batch::new("Load Channel Template", load.undoable));
    }
    load.skipped
}

/// Appends a first-party effect with its saved state. Returns the action that undoes it, for the
/// caller to record with the rest of the template.
fn add_built_in_template_effect(
    ctx: &mut DawContext,
    target: EffectTarget,
    saved: PluginInstance,
) -> anyhow::Result<EffectToggled> {
    anyhow::ensure!(
        ctx.get_plugin_factory(saved.registry_id).is_some(),
        "This version of DigiDAW does not include the plugin"
    );
    let channel = ctx
        .app_state
        .get_mixer_channel_from_target_mut(target.into())
        .context("Cannot find the target mixer channel")?;
    let effect_id = channel.effects.insert(saved);
    let index = channel
        .effects
        .position(effect_id)
        .context("Effect not found after insertion")?;
    // Undo reinstalls effects the same way, from their saved state, bypass flag, and position.
    ctx.apply_engine_sync(EngineSync::plugin(PluginSync::InstallEffect {
        target,
        effect_id,
    }));
    Ok(EffectToggled::added(target, effect_id, index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixer_user_controls_map_to_the_targets_automation_drives() {
        let track_id = TrackId::from(3);
        let track = MixerChannelTarget::Track(track_id);
        assert_eq!(
            mixer_automation_target(&track, &MixerChannelParams::Volume(-6.0)),
            Some(AutomationTarget::Track {
                track_id,
                track_target: TrackAutomationTarget::MixerChannel(MixerChannelParamTarget::Volume),
            })
        );
        assert_eq!(
            mixer_automation_target(&track, &MixerChannelParams::Pan(0.25)),
            Some(AutomationTarget::Track {
                track_id,
                track_target: TrackAutomationTarget::MixerChannel(MixerChannelParamTarget::Pan),
            })
        );

        let bus_id = BusId::from(7);
        assert_eq!(
            mixer_automation_target(
                &MixerChannelTarget::Bus(bus_id),
                &MixerChannelParams::Volume(0.0)
            ),
            Some(AutomationTarget::Bus {
                bus_id,
                mix_target: MixerChannelParamTarget::Volume,
            })
        );
        assert_eq!(
            mixer_automation_target(&MixerChannelTarget::Master, &MixerChannelParams::Pan(0.0)),
            Some(AutomationTarget::Master(
                MasterAutomationTarget::MixerChannel(MixerChannelParamTarget::Pan)
            ))
        );
    }

    #[test]
    fn non_automatable_mixer_controls_do_not_suspend_modulation() {
        for param in [
            MixerChannelParams::Mute(true),
            MixerChannelParams::Solo(true),
            MixerChannelParams::InvertedPhase(true),
        ] {
            assert_eq!(
                mixer_automation_target(&MixerChannelTarget::Master, &param),
                None
            );
        }
    }
}
