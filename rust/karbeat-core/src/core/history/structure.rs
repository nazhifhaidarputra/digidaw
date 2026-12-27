//! What history keeps of changed tracks, generators, and mixer channels.
//!
//! The settings of built-in plugins live in the audio engine and reach the project only when it is
//! saved, so records of these entries never hold plugin state unless the plugin itself was added
//! or removed.

use std::mem::{replace, swap, take};

use karbeat_utils::{audio::Db, color::Color};

use super::{
    EngineSync, HistoryError, PluginSync,
    actions::PoolSwap,
    parts::{InParts, Other, PartsSwap},
};
use crate::{
    core::project::{
        ApplicationState, AudioTrack, BusMixerChannel, EffectInstance, EffectTarget,
        GeneratorInstance, GeneratorInstanceType, MixerChannel, MixerState, RoutingConnection,
        RoutingNode, TrackMixerChannel,
    },
    shared::id::{BusId, EffectId, GeneratorId, GraphNodeId, TrackGroupId, TrackId},
};

fn generator_name(generator: &mut GeneratorInstance) -> &mut Option<String> {
    let GeneratorInstanceType::Plugin(plugin) = &mut generator.instance_type;
    &mut plugin.display_name
}

/// A changed track.
#[derive(Debug)]
pub(super) struct TrackParts {
    /// The track, without its generator when that is the same on both sides.
    track: AudioTrack,
    /// Name of the generator both sides have.
    generator_name: Option<Option<String>>,
}

impl TrackParts {
    /// The group the track is in on the other side.
    pub(super) fn group(&self) -> Option<TrackGroupId> {
        self.track.group
    }
}

impl InParts for AudioTrack {
    type Parts = TrackParts;

    fn changed_parts(mut before: Self, now: &Self) -> Option<TrackParts> {
        let same_generator = before.generator.as_ref().map(|generator| generator.id)
            == now.generator.as_ref().map(|generator| generator.id);
        let generator_name = if same_generator {
            before
                .generator
                .take()
                .map(|mut generator| generator_name(&mut generator).take())
        } else {
            None
        };
        Some(TrackParts {
            track: before,
            generator_name,
        })
    }

    fn swap_parts(&mut self, parts: &mut TrackParts) -> Result<(), HistoryError> {
        swap(self, &mut parts.track);
        if let Some(name) = &mut parts.generator_name {
            // The generator stays with the project.
            let mut generator = parts
                .track
                .generator
                .take()
                .ok_or(HistoryError::missing("Generator"))?;
            swap(generator_name(&mut generator), name);
            self.generator = Some(generator);
        }
        Ok(())
    }
}

impl InParts for GeneratorInstance {
    /// Its display name.
    type Parts = Option<String>;

    fn changed_parts(mut before: Self, now: &Self) -> Option<Option<String>> {
        let GeneratorInstanceType::Plugin(plugin) = &now.instance_type;
        let name = generator_name(&mut before).take();
        (name != plugin.display_name).then_some(name)
    }

    fn swap_parts(&mut self, parts: &mut Option<String>) -> Result<(), HistoryError> {
        swap(generator_name(self), parts);
        Ok(())
    }
}

/// Fader, pan, and switches of a channel.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ChannelValues {
    volume: Db<f32>,
    pan: f32,
    mute: bool,
    solo: bool,
    inverted_phase: bool,
}

impl ChannelValues {
    fn of(channel: &MixerChannel) -> Self {
        Self {
            volume: channel.volume.get_base(),
            pan: channel.pan.get_base(),
            mute: channel.mute,
            solo: channel.solo,
            inverted_phase: channel.inverted_phase,
        }
    }

    fn swap(&mut self, channel: &mut MixerChannel) {
        let other = replace(self, Self::of(channel));
        channel.volume.set_base(other.volume);
        channel.pan.set_base(other.pan);
        channel.mute = other.mute;
        channel.solo = other.solo;
        channel.inverted_phase = other.inverted_phase;
    }
}

/// Host settings of one effect slot.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SlotValues {
    bypass: bool,
    mix: f32,
}

impl SlotValues {
    fn of(effect: &EffectInstance) -> Self {
        Self {
            bypass: effect.instance.bypass,
            mix: effect.instance.mix.get_base(),
        }
    }

    fn swap(&mut self, effect: &mut EffectInstance) {
        let other = replace(self, Self::of(effect));
        effect.instance.bypass = other.bypass;
        effect.instance.mix.set_base(other.mix);
    }
}

/// Effects added, removed, or moved in a chain.
#[derive(Debug)]
struct ChainChange {
    /// The chain on the other side of the edit.
    order: Vec<EffectId>,
    /// Effects only the other side has.
    absent: Vec<EffectInstance>,
}

/// A changed mixer channel.
#[derive(Debug, Default)]
pub(super) struct ChannelChange {
    values: Option<ChannelValues>,
    slots: Vec<(EffectId, SlotValues)>,
    chain: Option<ChainChange>,
}

impl ChannelChange {
    fn new(before: &MixerChannel, now: &MixerChannel) -> Option<Self> {
        let values = ChannelValues::of(before);
        let slots: Vec<_> = before
            .effects
            .iter()
            .filter_map(|effect| {
                let slot = SlotValues::of(effect);
                let now = now.effects.get(effect.id)?;
                (slot != SlotValues::of(now)).then_some((effect.id, slot))
            })
            .collect();
        let order: Vec<EffectId> = before.effects.iter().map(|effect| effect.id).collect();
        let moved = !order
            .iter()
            .copied()
            .eq(now.effects.iter().map(|effect| effect.id));
        let chain = moved.then(|| ChainChange {
            order,
            absent: before
                .effects
                .iter()
                .filter(|effect| now.effects.get(effect.id).is_none())
                .cloned()
                .collect(),
        });

        let change = Self {
            values: (values != ChannelValues::of(now)).then_some(values),
            slots,
            chain,
        };
        (!change.is_empty()).then_some(change)
    }

    fn is_empty(&self) -> bool {
        self.values.is_none() && self.slots.is_empty() && self.chain.is_none()
    }

    fn swap(&mut self, channel: &mut MixerChannel) -> Result<(), HistoryError> {
        if let Some(values) = &mut self.values {
            values.swap(channel);
        }
        for (id, slot) in &mut self.slots {
            let effect = channel
                .effects
                .get_mut(*id)
                .ok_or(HistoryError::missing("Effect"))?;
            slot.swap(effect);
        }
        if let Some(chain) = &mut self.chain {
            channel
                .effects
                .exchange(&mut chain.order, &mut chain.absent)?;
        }
        Ok(())
    }

    /// Adds the values only `later` changed.
    fn absorb(&mut self, later: &Self) {
        self.values = self.values.or(later.values);
        for (id, slot) in &later.slots {
            if !self.slots.iter().any(|(kept, _)| kept == id) {
                self.slots.push((*id, *slot));
            }
        }
    }

    fn push_sync(&self, target: EffectTarget, now: &MixerChannel, plugins: &mut Vec<PluginSync>) {
        if let Some(chain) = &self.chain {
            chain.push_sync(target, now, plugins);
        }
        for (id, other) in &self.slots {
            let Some(slot) = now.effects.get(*id).map(SlotValues::of) else {
                continue;
            };
            if slot.bypass != other.bypass {
                plugins.push(PluginSync::SetEffectBypass {
                    target,
                    effect_id: *id,
                    bypass: slot.bypass,
                });
            }
            if slot.mix != other.mix {
                plugins.push(PluginSync::SetEffectMix {
                    target,
                    effect_id: *id,
                });
            }
        }
        if self.values.is_some() {
            plugins.push(PluginSync::SetChannelValues(target));
        }
    }
}

impl ChainChange {
    fn push_sync(&self, target: EffectTarget, now: &MixerChannel, plugins: &mut Vec<PluginSync>) {
        plugins.extend(self.absent.iter().map(|effect| PluginSync::RemoveEffect {
            target,
            effect_id: effect.id,
        }));

        // Effects both sides have, moved from their old order to the new one.
        let mut order: Vec<EffectId> = self
            .order
            .iter()
            .copied()
            .filter(|id| now.effects.get(*id).is_some())
            .collect();
        let goal: Vec<EffectId> = now
            .effects
            .iter()
            .map(|effect| effect.id)
            .filter(|id| self.order.contains(id))
            .collect();
        while let Some((first, (&dragged, &wanted))) = order
            .iter()
            .zip(&goal)
            .enumerate()
            .find(|(_, (id, goal))| id != goal)
        {
            let (id, position) = next_move(&order, &goal, first, dragged, wanted);
            order.retain(|other| *other != id);
            order.insert(position.min(order.len()), id);
            plugins.push(PluginSync::MoveEffect {
                target,
                effect_id: id,
                position,
            });
        }

        plugins.extend(
            now.effects
                .iter()
                .filter(|effect| !self.order.contains(&effect.id))
                .map(|effect| PluginSync::InstallEffect {
                    target,
                    effect_id: effect.id,
                }),
        );
    }
}

/// The move that brings `order` closer to `goal`, which first differ at `first`: the effect that
/// was `dragged` away from there when that alone explains the difference, else the one `wanted`
/// there.
fn next_move(
    order: &[EffectId],
    goal: &[EffectId],
    first: usize,
    dragged: EffectId,
    wanted: EffectId,
) -> (EffectId, usize) {
    let position = goal.iter().position(|id| *id == dragged).unwrap_or(first);
    let mut moved = order.to_vec();
    moved.remove(first);
    moved.insert(position.min(moved.len()), dragged);
    if moved == goal {
        (dragged, position)
    } else {
        (wanted, first)
    }
}

/// A changed track channel: its name and controls.
impl InParts for TrackMixerChannel {
    type Parts = (String, ChannelChange);

    fn changed_parts(before: Self, now: &Self) -> Option<Self::Parts> {
        let change = ChannelChange::new(&before.channel, &now.channel);
        (change.is_some() || before.name != now.name)
            .then(|| (before.name, change.unwrap_or_default()))
    }

    fn swap_parts(&mut self, (name, change): &mut Self::Parts) -> Result<(), HistoryError> {
        swap(&mut self.name, name);
        change.swap(&mut self.channel)
    }
}

/// A changed bus: its name, color, and controls.
impl InParts for BusMixerChannel {
    type Parts = (String, Color, ChannelChange);

    fn changed_parts(before: Self, now: &Self) -> Option<Self::Parts> {
        let change = ChannelChange::new(&before.channel, &now.channel);
        (change.is_some() || before.name != now.name || before.color != now.color)
            .then(|| (before.name, before.color, change.unwrap_or_default()))
    }

    fn swap_parts(&mut self, (name, color, change): &mut Self::Parts) -> Result<(), HistoryError> {
        swap(&mut self.name, name);
        swap(&mut self.color, color);
        change.swap(&mut self.channel)
    }
}

/// What an edit changed in the mixer.
#[derive(Debug)]
pub(super) struct MixerChange {
    channels: Vec<(TrackId, Other<TrackMixerChannel>)>,
    buses: PartsSwap<BusId, BusMixerChannel>,
    master: Option<ChannelChange>,
    routing: Option<Vec<RoutingConnection>>,
    graph_nodes: PoolSwap<GraphNodeId, RoutingNode>,
}

impl MixerChange {
    pub(super) fn start_recording(mixer: &mut MixerState) {
        let MixerState {
            channels,
            master_bus,
            buses,
            routing,
            graph_nodes,
            // Given out once, when the project is created.
            master_node_id: _,
        } = mixer;
        channels.start_recording();
        master_bus.start_recording();
        buses.start_recording();
        routing.start_recording();
        graph_nodes.start_recording();
    }

    pub(super) fn stop_recording(mixer: &mut MixerState) -> Self {
        Self {
            channels: mixer
                .channels
                .stop_recording()
                .into_iter()
                .filter_map(|(id, before)| Some((id, Other::new(before, mixer.channels.get(id))?)))
                .collect(),
            buses: PartsSwap::stop_recording(&mut mixer.buses),
            master: mixer
                .master_bus
                .stop_recording()
                .and_then(|before| ChannelChange::new(&before, &mixer.master_bus)),
            routing: mixer.routing.stop_recording().map(|before| *before),
            graph_nodes: PoolSwap::from_entries(mixer.graph_nodes.stop_recording()),
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.channels.is_empty()
            && self.buses.is_empty()
            && self.master.is_none()
            && self.routing.is_none()
            && self.graph_nodes.is_empty()
    }

    pub(super) fn swap(&mut self, mixer: &mut MixerState) -> Result<(), HistoryError> {
        for (id, other) in &mut self.channels {
            let channels = mixer.channels.unrecorded();
            match other {
                Other::Whole(other) => {
                    let now = channels.remove(*id).map(Box::new);
                    if let Some(channel) = replace(other, now) {
                        channels.insert(*id, *channel);
                    }
                }
                Other::Parts(parts) => channels
                    .get_mut(*id)
                    .ok_or(HistoryError::missing("Mixer channel"))?
                    .swap_parts(parts)?,
            }
        }
        self.buses.swap(&mut mixer.buses, "Bus")?;
        if let Some(master) = &mut self.master {
            master.swap(mixer.master_bus.unrecorded())?;
        }
        if let Some(routing) = &mut self.routing {
            swap(mixer.routing.unrecorded(), routing);
        }
        self.graph_nodes
            .swap(&mut mixer.graph_nodes, "Routing node")
    }

    /// Whether only faders, switches, and slot settings changed.
    pub(super) fn only_values(&self) -> bool {
        let track_values = |other: &Other<TrackMixerChannel>| matches!(other, Other::Parts((_, change)) if change.chain.is_none());
        self.channels.iter().all(|(_, other)| track_values(other))
            && self.buses.is_empty()
            && self
                .master
                .as_ref()
                .is_none_or(|change| change.chain.is_none())
            && self.routing.is_none()
            && self.graph_nodes.is_empty()
    }

    /// Adds what `later` changed besides. Both must be [`Self::only_values`].
    pub(super) fn absorb(&mut self, later: Self) {
        for (id, later) in later.channels {
            let kept = self.channels.iter_mut().find(|(kept, _)| *kept == id);
            match (kept, later) {
                (Some((_, Other::Parts((_, change)))), Other::Parts((_, later))) => {
                    change.absorb(&later);
                }
                (Some(_), _) => {}
                (None, later) => self.channels.push((id, later)),
            }
        }
        match (&mut self.master, later.master) {
            (Some(change), Some(later)) => change.absorb(&later),
            (master, later) => *master = master.take().or(later),
        }
    }

    pub(super) fn sync(&self, mixer: &MixerState) -> EngineSync {
        let mut removed = Vec::new();
        let mut plugins = Vec::new();
        for id in self.buses.whole_keys() {
            if !mixer.buses.contains_key(id) {
                removed.push(PluginSync::RemoveBus(id));
            }
        }

        for (id, other) in &self.channels {
            let target = EffectTarget::Track(*id);
            let now = mixer.channels.get(*id).map(|channel| &channel.channel);
            match other {
                Other::Parts((_, change)) => {
                    if let Some(now) = now {
                        change.push_sync(target, now, &mut plugins);
                    }
                }
                Other::Whole(Some(other)) => {
                    removed.extend(other.channel.effects.iter().map(|effect| {
                        PluginSync::RemoveEffect {
                            target,
                            effect_id: effect.id,
                        }
                    }));
                }
                Other::Whole(None) => push_channel(target, now, &mut plugins),
            }
        }
        for (id, other) in self.buses.entries() {
            let target = EffectTarget::Bus(id);
            let now = mixer.buses.get(id).map(|bus| &bus.channel);
            match other {
                Other::Parts((_, _, change)) => {
                    if let Some(now) = now {
                        change.push_sync(target, now, &mut plugins);
                    }
                }
                Other::Whole(Some(_)) => {}
                Other::Whole(None) => {
                    plugins.push(PluginSync::AddBus(id));
                    push_channel(target, now, &mut plugins);
                }
            }
        }
        if let Some(change) = &self.master {
            change.push_sync(EffectTarget::Master, &mixer.master_bus, &mut plugins);
        }

        removed.append(&mut plugins);
        let mut sync = EngineSync {
            plugins: removed,
            ..EngineSync::none()
        };
        let buses_differ = self.buses.whole_keys().next().is_some();
        if self.routing.is_some() || buses_differ {
            sync.merge(EngineSync::routing());
        }
        sync
    }
}

/// Everything the engine needs of a channel that is new to it.
fn push_channel(
    target: EffectTarget,
    channel: Option<&MixerChannel>,
    plugins: &mut Vec<PluginSync>,
) {
    let Some(channel) = channel else {
        return;
    };
    plugins.extend(
        channel
            .effects
            .iter()
            .map(|effect| PluginSync::InstallEffect {
                target,
                effect_id: effect.id,
            }),
    );
    if ChannelValues::of(channel) != ChannelValues::of(&MixerChannel::default()) {
        plugins.push(PluginSync::SetChannelValues(target));
    }
}

/// Engine changes that mirror which generators exist now.
pub(super) fn generator_sync(
    generators: &PartsSwap<GeneratorId, GeneratorInstance>,
    app: &ApplicationState,
) -> EngineSync {
    let mut plugins = Vec::new();
    let mut installed = Vec::new();
    for generator_id in generators.whole_keys() {
        let owner = app.tracks.values().find(|track| {
            track
                .generator
                .as_ref()
                .is_some_and(|generator| generator.id == generator_id)
        });
        match owner {
            Some(track) if app.generator_pool.contains_key(generator_id) => {
                installed.push(PluginSync::InstallGenerator {
                    generator_id,
                    track_id: track.id,
                });
            }
            _ => plugins.push(PluginSync::RemoveGenerator { generator_id }),
        }
    }
    plugins.append(&mut installed);
    EngineSync {
        plugins: take(&mut plugins),
        ..EngineSync::none()
    }
}
