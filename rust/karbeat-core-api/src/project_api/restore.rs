use anyhow::Context;
use hashbrown::HashMap;
use indexmap::IndexMap;
use karbeat_audio::{
    commands::{AudioCommand, EffectTarget, MixerChannelSeed, retiring},
    context::{ControlHandles, DawContext, HostedTargetState},
    event::PluginTarget,
    hosted_plugin::{
        HostedInstallReceipt, HostedInstallResult, HostedPluginInstall, HostedProjectInstall,
        retire_control_transfer,
    },
    missing_plugin::MissingPlugin,
    plugin_catalog::PluginCatalog,
    render_state::AudioGraphState,
};
use karbeat_core::{
    core::project::{
        ApplicationState, GeneratorInstanceType, GroupSwitches, LoopRegion, PunchRegion,
        mixer::MixerChannel, plugin::PluginInstance,
    },
    heap::schedule_release_to_os,
};
use karbeat_host::{
    ExternalPluginInstanceHandle, HostClient, HostError, retire::RetirementService,
};
use karbeat_plugins::registry::{PluginFactory, PluginRegistry};
use karbeat_utils::types::NormalizedF32;
use std::{future::poll_fn, pin::Pin, task::Poll, time::Duration};

/// Longest wait for the previous project's plugins to be handed back to their native owner.
/// Whatever is still retiring after it is torn down later by the owner's own pump.
const PREVIOUS_PLUGIN_RETIREMENT_TIMEOUT: Duration = Duration::from_secs(10);

/// Plugin requests one project load keeps in flight. The host and native owner queues hold 128
/// each; this leaves room for the rest of the app while keeping the owner busy.
const MAX_CONCURRENT_PLUGIN_REQUESTS: usize = 16;

pub(super) fn plugins(app: &ApplicationState) -> Vec<(PluginTarget, &PluginInstance)> {
    let mut plugins = Vec::new();
    for (id, generator) in &app.generator_pool {
        let GeneratorInstanceType::Plugin(plugin) = &generator.instance_type;
        plugins.push((PluginTarget::Generator(id), plugin));
    }
    for (track, channel) in &app.mixer.channels {
        plugins.extend(channel.channel.effects.iter().map(|effect| {
            (
                PluginTarget::TrackEffect(track, effect.id),
                &effect.instance,
            )
        }));
    }
    for (bus, channel) in &app.mixer.buses {
        plugins.extend(
            channel
                .channel
                .effects
                .iter()
                .map(|effect| (PluginTarget::BusEffect(bus, effect.id), &effect.instance)),
        );
    }
    plugins.extend(
        app.mixer
            .master_bus
            .effects
            .iter()
            .map(|effect| (PluginTarget::MasterEffect(effect.id), &effect.instance)),
    );
    plugins
}

pub(super) fn has_external(app: &ApplicationState) -> bool {
    plugins(app)
        .iter()
        .any(|(_, plugin)| plugin.external.is_some())
}

fn factory(
    plugin: &PluginInstance,
    target: PluginTarget,
    registry: &PluginRegistry,
    missing: &HashMap<PluginTarget, String>,
) -> Option<PluginFactory> {
    if plugin.external.is_some() {
        return missing.contains_key(&target).then_some(
            if matches!(target, PluginTarget::Generator(_)) {
                MissingPlugin::instrument
            } else {
                MissingPlugin::effect
            },
        );
    }
    registry
        .create_plugin_by_id(plugin.registry_id)
        .map(|(factory, _)| factory)
}

fn seed(channel: &MixerChannel) -> MixerChannelSeed {
    MixerChannelSeed {
        volume: channel.volume.get(),
        pan: channel.pan.get(),
        mute: channel.mute,
        solo: channel.solo,
        inverted_phase: channel.inverted_phase,
        group: GroupSwitches::default(),
    }
}

use crate::external_plugin_api::hosted_processing_config;
use futures_lite::future::block_on;
use karbeat_audio::builtin_plugin::prepare_builtin_plugin;

pub(super) fn hydration_command(
    app: &ApplicationState,
    registry: &PluginRegistry,
    missing: &HashMap<PluginTarget, String>,
    sample_rate: u32,
    block_size: usize,
) -> AudioCommand {
    let mut generators = IndexMap::new();
    let mut track_effects: IndexMap<_, IndexMap<_, _>> = IndexMap::new();
    let mut bus_effects: IndexMap<_, IndexMap<_, _>> = IndexMap::new();
    let mut master_effects = IndexMap::new();
    for (target, plugin) in plugins(app) {
        let Some(factory) = factory(plugin, target, registry, missing) else {
            continue;
        };
        let (prepared, telemetry) =
            prepare_builtin_plugin(
                factory,
                plugin,
                &app.asset_library,
                sample_rate,
                block_size,
            );
        let entry = (plugin.registry_id, prepared, telemetry);
        match target {
            PluginTarget::Generator(id) => {
                generators.insert(id, entry);
            }
            PluginTarget::TrackEffect(track, effect) => {
                track_effects
                    .entry(track)
                    .or_default()
                    .insert(effect, entry);
            }
            PluginTarget::BusEffect(bus, effect) => {
                bus_effects.entry(bus).or_default().insert(effect, entry);
            }
            PluginTarget::MasterEffect(effect) => {
                master_effects.insert(effect, entry);
            }
        }
    }
    AudioCommand::HydratePlugin {
        generators,
        track_effects,
        bus_effects,
        master_effects,
        track_channels: app
            .mixer
            .channels
            .iter()
            .map(|(id, channel)| {
                let seed = MixerChannelSeed {
                    group: app.group_switches_of(id),
                    ..seed(&channel.channel)
                };
                (id, seed)
            })
            .collect(),
        bus_channels: app
            .mixer
            .buses
            .iter()
            .map(|(id, channel)| (id, seed(&channel.channel)))
            .collect(),
        master_channel: seed(&app.mixer.master_bus),
    }
}

/// Re-applies persisted effect bypass flags and host mixes after the effect chains are
/// hydrated.
fn effect_slot_commands(app: &ApplicationState) -> Vec<AudioCommand> {
    plugins(app)
        .into_iter()
        .filter_map(|(target, plugin)| {
            let (target, effect_id) = match target {
                PluginTarget::TrackEffect(track, effect) => (EffectTarget::Track(track), effect),
                PluginTarget::BusEffect(bus, effect) => (EffectTarget::Bus(bus), effect),
                PluginTarget::MasterEffect(effect) => (EffectTarget::Master, effect),
                PluginTarget::Generator(_) => return None,
            };
            let bypass = plugin.bypass.then_some(AudioCommand::SetEffectBypass {
                target,
                effect_id,
                bypass: true,
            });
            let mix = plugin.mix();
            let mix = (mix.get() < NormalizedF32::MAX).then_some(AudioCommand::SetEffectMix {
                target,
                effect_id,
                mix,
            });
            Some([bypass, mix])
        })
        .flatten()
        .flatten()
        .collect()
}

pub struct PendingProjectRestore {
    staged: ApplicationState,
    handles: ControlHandles,
    plugin_registry: PluginRegistry,
    plugin_catalog: PluginCatalog,
    sample_rate: u32,
    block_size: usize,
    has_engine: bool,
    /// Hosted instances of the project being replaced.
    previous_instances: Vec<ExternalPluginInstanceHandle>,
}

pub struct CompletedProjectRestore {
    staged: ApplicationState,
    missing: HashMap<PluginTarget, String>,
    receipts: Vec<(
        PluginTarget,
        karbeat_host::ExternalPluginInstanceHandle,
        HostedInstallReceipt,
    )>,
}

pub(super) fn begin_replace(
    ctx: &DawContext,
    staged: ApplicationState,
) -> anyhow::Result<PendingProjectRestore> {
    let has_engine = ctx.command_sender.lock().is_some();
    if has_engine {
        anyhow::ensure!(
            ctx.telemetry.is_attached(),
            "Audio telemetry is not initialized"
        );
    }
    anyhow::ensure!(
        staged.audio_config.buffer_size <= 65_536,
        "Unsupported project processing block size"
    );
    let dsp = ctx.audio_runtime_settings.read().requested_dsp;
    let previous_instances = ctx
        .hosted_targets
        .values()
        .filter_map(|state| match state {
            HostedTargetState::Active(target) => Some(target.state().instance),
            HostedTargetState::Transitioning(_) | HostedTargetState::Failed(_) => None,
        })
        .collect();
    Ok(PendingProjectRestore {
        staged,
        handles: ctx.control_handles(),
        plugin_registry: ctx.plugin_registry.clone(),
        plugin_catalog: ctx.plugin_catalog.clone(),
        sample_rate: dsp.sample_rate,
        block_size: dsp.block_size as usize,
        has_engine,
        previous_instances,
    })
}

/// Destroys the hosted instances of the replaced project, which the engine let go of when it
/// installed the new one.
///
/// Left to the native UI owner's pump, the teardown would still be running after the new project
/// is shown, competing with its plugins and, on Windows where the owner is the platform thread,
/// stalling the window. Finishing it here keeps it inside the load.
fn destroy_previous_instances(client: &HostClient, previous: &[ExternalPluginInstanceHandle]) {
    if previous.is_empty() {
        return;
    }
    // Hands every endpoint the engine dropped back to its native owner.
    if !RetirementService::global().drain_all(PREVIOUS_PLUGIN_RETIREMENT_TIMEOUT) {
        tracing::warn!(
            "The replaced project's plugins are still retiring; they are destroyed later"
        );
        return;
    }
    // All requests go out at once, so the owner never waits for the next one. A format that
    // can tear plugins down off the owner, such as LV2, answers before its plugin is gone.
    let destroyed = block_on(join_bounded(
        previous.iter().map(|&instance| client.destroy(instance)),
        MAX_CONCURRENT_PLUGIN_REQUESTS,
    ));
    for result in destroyed {
        match result {
            // The owner's pump may have destroyed it first.
            Ok(()) | Err(HostError::UnknownInstance(_)) => {}
            Err(error) => {
                tracing::warn!("Deferred destroying a replaced project plugin: {error}");
            }
        }
    }
}

/// Runs `futures` with at most `limit` of them in flight, and returns their outputs in order.
async fn join_bounded<F: Future>(
    futures: impl IntoIterator<Item = F>,
    limit: usize,
) -> Vec<F::Output> {
    let mut waiting = futures.into_iter().enumerate();
    let mut running: Vec<(usize, Pin<Box<F>>)> = Vec::new();
    let mut outputs: Vec<(usize, F::Output)> = Vec::new();
    poll_fn(|context| {
        loop {
            while running.len() < limit.max(1) {
                let Some((index, future)) = waiting.next() else {
                    break;
                };
                running.push((index, Box::pin(future)));
            }
            if running.is_empty() {
                return Poll::Ready(());
            }
            let before = outputs.len();
            running.retain_mut(|(index, future)| match future.as_mut().poll(context) {
                Poll::Ready(output) => {
                    outputs.push((*index, output));
                    false
                }
                Poll::Pending => true,
            });
            // Finished futures made room for waiting ones; start those before sleeping.
            if outputs.len() == before {
                return Poll::Pending;
            }
        }
    })
    .await;
    outputs.sort_by_key(|(index, _)| *index);
    outputs.into_iter().map(|(_, output)| output).collect()
}

pub(super) fn execute_replace(
    pending: PendingProjectRestore,
) -> anyhow::Result<CompletedProjectRestore> {
    if !pending.has_engine {
        let missing = plugins(&pending.staged)
            .into_iter()
            .filter(|(_, plugin)| plugin.external.is_some())
            .map(|(target, _)| (target, "Audio engine is unavailable".into()))
            .collect();
        return Ok(CompletedProjectRestore {
            staged: pending.staged,
            missing,
            receipts: Vec::new(),
        });
    }
    let mut missing = HashMap::new();
    let mut installs = Vec::new();
    let mut receipts = Vec::new();
    let mut control_retirements = Vec::new();
    let client = &pending.handles.external_plugins;
    let externals = plugins(&pending.staged)
        .into_iter()
        .filter_map(|(target, plugin)| {
            let external = plugin.external.as_ref()?;
            let descriptor = pending
                .plugin_catalog
                .resolve(&external.descriptor.identity)
                .filter(|entry| entry.available)
                .map_or_else(
                    || external.descriptor.clone(),
                    |entry| entry.descriptor.clone(),
                );
            let config = hosted_processing_config(descriptor.kind, f64::from(pending.sample_rate));
            Some((target, plugin, descriptor, config, external.state.clone()))
        })
        .collect::<Vec<_>>();
    // Every plugin is prepared at once rather than one after another. Formats bound to the
    // native owner still take turns there, but the owner never waits between them, and formats
    // that can restore elsewhere, such as an LV2 sampler loading its samples, run beside them.
    let prepared = block_on(join_bounded(
        externals
            .iter()
            .map(|(_, _, descriptor, config, state)| async move {
                let prepared = client
                    .prepare(karbeat_host::PrepareRequest {
                        descriptor: descriptor.clone(),
                        config: config.clone(),
                        state: state.clone(),
                    })
                    .await;
                match prepared {
                    Ok(prepared) => client
                        .resume(prepared.instance)
                        .await
                        .map(|()| Ok(prepared)),
                    // A plugin that cannot be prepared is reported missing, not fatal.
                    Err(error) => Ok(Err(error)),
                }
            }),
        MAX_CONCURRENT_PLUGIN_REQUESTS,
    ));
    anyhow::ensure!(
        prepared.len() == externals.len(),
        "Plugin preparation lost results"
    );
    for ((target, plugin, _, config, _), prepared) in externals.into_iter().zip(prepared) {
        let prepared = match prepared? {
            Ok(prepared) => prepared,
            Err(error) => {
                missing.insert(target, error.to_string());
                continue;
            }
        };
        let instance = prepared.instance;
        let track = if let PluginTarget::Generator(id) = target {
            Some(
                pending
                    .staged
                    .tracks
                    .values()
                    .find(|track| {
                        track
                            .generator
                            .as_ref()
                            .is_some_and(|generator| generator.id == id)
                    })
                    .context("External generator has no track")?
                    .id,
            )
        } else {
            None
        };
        let (install, receipt) = HostedPluginInstall::new(
            target,
            track,
            plugin.registry_id,
            config,
            prepared.processor,
        );
        let install = install.with_bypass(plugin.bypass).with_mix(plugin.mix());
        let (command, retirement) = karbeat_host::ControlTransfer::new(install);
        installs.push(AudioCommand::InstallHostedPlugin(command));
        control_retirements.push(retirement);
        receipts.push((target, instance, receipt));
    }
    let mut graph = AudioGraphState::from(&pending.staged);
    graph.sample_rate = pending.sample_rate;
    let mut commands = vec![
        AudioCommand::StopAndReset,
        AudioCommand::ReplaceFullGraph {
            graph: retiring(graph),
        },
        hydration_command(
            &pending.staged,
            &pending.plugin_registry,
            &missing,
            pending.sample_rate,
            pending.block_size,
        ),
    ];
    commands.extend(installs);
    for (track, channel) in &pending.staged.mixer.channels {
        commands.extend(channel.channel.effects.iter().enumerate().map(
            |(new_position, effect)| AudioCommand::MoveEffect {
                target: EffectTarget::Track(track),
                effect_id: effect.id,
                new_position,
            },
        ));
    }
    for (bus, channel) in &pending.staged.mixer.buses {
        commands.extend(channel.channel.effects.iter().enumerate().map(
            |(new_position, effect)| AudioCommand::MoveEffect {
                target: EffectTarget::Bus(bus),
                effect_id: effect.id,
                new_position,
            },
        ));
    }
    commands.extend(
        pending
            .staged
            .mixer
            .master_bus
            .effects
            .iter()
            .enumerate()
            .map(|(new_position, effect)| AudioCommand::MoveEffect {
                target: EffectTarget::Master,
                effect_id: effect.id,
                new_position,
            }),
    );
    commands.extend(effect_slot_commands(&pending.staged));
    commands.push(AudioCommand::SetBPM(pending.staged.transport.bpm));
    commands.push(AudioCommand::SetSongLoopRegion(
        pending
            .staged
            .timeline
            .loop_region
            .map(LoopRegion::as_ticks),
    ));
    commands.push(AudioCommand::SetPunchRegion(
        pending
            .staged
            .timeline
            .punch_region
            .map(PunchRegion::as_ticks),
    ));
    let (project, mut receipt) = HostedProjectInstall::new(commands, pending.sample_rate);
    let (command, mut project_retirement) = karbeat_host::ControlTransfer::new(project);
    pending
        .handles
        .command_sender
        .lock()
        .as_mut()
        .context("Audio engine is unavailable")?
        .push(AudioCommand::InstallHostedProject(command))
        .map_err(|_| anyhow::anyhow!("Audio command queue is full"))?;
    let result = block_on(receipt.wait());
    // The project payload owns any plugin transfers DSP did not process, so retire it first.
    retire_control_transfer(&mut project_retirement, "Hosted project");
    for retirement in &mut control_retirements {
        retire_control_transfer(retirement, "Hosted project plugin");
    }
    match result? {
        HostedInstallResult::Installed => {}
        result => anyhow::bail!("Audio engine rejected project replacement: {result:?}"),
    }
    for (_, _, plugin_receipt) in &mut receipts {
        let result = block_on(plugin_receipt.wait())?;
        anyhow::ensure!(
            result == HostedInstallResult::Installed,
            "Prepared external plugin was rejected: {result:?}"
        );
    }
    destroy_previous_instances(
        &pending.handles.external_plugins,
        &pending.previous_instances,
    );
    Ok(CompletedProjectRestore {
        staged: pending.staged,
        missing,
        receipts,
    })
}

pub(super) fn commit_replace(ctx: &mut DawContext, completed: CompletedProjectRestore) {
    // A pending `BatchRegistered` from the new graph would wipe the hosted consumers below.
    ctx.telemetry.drain_registrations();
    ctx.hosted_targets.clear();
    for (target, instance, mut receipt) in completed.receipts {
        if let Some(output) = receipt.take_telemetry() {
            ctx.telemetry.insert_plugin_consumer(target, output);
        }
        ctx.activate_hosted_target(target, instance);
    }
    ctx.external_plugin_failures = completed.missing;
    for (target, reason) in &ctx.external_plugin_failures {
        ctx.hosted_targets
            .insert(*target, HostedTargetState::failed(reason.clone()));
    }
    *ctx.app_state.unrecorded() = completed.staged;
    // The plugins start over from the settings the project has.
    ctx.plugin_controls.clear();
    // The previous project, its engine graph, and its plugin instances are freed by now or shortly.
    schedule_release_to_os();
}

pub(super) fn replace(ctx: &mut DawContext, staged: ApplicationState) -> anyhow::Result<()> {
    let completed = execute_replace(begin_replace(ctx, staged)?)?;
    commit_replace(ctx, completed);
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, reason = "test assertions")]
mod tests {
    use super::join_bounded;
    use futures_lite::future::{block_on, yield_now};
    use std::{
        cell::Cell,
        rc::Rc,
        sync::mpsc::{TryRecvError, channel},
    };

    #[test]
    fn outputs_keep_their_order_and_the_limit_holds() {
        let running = Rc::new(Cell::new(0_usize));
        let peak = Rc::new(Cell::new(0_usize));
        let outputs = block_on(join_bounded(
            (0..10_usize).map(|index| {
                let running = running.clone();
                let peak = peak.clone();
                async move {
                    running.set(running.get() + 1);
                    peak.set(peak.get().max(running.get()));
                    // Later items finish first.
                    for _ in 0..(10 - index) {
                        yield_now().await;
                    }
                    running.set(running.get() - 1);
                    index * 2
                }
            }),
            3,
        ));
        assert_eq!(outputs, (0..10).map(|index| index * 2).collect::<Vec<_>>());
        assert_eq!(peak.get(), 3);
    }

    #[test]
    fn a_slow_item_does_not_hold_back_the_others() {
        let (release, released) = channel::<()>();
        let finished = Rc::new(Cell::new(0_usize));
        let slow_saw = Rc::new(Cell::new(0_usize));
        let outputs = block_on(join_bounded(
            (0..5_usize).map(|index| {
                let finished = finished.clone();
                let slow_saw = slow_saw.clone();
                let release = release.clone();
                let released = (index == 0).then_some(&released);
                async move {
                    if let Some(released) = released {
                        // Waits until every other item is done.
                        loop {
                            match released.try_recv() {
                                Ok(()) => break,
                                Err(TryRecvError::Empty) => yield_now().await,
                                Err(TryRecvError::Disconnected) => panic!("released early"),
                            }
                        }
                        slow_saw.set(finished.get());
                    } else {
                        finished.set(finished.get() + 1);
                        if finished.get() == 4 {
                            release.send(()).unwrap();
                        }
                    }
                    index
                }
            }),
            2,
        ));
        assert_eq!(outputs, vec![0, 1, 2, 3, 4]);
        assert_eq!(slow_saw.get(), 4);
    }
}
