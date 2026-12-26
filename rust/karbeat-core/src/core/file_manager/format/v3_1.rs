//! Format v3.1: v3 with track groups.

use super::{MigrationStep, ProjectDocument, ProjectFormatVersion};

/// Upgrades a v3 project to v3.1.
///
/// v3.1 adds the project's `track_groups` and each track's `group`. A v3 project has neither, so
/// all of its tracks start ungrouped, which is what the missing fields decode to.
pub(super) struct V3ToV3_1;

impl MigrationStep for V3ToV3_1 {
    fn source(&self) -> ProjectFormatVersion {
        ProjectFormatVersion::V3
    }

    fn target(&self) -> ProjectFormatVersion {
        ProjectFormatVersion::V3_1
    }

    fn migrate(&self, document: ProjectDocument) -> anyhow::Result<ProjectDocument> {
        Ok(ProjectDocument {
            version: ProjectFormatVersion::V3_1,
            ..document
        })
    }
}
