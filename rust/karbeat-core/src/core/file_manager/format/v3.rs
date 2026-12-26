//! Format v3 and its minor versions: `project.json` holds the format version beside the project
//! state, as `{"version": 3, "minor": 1, "project": …}`. v3.0 has no `minor`.

use std::io::{BufReader, Read, Seek};

use anyhow::Context;
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use super::{FormatManifest, ProjectDocument, ProjectFormatVersion};
use crate::core::project::ApplicationState;

/// The payload as written.
#[derive(Serialize)]
struct SavedProject<'a> {
    #[serde(flatten)]
    format: FormatManifest,
    project: &'a ApplicationState,
}

/// The payload as read, the project still raw JSON.
#[derive(Deserialize)]
struct StoredProject<T> {
    version: u32,
    #[serde(default)]
    minor: u32,
    project: T,
}

pub(super) struct V3Loader;

impl V3Loader {
    pub(super) const ENTRY: &str = "project.json";

    /// Reads the payload. Its own version must be `named`, the one in `format.json`.
    pub(super) fn read<R: Read + Seek>(
        archive: &mut ZipArchive<R>,
        named: ProjectFormatVersion,
    ) -> anyhow::Result<ProjectDocument> {
        let entry = archive
            .by_name(Self::ENTRY)
            .with_context(|| format!("{} missing from project archive", Self::ENTRY))?;
        let stored: StoredProject<serde_json::Value> =
            serde_json::from_reader(BufReader::new(entry))
                .with_context(|| format!("Failed to parse {}", Self::ENTRY))?;
        Self::document(stored, named)
    }

    fn document(
        stored: StoredProject<serde_json::Value>,
        named: ProjectFormatVersion,
    ) -> anyhow::Result<ProjectDocument> {
        let version = FormatManifest {
            version: stored.version,
            minor: stored.minor,
        }
        .supported()?;
        anyhow::ensure!(
            version == named,
            "The project payload is format v{version}, but the archive says v{named}"
        );
        Ok(ProjectDocument::json(version, stored.project))
    }

    /// Serializes the state with its version, then decodes it once to make sure the file will
    /// load again.
    ///
    /// JSON has no NaN or infinity: serde writes them as null, which a plain float field
    /// rejects on load. Failing the save keeps the previous file intact instead.
    pub(super) fn encode(state: &ApplicationState) -> anyhow::Result<Vec<u8>> {
        let bytes = serde_json::to_vec(&SavedProject {
            format: ProjectFormatVersion::CURRENT.into(),
            project: state,
        })
        .context("Failed to serialize the project to JSON")?;
        if let Err(error) = serde_json::from_slice::<StoredProject<ApplicationState>>(&bytes) {
            anyhow::bail!(
                "The project contains a value that cannot be saved, most likely a number that \
                 is not finite (NaN or infinity): {error}"
            );
        }
        Ok(bytes)
    }
}

#[cfg(test)]
pub(super) fn document_for_test(
    (version, minor): (u32, u32),
    project: serde_json::Value,
    named: ProjectFormatVersion,
) -> anyhow::Result<ProjectDocument> {
    V3Loader::document(
        StoredProject {
            version,
            minor,
            project,
        },
        named,
    )
}
