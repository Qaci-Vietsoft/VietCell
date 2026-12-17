//! Toolkit-free open documents. Mutations are exposed only to registered command bodies.

pub mod content;
pub mod execute;
pub mod lifecycle;

use crate::{
    cmd::Registry,
    history::{History, Snapshot, budget::HistoryBudget},
};
use content::Content;
use std::{collections::BTreeMap, sync::Arc};
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    serial::DateSystem,
};

#[derive(Clone, Debug, PartialEq)]
pub struct RecordedCommand {
    pub id: String,
    pub params: crate::cmd::ParamValues,
    pub document: Option<DocumentId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DocumentId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub sheet: String,
    pub active_cell: CellAddr,
    pub areas: Vec<RangeAddr>,
}

impl Selection {
    pub fn new(sheet: impl Into<String>, cell: CellAddr) -> Self {
        Self {
            sheet: sheet.into(),
            active_cell: cell,
            areas: Vec::new(),
        }
    }
    pub fn selected_cells(&self) -> u64 {
        if self.areas.is_empty() {
            return 1;
        }
        self.areas.iter().fold(0u64, |sum, range| {
            sum.saturating_add(u64::from(range.row_count()) * u64::from(range.column_count()))
        })
    }
    pub(crate) fn estimated_bytes(&self) -> usize {
        self.sheet.len().saturating_add(
            self.areas
                .len()
                .saturating_mul(std::mem::size_of::<RangeAddr>()),
        )
    }
}

#[derive(Clone, Debug)]
pub struct Document {
    pub(crate) content: Arc<dyn Content>,
    pub(crate) saved: Arc<dyn Content>,
    pub(crate) selection: Selection,
    pub(crate) history: History,
    pub(crate) date_system: DateSystem,
    pub(crate) file: Option<FileInfo>,
    pub(crate) recovery: Option<crate::io::autosave::Checkpoint>,
    pub(crate) recovered: bool,
}

#[derive(Clone, Debug)]
pub struct FileInfo {
    /// Canonical source identity also survives a data import whose save path is unset.
    pub source_path: Option<std::path::PathBuf>,
    pub read_only: bool,
    pub path: Option<std::path::PathBuf>,
    pub original: Option<Arc<[u8]>>,
    pub requires_conversion: bool,
}

impl Document {
    pub fn file(&self) -> Option<&FileInfo> {
        self.file.as_ref()
    }
    pub fn content(&self) -> &dyn Content {
        self.content.as_ref()
    }
    /// An immutable snapshot lease for derived layout caches. Commands fork before writing.
    pub fn content_snapshot(&self) -> Arc<dyn Content> {
        self.content.clone()
    }
    pub fn selection(&self) -> &Selection {
        &self.selection
    }
    pub fn history(&self) -> &History {
        &self.history
    }
    pub fn date_system(&self) -> DateSystem {
        self.date_system
    }
    pub fn is_modified(&self) -> bool {
        self.recovered || !self.content.same_content(self.saved.as_ref())
    }
    pub fn recovery_checkpoint(&self) -> Option<&crate::io::autosave::Checkpoint> {
        self.recovery.as_ref()
    }
    pub(crate) fn snapshot(&self) -> Snapshot {
        Snapshot {
            content: self.content.clone(),
            selection: self.selection.clone(),
        }
    }
    pub(crate) fn restore(&mut self, snapshot: Snapshot) {
        self.content = snapshot.content;
        self.selection = snapshot.selection;
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct SessionState {
    pub recovery: Option<Arc<crate::io::autosave::Store>>,
    pub clipboard: Option<Arc<crate::cmd::clipboard::Clipboard>>,
    pub documents: BTreeMap<DocumentId, Document>,
    pub active: Option<DocumentId>,
    pub next_id: u64,
    pub recorded: Vec<RecordedCommand>,
    /// The active locale, or `None` until one is chosen. Session state rather than document
    /// state: a person works in one set of conventions whichever workbook is in front of them,
    /// and the locale a workbook was authored in is a separate thing the file carries.
    pub locale: Option<crate::locale::Selection>,
    /// The configured assistant, if the client that built this session wired one in. See
    /// `crate::assist_hook` for why this is a trait object defined here rather than a
    /// dependency on `vietcell-assist`.
    pub assist: Option<Arc<dyn crate::assist_hook::FormulaDraftHook>>,
    /// Validates, stores and enables a pasted assistant credential. Separate from `assist`
    /// above because drafting a formula and connecting the assistant are different capabilities
    /// a client may wire in independently (a test session typically needs neither).
    pub assist_connect: Option<Arc<dyn crate::assist_hook::AssistConnectHook>>,
    pub print_service: Option<Arc<dyn crate::print_hook::PrintService>>,
}

/// Registry and state are private. A caller can inspect them but changes use `execute`.
#[derive(Debug)]
pub struct Session {
    pub(crate) registry: Registry,
    pub(crate) state: SessionState,
    pub(crate) budget: HistoryBudget,
}

impl Session {
    /// Configure native recovery before handing the session to a client. Recording and restore
    /// still run exclusively through the registry; ordinary test/headless sessions write nothing.
    pub fn with_recovery_store(mut self, store: crate::io::autosave::Store) -> Self {
        self.state.recovery = Some(Arc::new(store));
        self
    }
    pub fn recovery_store(&self) -> Option<&crate::io::autosave::Store> {
        self.state.recovery.as_deref()
    }
    /// A read-only snapshot of the last copied cell block.
    pub fn clipboard(&self) -> Option<&crate::cmd::clipboard::Clipboard> {
        self.state.clipboard.as_deref()
    }
    pub fn new(mut registry: Registry) -> Result<Self, crate::cmd::RegistryError> {
        registry.register_all(crate::cmd::automate::commands()?)?;
        let mut state = SessionState::default();
        // A session always has an active locale: every display path needs one, and leaving it
        // unset would make "no locale yet" a state every caller had to handle. A packaging
        // defect that stops the shipped locale loading leaves it `None` rather than failing
        // the session, and then values show as stored.
        let reported = crate::locale::system_tag();
        state.locale = crate::locale::select(None, reported.as_deref()).ok();
        Ok(Self {
            registry,
            state,
            budget: HistoryBudget::default(),
        })
    }
    pub fn with_history_budget(mut self, budget: HistoryBudget) -> Self {
        self.budget = budget;
        self
    }
    /// Wire an assistant into this session. Nothing calls it unless a command asks for it, and
    /// no session has one unless a client built it in -- a workspace that never calls this has
    /// `assist.formula.draft` report the assistant as unconfigured, never silently working.
    pub fn with_assist_hook(mut self, hook: Arc<dyn crate::assist_hook::FormulaDraftHook>) -> Self {
        self.state.assist = Some(hook);
        self
    }
    /// Wire a connect-the-assistant hook into this session. Same discipline as
    /// [`Session::with_assist_hook`]: nothing calls it unless a command asks for it, and no
    /// session has one unless a client built it in.
    pub fn with_assist_connect_hook(
        mut self,
        hook: Arc<dyn crate::assist_hook::AssistConnectHook>,
    ) -> Self {
        self.state.assist_connect = Some(hook);
        self
    }
    /// Whether a client has wired in a hook that can draft formulas -- not whether the
    /// assistant is *enabled*, which is a separate, provider-side configuration state that hook
    /// checks for itself when called.
    pub fn has_assist_hook(&self) -> bool {
        self.state.assist.is_some()
    }
    /// The installed formula-draft hook, for a client that calls it off its interface thread
    /// (see `cmd::assist_formula::prepare_draft`).
    pub fn assist_hook_arc(&self) -> Option<Arc<dyn crate::assist_hook::FormulaDraftHook>> {
        self.state.assist.clone()
    }
    /// Whether a client has wired in a hook that can connect the assistant. `assist.connect`
    /// reports [`crate::cmd::Outcome::Unsupported`] whenever this is `false`.
    pub fn has_assist_connect_hook(&self) -> bool {
        self.state.assist_connect.is_some()
    }
    /// Install a native or test spooler before the session is handed to a client.
    pub fn with_print_service(mut self, service: Arc<dyn crate::print_hook::PrintService>) -> Self {
        self.state.print_service = Some(service);
        self
    }
    /// The active locale, if one has been chosen.
    ///
    /// Carries the substitution with it, so a client reading this after a fallback sees that
    /// one happened rather than only its result.
    pub fn locale(&self) -> Option<&crate::locale::Selection> {
        self.state.locale.as_ref()
    }
    pub fn registry(&self) -> &Registry {
        &self.registry
    }
    pub fn active_id(&self) -> Option<DocumentId> {
        self.state.active
    }
    pub fn document(&self, id: DocumentId) -> Option<&Document> {
        self.state.documents.get(&id)
    }
    pub fn active_document(&self) -> Option<&Document> {
        self.state.active.and_then(|id| self.document(id))
    }
    pub fn documents(&self) -> impl Iterator<Item = (DocumentId, &Document)> {
        self.state.documents.iter().map(|(id, doc)| (*id, doc))
    }
    pub fn recorded_commands(&self) -> &[RecordedCommand] {
        &self.state.recorded
    }
}
