//! Copy-on-write undo/redo, grouped changes and a documented retention budget.

use crate::session::{Selection, content::Content};
use std::{collections::VecDeque, sync::Arc};

pub mod budget;
pub mod group;
use budget::HistoryBudget;

#[derive(Clone, Debug)]
pub(crate) struct Snapshot {
    pub content: Arc<dyn Content>,
    pub selection: Selection,
}

impl Snapshot {
    fn same_content(&self, other: &Self) -> bool {
        self.content.same_content(other.content.as_ref())
    }
    fn retained_bytes(&self) -> usize {
        self.content
            .retained_bytes()
            .saturating_add(self.selection.estimated_bytes())
    }
}

#[derive(Clone, Debug)]
struct Step {
    before: Snapshot,
    after: Snapshot,
}

/// History is manipulated through commands; public access is read-only.
#[derive(Clone, Debug)]
pub struct History {
    undo: VecDeque<Step>,
    redo: Vec<Step>,
    pub(crate) groups: Vec<Snapshot>,
    budget: HistoryBudget,
}

impl Default for History {
    fn default() -> Self {
        Self::new(HistoryBudget::default())
    }
}

impl History {
    pub fn new(budget: HistoryBudget) -> Self {
        Self {
            undo: VecDeque::new(),
            redo: Vec::new(),
            groups: Vec::new(),
            budget,
        }
    }
    pub fn can_undo(&self) -> bool {
        self.groups.is_empty() && !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        self.groups.is_empty() && !self.redo.is_empty()
    }
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }
    pub fn group_depth(&self) -> usize {
        self.groups.len()
    }
    pub fn budget(&self) -> HistoryBudget {
        self.budget
    }
    pub fn estimated_retained_bytes(&self) -> usize {
        self.undo
            .iter()
            .chain(self.redo.iter())
            .fold(0usize, |sum, step| {
                sum.saturating_add(step.before.retained_bytes())
                    .saturating_add(step.after.retained_bytes())
            })
    }
    pub(crate) fn record(&mut self, before: Snapshot, after: Snapshot) {
        if before.same_content(&after) {
            return;
        }
        // Keep redo during a group: rolling it back must restore the pre-group history.
        if !self.groups.is_empty() {
            return;
        }
        self.redo.clear();
        self.undo.push_back(Step { before, after });
        self.trim();
    }
    fn trim(&mut self) {
        while self.undo.len() > 1
            && (self.undo.len() > self.budget.steps.max(1)
                || self.estimated_retained_bytes() > self.budget.bytes)
        {
            self.undo.pop_front();
        }
    }
    pub(crate) fn undo(&mut self) -> Option<Snapshot> {
        if !self.can_undo() {
            return None;
        }
        let step = self.undo.pop_back()?;
        let snapshot = step.before.clone();
        self.redo.push(step);
        Some(snapshot)
    }
    pub(crate) fn redo(&mut self) -> Option<Snapshot> {
        if !self.can_redo() {
            return None;
        }
        let step = self.redo.pop()?;
        let snapshot = step.after.clone();
        self.undo.push_back(step);
        Some(snapshot)
    }
}
