//! Nested group bookkeeping. An outer rollback includes every nested edit.

use super::{History, Snapshot};
use vietcell_i18n::t;

impl History {
    pub(crate) fn group_begin(&mut self, before: Snapshot) {
        self.groups.push(before);
    }

    pub(crate) fn group_end(&mut self, after: Snapshot) -> Result<(), &'static str> {
        let before = self.groups.pop().ok_or(t!("No undo group is open"))?;
        if self.groups.is_empty() {
            self.record(before, after);
        }
        Ok(())
    }

    pub(crate) fn group_rollback(&mut self) -> Option<Snapshot> {
        self.groups.pop()
    }

    pub(crate) fn abort_groups(&mut self) -> Option<Snapshot> {
        let before = self.groups.first().cloned();
        self.groups.clear();
        before
    }
}
