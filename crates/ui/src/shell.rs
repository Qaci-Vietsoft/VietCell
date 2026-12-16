pub mod history;
pub mod status;
use crate::{
    commands::bindings::{self, PathKind},
    editor::{self, Editor, Surface},
    fonts,
    grid::{self, GridState},
    gridcraft::ribbon,
    sheet_tabs, theme,
};
use egui::{Id, Key, RichText};
use vietcell_core::addr::CellAddr;
use vietcell_core::value::Value;
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues, State},
};
use vietcell_i18n::{Catalogue, t};
use vietcell_model::{Workbook, sheet::Sheet};

pub struct Shell {
    pub(crate) recovery: crate::recovery::State,
    session: Session,
    catalogue: Catalogue,
    editor: Editor,
    grid: GridState,
    last: Option<CommandOutcome>,
    bound_message: bool,
    confirm_close: bool,
    sheet_dialog: Option<sheet_tabs::Dialog>,
    ribbon: ribbon::RibbonState,
    file_picker: Box<dyn crate::files::FilePicker>,
    conversion: Option<crate::files::Conversion>,
    text_import: Option<crate::files::Import>,
    read_only_open: Option<std::path::PathBuf>,
    text_export: Option<crate::files::TextExport>,
    print_preview: Option<crate::print::Preview>,
    pdf_export: Option<crate::files::PdfExport>,
    template: Option<&'static str>,
    settings_locale: Option<&'static str>,
    clipboard_output: Option<String>,
    request_paste: bool,
    window_title: String,
    macro_recording: bool,
    macro_steps: Vec<(String, ParamValues)>,
    /// Per-category consent for the AI assistant, this session. Own `Arc` regardless of which
    /// `FormulaDraftHook` is installed (a fixture in tests, the real one in `Shell::new`), since
    /// the disclosure gate is a UI-level concern that must exist even when no hook does -- the
    /// Tab trigger always checks it before asking.
    assist_consent: std::sync::Arc<std::sync::Mutex<vietcell_assist::consent::Consent>>,
    /// Set while the disclosure is shown, waiting on the user's confirm or decline.
    assist_pending_description: Option<String>,
    /// A drafted formula awaiting Accept or Reject.
    assist_draft: Option<crate::assist::draft::DraftPopup>,
    /// The connect panel, shown while the user is connecting the AI assistant.
    assist_connect: Option<crate::assist::connect::ConnectPanel>,
}
impl Shell {
    pub fn new(ctx: &egui::Context) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        fonts::install(ctx);
        theme::install(ctx);
        let mut session = Session::new(cmd::workbook::registry()?)?;
        session.execute("file.new", ParamValues::new());
        let (session, consent) = crate::assist::wire_real_hook(session);
        let mut shell = Self::from_session(session, Catalogue::vietnamese()?);
        shell.assist_consent = consent;
        Ok(shell)
    }
    /// Like [`Shell::from_session`], but also wires the real assistant hooks onto `session`
    /// first -- for an app that needs a customized session (a print service, a recovery store, a
    /// startup file) and still wants the AI assistant to actually work, which neither
    /// [`Shell::new`] (builds its own bare session, no way to inject customizations) nor plain
    /// [`Shell::from_session`] (deliberately skips assistant wiring, so tests can install a
    /// fixture hook instead) can do alone.
    pub fn from_session_with_assistant(session: Session, catalogue: Catalogue) -> Self {
        let (session, consent) = crate::assist::wire_real_hook(session);
        let mut shell = Self::from_session(session, catalogue);
        shell.assist_consent = consent;
        shell
    }
    pub fn from_session(session: Session, catalogue: Catalogue) -> Self {
        let mut shell = Self {
            recovery: crate::recovery::State::default(),
            session,
            catalogue,
            editor: Editor::default(),
            grid: GridState::default(),
            last: None,
            bound_message: false,
            confirm_close: false,
            sheet_dialog: None,
            ribbon: ribbon::RibbonState::default(),
            file_picker: Box::new(crate::files::NativePicker),
            conversion: None,
            text_import: None,
            read_only_open: None,
            text_export: None,
            print_preview: None,
            pdf_export: None,
            template: None,
            settings_locale: None,
            clipboard_output: None,
            request_paste: false,
            window_title: String::new(),
            macro_recording: false,
            macro_steps: Vec::new(),
            assist_consent: std::sync::Arc::default(),
            assist_pending_description: None,
            assist_draft: None,
            assist_connect: None,
        };
        shell.sync_editor();
        shell.offer_recovery();
        if shell
            .active()
            .is_some_and(|(_, c)| c.row() > 1 || c.column() > 1)
        {
            shell.grid.reveal = true;
        }
        shell
    }
    pub fn session(&self) -> &Session {
        &self.session
    }
    pub fn with_file_picker(mut self, picker: impl crate::files::FilePicker + 'static) -> Self {
        self.file_picker = Box::new(picker);
        self
    }
    /// Open a document supplied by the launcher or a command-line file argument.
    pub fn open_file(&mut self, path: &std::path::Path) -> bool {
        if !self.commit() {
            return false;
        }
        self.prepare_open(path.to_path_buf(), false)
    }
    fn prepare_open(&mut self, path: std::path::PathBuf, read_only: bool) -> bool {
        use vietcell_engine::cmd::file;
        if !file::is_already_open(&self.session, &path) {
            if !read_only && file::needs_read_only(&path).unwrap_or(false) {
                self.read_only_open = Some(path);
                return true;
            }
            if file::needs_text_preview(&path).unwrap_or(false) {
                self.text_import = Some(
                    crate::files::Import::with_locale(
                        path,
                        self.session.locale().map(|s| s.locale.clone()),
                    )
                    .with_read_only(read_only),
                );
                return true;
            }
        }
        let opened = self.execute(
            "file.open",
            ParamValues::new()
                .with("path", ParamValue::Text(path.display().to_string()))
                .with("readOnly", ParamValue::Logical(read_only)),
        );
        self.sync_editor();
        self.grid.reveal = true;
        opened
    }
    fn invoke_file(&mut self, command: &str) {
        self.invoke_file_at(command, "");
    }
    fn invoke_file_at(&mut self, command: &str, timestamp: &str) {
        use crate::files::Purpose;
        let purpose = match command {
            "file.open" => Purpose::Open,
            "file.exportCsv" => Purpose::ExportText,
            "file.exportOds" => Purpose::ExportOds,
            "file.exportPdf" => Purpose::ExportPdf,
            _ => Purpose::Save,
        };
        let existing = if command == "file.save" {
            self.session
                .active_document()
                .and_then(|d| d.file())
                .and_then(|f| f.path.clone())
        } else {
            None
        };
        let Some(mut path) = existing.or_else(|| self.file_picker.choose(purpose, &self.catalogue))
        else {
            return;
        };
        if purpose == Purpose::Open {
            self.prepare_open(path, false);
            return;
        }
        if purpose != Purpose::Open && path.extension().is_none() {
            path.set_extension(match purpose {
                Purpose::Save => "xlsx",
                Purpose::ExportOds => "ods",
                Purpose::ExportText => "csv",
                Purpose::ExportPdf => "pdf",
                // `invoke_file_at` never derives this purpose; the insertImage control
                // chooses a path through the same picker but executes a different command
                // directly instead of calling this method.
                Purpose::Open | Purpose::InsertImage => return,
            });
        }
        if purpose == Purpose::ExportText {
            self.text_export = Some(crate::files::TextExport::new(
                path,
                self.session
                    .locale()
                    .map_or(';', |s| s.locale.list_separator),
            ));
            return;
        }
        if purpose == Purpose::ExportPdf
            && timestamp.is_empty()
            && self
                .active()
                .is_some_and(|(sheet, _)| vietcell_engine::printing::needs_timestamp(&sheet.print))
        {
            self.pdf_export = Some(crate::files::PdfExport::new(path));
            return;
        }
        let conversion = purpose == Purpose::Save
            && self.session.active_document().is_some_and(|d| {
                d.is_modified() && d.file().is_some_and(|f| f.requires_conversion)
            });
        let case_collision = if purpose == Purpose::Save {
            vietcell_engine::cmd::file::case_collision(&path)
                .ok()
                .flatten()
        } else {
            None
        };
        if conversion || case_collision.is_some() {
            self.conversion = Some(crate::files::Conversion {
                command: if command == "file.saveAs" {
                    "file.saveAs"
                } else {
                    "file.save"
                },
                path,
                allow_conversion: conversion,
                case_collision,
            });
            return;
        }
        let mut params =
            ParamValues::new().with("path", ParamValue::Text(path.display().to_string()));
        if purpose == Purpose::ExportPdf {
            params = params.with("timestamp", ParamValue::Text(timestamp.to_owned()));
        }
        self.execute(command, params);
        self.sync_editor();
        self.grid.reveal = true;
    }
    pub fn grid_state(&self) -> &GridState {
        &self.grid
    }
    pub fn last_outcome(&self) -> Option<&CommandOutcome> {
        self.last.as_ref()
    }
    fn active(&self) -> Option<(&Sheet, CellAddr)> {
        active(&self.session)
    }
    fn sync_editor(&mut self) {
        self.editor.draft = self.active().map_or_else(String::new, |(sheet, cell)| {
            match &sheet.cells.get(cell).content {
                vietcell_model::cells::CellContent::Formula { source, .. } => {
                    vietcell_engine::calculation::display_formula(
                        source,
                        self.session.locale().is_none_or(|l| l.tag() == "vi-VN"),
                    )
                }
                _ => editor::input_text(sheet.cells.get(cell)),
            }
        });
        self.editor.dirty = false;
        self.editor.surface = None;
        self.editor.request_focus = false;
        self.editor.reset_pointing();
    }
    fn execute(&mut self, id: &str, params: ParamValues) -> bool {
        let recordable = self.macro_recording
            && !id.starts_with("macro.")
            && self.session.registry().find(id).is_some_and(|s| {
                matches!(s.recording, vietcell_engine::cmd::Recording::Recordable)
            });
        let kept = recordable.then(|| params.clone());
        let outcome = self.session.execute(id, params);
        let success = outcome.outcome.is_complete();
        if success && let Some(kept) = kept {
            self.macro_steps.push((id.to_owned(), kept));
        }
        self.last = Some(outcome);
        self.bound_message = false;
        success
    }
    fn macro_note(&mut self, text: String) {
        self.last = Some(vietcell_engine::cmd::Outcome::done_with_text(text, Vec::new()).into());
        self.bound_message = false;
    }
    fn macro_toggle(&mut self) {
        if self.macro_recording {
            self.macro_recording = false;
            let n = self.macro_steps.len();
            self.macro_note(format!(
                "Đã dừng ghi macro: {n} thao tác. Bấm \"Phát lại\" để chạy lại."
            ));
        } else {
            self.macro_steps.clear();
            self.macro_recording = true;
            self.macro_note(
                "Đang ghi macro: mọi thao tác ghi được sẽ được lưu. Bấm lại để dừng.".to_owned(),
            );
        }
    }
    fn macro_play(&mut self) {
        if self.macro_recording {
            self.macro_note("Hãy dừng ghi macro trước khi phát lại.".to_owned());
            return;
        }
        if self.macro_steps.is_empty() {
            self.macro_note("Chưa có macro nào được ghi.".to_owned());
            return;
        }
        let steps = self.macro_steps.clone();
        let total = steps.len();
        let _ = self
            .session
            .execute("history.groupBegin", ParamValues::new());
        let mut done = 0;
        for (id, params) in steps {
            if self.execute(&id, params) {
                done += 1;
            } else {
                break;
            }
        }
        let _ = self.session.execute("history.groupEnd", ParamValues::new());
        self.sync_editor();
        self.macro_note(format!("Đã phát lại macro: {done}/{total} thao tác."));
    }
    pub fn recovery_unavailable(&mut self, detail: String) {
        self.last = Some(
            vietcell_engine::cmd::Outcome::failed_with(
                t!("Automatic recovery is unavailable: {detail}"),
                [("detail", detail)],
            )
            .into(),
        );
    }
    fn offer_recovery(&mut self) {
        if self.session.recovery_store().is_none() {
            return;
        }
        let result = self
            .session
            .execute("file.recoveryList", ParamValues::new());
        if !result.outcome.is_complete() {
            self.last = Some(result);
        } else if !result.outcome.warnings().is_empty() {
            self.last = Some(
                vietcell_engine::cmd::Outcome::done_with(result.outcome.warnings().to_vec()).into(),
            );
        }
        if let Some(store) = self.session.recovery_store() {
            match store.list() {
                Ok(list) => self.recovery.records = list.records,
                Err(e) => self.recovery_unavailable(e.to_string()),
            }
        }
    }
    fn record_recovery(&mut self, force: bool) {
        if self.session.recovery_store().is_none() {
            return;
        }
        let ids: Vec<_> = self.session.documents().map(|(id, _)| id).collect();
        for id in ids {
            let outcome = self.session.execute_for(
                id,
                "file.recoveryRecord",
                ParamValues::new().with("force", ParamValue::Logical(force)),
            );
            if !outcome.outcome.is_complete() || !outcome.outcome.warnings().is_empty() {
                self.last = Some(outcome);
            }
        }
    }
    pub fn recovery_logic(&mut self, ctx: &egui::Context) {
        if self.session.recovery_store().is_none() {
            return;
        }
        let interval =
            std::time::Duration::from_secs(vietcell_engine::io::autosave::INTERVAL_SECONDS);
        let focused = ctx.input(|input| input.viewport().focused.unwrap_or(true));
        let focus_lost = self.recovery.focused && !focused;
        if focus_lost || self.recovery.last_tick.elapsed() >= interval {
            self.record_recovery(focus_lost);
            self.recovery.last_tick = std::time::Instant::now();
        }
        self.recovery.focused = focused;
        ctx.request_repaint_after(interval.saturating_sub(self.recovery.last_tick.elapsed()));
    }
    fn commit(&mut self) -> bool {
        if !self.editor.dirty {
            self.editor.surface = None;
            return true;
        }
        let Some((_, cell)) = self.active() else {
            return false;
        };
        let params = ParamValues::new()
            .with("cell", ParamValue::Cell(cell))
            .with("text", ParamValue::Text(self.editor.draft.clone()));
        if self.execute("cell.set", params) {
            self.sync_editor();
            true
        } else {
            false
        }
    }
    /// Tab was pressed on a draft starting with `=`: ask the assistant for a formula from the
    /// rest of the text. Shows the first-request disclosure instead of asking, if the
    /// `Structure` category has not yet been confirmed this session; the actual request is then
    /// made only once the user confirms (see the `assist-consent-disclosure` window in `show`).
    fn request_draft(&mut self) {
        let Some(description) = self
            .editor
            .draft
            .trim_start()
            .strip_prefix('=')
            .map(|rest| rest.trim().to_owned())
        else {
            return;
        };
        if description.is_empty() {
            return;
        }
        let needs_disclosure = self
            .assist_consent
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .needs_disclosure(vietcell_assist::consent::DataCategory::Structure);
        if needs_disclosure {
            self.assist_pending_description = Some(description);
        } else {
            self.run_draft_request(&description);
        }
    }
    fn run_draft_request(&mut self, description: &str) {
        let Some((_, cell)) = self.active() else {
            return;
        };
        if self.execute(
            "assist.formula.draft",
            ParamValues::new().with("description", ParamValue::Text(description.to_owned())),
        ) && let Some(cmd::Outcome::DoneWithText { text, .. }) =
            self.last.as_ref().map(|outcome| outcome.outcome.clone())
        {
            self.assist_draft = Some(crate::assist::draft::DraftPopup {
                cell,
                formula: text,
            });
        }
    }
    fn select(&mut self, cell: CellAddr) {
        self.grid.anchor = None;
        if !self.commit() {
            return;
        }
        if self.execute(
            "selection.set",
            ParamValues::new().with("cell", ParamValue::Cell(cell)),
        ) {
            self.sync_editor();
            self.grid.reveal = true;
        }
    }
    fn extend(&mut self, cell: CellAddr) {
        if !self.commit() {
            return;
        }
        let Some((_, active)) = self.active() else {
            return;
        };
        let anchor = *self.grid.anchor.get_or_insert(active);
        let range = format!("{anchor}:{cell}");
        if self.execute(
            "selection.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell(cell))
                .with("range", ParamValue::Text(range)),
        ) {
            self.sync_editor();
            self.grid.reveal = true;
        }
    }
    /// A column header was clicked: select the whole column, the same gesture Excel and
    /// Google Sheets use for "select this column."
    fn select_column(&mut self, col: u32) {
        let (Ok(top), Ok(bottom)) = (
            CellAddr::new(1, col),
            CellAddr::new(vietcell_core::addr::MAX_ROW, col),
        ) else {
            return;
        };
        self.grid.anchor = Some(top);
        if !self.commit() {
            return;
        }
        let range = format!("{top}:{bottom}");
        if self.execute(
            "selection.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell(top))
                .with("range", ParamValue::Text(range)),
        ) {
            self.sync_editor();
            self.grid.reveal = true;
        }
    }
    /// A column header was shift-clicked: extend the selection to span every column between
    /// the anchor column and this one, full height.
    fn extend_column(&mut self, col: u32) {
        if !self.commit() {
            return;
        }
        let Some((_, active)) = self.active() else {
            return;
        };
        let anchor = *self.grid.anchor.get_or_insert(active);
        let (Ok(top), Ok(bottom)) = (
            CellAddr::new(1, anchor.column().min(col)),
            CellAddr::new(vietcell_core::addr::MAX_ROW, anchor.column().max(col)),
        ) else {
            return;
        };
        let range = format!("{top}:{bottom}");
        if self.execute(
            "selection.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell(top))
                .with("range", ParamValue::Text(range)),
        ) {
            self.sync_editor();
            self.grid.reveal = true;
        }
    }
    /// A row header was clicked: select the whole row.
    fn select_row(&mut self, row: u32) {
        let (Ok(left), Ok(right)) = (
            CellAddr::new(row, 1),
            CellAddr::new(row, vietcell_core::addr::MAX_COLUMN),
        ) else {
            return;
        };
        self.grid.anchor = Some(left);
        if !self.commit() {
            return;
        }
        let range = format!("{left}:{right}");
        if self.execute(
            "selection.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell(left))
                .with("range", ParamValue::Text(range)),
        ) {
            self.sync_editor();
            self.grid.reveal = true;
        }
    }
    /// A row header was shift-clicked: extend the selection to span every row between the
    /// anchor row and this one, full width.
    fn extend_row(&mut self, row: u32) {
        if !self.commit() {
            return;
        }
        let Some((_, active)) = self.active() else {
            return;
        };
        let anchor = *self.grid.anchor.get_or_insert(active);
        let (Ok(left), Ok(right)) = (
            CellAddr::new(anchor.row().min(row), 1),
            CellAddr::new(anchor.row().max(row), vietcell_core::addr::MAX_COLUMN),
        ) else {
            return;
        };
        let range = format!("{left}:{right}");
        if self.execute(
            "selection.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell(left))
                .with("range", ParamValue::Text(range)),
        ) {
            self.sync_editor();
            self.grid.reveal = true;
        }
    }
    fn invoke_control(&mut self, command: &'static str) {
        if !self.commit() {
            return;
        }
        if command == "edit.paste" {
            self.request_paste = true;
            return;
        }
        if command == "macro.record" {
            self.macro_toggle();
            return;
        }
        if command == "macro.play" {
            self.macro_play();
            return;
        }
        if matches!(command, "edit.copy" | "edit.cut") {
            if self.execute(command, ParamValues::new()) {
                self.clipboard_output = self.session.clipboard().map(|c| c.text().to_owned());
                self.sync_editor();
            }
            return;
        }
        if command == "file.fromTemplate" {
            self.template = Some("gradebook");
            return;
        }
        if matches!(
            command,
            "page.setup" | "edit.fill" | "data.removeDuplicates" | "row.format" | "column.format"
        ) {
            self.sheet_dialog = sheet_tabs::Dialog::new(command, &self.session, &self.catalogue);
            return;
        }
        if command == "print.preview" {
            if self.execute(command, ParamValues::new()) {
                self.print_preview = crate::print::Preview::new(&self.session);
            }
            return;
        }
        if command == "assist.connect" {
            self.assist_connect = Some(crate::assist::connect::ConnectPanel::default());
            return;
        }
        if command == "data.setLocale" {
            self.settings_locale = Some(
                if self.session.locale().is_some_and(|s| s.tag() == "en-US") {
                    "en-US"
                } else {
                    "vi-VN"
                },
            );
            return;
        }
        if matches!(
            command,
            "file.open"
                | "file.save"
                | "file.saveAs"
                | "file.exportCsv"
                | "file.exportOds"
                | "file.exportPdf"
        ) {
            self.invoke_file(command);
            return;
        }
        if command == "file.recoveryList" {
            self.offer_recovery();
            return;
        }
        if command == "document.close"
            && self
                .session
                .active_document()
                .is_some_and(|d| d.is_modified())
        {
            self.confirm_close = true;
            return;
        }
        if self
            .session
            .registry()
            .find(command)
            .is_some_and(|s| s.params.iter().any(|p| p.is_required()))
        {
            self.sheet_dialog = sheet_tabs::Dialog::new(command, &self.session, &self.catalogue);
            return;
        }
        self.execute(command, ParamValues::new());
        self.sync_editor();
        self.grid.reveal = true;
    }
    fn keyboard(&mut self, ui: &egui::Ui) {
        if self.sheet_dialog.is_some()
            || !self.recovery.records.is_empty()
            || self.confirm_close
            || self.conversion.is_some()
            || self.text_import.is_some()
            || self.read_only_open.is_some()
            || self.text_export.is_some()
            || self.print_preview.is_some()
            || self.pdf_export.is_some()
            || self.template.is_some()
            || self.settings_locale.is_some()
            || self.assist_connect.is_some()
        {
            return;
        }
        let text_focus = ui.memory(|m| {
            m.has_focus(Id::unique(editor::BAR_ID)) || m.has_focus(Id::unique(editor::CELL_ID))
        });
        let events = ui.input(|i| i.events.clone());
        let mut toggled_checkbox = false;
        for event in events {
            match event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if modifiers.command && matches!(key, Key::O | Key::S) {
                        self.invoke_control(if key == Key::O {
                            "file.open"
                        } else if modifiers.shift {
                            "file.saveAs"
                        } else {
                            "file.save"
                        });
                        continue;
                    }
                    if modifiers.command && key == Key::F1 {
                        self.ribbon.collapsed = !self.ribbon.collapsed;
                        continue;
                    }
                    if key == Key::F9 {
                        self.invoke_control("formula.recalculate");
                        continue;
                    }
                    if text_focus {
                        continue;
                    }
                    if let Some(command) = history::shortcut(key, modifiers) {
                        self.invoke_control(command);
                        continue;
                    }
                    if modifiers.command && key == Key::N {
                        self.invoke_control("file.new");
                        continue;
                    }
                    if modifiers.command && key == Key::K {
                        self.invoke_control("insert.hyperlink");
                        continue;
                    }
                    if modifiers.command && key == Key::F {
                        self.invoke_control("edit.find");
                        continue;
                    }
                    if modifiers.command && key == Key::H {
                        self.invoke_control("edit.replace");
                        continue;
                    }
                    if modifiers.command && matches!(key, Key::B | Key::I | Key::U) {
                        self.invoke_control(match key {
                            Key::B => "home.bold",
                            Key::I => "home.italic",
                            _ => "home.underline",
                        });
                        continue;
                    }
                    if modifiers.command && !modifiers.shift && key == Key::D {
                        self.invoke_control("home.fillDown");
                        continue;
                    }
                    if modifiers.command && !modifiers.shift && key == Key::R {
                        self.invoke_control("home.fillRight");
                        continue;
                    }
                    if modifiers.command && key == Key::Backtick {
                        self.invoke_control("formulas.showFormulas");
                        continue;
                    }
                    if modifiers.command && modifiers.shift && key == Key::L {
                        self.invoke_control("data.filter");
                        continue;
                    }
                    if key == Key::Space && !modifiers.any() {
                        let active_cb = self.session.active_document().and_then(|doc| {
                            doc.content()
                                .as_any()
                                .downcast_ref::<Workbook>()
                                .and_then(|book| {
                                    let sel = doc.selection();
                                    book.sheet_named(&sel.sheet)
                                        .filter(|sheet| {
                                            cmd::controls::is_checkbox_cell(
                                                book,
                                                sheet,
                                                sel.active_cell,
                                            )
                                        })
                                        .map(|_| sel.active_cell)
                                })
                        });
                        if let Some(cell) = active_cb {
                            self.execute(
                                "cell.toggleCheckbox",
                                ParamValues::new().with("cell", ParamValue::Cell(cell)),
                            );
                            self.sync_editor();
                            toggled_checkbox = true;
                            continue;
                        }
                    }
                    if key == Key::F2 || key == Key::Enter {
                        self.editor.surface = Some(Surface::Cell);
                        self.editor.request_focus = true;
                        continue;
                    }
                    if key == Key::Delete || key == Key::Backspace {
                        self.editor.draft.clear();
                        self.editor.dirty = true;
                        self.commit();
                        continue;
                    }
                    if !modifiers.alt
                        && let Some((sheet, cell)) = self.active()
                        && let Some(next) = grid::selection::movement(
                            cell,
                            key,
                            modifiers.command,
                            self.grid.visible_rows,
                            sheet.cells.used_range(),
                            &|addr| !matches!(sheet.cells.get(addr).cached_value(), Value::Blank),
                        )
                    {
                        let next = grid::selection::visible_destination(sheet, cell, next);
                        if next == cell {
                            self.bound_message = true;
                        } else {
                            if modifiers.shift {
                                self.extend(next);
                            } else {
                                self.select(next);
                            }
                        }
                    }
                }
                egui::Event::Text(text) if !text_focus && !(toggled_checkbox && text == " ") => {
                    self.editor.draft = text;
                    self.editor.dirty = true;
                    self.editor.surface = Some(Surface::Cell);
                    self.editor.request_focus = true;
                }
                egui::Event::Copy if !text_focus => self.invoke_control("edit.copy"),
                egui::Event::Cut if !text_focus => self.invoke_control("edit.cut"),
                egui::Event::Paste(text) if !text_focus && self.commit() => {
                    self.execute(
                        "edit.paste",
                        ParamValues::new()
                            .with("text", ParamValue::Text(text))
                            .with("useInternal", ParamValue::Logical(false)),
                    );
                    self.sync_editor();
                    self.grid.reveal = true;
                }
                _ => {}
            }
        }
    }
    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.recovery_logic(ui.ctx());
        self.keyboard(ui);
        egui::Panel::top("title-and-commands")
            .frame(
                egui::Frame::NONE
                    .fill(theme::BACKGROUND)
                    .inner_margin(egui::Margin::symmetric(8, 4)),
            )
            .show(ui, |ui| {
                let filename = self
                    .session
                    .active_document()
                    .and_then(|d| d.file())
                    .and_then(|f| f.path.as_ref())
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .or_else(|| {
                        self.session
                            .active_document()
                            .and_then(|d| d.recovery_checkpoint())
                            .map(|c| {
                                if c.info.source.is_empty() {
                                    self.catalogue.translate(t!("Unsaved workbook")).to_owned()
                                } else {
                                    c.info.title.clone()
                                }
                            })
                    })
                    .unwrap_or_else(|| self.catalogue.translate(t!("Workbook")).to_owned());
                let modified = self
                    .session
                    .active_document()
                    .is_some_and(|d| d.is_modified());
                let window_title = t!(
                    &self.catalogue,
                    "{filename}{mark} - VietCell",
                    filename = filename.as_str(),
                    mark = if modified { " *" } else { "" }
                )
                .text;
                if self.window_title != window_title {
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Title(window_title.clone()));
                    self.window_title = window_title;
                }
                let current = state(&self.session);
                ui.horizontal(|ui| {
                    ui.set_min_height(34.0);
                    ui.label(
                        RichText::new("VietCell")
                            .size(18.0)
                            .color(theme::APP_TINT)
                            .family(egui::FontFamily::Name("Semibold".into())),
                    );
                    ui.separator();
                    let name_width = (ui.available_width() - 260.0).clamp(80.0, 320.0);
                    ui.add_sized(
                        [name_width, 26.0],
                        egui::Label::new(RichText::new(&filename).size(13.0)).truncate(),
                    )
                    .on_hover_text(&filename);
                    if modified {
                        let (dot, response) =
                            ui.allocate_exact_size(egui::vec2(8.0, 16.0), egui::Sense::hover());
                        ui.painter()
                            .circle_filled(dot.center(), 3.0, theme::APP_TINT);
                        response.on_hover_text(t!(&self.catalogue, "Unsaved changes"));
                    }
                    if self
                        .session
                        .active_document()
                        .and_then(|d| d.content().as_any().downcast_ref::<Workbook>())
                        .is_some_and(|b| b.manual_calculation)
                    {
                        ui.label(
                            RichText::new(t!(&self.catalogue, "Manual calculation"))
                                .size(11.0)
                                .color(theme::MUTED_TEXT),
                        )
                        .on_hover_text(t!(
                            &self.catalogue,
                            "Manual calculation: press F9 to refresh results"
                        ));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        for binding in bindings::BINDINGS
                            .iter()
                            .filter(|b| b.kind == PathKind::Toolbar)
                            .rev()
                        {
                            let enabled = self
                                .session
                                .registry()
                                .find(binding.command)
                                .is_some_and(|s| (s.enabled)(current).is_yes());
                            let icon = match binding.command {
                                "history.undo" => crate::gridcraft::icons::Icon::Undo,
                                "history.redo" => crate::gridcraft::icons::Icon::Redo,
                                "document.close" => crate::gridcraft::icons::Icon::Close,
                                _ => crate::gridcraft::icons::Icon::Sheet,
                            };
                            if ui
                                .add_enabled_ui(enabled, |ui| {
                                    crate::gridcraft::widgets::icon_button(
                                        ui,
                                        icon,
                                        self.catalogue.translate(binding.label),
                                        false,
                                    )
                                })
                                .inner
                                .clicked()
                            {
                                self.invoke_control(binding.command);
                            }
                        }
                        if ui
                            .add_enabled_ui(current.has_document, |ui| {
                                crate::gridcraft::widgets::icon_button(
                                    ui,
                                    crate::gridcraft::icons::Icon::Save,
                                    t!(&self.catalogue, "Quick save"),
                                    false,
                                )
                            })
                            .inner
                            .clicked()
                        {
                            self.invoke_control("file.save");
                        }
                    });
                });
                if let Some(action) =
                    ribbon::show(ui, &mut self.ribbon, &self.session, &self.catalogue)
                {
                    match action {
                        ribbon::Action::Run(command) => self.invoke_control(command),
                        ribbon::Action::RunWith(command, params) => {
                            if self.commit() {
                                self.execute(command, params);
                            }
                        }
                        ribbon::Action::Configure(command) => {
                            if self.commit() {
                                if command == "object.insertImage"
                                    || command == "page.setBackground"
                                {
                                    if let Some(path) = self
                                        .file_picker
                                        .choose(crate::files::Purpose::InsertImage, &self.catalogue)
                                    {
                                        self.execute(
                                            command,
                                            ParamValues::new().with(
                                                "path",
                                                ParamValue::Text(path.display().to_string()),
                                            ),
                                        );
                                    }
                                } else if command == "file.importCsv" {
                                    // The Data ribbon's quick entry into opening a text file
                                    // reuses the same picker and locale-aware preview as
                                    // File > Open rather than running file.importCsv directly;
                                    // that command stays reachable from the command line and
                                    // an agent, where a one-shot import with no dialog is the
                                    // point.
                                    if let Some(path) = self
                                        .file_picker
                                        .choose(crate::files::Purpose::Open, &self.catalogue)
                                    {
                                        self.prepare_open(path, false);
                                    }
                                } else if command.starts_with("file.") {
                                    self.invoke_file(command);
                                } else {
                                    self.sheet_dialog = sheet_tabs::Dialog::new(
                                        command,
                                        &self.session,
                                        &self.catalogue,
                                    );
                                }
                            }
                        }
                    }
                }
                ui.add_space(4.0);
                if let Some((_, cell)) = self.active() {
                    let address = cell.to_string();
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [70.0, 28.0],
                            egui::Label::new(
                                RichText::new(address).color(theme::APP_TINT).strong(),
                            ),
                        );
                        ui.separator();
                        if crate::gridcraft::widgets::icon_button(
                            ui,
                            crate::gridcraft::icons::Icon::Function,
                            t!(&self.catalogue, "Insert function from formula bar"),
                            false,
                        )
                        .clicked()
                        {
                            self.invoke_control("formula.insertFunction");
                        }
                        if crate::gridcraft::widgets::icon_button(
                            ui,
                            crate::gridcraft::icons::Icon::Assist,
                            t!(
                                &self.catalogue,
                                "AI formula assistant: type = followed by what you want, then press Tab. Click here to connect it."
                            ),
                            false,
                        )
                        .clicked()
                        {
                            self.invoke_control("assist.connect");
                        }
                        // Keep Tab for the assistant while a description is being written.
                        // egui's focus system claims Tab before any widget sees it unless the
                        // focused widget's event filter asks for it, so without this the
                        // "press Tab for an AI suggestion" the hint promises would only ever
                        // move focus to the next control -- the key never reaches the handler
                        // below. Only claimed while the draft is a formula, so Tab still
                        // navigates away from a plain value, as it does everywhere else.
                        let wants_tab = self.editor.draft.trim_start().starts_with('=');
                        let response = ui.add_sized(
                            [ui.available_width(), 28.0],
                            egui::TextEdit::singleline(&mut self.editor.draft)
                                .hint_text(t!(
                                    &self.catalogue,
                                    "Enter a value or formula; type = and a description, then Tab for an AI suggestion"
                                ))
                                .event_filter(egui::EventFilter {
                                    tab: wants_tab,
                                    horizontal_arrows: true,
                                    vertical_arrows: true,
                                    escape: false,
                                })
                                .id(Id::unique(editor::BAR_ID)),
                        );
                        response.widget_info(|| {
                            // `text_edit`'s fourth argument is the *hint*, which assistive
                            // technology reads as a placeholder, not as the field's name. Set
                            // `label` as well, or the formula bar exposes no accessible name at
                            // all -- which the shell's own accessibility rule forbids.
                            let name = self.catalogue.translate(bindings::label("cell.set"));
                            egui::WidgetInfo {
                                label: Some(name.to_owned()),
                                ..egui::WidgetInfo::text_edit(true, "", &self.editor.draft, name)
                            }
                        });
                        if self.editor.request_focus && self.editor.surface == Some(Surface::Bar) {
                            response.request_focus();
                            if let Some(byte_idx) = self.editor.caret
                                && let Some(mut state) =
                                    egui::TextEdit::load_state(ui.ctx(), response.id)
                            {
                                let char_idx = self
                                    .editor
                                    .draft
                                    .get(..byte_idx)
                                    .map_or(0, |s| s.chars().count());
                                state
                                    .cursor
                                    .set_char_range(Some(egui::text::CCursorRange::one(
                                        egui::text::CCursor::new(char_idx),
                                    )));
                                state.store(ui.ctx(), response.id);
                            }
                            self.editor.request_focus = false;
                        }
                        if response.changed() {
                            self.editor.surface = Some(Surface::Bar);
                            self.editor.dirty = true;
                            self.editor.point_ref_span = None;
                        }
                        if response.has_focus()
                            && let Some(state) = egui::TextEdit::load_state(ui.ctx(), response.id)
                            && let Some(range) = state.cursor.char_range()
                        {
                            let cidx = usize::from(range.primary.index);
                            let bidx = self
                                .editor
                                .draft
                                .char_indices()
                                .nth(cidx)
                                .map_or(self.editor.draft.len(), |(i, _)| i);
                            self.editor.caret = Some(bidx);
                        }
                        if response.has_focus()
                            && ui.input(|i| i.key_pressed(Key::Enter))
                            && self.commit()
                        {
                            response.surrender_focus();
                        }
                        if response.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
                            self.sync_editor();
                            response.surrender_focus();
                        }
                        if response.has_focus()
                            && self.editor.draft.trim_start().starts_with('=')
                            && ui.input(|i| i.key_pressed(Key::Tab) && i.modifiers.is_none())
                        {
                            self.request_draft();
                        }
                    });
                }
                ui.add_space(2.0);
            });
        egui::Panel::bottom("status")
            .frame(
                egui::Frame::NONE
                    .fill(theme::BACKGROUND)
                    .inner_margin(egui::Margin::symmetric(8, 4)),
            )
            .show(ui, |ui| {
                if self.session.active_document().is_some() {
                    if let Some(action) = sheet_tabs::draw(ui, &self.session, &self.catalogue)
                        && self.commit()
                    {
                        match action {
                            sheet_tabs::Action::Activate(command, name) => {
                                self.execute(
                                    command,
                                    ParamValues::new().with("sheet", ParamValue::Text(name)),
                                );
                                self.sync_editor();
                                self.grid.reveal = true;
                            }
                            sheet_tabs::Action::Configure(command) => {
                                self.sheet_dialog = sheet_tabs::Dialog::new(
                                    command,
                                    &self.session,
                                    &self.catalogue,
                                );
                            }
                        }
                    }
                    ui.separator();
                }
                status::draw(ui, self.last.as_ref(), self.bound_message, &self.catalogue);
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::CARD))
            .show(ui, |ui| {
                let action = if let Some(view) = grid_view(&self.session) {
                    grid::draw(ui, view, &mut self.editor, &mut self.grid, &self.catalogue)
                } else {
                    self.grid.clear_layout();
                    ui.centered_and_justified(|ui| {
                        ui.label(t!(&self.catalogue, "Create a workbook to begin"));
                    });
                    None
                };
                match action {
                    Some(grid::Action::Select(cell)) => self.select(cell),
                    Some(grid::Action::Extend(cell)) => self.extend(cell),
                    Some(grid::Action::SelectColumn(col)) => self.select_column(col),
                    Some(grid::Action::ExtendColumn(col)) => self.extend_column(col),
                    Some(grid::Action::SelectRow(row)) => self.select_row(row),
                    Some(grid::Action::ExtendRow(row)) => self.extend_row(row),
                    Some(grid::Action::SortColumn {
                        range,
                        column,
                        ascending,
                    }) => {
                        let Ok(key_addr) = CellAddr::new(1, column) else {
                            return;
                        };
                        let letter: String = key_addr
                            .to_string()
                            .chars()
                            .take_while(|c| c.is_ascii_alphabetic())
                            .collect();
                        if self.commit() {
                            self.execute(
                                "data.sort",
                                ParamValues::new()
                                    .with(
                                        "keys",
                                        ParamValue::Text(format!(
                                            "{letter}:{}",
                                            if ascending { "asc" } else { "desc" }
                                        )),
                                    )
                                    .with("range", ParamValue::Text(range.to_a1()))
                                    .with("headerRow", ParamValue::Logical(true)),
                            );
                            self.sync_editor();
                        }
                    }
                    Some(grid::Action::ClearColumnFilter(column)) => {
                        let Ok(key_addr) = CellAddr::new(1, column) else {
                            return;
                        };
                        let letter: String = key_addr
                            .to_string()
                            .chars()
                            .take_while(|c| c.is_ascii_alphabetic())
                            .collect();
                        if self.commit() {
                            self.execute(
                                "data.filterBy",
                                ParamValues::new()
                                    .with("column", ParamValue::Text(letter))
                                    .with("clear", ParamValue::Logical(true)),
                            );
                            self.sync_editor();
                        }
                    }
                    Some(grid::Action::FilterByValues {
                        column,
                        values,
                        blanks,
                    }) => {
                        let Ok(key_addr) = CellAddr::new(1, column) else {
                            return;
                        };
                        let letter: String = key_addr
                            .to_string()
                            .chars()
                            .take_while(|c| c.is_ascii_alphabetic())
                            .collect();
                        if self.commit() {
                            self.execute(
                                "data.filterBy",
                                ParamValues::new()
                                    .with("column", ParamValue::Text(letter))
                                    .with("values", ParamValue::Text(values.join(",")))
                                    .with("blanks", ParamValue::Logical(blanks)),
                            );
                            self.sync_editor();
                        }
                    }
                    Some(grid::Action::RunSimple(command)) => self.invoke_control(command),
                    Some(grid::Action::InsertRowAt(row)) => {
                        if self.commit() {
                            self.execute(
                                "row.insert",
                                ParamValues::new().with("at", ParamValue::Text(row.to_string())),
                            );
                            self.sync_editor();
                        }
                    }
                    Some(grid::Action::DeleteRowAt(row)) => {
                        if self.commit() {
                            self.execute(
                                "row.delete",
                                ParamValues::new().with("at", ParamValue::Text(row.to_string())),
                            );
                            self.sync_editor();
                        }
                    }
                    Some(grid::Action::InsertColumnAt(column)) => {
                        let Ok(key_addr) = CellAddr::new(1, column) else {
                            return;
                        };
                        let letter: String = key_addr
                            .to_string()
                            .chars()
                            .take_while(|c| c.is_ascii_alphabetic())
                            .collect();
                        if self.commit() {
                            self.execute(
                                "column.insert",
                                ParamValues::new().with("at", ParamValue::Text(letter)),
                            );
                            self.sync_editor();
                        }
                    }
                    Some(grid::Action::DeleteColumnAt(column)) => {
                        let Ok(key_addr) = CellAddr::new(1, column) else {
                            return;
                        };
                        let letter: String = key_addr
                            .to_string()
                            .chars()
                            .take_while(|c| c.is_ascii_alphabetic())
                            .collect();
                        if self.commit() {
                            self.execute(
                                "column.delete",
                                ParamValues::new().with("at", ParamValue::Text(letter)),
                            );
                            self.sync_editor();
                        }
                    }
                    Some(grid::Action::Edit(cell)) => {
                        self.select(cell);
                        self.editor.surface = Some(Surface::Cell);
                        self.editor.request_focus = true;
                    }
                    Some(grid::Action::Commit) => {
                        self.commit();
                    }
                    Some(grid::Action::Cancel) => self.sync_editor(),
                    Some(grid::Action::ToggleCheckbox(cell)) => {
                        self.execute(
                            "cell.toggleCheckbox",
                            ParamValues::new().with("cell", ParamValue::Cell(cell)),
                        );
                        self.sync_editor();
                    }
                    Some(grid::Action::SetCellValue { cell, text }) => {
                        self.execute(
                            "cell.set",
                            ParamValues::new()
                                .with("cell", ParamValue::Cell(cell))
                                .with("text", ParamValue::Text(text)),
                        );
                        self.sync_editor();
                    }
                    Some(grid::Action::PointFormula(range)) => {
                        self.editor.insert_or_replace_ref(&range.to_a1());
                    }
                    Some(grid::Action::RequestDraft) => self.request_draft(),
                    Some(grid::Action::ResizeColumns { range, size }) => {
                        if self.commit() {
                            let pixels = if size <= 0.5 {
                                0
                            } else {
                                size.round().clamp(1.0, 1785.0) as u32
                            };
                            self.execute(
                                "column.format",
                                ParamValues::new()
                                    .with("range", ParamValue::Text(range))
                                    .with("size", ParamValue::Text(pixels.to_string())),
                            );
                        }
                    }
                    Some(grid::Action::ResizeRows { range, size }) => {
                        if self.commit() {
                            let pixels = if size <= 0.5 {
                                0
                            } else {
                                size.round()
                                    .clamp(1.0, vietcell_model::lines::MAX_ROW_HEIGHT)
                                    as u32
                            };
                            self.execute(
                                "row.format",
                                ParamValues::new()
                                    .with("range", ParamValue::Text(range))
                                    .with("size", ParamValue::Text(pixels.to_string())),
                            );
                        }
                    }
                    Some(grid::Action::Fill { range, direction })
                        if self.commit()
                            && self.execute(
                                "edit.fill",
                                ParamValues::new()
                                    .with("direction", ParamValue::Choice(direction.to_owned()))
                                    .with("range", ParamValue::Text(range.to_string()))
                                    .with("formats", ParamValue::Logical(true)),
                            ) =>
                    {
                        let active = self
                            .active()
                            .map(|(_, cell)| cell)
                            .filter(|cell| range.contains(*cell))
                            .unwrap_or_else(|| range.first());
                        self.execute(
                            "selection.set",
                            ParamValues::new()
                                .with("cell", ParamValue::Cell(active))
                                .with("range", ParamValue::Text(range.to_string())),
                        );
                        self.sync_editor();
                    }
                    Some(grid::Action::Fill { .. }) => {}
                    None => {}
                }
            });
        let dialog_action = self
            .sheet_dialog
            .as_mut()
            .and_then(|dialog| dialog.show(ui.ctx(), &self.session, &self.catalogue));
        match dialog_action {
            Some(sheet_tabs::DialogAction::Cancel) => {
                self.sheet_dialog = None;
            }
            Some(sheet_tabs::DialogAction::Apply(params)) => {
                if let Some(command) = self.sheet_dialog.as_ref().map(|d| d.command) {
                    match params {
                        Ok(params) => {
                            let before =
                                self.session.active_document().map(|d| d.content_snapshot());
                            let complete = self.execute(command, params);
                            let partial_change =
                                self.last.as_ref().is_some_and(|result| {
                                    matches!(result.outcome, cmd::Outcome::Partial { .. })
                                }) && before.zip(self.session.active_document()).is_some_and(
                                    |(before, after)| !before.same_content(after.content()),
                                );
                            if complete || partial_change {
                                self.sheet_dialog = None;
                                self.sync_editor();
                                self.grid.reveal = true;
                            } else if let Some(result) = &self.last
                                && let Some(dialog) = &mut self.sheet_dialog
                            {
                                dialog.report(result.clone());
                            }
                        }
                        Err(error) => {
                            let result = CommandOutcome::parameter_error(error);
                            if let Some(dialog) = &mut self.sheet_dialog {
                                dialog.report(result.clone());
                            }
                            self.last = Some(result);
                        }
                    }
                }
            }
            None => {}
        }
        if self.confirm_close {
            egui::Modal::new(Id::unique("close-confirmation")).show(ui.ctx(), |ui| {
                ui.label(t!(&self.catalogue, "Discard unsaved changes?"));
                ui.horizontal(|ui| {
                    if ui.button(t!(&self.catalogue, "Discard changes")).clicked() {
                        self.execute(
                            "document.close",
                            ParamValues::new()
                                .with("decision", ParamValue::Choice("discard".to_owned())),
                        );
                        self.confirm_close = false;
                        self.sync_editor();
                    }
                    if ui.button(t!(&self.catalogue, "Cancel")).clicked() {
                        self.confirm_close = false;
                    }
                });
            });
        }
        if self.conversion.is_some() {
            egui::Modal::new(Id::unique("file-conversion")).show(ui.ctx(),|ui|{
                ui.set_max_width(480.0);
                let Some(confirmation)=self.conversion.as_ref() else { return; };
                if confirmation.allow_conversion { ui.label(t!(&self.catalogue,"Saving edits will keep cell values and basic formatting only. Confirm conversion or save the original unchanged.")); }
                if let Some(path)=&confirmation.case_collision { ui.label(t!(&self.catalogue,"An existing file differs only in letter case: {path}. Confirm replacement before saving.",path=path.display()).text); }
                let button = if confirmation.allow_conversion { t!(&self.catalogue,"Save converted workbook") } else { t!(&self.catalogue,"Replace existing file") }.to_owned();
                ui.horizontal(|ui|{
                    if ui.button(button).clicked()
                        && let Some(conversion)=self.conversion.take(){
                            self.execute(conversion.command,ParamValues::new().with("path",ParamValue::Text(conversion.path.display().to_string())).with("allowConversion",ParamValue::Logical(conversion.allow_conversion)).with("allowCaseOverwrite",ParamValue::Logical(conversion.case_collision.is_some())));
                            self.sync_editor();
                    }
                    if ui.button(t!(&self.catalogue,"Cancel")).clicked()||ui.input(|i|i.key_pressed(Key::Escape)){self.conversion=None;}
                });
            });
        }
        if let Some(description) = self.assist_pending_description.clone() {
            // The disclosure names the configured provider; the assistant's own settings are
            // not yet surfaced in `Shell` (task 2.11's follow-up), so the documented default
            // provider is named here rather than a provider this slice has no way to read.
            let label = vietcell_assist::config::Provider::OpenAiCompatible.label();
            match crate::assist::draft::show_disclosure(ui.ctx(), label, &self.catalogue) {
                Some(crate::assist::draft::ConsentAction::Confirm) => {
                    self.assist_consent
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .confirm(vietcell_assist::consent::DataCategory::Structure);
                    self.assist_pending_description = None;
                    self.run_draft_request(&description);
                }
                Some(crate::assist::draft::ConsentAction::Decline) => {
                    self.assist_consent
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .decline(vietcell_assist::consent::DataCategory::Structure);
                    self.assist_pending_description = None;
                    self.last = Some(
                        cmd::Outcome::Failed {
                            reason: t!(&self.catalogue, "Cancelled").to_owned(),
                        }
                        .into(),
                    );
                }
                None => {}
            }
        }
        if let Some(popup) = self.assist_draft.clone() {
            match crate::assist::draft::show_draft(ui.ctx(), &popup, &self.catalogue) {
                Some(crate::assist::draft::DraftAction::Accept) => {
                    self.assist_draft = None;
                    self.execute(
                        "cell.set",
                        ParamValues::new()
                            .with("cell", ParamValue::Cell(popup.cell))
                            .with("text", ParamValue::Text(popup.formula)),
                    );
                    self.sync_editor();
                }
                Some(crate::assist::draft::DraftAction::Reject) => {
                    self.assist_draft = None;
                }
                None => {}
            }
        }
        self.show_file_dialogs(ui);
        if let Some(text) = self.clipboard_output.take() {
            ui.ctx().copy_text(text);
        }
        if std::mem::take(&mut self.request_paste) {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::RequestPaste);
        }
    }
}
impl Shell {
    fn show_file_dialogs(&mut self, ui: &egui::Ui) {
        let recovering = !self.recovery.records.is_empty();
        let vietnamese = self.session.locale().is_none_or(|l| l.tag() == "vi-VN");
        match crate::recovery::show(
            ui.ctx(),
            &self.catalogue,
            &self.recovery.records,
            vietnamese,
        ) {
            Some(crate::recovery::Action::Restore(id)) => {
                if self.execute(
                    "file.recoveryRestore",
                    ParamValues::new().with("id", ParamValue::Text(id.clone())),
                ) {
                    self.recovery.records.retain(|r| r.id != id);
                    self.sync_editor();
                    self.grid.reveal = true;
                }
            }
            Some(crate::recovery::Action::Later(ids)) => {
                for id in ids {
                    if self.execute(
                        "file.recoveryDefer",
                        ParamValues::new().with("id", ParamValue::Text(id.clone())),
                    ) {
                        self.recovery.records.retain(|r| r.id != id);
                    }
                }
            }
            None => {}
        }
        if recovering {
            return;
        }
        if let Some(mut locale) = self.settings_locale {
            let modal = egui::Modal::new(Id::unique("spreadsheet-settings")).show(ui.ctx(), |ui| {
                ui.heading(t!(&self.catalogue, "Spreadsheet settings"));
                ui.label(t!(
                    &self.catalogue,
                    "Number and date display for this session"
                ));
                ui.radio_value(
                    &mut locale,
                    "vi-VN",
                    t!(&self.catalogue, "Vietnamese (Vietnam)"),
                );
                ui.radio_value(
                    &mut locale,
                    "en-US",
                    t!(&self.catalogue, "English (United States)"),
                );
                self.settings_locale = Some(locale);
                ui.horizontal(|ui| {
                    if ui.button(t!(&self.catalogue, "Apply")).clicked()
                        && self.execute(
                            "data.setLocale",
                            ParamValues::new().with("locale", ParamValue::Text(locale.to_owned())),
                        )
                    {
                        self.settings_locale = None;
                    }
                    if ui.button(t!(&self.catalogue, "Cancel")).clicked() {
                        self.settings_locale = None;
                    }
                });
            });
            if modal.should_close() {
                self.settings_locale = None;
            }
        }
        if let Some(mut panel) = self.assist_connect.take() {
            let mut close = false;
            let modal = egui::Modal::new(Id::unique("assist-connect")).show(ui.ctx(), |ui| {
                ui.set_width(360.0);
                if let Some((provider, api_key)) = panel.show(ui, &self.catalogue) {
                    let ok = self.execute(
                        "assist.connect",
                        ParamValues::new()
                            .with("provider", ParamValue::Choice(provider.to_owned()))
                            .with("apiKey", ParamValue::Text(api_key)),
                    );
                    let result = if ok {
                        Ok(())
                    } else {
                        Err(self
                            .last
                            .as_ref()
                            .map(|o| o.format(&self.catalogue).text)
                            .unwrap_or_default())
                    };
                    panel.set_result(result);
                }
                if ui.button(t!(&self.catalogue, "Close")).clicked() {
                    close = true;
                }
            });
            if !close && !modal.should_close() {
                self.assist_connect = Some(panel);
            }
        }
        if let Some(path) = self.read_only_open.clone() {
            let mut open_copy = false;
            let mut cancel = false;
            let modal = egui::Modal::new(Id::unique("read-only-open")).show(ui.ctx(), |ui| {
                ui.set_width(420.0);
                ui.label(t!(
                    &self.catalogue,
                    "The file is locked or read-only. Open a read-only copy or choose another file."
                ));
                ui.label(
                    path.file_name()
                        .map_or_else(String::new, |s| s.to_string_lossy().into_owned()),
                );
                ui.horizontal(|ui| {
                    open_copy = ui
                        .button(t!(&self.catalogue, "Open a read-only copy"))
                        .clicked();
                    cancel = ui.button(t!(&self.catalogue, "Cancel")).clicked();
                });
            });
            if cancel || modal.should_close() || (open_copy && self.prepare_open(path, true)) {
                self.read_only_open = None;
            }
        }
        if let Some(import) = self.text_import.as_mut() {
            match import.show(ui.ctx(), &self.catalogue) {
                Some(crate::files::ImportAction::Apply(params)) => {
                    if self.execute("file.open", params) {
                        self.text_import = None;
                        self.sync_editor();
                        self.grid.reveal = true;
                    }
                }
                Some(crate::files::ImportAction::Cancel) => self.text_import = None,
                None => {}
            }
        }
        if let Some(export) = self.text_export.as_mut() {
            match export.show(ui.ctx(), &self.catalogue) {
                Some(crate::files::TextExportAction::Cancel) => self.text_export = None,
                Some(crate::files::TextExportAction::Apply(params)) => {
                    if self.execute("file.exportCsv", params) {
                        self.text_export = None;
                    } else if let Some(export) = self.text_export.as_mut() {
                        export.error = self.last.as_ref().map(|r| r.format(&self.catalogue).text);
                    }
                }
                None => {}
            }
        }
        if let Some(preview) = self.print_preview.as_mut() {
            match preview.show(ui.ctx(), &self.catalogue) {
                Some(crate::print::Action::Close) => self.print_preview = None,
                Some(crate::print::Action::Export(timestamp)) => {
                    self.print_preview = None;
                    self.invoke_file_at("file.exportPdf", &timestamp);
                }
                None => {}
            }
        }
        if let Some(export) = self.pdf_export.as_mut()
            && let Some(locale) = self.session.locale()
        {
            match export.show(ui.ctx(), &self.catalogue, &locale.locale) {
                Some(crate::files::PdfAction::Cancel) => self.pdf_export = None,
                Some(crate::files::PdfAction::Apply(params)) => {
                    if self.execute("file.exportPdf", params) {
                        self.pdf_export = None;
                    }
                }
                None => {}
            }
        }
        if self.template.is_some() {
            egui::Modal::new(Id::unique("template-gallery")).show(ui.ctx(), |ui| {
                ui.heading(t!(&self.catalogue, "New from template"));
                let mut kind = self.template.unwrap_or("gradebook");
                ui.radio_value(&mut kind, "gradebook", t!(&self.catalogue, "Gradebook"));
                ui.radio_value(&mut kind, "classList", t!(&self.catalogue, "Class list"));
                self.template = Some(kind);
                ui.horizontal(|ui| {
                    if ui
                        .button(t!(&self.catalogue, "Create from template"))
                        .clicked()
                        && self.execute(
                            "file.fromTemplate",
                            ParamValues::new()
                                .with("template", ParamValue::Choice(kind.to_owned())),
                        )
                    {
                        self.template = None;
                        self.sync_editor();
                    }
                    if ui.button(t!(&self.catalogue, "Cancel")).clicked()
                        || ui.input(|i| i.key_pressed(Key::Escape))
                    {
                        self.template = None;
                    }
                });
            });
        }
    }
}
impl eframe::App for Shell {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.recovery_logic(ctx);
    }
    fn on_exit(&mut self) {
        self.record_recovery(true);
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

fn active(session: &Session) -> Option<(&Sheet, CellAddr)> {
    let doc = session.active_document()?;
    let book = doc.content().as_any().downcast_ref::<Workbook>()?;
    Some((
        book.sheet_named(&doc.selection().sheet)?,
        doc.selection().active_cell,
    ))
}
fn grid_view(session: &Session) -> Option<grid::View<'_>> {
    let doc = session.active_document()?;
    let book = doc.content().as_any().downcast_ref::<Workbook>()?;
    let sheet = book.sheet_named(&doc.selection().sheet)?;
    Some(grid::View {
        snapshot: doc.content_snapshot(),
        sheet,
        selection: doc.selection(),
        styles: &book.styles,
        theme: &book.theme,
        date_system: doc.date_system(),
        locale: session.locale().map(|selection| &selection.locale),
        charts: vietcell_engine::cmd::charts::charts_for_sheet(book, sheet.name()),
        sparklines: vietcell_engine::cmd::charts::sparklines_for_sheet(book, sheet.name()),
        objects: vietcell_engine::cmd::visual_objects::objects_for_sheet(book, sheet.name()),
    })
}
fn state(session: &Session) -> State {
    session
        .active_document()
        .map_or(State::default(), |d| State {
            has_document: true,
            modified: d.is_modified(),
            can_undo: d.history().can_undo(),
            can_redo: d.history().can_redo(),
            selected_cells: d.selection().selected_cells(),
        })
}

#[cfg(test)]
mod assistant_wiring_tests {
    use super::*;
    use crate::Shell;
    use vietcell_engine::{Session, cmd};

    /// `apps/vietcell`'s real entry point must produce a shell whose assistant actually works
    /// end to end once connected -- not just a shell that compiles. Before
    /// `Shell::from_session_with_assistant` existed, the app called plain `Shell::from_session`,
    /// which deliberately never wires a hook (so tests can install a fixture instead), so the
    /// real app's assistant was permanently unconfigured regardless of what the user connected.
    #[test]
    fn from_session_with_assistant_makes_connect_available() {
        let mut session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
        session.execute("file.new", ParamValues::new());
        let shell = Shell::from_session_with_assistant(
            session,
            vietcell_i18n::Catalogue::vietnamese().unwrap(),
        );
        assert!(
            shell.session().has_assist_connect_hook(),
            "the real connect hook must be wired in, or `assist.connect` can never succeed"
        );
        assert!(
            shell.session().has_assist_hook(),
            "the real formula-draft hook must be wired in"
        );
    }

    /// The opposite case stays true: a plain `from_session` -- what every other test in this
    /// file uses -- still wires nothing, so a test's fixture hook is never silently overridden.
    #[test]
    fn plain_from_session_wires_no_assistant_hook() {
        let mut session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
        session.execute("file.new", ParamValues::new());
        let shell = Shell::from_session(session, vietcell_i18n::Catalogue::vietnamese().unwrap());
        assert!(!shell.session().has_assist_connect_hook());
        assert!(!shell.session().has_assist_hook());
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::*;
    use crate::Shell;
    use std::{
        fs,
        path::PathBuf,
        sync::{
            Arc,
            atomic::{AtomicU64, Ordering},
        },
        time::{Duration, Instant, SystemTime, UNIX_EPOCH},
    };
    use vietcell_engine::{
        Session,
        cmd::{self, ParamValue, ParamValues},
        io::autosave::{Clock, INTERVAL_SECONDS, Store},
    };

    struct Directory(PathBuf);
    impl Drop for Directory {
        fn drop(&mut self) {
            let path = fs::canonicalize(&self.0).unwrap();
            assert_eq!(
                path.parent(),
                Some(fs::canonicalize(std::env::temp_dir()).unwrap().as_path())
            );
            assert!(
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("vietcell-recovery-logic-")
            );
            fs::remove_dir_all(path).unwrap();
        }
    }
    #[derive(Debug)]
    struct Time(AtomicU64);
    impl Clock for Time {
        fn now(&self) -> u64 {
            self.0.load(Ordering::Relaxed)
        }
    }
    fn fixture() -> (Directory, Arc<Time>, Shell) {
        let root = Directory(std::env::temp_dir().join(format!(
            "vietcell-recovery-logic-{}-{}", std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        )));
        let time = Arc::new(Time(AtomicU64::new(1000)));
        let store = Store::with_clock(root.0.clone(), time.clone()).unwrap();
        let mut session = Session::new(cmd::workbook::registry().unwrap())
            .unwrap()
            .with_recovery_store(store);
        assert!(
            session
                .execute("file.new", ParamValues::new())
                .outcome
                .is_complete()
        );
        edit(&mut session, "committed");
        (
            root,
            time,
            Shell::from_session(session, Catalogue::vietnamese().unwrap()),
        )
    }
    fn edit(session: &mut Session, text: &str) {
        assert!(
            session
                .execute(
                    "cell.set",
                    ParamValues::new()
                        .with(
                            "cell",
                            ParamValue::Cell(vietcell_core::addr::CellAddr::new(1, 1).unwrap())
                        )
                        .with("text", ParamValue::Text(text.to_owned()))
                )
                .outcome
                .is_complete()
        );
    }
    fn tick(shell: &mut Shell, focused: bool) {
        let mut input = egui::RawInput::default();
        input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .focused = Some(focused);
        let mut output = egui::Context::default().run_ui(input, |ui| {
            shell.recovery_logic(ui.ctx());
        });
        output.textures_delta.clear();
    }
    fn recorded(shell: &Shell) -> Option<u64> {
        shell
            .session()
            .active_document()
            .unwrap()
            .recovery_checkpoint()
            .map(|c| c.info.recorded_at)
    }

    #[test]
    fn recovery_logic_records_on_interval_without_painting_and_on_focus_loss() {
        let (_root, time, mut shell) = fixture();
        tick(&mut shell, true);
        assert_eq!(recorded(&shell), None);
        shell.recovery.last_tick = Instant::now() - Duration::from_secs(INTERVAL_SECONDS);
        tick(&mut shell, true);
        assert_eq!(recorded(&shell), Some(1000));
        edit(&mut shell.session, "newer");
        time.0.store(1001, Ordering::Relaxed);
        tick(&mut shell, true);
        assert_eq!(recorded(&shell), Some(1000));
        tick(&mut shell, false);
        assert_eq!(recorded(&shell), Some(1001));
    }

    #[test]
    fn recovery_exit_records_committed_state_and_preserves_editor_draft() {
        let (_root, _time, mut shell) = fixture();
        shell.editor.draft = "incomplete formula".to_owned();
        shell.editor.dirty = true;
        eframe::App::on_exit(&mut shell);
        assert_eq!(recorded(&shell), Some(1000));
        assert_eq!(shell.editor.draft, "incomplete formula");
        assert!(shell.editor.dirty);
        assert!(shell.session().active_document().unwrap().is_modified());
    }
}
