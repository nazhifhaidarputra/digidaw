//! Edits that record their own reverse.

use std::{
    any::Any,
    convert::Infallible,
    mem::swap,
    ops::{Deref, DerefMut},
    sync::Arc,
};

use super::{
    EngineSync, HistoryAction, HistoryError, ModulationSync, PluginSync,
    actions::PoolSwap,
    parts::{Other, PartsSwap},
    structure::{MixerChange, generator_sync},
};
use crate::{
    core::project::{
        ApplicationState, AudioTrack, AudioWaveform, AutomationLane, Clip, GeneratorInstance,
        ModulationLinkForOrderedLaneView, ModulationSource, Pattern, PluginTarget, ProjectMetadata,
        TimelineState, TrackGroup, TransportState,
    },
    shared::id::{
        AudioSourceId, AutomationId, ClipId, GeneratorId, ModulationId, ModulationLinkId,
        PatternId, TrackGroupId, TrackId,
    },
};

/// What identifies a drag: steps recorded shortly after each other with the same key become one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MergeKey {
    label: &'static str,
    item: u64,
}

/// The project while it is being changed by [`ApplicationState::edit`].
///
/// Reads and writes like the project itself. Everything written through it is recorded.
#[derive(Debug)]
pub struct Edit<'a> {
    app: &'a mut ApplicationState,
    parts: Vec<EditPart>,
    sync: EngineSync,
}

impl Deref for Edit<'_> {
    type Target = ApplicationState;

    fn deref(&self) -> &ApplicationState {
        self.app
    }
}

impl DerefMut for Edit<'_> {
    fn deref_mut(&mut self) -> &mut ApplicationState {
        self.app
    }
}

impl Edit<'_> {
    /// Runs an action that knows its own reverse, in place of recording what it touches. For
    /// edits that move the whole arrangement, where a copy of every entry would be wasteful.
    pub fn apply(&mut self, mut action: impl HistoryAction) -> Result<(), HistoryError> {
        self.finish_part();
        let result = action.redo(self.app);
        self.app.start_recording();
        self.sync.merge(result?);
        self.parts.push(EditPart::Action(Box::new(action)));
        Ok(())
    }

    /// Turns what was recorded so far into a part of the step.
    fn finish_part(&mut self) {
        let change = self.app.stop_recording();
        if !change.is_empty() {
            self.sync.merge(change.sync(self.app));
            self.parts.push(EditPart::Change(Box::new(change)));
        }
    }
}

/// Result of a successful [`ApplicationState::edit`].
#[derive(Debug)]
pub struct Edited<T> {
    /// What the edit returned.
    pub value: T,
    /// The step to record, or `None` when the project is as it was.
    pub step: Option<RecordedEdit>,
    /// What the audio engine must republish.
    pub sync: EngineSync,
}

impl ApplicationState {
    /// Runs `edit` as one undoable step.
    ///
    /// Its reverse is taken from what it changed, so an edit cannot forget to record something.
    /// When it fails, everything it changed is put back and nothing is recorded.
    pub fn edit<T>(
        &mut self,
        label: &'static str,
        edit: impl FnOnce(&mut Edit<'_>) -> anyhow::Result<T>,
    ) -> anyhow::Result<Edited<T>> {
        self.edit_with_key(label, None, edit)
    }

    /// Like [`Self::edit`], for edits that cannot fail.
    pub fn edit_always<T>(
        &mut self,
        label: &'static str,
        edit: impl FnOnce(&mut Edit<'_>) -> T,
    ) -> Edited<T> {
        let Ok(edited) =
            self.edit_with_key(label, None, |running| Ok::<T, Infallible>(edit(running)));
        edited
    }

    /// Like [`Self::edit`], for edits repeated while dragging a control. Edits with the same
    /// `label` and `item` shortly after each other become one step.
    pub fn edit_dragged<T>(
        &mut self,
        label: &'static str,
        item: u64,
        edit: impl FnOnce(&mut Edit<'_>) -> anyhow::Result<T>,
    ) -> anyhow::Result<Edited<T>> {
        self.edit_with_key(label, Some(MergeKey { label, item }), edit)
    }

    fn edit_with_key<T, E>(
        &mut self,
        label: &'static str,
        merge_key: Option<MergeKey>,
        edit: impl FnOnce(&mut Edit<'_>) -> Result<T, E>,
    ) -> Result<Edited<T>, E> {
        self.start_recording();
        let mut running = Edit {
            app: self,
            parts: Vec::new(),
            sync: EngineSync::none(),
        };
        let result = edit(&mut running);
        running.finish_part();

        let Edit { parts, sync, .. } = running;
        let mut step = RecordedEdit {
            label,
            merge_key,
            parts,
        };
        match result {
            Ok(value) => Ok(Edited {
                value,
                step: (!step.parts.is_empty()).then_some(step),
                sync,
            }),
            Err(error) => {
                // Nothing changed since the parts were recorded, so this only fails when an
                // action's own reverse is wrong.
                if let Err(rollback) = step.undo(self) {
                    tracing::error!("Could not undo the failed edit {label}: {rollback}");
                }
                Err(error)
            }
        }
    }

    fn start_recording(&mut self) {
        let recorded = self.recorded_parts();
        recorded.metadata.start_recording();
        recorded.transport.start_recording();
        recorded.timeline.start_recording();
        recorded.patterns.start_recording();
        recorded.sources.start_recording();
        recorded.tracks.start_recording();
        recorded.track_groups.start_recording();
        recorded.generators.start_recording();
        MixerChange::start_recording(recorded.mixer);
        recorded.clips.start_recording();
        recorded.lanes.start_recording();
        recorded.modulation_sources.start_recording();
        recorded.modulation_links.start_recording();
    }

    fn stop_recording(&mut self) -> ProjectChange {
        let recorded = self.recorded_parts();
        ProjectChange {
            metadata: recorded.metadata.stop_recording(),
            transport: recorded.transport.stop_recording(),
            timeline: recorded.timeline.stop_recording(),
            patterns: PartsSwap::stop_recording(recorded.patterns),
            sources: PartsSwap::stop_recording(recorded.sources),
            tracks: PartsSwap::stop_recording(recorded.tracks),
            groups: PoolSwap::from_entries(recorded.track_groups.stop_recording()),
            generators: PartsSwap::stop_recording(recorded.generators),
            mixer: MixerChange::stop_recording(recorded.mixer),
            clips: PoolSwap::from_entries(recorded.clips.stop_recording()),
            automation: AutomationChange {
                lanes: PoolSwap::from_entries(recorded.lanes.stop_recording()),
                sources: PoolSwap::from_entries(recorded.modulation_sources.stop_recording()),
                links: PoolSwap::from_entries(recorded.modulation_links.stop_recording()),
            },
        }
    }
}

/// What one edit changed, as it is on the other side of the edit.
#[derive(Debug)]
struct ProjectChange {
    metadata: Option<Box<ProjectMetadata>>,
    transport: Option<Box<TransportState>>,
    timeline: Option<Box<TimelineState>>,
    patterns: PartsSwap<PatternId, Pattern>,
    sources: PartsSwap<AudioSourceId, Arc<AudioWaveform>>,
    tracks: PartsSwap<TrackId, AudioTrack>,
    groups: PoolSwap<TrackGroupId, TrackGroup>,
    generators: PartsSwap<GeneratorId, GeneratorInstance>,
    mixer: MixerChange,
    clips: PoolSwap<ClipId, Clip>,
    automation: AutomationChange,
}

#[derive(Debug)]
struct AutomationChange {
    lanes: PoolSwap<AutomationId, AutomationLane>,
    sources: PoolSwap<ModulationId, ModulationSource>,
    links: PoolSwap<ModulationLinkId, ModulationLinkForOrderedLaneView>,
}

fn swap_value<T>(value: &mut T, other: &mut Option<Box<T>>) {
    if let Some(other) = other {
        swap(value, other);
    }
}

impl ProjectChange {
    fn is_empty(&self) -> bool {
        let Self {
            metadata,
            transport,
            timeline,
            patterns,
            sources,
            tracks,
            groups,
            generators,
            mixer,
            clips,
            automation,
        } = self;
        metadata.is_none()
            && transport.is_none()
            && timeline.is_none()
            && patterns.is_empty()
            && sources.is_empty()
            && tracks.is_empty()
            && groups.is_empty()
            && generators.is_empty()
            && mixer.is_empty()
            && clips.is_empty()
            && automation.is_empty()
    }

    /// Exchanges the changed values with the project. Doing it twice changes nothing.
    fn swap(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        let project = app.recorded_parts();
        swap_value(project.metadata.unrecorded(), &mut self.metadata);
        swap_value(project.transport.unrecorded(), &mut self.transport);
        swap_value(project.timeline.unrecorded(), &mut self.timeline);
        self.patterns.swap(project.patterns, "Pattern")?;
        self.sources.swap(project.sources, "Audio source")?;
        self.clips.swap(project.clips, "Clip")?;
        self.tracks.swap(project.tracks, "Track")?;
        self.groups.swap(project.track_groups, "Track group")?;
        self.generators.swap(project.generators, "Generator")?;
        self.mixer.swap(project.mixer)?;
        self.automation
            .sources
            .swap(project.modulation_sources, "Modulation source")?;
        self.automation
            .lanes
            .swap(project.lanes, "Automation lane")?;
        self.automation
            .links
            .swap(project.modulation_links, "Modulation link")?;
        Ok(self.sync(app))
    }

    /// What the audio engine must republish now that this change was made or swapped.
    fn sync(&self, app: &ApplicationState) -> EngineSync {
        let mut sync = generator_sync(&self.generators, app);
        sync.merge(self.mixer.sync(&app.mixer));
        sync.merge(self.group_switches_sync(app));
        let removed: Vec<PluginTarget> = sync
            .plugins
            .iter()
            .filter_map(|change| match *change {
                PluginSync::RemoveEffect { target, effect_id } => Some(target.effect(effect_id)),
                _ => None,
            })
            .collect();
        sync.merge(self.automation.sync(app, &removed));
        if self
            .transport
            .as_ref()
            .is_some_and(|other| other.bpm != app.transport.bpm)
        {
            sync.merge(EngineSync::tempo());
        }
        if let Some(other) = &self.timeline {
            if other.loop_region != app.timeline.loop_region {
                sync.merge(EngineSync::loop_region());
            }
            if other.punch_region != app.timeline.punch_region {
                sync.merge(EngineSync::punch_region());
            }
        }

        for (id, other) in self.sources.entries() {
            sync.merge(match other {
                Other::Parts(_) => EngineSync::source(id),
                // Added and removed audio sources only reach the engine with a full graph.
                Other::Whole(_) => EngineSync::full_graph(),
            });
        }
        if !self.patterns.is_empty() || !self.tracks.is_empty() || !self.clips.is_empty() {
            sync.merge(EngineSync::track_graph());
        }
        sync
    }

    /// Mute and solo of the tracks whose group changed them. A track that came back counts, since
    /// its own switches do not tell that its group is muted.
    fn group_switches_sync(&self, app: &ApplicationState) -> EngineSync {
        let switched: Vec<TrackGroupId> = self
            .groups
            .entries()
            .filter(|(id, other)| {
                other.map(TrackGroup::switches)
                    != app.track_groups.get(*id).map(TrackGroup::switches)
            })
            .map(|(id, _)| id)
            .collect();
        let moved: Vec<TrackId> = self
            .tracks
            .entries()
            .filter(|(id, other)| match other {
                Other::Parts(parts) => {
                    app.tracks.get(*id).and_then(|track| track.group) != parts.group()
                }
                Other::Whole(_) => app
                    .tracks
                    .get(*id)
                    .is_some_and(|track| track.group.is_some()),
            })
            .map(|(id, _)| id)
            .collect();

        EngineSync {
            plugins: app
                .tracks
                .iter()
                .filter(|(id, track)| {
                    moved.contains(id) || track.group.is_some_and(|group| switched.contains(&group))
                })
                .map(|(id, _)| PluginSync::SetGroupSwitches(id))
                .collect(),
            ..EngineSync::none()
        }
    }

    /// Like [`Self::swap`], for undo and redo. Tracks that come or go replace the whole graph.
    fn revert(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        let mut sync = self.swap(app)?;
        if self.tracks.whole_keys().next().is_some() {
            sync.merge(EngineSync::full_graph());
        }
        Ok(sync)
    }

    /// Whether this change holds the whole of every value it changed, so [`Self::absorb`] can
    /// add a later one to it. The other records describe a difference to the version right after
    /// them.
    fn holds_whole_values(&self) -> bool {
        self.patterns.is_empty()
            && self.sources.is_empty()
            && self.tracks.is_empty()
            && self.generators.is_empty()
            && self.mixer.only_values()
    }

    /// Adds what `later`, made right after this change, changed besides. Afterwards undoing this
    /// change undoes both. Both must hold whole values.
    fn absorb(&mut self, later: ProjectChange) {
        let ProjectChange {
            metadata,
            transport,
            timeline,
            patterns: _,
            sources: _,
            tracks: _,
            groups,
            generators: _,
            mixer,
            clips,
            automation,
        } = later;
        self.metadata = self.metadata.take().or(metadata);
        self.transport = self.transport.take().or(transport);
        self.timeline = self.timeline.take().or(timeline);
        self.mixer.absorb(mixer);
        self.clips.absorb(clips);
        self.groups.absorb(groups);
        self.automation.lanes.absorb(automation.lanes);
        self.automation.sources.absorb(automation.sources);
        self.automation.links.absorb(automation.links);
    }
}

impl AutomationChange {
    fn is_empty(&self) -> bool {
        self.lanes.is_empty() && self.sources.is_empty() && self.links.is_empty()
    }

    /// `removed` holds the effects this edit took away.
    fn sync(&self, app: &ApplicationState, removed: &[PluginTarget]) -> EngineSync {
        // Removing an effect in the engine removes what modulates it, in the same block.
        let goes_with_plugin = |link: &ModulationLinkForOrderedLaneView| {
            link.prop
                .target
                .as_plugin_target()
                .is_some_and(|target| removed.contains(&target))
        };
        let covered: Vec<ModulationId> = self
            .links
            .entries()
            .filter_map(|(id, other)| other.filter(|_| !app.modulation_links.contains_key(id)))
            .filter(|link| goes_with_plugin(link))
            .map(|link| link.prop.source_id)
            .collect();
        let covered_lanes: Vec<AutomationId> = self
            .sources
            .entries()
            .filter(|(id, _)| covered.contains(id))
            .filter_map(|(_, other)| match other {
                Some(ModulationSource::Automation { lane_id }) => Some(*lane_id),
                _ => None,
            })
            .collect();

        let mut modulation = Vec::new();
        let mut added = Vec::new();
        for (id, other) in self.links.entries() {
            let now = app.modulation_links.get(id);
            // Their place in the list only matters to the UI.
            if let (Some(other), Some(now)) = (other, now)
                && other.prop == now.prop
            {
                continue;
            }
            if other.is_some_and(|other| now.is_some() || !goes_with_plugin(other)) {
                modulation.push(ModulationSync::RemoveLink(id));
            }
            if now.is_some() {
                added.push(ModulationSync::AddLink(id));
            }
        }
        for (id, other) in self.sources.entries() {
            let is_lane = matches!(other, Some(ModulationSource::Automation { .. }));
            if app.modulation_sources.contains_key(id) {
                // Sources go before the links that use them.
                added.insert(0, ModulationSync::AddSource(id));
            } else if !(is_lane && covered.contains(&id)) {
                modulation.push(ModulationSync::RemoveSource(id));
            }
        }
        for id in self.lanes.keys() {
            if !app.automation_pool.contains_key(id) && !covered_lanes.contains(&id) {
                modulation.push(ModulationSync::RemoveLane(id));
            }
        }
        modulation.append(&mut added);

        let mut sync = EngineSync {
            modulation,
            ..EngineSync::none()
        };
        for id in self.lanes.keys() {
            if app.automation_pool.contains_key(id) {
                sync.merge(EngineSync::lane(id));
            }
        }
        sync
    }
}

#[derive(Debug)]
enum EditPart {
    Change(Box<ProjectChange>),
    Action(Box<dyn HistoryAction>),
}

/// One undoable step made by [`ApplicationState::edit`].
#[derive(Debug)]
pub struct RecordedEdit {
    label: &'static str,
    merge_key: Option<MergeKey>,
    /// In the order they were made.
    parts: Vec<EditPart>,
}

impl HistoryAction for RecordedEdit {
    fn undo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        let mut sync = EngineSync::none();
        for part in self.parts.iter_mut().rev() {
            sync.merge(match part {
                EditPart::Change(change) => change.revert(app)?,
                EditPart::Action(action) => action.undo(app)?,
            });
        }
        Ok(sync)
    }

    fn redo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        let mut sync = EngineSync::none();
        for part in &mut self.parts {
            sync.merge(match part {
                EditPart::Change(change) => change.revert(app)?,
                EditPart::Action(action) => action.redo(app)?,
            });
        }
        Ok(sync)
    }

    fn label(&self) -> &'static str {
        self.label
    }

    fn merge(&mut self, next: &mut dyn Any) -> bool {
        let Some(next) = next.downcast_mut::<Self>() else {
            return false;
        };
        if self.merge_key.is_none() || self.merge_key != next.merge_key {
            return false;
        }
        for later in next.parts.drain(..) {
            match (self.parts.last_mut(), later) {
                (Some(EditPart::Change(change)), EditPart::Change(later))
                    if change.holds_whole_values() && later.holds_whole_values() =>
                {
                    change.absorb(*later);
                }
                (_, later) => self.parts.push(later),
            }
        }
        true
    }
}
