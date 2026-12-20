//! Format v2: the project state as named JSON in `project.json`.

use std::io::{BufReader, Read, Seek};

use anyhow::Context;
use zip::ZipArchive;

use super::{MigrationStep, ProjectDocument, ProjectFormatVersion};

pub(super) struct V2Loader;

impl V2Loader {
    const ENTRY: &str = "project.json";

    /// Reads the raw JSON document, before any typed decoding.
    pub(super) fn read<R: Read + Seek>(
        archive: &mut ZipArchive<R>,
    ) -> anyhow::Result<ProjectDocument> {
        let entry = archive
            .by_name(Self::ENTRY)
            .with_context(|| format!("{} missing from project archive", Self::ENTRY))?;
        let document = serde_json::from_reader(BufReader::new(entry))
            .with_context(|| format!("Failed to parse {}", Self::ENTRY))?;
        Ok(ProjectDocument::json(ProjectFormatVersion::V2, document))
    }
}

/// Upgrades a v2 project to v3.
///
/// v2 measured all audio clip content in samples, so clips of audio that follows the tempo
/// change length whenever the tempo does. v3 measures that content, with the clip's envelope
/// and modulation, in subticks at the project tempo. Audio clips still placed in samples, from
/// before clips were placed in ticks, move to ticks first.
pub(super) struct V2ToV3;

impl MigrationStep for V2ToV3 {
    fn source(&self) -> ProjectFormatVersion {
        ProjectFormatVersion::V2
    }

    fn target(&self) -> ProjectFormatVersion {
        ProjectFormatVersion::V3
    }

    fn migrate(&self, document: ProjectDocument) -> anyhow::Result<ProjectDocument> {
        let mut state = document.into_state()?;
        state.migrate_legacy_audio_clip_placement();
        state.sync_clip_content_units();
        Ok(ProjectDocument::state(ProjectFormatVersion::V3, state))
    }
}
