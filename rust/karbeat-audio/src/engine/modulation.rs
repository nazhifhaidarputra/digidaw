use hashbrown::{HashMap, HashSet};
use karbeat_host::retire::Retiree;
use karbeat_plugin_api::types::ParamChange;

use crate::{
    event::PluginTarget,
    render_state::{AudioAutomationLane, AudioGraphState},
};
use karbeat_core::{
    core::project::{AutomationTarget, MasterAutomationTarget, ModulationLink, ModulationSource},
    shared::{AutomationId, ModulationId, constants::f64::PPQ},
};
use std::f32::consts::TAU;

#[derive(Clone)]
pub struct LiveLfo {
    pub rate_hz: f32,
    pub phase: f32,
}

#[derive(Clone)]
pub enum LiveModulationSource {
    LFO(LiveLfo),
    Automation { lane_id: AutomationId },
    PeakController { source: PluginTarget },
}

impl LiveModulationSource {
    pub fn from_project(source: &ModulationSource) -> Self {
        match source {
            ModulationSource::LFO { rate_hz } => Self::LFO(LiveLfo {
                rate_hz: *rate_hz,
                phase: 0.0,
            }),
            ModulationSource::Automation { lane_id } => Self::Automation { lane_id: *lane_id },
            ModulationSource::PeakController { source } => Self::PeakController { source: *source },
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct ModulationState {
    pub active_sources: HashMap<ModulationId, (LiveModulationSource, f32)>,
    pub active_links: Vec<ModulationLink>,
    pub suspended_targets: HashSet<AutomationTarget>,
    pub block_param_changes: HashMap<PluginTarget, Vec<ParamChange>>,
    pub target_accumulators: HashMap<AutomationTarget, (Option<f32>, f32)>,
    pub peak_updates: Vec<(ModulationId, f32)>,
}

impl ModulationState {
    pub fn for_export(&self) -> Self {
        let mut state = self.clone();
        state.block_param_changes.clear();
        state.target_accumulators.clear();
        state.peak_updates.clear();
        state
    }

    pub fn add_source(&mut self, id: ModulationId, source: &ModulationSource) {
        self.active_sources
            .insert(id, (LiveModulationSource::from_project(source), 0.0));
    }

    pub fn replace_from_graph(&mut self, graph: &AudioGraphState) {
        self.active_sources.clear();
        self.active_links.clear();
        self.suspended_targets.clear();
        self.block_param_changes.clear();
        self.target_accumulators.clear();
        self.peak_updates.clear();

        for (&id, source) in &graph.modulation_sources {
            self.add_source(id, source);
        }
        self.active_links
            .extend(graph.modulation_links.values().cloned());
    }

    pub fn set_source_output(&mut self, id: ModulationId, value: f32) {
        if let Some((_, output)) = self.active_sources.get_mut(&id) {
            *output = value;
        }
    }

    pub fn evaluate(
        &mut self,
        buffer_size: usize,
        bpm: f32,
        sample_rate: u32,
        playhead_samples: u32,
        automation_lanes: &HashMap<AutomationId, Retiree<AudioAutomationLane>>,
        accumulators: &mut HashMap<AutomationTarget, (Option<f32>, f32)>,
    ) {
        accumulators.clear();
        if bpm <= 0.0 {
            return;
        }

        let sample_rate = sample_rate as f32;
        let samples_per_tick = (60.0 / bpm) * sample_rate / PPQ as f32;
        let current_tick = (playhead_samples as f64 / samples_per_tick as f64) as u32;

        for (source, output) in self.active_sources.values_mut() {
            match source {
                LiveModulationSource::LFO(lfo) => {
                    let phase_increment = lfo.rate_hz * buffer_size as f32 / sample_rate;
                    lfo.phase = (lfo.phase + phase_increment).fract();
                    *output = (lfo.phase * TAU).sin();
                }
                LiveModulationSource::Automation { lane_id } => {
                    if let Some(lane) = automation_lanes.get(lane_id) {
                        *output = lane.value_at_ticks(current_tick) as f32;
                    }
                }
                LiveModulationSource::PeakController { .. } => {}
            }
        }

        for link in &self.active_links {
            // A target the user changed by hand ignores every source until the transport
            // resets, not just timeline automation lanes.
            if self.suspended_targets.contains(&link.target) {
                continue;
            }
            if let Some((source, output)) = self.active_sources.get(&link.source_id) {
                let entry = accumulators
                    .entry(link.target.clone())
                    .or_insert((None, 0.0));
                match source {
                    LiveModulationSource::Automation { .. } => entry.0 = Some(*output),
                    _ => entry.1 += output * link.depth,
                }
            }
        }
    }

    /// Whether a link drives the project tempo: one from an enabled automation lane, or from
    /// another modulation source. A disabled lane leaves the tempo to the project.
    /// Allocation-free and real-time safe.
    pub fn drives_tempo(
        &self,
        automation_lanes: &HashMap<AutomationId, Retiree<AudioAutomationLane>>,
    ) -> bool {
        self.active_links.iter().any(|link| {
            if !is_tempo_target(&link.target) || self.suspended_targets.contains(&link.target) {
                return false;
            }
            match self.active_sources.get(&link.source_id) {
                Some((LiveModulationSource::Automation { lane_id }, _)) => automation_lanes
                    .get(lane_id)
                    .is_some_and(|lane| lane.enabled),
                Some(_) => true,
                None => false,
            }
        })
    }

    /// Normalized value at `tick` of the enabled automation lane that drives the tempo, if
    /// one does. Allocation-free and real-time safe.
    pub fn tempo_lane_value(
        &self,
        automation_lanes: &HashMap<AutomationId, Retiree<AudioAutomationLane>>,
        tick: u32,
    ) -> Option<f32> {
        self.active_links
            .iter()
            .filter(|link| {
                is_tempo_target(&link.target) && !self.suspended_targets.contains(&link.target)
            })
            .find_map(|link| match self.active_sources.get(&link.source_id) {
                Some((LiveModulationSource::Automation { lane_id }, _)) => automation_lanes
                    .get(lane_id)
                    .filter(|lane| lane.enabled)
                    .map(|lane| lane.value_at_ticks(tick) as f32),
                _ => None,
            })
    }

    pub fn base_value(&self, target: &AutomationTarget) -> f32 {
        self.active_links
            .iter()
            .find(|link| link.target == *target)
            .map(|link| link.base_value)
            .unwrap_or(0.0)
    }
}

/// Whether `target` is the project tempo.
pub(super) fn is_tempo_target(target: &AutomationTarget) -> bool {
    matches!(
        target,
        AutomationTarget::Master(MasterAutomationTarget::TempoBpm)
    )
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::float_cmp,
    reason = "fixtures are deterministic and lane values exact"
)]
mod tests {
    use super::*;
    use karbeat_core::core::project::{AutomationLane, MixerChannelParamTarget};
    use karbeat_host::retire::Owner;
    use karbeat_utils::types::NormalizedF64;

    const TEMPO: AutomationTarget = AutomationTarget::Master(MasterAutomationTarget::TempoBpm);

    type Lanes = HashMap<AutomationId, Retiree<AudioAutomationLane>>;

    /// Modulation with one source linked to `target`, and the lanes it may read.
    fn linked(source: ModulationSource, target: AutomationTarget) -> ModulationState {
        let mut state = ModulationState::default();
        let source_id = ModulationId::from_u64(1);
        state.add_source(source_id, &source);
        state.active_links.push(ModulationLink {
            id: Default::default(),
            source_id,
            target,
            depth: 1.0,
            base_value: 0.5,
        });
        state
    }

    fn lanes(enabled: bool, value: f64) -> Lanes {
        let mut lane =
            AutomationLane::new(AutomationId::from_u64(7), "Tempo", NormalizedF64::new(0.0));
        lane.enabled = enabled;
        lane.add_point(karbeat_core::core::project::AutomationPoint::new(
            0,
            NormalizedF64::new(value),
        ));
        let mut lanes = Lanes::new();
        lanes.insert(
            AutomationId::from_u64(7),
            Retiree::new(Owner::AnyThread, lane.into()),
        );
        lanes
    }

    fn tempo_lane() -> ModulationState {
        linked(
            ModulationSource::Automation {
                lane_id: AutomationId::from_u64(7),
            },
            TEMPO,
        )
    }

    #[test]
    fn an_enabled_lane_drives_the_tempo() {
        let state = tempo_lane();
        let lanes = lanes(true, 0.25);
        assert!(state.drives_tempo(&lanes));
        assert_eq!(state.tempo_lane_value(&lanes, 0), Some(0.25));
    }

    #[test]
    fn a_disabled_lane_does_not_drive_the_tempo() {
        let state = tempo_lane();
        let lanes = lanes(false, 0.25);
        assert!(!state.drives_tempo(&lanes));
        assert_eq!(state.tempo_lane_value(&lanes, 0), None);
    }

    #[test]
    fn a_link_to_a_missing_lane_or_source_does_not_drive_the_tempo() {
        let state = tempo_lane();
        assert!(!state.drives_tempo(&Lanes::new()));
        assert_eq!(state.tempo_lane_value(&Lanes::new(), 0), None);

        let mut state = tempo_lane();
        state.active_sources.clear();
        assert!(!state.drives_tempo(&lanes(true, 0.25)));
    }

    #[test]
    fn a_suspended_tempo_is_not_driven() {
        let mut state = tempo_lane();
        state.suspended_targets.insert(TEMPO);
        let lanes = lanes(true, 0.25);
        assert!(!state.drives_tempo(&lanes));
        assert_eq!(state.tempo_lane_value(&lanes, 0), None);
    }

    #[test]
    fn other_sources_drive_the_tempo_without_a_lane_value() {
        let state = linked(ModulationSource::LFO { rate_hz: 2.0 }, TEMPO);
        assert!(state.drives_tempo(&Lanes::new()));
        assert_eq!(state.tempo_lane_value(&Lanes::new(), 0), None);
    }

    #[test]
    fn lanes_on_other_targets_leave_the_tempo_alone() {
        let state = linked(
            ModulationSource::Automation {
                lane_id: AutomationId::from_u64(7),
            },
            AutomationTarget::Master(MasterAutomationTarget::MixerChannel(
                MixerChannelParamTarget::Volume,
            )),
        );
        let lanes = lanes(true, 0.25);
        assert!(!state.drives_tempo(&lanes));
        assert_eq!(state.tempo_lane_value(&lanes, 0), None);
        assert!(
            state
                .active_links
                .iter()
                .all(|link| !is_tempo_target(&link.target))
        );
        assert!(is_tempo_target(&TEMPO));
    }
}
