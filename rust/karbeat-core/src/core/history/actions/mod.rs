//! Concrete [`HistoryAction`](super::HistoryAction) implementations.
//!
//! Edits are recorded by [`ApplicationState::edit`](crate::core::project::ApplicationState::edit),
//! so an action is only written by hand for edits whose reverse is much smaller than what they
//! touch; they are run with [`Edit::apply`](super::Edit::apply).

use std::mem::replace;

use slotmap::{Key, SlotMap};

use super::HistoryError;

mod batch;
mod clips;
mod controls;
mod hosted;
mod pools;

pub(crate) use pools::PoolSwap;

pub use batch::Batch;
pub use clips::ClipsRifted;
pub use controls::{
    ControlValue, ControlsMoved, PluginSettings, PluginStateChanged, SamplerSourceChanged,
};
pub use hosted::{HostedSettings, HostedStateChanged};

/// Swaps one pool slot with the value history holds for the other side of an edit.
///
/// `other` is the slot's value on the other side; `None` means the key is vacant there. After the
/// call `other` holds what the project held before, and the project holds what `other` held.
pub(crate) fn swap_slot<K: Key, V>(
    pool: &mut SlotMap<K, V>,
    key: K,
    other: &mut Option<V>,
    kind: &'static str,
) -> Result<(), HistoryError> {
    match (pool.get_mut(key), other.take()) {
        (Some(current), Some(value)) => *other = Some(replace(current, value)),
        (Some(_), None) => *other = pool.detach(key),
        (None, Some(value)) => reattach(pool, key, value, kind)?,
        (None, None) => return Err(HistoryError::missing(kind)),
    }
    Ok(())
}

/// Puts a detached value back under its original key.
pub(crate) fn reattach<K: Key, V>(
    pool: &mut SlotMap<K, V>,
    key: K,
    value: V,
    kind: &'static str,
) -> Result<(), HistoryError> {
    if pool.contains_key(key) {
        return Err(HistoryError::Rejected(format!(
            "{kind} is already present and cannot be restored"
        )));
    }
    pool.reattach(key, value);
    Ok(())
}
