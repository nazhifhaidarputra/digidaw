use anyhow::anyhow;
use hashbrown::HashSet;
use karbeat_utils::types::{BipolarF64, NormalizedF64};
use serde::{Deserialize, Serialize};

use crate::{
    core::project::{
        ApplicationState, AutomationCurveType, AutomationLane, AutomationPoint, BezierHandles,
        MasterAutomationTarget, PluginTarget, automation::AutomationTarget, detach_unless,
    },
    shared::{AutomationId, BusId, GeneratorId, ModulationId, ModulationLinkId, TrackId},
};

/// Automation and modulation state removed together with a plugin instance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemovedModulations {
    /// Automation lanes that only drove the removed plugin.
    pub automation_lanes: Vec<AutomationId>,
    /// Automation sources owned by those lanes.
    pub modulation_sources: Vec<ModulationId>,
    /// Every link whose target belonged to the removed plugin.
    pub modulation_links: Vec<ModulationLinkId>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
/// Runtime-ready description of a modulation source already paired with its destination.
pub enum ModulationEvent {
    /// Driven by the audio output of a specific plugin (e.g., Peak Controller)
    PeakController {
        /// Plugin whose output amplitude drives the modulation.
        source: PluginTarget,
        /// Parameter receiving the modulation.
        target: AutomationTarget,
        /// Bipolar amount applied around the base value.
        depth: f32,
        /// Center value before modulation is applied.
        base_value: f32,
    },
    /// Driven by a timeline automation lane
    Automation {
        /// Timeline lane sampled by the engine.
        lane_id: AutomationId,
        /// Parameter receiving lane values.
        target: AutomationTarget,
    },
    /// Driven by a mathematical oscillator (LFO)
    LFO {
        /// Oscillator frequency in cycles per second.
        rate_hz: f32,
        /// Bipolar oscillator amount around the base value.
        depth: f32,
        /// Center value before oscillator modulation.
        base_value: f32,
        /// Parameter receiving oscillator values.
        target: AutomationTarget,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
/// Persisted generator of modulation values, independent of any destination link.
pub enum ModulationSource {
    /// Envelope follower driven by a plugin's output.
    PeakController {
        /// Plugin providing the analyzed signal.
        source: PluginTarget,
    },
    /// Values sampled from a project automation lane.
    Automation {
        /// Referenced automation lane.
        lane_id: AutomationId,
    },
    /// Host-generated low-frequency oscillator.
    LFO {
        /// Oscillator frequency in cycles per second.
        rate_hz: f32,
    },
    // Future: Envelope, MacroKnob, StepSequencer, etc.
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
/// Persisted connection from one modulation source to one automation target.
pub struct ModulationLink {
    /// Stable identity of this connection.
    pub id: ModulationLinkId,
    /// Source producing modulation values.
    pub source_id: ModulationId,
    /// Parameter receiving modulation.
    pub target: AutomationTarget,
    /// Signed modulation amount, conventionally in the range -1.0 to 1.0.
    pub depth: f32,
    /// Center value around which modulation is applied.
    pub base_value: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
/// Modulation link paired with its ordering inside the target's UI group.
pub struct ModulationLinkForOrderedLaneView {
    /// Zero-based position among links displayed for the same target drawer.
    pub order_idx: usize,
    /// Persisted routing properties.
    pub prop: ModulationLink,
}

impl ModulationEvent {
    /// Returns the destination parameter shared by every event kind.
    pub fn target(&self) -> &AutomationTarget {
        match self {
            ModulationEvent::PeakController { target, .. } => target,
            ModulationEvent::Automation { target, .. } => target,
            ModulationEvent::LFO { target, .. } => target,
        }
    }
}

impl ApplicationState {
    /// Whether something drives the project tempo: an enabled automation lane, or another
    /// modulation source, linked to it. Mirrors what the audio engine plays.
    ///
    /// One offline render can only fit one tempo, so while this holds stretched audio follows
    /// the tempo in real time.
    pub fn tempo_is_automated(&self) -> bool {
        let tempo = AutomationTarget::Master(MasterAutomationTarget::TempoBpm);
        self.modulation_links
            .values()
            .filter(|link| link.prop.target == tempo)
            .any(
                |link| match self.modulation_sources.get(link.prop.source_id) {
                    Some(ModulationSource::Automation { lane_id }) => self
                        .automation_pool
                        .get(*lane_id)
                        .is_some_and(|lane| lane.enabled),
                    Some(_) => true,
                    None => false,
                },
            )
    }

    // =========================================================================
    // MODULATION ROUTING (The Generic Master Methods)
    // =========================================================================

    /// Creates a new signal generator (e.g., an LFO)
    pub fn add_modulation_source(&mut self, source: ModulationSource) -> ModulationId {
        self.modulation_sources.insert(source)
    }

    /// Removes a generator AND all cables connected to it
    pub fn remove_modulation_source(&mut self, source_id: ModulationId) {
        self.modulation_sources.detach(source_id);
        // Cascade delete: Remove any cables that were plugged into this source
        detach_unless(&mut self.modulation_links, |_, link| {
            link.prop.source_id != source_id
        });
    }

    /// Connects a Generator to a Parameter
    pub fn link_modulation(
        &mut self,
        source_id: ModulationId,
        target: AutomationTarget,
        depth: f32,
        base_value: f32,
    ) -> anyhow::Result<ModulationLinkId> {
        anyhow::ensure!(
            depth.is_finite() && base_value.is_finite(),
            "Modulation depth and base value must be finite numbers"
        );
        // Ensure the source actually exists
        if !self.modulation_sources.contains_key(source_id) {
            return Err(anyhow::anyhow!("Modulation source not found"));
        }

        // Check if THIS specific source is already linked to THIS specific target.
        if self
            .modulation_links
            .values()
            .any(|l| l.prop.source_id == source_id && l.prop.target == target)
        {
            return Err(anyhow::anyhow!(
                "This source is already linked to this target"
            ));
        }

        let order_idx = self
            .modulation_links
            .values()
            .filter(|l| l.prop.target.belongs_to_same_drawer_as(&target))
            .count();

        let link_id =
            self.modulation_links
                .insert_with_key(|id| ModulationLinkForOrderedLaneView {
                    order_idx,
                    prop: ModulationLink {
                        id,
                        source_id,
                        target,
                        depth,
                        base_value,
                    },
                });
        tracing::info!(
            "Successfully linked source {:?} to target via link2 {:?}",
            source_id,
            link_id
        );

        Ok(link_id)
    }

    /// Change the depth/amount of a specific connection
    pub fn update_link_depth(&mut self, link_id: ModulationLinkId, new_depth: f32) {
        if !new_depth.is_finite() {
            tracing::warn!("Ignoring non-finite modulation depth for link {link_id:?}");
            return;
        }
        if let Some(link) = self.modulation_links.get_mut(link_id) {
            link.prop.depth = new_depth;
        }
    }

    /// Removes a specific connection
    pub fn remove_modulation_link(&mut self, link_id: ModulationLinkId) {
        self.modulation_links.detach(link_id);
    }

    // =========================================================================
    // AUTOMATION POOL MANAGEMENT (Using the Generic Routing)
    // =========================================================================

    /// Add an automation lane to the pool and link it to a target.
    ///
    /// `initial_value` is the target parameter's normalized value; the lane starts with one
    /// point holding it, so adding automation does not move the parameter.
    pub fn add_automation_lane(
        &mut self,
        target: AutomationTarget,
        label: impl Into<String>,
        initial_value: NormalizedF64,
    ) -> anyhow::Result<(AutomationLane, ModulationLinkId)> {
        // === PREVENT DUPLICATES ===
        // Check if this exact target already has an Automation source linked to it.
        let already_automated = self.modulation_links.values().any(|link| {
            if link.prop.target == target {
                // If it's linked to an Automation lane, reject it!
                matches!(
                    self.modulation_sources.get(link.prop.source_id),
                    Some(ModulationSource::Automation { .. })
                )
            } else {
                false
            }
        });

        if already_automated {
            return Err(anyhow::anyhow!(
                "An automation lane already exists for this parameter."
            ));
        }

        // Create the Lane (Pure Data)
        let label = label.into();
        let lane_id = self.automation_pool.insert_with_key(|id| {
            let mut lane = AutomationLane::new(id, label, initial_value);
            lane.add_point(AutomationPoint::new(0, initial_value));
            lane
        });
        let lane = self.automation_pool[lane_id].clone();

        // Create the Source Generator
        let source = ModulationSource::Automation { lane_id };
        let source_id = self.add_modulation_source(source);

        // Connect the Cable (Depth 1.0, Base Value 0.0 for standard 1:1 automation tracking)
        let link_id = self.link_modulation(source_id, target, 1.0, 0.0)?;

        tracing::info!(
            "Added automation lane {:?} mapped via link {:?}",
            lane_id,
            link_id
        );
        Ok((lane, link_id))
    }

    /// Add an automation lane specifically validated for a Track target.
    pub fn add_automation_lane_for_track(
        &mut self,
        track_id: TrackId,
        target: AutomationTarget,
        label: impl Into<String>,
        initial_value: NormalizedF64,
    ) -> anyhow::Result<(AutomationLane, ModulationLinkId)> {
        if !target.references_track(track_id) {
            return Err(anyhow!("Target does not reference the specified track"));
        }
        self.add_automation_lane(target, label, initial_value)
    }

    /// Get all Modulations AND their associated Automation Lanes for a specific Track.
    pub fn get_automation_lanes_for_track(
        &self,
        track_id: TrackId,
    ) -> Vec<(ModulationLinkId, AutomationId, AutomationLane)> {
        let mut lanes: Vec<_> = self
            .modulation_links
            .values()
            .filter_map(|link| {
                if link.prop.target.references_track(track_id) {
                    if let Some(ModulationSource::Automation { lane_id }) =
                        self.modulation_sources.get(link.prop.source_id)
                    {
                        if let Some(lane) = self.automation_pool.get(*lane_id) {
                            return Some((link.order_idx, link.prop.id, *lane_id, lane.clone()));
                        }
                    }
                }
                None
            })
            .collect();

        lanes.sort_by_key(|item| item.0);
        lanes
            .into_iter()
            .map(|item| (item.1, item.2, item.3))
            .collect()
    }

    /// remove automation lane, also remove orphaned modulation source and modulation links which links to this automation lane.
    /// returns all removed data
    pub fn remove_automation_lane(
        &mut self,
        target: AutomationTarget,
    ) -> Option<(
        AutomationId,
        HashSet<ModulationId>,
        HashSet<ModulationLinkId>,
    )> {
        let mut removed_sources = HashSet::new();
        let mut removed_links = HashSet::new();
        let mut main_lane_id = None;

        // Identify all links mapped to this target that are driven by an Automation Lane
        let mut to_remove = Vec::new();
        for (link_id, link) in self.modulation_links.iter() {
            if link.prop.target == target {
                if let Some(ModulationSource::Automation { lane_id }) =
                    self.modulation_sources.get(link.prop.source_id)
                {
                    to_remove.push((link_id, link.prop.source_id, *lane_id));
                }
            }
        }

        // Perform the removals from the application state
        for (link_id, source_id, lane_id) in to_remove {
            if self.modulation_links.detach(link_id).is_some() {
                removed_links.insert(link_id); // HashSet uses insert()
            }
            if self.modulation_sources.detach(source_id).is_some() {
                removed_sources.insert(source_id); // HashSet uses insert()
            }
            if self.automation_pool.detach(lane_id).is_some() {
                // Capture the first lane_id we find to return it
                if main_lane_id.is_none() {
                    main_lane_id = Some(lane_id);
                }
            }
        }

        self.normalize_link_orders_for_target(&target);

        // Map the found lane_id with the collected HashSets, otherwise return None
        main_lane_id.map(|id| (id, removed_sources, removed_links))
    }

    fn normalize_link_orders_for_target(&mut self, target: &AutomationTarget) {
        let mut sibling_links: Vec<_> = self
            .modulation_links
            .values()
            .filter(|link| link.prop.target.belongs_to_same_drawer_as(target))
            .map(|link| (link.order_idx, link.prop.id))
            .collect();
        sibling_links.sort_by_key(|(order_idx, _)| *order_idx);

        for (order_idx, (_, link_id)) in sibling_links.into_iter().enumerate() {
            if let Some(link) = self.modulation_links.get_mut(link_id) {
                link.order_idx = order_idx;
            }
        }
    }

    /// Completely remove all Modulation Links and orphaned Automation Lanes for a Track.
    pub fn remove_modulations_for_track(&mut self, track_id: TrackId) {
        let mut orphaned_lanes = Vec::new();

        detach_unless(&mut self.modulation_links, |_, link| {
            let references = link.prop.target.references_track(track_id);

            if references {
                if let Some(ModulationSource::Automation { lane_id }) =
                    self.modulation_sources.get(link.prop.source_id)
                {
                    orphaned_lanes.push(*lane_id);
                }
            }
            !references // Keep if it does NOT reference the track
        });

        // Clean up the pure data lanes so we don't leak memory
        for lane_id in orphaned_lanes {
            self.automation_pool.detach(lane_id);
        }
    }

    /// Removes modulation links, automation sources, and lanes owned by a generator.
    pub fn remove_modulations_for_generator(&mut self, generator_id: GeneratorId) {
        let mut automation_sources = Vec::new();
        let mut automation_lanes = Vec::new();

        detach_unless(&mut self.modulation_links, |_, link| {
            let references = link.prop.target.references_generator(generator_id);
            if references
                && let Some(ModulationSource::Automation { lane_id }) =
                    self.modulation_sources.get(link.prop.source_id)
            {
                automation_sources.push(link.prop.source_id);
                automation_lanes.push(*lane_id);
            }
            !references
        });

        for source_id in automation_sources {
            self.modulation_sources.detach(source_id);
        }
        for lane_id in automation_lanes {
            self.automation_pool.detach(lane_id);
        }
    }

    /// Removes every modulation link whose target belongs to `plugin`, plus the automation
    /// sources and lanes that drove those links. Other source kinds (LFOs, peak controllers)
    /// may drive several targets, so only their links are removed.
    ///
    /// Infallible, so callers can run it as the final commit step of a removal transaction.
    pub fn remove_modulations_for_plugin(&mut self, plugin: PluginTarget) -> RemovedModulations {
        let owned: Vec<_> = self
            .modulation_links
            .iter()
            .filter(|(_, link)| link.prop.target.as_plugin_target() == Some(plugin))
            .map(|(link_id, link)| (link_id, link.prop.source_id, link.prop.target.clone()))
            .collect();

        let mut removed = RemovedModulations::default();
        for (link_id, source_id, target) in owned {
            if self.modulation_links.detach(link_id).is_some() {
                removed.modulation_links.push(link_id);
            }
            if let Some(&ModulationSource::Automation { lane_id }) =
                self.modulation_sources.get(source_id)
            {
                self.modulation_sources.detach(source_id);
                removed.modulation_sources.push(source_id);
                if self.automation_pool.detach(lane_id).is_some() {
                    removed.automation_lanes.push(lane_id);
                }
            }
            self.normalize_link_orders_for_target(&target);
        }
        removed
    }

    /// Add an automation lane specifically validated for a Bus target.
    pub fn add_automation_lane_for_bus(
        &mut self,
        bus_id: BusId,
        target: AutomationTarget,
        label: impl Into<String>,
        initial_value: NormalizedF64,
    ) -> anyhow::Result<(AutomationLane, ModulationLinkId)> {
        if !target.references_bus(bus_id) {
            return Err(anyhow!("Target does not reference the specified bus"));
        }
        self.add_automation_lane(target, label, initial_value)
    }

    /// Get all Modulations AND their associated Automation Lanes for a specific Bus.
    pub fn get_automation_lanes_for_bus(
        &self,
        bus_id: BusId,
    ) -> Vec<(ModulationLinkId, AutomationId, AutomationLane)> {
        let mut lanes: Vec<_> = self
            .modulation_links
            .values()
            .filter_map(|link| {
                if link.prop.target.references_bus(bus_id) {
                    if let Some(ModulationSource::Automation { lane_id }) =
                        self.modulation_sources.get(link.prop.source_id)
                    {
                        if let Some(lane) = self.automation_pool.get(*lane_id) {
                            return Some((link.order_idx, link.prop.id, *lane_id, lane.clone()));
                        }
                    }
                }
                None
            })
            .collect();

        lanes.sort_by_key(|item| item.0);
        lanes
            .into_iter()
            .map(|item| (item.1, item.2, item.3))
            .collect()
    }

    /// Completely remove all Modulations and orphaned Automation Lanes for a Bus.
    pub fn remove_modulations_for_bus(&mut self, bus_id: BusId) {
        let mut orphaned_lanes = Vec::new();

        detach_unless(&mut self.modulation_links, |_, link| {
            let references = link.prop.target.references_bus(bus_id);
            if references {
                if let Some(ModulationSource::Automation { lane_id }) =
                    self.modulation_sources.get(link.prop.source_id)
                {
                    orphaned_lanes.push(*lane_id);
                }
            }
            !references
        });

        for lane_id in orphaned_lanes {
            self.automation_pool.detach(lane_id);
        }
    }

    /// Add a Host LFO to control a parameter (Example of generic usage)
    pub fn add_lfo_modulation(
        &mut self,
        target: AutomationTarget,
        rate_hz: f32,
        depth: f32,
        base_value: f32,
    ) -> anyhow::Result<ModulationLinkId> {
        let source_id = self.add_modulation_source(ModulationSource::LFO { rate_hz });
        self.link_modulation(source_id, target, depth, base_value)
    }

    // =========================================================================
    // AUTOMATION POINT MANAGEMENT
    // =========================================================================
    /// Inserts a linear point into a lane and returns the updated lane plus its new numeric ID.
    ///
    /// Inside shared automation regions the edit is mirrored into every sibling region.
    pub fn add_automation_point(
        &mut self,
        lane_id: AutomationId,
        time_ticks: u32,
        value: NormalizedF64,
    ) -> anyhow::Result<(AutomationLane, u64)> {
        // AutomationPoint::new applies Linear curve and clamps safely to 0.0..1.0
        let point = AutomationPoint::new(time_ticks, value);
        let point_id = self
            .automation_pool
            .get_mut(lane_id)
            .ok_or_else(|| anyhow!("Automation lane {:?} not found", lane_id))?
            .add_point_mirrored(point)
            .to_u64();
        let lane = &self.automation_pool[lane_id];
        Ok((lane.clone(), point_id))
    }

    /// Removes a point when present and returns the current lane snapshot.
    /// Its mirrors in shared automation regions go with it.
    ///
    /// The current implementation reports an error only when the lane is absent; an unknown point
    /// ID leaves the lane unchanged and still returns success.
    pub fn remove_automation_point(
        &mut self,
        lane_id: AutomationId,
        point_id: u64,
    ) -> anyhow::Result<AutomationLane> {
        let lane = self
            .automation_pool
            .get_mut(lane_id)
            .ok_or_else(|| anyhow!("Automation lane {:?} not found", lane_id))?;

        let _ = lane
            .remove_point_mirrored(point_id)
            .ok_or_else(|| anyhow!("Point ID {} not found in lane {:?}", point_id, lane_id));

        Ok(lane.clone())
    }

    /// Sets whether a lane contributes automation and returns its updated snapshot.
    pub fn set_automation_lane_enabled(
        &mut self,
        lane_id: AutomationId,
        enabled: bool,
    ) -> anyhow::Result<AutomationLane> {
        let lane = self
            .automation_pool
            .get_mut(lane_id)
            .ok_or_else(|| anyhow!("Automation lane {:?} not found", lane_id))?;
        lane.enabled = enabled;
        Ok(lane.clone())
    }

    /// Applies supplied point fields, restores chronological ordering, and returns its new index.
    ///
    /// Inside shared automation regions the edit is mirrored into every sibling region.
    #[allow(
        clippy::too_many_arguments,
        reason = "each optional field is one independently editable point property"
    )]
    pub fn update_automation_point(
        &mut self,
        lane_id: AutomationId,
        point_id: u64,
        time_ticks: Option<u32>,
        value: Option<NormalizedF64>,
        tension: Option<BipolarF64>,
        curve_type: Option<AutomationCurveType>,
        handles: Option<BezierHandles>,
    ) -> anyhow::Result<(AutomationLane, usize)> {
        let lane = self
            .automation_pool
            .get_mut(lane_id)
            .ok_or_else(|| anyhow!("Automation lane {:?} not found", lane_id))?;

        match lane.update_point_mirrored(point_id, time_ticks, value, tension, curve_type, handles)
        {
            Some(new_index) => Ok((lane.clone(), new_index)),
            None => Err(anyhow!(
                "Point ID {} not found in lane {:?}",
                point_id,
                lane_id
            )),
        }
    }

    /// Copies the curve of a lane between two ticks, with times relative to the range start.
    pub fn copy_automation_range(
        &self,
        lane_id: AutomationId,
        start_tick: u32,
        end_tick: u32,
    ) -> anyhow::Result<Vec<AutomationPoint>> {
        self.automation_pool
            .get(lane_id)
            .map(|lane| lane.extract_range(start_tick, end_tick))
            .ok_or_else(|| anyhow!("Automation lane {:?} not found", lane_id))
    }

    /// Removes every point of a lane between two ticks and returns the updated lane.
    ///
    /// Inside shared automation regions the edit is mirrored into every sibling region.
    pub fn delete_automation_range(
        &mut self,
        lane_id: AutomationId,
        start_tick: u32,
        end_tick: u32,
    ) -> anyhow::Result<AutomationLane> {
        let lane = self
            .automation_pool
            .get_mut(lane_id)
            .ok_or_else(|| anyhow!("Automation lane {:?} not found", lane_id))?;
        lane.delete_range_mirrored(start_tick, end_tick);
        Ok(lane.clone())
    }

    /// Pastes a copied curve into a lane and returns the updated lane.
    ///
    /// See [`AutomationLane::paste_points`] for how `length_ticks` and `target_length` are used.
    pub fn paste_automation_points(
        &mut self,
        lane_id: AutomationId,
        at_tick: u32,
        points: &[AutomationPoint],
        length_ticks: u32,
        target_length: Option<u32>,
    ) -> anyhow::Result<AutomationLane> {
        let lane = self
            .automation_pool
            .get_mut(lane_id)
            .ok_or_else(|| anyhow!("Automation lane {:?} not found", lane_id))?;
        lane.paste_points(at_tick, points, length_ticks, target_length);
        Ok(lane.clone())
    }

    /// Finds the parameter a lane automates through its modulation link.
    pub fn automation_lane_target(&self, lane_id: AutomationId) -> Option<&AutomationTarget> {
        self.modulation_links
            .values()
            .find(|link| {
                matches!(
                    self.modulation_sources.get(link.prop.source_id),
                    Some(ModulationSource::Automation { lane_id: id }) if *id == lane_id
                )
            })
            .map(|link| &link.prop.target)
    }

    /// ======================================
    /// Update Modulation Link Order (Drag and Drop UI Support)
    /// Scopes the sorting strictly to the UI accordion/drawer.
    /// ======================================
    pub fn update_link_order(
        &mut self,
        link_id: ModulationLinkId,
        new_idx: usize,
    ) -> anyhow::Result<()> {
        // Find the target to determine which UI drawer we are sorting inside
        let target = self
            .modulation_links
            .get(link_id)
            .map(|l| l.prop.target.clone())
            .ok_or_else(|| anyhow::anyhow!("Link {:?} not found", link_id))?;

        // Gather ALL links that live in this exact same UI drawer
        let mut sibling_links: Vec<_> = self
            .modulation_links
            .values()
            .filter(|l| l.prop.target.belongs_to_same_drawer_as(&target))
            .cloned()
            .collect();

        // Sort them by their current UI order
        sibling_links.sort_by_key(|link| link.order_idx);

        // Find the link's current position among its siblings
        if let Some(current_pos) = sibling_links
            .iter()
            .position(|link| link.prop.id == link_id)
        {
            // Move the link in the sorted vector
            let target_idx = new_idx.min(sibling_links.len().saturating_sub(1));
            let link = sibling_links.remove(current_pos);
            sibling_links.insert(target_idx, link);
        }

        // Write the new sequential indices back to the global HashMap
        for (i, sibling) in sibling_links.iter().enumerate() {
            if let Some(global_link) = self.modulation_links.get_mut(sibling.prop.id) {
                global_link.order_idx = i;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project::{
        AudioTrack, GeneratorInstanceType, MasterAutomationTarget, TrackType,
    };
    use crate::shared::GeneratorId;

    #[test]
    fn new_automation_lane_starts_with_the_initial_value_at_project_start() {
        let mut app = ApplicationState::default();

        let result = app.add_automation_lane(
            AutomationTarget::Master(MasterAutomationTarget::TempoBpm),
            "Tempo",
            NormalizedF64::new(0.5),
        );
        assert!(result.is_ok());
        if let Ok((lane, _)) = result {
            assert_eq!(lane.points.len(), 1);
            if let Some(point) = lane.points.first() {
                assert_eq!(point.time_ticks, 0);
                assert!((point.value.get() - 0.5).abs() < f64::EPSILON);
            }
        }
    }

    #[test]
    fn generator_lanes_share_sequential_drawer_order() {
        let mut app = ApplicationState::default();
        let generator_id = GeneratorId::from_u64(1);
        let targets = [10, 20, 30].map(|param_id| AutomationTarget::Generator {
            generator_id,
            param_id,
        });

        let mut links = Vec::new();
        for target in targets.clone() {
            let result = app.add_automation_lane(target, "Parameter", NormalizedF64::new(0.5));
            assert!(result.is_ok());
            if let Ok((_, link_id)) = result {
                links.push(link_id);
            }
        }

        let orders: Vec<_> = links
            .iter()
            .map(|link_id| app.modulation_links[*link_id].order_idx)
            .collect();
        assert_eq!(orders, vec![0, 1, 2]);

        assert!(app.remove_automation_lane(targets[1].clone()).is_some());
        let mut remaining_orders: Vec<_> = app
            .modulation_links
            .values()
            .map(|link| link.order_idx)
            .collect();
        remaining_orders.sort_unstable();
        assert_eq!(remaining_orders, vec![0, 1]);
    }

    #[test]
    fn disabling_lane_preserves_its_points_source_and_link() {
        let mut app = ApplicationState::default();
        let target = AutomationTarget::Master(MasterAutomationTarget::TempoBpm);
        let result = app.add_automation_lane(target, "Tempo", NormalizedF64::new(0.4));
        assert!(result.is_ok());
        let Ok((lane, link_id)) = result else {
            return;
        };
        let source_id = app.modulation_links[link_id].prop.source_id;

        let updated = app.set_automation_lane_enabled(lane.id, false);
        assert!(updated.is_ok());
        if let Ok(updated) = updated {
            assert!(!updated.enabled);
            assert_eq!(updated.points, lane.points);
        }
        assert!(app.modulation_links.contains_key(link_id));
        assert!(app.modulation_sources.contains_key(source_id));
    }

    #[test]
    fn deleting_generator_track_removes_automation_data() {
        let mut app = ApplicationState::default();
        let generator_id = app.add_generator(GeneratorInstanceType::default());
        let generator = app.generator_pool[generator_id].clone();
        let track_id = app.tracks.insert_with_key(|id| AudioTrack {
            id,
            track_type: TrackType::Midi,
            generator: Some(generator),
            ..Default::default()
        });
        let target = AutomationTarget::Generator {
            generator_id,
            param_id: 10,
        };
        let result = app.add_automation_lane(target, "Cutoff", NormalizedF64::new(0.5));
        assert!(result.is_ok());

        let removal = app.remove_track(track_id);

        assert!(removal.is_ok());
        assert!(!app.generator_pool.contains_key(generator_id));
        assert!(app.modulation_links.is_empty());
        assert!(app.modulation_sources.is_empty());
        assert!(app.automation_pool.is_empty());
    }

    const TEMPO: AutomationTarget = AutomationTarget::Master(MasterAutomationTarget::TempoBpm);

    #[test]
    fn a_project_without_tempo_links_is_not_tempo_automated() {
        assert!(!ApplicationState::default().tempo_is_automated());
    }

    #[test]
    fn an_enabled_tempo_lane_automates_the_tempo_until_disabled_or_removed() {
        let mut app = ApplicationState::default();
        let result = app.add_automation_lane(TEMPO, "Tempo", NormalizedF64::new(0.2));
        assert!(result.is_ok());
        let Ok((lane, _)) = result else {
            return;
        };
        assert!(app.tempo_is_automated());

        assert!(app.set_automation_lane_enabled(lane.id, false).is_ok());
        assert!(!app.tempo_is_automated());
        assert!(app.set_automation_lane_enabled(lane.id, true).is_ok());
        assert!(app.tempo_is_automated());

        assert!(app.remove_automation_lane(TEMPO).is_some());
        assert!(!app.tempo_is_automated());
    }

    #[test]
    fn lanes_on_other_master_targets_leave_the_tempo_alone() {
        let mut app = ApplicationState::default();
        let result = app.add_automation_lane(
            AutomationTarget::Master(MasterAutomationTarget::MixerChannel(
                crate::core::project::MixerChannelParamTarget::Volume,
            )),
            "Volume",
            NormalizedF64::new(0.5),
        );
        assert!(result.is_ok());
        assert!(!app.tempo_is_automated());
    }

    #[test]
    fn other_modulation_sources_on_the_tempo_automate_it() {
        let mut app = ApplicationState::default();
        let source = app.add_modulation_source(ModulationSource::LFO { rate_hz: 1.0 });
        assert!(app.link_modulation(source, TEMPO, 0.5, 0.5).is_ok());
        assert!(app.tempo_is_automated());

        app.remove_modulation_source(source);
        assert!(!app.tempo_is_automated());
    }

    #[test]
    fn a_tempo_link_to_a_missing_source_or_lane_does_not_automate() {
        let mut app = ApplicationState::default();
        let result = app.add_automation_lane(TEMPO, "Tempo", NormalizedF64::new(0.2));
        assert!(result.is_ok());
        let Ok((lane, link)) = result else {
            return;
        };
        let Some(source) = app
            .modulation_links
            .get(link)
            .map(|link| link.prop.source_id)
        else {
            return;
        };

        app.automation_pool.detach(lane.id);
        assert!(!app.tempo_is_automated());

        app.modulation_sources.detach(source);
        assert!(!app.tempo_is_automated());
    }
}
