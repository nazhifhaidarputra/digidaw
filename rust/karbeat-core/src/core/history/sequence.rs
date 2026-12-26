use std::{hash::Hash, iter::once, mem::take};

use hashbrown::HashMap;

/// The items two versions of a list do not share, with where they go.
///
/// Swapping takes the items only the current version has out and puts the other version's in, so
/// the same call undoes and redoes. Everything else stays where it is, which keeps the record of
/// a small edit in a long list small.
#[derive(Debug)]
pub(super) struct SequenceSwap<T> {
    /// Positions of the items only the current version has, ascending.
    here: Vec<usize>,
    /// Items only the other version has, by their position there, ascending.
    there: Vec<(usize, T)>,
}

impl<T> SequenceSwap<T> {
    /// What turns `now` back into `before`. An item is shared when `is_same` holds for the items
    /// with its ID and it did not move past another shared one.
    pub(super) fn between<I: Eq + Hash>(
        before: Vec<T>,
        now: &[T],
        id: impl Fn(&T) -> I,
        is_same: impl Fn(&T, &T) -> bool,
    ) -> Self {
        let positions: HashMap<I, usize> = now
            .iter()
            .enumerate()
            .map(|(position, item)| (id(item), position))
            .collect();

        let mut shared = Vec::with_capacity(before.len());
        let mut there = Vec::new();
        for (index, item) in before.into_iter().enumerate() {
            let position = positions.get(&id(&item)).copied().filter(|position| {
                shared.last().is_none_or(|last| last < position)
                    && now.get(*position).is_some_and(|now| is_same(now, &item))
            });
            match position {
                Some(position) => shared.push(position),
                None => there.push((index, item)),
            }
        }

        let mut shared = shared.into_iter().peekable();
        let here = (0..now.len())
            .filter(|position| shared.next_if_eq(position).is_none())
            .collect();
        Self { here, there }
    }

    /// Exchanges the two versions. Returns `false`, leaving `items` alone, when `items` is not
    /// the version this was made for.
    pub(super) fn swap(&mut self, items: &mut Vec<T>) -> bool {
        let shared = items.len().checked_sub(self.here.len());
        let fits = self.here.last().is_none_or(|last| *last < items.len())
            && shared.is_some_and(|shared| {
                let other = shared.saturating_add(self.there.len());
                self.there.last().is_none_or(|(last, _)| *last < other)
            });
        if !fits {
            return false;
        }

        let mut here = take(&mut self.here).into_iter().peekable();
        let mut taken = Vec::with_capacity(here.len());
        let mut kept = Vec::with_capacity(items.len());
        for (position, item) in take(items).into_iter().enumerate() {
            if here.next_if_eq(&position).is_some() {
                taken.push((position, item));
            } else {
                kept.push(item);
            }
        }

        self.here = self.there.iter().map(|(position, _)| *position).collect();
        let mut kept = kept.into_iter();
        items.reserve(kept.len().saturating_add(self.there.len()));
        for (position, item) in take(&mut self.there) {
            let gap = position.saturating_sub(items.len());
            items.extend(kept.by_ref().take(gap).chain(once(item)));
        }
        items.extend(kept);
        self.there = taken;
        true
    }

    /// Whether both versions are the same.
    pub(super) fn is_empty(&self) -> bool {
        self.here.is_empty() && self.there.is_empty()
    }

    /// Number of items the record holds.
    #[cfg(test)]
    pub(super) fn stored(&self) -> usize {
        self.there.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Items are `(id, value)`.
    fn check(before: &[(u32, u32)], now: &[(u32, u32)], stored: usize) {
        let mut swap =
            SequenceSwap::between(before.to_vec(), now, |item| item.0, |a, b| a.1 == b.1);
        assert_eq!(swap.stored(), stored, "{before:?} -> {now:?}");
        assert_eq!(swap.is_empty(), before == now);
        let mut items = now.to_vec();
        for _ in 0..2 {
            assert!(swap.swap(&mut items));
            assert_eq!(items, before);
            assert!(swap.swap(&mut items));
            assert_eq!(items, now);
        }
    }

    #[test]
    fn swapping_restores_items_and_their_order() {
        check(&[(1, 1), (2, 2)], &[(1, 1), (2, 2)], 0);
        check(&[], &[(1, 1), (2, 2)], 0);
        check(&[(1, 1), (2, 2)], &[], 2);
        check(&[(1, 1), (2, 2), (3, 3)], &[(1, 1), (3, 3)], 1);
        check(&[(1, 1), (3, 3)], &[(4, 4), (1, 1), (2, 2), (3, 3)], 0);
        check(&[(1, 1), (2, 2), (3, 3)], &[(1, 1), (3, 3), (2, 9)], 1);
        // Two equal items that only traded places.
        check(&[(1, 5), (2, 5), (3, 3)], &[(2, 5), (1, 5), (3, 3)], 1);
    }

    #[test]
    fn a_list_it_was_not_made_for_is_left_alone() {
        let mut swap = SequenceSwap::between(vec![1], &[1, 2, 3], |item| *item, |a, b| a == b);
        let mut items = vec![1];
        assert!(!swap.swap(&mut items));
        assert_eq!(items, vec![1]);
    }
}
