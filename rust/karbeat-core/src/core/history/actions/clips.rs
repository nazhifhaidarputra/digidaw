use crate::core::{
    history::{EngineSync, HistoryAction, HistoryError},
    project::{ApplicationState, TimeRift},
};

/// Every clip after a time rift moved later to open it.
///
/// Holds only the rift: no clip starts inside an open one, so moving the clips behind it back
/// restores each start exactly.
#[derive(Debug)]
pub struct ClipsRifted {
    rift: TimeRift,
}

impl ClipsRifted {
    /// Records that the clips after `rift` moved.
    pub fn new(rift: TimeRift) -> Self {
        Self { rift }
    }
}

impl HistoryAction for ClipsRifted {
    fn undo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        app.close_rift_in_clips(self.rift);
        Ok(EngineSync::track_graph())
    }

    fn redo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        app.open_rift_in_clips(self.rift);
        Ok(EngineSync::track_graph())
    }

    fn label(&self) -> &'static str {
        "Time Rift"
    }
}
