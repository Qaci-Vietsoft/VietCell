//! The only production implementation of the state-mutation capabilities.

use super::spec::{State, Workspace};
use crate::{
    history::{History, budget::HistoryBudget},
    session::{
        Document, DocumentId, Selection, SessionState,
        content::{Content, make_mut},
        lifecycle::{CloseDecision, DISCARD_REQUIRED},
    },
};
use std::sync::Arc;
use vietcell_core::serial::DateSystem;
use vietcell_i18n::t;

pub(crate) struct Context<'a> {
    pub state: &'a mut SessionState,
    pub target: Option<DocumentId>,
    pub budget: HistoryBudget,
}

impl Context<'_> {
    fn doc(&self) -> Option<&Document> {
        self.target.and_then(|id| self.state.documents.get(&id))
    }
    fn doc_mut(&mut self) -> Result<&mut Document, &'static str> {
        self.target
            .and_then(|id| self.state.documents.get_mut(&id))
            .ok_or(t!("No workbook is open"))
    }
}

impl Workspace for Context<'_> {
    fn document_id(&self) -> Option<DocumentId> {
        self.target
    }
    fn content_snapshot(&self) -> Option<Arc<dyn Content>> {
        self.doc().map(Document::content_snapshot)
    }
    fn recovery_store(&self) -> Option<Arc<crate::io::autosave::Store>> {
        self.state.recovery.clone()
    }
    fn recovery_checkpoint(&self) -> Option<&crate::io::autosave::Checkpoint> {
        self.doc().and_then(Document::recovery_checkpoint)
    }
    fn command_set_recovery_checkpoint(
        &mut self,
        checkpoint: Option<crate::io::autosave::Checkpoint>,
    ) -> Result<(), &'static str> {
        self.doc_mut()?.recovery = checkpoint;
        Ok(())
    }
    fn command_mark_recovered(&mut self) -> Result<(), &'static str> {
        self.doc_mut()?.recovered = true;
        Ok(())
    }
    fn clipboard(&self) -> Option<&Arc<crate::cmd::clipboard::Clipboard>> {
        self.state.clipboard.as_ref()
    }
    fn command_set_clipboard(
        &mut self,
        clipboard: Arc<crate::cmd::clipboard::Clipboard>,
    ) -> Result<(), &'static str> {
        self.state.clipboard = Some(clipboard);
        Ok(())
    }
    fn state(&self) -> State {
        match self.doc() {
            Some(doc) => State {
                has_document: true,
                modified: doc.is_modified(),
                can_undo: doc.history.can_undo(),
                can_redo: doc.history.can_redo(),
                selected_cells: doc.selection.selected_cells(),
            },
            None => State::default(),
        }
    }
    fn content(&self) -> Option<&dyn Content> {
        self.doc().map(Document::content)
    }
    fn selection(&self) -> Option<&Selection> {
        self.doc().map(Document::selection)
    }
    fn date_system(&self) -> Option<DateSystem> {
        self.doc().map(Document::date_system)
    }
    fn file(&self) -> Option<&crate::session::FileInfo> {
        self.doc().and_then(Document::file)
    }
    fn document_for_source(&self, path: &std::path::Path) -> Option<DocumentId> {
        self.state.documents.iter().find_map(|(id, doc)| {
            doc.file
                .as_ref()
                .filter(|f| f.source_path.as_deref() == Some(path))
                .map(|_| *id)
        })
    }
    fn locale(&self) -> Option<&crate::locale::Selection> {
        self.state.locale.as_ref()
    }
    fn assist_hook(&self) -> Option<&Arc<dyn crate::assist_hook::FormulaDraftHook>> {
        self.state.assist.as_ref()
    }
    fn assist_connect_hook(&self) -> Option<&Arc<dyn crate::assist_hook::AssistConnectHook>> {
        self.state.assist_connect.as_ref()
    }
    fn print_service(&self) -> Option<&Arc<dyn crate::print_hook::PrintService>> {
        self.state.print_service.as_ref()
    }
    fn command_set_locale(
        &mut self,
        selection: crate::locale::Selection,
    ) -> Result<(), &'static str> {
        // No document is touched and no history step is written: the locale decides how stored
        // values are shown, never what they are.
        self.state.locale = Some(selection);
        Ok(())
    }
    fn history_group_depth(&self) -> usize {
        self.doc().map_or(0, |d| d.history.group_depth())
    }
    fn command_set_file(&mut self, file: crate::session::FileInfo) -> Result<(), &'static str> {
        self.doc_mut()?.file = Some(file);
        Ok(())
    }
    fn command_content_mut(&mut self) -> Option<&mut dyn Content> {
        make_mut(&mut self.doc_mut().ok()?.content)
    }
    fn command_set_selection(&mut self, selection: Selection) -> Result<(), &'static str> {
        self.doc_mut()?.selection = selection;
        Ok(())
    }
    fn command_open_document(
        &mut self,
        content: Arc<dyn Content>,
        selection: Selection,
        system: DateSystem,
    ) -> Result<DocumentId, &'static str> {
        let next = self
            .state
            .next_id
            .checked_add(1)
            .ok_or(t!("Document identifiers are exhausted"))?;
        let id = DocumentId(next);
        self.state.next_id = next;
        self.state.documents.insert(
            id,
            Document {
                saved: content.clone(),
                content,
                selection,
                history: History::new(self.budget),
                date_system: system,
                file: None,
                recovery: None,
                recovered: false,
            },
        );
        self.state.active = Some(id);
        self.target = Some(id);
        Ok(id)
    }
    fn command_activate_document(&mut self, id: DocumentId) -> Result<(), &'static str> {
        if !self.state.documents.contains_key(&id) {
            return Err(t!("The requested document is not open"));
        }
        self.state.active = Some(id);
        self.target = Some(id);
        Ok(())
    }
    fn command_mark_saved(&mut self) -> Result<(), &'static str> {
        let doc = self.doc_mut()?;
        if doc.history.group_depth() > 0 {
            return Err(t!("Finish or roll back the undo group before saving"));
        }
        doc.saved = doc.content.clone();
        doc.recovered = false;
        Ok(())
    }
    fn command_close_document(
        &mut self,
        decision: Option<CloseDecision>,
    ) -> Result<(), &'static str> {
        let doc = self.doc_mut()?;
        if doc.history.group_depth() > 0 {
            return Err(t!("Finish or roll back the undo group before closing"));
        }
        if decision == Some(CloseDecision::Cancel) {
            return Ok(());
        }
        if doc.is_modified() && decision != Some(CloseDecision::Discard) {
            return Err(DISCARD_REQUIRED);
        }
        if let Some(id) = self.target {
            self.state.documents.remove(&id);
            if self.state.active == Some(id) {
                self.state.active = self.state.documents.keys().next().copied();
            }
            self.target = None;
        }
        Ok(())
    }
    fn command_undo(&mut self) -> Result<(), &'static str> {
        let doc = self.doc_mut()?;
        if doc.history.group_depth() > 0 {
            return Err(t!(
                "Undo and redo are unavailable while an undo group is open"
            ));
        }
        if let Some(snapshot) = doc.history.undo() {
            doc.restore(snapshot);
        }
        Ok(())
    }
    fn command_redo(&mut self) -> Result<(), &'static str> {
        let doc = self.doc_mut()?;
        if doc.history.group_depth() > 0 {
            return Err(t!(
                "Undo and redo are unavailable while an undo group is open"
            ));
        }
        if let Some(snapshot) = doc.history.redo() {
            doc.restore(snapshot);
        }
        Ok(())
    }
    fn command_group_begin(&mut self) -> Result<(), &'static str> {
        let doc = self.doc_mut()?;
        doc.history.group_begin(doc.snapshot());
        Ok(())
    }
    fn command_group_end(&mut self) -> Result<(), &'static str> {
        let doc = self.doc_mut()?;
        doc.history.group_end(doc.snapshot())
    }
    fn command_group_rollback(&mut self) -> Result<(), &'static str> {
        let doc = self.doc_mut()?;
        let before = doc
            .history
            .group_rollback()
            .ok_or(t!("No undo group is open"))?;
        doc.restore(before);
        Ok(())
    }
    fn command_abort_groups(&mut self) -> usize {
        let mut count = 0;
        for doc in self.state.documents.values_mut() {
            if let Some(before) = doc.history.abort_groups() {
                doc.restore(before);
                count += 1;
            }
        }
        count
    }
}
