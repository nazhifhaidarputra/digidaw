//! Undo/redo history built from [`HistoryAction`] trait objects.
//!
//! Every action implements both [`HistoryAction::undo`] and [`HistoryAction::redo`], so a new
//! kind of edit cannot be recorded without its reverse. Actions take `&mut self` and *swap* the
//! state they changed with the project: while an edit is applied the action holds the previous
//! state, and after an undo it holds the edited state. Exactly one copy of any value exists,
//! either in the project or in history, so no `Arc` sharing is needed.

use std::{
    any::Any,
    fmt::Debug,
    time::{Duration, Instant},
};

use thiserror::Error;

use crate::core::project::ApplicationState;

/// Concrete history actions, grouped by the project area they change.
pub mod actions;
mod content;
mod edit;
mod engine_sync;
mod parts;
mod sequence;
mod structure;

pub use edit::{Edit, Edited, RecordedEdit};
pub use engine_sync::{EngineSync, ModulationSync, PluginSync};

/// Number of undoable actions retained by a new history manager.
pub const DEFAULT_HISTORY_LIMIT: usize = 100;
/// Largest history limit accepted to bound memory retained by action snapshots.
pub const MAX_HISTORY_LIMIT: usize = 1000;
/// Memory the plugin states kept for undo may take.
pub const MAX_HISTORY_BYTES: usize = 256 * 1024 * 1024;
/// Consecutive mergeable actions recorded within this window become one undo step.
pub const MERGE_WINDOW: Duration = Duration::from_millis(750);

#[derive(Debug, Error, PartialEq, Eq)]
/// Invalid history-retention configuration.
pub enum HistoryLimitError {
    #[error("History limit {requested} exceeds the maximum of {maximum}")]
    TooLarge {
        /// Limit supplied by the caller.
        requested: usize,
        /// Maximum limit supported by the manager.
        maximum: usize,
    },
}

/// Failure while undoing or redoing an action.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum HistoryError {
    /// The undo stack is empty.
    #[error("Nothing to undo")]
    NothingToUndo,
    /// The redo stack is empty.
    #[error("Nothing to redo")]
    NothingToRedo,
    /// The project no longer contains something the action needs.
    #[error("{kind} not found")]
    Missing {
        /// Kind of project entity that is missing.
        kind: &'static str,
    },
    /// The project rejected the change.
    #[error("{0}")]
    Rejected(String),
}

impl HistoryError {
    /// A project entity required by the action is missing.
    pub fn missing(kind: &'static str) -> Self {
        Self::Missing { kind }
    }
}

impl From<anyhow::Error> for HistoryError {
    fn from(error: anyhow::Error) -> Self {
        Self::Rejected(error.to_string())
    }
}

/// A reversible project edit.
///
/// `undo` and `redo` are both required, and usually swap the same state in opposite
/// directions. They must leave the project exactly as it was before the matching call, including
/// entity keys, because later history entries refer to them.
pub trait HistoryAction: Send + Sync + Debug + 'static {
    /// Reverts the edit and reports what the audio engine must republish.
    fn undo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError>;

    /// Reapplies the edit after an undo and reports what the audio engine must republish.
    fn redo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError>;

    /// Short user-facing description, such as "Rename Track".
    fn label(&self) -> &'static str;

    /// Memory taken by plugin states the action holds. Other actions are too small to matter.
    fn size_bytes(&self) -> usize {
        0
    }

    /// Folds `next`, recorded right after this action, into this action.
    ///
    /// Returning `true` means the combined edit is undone in one step and `next` is discarded.
    /// `next` is a `&mut dyn Any` of the new action's concrete type; implementations downcast it.
    fn merge(&mut self, _next: &mut dyn Any) -> bool {
        false
    }
}

/// One undoable step.
#[derive(Debug)]
pub struct HistoryEntry {
    action: Box<dyn HistoryAction>,
    recorded_at: Instant,
}

impl HistoryEntry {
    /// Short user-facing description of the step.
    pub fn label(&self) -> &'static str {
        self.action.label()
    }
}

/// Bounded undo/redo stacks of [`HistoryEntry`] values.
#[derive(Debug)]
pub struct HistoryManager {
    /// Steps available to undo, oldest first.
    pub undo_stack: Vec<HistoryEntry>,
    /// Undone steps available to redo, oldest first.
    pub redo_stack: Vec<HistoryEntry>,
    /// Maximum entries retained independently in each stack.
    pub max_history: usize,
    /// Steps of the groups being recorded, innermost last. Kept apart from the undo stack so
    /// neither its retention limit nor its merging can touch a group before it is complete.
    open_groups: Vec<Vec<HistoryEntry>>,
    /// Number given to the last series of edits.
    last_series: u64,
}

impl Default for HistoryManager {
    fn default() -> Self {
        Self::new()
    }
}

impl HistoryManager {
    /// Creates empty stacks with the default retention limit.
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_history: DEFAULT_HISTORY_LIMIT,
            open_groups: Vec::new(),
            last_series: 0,
        }
    }

    /// Sets the retention limit and immediately discards the oldest excess entries.
    pub fn set_max_history(&mut self, limit: usize) -> Result<(), HistoryLimitError> {
        if limit > MAX_HISTORY_LIMIT {
            return Err(HistoryLimitError::TooLarge {
                requested: limit,
                maximum: MAX_HISTORY_LIMIT,
            });
        }

        self.max_history = limit;
        Self::trim_oldest(&mut self.undo_stack, limit);
        Self::trim_oldest(&mut self.redo_stack, limit);
        Ok(())
    }

    fn trim_oldest(stack: &mut Vec<HistoryEntry>, limit: usize) {
        // The latest plugin state always stays, however large it is.
        let mut bytes = 0_usize;
        let affordable = stack
            .iter()
            .rev()
            .take_while(|entry| {
                let first = bytes == 0;
                bytes = bytes.saturating_add(entry.action.size_bytes());
                first || bytes <= MAX_HISTORY_BYTES
            })
            .count();
        let remove_count = stack.len().saturating_sub(limit.min(affordable));
        if remove_count > 0 {
            stack.drain(..remove_count);
        }
    }

    /// Records an applied edit, clears redo history, and enforces the retention limit.
    ///
    /// An edit recorded within [`MERGE_WINDOW`] of the previous one may be merged into it
    /// (see [`HistoryAction::merge`]).
    pub fn push(&mut self, action: impl HistoryAction) {
        self.push_at(action, Instant::now(), MERGE_WINDOW);
    }

    /// Like [`Self::push`], for an edit that belongs with the previous one however long ago that
    /// was. It still becomes a step of its own when the previous step does not merge with it.
    pub fn push_joined(&mut self, action: impl HistoryAction) {
        self.push_at(action, Instant::now(), Duration::MAX);
    }

    /// A number no other series of edits has, for edits that are made one at a time but undone
    /// together.
    pub fn begin_series(&mut self) -> u64 {
        self.last_series = self.last_series.wrapping_add(1);
        self.last_series
    }

    fn push_at(&mut self, mut action: impl HistoryAction, now: Instant, window: Duration) {
        if self.open_groups.is_empty() {
            self.redo_stack.clear();
        }
        if self.max_history == 0 {
            return;
        }
        let steps = self.open_groups.last_mut().unwrap_or(&mut self.undo_stack);
        if let Some(top) = steps.last_mut()
            && now.saturating_duration_since(top.recorded_at) <= window
            && top.action.merge(&mut action)
        {
            top.recorded_at = now;
            return;
        }

        steps.push(HistoryEntry {
            action: Box::new(action),
            recorded_at: now,
        });
        if self.open_groups.is_empty() {
            Self::trim_oldest(&mut self.undo_stack, self.max_history);
        }
    }

    /// Reverts the latest step and moves it to the redo stack.
    ///
    /// If the step fails it may have changed part of the project, so both stacks are cleared:
    /// the remaining entries could no longer be trusted to match the project.
    pub fn undo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        let mut entry = self.undo_stack.pop().ok_or(HistoryError::NothingToUndo)?;
        match entry.action.undo(app) {
            Ok(sync) => {
                self.redo_stack.push(entry);
                Ok(sync)
            }
            Err(error) => {
                self.clear();
                Err(error)
            }
        }
    }

    /// Reapplies the latest undone step and moves it back to the undo stack.
    ///
    /// Failure clears both stacks, as for [`Self::undo`].
    pub fn redo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        let mut entry = self.redo_stack.pop().ok_or(HistoryError::NothingToRedo)?;
        match entry.action.redo(app) {
            Ok(sync) => {
                self.undo_stack.push(entry);
                Ok(sync)
            }
            Err(error) => {
                self.clear();
                Err(error)
            }
        }
    }

    /// Discards every step. Call when the project is replaced, or after an edit that history
    /// cannot reverse.
    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        for group in &mut self.open_groups {
            group.clear();
        }
    }

    /// Starts collecting the steps recorded from now on into one group. Every call must be paired
    /// with [`Self::end_group`]; groups may nest.
    pub fn begin_group(&mut self) {
        self.open_groups.push(Vec::new());
    }

    /// Closes the innermost group and records its steps as one step named `label`, so one undo
    /// reverts them all. A single step keeps its own label, and an empty group records nothing.
    pub fn end_group(&mut self, label: &'static str) {
        let Some(mut group) = self.open_groups.pop() else {
            return;
        };
        let entry = match (group.pop(), group.is_empty()) {
            (None, _) => return,
            (Some(only), true) => only,
            (Some(last), false) => {
                let recorded_at = last.recorded_at;
                group.push(last);
                let actions = group.into_iter().map(|entry| entry.action).collect();
                HistoryEntry {
                    action: Box::new(actions::Batch::new(label, actions)),
                    recorded_at,
                }
            }
        };

        match self.open_groups.last_mut() {
            Some(outer) => outer.push(entry),
            None => {
                self.redo_stack.clear();
                self.undo_stack.push(entry);
                Self::trim_oldest(&mut self.undo_stack, self.max_history);
            }
        }
    }

    /// Undoes the steps of the innermost group and drops it, for an edit that failed part way.
    pub fn abort_group(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
        let mut sync = EngineSync::none();
        for mut entry in self.open_groups.pop().into_iter().flatten().rev() {
            sync.merge(entry.action.undo(app)?);
        }
        Ok(sync)
    }

    /// Description of the step [`Self::undo`] would revert.
    pub fn undo_label(&self) -> Option<&'static str> {
        self.undo_stack.last().map(HistoryEntry::label)
    }

    /// Description of the step [`Self::redo`] would reapply.
    pub fn redo_label(&self) -> Option<&'static str> {
        self.redo_stack.last().map(HistoryEntry::label)
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "history tests fail immediately when a deterministic state transition is rejected"
)]
mod tests {
    use super::*;
    use std::mem::{replace, swap};

    /// Swaps the project BPM, and merges with later instances of itself.
    #[derive(Debug)]
    struct SetBpm {
        bpm: f32,
        mergeable: bool,
    }

    impl HistoryAction for SetBpm {
        fn undo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
            swap(&mut app.transport.bpm, &mut self.bpm);
            Ok(EngineSync::tempo())
        }

        fn redo(&mut self, app: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
            self.undo(app)
        }

        fn label(&self) -> &'static str {
            "Set BPM"
        }

        fn merge(&mut self, next: &mut dyn Any) -> bool {
            self.mergeable && next.downcast_mut::<Self>().is_some()
        }
    }

    #[derive(Debug)]
    struct Failing;

    impl HistoryAction for Failing {
        fn undo(&mut self, _: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
            Err(HistoryError::missing("Thing"))
        }

        fn redo(&mut self, _: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
            Err(HistoryError::missing("Thing"))
        }

        fn label(&self) -> &'static str {
            "Fail"
        }
    }

    fn set_bpm(app: &mut ApplicationState, bpm: f32, mergeable: bool) -> SetBpm {
        let previous = replace(&mut app.transport.bpm, bpm);
        SetBpm {
            bpm: previous,
            mergeable,
        }
    }

    #[test]
    fn undo_and_redo_swap_state_and_move_entries() {
        let mut app = ApplicationState::default();
        let mut history = HistoryManager::new();
        app.transport.bpm = 120.0;
        let action = set_bpm(&mut app, 140.0, false);
        history.push(action);

        assert_eq!(history.undo_label(), Some("Set BPM"));
        assert_eq!(history.undo(&mut app), Ok(EngineSync::tempo()));
        assert_eq!(app.transport.bpm, 120.0);
        assert_eq!(history.redo_label(), Some("Set BPM"));

        assert_eq!(history.redo(&mut app).expect("redo"), EngineSync::tempo());
        assert_eq!(app.transport.bpm, 140.0);
        assert_eq!(
            history.undo(&mut app).expect("undo again"),
            EngineSync::tempo()
        );
        assert_eq!(app.transport.bpm, 120.0);
    }

    #[test]
    fn empty_stacks_report_nothing_to_do() {
        let mut app = ApplicationState::default();
        let mut history = HistoryManager::new();
        assert_eq!(history.undo(&mut app), Err(HistoryError::NothingToUndo));
        assert_eq!(history.redo(&mut app), Err(HistoryError::NothingToRedo));
    }

    #[test]
    fn failing_step_clears_both_stacks() {
        let mut app = ApplicationState::default();
        let mut history = HistoryManager::new();
        let action = set_bpm(&mut app, 90.0, false);
        history.push(action);
        history.push(Failing);

        assert!(history.undo(&mut app).is_err());
        assert!(history.undo_stack.is_empty());
        assert!(history.redo_stack.is_empty());
    }

    #[test]
    fn mergeable_steps_within_the_window_become_one() {
        let mut app = ApplicationState::default();
        app.transport.bpm = 120.0;
        let mut history = HistoryManager::new();
        let start = Instant::now();
        for (step, bpm) in [121.0, 122.0, 123.0].into_iter().enumerate() {
            let action = set_bpm(&mut app, bpm, true);
            history.push_at(
                action,
                start + Duration::from_millis(100) * step as u32,
                MERGE_WINDOW,
            );
        }
        let action = set_bpm(&mut app, 150.0, true);
        history.push_at(action, start + Duration::from_secs(5), MERGE_WINDOW);

        assert_eq!(history.undo_stack.len(), 2);
        assert_eq!(
            history.undo(&mut app).expect("undo late change"),
            EngineSync::tempo()
        );
        assert_eq!(app.transport.bpm, 123.0);
        assert_eq!(
            history.undo(&mut app).expect("undo merged drag"),
            EngineSync::tempo()
        );
        assert_eq!(app.transport.bpm, 120.0);
    }

    #[test]
    fn grouped_steps_undo_and_redo_as_one() {
        let mut app = ApplicationState::default();
        app.transport.bpm = 120.0;
        let mut history = HistoryManager::new();
        let first = set_bpm(&mut app, 100.0, false);
        history.push(first);

        history.begin_group();
        for bpm in [130.0, 140.0] {
            let action = set_bpm(&mut app, bpm, false);
            history.push(action);
        }
        history.end_group("Edit Selection");

        assert_eq!(history.undo_stack.len(), 2);
        assert_eq!(history.undo_label(), Some("Edit Selection"));
        assert!(history.undo(&mut app).is_ok());
        assert_eq!(app.transport.bpm, 100.0);
        assert!(history.redo(&mut app).is_ok());
        assert_eq!(app.transport.bpm, 140.0);
    }

    #[test]
    fn a_group_stays_one_step_when_the_history_is_full() {
        let mut app = ApplicationState::default();
        app.transport.bpm = 120.0;
        let mut history = HistoryManager::new();
        history.set_max_history(3).expect("valid history limit");
        for bpm in [100.0, 101.0, 102.0] {
            let action = set_bpm(&mut app, bpm, false);
            history.push(action);
        }

        history.begin_group();
        for bpm in [130.0, 140.0, 150.0, 160.0] {
            let action = set_bpm(&mut app, bpm, false);
            history.push(action);
        }
        history.end_group("Edit Selection");

        assert_eq!(history.undo_stack.len(), 3);
        assert!(history.undo(&mut app).is_ok());
        assert_eq!(app.transport.bpm, 102.0);
        assert!(history.redo(&mut app).is_ok());
        assert_eq!(app.transport.bpm, 160.0);
    }

    #[test]
    fn a_group_never_merges_into_the_step_before_it() {
        let mut app = ApplicationState::default();
        app.transport.bpm = 120.0;
        let mut history = HistoryManager::new();
        let action = set_bpm(&mut app, 100.0, true);
        history.push(action);

        history.begin_group();
        let action = set_bpm(&mut app, 130.0, true);
        history.push(action);
        let action = set_bpm(&mut app, 140.0, false);
        history.push(action);
        history.end_group("Edit Selection");

        assert!(history.undo(&mut app).is_ok());
        assert_eq!(app.transport.bpm, 100.0);
    }

    #[test]
    fn reducing_limit_trims_oldest_undo_and_redo_entries() {
        let mut app = ApplicationState::default();
        let mut history = HistoryManager::new();
        for bpm in [100.0, 110.0, 120.0, 130.0, 140.0] {
            let action = set_bpm(&mut app, bpm, false);
            history.push(action);
        }
        assert_eq!(history.undo(&mut app).expect("undo"), EngineSync::tempo());
        assert_eq!(history.undo(&mut app).expect("undo"), EngineSync::tempo());

        history.set_max_history(1).expect("valid history limit");

        assert_eq!(history.undo_stack.len(), 1);
        assert_eq!(history.redo_stack.len(), 1);
        assert_eq!(history.max_history, 1);
    }

    #[test]
    fn zero_disables_and_clears_history() {
        let mut app = ApplicationState::default();
        let mut history = HistoryManager::new();
        let action = set_bpm(&mut app, 100.0, false);
        history.push(action);

        history.set_max_history(0).expect("zero is supported");
        let action = set_bpm(&mut app, 110.0, false);
        history.push(action);

        assert!(history.undo_stack.is_empty());
        assert!(history.redo_stack.is_empty());
    }

    #[derive(Debug)]
    struct Large(usize);

    impl HistoryAction for Large {
        fn undo(&mut self, _: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
            Ok(EngineSync::none())
        }

        fn redo(&mut self, _: &mut ApplicationState) -> Result<EngineSync, HistoryError> {
            Ok(EngineSync::none())
        }

        fn label(&self) -> &'static str {
            "Large"
        }

        fn size_bytes(&self) -> usize {
            self.0
        }
    }

    #[test]
    fn the_oldest_steps_go_when_plugin_states_take_too_much_memory() {
        let mut history = HistoryManager::new();
        for _ in 0..5 {
            history.push(Large(MAX_HISTORY_BYTES / 2));
        }
        assert_eq!(history.undo_stack.len(), 2);

        history.push(Large(MAX_HISTORY_BYTES * 2));
        assert_eq!(history.undo_stack.len(), 1);
    }

    #[test]
    fn rejects_limits_above_the_supported_maximum() {
        let mut history = HistoryManager::new();

        let result = history.set_max_history(MAX_HISTORY_LIMIT + 1);

        assert!(result.is_err());
        assert_eq!(history.max_history, 100);
    }
}
