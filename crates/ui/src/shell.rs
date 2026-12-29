pub mod aggregates;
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
use vietcell_core::addr::{CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr};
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
    /// Which selection aggregates the status bar shows.
    aggregates: aggregates::Choice,
    /// The open Paste Special dialog, if any.
    paste_special: Option<crate::paste_special::Dialog>,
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
    /// The active cell when macro recording started; playback moves recorded cells by how far
    /// the active cell is from it then (relative references).
    macro_origin: Option<CellAddr>,
    /// The Command Script window's text while it is open.
    script_text: Option<String>,
    /// Whether the Version history window is open.
    versions_open: bool,
    /// Whether the conditional formatting Manage Rules window is open.
    rules_open: bool,
    /// The Spelling dialog while it walks through a sheet's misspelt words.
    spelling: Option<Spelling>,
    /// The Sort dialog while it is open.
    sort_dialog: Option<sheet_tabs::SortDialog>,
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
    /// Whether the assistant is connected, so the formula bar's AI button opens the description
    /// prompt rather than the connect panel. A cached answer, refreshed on a successful connect,
    /// so nothing reads the configuration file once per frame.
    assist_ready: bool,
    /// The provider the disclosure names. Read with `assist_ready`, for the same reason.
    assist_provider: vietcell_assist::ProviderKind,
    /// The formula bar is taking a plain-language description instead of a cell's content.
    assist_mode: bool,
    /// The description being typed in that mode. Kept apart from the editor's draft, so
    /// switching into the mode and back never touches what the active cell was showing.
    assist_prompt: String,
    /// Give the description field focus on the next frame.
    assist_focus_prompt: bool,
    /// A draft request waiting one frame, so the "working" state is drawn before the request
    /// (which waits on the network) holds the interface.
    assist_queued: Option<AssistQueued>,
    /// Why the last draft request failed, shown beside the description field.
    assist_error: Option<String>,
    /// Ask for a suggestion by itself when typing in the description field pauses.
    assist_auto: bool,
    /// When the description last changed (egui time), for the pause before an automatic ask.
    assist_typed_at: Option<f64>,
    /// The description the last automatic request was for, so the same text is not asked twice.
    assist_last_sent: String,
    /// A suggestion being fetched on a background thread, so typing never freezes.
    assist_job: Option<AssistJob>,
    /// The latest automatic suggestion, shown under the formula bar.
    assist_suggestion: Option<AssistSuggestion>,
    /// The text being edited for a drawing object (its id and the draft), from its menu.
    object_text: Option<(String, String)>,
    /// A smart chip being described before it is inserted.
    chip_draft: Option<ChipDraft>,
}

/// A text field with a visible box: the theme draws text fields frameless on the dialog's
/// own colour, which leaves them invisible in a modal.
fn text_box(
    ui: &mut egui::Ui,
    add: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    egui::Frame::new()
        .fill(theme::CARD)
        .stroke(egui::Stroke::new(1.2, theme::BORDER))
        .corner_radius(5.0)
        .inner_margin(egui::Margin::symmetric(8, 5))
        .show(ui, add)
        .inner
}

/// The smart-chip dialog: what kind of chip, what it shows and where it points.
struct ChipDraft {
    kind: &'static str,
    label: String,
    target: String,
    focus: bool,
}

/// Each chip kind with its name as a catalogue key.
const CHIP_KINDS: [(&str, &str); 6] = [
    ("person", t!("Person")),
    ("file", t!("File")),
    ("date", t!("Date")),
    ("place", t!("Place")),
    ("stock", t!("Stock")),
    ("currency", t!("Currency")),
];

/// An automatic draft request running on a background thread.
struct AssistJob {
    description: String,
    cell: CellAddr,
    names: Vec<String>,
    vietnamese: bool,
    rx: std::sync::mpsc::Receiver<Result<String, String>>,
}

/// What an automatic request came back with, for the description it was asked for.
struct AssistSuggestion {
    description: String,
    cell: CellAddr,
    result: Result<String, String>,
}

/// A draft request queued for the next frame; see `Shell::assist_queued`.
struct AssistQueued {
    description: String,
    /// Set once the working state has been drawn, so the request runs on the frame after.
    shown: bool,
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
        shell.aggregates = aggregates::Choice::persisted();
        shell.refresh_assist_ready();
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
        shell.aggregates = aggregates::Choice::persisted();
        shell.refresh_assist_ready();
        shell
    }
    /// Read whether the real assistant is connected, from the configuration on disk.
    fn refresh_assist_ready(&mut self) {
        self.assist_auto = crate::assist::auto_suggest();
        let configured = crate::assist::configured();
        self.assist_ready = configured.is_some();
        if let Some(provider) = configured {
            self.assist_provider = provider;
        }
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
            aggregates: aggregates::Choice::default(),
            paste_special: None,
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
            macro_origin: None,
            script_text: None,
            versions_open: false,
            rules_open: false,
            spelling: None,
            sort_dialog: None,
            assist_consent: std::sync::Arc::default(),
            assist_pending_description: None,
            assist_draft: None,
            assist_connect: None,
            // A session built with a drafting hook (a test fixture) can draft straight away; the
            // real app overrides this from its configuration in `from_session_with_assistant`.
            assist_ready: false,
            assist_provider: vietcell_assist::ProviderKind::default(),
            assist_mode: false,
            assist_prompt: String::new(),
            assist_focus_prompt: false,
            assist_queued: None,
            assist_error: None,
            assist_auto: false,
            assist_typed_at: None,
            assist_last_sent: String::new(),
            assist_job: None,
            assist_suggestion: None,
            object_text: None,
            chip_draft: None,
        };
        shell.assist_ready = shell.session.has_assist_hook();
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
        // A date shows as a date, as Excel's formula bar shows it, not as its serial number.
        if let Some(view) = grid_view(&self.session)
            && let Some((_, cell)) = self.active()
            && let vietcell_model::cells::CellContent::Value(Value::Number(n)) =
                &view.sheet.cells.get(cell).content
            && let Some(locale) = view.locale
        {
            let code = view
                .styles
                .get(view.sheet.cells.get(cell).style)
                .num_fmt
                .as_str()
                .to_owned();
            if let Some(pattern) = editor::date_entry_pattern(&code, *n) {
                let borrowed = vietcell_model::display::Borrowed::new(locale);
                self.editor.draft = vietcell_model::display::value(
                    &Value::Number(*n),
                    pattern,
                    view.date_system,
                    &borrowed.conventions(),
                );
            }
        }
        self.editor.dirty = false;
        self.editor.surface = None;
        self.editor.request_focus = false;
        self.editor.reset_pointing();
    }
    /// The selection's single area, if it spans every row of some columns or every column of
    /// some rows -- the only shapes Ctrl+Plus/Ctrl+Minus can unambiguously insert or delete
    /// whole rows or columns for, without the dialog Excel shows for any other selection shape.
    fn whole_row_or_column_selection(&self) -> Option<RangeAddr> {
        let doc = self.session.active_document()?;
        let selection = doc.selection();
        let area = match selection.areas.as_slice() {
            [area] => *area,
            _ => return None,
        };
        let is_full_row = area.left_column() == 1 && area.right_column() == MAX_COLUMN;
        let is_full_col = area.top_row() == 1 && area.bottom_row() == MAX_ROW;
        (is_full_row || is_full_col).then_some(area)
    }
    /// The block of data around the active cell, as Ctrl+A and Ctrl+T take it.
    fn current_region(&self) -> Option<(CellAddr, CellAddr)> {
        let (sheet, cell) = self.active()?;
        grid::selection::current_region(cell, sheet.cells.used_range(), &|addr| {
            !matches!(sheet.cells.get(addr).cached_value(), Value::Blank)
        })
    }
    /// Select `from:to`, keeping the active cell.
    fn select_area(&mut self, from: CellAddr, to: CellAddr) {
        self.grid.anchor = None;
        let Some((_, active)) = self.active() else {
            return;
        };
        if self.commit()
            && self.execute(
                "selection.set",
                ParamValues::new()
                    .with("cell", ParamValue::Cell(active))
                    .with("range", ParamValue::Text(format!("{from}:{to}"))),
            )
        {
            self.sync_editor();
        }
    }
    /// Ctrl+A: the data around the active cell; the whole sheet when that is already selected
    /// or there is no data around it.
    fn select_region_or_sheet(&mut self) {
        let (Ok(first), Ok(last)) = (CellAddr::new(1, 1), CellAddr::new(MAX_ROW, MAX_COLUMN))
        else {
            return;
        };
        let selected =
            self.session
                .active_document()
                .and_then(|d| match d.selection().areas.as_slice() {
                    [area] => Some((area.first(), area.second())),
                    _ => None,
                });
        match self.current_region() {
            Some(region) if selected != Some(region) => self.select_area(region.0, region.1),
            _ => self.select_area(first, last),
        }
    }
    /// Ctrl+Space selects the whole columns of the selection, Shift+Space the whole rows.
    fn select_whole_lines(&mut self, rows: bool) {
        let Some(doc) = self.session.active_document() else {
            return;
        };
        let selection = doc.selection();
        let (top, bottom, left, right) = match selection.areas.first() {
            Some(area) => (
                area.top_row(),
                area.bottom_row(),
                area.left_column(),
                area.right_column(),
            ),
            None => {
                let c = selection.active_cell;
                (c.row(), c.row(), c.column(), c.column())
            }
        };
        let (from, to) = if rows {
            (CellAddr::new(top, 1), CellAddr::new(bottom, MAX_COLUMN))
        } else {
            (CellAddr::new(1, left), CellAddr::new(MAX_ROW, right))
        };
        if let (Ok(from), Ok(to)) = (from, to) {
            self.select_area(from, to);
        }
    }
    /// Ctrl+PageDown and Ctrl+PageUp: the next or previous sheet a person can see, staying put
    /// at either end.
    fn activate_neighbour_sheet(&mut self, forward: bool) {
        let Some(doc) = self.session.active_document() else {
            return;
        };
        let current = doc.selection().sheet.clone();
        let Some(book) = doc.content().as_any().downcast_ref::<Workbook>() else {
            return;
        };
        let visible: Vec<String> = book
            .sheets()
            .iter()
            .filter(|s| {
                matches!(
                    s.visibility(),
                    vietcell_model::sheet::visibility::Visibility::Visible
                )
            })
            .map(|s| s.name().to_owned())
            .collect();
        let Some(at) = visible.iter().position(|name| *name == current) else {
            return;
        };
        let next = if forward {
            visible.get(at + 1)
        } else {
            at.checked_sub(1).and_then(|i| visible.get(i))
        };
        if let Some(next) = next.cloned()
            && self.commit()
            && self.execute(
                "sheet.activate",
                ParamValues::new().with("sheet", ParamValue::Text(next)),
            )
        {
            self.sync_editor();
            self.grid.reveal = true;
        }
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
        // Show Formulas switches the grid between results and formulas for this sheet; the
        // command's own list of every formula is for scripts and would fill the status bar.
        if success
            && matches!(
                id,
                "formulas.tracePrecedents" | "formulas.traceDependents" | "formulas.removeArrows"
            )
        {
            self.update_trace_arrows(id);
        }
        if id == "formulas.showFormulas" && success {
            // The engine reports the switch in Vietnamese: "Đã tắt …" when it turned off.
            let on = outcome
                .format(&self.catalogue)
                .text
                .split_whitespace()
                .nth(1)
                != Some("tắt");
            if let (Some(doc), Some(sheet)) = (
                self.session.active_id(),
                self.session
                    .active_document()
                    .map(|d| d.selection().sheet.clone()),
            ) && let Ok(mut shown) = FORMULAS_SHOWN.lock()
            {
                if on {
                    shown.insert((doc.0, sheet));
                } else {
                    shown.remove(&(doc.0, sheet));
                }
            }
            self.last = Some(
                vietcell_engine::cmd::Outcome::done_with_text(
                    if on {
                        t!(
                            &self.catalogue,
                            "Showing formulas instead of results (Ctrl+` to turn off)"
                        )
                    } else {
                        t!(&self.catalogue, "Show formulas turned off")
                    },
                    Vec::new(),
                )
                .into(),
            );
            self.bound_message = false;
            return success;
        }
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
            let note = t!(
                &self.catalogue,
                r#"Macro recording stopped: {n} actions. Click "Play back" to run it again."#,
                n = n,
            )
            .text;
            self.macro_note(note);
        } else {
            self.macro_steps.clear();
            self.macro_origin = self.active().map(|(_, cell)| cell);
            self.macro_recording = true;
            let note = t!(
                &self.catalogue,
                "Recording a macro: every recordable action is kept. Click again to stop."
            )
            .to_owned();
            self.macro_note(note);
        }
    }
    /// Run a command script, one command per line, as one undo step; stops at the first line
    /// that fails and says which.
    fn run_script(&mut self, text: &str) {
        let _ = self
            .session
            .execute("history.groupBegin", ParamValues::new());
        let mut done = 0;
        let mut failure = None;
        for (number, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            match crate::script::parse(&self.session, &self.catalogue, line) {
                Ok((id, params)) => {
                    if self.execute(&id, params) {
                        done += 1;
                    } else {
                        let reason = self
                            .last
                            .as_ref()
                            .map(|o| o.format(&self.catalogue).text)
                            .unwrap_or_default();
                        failure = Some(
                            t!(
                                &self.catalogue,
                                "line {number}: {reason}",
                                number = number + 1,
                                reason = reason,
                            )
                            .text,
                        );
                        break;
                    }
                }
                Err(reason) => {
                    failure = Some(
                        t!(
                            &self.catalogue,
                            "line {number}: {reason}",
                            number = number + 1,
                            reason = reason,
                        )
                        .text,
                    );
                    break;
                }
            }
        }
        let _ = self.session.execute("history.groupEnd", ParamValues::new());
        self.sync_editor();
        let note = match failure {
            Some(why) => {
                t!(
                    &self.catalogue,
                    "Script stopped after {done} commands – {why}",
                    done = done,
                    why = why,
                )
                .text
            }
            None => t!(&self.catalogue, "Script ran: {done} commands", done = done).text,
        };
        self.macro_note(note);
    }
    /// Keep the grid's auditing arrows in step with the trace commands.
    fn update_trace_arrows(&mut self, id: &str) {
        let Some(doc) = self.session.active_id() else {
            return;
        };
        let Some((sheet, active)) = self.active() else {
            return;
        };
        let name = sheet.name().to_owned();
        let formula = |cell: &vietcell_model::cells::Cell| match &cell.content {
            vietcell_model::cells::CellContent::Formula { source, .. } => Some(source.clone()),
            _ => None,
        };
        let mut found = Vec::new();
        match id {
            "formulas.tracePrecedents" => {
                if let Some(source) = formula(sheet.cells.get(active)) {
                    for range in grid::formula_refs(&source) {
                        found.push((range, active));
                    }
                }
            }
            "formulas.traceDependents" => {
                for (addr, cell) in sheet.cells.iter() {
                    if let Some(source) = formula(cell)
                        && grid::formula_refs(&source)
                            .iter()
                            .any(|r| r.contains(active))
                    {
                        found.push((RangeAddr::new(active, active), addr));
                    }
                }
            }
            _ => {}
        }
        if let Ok(mut all) = TRACE_ARROWS.lock() {
            if id == "formulas.removeArrows" {
                all.retain(|(d, s, _, _)| !(*d == doc.0 && *s == name));
            }
            for (from, to) in found {
                let entry = (doc.0, name.clone(), from, to);
                if !all.contains(&entry) && all.len() < 2_000 {
                    all.push(entry);
                }
            }
        }
    }
    fn macro_play(&mut self) {
        if self.macro_recording {
            let note = t!(
                &self.catalogue,
                "Stop recording the macro before playing it back."
            )
            .to_owned();
            self.macro_note(note);
            return;
        }
        if self.macro_steps.is_empty() {
            let note = t!(&self.catalogue, "No macro has been recorded yet.").to_owned();
            self.macro_note(note);
            return;
        }
        // Relative references: replay where the active cell is now, not where recording began.
        let (rows, columns) = match (self.macro_origin, self.active().map(|(_, cell)| cell)) {
            (Some(origin), Some(now)) => (
                i64::from(now.row()) - i64::from(origin.row()),
                i64::from(now.column()) - i64::from(origin.column()),
            ),
            _ => (0, 0),
        };
        let steps: Vec<(String, ParamValues)> = self
            .macro_steps
            .iter()
            .map(|(id, params)| (id.clone(), crate::script::moved(params, rows, columns)))
            .collect();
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
        let note = t!(
            &self.catalogue,
            "Macro played back: {done}/{total} actions.",
            done = done,
            total = total,
        )
        .text;
        self.macro_note(note);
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
    /// rest of the text.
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
        self.request_draft_for(description);
    }
    /// Ask the assistant for a formula from a plain-language description -- typed after `=`
    /// and sent with Tab, or typed in the formula bar's description mode and sent with Enter.
    /// Shows the first-request disclosure instead of asking, if the `Structure` category has not
    /// yet been confirmed this session; the request is then made only once the user confirms
    /// (see the `assist-consent-disclosure` modal in `show`).
    fn request_draft_for(&mut self, description: String) {
        if description.trim().is_empty() {
            return;
        }
        self.assist_error = None;
        let needs_disclosure = self
            .assist_consent
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .needs_disclosure(vietcell_assist::consent::DataCategory::Structure);
        if needs_disclosure {
            self.assist_pending_description = Some(description);
        } else {
            self.queue_draft(description);
        }
    }
    /// Run the request on the frame after this one, once "working" has been drawn.
    fn queue_draft(&mut self, description: String) {
        // An explicit ask covers this text; the pause timer must not ask again.
        self.assist_last_sent = description.clone();
        self.assist_typed_at = None;
        self.assist_queued = Some(AssistQueued {
            description,
            shown: false,
        });
    }
    fn run_draft_request(&mut self, description: &str) {
        let Some((_, cell)) = self.active() else {
            return;
        };
        let overwrites = !self.editor.draft.trim().is_empty();
        let succeeded = self.execute(
            "assist.formula.draft",
            ParamValues::new().with("description", ParamValue::Text(description.to_owned())),
        );
        match self.last.as_ref().map(|outcome| outcome.outcome.clone()) {
            Some(cmd::Outcome::DoneWithText { text, .. }) if succeeded => {
                self.assist_draft = Some(crate::assist::draft::DraftPopup {
                    cell,
                    description: description.to_owned(),
                    formula: text,
                    overwrites,
                });
            }
            _ => {
                self.assist_error = Some(
                    self.last
                        .as_ref()
                        .map(|outcome| self.assist_reason(outcome.format(&self.catalogue).text))
                        .filter(|text| !text.trim().is_empty())
                        .unwrap_or_else(|| {
                            t!(&self.catalogue, "The assistant returned no formula").to_owned()
                        }),
                );
            }
        }
    }
    /// An assistant failure in the interface language. The engine joins a reason onto its
    /// headline ("No usable formula was drafted (reason: NAME)"), which the catalogue cannot
    /// look up whole, so the known pieces are translated one by one.
    fn assist_reason(&self, text: String) -> String {
        const PIECES: [&str; 9] = [
            t!("No usable formula was drafted"),
            t!("The drafted formula calls a function VietCell does not have"),
            t!("The drafted formula refers outside the grid"),
            t!("The drafted formula uses a name this workbook does not define"),
            t!("The answer was more than one formula"),
            t!("Invalid formula at position"),
            t!("The AI assistant is not configured"),
            t!("the AI provider reported:"),
            t!("the AI assistant is not configured"),
        ];
        PIECES.iter().fold(text, |acc, piece| {
            acc.replace(piece, self.catalogue.translate(piece))
        })
    }
    /// Ask for a suggestion on a background thread, so the interface stays responsive while
    /// the provider answers. Used when typing pauses; the result shows under the formula bar.
    fn start_auto_draft(&mut self, description: String) {
        let Some((_, cell)) = self.active() else {
            return;
        };
        let Some(prepared) = cmd::assist_formula::prepare_draft(&self.session, &description) else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let hook = std::sync::Arc::clone(&prepared.hook);
        let request = prepared.request.clone();
        std::thread::spawn(move || {
            let _ = tx.send(hook.draft(&request).map_err(|e| e.to_string()));
        });
        self.assist_last_sent = description.clone();
        self.assist_job = Some(AssistJob {
            description,
            cell,
            names: prepared.names,
            vietnamese: prepared.request.vietnamese,
            rx,
        });
    }
    /// Collect a finished background suggestion, checked exactly as an explicit draft is.
    fn poll_auto_draft(&mut self, ctx: &egui::Context) {
        let Some(job) = self.assist_job.take() else {
            return;
        };
        match job.rx.try_recv() {
            Ok(answer) => {
                let result = answer
                    .and_then(|raw| {
                        cmd::assist_formula::finish_draft(&raw, &job.names, job.vietnamese)
                    })
                    .map_err(|reason| self.assist_reason(reason));
                self.assist_suggestion = Some(AssistSuggestion {
                    description: job.description,
                    cell: job.cell,
                    result,
                });
                ctx.request_repaint();
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.assist_job = Some(job);
                ctx.request_repaint_after(std::time::Duration::from_millis(80));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
        }
    }
    /// Enter the suggested formula in the cell it was asked for: the ordinary cell-entry
    /// command, so it is reported and undone like any typed formula.
    fn accept_suggestion(&mut self) {
        let Some(suggestion) = self.assist_suggestion.take() else {
            return;
        };
        let Ok(formula) = suggestion.result else {
            return;
        };
        if self.execute(
            "cell.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell(suggestion.cell))
                .with("text", ParamValue::Text(formula)),
        ) {
            self.assist_prompt.clear();
            self.assist_last_sent.clear();
            self.set_assist_mode(false);
        }
        self.sync_editor();
    }
    /// The line under the formula bar while describing: "suggesting…", the suggested formula
    /// with Insert (Tab) and Edit, or why nothing usable came back.
    fn suggestion_row(&mut self, ui: &mut egui::Ui) {
        let working = self
            .assist_job
            .as_ref()
            .is_some_and(|job| job.description == self.assist_prompt.trim());
        let suggestion = self
            .current_suggestion()
            .map(|s| (s.cell, s.result.clone()));
        if !working && suggestion.is_none() {
            return;
        }
        let mut insert = false;
        let mut edit = None;
        ui.horizontal(|ui| {
            ui.add_space(78.0);
            egui::Frame::new()
                .fill(theme::CARD)
                .stroke(egui::Stroke::new(1.0, theme::BORDER))
                .corner_radius(6.0)
                .inner_margin(egui::Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (mark, _) =
                            ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                        crate::gridcraft::icons::paint(
                            ui.painter(),
                            mark,
                            crate::gridcraft::icons::Icon::Assist,
                            theme::PRIMARY,
                        );
                        match &suggestion {
                            _ if working => {
                                ui.label(
                                    RichText::new(t!(&self.catalogue, "Suggesting a formula…"))
                                        .color(theme::MUTED_TEXT),
                                );
                            }
                            Some((cell, Ok(formula))) => {
                                ui.label(
                                    RichText::new(
                                        t!(&self.catalogue, "Suggestion for {cell}:", cell = cell)
                                            .text,
                                    )
                                    .color(theme::MUTED_TEXT),
                                );
                                ui.label(
                                    RichText::new(formula)
                                        .monospace()
                                        .size(14.0)
                                        .color(theme::TEXT)
                                        .strong(),
                                );
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(t!(&self.catalogue, "Insert  (Tab)"))
                                                .color(theme::ON_TINT)
                                                .strong(),
                                        )
                                        .fill(theme::PRIMARY),
                                    )
                                    .clicked()
                                {
                                    insert = true;
                                }
                                if ui
                                    .button(t!(&self.catalogue, "Edit before inserting"))
                                    .clicked()
                                {
                                    edit = Some(formula.clone());
                                }
                                ui.label(
                                    RichText::new(t!(
                                        &self.catalogue,
                                        "AI output; review it before inserting"
                                    ))
                                    .small()
                                    .color(theme::WARNING),
                                );
                            }
                            Some((_, Err(reason))) => {
                                ui.label(RichText::new(reason).color(theme::ERROR));
                            }
                            None => {}
                        }
                    });
                });
        });
        if insert {
            self.accept_suggestion();
        } else if let Some(formula) = edit {
            // The ordinary editor, uncommitted, exactly like the draft popup's Edit.
            self.assist_suggestion = None;
            self.assist_prompt.clear();
            self.assist_last_sent.clear();
            self.set_assist_mode(false);
            self.editor.draft = formula;
            self.editor.caret = Some(self.editor.draft.len());
            self.editor.surface = Some(Surface::Bar);
            self.editor.dirty = true;
            self.editor.request_focus = true;
        }
    }
    /// Open the smart-chip dialog, starting from the active cell's text: a chip usually names
    /// what the cell already says.
    fn open_chip_dialog(&mut self, kind: &'static str) {
        if !self.commit() {
            return;
        }
        let label = self
            .active()
            .and_then(|(sheet, cell)| match sheet.cells.get(cell).cached_value() {
                Value::Text(text) => Some(text.to_string()),
                _ => None,
            })
            .unwrap_or_default();
        let label = if label.trim().is_empty() || label.starts_with('#') {
            String::new()
        } else {
            label
        };
        self.chip_draft = Some(ChipDraft {
            kind,
            label,
            target: String::new(),
            focus: true,
        });
    }
    /// The small dialogs drawing objects use: editing an object's text and describing a chip.
    fn object_dialogs(&mut self, ui: &egui::Ui) {
        if let Some((id, mut text)) = self.object_text.take() {
            let mut save = false;
            let mut cancel = false;
            let modal = egui::Modal::new(Id::unique("object-text")).show(ui.ctx(), |ui| {
                ui.set_width(380.0);
                ui.label(
                    RichText::new(t!(&self.catalogue, "Edit the object's text"))
                        .size(17.0)
                        .strong()
                        .color(theme::TEXT),
                );
                ui.add_space(6.0);
                let field = text_box(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut text)
                            .desired_rows(3)
                            .desired_width(f32::INFINITY)
                            .text_color(theme::TEXT)
                            .frame(egui::Frame::NONE),
                    )
                });
                if !field.has_focus() && !ui.ctx().memory(|m| m.has_focus(field.id)) {
                    field.request_focus();
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    save = ui
                        .add(
                            egui::Button::new(RichText::new("Lưu").color(theme::ON_TINT).strong())
                                .fill(theme::PRIMARY)
                                .min_size(egui::vec2(80.0, 30.0)),
                        )
                        .clicked();
                    cancel = ui.button("Huỷ").clicked();
                });
            });
            if save {
                self.execute(
                    "object.update",
                    ParamValues::new()
                        .with("id", ParamValue::Text(id))
                        .with("text", ParamValue::Text(text)),
                );
            } else if !cancel && !modal.should_close() {
                self.object_text = Some((id, text));
            }
        }
        if let Some(mut draft) = self.chip_draft.take() {
            let mut insert = false;
            let mut cancel = false;
            let modal = egui::Modal::new(Id::unique("chip-dialog")).show(ui.ctx(), |ui| {
                ui.set_width(420.0);
                ui.label(
                    RichText::new(t!(&self.catalogue, "Insert Smart Chip"))
                        .size(17.0)
                        .strong()
                        .color(theme::TEXT),
                );
                ui.label(
                    RichText::new(t!(
                        &self.catalogue,
                        "The chip shows on the selected cell; click a chip with a link to open it."
                    ))
                    .color(theme::MUTED_TEXT),
                );
                ui.add_space(8.0);
                ui.label(RichText::new("Loại").strong().color(theme::TEXT));
                ui.horizontal_wrapped(|ui| {
                    for (kind, name) in CHIP_KINDS {
                        let on = draft.kind == kind;
                        let name = self.catalogue.translate(name);
                        let button = egui::Button::new(RichText::new(name).color(if on {
                            theme::ON_TINT
                        } else {
                            theme::TEXT
                        }))
                        .fill(if on { theme::PRIMARY } else { theme::CARD })
                        .stroke(egui::Stroke::new(
                            1.0,
                            if on { theme::PRIMARY } else { theme::BORDER },
                        ))
                        .min_size(egui::vec2(60.0, 28.0));
                        if ui.add(button).clicked() {
                            draft.kind = kind;
                        }
                    }
                });
                ui.add_space(8.0);
                let display_text = t!(&self.catalogue, "Display text");
                ui.label(RichText::new(display_text).strong().color(theme::TEXT));
                let hint = self.catalogue.translate(match draft.kind {
                    "person" => t!("Example: Jane Smith"),
                    "file" => t!("Example: Report-Q4.xlsx"),
                    "date" => t!("Example: 20/12/2026"),
                    "place" => t!("Example: Hanoi"),
                    "stock" => t!("Example: VNM"),
                    _ => t!("Example: USD/VND"),
                });
                let label = text_box(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.label)
                            .hint_text(hint)
                            .desired_width(f32::INFINITY)
                            .text_color(theme::TEXT)
                            .frame(egui::Frame::NONE),
                    )
                });
                label.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::TextInput, true, display_text)
                });
                if std::mem::take(&mut draft.focus) {
                    label.request_focus();
                }
                ui.add_space(6.0);
                let target_name = match draft.kind {
                    "person" => t!(&self.catalogue, "Email (optional)"),
                    "place" => t!(&self.catalogue, "Address to open on a map (optional)"),
                    _ => t!(&self.catalogue, "Web link (optional)"),
                };
                ui.label(RichText::new(target_name).strong().color(theme::TEXT));
                text_box(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.target)
                            .hint_text(match draft.kind {
                                "person" => "ten@congty.vn",
                                "place" => t!(&self.catalogue, "1 Trang Tien Street, Hanoi"),
                                _ => "https://…",
                            })
                            .desired_width(f32::INFINITY)
                            .text_color(theme::TEXT)
                            .frame(egui::Frame::NONE),
                    )
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    insert = ui
                        .add_enabled(
                            !draft.label.trim().is_empty(),
                            egui::Button::new(
                                RichText::new(t!(&self.catalogue, "Insert chip"))
                                    .color(theme::ON_TINT)
                                    .strong(),
                            )
                            .fill(theme::PRIMARY)
                            .min_size(egui::vec2(100.0, 30.0)),
                        )
                        .clicked()
                        || (label.lost_focus()
                            && ui.input(|i| i.key_pressed(Key::Enter))
                            && !draft.label.trim().is_empty());
                    cancel = ui.button("Huỷ").clicked();
                });
            });
            if insert {
                self.execute(
                    "object.insertSmartChip",
                    ParamValues::new()
                        .with("kind", ParamValue::Text(draft.kind.to_owned()))
                        .with("label", ParamValue::Text(draft.label.trim().to_owned()))
                        .with("target", ParamValue::Text(draft.target.trim().to_owned())),
                );
            } else if !cancel && !modal.should_close() {
                self.chip_draft = Some(draft);
            }
        }
    }
    /// The current suggestion, if it answers the description now in the field.
    fn current_suggestion(&self) -> Option<&AssistSuggestion> {
        self.assist_suggestion
            .as_ref()
            .filter(|s| s.description == self.assist_prompt.trim())
    }
    /// Switch the formula bar into its description mode, or back out of it.
    fn set_assist_mode(&mut self, on: bool) {
        self.assist_mode = on;
        self.assist_error = None;
        self.assist_focus_prompt = on;
    }
    /// The formula bar's AI button: open the description field when the assistant is
    /// connected, close it when it is open, and offer to connect when it is not.
    fn assist_button(&mut self) {
        if self.assist_mode {
            self.set_assist_mode(false);
            return;
        }
        if !self.assist_ready {
            self.invoke_control("assist.connect");
            return;
        }
        // Carry over a description already typed into the bar, `=` or not, so switching modes
        // never throws away what was written; the cell's own content is restored.
        if self.editor.dirty {
            let typed = self.editor.draft.trim();
            let typed = typed.strip_prefix('=').unwrap_or(typed).trim();
            if !typed.is_empty() && self.assist_prompt.trim().is_empty() {
                self.assist_prompt = typed.to_owned();
            }
            self.sync_editor();
        }
        self.set_assist_mode(true);
    }
    /// The formula bar in description mode: a plain-language request, sent with Enter or the
    /// Create button -- never by typing alone.
    fn assist_prompt_field(&mut self, ui: &mut egui::Ui) {
        let busy = self.assist_queued.is_some();
        let name = t!(&self.catalogue, "Describe the formula you need").to_owned();
        let hint = t!(
            &self.catalogue,
            "For example: total of column B where column A is Hà Nội. Enter to create, Esc to close"
        )
        .to_owned();
        let mut submit = false;
        let mut close = false;
        let mut reconnect = false;
        let mut accept = false;
        let mut auto_changed = None;
        let now = ui.input(|i| i.time);
        let has_suggestion = self.current_suggestion().is_some_and(|s| s.result.is_ok());
        egui::Frame::new()
            .fill(theme::CARD)
            .stroke(egui::Stroke::new(1.5, theme::PRIMARY))
            .corner_radius(6.0)
            .inner_margin(egui::Margin::symmetric(8, 0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (mark, _) =
                        ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
                    crate::gridcraft::icons::paint(
                        ui.painter(),
                        mark,
                        crate::gridcraft::icons::Icon::Assist,
                        theme::PRIMARY,
                    );
                    let reserve = if busy { 190.0 } else { 320.0 };
                    let width = (ui.available_width() - reserve).max(120.0);
                    let response = ui.add_enabled(
                        !busy,
                        egui::TextEdit::singleline(&mut self.assist_prompt)
                            .hint_text(hint)
                            .frame(egui::Frame::NONE)
                            .desired_width(width)
                            .min_size(egui::vec2(width, 26.0))
                            // Keep Tab in the field while a suggestion is shown: it accepts it.
                            .event_filter(egui::EventFilter {
                                tab: has_suggestion,
                                horizontal_arrows: true,
                                vertical_arrows: false,
                                escape: false,
                            })
                            .id(Id::unique(ASSIST_PROMPT_ID)),
                    );
                    if response.changed() {
                        self.assist_prompt.retain(|c| c != '\t');
                        self.assist_typed_at = Some(now);
                    }
                    if has_suggestion
                        && response.has_focus()
                        && ui.input(|i| i.key_pressed(Key::Tab) && i.modifiers.is_none())
                    {
                        accept = true;
                    }
                    response.widget_info(|| egui::WidgetInfo {
                        label: Some(name.clone()),
                        ..egui::WidgetInfo::text_edit(!busy, "", &self.assist_prompt, &name)
                    });
                    if std::mem::take(&mut self.assist_focus_prompt) {
                        response.request_focus();
                    }
                    if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        submit = true;
                    }
                    if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
                        close = true;
                    }
                    if busy {
                        // Static rather than a spinner: the request holds the interface on the
                        // next frame, so an animation would never get to move.
                        ui.label(
                            RichText::new(t!(&self.catalogue, "Creating formula…"))
                                .color(theme::MUTED_TEXT),
                        );
                    } else {
                        let create = ui.add_enabled(
                            !self.assist_prompt.trim().is_empty(),
                            egui::Button::new(
                                RichText::new(t!(&self.catalogue, "Create"))
                                    .color(theme::CARD)
                                    .strong(),
                            )
                            .fill(theme::PRIMARY),
                        );
                        if create.clicked() {
                            submit = true;
                        }
                        let mut auto = self.assist_auto;
                        if ui
                            .checkbox(&mut auto, t!(&self.catalogue, "Suggest automatically"))
                            .on_hover_text(t!(
                                &self.catalogue,
                                "About a second after you stop typing, the description is sent to the AI assistant and a suggestion appears just below the formula bar. Sent only after you have agreed to send to AI in this session."
                            ))
                            .changed()
                        {
                            auto_changed = Some(auto);
                        }
                        // The key and provider can be changed from here, not only from the
                        // File menu: once connected, the AI button opens this field instead.
                        if ui
                            .button(t!(&self.catalogue, "Change API key"))
                            .on_hover_text(t!(
                                &self.catalogue,
                                "Connect the AI assistant: choose a provider, enter or change the API key"
                            ))
                            .clicked()
                        {
                            reconnect = true;
                        }
                        if crate::gridcraft::widgets::icon_button(
                            ui,
                            crate::gridcraft::icons::Icon::Close,
                            t!(&self.catalogue, "Close the AI description field"),
                            false,
                        )
                        .clicked()
                        {
                            close = true;
                        }
                    }
                });
            });
        if let Some(on) = auto_changed {
            self.assist_auto = on;
            crate::assist::set_auto_suggest(on);
        }
        if accept {
            self.accept_suggestion();
            return;
        }
        // Typing paused: ask in the background, once per description, after consent is given.
        let text = self.assist_prompt.trim().to_owned();
        if self.assist_auto
            && !busy
            && self.assist_job.is_none()
            && text.chars().count() >= 4
            && text != self.assist_last_sent
            && let Some(at) = self.assist_typed_at
        {
            let wait = 0.8 - (now - at);
            if wait > 0.0 {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64(wait));
            } else {
                let consented = !self
                    .assist_consent
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .needs_disclosure(vietcell_assist::consent::DataCategory::Structure);
                if consented {
                    self.assist_typed_at = None;
                    self.start_auto_draft(text.clone());
                }
            }
        }
        if reconnect {
            self.invoke_control("assist.connect");
        } else if close {
            self.set_assist_mode(false);
        } else if submit
            && !busy
            && let Some(Ok(formula)) = self.current_suggestion().map(|s| s.result.clone())
        {
            // Enter on a description already answered opens that answer at once.
            let cell = self.assist_suggestion.as_ref().map(|s| s.cell);
            if let Some(cell) = cell {
                self.assist_draft = Some(crate::assist::draft::DraftPopup {
                    cell,
                    description: text,
                    formula,
                    overwrites: !self.editor.draft.trim().is_empty(),
                });
            }
        } else if submit && !busy {
            self.request_draft_for(self.assist_prompt.trim().to_owned());
        }
    }
    /// The formula bar in its ordinary mode: a cell's content, with function-name completion
    /// while a formula is typed and the argument hint for the function the cursor is inside.
    fn formula_field(&mut self, ui: &mut egui::Ui) {
        // Keep Tab for the assistant while a description is being written.
        // egui's focus system claims Tab before any widget sees it unless the
        // focused widget's event filter asks for it, so without this the
        // "Tab after a `=` description" trigger would only ever move focus to the
        // next control -- the key never reaches the handler below. Only claimed while
        // the draft is a formula, so Tab still navigates away from a plain value, as
        // it does everywhere else. (While the completion popup is open, it takes Tab
        // first: accepting a suggested function name wins over asking the assistant.)
        if editor::edit_keys(
            ui,
            Id::unique(editor::BAR_ID),
            &mut self.editor.draft,
            self.session.locale().map(|s| &s.locale),
        ) {
            self.editor.surface = Some(Surface::Bar);
            self.editor.dirty = true;
            self.editor.point_ref_span = None;
        }
        let wants_tab = self.editor.draft.trim_start().starts_with('=');
        let width = ui.available_width();
        let completion = egui::CompletionPopup::new(Id::unique(editor::BAR_ID))
            .word_boundary(|c| !crate::formula_complete::is_name_char(c))
            .align(egui::RectAlign::BOTTOM_START)
            .max_height(260.0)
            .show(
                ui,
                egui::TextEdit::singleline(&mut self.editor.draft)
                    .hint_text(t!(
                        &self.catalogue,
                        "Enter a value or formula, or use the AI button to describe it in words"
                    ))
                    .desired_width(width)
                    .min_size(egui::vec2(width, 28.0))
                    .event_filter(egui::EventFilter {
                        tab: wants_tab,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: false,
                    }),
                crate::formula_complete::suggestions,
            );
        let response = completion.text_edit.response.response.clone();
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
                && let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), response.id)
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
        if response.changed() || completion.accepted.is_some() {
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
        if response.has_focus() && !completion.is_open {
            let before = self
                .editor
                .caret
                .and_then(|i| self.editor.draft.get(..i))
                .unwrap_or(&self.editor.draft);
            if let Some(function) = crate::formula_complete::enclosing_function(before) {
                argument_hint(ui.ctx(), response.rect, function);
            }
        }
        // A single-line field gives up focus itself the moment Enter or Escape is pressed, before
        // this code runs, so `has_focus()` is already false here: `lost_focus()` together with
        // the key is how egui reports "the field was left with this key".
        if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            self.commit();
        }
        if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
            self.sync_editor();
        }
        if response.has_focus()
            && completion.accepted.is_none()
            && self.editor.draft.trim_start().starts_with('=')
            && ui.input(|i| i.key_pressed(Key::Tab) && i.modifiers.is_none())
        {
            self.request_draft();
        }
    }
    /// The selected areas as `column.format` / `row.format` read them, or the active cell.
    fn selected_lines_range(&self) -> String {
        let Some(document) = self.session.active_document() else {
            return String::new();
        };
        let selection = document.selection();
        if selection.areas.is_empty() {
            return selection.active_cell.to_a1();
        }
        selection
            .areas
            .iter()
            .map(|area| area.to_string())
            .collect::<Vec<_>>()
            .join(",")
    }
    /// Fit the rows or columns of `range` to their content, measured with the grid's fonts, as
    /// one undoable command.
    fn autofit(&mut self, ctx: &egui::Context, rows: bool, range: String) {
        if !self.commit() {
            return;
        }
        let mut lines = std::collections::BTreeSet::new();
        for piece in range.split(',') {
            if let Ok(area) = piece.trim().parse::<vietcell_core::addr::RangeAddr>() {
                let (start, end) = if rows {
                    (area.top_row(), area.bottom_row())
                } else {
                    (area.left_column(), area.right_column())
                };
                if u64::from(end - start) + lines.len() as u64
                    >= vietcell_engine::cmd::axis_format::MAX_FORMATTED_LINES
                {
                    // The command refuses this many lines and says so; measuring them first
                    // would only stall the interface.
                    break;
                }
                lines.extend(start..=end);
            }
        }
        let lines: Vec<u32> = lines.into_iter().collect();
        let fitted = crate::autofit::measure(ctx, &self.session, rows, &lines);
        self.execute(
            if rows { "row.format" } else { "column.format" },
            ParamValues::new()
                .with("range", ParamValue::Text(range))
                .with("autofit", ParamValue::Logical(true))
                .with("fitted", ParamValue::Text(fitted)),
        );
    }
    fn select(&mut self, cell: CellAddr) {
        self.grid.anchor = None;
        if !self.commit() {
            return;
        }
        // The clicked cell is also the selected range, so a click leaves exactly one area, the
        // same shape a drag or Shift+click leaves.
        if self.execute(
            "selection.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell(cell))
                .with("range", ParamValue::Text(format!("{cell}:{cell}"))),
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
        if command == "edit.pasteSpecial" {
            self.paste_special = Some(crate::paste_special::Dialog::new(
                self.session.clipboard().is_some(),
            ));
            // Text another application copied arrives as a paste event the dialog takes.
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
        if command == "home.manageRules" {
            self.rules_open = true;
            return;
        }
        if command == "review.spelling" {
            self.open_spelling();
            return;
        }
        if command == "history.versionList" {
            self.versions_open = true;
            return;
        }
        if command == "automation.script" {
            if self.script_text.is_none() {
                self.script_text =
                    Some(self.catalogue.translate(crate::script::EXAMPLE).to_owned());
            }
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
            "page.setup"
                | "edit.fill"
                | "data.removeDuplicates"
                | "row.format"
                | "column.format"
                | "edit.goToSpecial"
                // These have only optional parameters, but run on empty defaults they either
                // fail or do something the user did not choose; open the dialog instead.
                | "data.validation"
                | "data.advancedFilter"
                | "data.textToColumns"
                | "data.subtotal"
                | "review.protectSheet"
                | "review.unprotectSheet"
                | "review.allowEditRanges"
                | "history.versionSave"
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
            self.assist_connect = Some(crate::assist::connect::ConnectPanel::new());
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
            || self.paste_special.is_some()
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
            || self.assist_pending_description.is_some()
            || self.assist_draft.is_some()
            || self.assist_queued.is_some()
            || self.spelling.is_some()
            || self.script_text.is_some()
            || self.sort_dialog.is_some()
            || self.chip_draft.is_some()
            || self.object_text.is_some()
        {
            return;
        }
        let text_focus = ui.memory(|m| {
            m.has_focus(Id::unique(editor::BAR_ID))
                || m.has_focus(Id::unique(editor::CELL_ID))
                || m.has_focus(Id::unique(ASSIST_PROMPT_ID))
        });
        let events = ui.input(|i| i.events.clone());
        let mut toggled_checkbox = false;
        // The text a handled key would also type, on platforms that send both.
        let mut swallow: Option<&str> = None;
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
                    if (modifiers.command && !modifiers.shift && key == Key::G) || key == Key::F5 {
                        self.invoke_control("edit.goTo");
                        continue;
                    }
                    if key == Key::F9 {
                        self.invoke_control("formula.recalculate");
                        continue;
                    }
                    if text_focus {
                        continue;
                    }
                    if modifiers.command && modifiers.alt && key == Key::V {
                        self.invoke_control("edit.pasteSpecial");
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
                    if let Some(time) = stamp_key(key, modifiers) {
                        // Ctrl+; and Ctrl+Shift+; open the cell with today's date or the time
                        // now, ready for Enter, as typing them would.
                        self.editor.draft =
                            editor::stamp(self.session.locale().map(|s| &s.locale), time);
                        self.editor.caret = Some(self.editor.draft.len());
                        self.editor.dirty = true;
                        self.editor.surface = Some(Surface::Cell);
                        self.editor.request_focus = true;
                        continue;
                    }
                    if modifiers.command && !modifiers.shift && !modifiers.alt && key == Key::A {
                        self.select_region_or_sheet();
                        continue;
                    }
                    if key == Key::Space && (modifiers.command != modifiers.shift) && !modifiers.alt
                    {
                        self.select_whole_lines(modifiers.shift);
                        swallow = Some(" ");
                        continue;
                    }
                    if modifiers.command && matches!(key, Key::PageDown | Key::PageUp) {
                        self.activate_neighbour_sheet(key == Key::PageDown);
                        continue;
                    }
                    if modifiers.alt && !modifiers.command && key == Key::Equals {
                        if self.commit() {
                            self.execute("home.autoSum", ParamValues::new());
                            self.sync_editor();
                        }
                        swallow = Some("=");
                        continue;
                    }
                    if modifiers.command && !modifiers.shift && key == Key::T {
                        if self.commit() {
                            let range = self
                                .current_region()
                                .map(|(from, to)| format!("{from}:{to}"))
                                .unwrap_or_default();
                            self.execute(
                                "insert.table",
                                ParamValues::new().with("range", ParamValue::Text(range)),
                            );
                        }
                        continue;
                    }
                    if modifiers.command && modifiers.shift && matches!(key, Key::Num4 | Key::Num5)
                    {
                        self.invoke_control(if key == Key::Num4 {
                            "home.currency"
                        } else {
                            "home.percent"
                        });
                        continue;
                    }
                    if modifiers.command && matches!(key, Key::Num9 | Key::Num0) {
                        let visibility = if modifiers.shift { "visible" } else { "hidden" };
                        let command = if key == Key::Num9 {
                            "row.format"
                        } else {
                            "column.format"
                        };
                        if self.commit() {
                            self.execute(
                                command,
                                ParamValues::new()
                                    .with("visibility", ParamValue::Choice(visibility.to_owned())),
                            );
                        }
                        continue;
                    }
                    if modifiers.command && matches!(key, Key::Plus | Key::Equals | Key::Minus) {
                        let inserting = key != Key::Minus;
                        if let Some(area) = self.whole_row_or_column_selection() {
                            let is_row =
                                area.left_column() == 1 && area.right_column() == MAX_COLUMN;
                            let (command, at, count) = if is_row {
                                (
                                    if inserting {
                                        "row.insert"
                                    } else {
                                        "row.delete"
                                    },
                                    area.top_row(),
                                    area.bottom_row() - area.top_row() + 1,
                                )
                            } else {
                                (
                                    if inserting {
                                        "column.insert"
                                    } else {
                                        "column.delete"
                                    },
                                    area.left_column(),
                                    area.right_column() - area.left_column() + 1,
                                )
                            };
                            if self.commit() {
                                self.execute(
                                    command,
                                    ParamValues::new()
                                        .with("at", ParamValue::Text(at.to_string()))
                                        .with("count", ParamValue::Text(count.to_string())),
                                );
                            }
                        } else {
                            self.last = Some(
                                cmd::Outcome::failed(t!(
                                    "Select whole rows or whole columns to insert or delete them"
                                ))
                                .into(),
                            );
                        }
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
                    // A selected drawing object takes Delete and Escape before the cells do.
                    if let Some(id) = grid::selected_object(ui.ctx()) {
                        if key == Key::Delete || key == Key::Backspace {
                            self.execute(
                                "object.delete",
                                ParamValues::new().with("id", ParamValue::Text(id)),
                            );
                            grid::clear_selected_object(ui.ctx());
                            continue;
                        }
                        if key == Key::Escape {
                            grid::clear_selected_object(ui.ctx());
                            continue;
                        }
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
                egui::Event::Text(text)
                    if !text_focus
                        && !(toggled_checkbox && text == " ")
                        && swallow != Some(text.as_str()) =>
                {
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
        // Ctrl+Plus, Ctrl+Minus and Ctrl+0 belong to the sheet (insert, delete, hide), not to
        // egui's own interface zoom; zooming stays on the View tab and the status bar.
        if ui.ctx().options(|o| o.zoom_with_keyboard) {
            ui.ctx().options_mut(|o| o.zoom_with_keyboard = false);
        }
        self.recovery_logic(ui.ctx());
        vietcell_engine::function_help_vi::set_vietnamese(
            self.catalogue.language().as_str().starts_with("vi"),
        );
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
                    let name_width = (ui.available_width() - 260.0).clamp(80.0, 320.0);
                    // Left-aligned, so the file name starts the row now that no wordmark does.
                    ui.allocate_ui_with_layout(
                        egui::vec2(name_width, 26.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.add(
                                egui::Label::new(RichText::new(&filename).size(13.0)).truncate(),
                            )
                            .on_hover_text(&filename);
                        },
                    );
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
                        ribbon::Action::Autofit(rows) => {
                            let range = self.selected_lines_range();
                            self.autofit(ui.ctx(), rows, range);
                        }
                        ribbon::Action::RunWith("object.insertSmartChip", params)
                            if params.get("label").is_none() =>
                        {
                            let kind = match params.get("kind") {
                                Some(ParamValue::Text(k)) => CHIP_KINDS
                                    .iter()
                                    .find(|(id, _)| id == k)
                                    .map_or("person", |(id, _)| *id),
                                _ => "person",
                            };
                            self.open_chip_dialog(kind);
                        }
                        ribbon::Action::Configure("object.insertSmartChip") => {
                            self.open_chip_dialog("person");
                        }
                        ribbon::Action::RunWith(command, params) => {
                            if self.commit() {
                                self.execute(command, params);
                            }
                        }
                        ribbon::Action::Configure("data.sort") => {
                            if self.commit()
                                && let Some(doc) = self.session.active_document()
                                && let Some(book) =
                                    doc.content().as_any().downcast_ref::<Workbook>()
                                && let Some(sheet) = book.sheet_named(&doc.selection().sheet)
                            {
                                self.sort_dialog =
                                    Some(sheet_tabs::SortDialog::new(sheet, doc.selection()));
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
                        let assist_tip = if self.assist_ready {
                            t!(
                                &self.catalogue,
                                "Create a formula with AI from a plain-language description"
                            )
                        } else {
                            t!(
                                &self.catalogue,
                                "Create a formula with AI: click to connect the assistant first"
                            )
                        };
                        if crate::gridcraft::widgets::icon_button(
                            ui,
                            crate::gridcraft::icons::Icon::Assist,
                            assist_tip,
                            self.assist_mode,
                        )
                        .clicked()
                        {
                            self.assist_button();
                        }
                        if self.assist_mode {
                            self.assist_prompt_field(ui);
                        } else {
                            self.formula_field(ui);
                        }
                    });
                    self.poll_auto_draft(ui.ctx());
                    if self.assist_mode && self.assist_error.is_none() {
                        self.suggestion_row(ui);
                    }
                    if self.assist_mode
                        && let Some(error) = self.assist_error.clone()
                    {
                        ui.horizontal(|ui| {
                            ui.add_space(78.0);
                            ui.label(RichText::new(error).color(theme::ERROR));
                            // A wrong or revoked key fails here too, so always offer to reconnect.
                            if ui
                                .button(t!(&self.catalogue, "Connect the AI assistant"))
                                .clicked()
                            {
                                self.invoke_control("assist.connect");
                            }
                        });
                    }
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
                ui.horizontal(|ui| {
                    status::draw(ui, self.last.as_ref(), self.bound_message, &self.catalogue);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        aggregates::draw(ui, &self.session, &mut self.aggregates, &self.catalogue);
                    });
                });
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
                    Some(grid::Action::MoveChart { id, anchor }) => {
                        if self.commit() {
                            let a1 = vietcell_core::addr::RangeAddr::new(anchor, anchor).to_a1();
                            self.execute(
                                "chart.update",
                                ParamValues::new()
                                    .with("id", ParamValue::Text(id))
                                    .with("anchor", ParamValue::Text(a1)),
                            );
                        }
                    }
                    Some(grid::Action::ChartType { id, kind }) => {
                        if self.commit() {
                            self.execute(
                                "chart.update",
                                ParamValues::new()
                                    .with("id", ParamValue::Text(id))
                                    .with("type", ParamValue::Text(kind.to_owned())),
                            );
                        }
                    }
                    Some(grid::Action::MoveObject { id, anchor }) => {
                        if self.commit() {
                            self.execute(
                                "object.update",
                                ParamValues::new()
                                    .with("id", ParamValue::Text(id))
                                    .with("anchor", ParamValue::Cell(anchor)),
                            );
                        }
                    }
                    Some(grid::Action::ResizeObject {
                        id,
                        anchor,
                        width,
                        height,
                    }) => {
                        if self.commit() {
                            self.execute(
                                "object.update",
                                ParamValues::new()
                                    .with("id", ParamValue::Text(id))
                                    .with("anchor", ParamValue::Cell(anchor))
                                    .with("width", ParamValue::Number(width))
                                    .with("height", ParamValue::Number(height)),
                            );
                        }
                    }
                    Some(grid::Action::EditObjectText(id)) => {
                        let text = self
                            .session
                            .active_document()
                            .and_then(|doc| {
                                let book = doc.content().as_any().downcast_ref::<Workbook>()?;
                                vietcell_engine::cmd::visual_objects::objects_for_sheet(
                                    book,
                                    &doc.selection().sheet,
                                )
                                .into_iter()
                                .find(|o| o.id == id)
                                .map(|o| o.text)
                            })
                            .unwrap_or_default();
                        self.object_text = Some((id, text));
                    }
                    Some(grid::Action::DeleteObject(id)) => {
                        if self.commit() {
                            self.execute(
                                "object.delete",
                                ParamValues::new().with("id", ParamValue::Text(id)),
                            );
                            grid::clear_selected_object(ui.ctx());
                        }
                    }
                    Some(grid::Action::DeleteChart(id)) => {
                        if self.commit() {
                            self.execute(
                                "chart.delete",
                                ParamValues::new().with("id", ParamValue::Text(id)),
                            );
                        }
                    }
                    Some(grid::Action::SetVisibility { rows, hidden }) => {
                        if self.commit() {
                            self.execute(
                                if rows { "row.format" } else { "column.format" },
                                ParamValues::new().with(
                                    "visibility",
                                    ParamValue::Choice(
                                        if hidden { "hidden" } else { "visible" }.to_owned(),
                                    ),
                                ),
                            );
                            self.sync_editor();
                        }
                    }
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
                        // Enter in the cell keeps the value and moves down a visible row, as a
                        // spreadsheet does, so a column can be typed one value after another.
                        if self.commit()
                            && let Some((sheet, cell)) = self.active()
                            && let Ok(below) =
                                CellAddr::new((cell.row() + 1).min(MAX_ROW), cell.column())
                        {
                            let next = grid::selection::visible_destination(sheet, cell, below);
                            if next != cell {
                                self.select(next);
                            }
                        }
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
                    Some(grid::Action::Autofit { rows, range }) => {
                        self.autofit(ui.ctx(), rows, range);
                    }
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
                            // Remember the author name typed for a comment or note, so the
                            // next one starts with it instead of the computer's account name.
                            if matches!(
                                command,
                                "review.newComment" | "review.replyComment" | "insert.note"
                            ) && let Some(ParamValue::Text(author)) = params.get("author")
                            {
                                crate::sheet_tabs::remember_author(author);
                            }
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
        if let Some(mut dialog) = self.sort_dialog.take() {
            match dialog.show(ui.ctx(), &self.catalogue) {
                Some(true) => {
                    if self.execute(
                        "data.sort",
                        ParamValues::new()
                            .with("keys", ParamValue::Text(dialog.keys()))
                            .with("range", ParamValue::Text(dialog.range.to_a1()))
                            .with("headerRow", ParamValue::Logical(dialog.header)),
                    ) {
                        self.sync_editor();
                    }
                }
                Some(false) => {}
                None => self.sort_dialog = Some(dialog),
            }
        }
        if self.rules_open {
            let rules: Vec<String> = self
                .active()
                .map(|(sheet, _)| {
                    sheet
                        .cf_rules
                        .iter()
                        .map(|(_, rule)| crate::script::rule_label(&self.catalogue, rule))
                        .collect()
                })
                .unwrap_or_default();
            let mut open = true;
            let mut chosen: Option<(&'static str, usize)> = None;
            egui::Window::new(t!(&self.catalogue, "Manage conditional formatting rules"))
                .collapsible(false)
                .resizable(false)
                .default_width(460.0)
                .show(ui.ctx(), |ui| {
                    if rules.is_empty() {
                        ui.label(t!(&self.catalogue, "This sheet has no rules yet."));
                    } else {
                        ui.label(t!(&self.catalogue, "Rules higher up take priority."));
                    }
                    egui::ScrollArea::vertical()
                        .max_height(300.0)
                        .show(ui, |ui| {
                            egui::Grid::new("cf-rules")
                                .striped(true)
                                .num_columns(4)
                                .show(ui, |ui| {
                                    let last = rules.len().saturating_sub(1);
                                    for (index, label) in rules.iter().enumerate() {
                                        ui.label(label);
                                        if ui
                                            .add_enabled(index > 0, egui::Button::new("Lên"))
                                            .clicked()
                                        {
                                            chosen = Some(("moveUp", index));
                                        }
                                        if ui
                                            .add_enabled(index < last, egui::Button::new("Xuống"))
                                            .clicked()
                                        {
                                            chosen = Some(("moveDown", index));
                                        }
                                        if ui.button("Xoá").clicked() {
                                            chosen = Some(("delete", index));
                                        }
                                        ui.end_row();
                                    }
                                });
                        });
                    ui.add_space(4.0);
                    if ui.button(t!(&self.catalogue, "Close")).clicked() {
                        open = false;
                    }
                });
            if let Some((action, index)) = chosen {
                self.execute(
                    "home.manageRules",
                    ParamValues::new()
                        .with("action", ParamValue::Text(action.to_owned()))
                        .with("index", ParamValue::Text(index.to_string())),
                );
            }
            self.rules_open = open;
        }
        self.draw_spelling(ui.ctx());
        if self.versions_open {
            let document = self.session.active_id().map(|d| d.0);
            let entries = self
                .session
                .active_document()
                .and_then(|doc| doc.content().as_any().downcast_ref::<Workbook>())
                .map(|book| vietcell_engine::cmd::collab_extra::version_entries(book, document))
                .unwrap_or_default();
            let mut open = true;
            let mut restore = None;
            egui::Window::new(t!(&self.catalogue, "Version history"))
                .collapsible(false)
                .resizable(false)
                .default_width(420.0)
                .show(ui.ctx(), |ui| {
                    if entries.is_empty() {
                        ui.label(t!(&self.catalogue, "No versions yet. Use “Save version” to save the current state."));
                    }
                    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                        egui::Grid::new("version-history").striped(true).num_columns(3).show(ui, |ui| {
                            for (id, label, author, held) in entries.iter().rev() {
                                ui.label(format!("#{id}"));
                                ui.label(format!("{} – {}", label, author));
                                if *held {
                                    if ui.button(t!(&self.catalogue, "Restore version")).clicked() {
                                        restore = Some(*id);
                                    }
                                } else {
                                    ui.label(t!(&self.catalogue, "Name only")).on_hover_text(
                                        t!(&self.catalogue, "This version was saved in an earlier session, so there is no data left to restore."),
                                    );
                                }
                                ui.end_row();
                            }
                        });
                    });
                    ui.add_space(4.0);
                    if ui.button(t!(&self.catalogue, "Close")).clicked() {
                        open = false;
                    }
                });
            if let Some(id) = restore
                && self.execute(
                    "history.versionRestore",
                    ParamValues::new()
                        .with("id", vietcell_engine::cmd::ParamValue::Number(id as f64)),
                )
            {
                self.sync_editor();
            }
            self.versions_open = open;
        }
        if let Some(mut text) = self.script_text.take() {
            let mut open = true;
            let mut run = false;
            egui::Window::new(t!(&self.catalogue, "Command script"))
                .collapsible(false)
                .resizable(true)
                .default_width(520.0)
                .show(ui.ctx(), |ui| {
                    ui.label(t!(&self.catalogue, "One command per line: the command name, then parameter=value. A line starting with # is a comment. List of commands: vietcell-cli list."));
                    egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut text)
                                .id(Id::unique("command-script"))
                                // The editor's accessible name: a screen reader otherwise
                                // announces an unnamed text area inside the window.
                                .hint_text(t!(&self.catalogue, "Command script"))
                                .code_editor()
                                .desired_rows(10)
                                .desired_width(f32::INFINITY),
                        );
                    });
                    ui.horizontal(|ui| {
                        if ui.button(t!(&self.catalogue, "Run script")).clicked() {
                            run = true;
                        }
                        if ui.button(t!(&self.catalogue, "Close")).clicked() {
                            open = false;
                        }
                    });
                });
            if run {
                self.run_script(&text);
            }
            if open {
                self.script_text = Some(text);
            }
        }
        if let Some(dialog) = &mut self.paste_special {
            let copied = self.session.clipboard().map(|c| c.text().to_owned());
            for event in ui.input(|i| i.events.clone()) {
                if let egui::Event::Paste(text) = event {
                    dialog.receive(text, copied.as_deref());
                }
            }
            match dialog.show(ui.ctx(), &self.catalogue) {
                Some(crate::paste_special::Decision::Apply(params)) => {
                    if self.execute("edit.pasteSpecial", params) {
                        self.paste_special = None;
                        self.sync_editor();
                        self.grid.reveal = true;
                    }
                }
                Some(crate::paste_special::Decision::Cancel) => self.paste_special = None,
                None => {}
            }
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
        if let Some(queued) = self.assist_queued.as_mut() {
            if queued.shown {
                if let Some(queued) = self.assist_queued.take() {
                    self.run_draft_request(&queued.description);
                }
            } else {
                // Drawn this frame as "working" (see the formula bar); requested on the next.
                queued.shown = true;
                ui.ctx().request_repaint();
            }
        }
        if let Some(description) = self.assist_pending_description.clone() {
            let label = self.assist_provider.label();
            match crate::assist::draft::show_disclosure(ui.ctx(), label, &self.catalogue) {
                Some(crate::assist::draft::ConsentAction::Confirm) => {
                    self.assist_consent
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .confirm(vietcell_assist::consent::DataCategory::Structure);
                    self.assist_pending_description = None;
                    self.queue_draft(description);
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
                    if self.execute(
                        "cell.set",
                        ParamValues::new()
                            .with("cell", ParamValue::Cell(popup.cell))
                            .with("text", ParamValue::Text(popup.formula)),
                    ) {
                        self.assist_prompt.clear();
                        self.set_assist_mode(false);
                    }
                    self.sync_editor();
                }
                Some(crate::assist::draft::DraftAction::Edit) => {
                    // Hand the draft to the ordinary editor, uncommitted: the user adjusts it
                    // and commits with Enter like any formula they typed themselves.
                    self.assist_draft = None;
                    self.assist_prompt.clear();
                    self.set_assist_mode(false);
                    self.editor.draft = popup.formula;
                    self.editor.caret = Some(self.editor.draft.len());
                    self.editor.surface = Some(Surface::Bar);
                    self.editor.dirty = true;
                    self.editor.request_focus = true;
                }
                Some(crate::assist::draft::DraftAction::Reject) => {
                    // Keep the description, so it can be reworded and asked again.
                    self.assist_draft = None;
                    if self.assist_mode {
                        self.assist_focus_prompt = true;
                    }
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
            let mut start = false;
            let modal = egui::Modal::new(Id::unique("assist-connect")).show(ui.ctx(), |ui| {
                ui.set_width(440.0);
                if let Some((provider, api_key)) = panel.show(ui, &self.catalogue) {
                    let ok = self.execute(
                        "assist.connect",
                        ParamValues::new()
                            .with("provider", ParamValue::Choice(provider.to_owned()))
                            .with("apiKey", ParamValue::Text(api_key)),
                    );
                    let result = if ok {
                        self.assist_ready = true;
                        self.assist_provider = panel.provider();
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
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if panel.connected()
                        && ui
                            .add(
                                egui::Button::new(
                                    RichText::new(t!(
                                        &self.catalogue,
                                        "Start creating formulas with AI"
                                    ))
                                    .color(theme::CARD)
                                    .strong(),
                                )
                                .fill(theme::PRIMARY),
                            )
                            .clicked()
                    {
                        start = true;
                    }
                    let close_label = t!(&self.catalogue, "Close");
                    let close_button = ui.add(
                        egui::Button::new(RichText::new(close_label).color(theme::TEXT))
                            .fill(theme::CARD)
                            .stroke(egui::Stroke::new(1.0, theme::BORDER))
                            .min_size(egui::vec2(80.0, 30.0)),
                    );
                    close_button.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, close_label)
                    });
                    if close_button.clicked() {
                        close = true;
                    }
                });
            });
            if start {
                self.set_assist_mode(true);
            } else if !close && !modal.should_close() {
                self.assist_connect = Some(panel);
            }
        }
        self.object_dialogs(ui);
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
        self.aggregates.save();
        self.record_recovery(true);
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

/// The formula bar's description field, in AI mode.
const ASSIST_PROMPT_ID: &str = "assist-prompt";
/// The signature of the function the cursor is inside, shown just under the field being typed
/// in, the way a spreadsheet shows which argument comes next.
fn argument_hint(
    ctx: &egui::Context,
    field: egui::Rect,
    function: &vietcell_engine::calculation::FunctionInfo,
) {
    let text = if function.signature.is_empty() {
        format!("{}(…)", function.name)
    } else {
        function.shown_signature().to_owned()
    };
    let text =
        if vietcell_engine::function_help_vi::vietnamese() && !function.description_vi.is_empty() {
            format!("{text}\n{}", function.description_vi)
        } else {
            text
        };
    egui::Area::new(Id::unique("formula-argument-hint"))
        .order(egui::Order::Tooltip)
        .fixed_pos(field.left_bottom() + egui::vec2(0.0, 2.0))
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.label(RichText::new(text).monospace().color(theme::TEXT));
            });
        });
}
fn active(session: &Session) -> Option<(&Sheet, CellAddr)> {
    let doc = session.active_document()?;
    let book = doc.content().as_any().downcast_ref::<Workbook>()?;
    Some((
        book.sheet_named(&doc.selection().sheet)?,
        doc.selection().active_cell,
    ))
}
/// Trace Precedents/Dependents arrows: document, sheet, the referenced cells, the formula cell.
#[allow(clippy::type_complexity)]
static TRACE_ARROWS: std::sync::Mutex<Vec<(u64, String, RangeAddr, CellAddr)>> =
    std::sync::Mutex::new(Vec::new());

/// Sheets of open documents showing formulas instead of results (Show Formulas).
static FORMULAS_SHOWN: std::sync::Mutex<std::collections::BTreeSet<(u64, String)>> =
    std::sync::Mutex::new(std::collections::BTreeSet::new());

fn grid_view(session: &Session) -> Option<grid::View<'_>> {
    let doc = session.active_document()?;
    let book = doc.content().as_any().downcast_ref::<Workbook>()?;
    let sheet = book.sheet_named(&doc.selection().sheet)?;
    let mode = vietcell_engine::cmd::filter_outline::view_mode(book, sheet);
    let pages: Vec<(RangeAddr, u32)> = if mode == "normal" {
        Vec::new()
    } else {
        session
            .locale()
            .and_then(|locale| {
                vietcell_engine::printing::paginate(book, sheet, &locale.locale, doc.date_system())
                    .ok()
            })
            .map(|layout| {
                layout
                    .pages
                    .iter()
                    .filter(|p| !p.notes_only)
                    .map(|p| (p.range, p.number))
                    .collect()
            })
            .unwrap_or_default()
    };
    Some(grid::View {
        pages,
        page_break_preview: mode == "pageBreakPreview",
        snapshot: doc.content_snapshot(),
        sheet,
        selection: doc.selection(),
        styles: &book.styles,
        theme: &book.theme,
        date_system: doc.date_system(),
        show_formulas: session.active_id().is_some_and(|id| {
            FORMULAS_SHOWN
                .lock()
                .is_ok_and(|shown| shown.contains(&(id.0, sheet.name().to_owned())))
        }),
        locale: session.locale().map(|selection| &selection.locale),
        charts: vietcell_engine::cmd::charts::charts_for_sheet(book, sheet.name()),
        sparklines: vietcell_engine::cmd::charts::sparklines_for_sheet(book, sheet.name()),
        objects: vietcell_engine::cmd::visual_objects::objects_for_sheet(book, sheet.name()),
        arrows: session.active_id().map_or_else(Vec::new, |id| {
            TRACE_ARROWS.lock().map_or_else(
                |_| Vec::new(),
                |all| {
                    all.iter()
                        .filter(|(doc, name, _, _)| *doc == id.0 && name == sheet.name())
                        .map(|(_, _, from, to)| (*from, *to))
                        .collect()
                },
            )
        }),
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

/// Whether `key` with `modifiers` asks for a stamp in a cell: `Some(false)` for today's date
/// (Ctrl+;), `Some(true)` for the time now (Ctrl+Shift+;, which some layouts send as Ctrl+:).
fn stamp_key(key: Key, modifiers: egui::Modifiers) -> Option<bool> {
    if !modifiers.command || modifiers.alt {
        return None;
    }
    match key {
        Key::Semicolon => Some(modifiers.shift),
        Key::Colon => Some(true),
        _ => None,
    }
}

/// Excel's Spelling dialog: one misspelt word at a time, with Change, Ignore and Add.
struct Spelling {
    issues: Vec<(vietcell_core::addr::CellAddr, String, Vec<String>)>,
    at: usize,
    ignored: std::collections::HashSet<String>,
    replacement: String,
    shown: Option<usize>,
}

impl Shell {
    fn open_spelling(&mut self) {
        if !self.commit() {
            return;
        }
        let Some(doc) = self.session.active_document() else {
            return;
        };
        let Some(book) = doc.content().as_any().downcast_ref::<Workbook>() else {
            return;
        };
        let selection = doc.selection();
        let Some(sheet) = book.sheet_named(&selection.sheet) else {
            return;
        };
        let range = selection
            .areas
            .first()
            .copied()
            .filter(|r| r.cell_count() > 1);
        let issues = vietcell_engine::cmd::spelling_a11y::spelling_issues(sheet, range, "", 500);
        self.spelling = Some(Spelling {
            issues,
            at: 0,
            ignored: std::collections::HashSet::new(),
            replacement: String::new(),
            shown: None,
        });
    }

    fn draw_spelling(&mut self, ctx: &egui::Context) {
        let Some(mut state) = self.spelling.take() else {
            return;
        };
        while state
            .issues
            .get(state.at)
            .is_some_and(|(_, word, _)| state.ignored.contains(word))
        {
            state.at += 1;
        }
        let current = state.issues.get(state.at).cloned();
        if let Some((cell, _, suggestions)) = &current
            && state.shown != Some(state.at)
        {
            state.shown = Some(state.at);
            state.replacement = suggestions.first().cloned().unwrap_or_default();
            self.execute(
                "selection.set",
                ParamValues::new().with("cell", vietcell_engine::cmd::ParamValue::Cell(*cell)),
            );
        }
        let mut open = true;
        let mut action: Option<&'static str> = None;
        egui::Window::new(t!(&self.catalogue, "Spelling"))
            .collapsible(false)
            .resizable(false)
            .default_width(380.0)
            .show(ctx, |ui| match &current {
                None => {
                    ui.label(if state.issues.is_empty() {
                        t!(&self.catalogue, "No spelling errors found on this sheet.")
                    } else {
                        t!(&self.catalogue, "The spelling check is complete.")
                    });
                    if ui.button("Đóng").clicked() {
                        open = false;
                    }
                }
                Some((cell, word, suggestions)) => {
                    let a1 = vietcell_core::addr::RangeAddr::new(*cell, *cell).to_a1();
                    ui.label(
                        t!(
                            &self.catalogue,
                            "Not in the dictionary (cell {a1}):",
                            a1 = a1
                        )
                        .text,
                    );
                    ui.label(egui::RichText::new(word).strong().size(16.0));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(t!(&self.catalogue, "Change to:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut state.replacement).desired_width(220.0),
                        );
                    });
                    ui.label("Gợi ý:");
                    egui::ScrollArea::vertical()
                        .max_height(120.0)
                        .show(ui, |ui| {
                            if suggestions.is_empty() {
                                ui.weak(t!(&self.catalogue, "(No suggestions)"));
                            }
                            for s in suggestions {
                                let picked = state.replacement == *s;
                                if ui.selectable_label(picked, s).clicked() {
                                    state.replacement = s.clone();
                                }
                            }
                        });
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        let can_change = !state.replacement.trim().is_empty();
                        if ui
                            .add_enabled(can_change, egui::Button::new("Đổi"))
                            .clicked()
                        {
                            action = Some("change");
                        }
                        if ui
                            .add_enabled(
                                can_change,
                                egui::Button::new(t!(&self.catalogue, "Change all")),
                            )
                            .clicked()
                        {
                            action = Some("changeAll");
                        }
                        if ui.button(t!(&self.catalogue, "Ignore")).clicked() {
                            action = Some("ignore");
                        }
                        if ui.button(t!(&self.catalogue, "Ignore all")).clicked() {
                            action = Some("ignoreAll");
                        }
                        if ui
                            .button(t!(&self.catalogue, "Add to dictionary"))
                            .clicked()
                        {
                            action = Some("add");
                        }
                        if ui.button("Đóng").clicked() {
                            open = false;
                        }
                    });
                    ui.weak(format!("Lỗi {} / {}", state.at + 1, state.issues.len()));
                }
            });
        if let (Some(action), Some((cell, word, _))) = (action, current) {
            use vietcell_engine::cmd::ParamValue;

            match action {
                "change" | "changeAll" => {
                    let all = action == "changeAll";
                    if self.execute(
                        "review.changeSpelling",
                        ParamValues::new()
                            .with("cell", ParamValue::Cell(cell))
                            .with("from", ParamValue::Text(word.clone()))
                            .with("to", ParamValue::Text(state.replacement.trim().to_owned()))
                            .with("all", ParamValue::Logical(all)),
                    ) {
                        self.sync_editor();
                    }
                    if all {
                        state.ignored.insert(word);
                    }
                }
                "ignoreAll" => {
                    state.ignored.insert(word);
                }
                "add" => {
                    self.execute(
                        "review.addToDictionary",
                        ParamValues::new().with("word", ParamValue::Text(word.clone())),
                    );
                    state.ignored.insert(word);
                }
                _ => {}
            }
            state.at += 1;
        }
        if open {
            self.spelling = Some(state);
        }
    }
}
