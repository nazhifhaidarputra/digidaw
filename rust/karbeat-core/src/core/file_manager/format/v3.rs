//! Format v3: `project.json` holds the format version beside the project state, as
//! `{"version": 3, "project": …}`.

use std::io::{BufReader, Read, Seek};

use anyhow::Context;
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use super::{ProjectDocument, ProjectFormatVersion};
use crate::core::project::ApplicationState;

/// The payload as written.
#[derive(Serialize)]
struct SavedProject<'a> {
    version: u32,
    project: &'a ApplicationState,
}

/// The payload as read, the project still raw JSON.
#[derive(Deserialize)]
struct StoredProject<T> {
    version: u32,
    project: T,
}

pub(super) struct V3Loader;

impl V3Loader {
    pub(super) const ENTRY: &str = "project.json";

    /// Reads the payload. Its own version must be v3, the version `format.json` named.
    pub(super) fn read<R: Read + Seek>(
        archive: &mut ZipArchive<R>,
    ) -> anyhow::Result<ProjectDocument> {
        let entry = archive
            .by_name(Self::ENTRY)
            .with_context(|| format!("{} missing from project archive", Self::ENTRY))?;
        let stored: StoredProject<serde_json::Value> =
            serde_json::from_reader(BufReader::new(entry))
                .with_context(|| format!("Failed to parse {}", Self::ENTRY))?;
        Self::document(stored)
    }

    fn document(stored: StoredProject<serde_json::Value>) -> anyhow::Result<ProjectDocument> {
        let version = ProjectFormatVersion::supported(stored.version)?;
        anyhow::ensure!(
            version == ProjectFormatVersion::V3,
            "The project payload is format v{}, but the archive says v3",
            stored.version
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
            version: ProjectFormatVersion::V3.number(),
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
    version: u32,
    project: serde_json::Value,
) -> anyhow::Result<ProjectDocument> {
    V3Loader::document(StoredProject { version, project })
}
