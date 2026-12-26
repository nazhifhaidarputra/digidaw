//! Delivery of plugin events from the native UI thread to the application.

use std::sync::{
    Mutex, PoisonError,
    mpsc::{Receiver, SyncSender, TrySendError, sync_channel},
};

use crate::{ExternalPluginInstanceHandle, HostEvent};

/// Events that can wait for the listener.
const EVENT_CAPACITY: usize = 4096;

static LISTENER: Mutex<Option<SyncSender<PluginEvent>>> = Mutex::new(None);

/// Something a hosted plugin reported.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PluginEvent {
    /// The plugin that reported it.
    pub instance: ExternalPluginInstanceHandle,
    /// What it reported.
    pub event: HostEvent,
}

/// Receives the events of every hosted plugin from now on. Replaces the previous listener, whose
/// receiver disconnects.
pub fn listen_to_plugins() -> Receiver<PluginEvent> {
    let (sender, receiver) = sync_channel(EVENT_CAPACITY);
    *LISTENER.lock().unwrap_or_else(PoisonError::into_inner) = Some(sender);
    receiver
}

/// Hands an event to the listener, if there is one. Never waits for it.
pub fn publish_plugin_event(event: PluginEvent) {
    let mut listener = LISTENER.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(sender) = listener.as_ref() else {
        return;
    };
    match sender.try_send(event) {
        Ok(()) => {}
        Err(TrySendError::Full(_)) => {
            tracing::warn!("Too many plugin events are waiting; one was dropped");
        }
        Err(TrySendError::Disconnected(_)) => *listener = None,
    }
}
