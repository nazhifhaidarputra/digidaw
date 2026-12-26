use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use karbeat_core::core::project::PluginTarget;
use karbeat_host::PluginState;

/// How long after a change a plugin may still report consequences of it.
const ECHO_TIME: Duration = Duration::from_millis(300);
/// The same after its whole state was replaced, which can load samples or presets.
const RESTORE_ECHO_TIME: Duration = Duration::from_secs(1);

/// What the control side knows about plugin parameters, whose values live in the plugins.
///
/// Undo needs the value a parameter had before the user moved it, which the audio thread cannot
/// be asked for on every step of a drag.
#[derive(Debug, Default)]
pub struct PluginControls {
    /// Values the user gave the parameters, without what automation adds.
    values: HashMap<PluginTarget, HashMap<u32, f32>>,
    /// Drags in progress, with the number of the gesture each belongs to.
    drags: HashMap<(PluginTarget, u32), u64>,
    /// Gesture that drags begun now join: the last one, until one of its controls moves.
    waiting: Option<u64>,
    /// Settings of external plugins that only their saved state describes.
    pub hosted: HostedStates,
}

/// Why the state of an external plugin is compared with the last known one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateCheck {
    /// The plugin reported a change.
    Reported,
    /// Its editor was closed, which is the last chance to notice an unreported change.
    EditorClosed,
}

/// Control changes an undo or redo asks an external plugin for.
#[derive(Clone, Debug)]
pub enum HostedRequest {
    /// Take back a saved state.
    RestoreState(PluginTarget, PluginState),
    /// Set a normalized parameter.
    SetParameter(PluginTarget, u32, f32),
}

impl HostedRequest {
    /// The plugin that is asked.
    pub fn target(&self) -> PluginTarget {
        match self {
            Self::RestoreState(target, _) | Self::SetParameter(target, ..) => *target,
        }
    }
}

/// What undo knows about the saved states of external plugins.
#[derive(Debug, Default)]
pub struct HostedStates {
    /// The last state captured from each plugin.
    known: HashMap<PluginTarget, Arc<PluginState>>,
    /// Plugins whose state is due for a check, and since when.
    checks: HashMap<PluginTarget, (StateCheck, Instant)>,
    /// Until when changes a plugin reports are consequences of a change already known.
    echoes: HashMap<PluginTarget, Instant>,
    /// Until when a plugin may still be taking back a whole state.
    restoring: HashMap<PluginTarget, Instant>,
    /// Requests of the last undo or redo, in order. They wait until the project is unlocked,
    /// since a plugin can take seconds to load a state.
    pub requests: Vec<HostedRequest>,
}

impl HostedStates {
    /// The last state captured from a plugin.
    pub fn known(&self, target: PluginTarget) -> Option<Arc<PluginState>> {
        self.known.get(&target).map(Arc::clone)
    }

    /// Remembers a state just captured from a plugin.
    pub fn set_known(&mut self, target: PluginTarget, state: Arc<PluginState>) {
        self.known.insert(target, state);
    }

    /// Notes a change that is recorded already, so that what the plugin reports because of it is
    /// not taken for another one.
    pub fn expect_echo(&mut self, target: PluginTarget, now: Instant) {
        self.extend_echo(target, after(now, ECHO_TIME));
    }

    /// Like [`Self::expect_echo`], after the plugin was given a whole state.
    pub fn expect_restore_echo(&mut self, target: PluginTarget, now: Instant) {
        let until = after(now, RESTORE_ECHO_TIME);
        self.extend_echo(target, until);
        self.restoring.insert(target, until);
    }

    /// Whether a plugin may still be moving its own controls to take back a state.
    pub fn is_restoring(&self, target: PluginTarget, now: Instant) -> bool {
        self.restoring
            .get(&target)
            .is_some_and(|until| now < *until)
    }

    /// Forgets a plugin that was removed.
    pub fn forget(&mut self, target: PluginTarget) {
        self.known.remove(&target);
        self.checks.remove(&target);
        self.echoes.remove(&target);
        self.restoring.remove(&target);
    }

    fn extend_echo(&mut self, target: PluginTarget, until: Instant) {
        let echo = self.echoes.entry(target).or_insert(until);
        *echo = until.max(*echo);
    }

    /// Whether a change reported now is a consequence of a known one.
    pub fn is_echo(&self, target: PluginTarget, now: Instant) -> bool {
        self.echoes.get(&target).is_some_and(|until| now < *until)
    }

    /// Asks for the state of a plugin to be compared with the known one.
    pub fn request_check(&mut self, target: PluginTarget, check: StateCheck, now: Instant) {
        let due = self.checks.entry(target).or_insert((check, now));
        due.1 = now;
        if check == StateCheck::Reported {
            due.0 = check;
        }
    }

    /// Whether any plugin waits for a check.
    pub fn has_checks(&self) -> bool {
        !self.checks.is_empty()
    }

    /// Takes the checks requested at or before `settled`.
    pub fn take_checks(&mut self, settled: Instant) -> Vec<(PluginTarget, StateCheck)> {
        self.checks
            .extract_if(|_, (_, since)| *since <= settled)
            .map(|(target, (check, _))| (target, check))
            .collect()
    }
}

impl PluginControls {
    /// Whether the values of `target` are known.
    pub fn knows(&self, target: PluginTarget) -> bool {
        self.values.contains_key(&target)
    }

    /// The last value of a parameter, when it is known.
    pub fn value(&self, target: PluginTarget, param_id: u32) -> Option<f32> {
        self.values.get(&target)?.get(&param_id).copied()
    }

    /// Remembers the value of a parameter.
    pub fn set_value(&mut self, target: PluginTarget, param_id: u32, value: f32) {
        self.values
            .entry(target)
            .or_default()
            .insert(param_id, value);
    }

    /// Remembers the values a plugin was found with, keeping the ones known already.
    pub fn learn(&mut self, target: PluginTarget, values: impl IntoIterator<Item = (u32, f32)>) {
        let known = self.values.entry(target).or_default();
        for (param_id, value) in values {
            known.entry(param_id).or_insert(value);
        }
    }

    /// Parameters of `target` with known values.
    pub fn values_of(&self, target: PluginTarget) -> Vec<(u32, f32)> {
        let values = self.values.get(&target).into_iter().flatten();
        values
            .map(|(param_id, value)| (*param_id, *value))
            .collect()
    }

    /// Forgets the parameter values of `target`, whose whole state was replaced.
    pub fn forget_values(&mut self, target: PluginTarget) {
        self.values.remove(&target);
    }

    /// Whether the user is dragging a control of `target`.
    pub fn is_dragging(&self, target: PluginTarget) -> bool {
        self.drags.keys().any(|(dragged, _)| *dragged == target)
    }

    /// Forgets everything, when the plugins are replaced by others.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Starts a drag. `number` is called for the number of a new gesture. Controls grabbed
    /// together, before either moves, share one.
    pub fn begin_drag(
        &mut self,
        target: PluginTarget,
        param_id: u32,
        number: impl FnOnce() -> u64,
    ) {
        let gesture = *self.waiting.get_or_insert_with(number);
        self.drags.insert((target, param_id), gesture);
    }

    /// Ends a drag.
    pub fn end_drag(&mut self, target: PluginTarget, param_id: u32) {
        self.drags.remove(&(target, param_id));
        self.waiting = None;
    }

    /// The gesture a moving parameter belongs to, if it is being dragged.
    pub fn moving(&mut self, target: PluginTarget, param_id: u32) -> Option<u64> {
        self.waiting = None;
        self.drags.get(&(target, param_id)).copied()
    }
}

fn after(now: Instant, time: Duration) -> Instant {
    now.checked_add(time).unwrap_or(now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use karbeat_core::shared::id::EffectId;

    #[test]
    fn controls_grabbed_together_share_a_gesture_and_later_ones_do_not() {
        let target = PluginTarget::MasterEffect(EffectId::from_u64(1));
        let mut last = 0;
        let mut number = || {
            last += 1;
            last
        };
        let mut controls = PluginControls::default();
        controls.begin_drag(target, 1, &mut number);
        controls.begin_drag(target, 2, &mut number);
        assert_eq!(controls.moving(target, 1), Some(1));
        assert_eq!(controls.moving(target, 2), Some(1));

        // The second drag never reported its end, which must not affect the next one.
        controls.end_drag(target, 1);
        controls.begin_drag(target, 1, &mut number);
        assert_eq!(controls.moving(target, 1), Some(2));
        assert_eq!(controls.moving(target, 3), None);
    }
}
