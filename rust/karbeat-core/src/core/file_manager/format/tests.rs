#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::float_cmp,
    reason = "format tests fail immediately on unexpected fixtures"
)]

use std::{cell::RefCell, rc::Rc, sync::Arc};

use serde_json::json;

use super::{
    FormatManifest, MigrationHandler, MigrationStep, ProjectDocument, ProjectFormatVersion,
    migration_chain, v1::V1ToV2, v2::V2ToV3, v3,
};
use crate::{
    core::project::{
        ApplicationState, AudioWaveform, Clip, ClipModulation, ClipTimeUnit, DawSource,
        EnvelopePoint, GainEnvelope, SUBTICKS_PER_TICK, TickScale, audio_waveform::AudioSampleMode,
    },
    shared::{AudioSourceId, ClipId},
};

/// Records the versions it saw and upgrades `source` to `target`.
struct Recording {
    source: ProjectFormatVersion,
    target: ProjectFormatVersion,
    seen: Rc<RefCell<Vec<ProjectFormatVersion>>>,
    produces: Option<ProjectFormatVersion>,
}

impl MigrationStep for Recording {
    fn source(&self) -> ProjectFormatVersion {
        self.source
    }

    fn target(&self) -> ProjectFormatVersion {
        self.target
    }

    fn migrate(&self, document: ProjectDocument) -> anyhow::Result<ProjectDocument> {
        self.seen.borrow_mut().push(document.version);
        Ok(ProjectDocument {
            version: self.produces.unwrap_or(self.target),
            body: document.body,
        })
    }
}

fn recording(
    source: ProjectFormatVersion,
    target: ProjectFormatVersion,
    seen: &Rc<RefCell<Vec<ProjectFormatVersion>>>,
) -> MigrationHandler {
    MigrationHandler::new(Box::new(Recording {
        source,
        target,
        seen: Rc::clone(seen),
        produces: None,
    }))
}

/// A project at 120 BPM and 48 kHz with one clip of a source in `mode`, 48 000 samples long
/// from 4 800 samples in, with an envelope point and a loop.
fn project_with_clip(
    mode: AudioSampleMode,
    original_bpm: Option<f32>,
) -> (ApplicationState, ClipId) {
    let mut state = ApplicationState::default();
    state.transport.bpm = 120.0;
    state.audio_config.sample_rate = 48_000;
    let source: AudioSourceId = state
        .asset_library
        .source_map
        .insert(Arc::new(AudioWaveform {
            sample_mode: mode,
            original_bpm,
            ..AudioWaveform::default()
        }));
    let clip = state.clips_pool.insert_with_key(|id| Clip {
        name: "Clip".into(),
        id,
        source: Some(DawSource::Audio(source)),
        time: ClipTimeUnit::Audio {
            start_tick: 960,
            loop_length: 48_000,
            offset_start: 4_800,
        },
        envelope: Some(Arc::new(GainEnvelope {
            points: vec![EnvelopePoint {
                position: 24_000,
                ..EnvelopePoint::default()
            }],
            ..GainEnvelope::default()
        })),
        modulation: Some(Arc::new(ClipModulation::default())),
    });
    (state, clip)
}

fn v2_document(state: &ApplicationState) -> ProjectDocument {
    ProjectDocument::json(
        ProjectFormatVersion::V2,
        serde_json::to_value(state).expect("project serializes"),
    )
}

#[test]
fn every_version_number_round_trips_and_unknown_ones_are_refused() {
    for version in [
        ProjectFormatVersion::V1,
        ProjectFormatVersion::V2,
        ProjectFormatVersion::V3,
        ProjectFormatVersion::V3_1,
    ] {
        let (major, minor) = version.numbers();
        assert_eq!(
            ProjectFormatVersion::from_numbers(major, minor),
            Some(version)
        );
    }
    assert_eq!(ProjectFormatVersion::from_numbers(0, 0), None);
    for (version, minor, name) in [(4, 0, "format version 4,"), (3, 2, "format version 3.2,")] {
        assert_eq!(ProjectFormatVersion::from_numbers(version, minor), None);
        let error = FormatManifest { version, minor }
            .supported()
            .expect_err("the version is unknown");
        assert!(error.to_string().contains(name), "{error}");
        assert!(error.to_string().contains("supports (3.1)"), "{error}");
    }
    assert_eq!(ProjectFormatVersion::CURRENT, ProjectFormatVersion::V3_1);
}

#[test]
fn each_link_handles_only_its_own_version_and_passes_every_document_on() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let chain = recording(ProjectFormatVersion::V1, ProjectFormatVersion::V2, &seen).then(
        recording(ProjectFormatVersion::V2, ProjectFormatVersion::V3, &seen),
    );

    let from_v1 = chain
        .handle(ProjectDocument::json(ProjectFormatVersion::V1, json!({})))
        .expect("chain runs");
    assert_eq!(from_v1.version, ProjectFormatVersion::V3);
    assert_eq!(
        *seen.borrow(),
        [ProjectFormatVersion::V1, ProjectFormatVersion::V2]
    );

    seen.borrow_mut().clear();
    let from_v2 = chain
        .handle(ProjectDocument::json(ProjectFormatVersion::V2, json!({})))
        .expect("chain runs");
    assert_eq!(from_v2.version, ProjectFormatVersion::V3);
    assert_eq!(*seen.borrow(), [ProjectFormatVersion::V2]);

    seen.borrow_mut().clear();
    let current = chain
        .handle(ProjectDocument::json(
            ProjectFormatVersion::V3,
            json!({"kept": true}),
        ))
        .expect("chain runs");
    assert!(seen.borrow().is_empty());
    let super::document::DocumentBody::Json(body) = current.body else {
        panic!("untouched documents keep their JSON");
    };
    assert_eq!(body, json!({"kept": true}));
}

#[test]
fn links_appended_later_run_after_the_earlier_ones() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    // Built out of order: the chain runs its links in the order they were appended, so a
    // step listed before the one producing its source version never sees the document.
    let chain = recording(ProjectFormatVersion::V2, ProjectFormatVersion::V3, &seen).then(
        recording(ProjectFormatVersion::V1, ProjectFormatVersion::V2, &seen),
    );
    let document = chain
        .handle(ProjectDocument::json(ProjectFormatVersion::V1, json!({})))
        .expect("chain runs");
    assert_eq!(*seen.borrow(), [ProjectFormatVersion::V1]);
    assert_eq!(document.version, ProjectFormatVersion::V2);
    let error = chain
        .upgrade(ProjectDocument::json(ProjectFormatVersion::V1, json!({})))
        .expect_err("the document stops short of the current version");
    assert!(
        error
            .to_string()
            .contains("No upgrade leads from project format v2"),
        "{error}"
    );
}

#[test]
fn a_document_no_link_handles_is_refused() {
    let chain = MigrationHandler::new(Box::new(V2ToV3));
    let error = chain
        .upgrade(ProjectDocument::json(ProjectFormatVersion::V1, json!({})))
        .expect_err("no link upgrades v1 here");
    assert!(
        error.to_string().contains("from project format v1 to v3.1"),
        "{error}"
    );
}

#[test]
fn a_step_that_skips_its_target_stops_the_chain() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let chain = MigrationHandler::new(Box::new(Recording {
        source: ProjectFormatVersion::V1,
        target: ProjectFormatVersion::V2,
        seen,
        produces: Some(ProjectFormatVersion::V3),
    }));
    let error = chain
        .handle(ProjectDocument::json(ProjectFormatVersion::V1, json!({})))
        .expect_err("v1 to v2 must produce v2");
    assert!(
        error.to_string().contains("produced v3 instead of v2"),
        "{error}"
    );
}

#[test]
fn v1_carries_its_state_over_as_v2() {
    let mut state = ApplicationState::default();
    state.transport.bpm = 97.0;
    let document = V1ToV2
        .migrate(ProjectDocument::state(ProjectFormatVersion::V1, state))
        .expect("v1 upgrades");
    assert_eq!(document.version, ProjectFormatVersion::V2);
    assert_eq!(document.into_state().expect("decodes").transport.bpm, 97.0);
}

#[test]
fn v2_to_v3_moves_tempo_following_clips_into_subticks() {
    for mode in [AudioSampleMode::Stretch, AudioSampleMode::Resampled] {
        let (state, clip) = project_with_clip(mode, Some(100.0));
        let state = migration_chain()
            .upgrade(v2_document(&state))
            .expect("v2 upgrades")
            .into_state()
            .expect("decodes");
        // 120 BPM at 48 kHz: 25 samples a tick, so 256 / 25 subticks a sample.
        let per_sample = SUBTICKS_PER_TICK as f64 / 25.0;
        let clip = &state.clips_pool[clip];
        assert_eq!(
            clip.time,
            ClipTimeUnit::TempoAudio {
                start_tick: 960,
                loop_length: (48_000.0 * per_sample) as u64,
                offset_start: (4_800.0 * per_sample) as u64,
            },
            "{mode:?}"
        );
        let point = clip.envelope.as_ref().expect("envelope kept").points[0].position;
        assert_eq!(point, (24_000.0 * per_sample) as u64);
        // At the project tempo the clip still plays the same samples.
        let scale = TickScale::new(120.0, 48_000);
        assert_eq!(clip.time.loop_length_samples(120.0, 48_000), 48_000);
        assert_eq!(clip.time.offset_start_samples(120.0, 48_000), 4_800);
        assert_eq!(
            clip.envelope_in_samples(scale).expect("envelope").points[0].position,
            24_000
        );
    }
}

#[test]
fn v2_to_v3_keeps_clips_of_audio_that_keeps_its_speed_in_samples() {
    for (mode, original_bpm) in [
        (AudioSampleMode::Default, Some(100.0)),
        (AudioSampleMode::Stretch, None),
        (AudioSampleMode::Resampled, Some(0.0)),
    ] {
        let (state, clip) = project_with_clip(mode, original_bpm);
        let before = state.clips_pool[clip].clone();
        let state = migration_chain()
            .upgrade(v2_document(&state))
            .expect("v2 upgrades")
            .into_state()
            .expect("decodes");
        let after = &state.clips_pool[clip];
        assert_eq!(after.time, before.time, "{mode:?} {original_bpm:?}");
        assert_eq!(after.envelope, before.envelope);
    }
}

#[test]
fn v2_to_v3_places_legacy_sample_clips_in_ticks_before_converting() {
    let (mut state, clip) = project_with_clip(AudioSampleMode::Stretch, Some(120.0));
    state.clips_pool[clip].time = ClipTimeUnit::Samples {
        start_time: 48_000,
        loop_length: 24_000,
        offset_start: 0,
    };
    let state = migration_chain()
        .upgrade(v2_document(&state))
        .expect("v2 upgrades")
        .into_state()
        .expect("decodes");
    assert_eq!(
        state.clips_pool[clip].time,
        ClipTimeUnit::TempoAudio {
            start_tick: 1920,
            loop_length: 960 * SUBTICKS_PER_TICK,
            offset_start: 0,
        }
    );
}

#[test]
fn v2_clips_of_missing_sources_and_midi_clips_are_left_alone() {
    let (mut state, clip) = project_with_clip(AudioSampleMode::Stretch, Some(120.0));
    let Some(DawSource::Audio(source)) = state.clips_pool[clip].source.clone() else {
        panic!("audio clip");
    };
    state.asset_library.source_map.detach(source);
    let before = state.clips_pool[clip].time.clone();
    let state = migration_chain()
        .upgrade(v2_document(&state))
        .expect("v2 upgrades")
        .into_state()
        .expect("decodes");
    assert_eq!(state.clips_pool[clip].time, before);
}

#[test]
fn already_current_documents_are_not_converted_again() {
    let (mut state, clip) = project_with_clip(AudioSampleMode::Stretch, Some(120.0));
    // A v3 clip of a tempo-following source already counts subticks; running it through the
    // v2 step again would multiply them.
    state.sync_clip_content_units();
    let converted = state.clips_pool[clip].time.clone();
    let document = ProjectDocument::json(
        ProjectFormatVersion::V3,
        serde_json::to_value(&state).expect("serializes"),
    );
    let state = migration_chain()
        .upgrade(document)
        .expect("current documents pass")
        .into_state()
        .expect("decodes");
    assert_eq!(state.clips_pool[clip].time, converted);
}

#[test]
fn the_v3_payload_carries_its_version_beside_the_project() {
    let state = ApplicationState::default();
    let payload: serde_json::Value =
        serde_json::from_slice(&v3::V3Loader::encode(&state).expect("encodes")).expect("json");
    assert_eq!(payload["version"], 3);
    assert_eq!(payload["minor"], 1);
    assert!(payload["project"]["transport"]["bpm"].is_number());

    let document = v3::document_for_test(
        (3, 1),
        payload["project"].clone(),
        ProjectFormatVersion::V3_1,
    )
    .expect("reads");
    assert_eq!(document.version, ProjectFormatVersion::V3_1);
}

#[test]
fn a_v3_payload_must_agree_with_its_archive_version() {
    let error = v3::document_for_test((2, 0), json!({}), ProjectFormatVersion::V3)
        .expect_err("payload says v2");
    assert!(
        error.to_string().contains("payload is format v2"),
        "{error}"
    );
    let error = v3::document_for_test((9, 0), json!({}), ProjectFormatVersion::V3)
        .expect_err("payload is newer");
    assert!(error.to_string().contains("format version 9"), "{error}");
}

#[test]
fn non_finite_values_fail_the_v3_encode() {
    let mut state = ApplicationState::default();
    state.transport.bpm = f32::NAN;
    let error = v3::V3Loader::encode(&state).expect_err("NaN cannot be saved");
    assert!(error.to_string().contains("not finite"), "{error}");
}

#[test]
fn v3_projects_gain_groups_and_start_ungrouped() {
    let mut state = ApplicationState::default();
    let track = state.add_new_audio_track().id;
    let mut project = serde_json::to_value(&state).expect("serializes");
    let object = project.as_object_mut().expect("the project is an object");
    object.remove("track_groups").expect("v3.1 writes groups");
    for slot in project["tracks"].as_array_mut().expect("tracks") {
        if let Some(track) = slot["value"].as_object_mut() {
            track.remove("group").expect("v3.1 writes the group");
        }
    }

    let document = v3::document_for_test((3, 0), project, ProjectFormatVersion::V3).expect("reads");
    let state = migration_chain()
        .upgrade(document)
        .expect("v3 upgrades")
        .into_state()
        .expect("decodes");
    assert!(state.track_groups.is_empty());
    assert_eq!(state.tracks[track].group, None);
}

#[test]
fn groups_survive_the_v3_1_payload() {
    let mut state = ApplicationState::default();
    let track = state.add_new_audio_track().id;
    let group = state.create_track_group("Drums", &[track]).expect("groups");
    state.track_groups[group].solo = true;

    let payload: serde_json::Value =
        serde_json::from_slice(&v3::V3Loader::encode(&state).expect("encodes")).expect("json");
    let loaded = v3::document_for_test(
        (3, 1),
        payload["project"].clone(),
        ProjectFormatVersion::V3_1,
    )
    .expect("reads")
    .into_state()
    .expect("decodes");
    assert_eq!(loaded.track_groups[group], state.track_groups[group]);
    assert_eq!(loaded.tracks[track].group, Some(group));
}
