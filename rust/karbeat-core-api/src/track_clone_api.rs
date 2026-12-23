//! Cloning a track: its clips, instrument, effects, mixer channel, routing, and automation.
//!
//! A clone recreates hosted plugins on their native host, which takes time, so it runs in steps
//! that hold the project only briefly. [`clone_track`] runs them all while holding it.

use super::{
    external_plugin_api::{
        CompletedPluginInstall, InstalledPlugin, PendingPluginInstall, begin_add_saved_instrument,
        commit_install, execute_install,
    },
    mixer_api::{
        CompletedTemplateEffect, PendingChannelTemplateLoad, PendingTemplateEffect,
        begin_template_effect, commit_template_effect, execute_template_effect,
    },
    project_api::{PendingTrackCapture, begin_track_capture, execute_track_capture},
};
use anyhow::Context;
use karbeat_audio::{
    commands::{AudioCommand, MixerChannelTarget},
    context::DawContext,
};
use karbeat_core::{
    core::{
        history::{
            EngineSync, PluginSync,
            actions::{Batch, ClipEditRecorder, StructureRecorder},
        },
        project::{
            ApplicationState, AudioTrack, AutomationLane, AutomationTarget, Clip, EffectTarget,
            GeneratorInstanceType, MixerChannelParamTarget, MixerChannelParams, ModulationSource,
            PluginInstance, PluginTarget, RoutingConnection, RoutingNode, SidechainRoute,
            TrackAutomationTarget, TrackInputSettings,
        },
    },
    shared::id::{EffectId, GeneratorId, ModulationId, TrackId},
};
use std::{collections::HashMap, mem::take};

/// History label of a track clone.
const CLONE_TRACK: &str = "Clone Track";

/// A track about to be read as it currently sounds.
pub struct PendingTrackClone {
    source: TrackId,
    capture: PendingTrackCapture,
}

/// The track to clone, with the live state of its plugins and mixer channel.
pub struct CapturedTrack {
    source: AudioTrack,
    /// Copy of the project the clone reads the original from.
    project: ApplicationState,
}

/// A clone that exists in the project and is still receiving its effects.
pub struct TrackClone {
    captured: CapturedTrack,
    track: TrackId,
    generator: Option<GeneratorId>,
    /// Effects still to be added, by the ID of the original.
    remaining: Vec<(EffectId, PluginInstance)>,
    /// The clone's effect for each original effect that was added.
    effects: HashMap<EffectId, EffectId>,
    load: PendingChannelTemplateLoad,
    /// `None` when hosted plugins make the clone impossible to undo.
    structure_before: Option<StructureRecorder>,
}

/// What cloning a track added to the project.
#[derive(Debug)]
pub struct ClonedTrack {
    /// The new track.
    pub track: AudioTrack,
    /// Names of the effects that could not be recreated.
    pub skipped: Vec<String>,
}

/// Clones a track and places the clone below it.
///
/// Clips keep playing the patterns and audio sources of the original. A clone with only built-in
/// plugins is one undo step; hosted plugins cannot be undone, so they clear the undo history.
///
/// Waits on the engine and plugin hosts while holding `ctx`. Callers that share the project
/// across threads should run the steps themselves and hold the project only where a step takes
/// it.
pub fn clone_track(ctx: &mut DawContext, track_id: TrackId) -> anyhow::Result<ClonedTrack> {
    let captured = execute_track_clone_capture(begin_clone_track(ctx, track_id)?)?;
    let instrument = begin_clone_instrument(ctx, &captured)?
        .map(execute_install)
        .transpose()?;
    let mut clone = create_track_clone(ctx, captured, instrument)?;
    for (source, saved) in clone.take_effects() {
        let completed = execute_template_effect(clone.begin_effect(ctx, saved));
        clone.commit_effect(ctx, source, completed);
    }
    commit_clone_track(ctx, clone)
}

/// Copies the project so the track's live state can be read into it.
pub fn begin_clone_track(ctx: &DawContext, track_id: TrackId) -> anyhow::Result<PendingTrackClone> {
    anyhow::ensure!(
        ctx.app_state.tracks.contains_key(track_id),
        "Track not found"
    );
    Ok(PendingTrackClone {
        source: track_id,
        capture: begin_track_capture(ctx, track_id),
    })
}

/// Reads the live state of the track. Run this without holding the project.
pub fn execute_track_clone_capture(pending: PendingTrackClone) -> anyhow::Result<CapturedTrack> {
    let mut project = execute_track_capture(pending.capture)?;
    let source = project
        .tracks
        .get_mut(pending.source)
        .context("Track not found")?;
    // The generator pool holds the captured state; the track's own copy is behind it.
    if let Some(generator) = &mut source.generator
        && let Some(live) = project.generator_pool.get(generator.id)
    {
        *generator = live.clone();
    }
    Ok(CapturedTrack {
        source: source.clone(),
        project,
    })
}

/// Prepares the track's instrument when it is a hosted plugin, for the caller to run through
/// [`execute_install`] without holding the project.
pub fn begin_clone_instrument(
    ctx: &DawContext,
    captured: &CapturedTrack,
) -> anyhow::Result<Option<PendingPluginInstall>> {
    captured
        .instrument()
        .filter(|plugin| plugin.external.is_some())
        .map(|plugin| begin_add_saved_instrument(ctx, plugin))
        .transpose()
}

/// Adds the new track with its instrument. `instrument` is the completed install of a hosted
/// instrument.
pub fn create_track_clone(
    ctx: &mut DawContext,
    captured: CapturedTrack,
    instrument: Option<CompletedPluginInstall>,
) -> anyhow::Result<TrackClone> {
    let remaining: Vec<_> = captured
        .project
        .mixer
        .channels
        .get(captured.source.id)
        .map(|channel| {
            channel
                .channel
                .effects
                .iter()
                .map(|effect| (effect.id, effect.instance.clone()))
                .collect()
        })
        .unwrap_or_default();
    let hosted = instrument.is_some()
        || remaining
            .iter()
            .any(|(_, instance)| instance.external.is_some());
    let structure_before = (!hosted).then(|| StructureRecorder::begin(&ctx.app_state, &[], &[]));

    let track_id = match instrument {
        Some(completed) => match commit_install(ctx, completed) {
            InstalledPlugin::Instrument(track) => track.id,
            InstalledPlugin::Effect(_) => {
                anyhow::bail!("instrument transaction returned an effect")
            }
        },
        None => ctx.app_state.add_new_audio_track().id,
    };
    let built_in = captured
        .instrument()
        .filter(|plugin| plugin.external.is_none())
        .cloned();
    if let Some(plugin) = built_in {
        let generator_id = ctx
            .app_state
            .add_generator(GeneratorInstanceType::Plugin(plugin));
        let generator = ctx.app_state.generator_pool.get(generator_id).cloned();
        if let Some(track) = ctx.app_state.tracks.get_mut(track_id) {
            track.generator = generator;
        }
        ctx.apply_engine_sync(EngineSync::plugin(PluginSync::InstallGenerator {
            generator_id,
            track_id,
        }));
    }

    let name = cloned_name(&ctx.app_state, track_id, &captured.source.name);
    let track = ctx
        .app_state
        .tracks
        .get_mut(track_id)
        .context("Cloned track is unavailable")?;
    track.name = name;
    track.color = captured.source.color.clone();
    track.track_type = captured.source.track_type.clone();
    track.input = TrackInputSettings {
        // Hearing the same input through two tracks doubles its level.
        monitor: false,
        ..captured.source.input
    };
    let generator = track.generator.as_ref().map(|generator| generator.id);
    ctx.app_state
        .update_track_order(track_id, captured.source.order_idx.saturating_add(1))?;
    // Hosted effects are only accepted on a track the engine knows.
    ctx.broadcast_track_graph();
    ctx.broadcast_routing();

    Ok(TrackClone {
        captured,
        track: track_id,
        generator,
        remaining,
        effects: HashMap::new(),
        load: PendingChannelTemplateLoad::from_effects(EffectTarget::Track(track_id), Vec::new()),
        structure_before,
    })
}

impl CapturedTrack {
    fn instrument(&self) -> Option<&PluginInstance> {
        self.source
            .generator
            .as_ref()
            .map(|generator| match &generator.instance_type {
                GeneratorInstanceType::Plugin(plugin) => plugin,
            })
    }
}

impl TrackClone {
    /// Hands over the effects, in processing order, for the caller to run one at a time through
    /// [`Self::begin_effect`], [`execute_template_effect`], and [`Self::commit_effect`].
    pub fn take_effects(&mut self) -> Vec<(EffectId, PluginInstance)> {
        take(&mut self.remaining)
    }

    /// Prepares one effect.
    pub fn begin_effect(&self, ctx: &DawContext, saved: PluginInstance) -> PendingTemplateEffect {
        begin_template_effect(ctx, &self.load, saved)
    }

    /// Adds one effect, the copy of `source`, or records it as skipped if any step failed.
    pub fn commit_effect(
        &mut self,
        ctx: &mut DawContext,
        source: EffectId,
        completed: CompletedTemplateEffect,
    ) {
        let before = self.last_effect(ctx);
        commit_template_effect(ctx, &mut self.load, completed);
        let added = self.last_effect(ctx);
        if let Some(added) = added
            && before != Some(added)
        {
            self.effects.insert(source, added);
        }
    }

    fn last_effect(&self, ctx: &DawContext) -> Option<EffectId> {
        let channel = ctx.app_state.mixer.channels.get(self.track)?;
        channel.channel.effects.last().map(|effect| effect.id)
    }

    fn plugin(&self, target: PluginTarget) -> Option<PluginTarget> {
        match target {
            PluginTarget::Generator(id) => self.generator_copy(id).map(PluginTarget::Generator),
            PluginTarget::TrackEffect(track, effect) if track == self.captured.source.id => self
                .effects
                .get(&effect)
                .map(|copy| PluginTarget::TrackEffect(self.track, *copy)),
            _ => None,
        }
    }

    fn generator_copy(&self, id: GeneratorId) -> Option<GeneratorId> {
        let source = self.captured.source.generator.as_ref()?;
        (source.id == id).then_some(self.generator).flatten()
    }

    /// The clone's parameter matching `target` on the original; `None` when `target` belongs to
    /// something else or to an effect that was skipped.
    fn automation_target(&self, target: &AutomationTarget) -> Option<AutomationTarget> {
        match target {
            AutomationTarget::Generator {
                generator_id,
                param_id,
            } => Some(AutomationTarget::Generator {
                generator_id: self.generator_copy(*generator_id)?,
                param_id: *param_id,
            }),
            AutomationTarget::Track {
                track_id,
                track_target: TrackAutomationTarget::MixerChannel(mix_target),
            } if *track_id == self.captured.source.id => {
                let mix_target = match mix_target {
                    MixerChannelParamTarget::Plugin { effect_id, target } => {
                        MixerChannelParamTarget::Plugin {
                            effect_id: *self.effects.get(effect_id)?,
                            target: target.clone(),
                        }
                    }
                    MixerChannelParamTarget::Volume | MixerChannelParamTarget::Pan => {
                        mix_target.clone()
                    }
                };
                Some(AutomationTarget::Track {
                    track_id: self.track,
                    track_target: TrackAutomationTarget::MixerChannel(mix_target),
                })
            }
            _ => None,
        }
    }

    /// Copies the fader, pan, and switches. The engine owns the live values, so they are sent to
    /// it as well.
    fn copy_mixer_channel(&self, ctx: &mut DawContext) {
        let target = MixerChannelTarget::Track(self.track);
        let Some(source) = self
            .captured
            .project
            .mixer
            .channels
            .get(self.captured.source.id)
            .map(|channel| &channel.channel)
        else {
            return;
        };
        let Some(channel) = ctx.app_state.get_mixer_channel_from_target_mut(target) else {
            return;
        };
        let (volume, pan) = (source.volume.get_base(), source.pan.get_base());
        channel.volume.set_base(volume);
        channel.pan.set_base(pan);
        channel.mute = source.mute;
        channel.solo = source.solo;
        channel.inverted_phase = source.inverted_phase;
        for param in [
            MixerChannelParams::Volume(volume),
            MixerChannelParams::Pan(pan),
            MixerChannelParams::Mute(source.mute),
            MixerChannelParams::Solo(source.solo),
            MixerChannelParams::InvertedPhase(source.inverted_phase),
        ] {
            let _ = ctx.send_audio_command(AudioCommand::SetMixerChannelParameter {
                target,
                param,
            });
        }
    }

    /// Gives the clone the original's output and sends, and feeds its sidechains from the same
    /// sources.
    fn copy_routing(&self, app: &mut ApplicationState) {
        let source_node = RoutingNode::Track(self.captured.source.id);
        let clone_node = RoutingNode::Track(self.track);
        app.mixer
            .routing
            .retain(|connection| connection.source != clone_node);
        for connection in &self.captured.project.mixer.routing {
            let sidechain = match connection.destination {
                RoutingNode::PluginSidechain(SidechainRoute::Generator(id)) => {
                    self.plugin(PluginTarget::Generator(id))
                }
                RoutingNode::PluginSidechain(SidechainRoute::TrackEffect(track, effect)) => {
                    self.plugin(PluginTarget::TrackEffect(track, effect))
                }
                _ => None,
            };
            let is_output = connection.source == source_node;
            if !is_output && sidechain.is_none() {
                continue;
            }
            let copy = RoutingConnection {
                source: if is_output {
                    clone_node
                } else {
                    connection.source
                },
                destination: sidechain.map_or(connection.destination, |plugin| {
                    RoutingNode::PluginSidechain(plugin.into())
                }),
                ..connection.clone()
            };
            if let Err(error) = app.mixer.add_routing(copy, &app.tracks) {
                tracing::warn!("Skipped a routing connection while cloning a track: {error:#}");
            }
        }
    }

    /// Copies the automation lanes of the original, and links its other modulation sources to
    /// the clone too.
    fn copy_modulation(&self, app: &mut ApplicationState) {
        let project = &self.captured.project;
        let mut links: Vec<_> = project
            .modulation_links
            .values()
            .filter_map(|link| Some((link, self.automation_target(&link.prop.target)?)))
            .collect();
        links.sort_by_key(|(link, _)| link.order_idx);

        let mut sources: HashMap<ModulationId, ModulationId> = HashMap::new();
        for (link, target) in links {
            let source_id = match sources.get(&link.prop.source_id) {
                Some(id) => *id,
                None => {
                    let id = self.copy_modulation_source(app, link.prop.source_id);
                    sources.insert(link.prop.source_id, id);
                    id
                }
            };
            let linked =
                app.link_modulation(source_id, target, link.prop.depth, link.prop.base_value);
            if let Err(error) = linked {
                tracing::warn!("Skipped a modulation while cloning a track: {error:#}");
            }
        }
    }

    /// The source that modulates the clone the way `id` modulates the original. Sources that do
    /// not belong to the original are shared.
    fn copy_modulation_source(&self, app: &mut ApplicationState, id: ModulationId) -> ModulationId {
        let project = &self.captured.project;
        match project.modulation_sources.get(id) {
            Some(ModulationSource::Automation { lane_id }) => {
                let Some(lane) = project.automation_pool.get(*lane_id) else {
                    return id;
                };
                let lane_id = app
                    .automation_pool
                    .insert_with_key(|id| AutomationLane { id, ..lane.clone() });
                app.add_modulation_source(ModulationSource::Automation { lane_id })
            }
            Some(ModulationSource::PeakController { source }) => match self.plugin(*source) {
                Some(source) => {
                    app.add_modulation_source(ModulationSource::PeakController { source })
                }
                None => id,
            },
            Some(ModulationSource::LFO { .. }) | None => id,
        }
    }

    fn copy_clips(&self, app: &mut ApplicationState) {
        let clips: Vec<_> = self
            .captured
            .source
            .clips
            .iter()
            .filter_map(|id| self.captured.project.clips_pool.get(*id))
            .map(|clip| {
                app.clips_pool
                    .insert_with_key(|id| Clip { id, ..clip.clone() })
            })
            .collect();
        if let Some(track) = app.tracks.get_mut(self.track) {
            track.clips = clips;
        }
    }
}

/// Copies what depends on the clone's plugins, records the undo step, and publishes the clone.
pub fn commit_clone_track(
    ctx: &mut DawContext,
    mut clone: TrackClone,
) -> anyhow::Result<ClonedTrack> {
    clone.copy_mixer_channel(ctx);
    clone.copy_routing(&mut ctx.app_state);
    clone.copy_modulation(&mut ctx.app_state);

    match clone.structure_before.take() {
        Some(before) => {
            let structure = before.finish(&ctx.app_state, CLONE_TRACK);
            let clips = ClipEditRecorder::begin(&ctx.app_state, CLONE_TRACK, &[clone.track], &[]);
            clone.copy_clips(&mut ctx.app_state);
            let clips = clips.finish(&mut ctx.app_state);
            ctx.push_history(Batch::new(
                CLONE_TRACK,
                vec![Box::new(structure), Box::new(clips)],
            ));
        }
        None => {
            clone.copy_clips(&mut ctx.app_state);
            ctx.clear_history();
            ctx.mark_project_modified();
        }
    }
    ctx.broadcast_full_graph();

    let track = ctx
        .app_state
        .tracks
        .get(clone.track)
        .cloned()
        .context("Cloned track is unavailable")?;
    Ok(ClonedTrack {
        track,
        skipped: clone.load.into_skipped(),
    })
}

/// `name` with the first free number after it: "Lead" and "Lead 2" both clone to "Lead 3" when
/// "Lead 2" is taken.
fn cloned_name(app: &ApplicationState, clone: TrackId, name: &str) -> String {
    let base = name
        .rsplit_once(' ')
        .filter(|(base, number)| !base.is_empty() && number.parse::<u32>().is_ok())
        .map_or(name, |(base, _)| base);
    (2_u32..)
        .map(|number| format!("{base} {number}"))
        .find(|candidate| {
            app.tracks
                .iter()
                .all(|(id, track)| id == clone || track.name != *candidate)
        })
        .unwrap_or_else(|| name.to_owned())
}
