//! Undo and redo as exact item snapshots, and the persistence mutations each step produces.

use std::collections::{BTreeSet, VecDeque};

use crate::types::{CanvasItem, ItemId};

/// How many edits undo reaches back by default.
pub const DEFAULT_HISTORY_LIMIT: usize = 256;

/// One write for storage to apply.
#[derive(Debug, Clone, PartialEq)]
pub enum SceneMutation {
    /// Insert the item, or replace the stored item with the same id.
    Upsert(CanvasItem),
    Remove(ItemId),
}

/// A committed change: the mutations to apply in one transaction, in order. Groups are upserted
/// before the members that name them, and removed after them, so a member's `parent` always
/// names a stored group.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SceneDelta {
    pub mutations: Vec<SceneMutation>,
}

impl SceneDelta {
    pub fn is_empty(&self) -> bool {
        self.mutations.is_empty()
    }

    pub fn extend(&mut self, other: Self) {
        self.mutations.extend(other.mutations);
    }

    /// The mutations that bring storage to `side` of every change.
    pub(crate) fn toward(changes: &[Change], side: Side) -> Self {
        let mut mutations: Vec<(u8, SceneMutation)> = changes
            .iter()
            .map(|change| {
                let group = change.is_group();
                match change.state(side) {
                    Some(item) => (
                        if group { 0 } else { 1 },
                        SceneMutation::Upsert(item.clone()),
                    ),
                    None => (if group { 3 } else { 2 }, SceneMutation::Remove(change.id)),
                }
            })
            .collect();
        mutations.sort_by_key(|(rank, _)| *rank);
        Self {
            mutations: mutations.into_iter().map(|(_, m)| m).collect(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Before,
    After,
}

/// One item's state before and after an edit. `None` means it is not on the canvas.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Change {
    pub id: ItemId,
    pub before: Option<CanvasItem>,
    pub after: Option<CanvasItem>,
}

impl Change {
    pub(crate) fn state(&self, side: Side) -> Option<&CanvasItem> {
        match side {
            Side::Before => self.before.as_ref(),
            Side::After => self.after.as_ref(),
        }
    }

    fn is_group(&self) -> bool {
        self.before
            .as_ref()
            .or(self.after.as_ref())
            .is_some_and(CanvasItem::is_group)
    }
}

/// One undoable edit: its changes sorted by id, and the selection on each side of it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Entry {
    pub changes: Vec<Change>,
    pub selection_before: BTreeSet<ItemId>,
    pub selection_after: BTreeSet<ItemId>,
}

impl Entry {
    pub(crate) fn selection(&self, side: Side) -> &BTreeSet<ItemId> {
        match side {
            Side::Before => &self.selection_before,
            Side::After => &self.selection_after,
        }
    }
}

/// The undo and redo stacks. A new edit empties redo, and the oldest edit falls off past `limit`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct History {
    done: VecDeque<Entry>,
    undone: Vec<Entry>,
    limit: usize,
}

impl Default for History {
    fn default() -> Self {
        Self::new(DEFAULT_HISTORY_LIMIT)
    }
}

impl History {
    pub fn new(limit: usize) -> Self {
        Self {
            done: VecDeque::new(),
            undone: Vec::new(),
            limit,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }

    pub(crate) fn push(&mut self, entry: Entry) {
        self.undone.clear();
        self.done.push_back(entry);
        while self.done.len() > self.limit {
            self.done.pop_front();
        }
    }

    /// Moves the newest edit to the redo stack and returns it, for the caller to restore its
    /// `before` side.
    pub(crate) fn undo(&mut self) -> Option<&Entry> {
        let entry = self.done.pop_back()?;
        self.undone.push(entry);
        self.undone.last()
    }

    /// Moves the newest undone edit back and returns it, for the caller to restore its `after`
    /// side.
    pub(crate) fn redo(&mut self) -> Option<&Entry> {
        let entry = self.undone.pop()?;
        self.done.push_back(entry);
        self.done.back()
    }

    pub(crate) fn clear(&mut self) {
        self.done.clear();
        self.undone.clear();
    }
}
