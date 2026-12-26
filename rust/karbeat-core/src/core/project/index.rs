use std::{cmp::Ordering, mem::replace, path::PathBuf, sync::Arc};

use anyhow::anyhow;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use super::clip::Clip;
pub use super::clipboard::ClipboardContent;
pub use super::generator::GeneratorInstance;
pub use super::plugin::AudioPlugin;
use super::track::audio_waveform::SourceTrim;
pub use super::track::{AudioTrack, TrackGroup, audio_waveform::AudioWaveform, midi::Pattern};
pub use super::transport::TransportState;

use crate::core::project::{
    automation::AutomationLane, mixer::MixerState, session::SessionState, timeline::TimelineState,
};
use crate::core::{
    file_manager::cache::{SESSIONS_FOLDER, SessionDir},
    project::{
        CoverArtError, CoverImage, GainEnvelope, ModulationLinkForOrderedLaneView,
        ModulationSource, Pool, Tracked,
    },
};

pub use crate::shared::*;

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
/// Complete serializable project model plus non-persisted session state.
pub struct ApplicationState {
    // Things store inside ApplicationState
    // - Project Metadata
    // - Mixer
    // - Tracks timeline
    // - Settings
    //
    // - File explorer to access resources
    // - Audio related stuff (device, source, playback etc)
    /// Project title, authorship, format version, and descriptive metadata.
    pub metadata: Tracked<ProjectMetadata>,
    /// Mixer channels, buses, effects, and routing graph.
    pub mixer: MixerState,
    /// Persisted tempo and transport settings.
    pub transport: Tracked<TransportState>,
    /// Imported audio waveforms keyed by stable source IDs.
    pub asset_library: AssetLibrary,

    // All musical data lives here. The timeline just references these.
    /// Globally owned MIDI patterns referenced by clips.
    pub pattern_pool: Pool<PatternId, Pattern>,

    // Generator sources
    /// Globally owned sound generators referenced by tracks.
    pub generator_pool: Pool<GeneratorId, GeneratorInstance>,

    // Tracks contain Clips, but Clips are just "Containers"
    /// Arrangement tracks keyed by stable project IDs.
    pub tracks: Pool<TrackId, AudioTrack>,

    // Automation lanes pool (lives at the same level as tracks/patterns/generators)
    /// Globally owned automation lanes.
    pub automation_pool: Pool<AutomationId, AutomationLane>,

    // The Generators (LFOs, Macro Knobs, Peak Controllers)
    /// Globally owned modulation generators.
    pub modulation_sources: Pool<ModulationId, ModulationSource>,

    // The Cables (Connects a Source to a Target)
    /// Ordered connections from modulation sources to automation targets.
    pub modulation_links: Pool<ModulationLinkId, ModulationLinkForOrderedLaneView>,

    /// Canonical clip storage. Tracks contain only ordered `ClipId` handles.
    pub clips_pool: Pool<ClipId, Clip>,

    /// Song loop region and cue markers. Last and defaulted so v1 (positional MessagePack)
    /// projects saved before it existed still load.
    #[serde(default)]
    pub timeline: Tracked<TimelineState>,

    /// Groups of tracks. Added after `timeline`, for the same reason defaulted.
    #[serde(default)]
    pub track_groups: Pool<TrackGroupId, TrackGroup>,

    // ========== NON-SERIALIZABLE SESSION DATA ===============
    // These fields are marked to be skipped during Save/Load
    #[serde(skip)]
    /// Session audio configuration retained across blank-project resets and omitted from project files.
    pub audio_config: AudioHardwareConfig,

    #[serde(skip)]
    /// Session clipboard omitted from project serialization.
    pub clipboard: ClipboardContent,

    #[serde(skip)]
    /// Runtime save tracking; every freshly created or loaded project starts saved.
    pub session: SessionState,
}

/// Every part of the project that edits record, borrowed at once.
pub(crate) struct RecordedParts<'a> {
    pub(crate) metadata: &'a mut Tracked<ProjectMetadata>,
    pub(crate) transport: &'a mut Tracked<TransportState>,
    pub(crate) timeline: &'a mut Tracked<TimelineState>,
    pub(crate) patterns: &'a mut Pool<PatternId, Pattern>,
    pub(crate) sources: &'a mut Pool<AudioSourceId, Arc<AudioWaveform>>,
    pub(crate) tracks: &'a mut Pool<TrackId, AudioTrack>,
    pub(crate) track_groups: &'a mut Pool<TrackGroupId, TrackGroup>,
    pub(crate) generators: &'a mut Pool<GeneratorId, GeneratorInstance>,
    pub(crate) mixer: &'a mut MixerState,
    pub(crate) clips: &'a mut Pool<ClipId, Clip>,
    pub(crate) lanes: &'a mut Pool<AutomationId, AutomationLane>,
    pub(crate) modulation_sources: &'a mut Pool<ModulationId, ModulationSource>,
    pub(crate) modulation_links: &'a mut Pool<ModulationLinkId, ModulationLinkForOrderedLaneView>,
}

impl ApplicationState {
    /// The parts of the project whose changes [`Self::edit`] records.
    ///
    /// Names every field, so a new one does not compile until it is recorded here or listed as
    /// one that undo leaves alone.
    pub(crate) fn recorded_parts(&mut self) -> RecordedParts<'_> {
        let Self {
            metadata,
            transport,
            asset_library:
                AssetLibrary {
                    source_map,
                    session_dir: _,
                },
            pattern_pool,
            tracks,
            automation_pool,
            modulation_sources,
            modulation_links,
            clips_pool,
            timeline,
            track_groups,
            mixer,
            generator_pool,
            // Belong to the session, not to the project.
            audio_config: _,
            clipboard: _,
            session: _,
        } = self;
        RecordedParts {
            metadata,
            transport,
            timeline,
            patterns: pattern_pool,
            sources: source_map,
            tracks,
            track_groups,
            generators: generator_pool,
            mixer,
            clips: clips_pool,
            lanes: automation_pool,
            modulation_sources,
            modulation_links,
        }
    }
}

/// Reserved marker for future peak-controller project state.
pub struct PeakControlMod {}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
/// Content reference held by a timeline clip.
pub enum DawSource {
    /// Points to an AudioWaveform
    Audio(AudioSourceId),

    /// Points to Generators paired with Patterns
    /// Each entry in the vector is a (GeneratorInstance, Pattern) pair.
    /// This allows a single clip to trigger multiple generators (layering) or just one.
    Midi(PatternId),

    /// Points to an Automation ID (Future implementation)
    Automation(AutomationId),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
/// User-editable and format-identifying project metadata.
pub struct ProjectMetadata {
    /// Project title; validation requires a nonblank value of at most 120 characters.
    pub name: String,
    /// Author or artist, limited to 120 characters during validation.
    pub author: String,
    #[serde(default)]
    /// Free-form project description, limited to 4,000 characters during validation.
    pub description: String,
    #[serde(default)]
    /// Genre label, limited to 80 characters during validation.
    pub genre: String,
    /// Project format/application version label, limited to 64 characters during validation.
    pub version: String,
    /// UTC timestamp assigned when metadata is first created.
    pub created_at: Timestamp,
    /// Optional square cover art, embedded into exported audio. Last so older
    /// positional MessagePack projects still load.
    #[serde(default)]
    pub cover: Option<CoverImage>,
}

#[derive(Debug, Error)]
/// Validation failure for user-editable project metadata.
pub enum ProjectMetadataError {
    /// The trimmed project title is empty.
    #[error("Project title cannot be empty")]
    EmptyTitle,
    /// The cover image is missing, unreadable, or not a square JPEG/PNG.
    #[error(transparent)]
    Cover(#[from] CoverArtError),
    /// A Unicode character count exceeds its field-specific maximum.
    #[error("Project metadata field '{field}' exceeds {maximum} characters")]
    FieldTooLong {
        /// Stable field label used in the error message.
        field: &'static str,
        /// Maximum accepted Unicode character count.
        maximum: usize,
    },
}

impl ProjectMetadata {
    /// Trims every text field and enforces project metadata length constraints.
    pub fn normalize_and_validate(mut self) -> Result<Self, ProjectMetadataError> {
        self.name = self.name.trim().to_string();
        self.author = self.author.trim().to_string();
        self.description = self.description.trim().to_string();
        self.genre = self.genre.trim().to_string();
        self.version = self.version.trim().to_string();

        if self.name.is_empty() {
            return Err(ProjectMetadataError::EmptyTitle);
        }

        Self::validate_length("title", &self.name, 120)?;
        Self::validate_length("author", &self.author, 120)?;
        Self::validate_length("description", &self.description, 4000)?;
        Self::validate_length("genre", &self.genre, 80)?;
        Self::validate_length("version", &self.version, 64)?;
        if let Some(cover) = &self.cover {
            cover.load()?;
        }
        Ok(self)
    }

    fn validate_length(
        field: &'static str,
        value: &str,
        maximum: usize,
    ) -> Result<(), ProjectMetadataError> {
        if value.chars().count() > maximum {
            return Err(ProjectMetadataError::FieldTooLong { field, maximum });
        }
        Ok(())
    }
}

impl Default for ProjectMetadata {
    fn default() -> Self {
        Self {
            name: "Untitled".to_string(),
            author: Default::default(),
            description: Default::default(),
            genre: Default::default(),
            version: Default::default(),
            created_at: Timestamp::now(),
            cover: None,
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "metadata compatibility tests fail immediately when fixed JSON fixtures are invalid"
)]
mod project_metadata_tests {
    use super::ProjectMetadata;

    #[test]
    fn legacy_metadata_without_description_or_genre_still_loads() {
        let json = r#"{
            "name":"Legacy",
            "author":"Author",
            "version":"1",
            "created_at":"2025-01-01T00:00:00Z"
        }"#;

        let metadata: ProjectMetadata = serde_json::from_str(json).expect("legacy metadata");

        assert_eq!(metadata.description, "");
        assert_eq!(metadata.genre, "");
    }

    #[test]
    fn new_metadata_fields_roundtrip() {
        let metadata = ProjectMetadata {
            name: "Project".to_string(),
            author: "Author".to_string(),
            description: "Description".to_string(),
            genre: "Electronic".to_string(),
            version: "2".to_string(),
            ..ProjectMetadata::default()
        };

        let encoded = serde_json::to_string(&metadata).expect("serialize metadata");
        let decoded: ProjectMetadata =
            serde_json::from_str(&encoded).expect("deserialize metadata");

        assert_eq!(decoded.name, metadata.name);
        assert_eq!(decoded.description, metadata.description);
        assert_eq!(decoded.genre, metadata.genre);
        assert_eq!(decoded.created_at, metadata.created_at);
    }

    #[test]
    fn chrono_written_timestamps_still_load() {
        for created_at in [
            "2025-01-01T00:00:00Z",
            "2025-01-01T00:00:00.123456789Z",
            "2025-01-01T00:00:00+00:00",
        ] {
            let json = format!(
                r#"{{"name":"Legacy","author":"","version":"1","created_at":"{created_at}"}}"#
            );
            let metadata: ProjectMetadata = serde_json::from_str(&json).expect("legacy metadata");
            assert_eq!(metadata.created_at.as_second(), 1_735_689_600);
        }
    }

    #[test]
    fn chrono_written_timestamp_loads_from_message_pack() {
        let legacy = ("Legacy", "Author", "", "", "1", "2025-01-01T00:00:00.5Z");
        let bytes = rmp_serde::to_vec(&legacy).expect("serialize legacy tuple");
        let metadata: ProjectMetadata = rmp_serde::from_slice(&bytes).expect("legacy metadata");

        assert_eq!(metadata.created_at.as_millisecond(), 1_735_689_600_500);
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
/// One MIDI note event stored inside a pattern.
pub struct Note {
    /// Stable pattern-local note identity.
    pub id: NoteId,
    /// Note-on position in 960-PPQN ticks.
    pub start_tick: u64,
    /// Note length in ticks.
    pub duration: u64,
    /// MIDI key number; editing APIs conventionally constrain this to piano range 21–127.
    pub key: u8,
    /// MIDI note-on velocity.
    pub velocity: u8,

    /// Playback probability used by note scheduling.
    pub probability: f32,
    /// Signed timing offset applied during playback.
    pub micro_offset: i8,
    /// Whether playback scheduling suppresses this note.
    pub mute: bool,
    /// Stereo placement from -1 (left) through 0 (center) to 1 (right), sent as a per-note
    /// pan expression. Kept after the original fields with a default because projects are
    /// saved as positional MessagePack, so older notes load centered.
    #[serde(default)]
    pub pan: f32,
    /// Fine pitch offset in semitones, from -2 to 2, sent as a per-note tuning expression.
    #[serde(default)]
    pub pitch: f32,
}

impl PartialEq for Note {
    fn eq(&self, other: &Self) -> bool {
        self.start_tick == other.start_tick
    }
}

impl Eq for Note {}

impl PartialOrd for Note {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Note {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.start_tick.cmp(&other.start_tick) {
            Ordering::Equal => {
                // Secondary: if start times are equal, sort by key (pitch)
                match self.key.cmp(&other.key) {
                    Ordering::Equal => {
                        // Tertiary: if keys are equal, sort by velocity
                        self.velocity.cmp(&other.velocity)
                    }
                    other => other,
                }
            }
            other => other,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
/// Project-owned imported audio sources.
pub struct AssetLibrary {
    /// Shared waveforms keyed by stable audio source ID.
    pub source_map: Pool<AudioSourceId, Arc<AudioWaveform>>,
    /// Directory holding the loaded project's extracted audio files; deleted when the last
    /// project state that references those files is dropped.
    #[serde(skip)]
    pub session_dir: Option<Arc<SessionDir>>,
}

impl AssetLibrary {
    /// The directory holding this project's session audio files, created when the project has
    /// none yet, such as a new project that was never saved or loaded.
    pub fn ensure_session_dir(&mut self) -> anyhow::Result<PathBuf> {
        if let Some(session) = &self.session_dir {
            return Ok(session.path().to_path_buf());
        }
        let session = Arc::new(SessionDir::create(SESSIONS_FOLDER)?);
        let path = session.path().to_path_buf();
        self.session_dir = Some(session);
        Ok(path)
    }
}

#[derive(Clone, Debug, PartialEq)]
/// Session-level audio endpoint and DSP configuration used by project operations.
pub struct AudioHardwareConfig {
    /// Selected input device display name.
    pub selected_input_device: String,
    /// Selected output device display name.
    pub selected_output_device: String,
    /// DSP sample rate in frames per second.
    pub sample_rate: u32,
    /// DSP block size in frames.
    pub buffer_size: u32,
    /// Most recently observed CPU load for UI monitoring.
    pub cpu_load: f32,
}

impl Default for AudioHardwareConfig {
    fn default() -> Self {
        Self {
            selected_input_device: Default::default(),
            selected_output_device: Default::default(),
            sample_rate: 48000,
            buffer_size: 1024,
            cpu_load: Default::default(),
        }
    }
}

impl ApplicationState {
    /// Clips on any track that play `source_id`, each with the track that lists it.
    pub fn audio_source_clips(&self, source_id: AudioSourceId) -> Vec<(TrackId, ClipId)> {
        self.tracks
            .iter()
            .flat_map(|(track_id, track)| track.clips.iter().map(move |clip| (track_id, *clip)))
            .filter(|(_, clip_id)| {
                matches!(
                    self.clips_pool.get(*clip_id).and_then(|clip| clip.source.as_ref()),
                    Some(DawSource::Audio(id)) if *id == source_id
                )
            })
            .collect()
    }

    /// Deletes an audio source together with every clip that plays it, and returns its waveform.
    ///
    /// The source and its clips are detached from their pools rather than removed, so a recorded
    /// history action can put them back under the same keys. Clips of the source waiting in the
    /// clipboard are dropped: pasting them would create clips with nothing to play.
    pub fn remove_audio_source(
        &mut self,
        source_id: AudioSourceId,
    ) -> anyhow::Result<Arc<AudioWaveform>> {
        let clips = self.audio_source_clips(source_id);
        let waveform = self
            .asset_library
            .source_map
            .detach(source_id)
            .ok_or_else(|| anyhow!("Source does not exist"))?;

        for (track_id, clip_id) in clips {
            if let Some(track) = self.tracks.get_mut(track_id) {
                track.clips.retain(|id| *id != clip_id);
            }
            // The clip was just read from the pool, so there is always a value to detach.
            drop(self.clips_pool.detach(clip_id));
        }

        self.forget_copied_clips(
            |clip| matches!(clip.source, Some(DawSource::Audio(id)) if id == source_id),
        );

        Ok(waveform)
    }

    /// Drops the clips `forgotten` picks from the clipboard, with the tracks this leaves without
    /// copied clips.
    fn forget_copied_clips(&mut self, forgotten: impl Fn(&Clip) -> bool) {
        if let ClipboardContent::Clips(lanes) = &mut self.clipboard {
            for lane in lanes.iter_mut() {
                lane.clips.retain(|clip| !forgotten(clip));
            }
            lanes.retain(|lane| !lane.clips.is_empty());
        }
    }

    /// Clips on any track that play `pattern_id`, each with the track that lists it.
    pub fn pattern_clips(&self, pattern_id: PatternId) -> Vec<(TrackId, ClipId)> {
        self.tracks
            .iter()
            .flat_map(|(track_id, track)| track.clips.iter().map(move |clip| (track_id, *clip)))
            .filter(|(_, clip_id)| {
                matches!(
                    self.clips_pool
                        .get(*clip_id)
                        .and_then(|clip| clip.source.as_ref()),
                    Some(DawSource::Midi(id)) if *id == pattern_id
                )
            })
            .collect()
    }

    /// Deletes a MIDI pattern together with every clip that plays it, and returns the pattern.
    ///
    /// The pattern and its clips are detached from their pools rather than removed, so a recorded
    /// history action can put them back under the same keys. Clips of the pattern waiting in the
    /// clipboard are dropped: pasting them would create clips with nothing to play.
    pub fn remove_pattern(&mut self, pattern_id: PatternId) -> anyhow::Result<Pattern> {
        let clips = self.pattern_clips(pattern_id);
        let pattern = self
            .pattern_pool
            .detach(pattern_id)
            .ok_or_else(|| anyhow!("Pattern does not exist"))?;

        for (track_id, clip_id) in clips {
            if let Some(track) = self.tracks.get_mut(track_id) {
                track.clips.retain(|id| *id != clip_id);
            }
            // The clip was just read from the pool, so there is always a value to detach.
            drop(self.clips_pool.detach(clip_id));
        }

        self.forget_copied_clips(
            |clip| matches!(clip.source, Some(DawSource::Midi(id)) if id == pattern_id),
        );

        Ok(pattern)
    }

    /// Replaces an audio source's waveform envelope and returns the previous one.
    ///
    /// Copy-on-write: the engine or UI may still hold the old waveform.
    pub fn set_audio_source_envelope(
        &mut self,
        source_id: AudioSourceId,
        envelope: GainEnvelope,
    ) -> anyhow::Result<GainEnvelope> {
        let entry = self
            .asset_library
            .source_map
            .get_mut(source_id)
            .ok_or_else(|| anyhow!("Audio source {source_id} not found"))?;
        Ok(replace(
            &mut Arc::make_mut(entry).envelope,
            envelope.normalized(),
        ))
    }

    /// Sets the part of an audio source that plays and returns the previous trim and envelope.
    ///
    /// `trim_start` and `trim_end` count frames of the original audio; a `trim_end` of zero plays
    /// to the end. Envelope points count frames from the trim start, so they shift with it and
    /// stay on the same audio.
    ///
    /// Copy-on-write: the engine or UI may still hold the old waveform.
    pub fn set_audio_source_trim(
        &mut self,
        source_id: AudioSourceId,
        trim_start: u32,
        trim_end: u32,
    ) -> anyhow::Result<SourceTrim> {
        let entry = self
            .asset_library
            .source_map
            .get_mut(source_id)
            .ok_or_else(|| anyhow!("Audio source {source_id} not found"))?;
        let frames = entry.original_frames();
        let end = if trim_end == 0 { frames } else { trim_end };
        anyhow::ensure!(end <= frames, "Trim end is past the end of the audio");
        anyhow::ensure!(trim_start < end, "Trim start must be before the trim end");

        let waveform = Arc::make_mut(entry);
        let previous = SourceTrim {
            trim_start: waveform.trim_start,
            trim_end: waveform.trim_end,
            envelope: waveform.envelope.clone(),
        };
        let moved = i64::from(trim_start) - i64::from(waveform.trim_start);
        for point in &mut waveform.envelope.points {
            point.position = point.position.saturating_add_signed(-moved);
        }
        waveform.trim_start = trim_start;
        waveform.trim_end = trim_end;
        Ok(previous)
    }

    /// reset current application state to default
    pub fn new_blank_project(&mut self) {
        let current_audio_config = self.audio_config.clone();
        let current_clipboard = self.clipboard.clone();

        *self = ApplicationState::default();

        self.audio_config = current_audio_config;
        self.clipboard = current_clipboard;
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "slotmap persistence tests fail immediately when deterministic fixtures cannot round-trip"
)]
mod slotmap_persistence_tests {
    use super::*;
    use crate::core::project::{
        AutomationLane, AutomationPoint, Clip, PluginInstance, RoutingNode,
    };
    use karbeat_utils::types::NormalizedF64;

    #[test]
    fn entity_and_graph_keys_survive_msgpack_serialization() {
        assert_keys_survive(|state| {
            let bytes = rmp_serde::to_vec(state).expect("serialize application state");
            rmp_serde::from_slice(&bytes).expect("deserialize application state")
        });
    }

    #[test]
    fn entity_and_graph_keys_survive_json_serialization() {
        assert_keys_survive(|state| {
            let bytes = serde_json::to_vec(state).expect("serialize application state");
            serde_json::from_slice(&bytes).expect("deserialize application state")
        });
    }

    fn assert_keys_survive(round_trip: impl Fn(&ApplicationState) -> ApplicationState) {
        let mut state = ApplicationState::default();
        let track = state.add_new_audio_track();
        let bus_id = state.mixer.create_bus("Reverb".into());

        let pattern_id = state.pattern_pool.insert_with_key(|id| Pattern {
            id,
            name: "Persistent pattern".into(),
            ..Pattern::default()
        });
        let note = state.pattern_pool[pattern_id]
            .add_note(60, 0, Some(960))
            .expect("valid note");

        let automation_id = state
            .automation_pool
            .insert_with_key(|id| AutomationLane::new(id, "Volume", NormalizedF64::new(0.5)));
        let point_id = state.automation_pool[automation_id]
            .add_point(AutomationPoint::new(480, NormalizedF64::new(0.75)));

        let generator_id = state.add_generator(Default::default());
        let modulation_id = state.add_modulation_source(ModulationSource::LFO { rate_hz: 1.0 });

        let clip_id = state.clips_pool.insert_with_key(|id| Clip {
            id,
            source: Some(DawSource::Midi(pattern_id)),
            ..Clip::default()
        });
        state.tracks[track.id].clips.push(clip_id);

        let effect_id = state
            .mixer
            .master_bus
            .effects
            .insert(PluginInstance::default());

        let track_node_id = track.graph_node_id;
        let bus_node_id = state.mixer.buses[bus_id].graph_node_id;
        let master_node_id = state.mixer.master_node_id;

        let mut restored = round_trip(&state);

        assert_eq!(restored.tracks[track.id].id, track.id);
        assert_eq!(restored.pattern_pool[pattern_id].id, pattern_id);
        assert_eq!(restored.pattern_pool[pattern_id].notes[0].id, note.id);
        assert!(
            restored.pattern_pool[pattern_id]
                .notes
                .iter()
                .any(|n| n.id == note.id)
        );
        assert_eq!(restored.automation_pool[automation_id].id, automation_id);
        assert_eq!(
            restored.automation_pool[automation_id].points[0].id,
            point_id
        );
        assert_eq!(restored.generator_pool[generator_id].id, generator_id);
        assert!(restored.modulation_sources.contains_key(modulation_id));
        assert_eq!(restored.clips_pool[clip_id].id, clip_id);
        assert!(restored.mixer.master_bus.effects.get(effect_id).is_some());
        assert_eq!(
            restored.mixer.graph_node(track_node_id),
            Some(RoutingNode::Track(track.id))
        );
        assert_eq!(
            restored.mixer.graph_node(bus_node_id),
            Some(RoutingNode::Bus(bus_id))
        );
        assert_eq!(
            restored.mixer.graph_node(master_node_id),
            Some(RoutingNode::Master)
        );

        let next_note = restored.pattern_pool[pattern_id]
            .add_note(62, 960, Some(960))
            .expect("next note");
        let next_point = restored.automation_pool[automation_id]
            .add_point(AutomationPoint::new(960, NormalizedF64::new(0.25)));
        assert_ne!(next_note.id, note.id);
        assert_ne!(next_point, point_id);
    }

    #[test]
    fn deleted_track_keys_are_never_reused() {
        // Deleted tracks are detached so undo can restore them under the same key; their slot
        // is never handed to a new track.
        let mut state = ApplicationState::default();
        let old_id = state.add_new_audio_track().id;
        state.remove_track(old_id).expect("remove track");
        let new_id = state.add_new_audio_track().id;

        assert_ne!(old_id.to_u32(), new_id.to_u32());
        assert_ne!(old_id.to_u64(), new_id.to_u64());
        assert!(!state.tracks.contains_key(old_id));
        assert!(state.tracks.contains_key(new_id));
    }
}
