use hashbrown::{HashMap, HashSet};
use karbeat_plugin_types::{Db, Linear, Param, ParameterSpec};
use karbeat_plugins::registry::{PluginFactory, PluginRegistry};
use karbeat_utils::{color::Color, move_element};
use smallvec::SmallVec;

use serde::{Deserialize, Serialize};
use slotmap::SlotMap;
use thiserror::Error;

use crate::{
    core::project::{
        ApplicationState, AudioTrack, GeneratorInstanceType, PluginInstance, Pool, SidePool,
        TrackId, Tracked,
    },
    shared::{BusId, EffectId, GeneratorId, GraphNodeId},
};

use super::PluginTarget;
use std::{
    iter::once,
    mem::{discriminant, replace},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Mixer channel addressed by UI mixer operations.
pub enum MixerChannelTarget {
    /// Mixer channel owned by a project track.
    Track(TrackId),
    /// Auxiliary mixer bus channel.
    Bus(BusId),
    /// Final master output channel.
    Master,
}

/// Specifies the location of an effect to ensure precise UI syncing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectTarget {
    /// Effect chain belonging to a track.
    Track(TrackId),
    /// Master output effect chain.
    Master,
    /// Effect chain belonging to an auxiliary bus.
    Bus(BusId),
}

impl EffectTarget {
    /// The effect `effect_id` of this chain.
    pub fn effect(self, effect_id: EffectId) -> PluginTarget {
        match self {
            Self::Track(track_id) => PluginTarget::TrackEffect(track_id, effect_id),
            Self::Bus(bus_id) => PluginTarget::BusEffect(bus_id, effect_id),
            Self::Master => PluginTarget::MasterEffect(effect_id),
        }
    }
}

impl From<EffectTarget> for MixerChannelTarget {
    fn from(target: EffectTarget) -> Self {
        match target {
            EffectTarget::Track(track_id) => Self::Track(track_id),
            EffectTarget::Bus(bus_id) => Self::Bus(bus_id),
            EffectTarget::Master => Self::Master,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
/// Identifies the plugin input represented by a sidechain routing destination.
pub enum SidechainRoute {
    /// Generator sidechain, owned for routing purposes by the track hosting it.
    Generator(GeneratorId),
    /// Sidechain input of an effect on a track.
    TrackEffect(TrackId, EffectId),
    /// Sidechain input of an effect on a bus.
    BusEffect(BusId, EffectId),
    /// Sidechain input of an effect on the master channel.
    MasterEffect(EffectId),
}

impl SidechainRoute {
    /// Resolves the mixer node that owns this plugin and must consume its sidechain data.
    ///
    /// Generator ownership requires a track lookup and returns `None` for an orphaned generator.
    pub fn owner_node(&self, tracks: &SlotMap<TrackId, AudioTrack>) -> Option<RoutingNode> {
        match self {
            SidechainRoute::TrackEffect(track_id, _) => Some(RoutingNode::Track(*track_id)),
            SidechainRoute::BusEffect(bus_id, _) => Some(RoutingNode::Bus(*bus_id)),
            SidechainRoute::MasterEffect(_) => Some(RoutingNode::Master),
            SidechainRoute::Generator(gen_id) => {
                // A generator has no routing identity of its own — it's audio
                // that gets summed into whatever track hosts it. Needs a
                // generator -> owning track lookup
                find_track_hosting_generator(tracks, *gen_id).map(RoutingNode::Track)
            }
        }
    }
}

// =============================================================================
// Routing Matrix Types
// =============================================================================

/// A node in the routing graph
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RoutingNode {
    /// Track output node.
    Track(TrackId),
    /// Mixer bus node.
    Bus(BusId),
    /// Final master output node.
    Master,
    /// Auxiliary input of one plugin; valid only as a send destination.
    PluginSidechain(SidechainRoute),
}

#[derive(Error, Debug)]
#[error("Error happened during MixerError processing")]
/// Failure to map a higher-level target into the mixer routing graph.
pub enum MixerError {
    /// The target has no live routing owner, such as an orphaned generator.
    TypeConversionError,
}

impl RoutingNode {
    /// Resolves the mixer node that owns a plugin target.
    ///
    /// Effects map directly to their channel; generators require a hosting track and fail when no
    /// such track exists.
    pub fn try_from_plugin_target(
        plugin_target: PluginTarget,
        tracks: &SlotMap<TrackId, AudioTrack>,
    ) -> Result<Self, MixerError> {
        match plugin_target {
            PluginTarget::Generator(generator_id) => {
                find_track_hosting_generator(tracks, generator_id)
                    .ok_or_else(|| MixerError::TypeConversionError)
                    .map(|id| RoutingNode::Track(id))
            }
            PluginTarget::TrackEffect(track_id, ..) => Ok(RoutingNode::Track(track_id)),
            PluginTarget::BusEffect(bus_id, ..) => Ok(RoutingNode::Bus(bus_id)),
            PluginTarget::MasterEffect(..) => Ok(RoutingNode::Master),
        }
    }
}

impl From<PluginTarget> for SidechainRoute {
    fn from(value: PluginTarget) -> Self {
        match value {
            PluginTarget::Generator(generator_id) => SidechainRoute::Generator(generator_id),
            PluginTarget::TrackEffect(track_id, effect_id) => {
                SidechainRoute::TrackEffect(track_id, effect_id)
            }
            PluginTarget::BusEffect(bus_id, effect_id) => {
                SidechainRoute::BusEffect(bus_id, effect_id)
            }
            PluginTarget::MasterEffect(effect_id) => SidechainRoute::MasterEffect(effect_id),
        }
    }
}

/// Point in a source channel strip where a routing connection takes its signal.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RoutingTap {
    /// After the effects, fader, and pan; the channel's normal output.
    #[default]
    PostFader,
    /// After the effects but before the fader and pan, so the level is independent of the
    /// source fader. Mute still silences the connection.
    PreFader,
}

/// A routing connection in the matrix
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RoutingConnection {
    /// Node whose post-processing audio supplies this connection.
    pub source: RoutingNode,
    /// Node receiving the signal.
    pub destination: RoutingNode,
    /// Gain of the signal on this connection.
    pub send_level: Linear<f32>,
    /// If true, this is an auxiliary send rather than the main output
    pub is_send: bool,
    // TODO here: Add is_bypassed bool flag to indicate whether
    // we bypass this connection during the DSP
    /// Where the source strip is tapped. Kept last with a default because projects are saved
    /// as positional MessagePack, so connections saved before it existed load as post-fader.
    #[serde(default)]
    pub tap: RoutingTap,
}

impl RoutingConnection {
    /// Creates a unity-gain main-output connection.
    pub fn new(source: RoutingNode, destination: RoutingNode) -> Self {
        Self {
            source,
            destination,
            send_level: Linear::UNITY,
            is_send: false,
            tap: RoutingTap::PostFader,
        }
    }

    /// Creates an auxiliary send with the supplied gain; validation occurs when it is added.
    pub fn new_send(
        source: RoutingNode,
        destination: RoutingNode,
        send_level: Linear<f32>,
    ) -> Self {
        Self {
            source,
            destination,
            send_level,
            is_send: true,
            tap: RoutingTap::PostFader,
        }
    }
}

/// A mixer bus with its own channel strip
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct BusMixerChannel {
    /// Stable bus identity.
    pub id: BusId,
    /// Stable key for this bus in the serialized routing-node arena.
    pub graph_node_id: GraphNodeId,
    /// User-facing bus name.
    pub name: String,
    /// Bus fader, flags, and ordered effects.
    pub channel: MixerChannel,
    /// UI color assigned to the bus. Kept last because projects are saved as
    /// positional MessagePack, so buses saved before it existed load as grey.
    #[serde(default = "default_bus_color")]
    pub color: Color,
}

/// Neutral grey given to buses until the user picks a color.
pub fn default_bus_color() -> Color {
    Color::new_from_rgb(0x9E, 0x9E, 0x9E)
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
/// Mixer channel associated one-to-one with a project track.
pub struct TrackMixerChannel {
    /// Track owning this channel.
    pub id: TrackId,
    /// Stable key for this track in the serialized routing-node arena.
    pub graph_node_id: GraphNodeId,
    /// Display name mirrored from the track.
    pub name: String,
    /// Track fader, flags, and ordered effects.
    pub channel: MixerChannel,
}

impl Default for BusMixerChannel {
    fn default() -> Self {
        Self {
            id: BusId::from(0),
            graph_node_id: GraphNodeId::default(),
            name: String::new(),
            channel: MixerChannel::default(),
            color: default_bus_color(),
        }
    }
}

impl Default for TrackMixerChannel {
    fn default() -> Self {
        Self {
            id: TrackId::from(0),
            graph_node_id: GraphNodeId::default(),
            name: String::new(),
            channel: MixerChannel::default(),
        }
    }
}

impl BusMixerChannel {
    /// Creates a named bus with a default channel strip and an unassigned graph-node key.
    pub fn new(id: BusId, name: &str) -> Self {
        Self {
            id,
            graph_node_id: GraphNodeId::default(),
            name: name.to_string(),
            channel: MixerChannel::default(),
            color: default_bus_color(),
        }
    }
}

/// Custom Error type for better error clarity
///
/// This represents an error that occur due to param setting operation
#[derive(Error, Debug, Clone)]
#[error("Mixer param error for track {track_id}: {message}")]
pub struct MixerSetParamError {
    /// Human-readable reason the parameter could not be changed.
    pub message: String,
    /// Track whose mixer channel was targeted.
    pub track_id: TrackId,
}

#[derive(Error, Debug, Clone)]
#[error("Effect creation error: {message}")]
pub struct EffectCreationError {
    /// Human-readable reason effect construction failed.
    pub message: String,
}

impl MixerSetParamError {
    /// Creates a track-scoped mixer parameter error.
    pub fn new(track_id: TrackId, message: &str) -> Self {
        Self {
            track_id,
            message: message.to_string(),
        }
    }
}

#[derive(Error, Debug)]
#[error("Mixer not found for track {track_id}: {message}")]
/// Error returned when a track has no corresponding mixer channel.
pub struct MixerNotFoundError {
    /// Human-readable lookup context.
    pub message: String,
    /// Track whose channel was requested.
    pub track_id: TrackId,
}

impl MixerNotFoundError {
    /// Creates a missing-channel error for `track_id`.
    pub fn new(track_id: TrackId, message: &str) -> Self {
        Self {
            track_id,
            message: message.to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
/// One mutable control on a mixer channel.
pub enum MixerChannelParams {
    /// Fader gain.
    Volume(Db<f32>),
    /// Stereo pan in the inclusive range -1.0 to 1.0.
    Pan(f32),
    /// Mute state.
    Mute(bool),
    /// Polarity-inversion state.
    InvertedPhase(bool),
    /// Solo state.
    Solo(bool),
}

impl MixerChannelParams {
    /// Whether both set the same control.
    pub fn is_same_control(&self, other: &Self) -> bool {
        discriminant(self) == discriminant(other)
    }

    /// The value `channel` has for this control.
    pub fn of(&self, channel: &MixerChannel) -> Self {
        match self {
            Self::Volume(_) => Self::Volume(channel.volume.get_base()),
            Self::Pan(_) => Self::Pan(channel.pan.get_base()),
            Self::Mute(_) => Self::Mute(channel.mute),
            Self::InvertedPhase(_) => Self::InvertedPhase(channel.inverted_phase),
            Self::Solo(_) => Self::Solo(channel.solo),
        }
    }

    /// Gives `channel` this value.
    pub fn store(self, channel: &mut MixerChannel) {
        match self {
            Self::Volume(volume) => channel.volume.set_base(volume),
            Self::Pan(pan) => channel.pan.set_base(pan),
            Self::Mute(mute) => channel.mute = mute,
            Self::InvertedPhase(inverted) => channel.inverted_phase = inverted,
            Self::Solo(solo) => channel.solo = solo,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
/// One plugin instance occupying an identified effect-chain slot.
pub struct EffectInstance {
    /// Stable slot identifier within the owning effect chain.
    pub id: EffectId,
    /// Serializable plugin metadata and state.
    pub instance: PluginInstance,
}

impl EffectInstance {
    /// Associates an existing plugin instance with an effect slot ID.
    pub fn new(id: EffectId, instance: PluginInstance) -> Self {
        Self {
            id,
            instance: instance,
        }
    }
}

/// Ordered effect arena. The slot map owns effect values and the compact
/// order list defines DSP chain order; no key is mapped to an empty value.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct EffectChain {
    arena: SlotMap<EffectId, EffectInstance>,
    order: SmallVec<[EffectId; 9]>,
}

impl EffectChain {
    /// Appends a plugin instance and returns its newly allocated stable slot ID.
    pub fn insert(&mut self, instance: PluginInstance) -> EffectId {
        let id = self
            .arena
            .insert_with_key(|id| EffectInstance::new(id, instance));
        self.order.push(id);
        id
    }

    /// Removes an effect from both the arena and processing order. The arena key stays reserved
    /// so undo can [`restore`](Self::restore) the effect under the same ID.
    pub fn remove(&mut self, id: EffectId) -> Option<EffectInstance> {
        self.order.retain(|candidate| *candidate != id);
        self.arena.detach(id)
    }

    /// Zero-based processing position of an effect.
    pub fn position(&self, id: EffectId) -> Option<usize> {
        self.order.iter().position(|candidate| *candidate == id)
    }

    /// Puts a removed effect back under its original ID at `index` in the processing order.
    pub fn restore(
        &mut self,
        id: EffectId,
        index: usize,
        effect: EffectInstance,
    ) -> anyhow::Result<()> {
        if self.arena.contains_key(id) {
            anyhow::bail!("Effect {id:?} is already in the chain");
        }
        self.arena.reattach(id, effect);
        self.order.insert(index.min(self.order.len()), id);
        Ok(())
    }

    /// Moves an effect to `index` in the processing order and returns its previous position.
    pub fn move_to(&mut self, id: EffectId, index: usize) -> anyhow::Result<usize> {
        let current = self
            .position(id)
            .ok_or_else(|| anyhow::anyhow!("Effect {id:?} not found"))?;
        self.order.remove(current);
        self.order.insert(index.min(self.order.len()), id);
        Ok(current)
    }

    /// Changes the chain to `order` and leaves the order it had there. Effects missing from the
    /// new order move into `absent`, and the ones it adds are taken from there.
    pub(crate) fn exchange(
        &mut self,
        order: &mut Vec<EffectId>,
        absent: &mut Vec<EffectInstance>,
    ) -> anyhow::Result<()> {
        for effect in absent.drain(..) {
            anyhow::ensure!(
                !self.arena.contains_key(effect.id),
                "Effect {:?} is already in the chain",
                effect.id
            );
            self.arena.reattach(effect.id, effect);
        }
        for id in &self.order {
            if !order.contains(id)
                && let Some(effect) = self.arena.detach(*id)
            {
                absent.push(effect);
            }
        }
        let previous = self.order.to_vec();
        self.order = replace(order, previous).into();
        Ok(())
    }

    /// Borrows an effect by stable slot ID.
    pub fn get(&self, id: EffectId) -> Option<&EffectInstance> {
        self.arena.get(id)
    }

    /// Mutably borrows an effect by stable slot ID.
    pub fn get_mut(&mut self, id: EffectId) -> Option<&mut EffectInstance> {
        self.arena.get_mut(id)
    }

    /// Iterates effects in DSP processing order, skipping any inconsistent stale keys.
    pub fn iter(&self) -> impl Iterator<Item = &EffectInstance> {
        self.order.iter().filter_map(|id| self.arena.get(*id))
    }

    /// Iterates mutable arena values; unlike [`Self::iter`], order is not guaranteed.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut EffectInstance> {
        self.arena.values_mut()
    }

    /// Returns the final effect in processing order.
    pub fn last(&self) -> Option<&EffectInstance> {
        self.order.last().and_then(|id| self.arena.get(*id))
    }

    /// Returns the number of IDs in the processing order.
    pub fn len(&self) -> usize {
        self.order.len()
    }

    /// Returns whether the processing order contains no effects.
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// Clones effects into a vector in DSP processing order.
    pub fn to_vec(&self) -> Vec<EffectInstance> {
        self.iter().cloned().collect()
    }
}

impl<'a> IntoIterator for &'a EffectChain {
    type Item = &'a EffectInstance;
    type IntoIter = Box<dyn Iterator<Item = &'a EffectInstance> + 'a>;

    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct MixerState {
    /// Per-track mixer channels (volume, pan, effects)
    pub channels: SidePool<TrackId, TrackMixerChannel>,
    /// Master bus channel
    pub master_bus: Tracked<MixerChannel>,
    /// Named buses for grouping/submixing
    pub buses: Pool<BusId, BusMixerChannel>,
    /// All routing connections in the matrix
    pub routing: Tracked<Vec<RoutingConnection>>,
    /// Persistent graph-node arena. Routing keeps the semantic node kind as
    /// well, while these keys provide stable serialized identities.
    pub graph_nodes: Pool<GraphNodeId, RoutingNode>,
    /// Stable key of the master node in `graph_nodes`.
    pub master_node_id: GraphNodeId,
}

impl Default for MixerState {
    fn default() -> Self {
        let mut graph_nodes = Pool::default();
        let master_node_id = graph_nodes.insert(RoutingNode::Master);
        Self {
            channels: SidePool::default(),
            master_bus: Tracked::default(),
            buses: Pool::default(),
            routing: Tracked::default(),
            graph_nodes,
            master_node_id,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
/// Serializable controls and effect chain for one mixer signal path.
pub struct MixerChannel {
    /// Fader gain.
    pub volume: Param<Db<f32>>,
    /// Stereo pan in the inclusive range -1.0 to 1.0.
    pub pan: Param<f32>,
    /// Whether channel output is suppressed.
    pub mute: bool,
    /// Whether the channel participates in solo filtering.
    pub solo: bool,
    /// Whether channel output polarity is inverted.
    pub inverted_phase: bool,

    /// Post-generator effects in DSP processing order.
    pub effects: EffectChain,
}

impl Default for MixerChannel {
    fn default() -> Self {
        Self {
            volume: Param::new_continuous(
                1,
                "Volume",
                "MixerChannel",
                Db::UNITY,
                Db::new(-60.0),
                Db::new(6.0),
                Db::new(0.1),
            ),
            pan: Param::new_f32(2, "Pan", "MixerChannel", 0.0, -1.0, 1.0, 0.01),
            mute: false,
            solo: false,
            inverted_phase: false,
            effects: EffectChain::default(),
        }
    }
}

impl MixerChannel {
    /// Creates plugin metadata for a registry effect and appends it to this channel.
    ///
    /// The returned factory is not invoked for audio processing here; the caller prepares and
    /// transfers the runtime instance separately.
    pub fn add_effect(
        &mut self,
        registry: &mut PluginRegistry,
        effect_registry_id: u32,
    ) -> anyhow::Result<(PluginFactory, String, EffectId)> {
        let (effect_factory, effect_name, _default_params) = {
            if let Some((effect_factory, name)) = registry.create_plugin_by_id(effect_registry_id) {
                let default_params = effect_factory().default_parameters();
                (effect_factory, name, default_params)
            } else {
                let message = format!(
                    "Effect with ID {} not found in registry",
                    effect_registry_id
                );
                tracing::error!("{}", message);
                return Err(anyhow::anyhow!(message));
            }
        };

        let plugin_instance = PluginInstance::new_with_id(effect_registry_id, &effect_name);

        let effect_id = self.effects.insert(plugin_instance);

        Ok((effect_factory, effect_name, effect_id))
    }

    /// Removes an effect slot or returns an error when the ID is absent.
    pub fn remove_effect(&mut self, effect_id: EffectId) -> anyhow::Result<()> {
        self.effects
            .remove(effect_id)
            .map(|_| ())
            .ok_or_else(|| anyhow::anyhow!("Effect {:?} not found", effect_id))
    }

    /// Get parameter specs of channel's parameter
    pub fn get_channel_specs(&self) -> Vec<ParameterSpec> {
        vec![
            self.volume.to_spec(),
            self.pan.to_spec(),
            // Note: maybe I will change the bool parameter to Param<bool> too
        ]
    }

    /// Moves an existing effect to `new_pos`, clamped to the last valid chain position.
    pub fn move_and_shift_effect_chain(
        &mut self,
        effect_id: EffectId,
        new_pos: usize,
    ) -> anyhow::Result<()> {
        let Some(old_pos) = self
            .effects
            .order
            .iter()
            .position(|eff_id| *eff_id == effect_id)
        else {
            anyhow::bail!("Effect {:?} not found", effect_id)
        };
        let new_pos_clamped = new_pos.min(self.effects.len().saturating_sub(1));

        move_element(&mut self.effects.order, old_pos, new_pos_clamped);

        Ok(())
    }
}

impl MixerState {
    /// Add an effect descriptor to a mixer channel by its registry ID.
    pub fn add_effect_descriptor_by_id(
        &mut self,
        registry: &mut PluginRegistry,
        track_id: &TrackId,
        registry_id: u32,
    ) -> anyhow::Result<(EffectTarget, EffectId, PluginFactory)> {
        let mixer_channel = self
            .channels
            .get_mut(*track_id)
            .ok_or_else(|| MixerNotFoundError::new(*track_id, "Cannot find the mixer channel"))
            .map_err(|e| anyhow::anyhow!(e))?;

        let (effect_factory, effect_name, effect_id) =
            mixer_channel.channel.add_effect(registry, registry_id)?;

        tracing::info!(
            "Effect {} (registry_id={}) added to track {:?}",
            effect_name,
            registry_id,
            track_id
        );

        Ok((EffectTarget::Track(*track_id), effect_id, effect_factory))
    }

    /// Removes a track effect and any routing aimed at that effect's sidechain.
    pub fn remove_effect_by_id(
        &mut self,
        track_id: &TrackId,
        effect_id: EffectId,
    ) -> anyhow::Result<(EffectTarget, EffectId)> {
        let mixer_channel = self
            .channels
            .get_mut(*track_id)
            .ok_or_else(|| MixerNotFoundError::new(*track_id, "Cannot find the mixer channel"))
            .map_err(|e| anyhow::anyhow!(e))?;

        // Clone and modify the channel
        mixer_channel.channel.remove_effect(effect_id)?;

        self.remove_routing_for_sidechain(SidechainRoute::TrackEffect(*track_id, effect_id));

        Ok((EffectTarget::Track(*track_id), effect_id))
    }

    /// Get all effect instances from a mixer channel
    pub fn get_effects(
        &self,
        track_id: &TrackId,
    ) -> Result<Vec<EffectInstance>, MixerNotFoundError> {
        let mixer_channel = self
            .channels
            .get(*track_id)
            .ok_or_else(|| MixerNotFoundError::new(*track_id, "Cannot find the mixer channel"))?
            .to_owned();

        // Clone and modify the channel
        Ok(mixer_channel.channel.effects.to_vec())
    }

    /// Appends a registry effect descriptor to the master channel.
    pub fn add_effect_to_master_bus(
        &mut self,
        registry: &mut PluginRegistry,
        registry_id: u32,
    ) -> anyhow::Result<(PluginFactory, String, EffectId)> {
        let channel = &mut self.master_bus;
        let (effect_factory, effect_name, effect_id) = channel.add_effect(registry, registry_id)?;

        tracing::info!(
            "Effect {} (registry_id={}) added to master bus",
            effect_name,
            registry_id
        );
        Ok((effect_factory, effect_name, effect_id))
    }

    /// Removes a master effect and all sends aimed at its sidechain.
    pub fn remove_effect_from_master_bus(&mut self, effect_id: EffectId) -> anyhow::Result<()> {
        let channel = &mut self.master_bus;
        channel.remove_effect(effect_id)?;

        self.remove_routing_for_sidechain(SidechainRoute::MasterEffect(effect_id));

        Ok(())
    }

    // =========================================================================
    // Bus Management
    // =========================================================================

    /// Create a new mixer bus and return its ID
    pub fn create_bus(&mut self, name: String) -> BusId {
        let bus_id = self
            .buses
            .insert_with_key(|id| BusMixerChannel::new(id, &name));
        let graph_node_id = self.graph_nodes.insert(RoutingNode::Bus(bus_id));
        self.buses[bus_id].graph_node_id = graph_node_id;

        // By default, new buses route to master
        let connection = RoutingConnection::new(RoutingNode::Bus(bus_id), RoutingNode::Master);
        self.register_connection_nodes(&connection);
        self.routing.push(connection);

        bus_id
    }

    /// Remove a bus and all routing connections to/from it
    pub fn remove_bus(&mut self, bus_id: BusId) -> anyhow::Result<()> {
        if !self.buses.contains_key(bus_id) {
            return Err(anyhow::anyhow!("Bus {:?} not found", bus_id));
        }

        // Remove the bus
        if let Some(bus) = self.buses.detach(bus_id) {
            self.graph_nodes.detach(bus.graph_node_id);
        }
        self.graph_nodes.detach_unless(|_, node| {
            !matches!(
                node,
                RoutingNode::PluginSidechain(SidechainRoute::BusEffect(id, _))
                    if *id == bus_id
            )
        });

        // Channels whose main output fed this bus fall back to master rather
        // than going silent.
        let orphaned_outputs: Vec<RoutingNode> = self
            .routing
            .iter()
            .filter(|conn| !conn.is_send && conn.destination == RoutingNode::Bus(bus_id))
            .map(|conn| conn.source)
            .filter(|source| *source != RoutingNode::Bus(bus_id))
            .collect();

        // Remove all routing connections involving this bus
        self.routing.retain(|conn| {
            let touches_bus_directly = conn.source == RoutingNode::Bus(bus_id)
                || conn.destination == RoutingNode::Bus(bus_id);
            let touches_bus_via_sidechain = matches!(
                conn.destination,
                RoutingNode::PluginSidechain(SidechainRoute::BusEffect(b, _)) if b == bus_id
            );
            !(touches_bus_directly || touches_bus_via_sidechain)
        });
        for source in orphaned_outputs {
            let connection = RoutingConnection::new(source, RoutingNode::Master);
            self.register_connection_nodes(&connection);
            self.routing.push(connection);
        }

        Ok(())
    }

    /// Get a mutable reference to a bus
    pub fn get_bus_mut(&mut self, bus_id: &BusId) -> Option<&mut BusMixerChannel> {
        self.buses.get_mut(*bus_id)
    }

    /// Renames an existing bus without changing routing or channel state.
    pub fn rename_bus(&mut self, bus_id: BusId, new_name: &str) -> anyhow::Result<()> {
        let bus = self
            .buses
            .get_mut(bus_id)
            .ok_or_else(|| anyhow::anyhow!("Bus {:?} not found", bus_id))?;

        let old_name = bus.name.clone();
        bus.name = new_name.to_string();

        tracing::info!("Bus {:?} renamed from {} to {}", bus_id, old_name, new_name);
        Ok(())
    }

    /// Assigns the UI color shown for a bus in the mixer and track list.
    pub fn change_bus_color(&mut self, bus_id: BusId, color: Color) -> anyhow::Result<()> {
        let bus = self
            .buses
            .get_mut(bus_id)
            .ok_or_else(|| anyhow::anyhow!("Bus {:?} not found", bus_id))?;
        bus.color = color;
        Ok(())
    }

    /// Appends a registry effect descriptor to a bus channel.
    pub fn add_effect_to_bus(
        &mut self,
        registry: &mut PluginRegistry,
        bus_id: BusId,
        registry_id: u32,
    ) -> anyhow::Result<(EffectTarget, EffectId, PluginFactory)> {
        let bus = self
            .buses
            .get_mut(bus_id)
            .ok_or_else(|| anyhow::anyhow!("Bus {:?} not found", bus_id))?;

        let (effect_factory, effect_name, effect_id) =
            bus.channel.add_effect(registry, registry_id)?;

        tracing::info!(
            "Effect {} (registry_id={}) added to bus {:?}",
            effect_name,
            registry_id,
            bus_id
        );

        Ok((EffectTarget::Bus(bus_id), effect_id, effect_factory))
    }

    /// Removes a bus effect and all sends aimed at its sidechain.
    pub fn remove_effect_from_bus(
        &mut self,
        bus_id: BusId,
        effect_id: EffectId,
    ) -> anyhow::Result<()> {
        let bus = self
            .buses
            .get_mut(bus_id)
            .ok_or_else(|| anyhow::anyhow!("Bus {:?} not found", bus_id))?;

        bus.channel.remove_effect(effect_id)?;

        self.remove_routing_for_sidechain(SidechainRoute::BusEffect(bus_id, effect_id));

        Ok(())
    }

    // =========================================================================
    // Routing Management
    // =========================================================================

    fn ensure_graph_node(&mut self, node: RoutingNode) -> GraphNodeId {
        if node == RoutingNode::Master {
            return self.master_node_id;
        }
        self.graph_nodes
            .iter()
            .find_map(|(id, stored)| (*stored == node).then_some(id))
            .unwrap_or_else(|| self.graph_nodes.insert(node))
    }

    fn register_connection_nodes(&mut self, connection: &RoutingConnection) {
        self.ensure_graph_node(connection.source);
        self.ensure_graph_node(connection.destination);
    }

    /// Resolves a stable graph-node key to its semantic routing node.
    pub fn graph_node(&self, id: GraphNodeId) -> Option<RoutingNode> {
        self.graph_nodes.get(id).copied()
    }

    /// Finds the stable graph-node key assigned to a semantic routing node.
    pub fn graph_node_id(&self, node: RoutingNode) -> Option<GraphNodeId> {
        self.graph_nodes
            .iter()
            .find_map(|(id, stored)| (*stored == node).then_some(id))
    }

    /// Validates and inserts a unique acyclic routing connection.
    ///
    /// Master and sidechain nodes cannot be sources, tracks cannot be destinations, sidechains
    /// require send connections with live owners, and any connection creating feedback is rejected.
    pub fn add_routing(
        &mut self,
        connection: RoutingConnection,
        tracks: &SlotMap<TrackId, AudioTrack>,
    ) -> anyhow::Result<()> {
        if connection.source == RoutingNode::Master {
            return Err(anyhow::anyhow!("Master cannot be a routing source"));
        }
        if matches!(connection.destination, RoutingNode::Track(_)) {
            return Err(anyhow::anyhow!("Tracks cannot be routing destinations"));
        }
        if matches!(connection.source, RoutingNode::PluginSidechain(_)) {
            return Err(anyhow::anyhow!(
                "A sidechain slot cannot be a routing source"
            ));
        }
        // Sidechain taps are always sends — there's no "main output" concept
        // for a sidechain slot; it just sums whatever's routed to it.
        if matches!(connection.destination, RoutingNode::PluginSidechain(_)) && !connection.is_send
        {
            return Err(anyhow::anyhow!(
                "Sidechain routing must be a send (is_send = true)"
            ));
        }
        // Sidechain destination must actually resolve to something real.
        if let RoutingNode::PluginSidechain(route) = connection.destination {
            if route.owner_node(tracks).is_none() {
                return Err(anyhow::anyhow!(
                    "Sidechain route does not resolve to a live owner"
                ));
            }
        }

        self.register_connection_nodes(&connection);

        let exists = self.routing.iter().any(|c| {
            c.source == connection.source
                && c.destination == connection.destination
                && c.is_send == connection.is_send
        });
        if exists {
            return Err(anyhow::anyhow!("Routing connection already exists"));
        }

        self.routing.push(connection.clone());
        if self.has_routing_cycle(tracks) {
            self.routing.pop();
            return Err(anyhow::anyhow!("Routing would create a cycle"));
        }

        Ok(())
    }

    /// Remove a routing connection
    pub fn remove_routing(
        &mut self,
        source: RoutingNode,
        destination: RoutingNode,
        is_send: bool,
    ) -> anyhow::Result<()> {
        let original_len = self.routing.len();
        self.routing.retain(|c| {
            !(c.source == source && c.destination == destination && c.is_send == is_send)
        });

        if self.routing.len() == original_len {
            return Err(anyhow::anyhow!("Routing connection not found"));
        }

        Ok(())
    }

    /// Check if the routing graph has a cycle using DFS
    pub fn has_routing_cycle(&self, tracks: &SlotMap<TrackId, AudioTrack>) -> bool {
        let mut adj: HashMap<RoutingNode, Vec<RoutingNode>> = HashMap::new();

        // Seed every real node so isolated nodes are still visited.
        let all_nodes = self
            .channels
            .keys()
            .map(RoutingNode::Track)
            .chain(self.buses.keys().map(RoutingNode::Bus))
            .chain(once(RoutingNode::Master));
        for n in all_nodes {
            adj.entry(n).or_default();
        }

        for conn in self.routing.iter() {
            // Resolve PluginSidechain destinations down to the concrete node
            // that must be processed before the sidechain data is readable.
            let dest = match conn.destination {
                RoutingNode::PluginSidechain(route) => route.owner_node(tracks),
                other => Some(other),
            };
            // A source that is itself a PluginSidechain doesn't make sense
            // (sidechain destinations aren't audio sources) — skip defensively.
            let src = match conn.source {
                RoutingNode::PluginSidechain(_) => None,
                other => Some(other),
            };

            if let (Some(src), Some(dst)) = (src, dest) {
                adj.entry(src).or_default().push(dst);
            }
        }

        let mut visited = HashSet::new();
        let mut rec_stack = HashSet::new();

        for &node in adj.keys().collect::<Vec<_>>() {
            if !visited.contains(&node) && find_cycle(node, &adj, &mut visited, &mut rec_stack) {
                return true;
            }
        }

        false
    }

    /// Get topologically sorted routing order for audio thread processing.
    /// Sidechain dependencies are folded in: a node with an unresolved
    /// sidechain source isn't "ready" until that source is scheduled.
    pub fn get_routing_order(&self, tracks: &SlotMap<TrackId, AudioTrack>) -> Vec<RoutingNode> {
        let all_nodes: Vec<RoutingNode> = self
            .channels
            .keys()
            .map(RoutingNode::Track)
            .chain(self.buses.keys().map(RoutingNode::Bus))
            .chain(once(RoutingNode::Master))
            .collect();

        let mut in_degree: HashMap<RoutingNode, usize> = HashMap::new();
        let mut adj: HashMap<RoutingNode, Vec<RoutingNode>> = HashMap::new();
        for &n in &all_nodes {
            in_degree.insert(n, 0);
            adj.insert(n, Vec::new());
        }

        for conn in self.routing.iter() {
            let dest = match conn.destination {
                RoutingNode::PluginSidechain(route) => route.owner_node(tracks),
                other => Some(other),
            };
            let src = match conn.source {
                RoutingNode::PluginSidechain(_) => None,
                other => Some(other),
            };

            if let (Some(src), Some(dst)) = (src, dest) {
                // Guard against nodes referenced only via routing but not
                // seeded above (shouldn't happen, but keeps this infallible).
                adj.entry(src).or_default().push(dst);
                *in_degree.entry(dst).or_insert(0) += 1;
            }
        }

        // Kahn's algorithm over the unified graph. Tracks with in-degree 0
        // naturally come first, same as before, but now a track that is the
        // *target* of a sidechain route correctly waits on its source.
        let mut queue: Vec<RoutingNode> = in_degree
            .iter()
            .filter(|(_, deg)| **deg == 0)
            .map(|(&n, _)| n)
            .collect();

        let mut order = Vec::with_capacity(all_nodes.len());
        while let Some(node) = queue.pop() {
            order.push(node);
            if let Some(neighbors) = adj.get(&node) {
                for &neighbor in neighbors {
                    if let Some(deg) = in_degree.get_mut(&neighbor) {
                        *deg -= 1;
                        if *deg == 0 {
                            queue.push(neighbor);
                        }
                    }
                }
            }
        }

        order
    }

    /// Auto-route a track to master (used when creating new tracks)
    pub fn add_track_default_routing(&mut self, track_id: TrackId) {
        // Check if track already has any routing
        let has_routing = self
            .routing
            .iter()
            .any(|c| c.source == RoutingNode::Track(track_id));

        if !has_routing {
            let connection =
                RoutingConnection::new(RoutingNode::Track(track_id), RoutingNode::Master);
            self.register_connection_nodes(&connection);
            self.routing.push(connection);
        }
    }

    /// Remove all routing for a track (used when deleting tracks).
    /// This includes:
    ///   - connections where the track is the source (its own audio going somewhere)
    ///   - connections targeting a sidechain slot on an effect that lives on this track
    ///   - connections targeting a sidechain slot on this track's generator (if any)
    ///
    /// Must be called with the track's data still present in `tracks` (i.e. before
    /// it's removed from `ApplicationState.tracks`), since it needs to read the
    /// track's generator id to resolve the last case.
    pub fn remove_track_routing(
        &mut self,
        track_id: TrackId,
        tracks: &SlotMap<TrackId, AudioTrack>,
    ) {
        let generator_id = tracks
            .get(track_id)
            .and_then(|t| t.generator.as_ref())
            .map(|g| g.id);

        self.routing.retain(|c| {
            let is_source = c.source == RoutingNode::Track(track_id);

            let is_effect_dest = matches!(
                c.destination,
                RoutingNode::PluginSidechain(SidechainRoute::TrackEffect(t, _)) if t == track_id
            );

            let is_generator_dest = generator_id.is_some_and(|gid| {
                matches!(
                    c.destination,
                    RoutingNode::PluginSidechain(SidechainRoute::Generator(g)) if g == gid
                )
            });

            !(is_source || is_effect_dest || is_generator_dest)
        });

        self.graph_nodes.detach_unless(|_, node| {
            let is_track = *node == RoutingNode::Track(track_id);
            let is_track_effect = matches!(
                node,
                RoutingNode::PluginSidechain(SidechainRoute::TrackEffect(t, _))
                    if *t == track_id
            );
            let is_generator = generator_id.is_some_and(|generator_id| {
                matches!(
                    node,
                    RoutingNode::PluginSidechain(SidechainRoute::Generator(g))
                        if *g == generator_id
                )
            });
            !(is_track || is_track_effect || is_generator)
        });
    }

    /// Replaces a source's main route or one matching send while preserving acyclic routing.
    ///
    /// If validation or cycle detection fails, the prior matching connection is restored.
    pub fn update_routing(
        &mut self,
        connection: RoutingConnection,
        tracks: &SlotMap<TrackId, AudioTrack>,
    ) -> anyhow::Result<Box<[RoutingConnection]>> {
        if connection.source == RoutingNode::Master {
            return Err(anyhow::anyhow!("Master cannot be a routing source"));
        }
        if matches!(connection.destination, RoutingNode::Track(_)) {
            return Err(anyhow::anyhow!("Tracks cannot be routing destinations"));
        }
        if matches!(connection.source, RoutingNode::PluginSidechain(_)) {
            return Err(anyhow::anyhow!(
                "A sidechain slot cannot be a routing source"
            ));
        }
        if matches!(connection.destination, RoutingNode::PluginSidechain(_)) && !connection.is_send
        {
            return Err(anyhow::anyhow!(
                "Sidechain routing must be a send (is_send = true)"
            ));
        }
        if let RoutingNode::PluginSidechain(route) = connection.destination {
            if route.owner_node(tracks).is_none() {
                return Err(anyhow::anyhow!(
                    "Sidechain route does not resolve to a live owner"
                ));
            }
        }

        self.register_connection_nodes(&connection);

        let mut backed_up_connections = Vec::new();

        if !connection.is_send {
            self.routing.retain(|c| {
                if c.source == connection.source && !c.is_send {
                    backed_up_connections.push(c.clone());
                    false
                } else {
                    true
                }
            });
        } else {
            self.routing.retain(|c| {
                if c.source == connection.source
                    && c.destination == connection.destination
                    && c.is_send
                {
                    backed_up_connections.push(c.clone());
                    false
                } else {
                    true
                }
            });
        }

        self.routing.push(connection.clone());

        if self.has_routing_cycle(tracks) {
            self.routing.pop();
            self.routing.extend(backed_up_connections);
            return Err(anyhow::anyhow!("Routing would create a feedback cycle"));
        }

        Ok(self.routing.to_vec().into_boxed_slice())
    }

    /// Remove all routing connections that target a specific sidechain slot.
    fn remove_routing_for_sidechain(&mut self, route: SidechainRoute) {
        let node = RoutingNode::PluginSidechain(route);
        self.routing.retain(|c| c.destination != node);
        if let Some(node_id) = self.graph_node_id(node) {
            self.graph_nodes.detach(node_id);
        }
    }

    /// Borrows the channel identified by a track, bus, or master target.
    pub fn get_mixer_channel_from_target(
        &self,
        target: MixerChannelTarget,
    ) -> Option<&MixerChannel> {
        match target {
            MixerChannelTarget::Track(track_id) => self
                .channels
                .get(track_id)
                .map(|track_channel| &track_channel.channel),
            MixerChannelTarget::Bus(bus_id) => self
                .buses
                .get(bus_id)
                .map(|bus_channel| &bus_channel.channel),
            MixerChannelTarget::Master => Some(&self.master_bus),
        }
    }

    /// Mutably borrows the channel identified by a track, bus, or master target.
    pub fn get_mixer_channel_from_target_mut(
        &mut self,
        target: MixerChannelTarget,
    ) -> Option<&mut MixerChannel> {
        match target {
            MixerChannelTarget::Track(track_id) => self
                .channels
                .get_mut(track_id)
                .map(|track_channel| &mut track_channel.channel),
            MixerChannelTarget::Bus(bus_id) => self
                .buses
                .get_mut(bus_id)
                .map(|bus_channel| &mut bus_channel.channel),
            MixerChannelTarget::Master => Some(&mut self.master_bus),
        }
    }
}

impl ApplicationState {
    /// Get the mixer of a track ID
    pub fn get_mixer_from_track(&self, track_id: &TrackId) -> Option<TrackMixerChannel> {
        // check if the track exists
        if self.tracks.get(*track_id).is_none() {
            return None;
        }

        self.mixer.channels.get(*track_id).cloned()
    }

    /// Get the entire mixer state
    pub fn get_mixer_state(&self) -> &MixerState {
        return &self.mixer;
    }

    /// Borrows a mixer channel through the project's mixer state.
    pub fn get_mixer_channel_from_target(
        &self,
        target: MixerChannelTarget,
    ) -> Option<&MixerChannel> {
        self.mixer.get_mixer_channel_from_target(target)
    }

    /// Mutably borrows a mixer channel through the project's mixer state.
    pub fn get_mixer_channel_from_target_mut(
        &mut self,
        target: MixerChannelTarget,
    ) -> Option<&mut MixerChannel> {
        self.mixer.get_mixer_channel_from_target_mut(target)
    }

    /// Mutably borrows the plugin a generator or effect slot holds.
    pub fn plugin_instance_mut(&mut self, target: PluginTarget) -> Option<&mut PluginInstance> {
        let (channel, effect_id) = match target {
            PluginTarget::Generator(id) => {
                let GeneratorInstanceType::Plugin(plugin) =
                    &mut self.generator_pool.get_mut(id)?.instance_type;
                return Some(plugin);
            }
            PluginTarget::TrackEffect(track_id, effect_id) => {
                (MixerChannelTarget::Track(track_id), effect_id)
            }
            PluginTarget::BusEffect(bus_id, effect_id) => {
                (MixerChannelTarget::Bus(bus_id), effect_id)
            }
            PluginTarget::MasterEffect(effect_id) => (MixerChannelTarget::Master, effect_id),
        };
        let channel = self.get_mixer_channel_from_target_mut(channel)?;
        Some(&mut channel.effects.get_mut(effect_id)?.instance)
    }
}
/// Helper to find cycle using DFS over the full RoutingNode graph
fn find_cycle(
    node: RoutingNode,
    adj: &HashMap<RoutingNode, Vec<RoutingNode>>,
    visited: &mut HashSet<RoutingNode>,
    rec_stack: &mut HashSet<RoutingNode>,
) -> bool {
    visited.insert(node);
    rec_stack.insert(node);

    if let Some(neighbors) = adj.get(&node) {
        for &neighbor in neighbors {
            if !visited.contains(&neighbor) {
                if find_cycle(neighbor, adj, visited, rec_stack) {
                    return true;
                }
            } else if rec_stack.contains(&neighbor) {
                return true;
            }
        }
    }

    rec_stack.remove(&node);
    false
}

fn find_track_hosting_generator(
    tracks: &SlotMap<TrackId, AudioTrack>,
    generator_id: GeneratorId,
) -> Option<TrackId> {
    tracks
        .iter()
        .find(|(_, track)| {
            track
                .generator
                .as_ref()
                .is_some_and(|g| g.id == generator_id)
        })
        .map(|(id, _)| id)
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "round-trip fixtures fail immediately when serialization breaks"
)]
mod tests {
    use super::*;

    #[test]
    fn bus_saved_without_color_loads_grey() {
        let legacy = (
            BusId::from(0),
            GraphNodeId::default(),
            "Legacy".to_string(),
            MixerChannel::default(),
        );
        let bytes = rmp_serde::to_vec(&legacy).expect("serialize legacy bus");

        let bus: BusMixerChannel = rmp_serde::from_slice(&bytes).expect("deserialize legacy bus");

        assert_eq!(bus.name, "Legacy");
        assert_eq!(bus.color, default_bus_color());
    }

    #[test]
    fn bus_color_round_trips() {
        let mut bus = BusMixerChannel::new(BusId::from(0), "Drums");
        assert_eq!(bus.color, default_bus_color());
        bus.color = Color::new_from_rgb(0xFF, 0x8A, 0x65);

        let bytes = rmp_serde::to_vec(&bus).expect("serialize bus");
        let decoded: BusMixerChannel = rmp_serde::from_slice(&bytes).expect("deserialize bus");

        assert_eq!(decoded.color, bus.color);
    }

    #[test]
    fn routing_saved_without_tap_loads_post_fader() {
        let legacy = (
            RoutingNode::Bus(BusId::from(1)),
            RoutingNode::Master,
            0.5_f32,
            true,
        );
        let bytes = rmp_serde::to_vec(&legacy).expect("serialize legacy routing");

        let connection: RoutingConnection =
            rmp_serde::from_slice(&bytes).expect("deserialize legacy routing");

        assert_eq!(connection.destination, RoutingNode::Master);
        assert!(connection.is_send);
        assert_eq!(connection.tap, RoutingTap::PostFader);
    }

    #[test]
    fn pre_fader_sidechain_routing_round_trips() {
        let mut connection = RoutingConnection::new_send(
            RoutingNode::Bus(BusId::from(1)),
            RoutingNode::PluginSidechain(SidechainRoute::MasterEffect(EffectId::from(3))),
            Linear::new(0.75),
        );
        connection.tap = RoutingTap::PreFader;

        let bytes = rmp_serde::to_vec(&connection).expect("serialize routing");
        let decoded: RoutingConnection =
            rmp_serde::from_slice(&bytes).expect("deserialize routing");

        assert_eq!(decoded.destination, connection.destination);
        assert_eq!(decoded.tap, RoutingTap::PreFader);
    }
}
