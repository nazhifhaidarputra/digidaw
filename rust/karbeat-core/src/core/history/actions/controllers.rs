use crate::core::{
    history::{EngineSync, HistoryAction, HistoryError},
    project::{
        ApplicationState,
        track::controller_lane::{ControllerLane, ControllerTarget},
    },
};
use crate::shared::id::PatternId;

/// One controller lane of a pattern drawn, changed, or removed.
#[derive(Debug)]
pub struct ControllerLaneChanged {
    pattern_id: PatternId,
    target: ControllerTarget,
    /// The lane on the other side of the edit; `None` when it does not exist there.
    lane: Option<ControllerLane>,
}

impl ControllerLaneChanged {
    /// Records an edit from the lane as it was *before* the edit.
    pub fn new(
        pattern_id: PatternId,
        target: ControllerTarget,
        before: Option<ControllerLane>,
    ) -> Self {
        Self {
            pattern_id,
            target,
            lane: before,
        }
    }

    fn swap(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        let pattern = app
            .pattern_pool
            .get_mut(self.pattern_id)
            .ok_or(HistoryError::missing("Pattern"))?;
        self.lane = pattern.replace_controller_lane(self.target, self.lane.take());
        Ok(EngineSync::track_graph())
    }
}

swap_action!(ControllerLaneChanged, "Edit Controller Lane");
