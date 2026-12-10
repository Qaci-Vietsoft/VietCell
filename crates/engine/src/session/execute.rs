//! Resolve, check enablement, validate, then run. Programmatic calls never collect UI input.

use super::{DocumentId, RecordedCommand, Session};
use crate::cmd::context::Context;
use crate::cmd::{CommandOutcome, Enabled, Outcome, ParamValues, UiRequest, Undo, Workspace};
use std::panic::{AssertUnwindSafe, catch_unwind};
use vietcell_i18n::t;

impl Session {
    pub fn execute(&mut self, id: &str, params: ParamValues) -> CommandOutcome {
        self.execute_on(self.state.active, id, params)
    }

    pub fn execute_for(
        &mut self,
        document: DocumentId,
        id: &str,
        params: ParamValues,
    ) -> CommandOutcome {
        if !self.state.documents.contains_key(&document) {
            return self.fail_for(Some(document), t!("The requested document is not open"));
        }
        self.execute_on(Some(document), id, params)
    }

    fn execute_on(
        &mut self,
        target: Option<DocumentId>,
        id: &str,
        params: ParamValues,
    ) -> CommandOutcome {
        let before = self.state.clone();
        let resolved = self
            .registry
            .resolve(id)
            .map(|(spec, alias)| (spec.id.as_str().to_owned(), alias));
        match catch_unwind(AssertUnwindSafe(|| self.execute_inner(target, id, params))) {
            Ok(result) => result,
            Err(_) => {
                self.state = before;
                self.rollback_failed_group(target);
                let (canonical, alias) = resolved.unwrap_or_else(|| (id.to_owned(), None));
                let mut result = CommandOutcome::panicked_command(&canonical);
                result.alias = alias;
                result
            }
        }
    }

    fn execute_inner(
        &mut self,
        target: Option<DocumentId>,
        id: &str,
        params: ParamValues,
    ) -> CommandOutcome {
        let Some((spec, alias)) = self.registry.resolve(id) else {
            self.rollback_failed_group(target);
            return CommandOutcome::unknown_command(id);
        };
        let spec = spec.clone();
        let state = Context {
            state: &mut self.state,
            target,
            budget: self.budget,
        }
        .state();
        if let Enabled::No { reason } = spec.enabled_in(state) {
            return self.fail_for(target, reason);
        }
        let valid = match params.validate(spec.params) {
            Ok(valid) => valid,
            Err(error) => {
                self.rollback_failed_group(target);
                return CommandOutcome::parameter_error(error);
            }
        };
        let before = self.state.clone();
        let outcome = (spec.run)(
            &mut Context {
                state: &mut self.state,
                target,
                budget: self.budget,
            },
            &valid,
        );
        if matches!(
            outcome,
            Outcome::Failed { .. }
                | Outcome::FailedWithContext { .. }
                | Outcome::Unsupported { .. }
        ) {
            self.state = before;
            self.rollback_failed_group(target);
        } else {
            // A ViewOnly declaration must not hide a document write from history.
            let changed = before.documents.iter().any(|(id, doc)| {
                self.state
                    .documents
                    .get(id)
                    .is_some_and(|after| !doc.content.same_content(after.content.as_ref()))
            });
            if spec.undo == Undo::ViewOnly
                && changed
                && !matches!(
                    spec.id.as_str(),
                    "history.undo"
                        | "history.redo"
                        | "history.groupRollback"
                        | "automate.stopAction"
                )
            {
                self.state = before;
                return self.fail_for(
                    target,
                    t!("A view-only command attempted to change document content"),
                );
            }
            if spec.undo == Undo::Undoable {
                for (id, old) in &before.documents {
                    if let Some(doc) = self.state.documents.get_mut(id) {
                        doc.history.record(old.snapshot(), doc.snapshot());
                    }
                }
            }
        }
        if spec.is_recordable() && outcome.is_complete() {
            self.state.recorded.push(RecordedCommand {
                id: spec.id.as_str().to_owned(),
                params: valid.values().clone(),
                document: target,
            });
        }
        CommandOutcome {
            outcome,
            ui_request: None,
            defaults: valid.defaults().to_vec(),
            alias,
            diagnostic: None,
        }
    }

    fn rollback_failed_group(&mut self, target: Option<DocumentId>) {
        if let Some(doc) = target.and_then(|id| self.state.documents.get_mut(&id))
            && let Some(before) = doc.history.abort_groups()
        {
            doc.restore(before);
        }
    }

    fn fail_for(
        &mut self,
        target: Option<DocumentId>,
        reason: impl Into<String>,
    ) -> CommandOutcome {
        self.rollback_failed_group(target);
        CommandOutcome::failed(reason)
    }

    /// A menu client explicitly asks to collect input. Execution itself never opens a dialog.
    pub fn request_input(&self, id: &str) -> CommandOutcome {
        let Some((spec, alias)) = self.registry.resolve(id) else {
            return CommandOutcome::unknown_command(id);
        };
        let mut result =
            CommandOutcome::failed(t!("Input is required before this command can run"));
        result.ui_request = Some(UiRequest::Dialog {
            command: spec.id.as_str().to_owned(),
            title: spec.label,
            params: spec.params.to_vec(),
        });
        result.alias = alias;
        result
    }

    pub fn group_begin(&mut self) -> CommandOutcome {
        self.execute("history.groupBegin", ParamValues::new())
    }
    pub fn group_end(&mut self) -> CommandOutcome {
        self.execute("history.groupEnd", ParamValues::new())
    }
    pub fn group_rollback(&mut self) -> CommandOutcome {
        self.execute("history.groupRollback", ParamValues::new())
    }

    pub fn grouped(&mut self, action: impl FnOnce(&mut Self) -> CommandOutcome) -> CommandOutcome {
        let original = self.state.clone();
        let begin = self.group_begin();
        if !begin.outcome.is_complete() {
            return begin;
        }
        let result = match catch_unwind(AssertUnwindSafe(|| action(self))) {
            Ok(result) => result,
            Err(_) => {
                self.state = original;
                self.rollback_failed_group(self.state.active);
                return CommandOutcome::failed(t!(
                    "The grouped action failed unexpectedly; all changes were rolled back"
                ));
            }
        };
        if !result.outcome.is_complete() {
            self.state = original;
            if matches!(
                result.outcome,
                Outcome::Partial { .. } | Outcome::Unsupported { .. }
            ) {
                return CommandOutcome::failed(t!(
                    "The grouped action did not complete; all changes were rolled back"
                ));
            }
            return result;
        }
        let end = self.group_end();
        if !end.outcome.is_complete() {
            self.state = original;
            return end;
        }
        result
    }
}
