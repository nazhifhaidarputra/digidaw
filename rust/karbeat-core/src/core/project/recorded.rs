//! Containers that remember what an edit changed.
//!
//! [`Pool`] and [`Tracked`] are read like the values they hold. Every way to change those values
//! first keeps a copy of the old one while an edit is recorded, so the code making the change
//! cannot forget to. See [`ApplicationState::edit`](super::ApplicationState::edit).

use std::{
    hash::Hash,
    mem::replace,
    ops::{Deref, DerefMut, Index, IndexMut},
    sync::Arc,
};

use hashbrown::HashMap;
use serde::{Deserialize, Serialize};
use slotmap::{Key, SecondaryMap, SlotMap, basic, secondary};

use super::{
    AudioTrack, AudioWaveform, AutomationLane, BusMixerChannel, Clip, CueMarker, GeneratorInstance,
    MixerChannel, ModulationLinkForOrderedLaneView, ModulationSource, Note, Pattern,
    ProjectMetadata, RoutingConnection, RoutingNode, TimelineState, TrackGroup, TrackMixerChannel,
    TransportState,
};

/// A value whose changes can be recorded.
pub trait Recorded: Clone {
    /// Whether nothing differs. Unlike `==`, which some values define by what they sort on, a
    /// `true` here means the older copy can be thrown away. When in doubt it is `false`.
    fn is_same(&self, other: &Self) -> bool;
}

macro_rules! same_when_equal {
    ($($value:ty),* $(,)?) => {
        $(impl Recorded for $value {
            fn is_same(&self, other: &Self) -> bool {
                self == other
            }
        })*
    };
}

same_when_equal!(
    AudioTrack,
    AutomationLane,
    CueMarker,
    GeneratorInstance,
    ModulationLinkForOrderedLaneView,
    ModulationSource,
    ProjectMetadata,
    RoutingNode,
    TrackGroup,
    TransportState,
    Vec<RoutingConnection>,
);

impl Recorded for Arc<AudioWaveform> {
    /// Waveforms are copied on write, so a change always leaves a different allocation.
    fn is_same(&self, other: &Self) -> bool {
        Arc::ptr_eq(self, other)
    }
}

macro_rules! never_same {
    ($($value:ty),* $(,)?) => {
        $(impl Recorded for $value {
            /// Channels have no equality of their own; history compares their parts instead.
            fn is_same(&self, _: &Self) -> bool {
                false
            }
        })*
    };
}

never_same!(BusMixerChannel, MixerChannel, TrackMixerChannel);

impl Recorded for Clip {
    fn is_same(&self, other: &Self) -> bool {
        let Self {
            name,
            id,
            source,
            time,
            envelope,
            modulation,
        } = self;
        *name == other.name
            && *id == other.id
            && *source == other.source
            && *time == other.time
            && *envelope == other.envelope
            && *modulation == other.modulation
    }
}

impl Recorded for Note {
    fn is_same(&self, other: &Self) -> bool {
        let Self {
            id,
            start_tick,
            duration,
            key,
            velocity,
            probability,
            micro_offset,
            mute,
            pan,
            pitch,
        } = self;
        *id == other.id
            && *start_tick == other.start_tick
            && *duration == other.duration
            && *key == other.key
            && *velocity == other.velocity
            && *probability == other.probability
            && *micro_offset == other.micro_offset
            && *mute == other.mute
            && *pan == other.pan
            && *pitch == other.pitch
    }
}

impl Recorded for Pattern {
    fn is_same(&self, other: &Self) -> bool {
        // The note counter is left out: it only hands out IDs and never goes back.
        let Self {
            id,
            name,
            length_ticks,
            notes,
            next_note_id: _,
            controller_lanes,
        } = self;
        *id == other.id
            && *name == other.name
            && *length_ticks == other.length_ticks
            && *controller_lanes == other.controller_lanes
            && notes.len() == other.notes.len()
            && notes
                .iter()
                .zip(&other.notes)
                .all(|(note, other)| note.is_same(other))
    }
}

impl Recorded for TimelineState {
    fn is_same(&self, other: &Self) -> bool {
        self.loop_region == other.loop_region
            && self.punch_region == other.punch_region
            && self.markers.len() == other.markers.len()
            && self
                .markers
                .iter()
                .all(|(id, marker)| other.markers.get(id) == Some(marker))
    }
}

/// Entries by stable key.
///
/// Removing an entry keeps its key reserved, so undo can put the entry back under it and no later
/// entry is ever mistaken for it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    transparent,
    bound(serialize = "V: Serialize", deserialize = "V: Deserialize<'de>")
)]
pub struct Pool<K: Key, V> {
    entries: SlotMap<K, V>,
    /// While recording, each touched entry as it was before; `None` where there was none.
    #[serde(skip)]
    before: Option<HashMap<K, Option<V>>>,
}

impl<K: Key, V> Default for Pool<K, V> {
    fn default() -> Self {
        Self {
            entries: SlotMap::with_key(),
            before: None,
        }
    }
}

impl<K: Key, V> Deref for Pool<K, V> {
    type Target = SlotMap<K, V>;

    fn deref(&self) -> &Self::Target {
        &self.entries
    }
}

#[allow(
    clippy::indexing_slicing,
    reason = "indexing panics for missing keys, as it does for the map inside"
)]
impl<K: Key, V> Index<K> for Pool<K, V> {
    type Output = V;

    fn index(&self, key: K) -> &V {
        &self.entries[key]
    }
}

#[allow(
    clippy::indexing_slicing,
    reason = "indexing panics for missing keys, as it does for the map inside"
)]
impl<K: Key + Hash, V: Recorded> IndexMut<K> for Pool<K, V> {
    fn index_mut(&mut self, key: K) -> &mut V {
        self.keep(key);
        &mut self.entries[key]
    }
}

impl<'a, K: Key, V> IntoIterator for &'a Pool<K, V> {
    type Item = (K, &'a V);
    type IntoIter = basic::Iter<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

impl<'a, K: Key + Hash, V: Recorded> IntoIterator for &'a mut Pool<K, V> {
    type Item = (K, &'a mut V);
    type IntoIter = basic::IterMut<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<K: Key + Hash, V: Recorded> Pool<K, V> {
    /// Remembers the entry at `key` as it is now, unless the edit already touched it.
    fn keep(&mut self, key: K) {
        if let Some(before) = &mut self.before
            && let Some(value) = self.entries.get(key)
        {
            before.entry(key).or_insert_with(|| Some(value.clone()));
        }
    }

    fn keep_all(&mut self) {
        if let Some(before) = &mut self.before {
            for (key, value) in &self.entries {
                before.entry(key).or_insert_with(|| Some(value.clone()));
            }
        }
    }

    /// Changeable entry at `key`.
    pub fn get_mut(&mut self, key: K) -> Option<&mut V> {
        self.keep(key);
        self.entries.get_mut(key)
    }

    /// Adds an entry and returns its key.
    pub fn insert(&mut self, value: V) -> K {
        self.insert_with_key(|_| value)
    }

    /// Adds the entry `make` builds from its own key and returns the key.
    pub fn insert_with_key(&mut self, make: impl FnOnce(K) -> V) -> K {
        let key = self.entries.insert_with_key(make);
        if let Some(before) = &mut self.before {
            before.insert(key, None);
        }
        key
    }

    /// Removes an entry, keeping its key reserved for undo.
    pub fn detach(&mut self, key: K) -> Option<V> {
        self.keep(key);
        self.entries.detach(key)
    }

    /// Detaches every entry `keep` rejects.
    pub fn detach_unless(&mut self, mut keep: impl FnMut(K, &V) -> bool) {
        let rejected: Vec<K> = self
            .entries
            .iter()
            .filter(|(key, value)| !keep(*key, value))
            .map(|(key, _)| key)
            .collect();
        for key in rejected {
            self.detach(key);
        }
    }

    /// Every entry, changeable. While recording this copies the whole pool, so look the entries
    /// up with [`Self::get_mut`] when the edit changes only a few of a large one.
    pub fn iter_mut(&mut self) -> basic::IterMut<'_, K, V> {
        self.keep_all();
        self.entries.iter_mut()
    }

    /// Every value, changeable; see [`Self::iter_mut`].
    pub fn values_mut(&mut self) -> basic::ValuesMut<'_, K, V> {
        self.keep_all();
        self.entries.values_mut()
    }

    /// The entries without recording. Only for undo itself, and for edits that record their own
    /// reverse with [`Edit::apply`](crate::core::history::Edit::apply).
    pub(crate) fn unrecorded(&mut self) -> &mut SlotMap<K, V> {
        &mut self.entries
    }

    /// Starts remembering what changes.
    pub(crate) fn start_recording(&mut self) {
        self.before = Some(HashMap::new());
    }

    /// Stops, and returns each changed entry as it was before; `None` where there was none.
    pub(crate) fn stop_recording(&mut self) -> Vec<(K, Option<V>)> {
        changed_entries(self.before.take(), |key| self.entries.get(key))
    }
}

/// Values attached to the keys of a [`Pool`].
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    transparent,
    bound(serialize = "V: Serialize", deserialize = "V: Deserialize<'de>")
)]
pub struct SidePool<K: Key, V> {
    entries: SecondaryMap<K, V>,
    /// While recording, each touched entry as it was before; `None` where there was none.
    #[serde(skip)]
    before: Option<HashMap<K, Option<V>>>,
}

impl<K: Key, V> Default for SidePool<K, V> {
    fn default() -> Self {
        Self {
            entries: SecondaryMap::new(),
            before: None,
        }
    }
}

impl<K: Key, V> Deref for SidePool<K, V> {
    type Target = SecondaryMap<K, V>;

    fn deref(&self) -> &Self::Target {
        &self.entries
    }
}

#[allow(
    clippy::indexing_slicing,
    reason = "indexing panics for missing keys, as it does for the map inside"
)]
impl<K: Key, V> Index<K> for SidePool<K, V> {
    type Output = V;

    fn index(&self, key: K) -> &V {
        &self.entries[key]
    }
}

#[allow(
    clippy::indexing_slicing,
    reason = "indexing panics for missing keys, as it does for the map inside"
)]
impl<K: Key + Hash, V: Recorded> IndexMut<K> for SidePool<K, V> {
    fn index_mut(&mut self, key: K) -> &mut V {
        self.keep(key);
        &mut self.entries[key]
    }
}

impl<'a, K: Key, V> IntoIterator for &'a SidePool<K, V> {
    type Item = (K, &'a V);
    type IntoIter = secondary::Iter<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

impl<K: Key + Hash, V: Recorded> SidePool<K, V> {
    fn keep(&mut self, key: K) {
        if let Some(before) = &mut self.before {
            before
                .entry(key)
                .or_insert_with(|| self.entries.get(key).cloned());
        }
    }

    /// Changeable entry at `key`.
    pub fn get_mut(&mut self, key: K) -> Option<&mut V> {
        self.keep(key);
        self.entries.get_mut(key)
    }

    /// Sets the entry at `key` and returns the one it replaces.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.keep(key);
        self.entries.insert(key, value)
    }

    /// Removes the entry at `key`.
    pub fn remove(&mut self, key: K) -> Option<V> {
        self.keep(key);
        self.entries.remove(key)
    }

    /// The entries without recording, for undo itself.
    pub(crate) fn unrecorded(&mut self) -> &mut SecondaryMap<K, V> {
        &mut self.entries
    }

    /// Starts remembering what changes.
    pub(crate) fn start_recording(&mut self) {
        self.before = Some(HashMap::new());
    }

    /// Stops, and returns each changed entry as it was before; `None` where there was none.
    pub(crate) fn stop_recording(&mut self) -> Vec<(K, Option<V>)> {
        changed_entries(self.before.take(), |key| self.entries.get(key))
    }
}

/// The remembered entries that differ from what the pool holds `now`, by key.
fn changed_entries<'a, K: Key, V: Recorded + 'a>(
    before: Option<HashMap<K, Option<V>>>,
    now: impl Fn(K) -> Option<&'a V>,
) -> Vec<(K, Option<V>)> {
    let mut changed: Vec<_> = before
        .into_iter()
        .flatten()
        .filter(|(key, before)| match (before, now(*key)) {
            (Some(before), Some(now)) => !before.is_same(now),
            (None, None) => false,
            _ => true,
        })
        .collect();
    changed.sort_unstable_by_key(|(key, _)| *key);
    changed
}

/// One value that is not part of a pool.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(
    transparent,
    bound(serialize = "T: Serialize", deserialize = "T: Deserialize<'de>")
)]
pub struct Tracked<T> {
    value: T,
    #[serde(skip)]
    before: Recording<T>,
}

#[derive(Clone, Debug, Default)]
enum Recording<T> {
    #[default]
    Off,
    Unchanged,
    Changed(Box<T>),
}

impl<T> From<T> for Tracked<T> {
    fn from(value: T) -> Self {
        Self {
            value,
            before: Recording::Off,
        }
    }
}

impl<T> Deref for Tracked<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T: Recorded> DerefMut for Tracked<T> {
    fn deref_mut(&mut self) -> &mut T {
        if matches!(self.before, Recording::Unchanged) {
            self.before = Recording::Changed(Box::new(self.value.clone()));
        }
        &mut self.value
    }
}

impl<T: Recorded> Tracked<T> {
    /// The value without recording, for undo itself.
    pub(crate) fn unrecorded(&mut self) -> &mut T {
        &mut self.value
    }

    /// Starts remembering what changes.
    pub(crate) fn start_recording(&mut self) {
        self.before = Recording::Unchanged;
    }

    /// Stops, and returns the value as it was before when it changed.
    pub(crate) fn stop_recording(&mut self) -> Option<Box<T>> {
        match replace(&mut self.before, Recording::Off) {
            Recording::Changed(before) if !before.is_same(&self.value) => Some(before),
            _ => None,
        }
    }
}

/// A value everyone can read, but that only changes through edits.
///
/// Changing it directly does not compile, so a change cannot skip the undo history by accident.
#[derive(Debug, Default)]
pub struct EditOnly<T> {
    value: T,
}

impl<T> EditOnly<T> {
    /// Guards `value`.
    pub fn new(value: T) -> Self {
        Self { value }
    }

    /// The value, changeable without a trace in the undo history.
    ///
    /// Only for what is not an edit: loading a project, results the project already asked for,
    /// such as renders, and changes that clear the history right after.
    pub fn unrecorded(&mut self) -> &mut T {
        &mut self.value
    }
}

impl<T> Deref for EditOnly<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

#[cfg(test)]
#[allow(
    clippy::indexing_slicing,
    reason = "container tests fail immediately when an entry is missing"
)]
mod tests {
    use super::*;

    slotmap::new_key_type! { struct TestKey; }

    impl Recorded for i32 {
        fn is_same(&self, other: &Self) -> bool {
            self == other
        }
    }

    #[test]
    fn a_pool_remembers_only_what_an_edit_changed() {
        let mut pool: Pool<TestKey, i32> = Pool::default();
        let [kept, touched, changed, removed] = [1, 2, 3, 4].map(|value| pool.insert(value));

        pool.start_recording();
        pool[touched] = 2;
        pool[changed] = 30;
        pool[changed] = 31;
        pool.detach(removed);
        let created = pool.insert(5);
        let gone = pool.insert(6);
        pool.detach(gone);
        let mut before = pool.stop_recording();
        before.sort();

        let mut expected = vec![(changed, Some(3)), (removed, Some(4)), (created, None)];
        expected.sort();
        assert_eq!(before, expected);
        assert_eq!(pool.get(kept), Some(&1));
    }

    #[test]
    fn iterating_to_change_records_every_changed_entry() {
        let mut pool: Pool<TestKey, i32> = Pool::default();
        let first = pool.insert(1);
        let second = pool.insert(2);

        pool.start_recording();
        for value in pool.values_mut() {
            *value = 2;
        }
        assert_eq!(pool.stop_recording(), vec![(first, Some(1))]);
        assert_eq!(pool[second], 2);
    }

    #[test]
    fn a_removed_key_is_never_given_out_again() {
        let mut pool: Pool<TestKey, i32> = Pool::default();
        let first = pool.insert(1);
        pool.detach(first);
        assert_ne!(pool.insert(2), first);
        assert_eq!(pool.get(first), None);
    }

    #[test]
    fn a_tracked_value_keeps_its_first_state() {
        let mut value = Tracked::from(1);
        *value = 2;
        assert_eq!(value.stop_recording(), None);

        value.start_recording();
        *value = 3;
        *value = 4;
        assert_eq!(value.stop_recording(), Some(Box::new(2)));
    }
}
