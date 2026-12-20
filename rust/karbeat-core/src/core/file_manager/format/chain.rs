//! The chain of responsibility that upgrades project documents one version at a time.

use super::{ProjectDocument, ProjectFormatVersion};

/// One upgrade, from [`Self::source`] to the version after it.
pub(crate) trait MigrationStep {
    /// Version of the documents this step upgrades.
    fn source(&self) -> ProjectFormatVersion;

    /// Version of the documents this step produces.
    fn target(&self) -> ProjectFormatVersion;

    /// Upgrades `document`, which is at [`Self::source`], to [`Self::target`].
    fn migrate(&self, document: ProjectDocument) -> anyhow::Result<ProjectDocument>;
}

/// A link of the migration chain: handles the documents its step upgrades and passes every
/// document on to the next link.
pub(crate) struct MigrationHandler {
    step: Box<dyn MigrationStep>,
    next: Option<Box<MigrationHandler>>,
}

impl MigrationHandler {
    pub fn new(step: Box<dyn MigrationStep>) -> Self {
        Self { step, next: None }
    }

    /// This chain with `next` appended at its end.
    #[must_use]
    pub fn then(mut self, next: MigrationHandler) -> Self {
        match self.next.take() {
            Some(rest) => self.next = Some(Box::new(rest.then(next))),
            None => self.next = Some(Box::new(next)),
        }
        self
    }

    /// Upgrades `document` with this link's step when it is at the step's source version,
    /// then hands the result to the rest of the chain.
    pub fn handle(&self, document: ProjectDocument) -> anyhow::Result<ProjectDocument> {
        let document = if document.version == self.step.source() {
            let (source, target) = (self.step.source(), self.step.target());
            tracing::info!(
                "Upgrading project from format v{} to v{}",
                source.number(),
                target.number()
            );
            let migrated = self.step.migrate(document)?;
            anyhow::ensure!(
                migrated.version == target,
                "Upgrading a project from format v{} produced v{} instead of v{}",
                source.number(),
                migrated.version.number(),
                target.number()
            );
            migrated
        } else {
            document
        };
        match &self.next {
            Some(next) => next.handle(document),
            None => Ok(document),
        }
    }

    /// Runs `document` through the chain and requires it to come out at the current version.
    pub fn upgrade(&self, document: ProjectDocument) -> anyhow::Result<ProjectDocument> {
        let document = self.handle(document)?;
        anyhow::ensure!(
            document.version == ProjectFormatVersion::CURRENT,
            "No upgrade leads from project format v{} to v{}",
            document.version.number(),
            ProjectFormatVersion::CURRENT.number()
        );
        Ok(document)
    }
}
