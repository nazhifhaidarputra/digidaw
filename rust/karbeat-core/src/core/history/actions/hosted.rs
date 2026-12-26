use std::sync::Arc;

use karbeat_host::PluginState;

use super::ControlValue;
use crate::core::{
    history::{EngineSync, HistoryAction, HistoryError, PluginSync},
    project::{ApplicationState, PluginTarget},
};

/// Everything an external plugin was set to at one moment.
#[derive(Debug, Clone)]
pub struct HostedSettings {
    /// State the plugin saved. Shared by the steps before and after it.
    pub state: Arc<PluginState>,
    /// Parameters the user moved after that, with their values.
    pub moved: Vec<(u32, f32)>,
}

/// An external plugin changed in a way only its own saved state describes, such as a loaded
/// preset.
#[derive(Debug)]
pub struct HostedStateChanged {
    target: PluginTarget,
    before: HostedSettings,
    after: Arc<PluginState>,
}

impl HostedStateChanged {
    /// Records that the plugin went from `before` to `after`.
    pub fn new(target: PluginTarget, before: HostedSettings, after: Arc<PluginState>) -> Self {
        Self {
            target,
            before,
            after,
        }
    }

    fn restore(
        &self,
        app: &mut ApplicationState,
        state: &Arc<PluginState>,
        moved: &[(u32, f32)],
    ) -> Result<EngineSync, HistoryError> {
        app.plugin_instance_mut(self.target)
            .and_then(|plugin| plugin.external.as_mut())
            .ok_or(HistoryError::missing("Plugin"))?
            .state = Some(PluginState::clone(state));

        let mut sync = EngineSync::plugin(PluginSync::RestoreHostedState(self.target));
        for &(param_id, value) in moved {
            sync.merge(EngineSync::plugin(PluginSync::SetControl(
                ControlValue::Plugin {
                    target: self.target,
                    param_id,
                    value,
                },
            )));
        }
        Ok(sync)
    }
}

impl HistoryAction for HostedStateChanged {
    fn undo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        self.restore(app, &self.before.state, &self.before.moved)
    }

    fn redo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        self.restore(app, &self.after, &[])
    }

    fn label(&self) -> &'static str {
        "Change Plugin Settings"
    }

    fn size_bytes(&self) -> usize {
        // The state before is usually the one the previous step ended with.
        let controller = self.after.controller.as_ref().map_or(0, Vec::len);
        self.after.component.len().saturating_add(controller)
    }
}
