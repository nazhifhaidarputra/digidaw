//! A project payload on its way through the migration chain.

use anyhow::Context;

use super::ProjectFormatVersion;
use crate::core::project::ApplicationState;

/// The payload of a project document, in whichever form its last reader or step left it.
#[derive(Debug)]
pub(crate) enum DocumentBody {
    /// Raw JSON, before typed decoding.
    Json(serde_json::Value),
    /// Decoded project state.
    State(Box<ApplicationState>),
}

/// A project payload and the format version its contents follow.
#[derive(Debug)]
pub(crate) struct ProjectDocument {
    pub version: ProjectFormatVersion,
    pub body: DocumentBody,
}

impl ProjectDocument {
    pub fn json(version: ProjectFormatVersion, document: serde_json::Value) -> Self {
        Self {
            version,
            body: DocumentBody::Json(document),
        }
    }

    pub fn state(version: ProjectFormatVersion, state: ApplicationState) -> Self {
        Self {
            version,
            body: DocumentBody::State(Box::new(state)),
        }
    }

    /// The payload decoded with the current Rust types.
    pub fn into_state(self) -> anyhow::Result<ApplicationState> {
        match self.body {
            DocumentBody::State(state) => Ok(*state),
            DocumentBody::Json(document) => serde_json::from_value(document).with_context(|| {
                format!(
                    "Failed to deserialize the format v{} project",
                    self.version.number()
                )
            }),
        }
    }
}
