use slotmap::Key;

use super::swap_slot;
use crate::core::{
    history::HistoryError,
    project::{Pool, Recorded},
};
use std::{hash::Hash, mem::take};

/// Changed entries of one slot map, as they are on the other side of an edit.
///
/// `None` marks a key that is vacant there: created by the edit, or deleted by it (depending on
/// the side). Swapping exchanges every entry with the pool, so the same call undoes and redoes.
#[derive(Debug)]
pub(crate) struct PoolSwap<K: Key, V> {
    entries: Box<[(K, Option<V>)]>,
}

impl<K: Key, V> PoolSwap<K, V> {
    /// Builds a swap from each key's value on the other side of the edit.
    pub(crate) fn from_entries(entries: Vec<(K, Option<V>)>) -> Self {
        Self {
            entries: entries.into_boxed_slice(),
        }
    }

    /// The touched keys with their value on the other side of the edit.
    pub(crate) fn entries(&self) -> impl Iterator<Item = (K, Option<&V>)> + '_ {
        self.entries
            .iter()
            .map(|(key, other)| (*key, other.as_ref()))
    }

    /// Keys this swap touches.
    pub(crate) fn keys(&self) -> impl Iterator<Item = K> + '_ {
        self.entries.iter().map(|(key, _)| *key)
    }

    pub(crate) fn swap(
        &mut self,
        pool: &mut Pool<K, V>,
        kind: &'static str,
    ) -> Result<(), HistoryError>
    where
        K: Hash,
        V: Recorded,
    {
        let pool = pool.unrecorded();
        for (key, other) in &mut self.entries {
            swap_slot(pool, *key, other, kind)?;
        }
        Ok(())
    }

    /// Adds the entries of `later`, a change made right after this one, that this one leaves
    /// alone. Entries both changed keep the value from before the first change.
    pub(crate) fn absorb(&mut self, later: Self) {
        let mut entries = take(&mut self.entries).into_vec();
        for (key, other) in later.entries {
            if !entries.iter().any(|(kept, _)| *kept == key) {
                entries.push((key, other));
            }
        }
        self.entries = entries.into_boxed_slice();
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "pool swap tests fail immediately when a deterministic swap is rejected"
)]
mod tests {
    use super::*;

    slotmap::new_key_type! { struct TestKey; }

    #[test]
    fn created_changed_and_detached_entries_swap_back() {
        let mut pool: Pool<TestKey, i32> = Pool::default();
        let kept = pool.insert(1);
        let changed = pool.insert(2);
        let removed = pool.insert(3);
        pool.start_recording();

        pool[changed] = 20;
        pool.detach(removed);
        let created = pool.insert(4);
        let mut swap = PoolSwap::from_entries(pool.stop_recording());
        assert_eq!(swap.entries.len(), 3);

        swap.swap(&mut pool, "Entry").expect("undo");
        assert_eq!(pool.get(kept), Some(&1));
        assert_eq!(pool.get(changed), Some(&2));
        assert_eq!(pool.get(removed), Some(&3));
        assert_eq!(pool.get(created), None);

        swap.swap(&mut pool, "Entry").expect("redo");
        assert_eq!(pool.get(changed), Some(&20));
        assert_eq!(pool.get(removed), None);
        assert_eq!(pool.get(created), Some(&4));
    }
}
