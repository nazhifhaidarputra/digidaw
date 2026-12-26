//! Records of pool entries that keep only what an edit changed.

use std::{fmt::Debug, hash::Hash};

use slotmap::Key;

use super::{HistoryError, actions::swap_slot};
use crate::core::project::{Pool, Recorded};

/// A value of which history keeps only the parts an edit changed.
///
/// For values too large to copy into every step, and for values holding state that changes
/// without an edit, which undo must leave alone.
pub(super) trait InParts: Recorded + Debug {
    /// The changed parts, as they are on the other side of the edit.
    type Parts: Debug;

    /// The parts of `before` that differ from `now`, or `None` when nothing differs.
    fn changed_parts(before: Self, now: &Self) -> Option<Self::Parts>;

    /// Exchanges the parts with the value. Doing it twice changes nothing.
    fn swap_parts(&mut self, parts: &mut Self::Parts) -> Result<(), HistoryError>;
}

/// An entry as it is on the other side of an edit.
#[derive(Debug)]
pub(super) enum Other<T: InParts> {
    /// The entry exists only on one side; `Some` while that is the other one.
    Whole(Option<Box<T>>),
    /// The entry exists on both sides and differs in these parts.
    Parts(T::Parts),
}

impl<T: InParts> Other<T> {
    /// `None` when nothing differs.
    pub(super) fn new(before: Option<T>, now: Option<&T>) -> Option<Self> {
        match (before, now) {
            (Some(before), Some(now)) => T::changed_parts(before, now).map(Self::Parts),
            (before, _) => Some(Self::Whole(before.map(Box::new))),
        }
    }
}

/// Changed entries of one pool, as they are on the other side of an edit.
#[derive(Debug)]
pub(super) struct PartsSwap<K, T: InParts> {
    entries: Vec<(K, Other<T>)>,
}

impl<K: Key + Hash, T: InParts> PartsSwap<K, T> {
    /// Ends the recording of `pool` and keeps what changed.
    pub(super) fn stop_recording(pool: &mut Pool<K, T>) -> Self {
        Self {
            entries: pool
                .stop_recording()
                .into_iter()
                .filter_map(|(key, before)| Some((key, Other::new(before, pool.get(key))?)))
                .collect(),
        }
    }

    pub(super) fn swap(
        &mut self,
        pool: &mut Pool<K, T>,
        kind: &'static str,
    ) -> Result<(), HistoryError> {
        let pool = pool.unrecorded();
        for (key, other) in &mut self.entries {
            match other {
                Other::Whole(other) => {
                    let mut whole = other.take().map(|value| *value);
                    swap_slot(pool, *key, &mut whole, kind)?;
                    *other = whole.map(Box::new);
                }
                Other::Parts(parts) => pool
                    .get_mut(*key)
                    .ok_or(HistoryError::missing(kind))?
                    .swap_parts(parts)?,
            }
        }
        Ok(())
    }
}

impl<K: Copy, T: InParts> PartsSwap<K, T> {
    pub(super) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(super) fn entries(&self) -> impl Iterator<Item = (K, &Other<T>)> {
        self.entries.iter().map(|(key, other)| (*key, other))
    }

    /// Keys of entries that exist only on one side of the edit.
    pub(super) fn whole_keys(&self) -> impl Iterator<Item = K> {
        self.entries()
            .filter(|(_, other)| matches!(other, Other::Whole(_)))
            .map(|(key, _)| key)
    }
}
