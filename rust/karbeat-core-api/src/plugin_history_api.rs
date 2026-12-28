//! Undo steps for what the user changes inside external plugins.
//!
//! A knob moved in a plugin's own editor becomes the same step as one moved in the app. Changes
//! that are not parameters, such as a loaded preset, become a step holding the plugin's state
//! before and after. Capturing a state interrupts the plugin, so that waits until playback stops.

use std::{
    collections::HashSet,
    sync::Arc,
    time::{Duration, Instant},
};

use futures_lite::future::block_on;
use karbeat_audio::{
    context::{DawContext, HostedTargetState},
    event::PluginTarget,
    plugin_controls::{HostedRequest, StateCheck},
};
use karbeat_core::core::history::actions::{ControlValue, HostedSettings, HostedStateChanged};
use karbeat_host::{
    ExternalPluginInstanceHandle, HostClient, HostError, HostEvent, PluginEvent, PluginState,
    SetParameterRequest,
};

use crate::external_plugin_api::plugin_instance;

/// How long a plugin must be quiet before its state is captured.
const SETTLE_TIME: Duration = Duration::from_millis(300);
/// More parameters than this changing at once, none of them grabbed, are a loaded preset.
const MOST_KNOBS_AT_ONCE: usize = 8;

/// Records what external plugins reported at about the same time.
pub fn record_plugin_events(ctx: &mut DawContext, events: &[PluginEvent], now: Instant) {
    let events: Vec<_> = events
        .iter()
        .filter_map(|event| Some((target_of(ctx, event.instance)?, event.event)))
        .filter(|(target, event)| !is_restored_value(ctx, *target, event, now))
        .collect();

    // Controls grabbed together belong to one gesture, so all of them are grabbed first.
    for (target, event) in &events {
        if let HostEvent::BeginEdit { parameter, .. } = event {
            let history = &mut ctx.history;
            ctx.plugin_controls
                .begin_drag(*target, *parameter, || history.begin_series());
        }
    }
    let presets = loaded_presets(ctx, &events);
    for (target, event) in &events {
        if let HostEvent::ParameterChanged {
            parameter,
            value,
            edited_from: Some(before),
            ..
        } = event
            && !presets.contains(target)
        {
            ctx.plugin_controls
                .learn(*target, [(*parameter, *before as f32)]);
            record_hosted_parameter(ctx, *target, *parameter, *value as f32, now);
        }
    }
    for target in presets {
        ctx.mark_project_modified();
        let hosted = &mut ctx.plugin_controls.hosted;
        hosted.request_check(target, StateCheck::Reported, now);
    }
    for (target, event) in events {
        match event {
            HostEvent::EndEdit { parameter, .. } => {
                ctx.plugin_controls.end_drag(target, parameter);
                ctx.plugin_controls.hosted.expect_echo(target, now);
            }
            HostEvent::StateChanged { .. } => {
                let controls = &mut ctx.plugin_controls;
                if controls.is_dragging(target) || controls.hosted.is_echo(target, now) {
                    continue;
                }
                controls
                    .hosted
                    .request_check(target, StateCheck::Reported, now);
                ctx.mark_project_modified();
            }
            HostEvent::EditorClosed { .. } => {
                let hosted = &mut ctx.plugin_controls.hosted;
                hosted.request_check(target, StateCheck::EditorClosed, now);
            }
            HostEvent::BeginEdit { .. }
            | HostEvent::ParameterChanged { .. }
            | HostEvent::RestartRequested { .. }
            | HostEvent::QueueOverflow { .. } => {}
        }
    }
}

/// Records a parameter of an external plugin the user set. The plugin has the value already.
pub fn record_hosted_parameter(
    ctx: &mut DawContext,
    target: PluginTarget,
    param_id: u32,
    value: f32,
    now: Instant,
) {
    ctx.record_control(
        "Change Plugin Parameter",
        ControlValue::Plugin {
            target,
            param_id,
            value,
        },
    );
    ctx.plugin_controls.hosted.expect_echo(target, now);
}

/// The slot an instance is installed in.
fn target_of(ctx: &DawContext, instance: ExternalPluginInstanceHandle) -> Option<PluginTarget> {
    ctx.hosted_targets
        .iter()
        .find(|(_, state)| active_instance(state) == Some(instance))
        .map(|(target, _)| *target)
}

fn active_instance(state: &HostedTargetState) -> Option<ExternalPluginInstanceHandle> {
    match state {
        HostedTargetState::Active(active) => Some(active.state().instance),
        HostedTargetState::Transitioning(_) | HostedTargetState::Failed(_) => None,
    }
}

/// Whether `event` is a plugin moving its own control because undo gave it a state.
fn is_restored_value(
    ctx: &DawContext,
    target: PluginTarget,
    event: &HostEvent,
    now: Instant,
) -> bool {
    matches!(event, HostEvent::ParameterChanged { .. })
        && !ctx.plugin_controls.is_dragging(target)
        && ctx.plugin_controls.hosted.is_restoring(target, now)
}

/// Plugins that changed parameters nobody grabbed, together with other settings or too many at
/// once for a hand on their knobs.
fn loaded_presets(ctx: &DawContext, events: &[(PluginTarget, HostEvent)]) -> HashSet<PluginTarget> {
    let mut changed = HashSet::new();
    for (target, event) in events {
        if let HostEvent::ParameterChanged {
            parameter,
            edited_from: Some(_),
            ..
        } = event
            && !ctx.plugin_controls.is_dragging(*target)
        {
            changed.insert((*target, *parameter));
        }
    }
    let count = |target| changed.iter().filter(|(other, _)| *other == target).count();
    let changed_state = |target| {
        events.iter().any(|(other, event)| {
            *other == target && matches!(event, HostEvent::StateChanged { .. })
        })
    };
    changed
        .iter()
        .map(|(target, _)| *target)
        .filter(|target| changed_state(*target) || count(*target) > MOST_KNOBS_AT_ONCE)
        .collect()
}

/// A plugin whose state is about to be captured.
struct StateCapture {
    target: PluginTarget,
    instance: ExternalPluginInstanceHandle,
    check: StateCheck,
    known: Option<Arc<PluginState>>,
}

/// Plugins whose states are about to be captured.
pub struct PendingStateChecks {
    client: HostClient,
    captures: Vec<StateCapture>,
}

/// States captured from plugins.
pub struct CompletedStateChecks {
    captured: Vec<(StateCapture, Result<CapturedState, HostError>)>,
}

struct CapturedState {
    state: PluginState,
    /// Whether the plugin saves the same state when nothing changed.
    repeatable: bool,
}

/// Collects the plugins that changed and have been quiet since. `None` when there are none, and
/// while playing.
pub fn begin_state_checks(ctx: &mut DawContext, now: Instant) -> Option<PendingStateChecks> {
    if ctx.heard_transport.is_playing() || !ctx.plugin_controls.hosted.has_checks() {
        return None;
    }
    let settled = now.checked_sub(SETTLE_TIME)?;
    take_state_checks(ctx, settled)
}

/// Like [`begin_state_checks`], without waiting for the plugins to be quiet: the next undo must
/// not skip a change that was just made.
pub fn begin_state_checks_before_undo(
    ctx: &mut DawContext,
    now: Instant,
) -> Option<PendingStateChecks> {
    if ctx.heard_transport.is_playing() {
        return None;
    }
    take_state_checks(ctx, now)
}

fn take_state_checks(ctx: &mut DawContext, settled: Instant) -> Option<PendingStateChecks> {
    let captures: Vec<_> = ctx
        .plugin_controls
        .hosted
        .take_checks(settled)
        .into_iter()
        .filter_map(|(target, check)| {
            Some(StateCapture {
                target,
                instance: active_instance(ctx.hosted_targets.get(&target)?)?,
                check,
                known: known_state(ctx, target),
            })
        })
        .collect();
    (!captures.is_empty()).then(|| PendingStateChecks {
        client: ctx.external_plugins.clone(),
        captures,
    })
}

/// The state a plugin had before it changed: the last captured one, or the one it was loaded with.
fn known_state(ctx: &DawContext, target: PluginTarget) -> Option<Arc<PluginState>> {
    ctx.plugin_controls.hosted.known(target).or_else(|| {
        let external = plugin_instance(ctx, target)?.external.as_ref()?;
        external.state.clone().map(Arc::new)
    })
}

/// Captures the states. Call without holding the project, since it can take a while.
pub fn execute_state_checks(pending: PendingStateChecks) -> CompletedStateChecks {
    let PendingStateChecks { client, captures } = pending;
    let captured = captures
        .into_iter()
        .map(|capture| {
            let state = capture_state(&client, &capture);
            (capture, state)
        })
        .collect();
    CompletedStateChecks { captured }
}

fn capture_state(client: &HostClient, capture: &StateCapture) -> Result<CapturedState, HostError> {
    let state = block_on(client.capture_state(capture.instance))?;
    let changed = capture
        .known
        .as_deref()
        .is_some_and(|known| *known != state);
    // A plugin that saves the time, say, never matches itself, so a difference means nothing.
    let repeatable = !changed
        || capture.check == StateCheck::Reported
        || block_on(client.capture_state(capture.instance))? == state;
    Ok(CapturedState { state, repeatable })
}

/// Records a step for each plugin whose state changed.
pub fn commit_state_checks(ctx: &mut DawContext, completed: CompletedStateChecks) {
    for (capture, captured) in completed.captured {
        let target = capture.target;
        let captured = match captured {
            Ok(captured) => captured,
            Err(error) => {
                tracing::warn!("Could not read the settings of a plugin for undo: {error}");
                continue;
            }
        };
        // It was replaced or removed meanwhile.
        if ctx.hosted_targets.get(&target).and_then(active_instance) != Some(capture.instance) {
            continue;
        }

        let state = Arc::new(captured.state);
        let moved = ctx.plugin_controls.values_of(target);
        let explained = !captured.repeatable || !moved.is_empty() || is_automated(ctx, target);
        let recorded = match capture.check {
            StateCheck::Reported => true,
            // Only a difference nothing else explains is a change the plugin failed to report.
            StateCheck::EditorClosed => !explained,
        };
        if let Some(known) = capture.known.filter(|known| recorded && *known != state) {
            let before = HostedSettings {
                state: known,
                moved,
            };
            ctx.push_history(HostedStateChanged::new(target, before, Arc::clone(&state)));
        }
        ctx.plugin_controls.forget_values(target);
        ctx.plugin_controls.hosted.set_known(target, state);
    }
}

fn is_automated(ctx: &DawContext, target: PluginTarget) -> bool {
    ctx.app_state
        .modulation_links
        .values()
        .any(|link| link.prop.target.as_plugin_target() == Some(target))
}

/// What the last undo or redo asks external plugins for.
pub struct PendingRestores {
    client: HostClient,
    requests: Vec<(ExternalPluginInstanceHandle, String, HostedRequest)>,
}

/// The answers of the plugins.
pub struct CompletedRestores {
    targets: Vec<PluginTarget>,
    states: Vec<(PluginTarget, PluginState)>,
    /// Plugins that did not take their settings back, and why.
    failures: Vec<String>,
}

/// Takes the requests of the last undo or redo. `None` when it touched no external plugin.
pub fn begin_restores(ctx: &mut DawContext) -> Option<PendingRestores> {
    let now = Instant::now();
    let requests: Vec<_> = ctx
        .plugin_controls
        .hosted
        .requests
        .split_off(0)
        .into_iter()
        .filter_map(|request| {
            let target = request.target();
            let instance = active_instance(ctx.hosted_targets.get(&target)?)?;
            let name = plugin_instance(ctx, target)?.label();
            ctx.plugin_controls.hosted.expect_restore_echo(target, now);
            Some((instance, name, request))
        })
        .collect();
    (!requests.is_empty()).then(|| PendingRestores {
        client: ctx.external_plugins.clone(),
        requests,
    })
}

/// Hands the settings to the plugins, in order. Call without holding the project.
pub fn execute_restores(pending: PendingRestores) -> CompletedRestores {
    let PendingRestores { client, requests } = pending;
    let mut completed = CompletedRestores {
        targets: Vec::new(),
        states: Vec::new(),
        failures: Vec::new(),
    };
    for (instance, name, request) in requests {
        let target = request.target();
        let result = match request {
            HostedRequest::RestoreState(_, state) => {
                block_on(client.restore_state(instance, state)).map(|()| {
                    // A plugin may write the same settings differently than it read them.
                    if let Ok(state) = block_on(client.capture_state(instance)) {
                        completed.states.push((target, state));
                    }
                })
            }
            HostedRequest::SetParameter(_, parameter, value) => {
                block_on(client.set_parameter(SetParameterRequest {
                    instance,
                    parameter,
                    value: f64::from(value).clamp(0.0, 1.0),
                }))
            }
        };
        completed.targets.push(target);
        if let Err(error) = result {
            completed
                .failures
                .push(format!("{name} did not take its settings back: {error}"));
        }
    }
    completed
}

/// Remembers what the plugins have now. Fails with a message for the user when one of them
/// refused.
pub fn commit_restores(ctx: &mut DawContext, completed: CompletedRestores) -> Result<(), String> {
    let now = Instant::now();
    let hosted = &mut ctx.plugin_controls.hosted;
    for target in completed.targets {
        hosted.expect_restore_echo(target, now);
    }
    for (target, state) in completed.states {
        hosted.set_known(target, Arc::new(state));
    }
    if completed.failures.is_empty() {
        Ok(())
    } else {
        Err(completed.failures.join("\n"))
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "test fixtures hold the plugin they install"
)]
mod tests {
    use karbeat_core::core::project::plugin::{ExternalPluginInstance, PluginInstance};
    use karbeat_host::{
        HostInstanceId, PluginDescriptor, PluginFormat, PluginIdentity, PluginKind,
    };

    use super::*;
    use crate::{redo, undo};

    const INSTANCE: ExternalPluginInstanceHandle = ExternalPluginInstanceHandle {
        format: PluginFormat::Clap,
        id: HostInstanceId(7),
    };

    fn state(byte: u8) -> PluginState {
        PluginState {
            version: 1,
            identity: PluginIdentity {
                format: PluginFormat::Clap,
                native_id: "fixture".into(),
            },
            component: vec![byte; 4],
            controller: None,
        }
    }

    /// A project whose master bus holds an external effect with state 0.
    fn hosted_ctx() -> (DawContext, PluginTarget) {
        let mut ctx = DawContext::new();
        let effects = &mut ctx.app_state.unrecorded().mixer.master_bus.effects;
        let effect = effects.insert(PluginInstance {
            name: "Fixture".into(),
            external: Some(ExternalPluginInstance {
                descriptor: PluginDescriptor {
                    identity: state(0).identity,
                    path: "/fixture.clap".into(),
                    name: "Fixture".into(),
                    vendor: "Fixture".into(),
                    version: "1".into(),
                    kind: PluginKind::Effect,
                },
                state: Some(state(0)),
            }),
            ..Default::default()
        });
        let target = PluginTarget::MasterEffect(effect);
        ctx.activate_hosted_target(target, INSTANCE);
        (ctx, target)
    }

    fn report(ctx: &mut DawContext, events: &[HostEvent], now: Instant) {
        let events: Vec<_> = events
            .iter()
            .map(|&event| PluginEvent {
                instance: INSTANCE,
                event,
            })
            .collect();
        record_plugin_events(ctx, &events, now);
    }

    fn begin(parameter: u32) -> HostEvent {
        HostEvent::BeginEdit {
            instance: INSTANCE.id,
            parameter,
        }
    }

    fn changed(parameter: u32, from: f64, value: f64) -> HostEvent {
        HostEvent::ParameterChanged {
            instance: INSTANCE.id,
            parameter,
            value,
            edited_from: Some(from),
        }
    }

    fn end(parameter: u32) -> HostEvent {
        HostEvent::EndEdit {
            instance: INSTANCE.id,
            parameter,
        }
    }

    const STATE_CHANGED: HostEvent = HostEvent::StateChanged {
        instance: INSTANCE.id,
    };
    const EDITOR_CLOSED: HostEvent = HostEvent::EditorClosed {
        instance: INSTANCE.id,
    };

    /// Runs the due checks against a plugin that now saves `state`.
    fn check(ctx: &mut DawContext, now: Instant, state: PluginState, repeatable: bool) {
        let pending = begin_state_checks(ctx, now + SETTLE_TIME).unwrap();
        let captured = pending
            .captures
            .into_iter()
            .map(|capture| {
                let state = state.clone();
                (capture, Ok(CapturedState { state, repeatable }))
            })
            .collect();
        commit_state_checks(ctx, CompletedStateChecks { captured });
    }

    /// What an undo or redo asks the plugin for: the first byte of a state, or a parameter.
    fn requests(ctx: &mut DawContext) -> Vec<(Option<u8>, Option<(u32, f32)>)> {
        begin_restores(ctx)
            .into_iter()
            .flat_map(|pending| pending.requests)
            .map(|(_, _, request)| match request {
                HostedRequest::RestoreState(_, state) => (state.component.first().copied(), None),
                HostedRequest::SetParameter(_, id, value) => (None, Some((id, value))),
            })
            .collect()
    }

    #[test]
    fn a_knob_dragged_in_a_plugin_is_one_step() {
        let (mut ctx, _) = hosted_ctx();
        let now = Instant::now();
        report(&mut ctx, &[begin(3), changed(3, 0.25, 0.5)], now);
        report(&mut ctx, &[changed(3, 0.5, 0.75)], now);
        // Plugins often report the state a knob changed as well.
        report(&mut ctx, &[STATE_CHANGED, end(3)], now);
        assert_eq!(ctx.history.undo_stack.len(), 1);
        assert!(!ctx.app_state.session.is_saved());
        assert!(!ctx.plugin_controls.hosted.has_checks());

        undo(&mut ctx).unwrap();
        assert_eq!(requests(&mut ctx), [(None, Some((3, 0.25)))]);
        redo(&mut ctx).unwrap();
        assert_eq!(requests(&mut ctx), [(None, Some((3, 0.75)))]);
    }

    #[test]
    fn a_loaded_preset_restores_the_state_and_the_knobs_from_before() {
        let (mut ctx, _) = hosted_ctx();
        let now = Instant::now();
        report(&mut ctx, &[begin(3), changed(3, 0.25, 0.5), end(3)], now);

        let later = now + Duration::from_secs(5);
        report(&mut ctx, &[STATE_CHANGED], later);
        check(&mut ctx, later, state(1), true);
        assert_eq!(ctx.history.undo_stack.len(), 2);

        undo(&mut ctx).unwrap();
        let expected = [(Some(0), None), (None, Some((3, 0.5)))];
        assert_eq!(requests(&mut ctx), expected);
        undo(&mut ctx).unwrap();
        assert_eq!(requests(&mut ctx), [(None, Some((3, 0.25)))]);
        redo(&mut ctx).unwrap();
        redo(&mut ctx).unwrap();
        assert_eq!(
            requests(&mut ctx),
            [(None, Some((3, 0.5))), (Some(1), None)]
        );
    }

    #[test]
    fn many_knobs_at_once_are_a_preset() {
        let (mut ctx, _) = hosted_ctx();
        let now = Instant::now();
        let events: Vec<_> = (0..20).map(|id| changed(id, 0.0, 1.0)).collect();
        report(&mut ctx, &events, now);
        assert!(ctx.history.undo_stack.is_empty());
        check(&mut ctx, now, state(1), true);
        assert_eq!(ctx.history.undo_stack.len(), 1);
    }

    #[test]
    fn unchanged_and_unrepeatable_states_record_nothing() {
        let (mut ctx, _) = hosted_ctx();
        let now = Instant::now();
        report(&mut ctx, &[STATE_CHANGED], now);
        check(&mut ctx, now, state(0), true);
        report(&mut ctx, &[EDITOR_CLOSED], now);
        check(&mut ctx, now, state(1), false);
        assert!(ctx.history.undo_stack.is_empty());

        // The editor closed after a change it never reported.
        report(&mut ctx, &[EDITOR_CLOSED], now);
        check(&mut ctx, now, state(2), true);
        assert_eq!(ctx.history.undo_stack.len(), 1);
    }

    #[test]
    fn what_a_plugin_reports_because_of_an_undo_is_not_a_change() {
        let (mut ctx, _) = hosted_ctx();
        let now = Instant::now();
        report(&mut ctx, &[STATE_CHANGED], now);
        check(&mut ctx, now, state(1), true);
        undo(&mut ctx).unwrap();
        assert_eq!(requests(&mut ctx), [(Some(0), None)]);

        report(
            &mut ctx,
            &[STATE_CHANGED, changed(3, 0.0, 1.0)],
            Instant::now(),
        );
        assert!(!ctx.plugin_controls.hosted.has_checks());
        assert_eq!(ctx.history.redo_stack.len(), 1);
    }

    #[test]
    fn a_plugin_that_refuses_its_settings_is_reported() {
        let (mut ctx, target) = hosted_ctx();
        ctx.plugin_controls
            .hosted
            .requests
            .push(HostedRequest::RestoreState(target, state(1)));
        // This context has no plugin host, so every request fails.
        let completed = execute_restores(begin_restores(&mut ctx).unwrap());
        let message = commit_restores(&mut ctx, completed).unwrap_err();
        assert!(message.contains("Fixture"), "{message}");
    }
}
