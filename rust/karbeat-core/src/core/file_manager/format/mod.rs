//! Versioned project payloads inside the `.dgdaw` archive.
//!
//! Every archive written by this build carries a `format.json` entry naming its payload
//! version, and from v3 on the payload names its version too. Archives without `format.json`
//! predate versioning and are [`ProjectFormatVersion::V1`].
//!
//! Loading reads the payload with the loader of the version it was written in, as a
//! [`ProjectDocument`], and hands it to a chain of responsibility of migration steps
//! ([`MigrationHandler`]). Each step handles documents of its own source version: it upgrades
//! them one version and passes them on, and passes any other document on untouched, so a
//! document of any supported version leaves the chain at [`ProjectFormatVersion::CURRENT`].
//! Saving always writes the current version.
//!
//! Adding a version: add a variant here, a `vN` module with its loader and writer, and a
//! [`MigrationStep`] from the previous version at the end of [`migration_chain`]. Steps can work
//! on the JSON document ([`serde_json::Value`]) before it is decoded, so they can rename, move,
//! or restructure fields that the current Rust types no longer describe, or on the decoded
//! state when the change needs the project's meaning, such as its tempo.

mod chain;
mod document;
mod v1;
mod v2;
mod v3;

use std::io::{Read, Seek, Write};

use anyhow::Context;
use serde::{Deserialize, Serialize};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

use crate::core::project::ApplicationState;

pub(crate) use chain::{MigrationHandler, MigrationStep};
pub(crate) use document::ProjectDocument;

/// Archive entry that names the payload version.
const FORMAT_ENTRY: &str = "format.json";

/// Project payload layouts, oldest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProjectFormatVersion {
    /// Positional MessagePack in `project.msgpack`. Fields can only be appended.
    V1,
    /// Named JSON in `project.json`. Fields can be added in any order.
    V2,
    /// `project.json` holds `{"version": 3, "project": …}`. Audio clips that follow the tempo
    /// measure their content, envelope, and modulation in subticks.
    V3,
}

impl ProjectFormatVersion {
    /// Version written by this build.
    pub const CURRENT: Self = Self::V3;

    /// Number stored in `format.json` and in the payload.
    pub fn number(self) -> u32 {
        match self {
            Self::V1 => 1,
            Self::V2 => 2,
            Self::V3 => 3,
        }
    }

    /// The version stored as `number`; `None` for versions this build does not know.
    pub fn from_number(number: u32) -> Option<Self> {
        match number {
            1 => Some(Self::V1),
            2 => Some(Self::V2),
            3 => Some(Self::V3),
            _ => None,
        }
    }

    /// The version `number` names, or an error telling the user to update.
    fn supported(number: u32) -> anyhow::Result<Self> {
        Self::from_number(number).with_context(|| {
            format!(
                "This project uses format version {number}, which is newer than this version of \
                 DigiDAW supports ({}). Update DigiDAW to open it.",
                Self::CURRENT.number()
            )
        })
    }
}

/// Contents of `format.json`.
#[derive(Serialize, Deserialize)]
struct FormatManifest {
    version: u32,
}

/// The migration steps, oldest source version first, linked into one chain.
pub(crate) fn migration_chain() -> MigrationHandler {
    MigrationHandler::new(Box::new(v1::V1ToV2)).then(MigrationHandler::new(Box::new(v2::V2ToV3)))
}

/// Loads a project archive of any supported version as current state, and writes the
/// current version.
pub struct ProjectMigrator {
    version: ProjectFormatVersion,
}

impl ProjectMigrator {
    /// Reads the payload version of an opened project archive.
    pub fn detect<R: Read + Seek>(archive: &mut ZipArchive<R>) -> anyhow::Result<Self> {
        let Ok(mut entry) = archive.by_name(FORMAT_ENTRY) else {
            return Ok(Self {
                version: ProjectFormatVersion::V1,
            });
        };
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        let manifest: FormatManifest =
            serde_json::from_slice(&bytes).context("Failed to read the project format version")?;
        Ok(Self {
            version: ProjectFormatVersion::supported(manifest.version)?,
        })
    }

    /// Version the archive was written in.
    pub fn version(&self) -> ProjectFormatVersion {
        self.version
    }

    /// Reads the project payload and upgrades it to the current version.
    ///
    /// Only the serialized project state is read; embedded audio and the cover are resolved
    /// by the caller.
    pub fn load<R: Read + Seek>(
        &self,
        archive: &mut ZipArchive<R>,
    ) -> anyhow::Result<ApplicationState> {
        let document = match self.version {
            ProjectFormatVersion::V1 => v1::V1Loader::read(archive)?,
            ProjectFormatVersion::V2 => v2::V2Loader::read(archive)?,
            ProjectFormatVersion::V3 => v3::V3Loader::read(archive)?,
        };
        migration_chain().upgrade(document)?.into_state()
    }

    /// Writes the format manifest and the project payload in the current version.
    ///
    /// Fails without writing the payload when the serialized project would not load back,
    /// such as when it contains a non-finite number.
    pub fn write<W: Write + Seek>(
        zip: &mut ZipWriter<W>,
        state: &ApplicationState,
        options: SimpleFileOptions,
    ) -> anyhow::Result<()> {
        let payload = v3::V3Loader::encode(state)?;
        let manifest = serde_json::to_vec(&FormatManifest {
            version: ProjectFormatVersion::CURRENT.number(),
        })?;
        zip.start_file(FORMAT_ENTRY, options)?;
        zip.write_all(&manifest)?;
        zip.start_file(v3::V3Loader::ENTRY, options)?;
        zip.write_all(&payload)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
