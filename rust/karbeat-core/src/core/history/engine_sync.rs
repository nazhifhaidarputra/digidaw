use smallvec::SmallVec;

use super::actions::ControlValue;
use crate::{
    core::project::{EffectTarget, PluginTarget},
    shared::id::{
        AudioSourceId, AutomationId, BusId, EffectId, GeneratorId, ModulationId, ModulationLinkId,
        TrackId,
    },
};

/// Audio-engine updates required after an undo or redo changed the project.
///
/// History actions only mutate `ApplicationState`; they report what the engine must republish
/// and the API layer sends the matching commands (see `DawContext::apply_engine_sync`).
#[must_use = "apply the sync so the audio engine matches the project"]
#[derive(Debug, Default, Clone, PartialEq)]
pub struct EngineSync {
    /// Republish tracks, clips, and patterns.
    pub track_graph: bool,
    /// Replace the whole render graph, including routing, automation, and modulation.
    pub full_graph: bool,
    /// Republish the project tempo.
    pub tempo: bool,
    /// Republish the song loop region.
    pub loop_region: bool,
    /// Republish the punch region.
    pub punch_region: bool,
    /// Republish the routing matrix.
    pub routing: bool,
    /// Republish these automation lanes.
    pub lanes: SmallVec<[AutomationId; 2]>,
    /// Republish these audio sources.
    pub sources: SmallVec<[AudioSourceId; 1]>,
    /// Install or remove built-in plugin processors and buses.
    pub plugins: Vec<PluginSync>,
    /// Add or remove modulation, in this order.
    pub modulation: Vec<ModulationSync>,
}

/// One modulation change the engine must mirror. Unlike a full graph, these leave the rest of the
/// modulation running as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModulationSync {
    /// Add a source, or replace it.
    AddSource(ModulationId),
    /// Remove a source.
    RemoveSource(ModulationId),
    /// Add a link the engine does not have.
    AddLink(ModulationLinkId),
    /// Remove a link.
    RemoveLink(ModulationLinkId),
    /// Remove an automation lane.
    RemoveLane(AutomationId),
}

/// One plugin or bus change the engine must mirror.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PluginSync {
    /// Build the generator from its restored project instance and install it.
    InstallGenerator {
        /// Restored generator.
        generator_id: GeneratorId,
        /// Track that owns it.
        track_id: TrackId,
    },
    /// Remove a generator processor.
    RemoveGenerator {
        /// Generator removed from the project.
        generator_id: GeneratorId,
    },
    /// Build the effect from its restored project instance and install it.
    InstallEffect {
        /// Chain holding the effect.
        target: EffectTarget,
        /// Restored effect.
        effect_id: EffectId,
    },
    /// Remove an effect processor.
    RemoveEffect {
        /// Chain holding the effect.
        target: EffectTarget,
        /// Effect removed from the project.
        effect_id: EffectId,
    },
    /// Move an effect processor to a chain position.
    MoveEffect {
        /// Chain holding the effect.
        target: EffectTarget,
        /// Moved effect.
        effect_id: EffectId,
        /// Zero-based destination position.
        position: usize,
    },
    /// Enable or bypass an effect processor.
    SetEffectBypass {
        /// Chain holding the effect.
        target: EffectTarget,
        /// Affected effect.
        effect_id: EffectId,
        /// `true` passes audio through untouched.
        bypass: bool,
    },
    /// Set the dry/wet mix of an effect slot to the project's.
    SetEffectMix {
        /// Chain holding the effect.
        target: EffectTarget,
        /// Affected effect.
        effect_id: EffectId,
    },
    /// Set the fader, pan, and switches of a channel to the project's.
    SetChannelValues(EffectTarget),
    /// Set the mute and solo a track gets from its group to the project's.
    SetGroupSwitches(TrackId),
    /// Move a knob, fader, or switch.
    SetControl(ControlValue),
    /// Give an external plugin the state its project instance holds.
    RestoreHostedState(PluginTarget),
    /// Give a sampler another audio source to play.
    SetSamplerSource {
        /// The sampler.
        generator_id: GeneratorId,
        /// `None` plays its built-in tone.
        source: Option<AudioSourceId>,
    },
    /// Create an engine bus for a restored project bus.
    AddBus(BusId),
    /// Remove an engine bus.
    RemoveBus(BusId),
}

impl EngineSync {
    /// Nothing to republish.
    pub fn none() -> Self {
        Self::default()
    }

    /// Republish tracks, clips, and patterns.
    pub fn track_graph() -> Self {
        Self {
            track_graph: true,
            ..Self::default()
        }
    }

    /// Replace the whole render graph.
    pub fn full_graph() -> Self {
        Self {
            full_graph: true,
            ..Self::default()
        }
    }

    /// Republish the tempo.
    pub fn tempo() -> Self {
        Self {
            tempo: true,
            ..Self::default()
        }
    }

    /// Republish the song loop region.
    pub fn loop_region() -> Self {
        Self {
            loop_region: true,
            ..Self::default()
        }
    }

    /// Republish the punch region.
    pub fn punch_region() -> Self {
        Self {
            punch_region: true,
            ..Self::default()
        }
    }

    /// Republish the routing matrix.
    pub fn routing() -> Self {
        Self {
            routing: true,
            ..Self::default()
        }
    }

    /// Republish one automation lane.
    pub fn lane(id: AutomationId) -> Self {
        Self {
            lanes: smallvec::smallvec![id],
            ..Self::default()
        }
    }

    /// Republish one audio source.
    pub fn source(id: AudioSourceId) -> Self {
        Self {
            sources: smallvec::smallvec![id],
            ..Self::default()
        }
    }

    /// Mirror one plugin or bus change.
    pub fn plugin(change: PluginSync) -> Self {
        Self {
            plugins: vec![change],
            ..Self::default()
        }
    }

    /// Adds `other`'s updates to this one, keeping plugin changes in order.
    pub fn merge(&mut self, other: EngineSync) {
        self.track_graph |= other.track_graph;
        self.full_graph |= other.full_graph;
        self.tempo |= other.tempo;
        self.loop_region |= other.loop_region;
        self.punch_region |= other.punch_region;
        self.routing |= other.routing;
        for lane in other.lanes {
            if !self.lanes.contains(&lane) {
                self.lanes.push(lane);
            }
        }
        for source in other.sources {
            if !self.sources.contains(&source) {
                self.sources.push(source);
            }
        }
        self.plugins.extend(other.plugins);
        self.modulation.extend(other.modulation);
    }

    /// Most engine commands the plugin changes can take.
    pub fn plugin_commands(&self) -> usize {
        self.plugins
            .iter()
            .map(|change| match change {
                // The processor, its bypass and mix, and its place in the chain.
                PluginSync::InstallEffect { .. } => 4,
                // Fader, pan, and three switches.
                PluginSync::SetChannelValues(_) => 5,
                _ => 1,
            })
            .sum()
    }

    /// Returns this sync combined with `other`.
    pub fn and(mut self, other: EngineSync) -> Self {
        self.merge(other);
        self
    }

    /// Whether nothing needs to be republished.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}
