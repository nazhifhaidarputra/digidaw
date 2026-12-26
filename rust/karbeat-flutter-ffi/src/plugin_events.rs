//! Records what the user changes inside external plugins.

use std::{
    sync::{
        Arc, Weak,
        mpsc::{Receiver, RecvTimeoutError},
    },
    thread::{Builder, sleep},
    time::{Duration, Instant},
};

use karbeat_audio::context::DawContext as CoreDawContext;
use karbeat_core_api::plugin_history_api::{
    PendingStateChecks, begin_state_checks, commit_state_checks, execute_state_checks,
    record_plugin_events,
};
use karbeat_host::{PluginEvent, listen_to_plugins};

use crate::api::context::{DawContext, DawSessionInner, ProjectOperationGuard};

/// How often changed plugins are looked at while nothing else happens.
const CHECK_INTERVAL: Duration = Duration::from_millis(250);
/// Events this close together are handled at once, as one loaded preset or one drag.
const GATHER_TIME: Duration = Duration::from_millis(20);

/// Starts recording plugin events into the history of `ctx` until its session ends.
pub(crate) fn start_plugin_event_worker(ctx: &DawContext) {
    let events = listen_to_plugins();
    let session = Arc::downgrade(&ctx.inner);
    let started = Builder::new()
        .name("karbeat-plugin-events".into())
        .spawn(move || run_plugin_event_worker(&session, &events));
    if let Err(error) = started {
        tracing::error!("Changes made inside plugins cannot be undone: {error}");
    }
}

/// Holds only a weak session reference while waiting, and exits once the session is dropped.
fn run_plugin_event_worker(session: &Weak<DawSessionInner>, events: &Receiver<PluginEvent>) {
    loop {
        let mut batch = Vec::new();
        match events.recv_timeout(CHECK_INTERVAL) {
            Ok(event) => {
                batch.push(event);
                sleep(GATHER_TIME);
                batch.extend(events.try_iter());
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let Some(inner) = session.upgrade() else {
            return;
        };
        let ctx = DawContext { inner };
        if !batch.is_empty() {
            let operation = ctx.begin_project_operation();
            record_plugin_events(&mut operation.write_core(), &batch, Instant::now());
        }

        if ctx.read().plugin_controls.hosted.has_checks() {
            record_changed_plugins(&ctx.begin_project_operation(), begin_state_checks);
        }
    }
}

/// Records a step for each plugin `begin` finds changed. The project stays unlocked while the
/// plugins save their states.
pub(crate) fn record_changed_plugins(
    operation: &ProjectOperationGuard<'_>,
    begin: impl FnOnce(&mut CoreDawContext, Instant) -> Option<PendingStateChecks>,
) {
    let pending = begin(&mut operation.write_core(), Instant::now());
    if let Some(pending) = pending {
        let completed = execute_state_checks(pending);
        commit_state_checks(&mut operation.write_core(), completed);
    }
}
