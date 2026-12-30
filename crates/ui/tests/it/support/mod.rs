//! Construction and input for the interface tests.

use egui_kittest::Harness;
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;
use vietcell_ui::Shell;

/// A shell over a real session holding one empty workbook, as the application starts.
pub fn shell() -> Shell {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("the workbook registry must build: {e}"),
    };
    let mut session = match Session::new(registry) {
        Ok(session) => session,
        Err(e) => unreachable!("a session over that registry must open: {e}"),
    };
    session.execute("file.new", ParamValues::new());
    let catalogue = match Catalogue::vietnamese() {
        Ok(catalogue) => catalogue,
        Err(e) => unreachable!("the Vietnamese catalogue must load: {e}"),
    };
    Shell::from_session(session, catalogue)
}

/// A shell whose workbook already holds `text` at `address`, set through the command layer.
pub fn shell_with(address: &str, text: &str) -> Shell {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("the workbook registry must build: {e}"),
    };
    let mut session = match Session::new(registry) {
        Ok(session) => session,
        Err(e) => unreachable!("a session over that registry must open: {e}"),
    };
    session.execute("file.new", ParamValues::new());
    let cell: CellAddr = match address.parse() {
        Ok(cell) => cell,
        Err(e) => unreachable!("`{address}` must parse: {e}"),
    };
    let outcome = session.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", vietcell_engine::cmd::ParamValue::Cell(cell))
            .with(
                "text",
                vietcell_engine::cmd::ParamValue::Text(text.to_owned()),
            ),
    );
    assert!(
        outcome.outcome.is_complete(),
        "setting {address} must succeed for the test to mean anything: {:?}",
        outcome.outcome,
    );
    let catalogue = match Catalogue::vietnamese() {
        Ok(catalogue) => catalogue,
        Err(e) => unreachable!("the Vietnamese catalogue must load: {e}"),
    };
    Shell::from_session(session, catalogue)
}

/// A shell over a real session holding one empty workbook, with `hook` installed as the
/// formula-drafting assistant -- a fixture, never the real network-calling one, so these tests
/// never touch a network. The disclosure gate still applies: `type_and_request_draft` confirms
/// it the first time, exactly as a person pressing Tab for the first time this session would.
pub fn shell_with_assist_hook(
    hook: std::sync::Arc<dyn vietcell_engine::assist_hook::FormulaDraftHook>,
) -> Shell {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("the workbook registry must build: {e}"),
    };
    let mut session = match Session::new(registry) {
        Ok(session) => session,
        Err(e) => unreachable!("a session over that registry must open: {e}"),
    };
    session.execute("file.new", ParamValues::new());
    let session = session.with_assist_hook(hook);
    let catalogue = match Catalogue::vietnamese() {
        Ok(catalogue) => catalogue,
        Err(e) => unreachable!("the Vietnamese catalogue must load: {e}"),
    };
    Shell::from_session(session, catalogue)
}

/// A shell with a fixture `AssistConnectHook` installed, same reasoning as
/// [`shell_with_assist_hook`]: a test proves the ribbon reaches `assist.connect` without ever
/// validating a credential against a real network.
pub fn shell_with_assist_connect_hook(
    hook: std::sync::Arc<dyn vietcell_engine::assist_hook::AssistConnectHook>,
) -> Shell {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("the workbook registry must build: {e}"),
    };
    let mut session = match Session::new(registry) {
        Ok(session) => session,
        Err(e) => unreachable!("a session over that registry must open: {e}"),
    };
    session.execute("file.new", ParamValues::new());
    let session = session.with_assist_connect_hook(hook);
    let catalogue = match Catalogue::vietnamese() {
        Ok(catalogue) => catalogue,
        Err(e) => unreachable!("the Vietnamese catalogue must load: {e}"),
    };
    Shell::from_session(session, catalogue)
}

/// Type `=<description>` into the selected cell and press Tab, the way a person asks the
/// assistant for a draft. The first Tab of a session shows the consent disclosure; this helper
/// confirms it, exactly as the person it mimics would click "Gửi" (Send) the first time.
pub fn type_and_request_draft(harness: &mut Harness<'static, Shell>, description: &str) {
    use egui_kittest::kittest::Queryable;

    harness.event(egui::Event::Text(format!("={description}")));
    harness.run();
    harness.key_press(egui::Key::Tab);
    harness.run();
    harness.get_by_label("Gửi").click();
    harness.run();
}

/// The interface over a given shell, laid out once, with the fonts and tokens installed.
pub fn harness_over(shell: Shell) -> Harness<'static, Shell> {
    let mut installed = false;
    let mut harness = Harness::new_ui_state(
        move |ui, shell: &mut Shell| {
            if !installed {
                vietcell_ui::fonts::install(ui.ctx());
                vietcell_ui::theme::install(ui.ctx());
                installed = true;
            }
            shell.show(ui);
        },
        shell,
    );
    harness.set_size(egui::vec2(1000.0, 700.0));
    harness.run();
    harness
}

/// The interface, built and laid out once, with VietCell's own fonts and tokens installed.
///
/// The harness lays out a frame while it is being constructed, and the shell's title is drawn in
/// the semibold family, so the fonts have to be in place before that first frame rather than
/// after it. Installing from inside the closure is what guarantees the ordering.
pub fn harness() -> Harness<'static, Shell> {
    let mut installed = false;
    let mut harness = Harness::new_ui_state(
        move |ui, shell: &mut Shell| {
            if !installed {
                vietcell_ui::fonts::install(ui.ctx());
                vietcell_ui::theme::install(ui.ctx());
                installed = true;
            }
            shell.show(ui);
        },
        shell(),
    );
    harness.set_size(egui::vec2(1000.0, 700.0));
    harness.run();
    harness
}

/// Type text into the selected cell and commit it, the way a person does: the characters arrive
/// as text, the editor takes focus, and Enter commits through the command layer.
pub fn type_and_commit(harness: &mut Harness<'static, Shell>, text: &str) {
    harness.event(egui::Event::Text(text.to_owned()));
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
}

/// The cell the document considers selected.
pub fn active_cell(shell: &Shell) -> CellAddr {
    match shell.session().active_document() {
        Some(document) => document.selection().active_cell,
        None => unreachable!("the shell opens a document"),
    }
}

/// The cached value of a cell on the first sheet.
pub fn value_at(shell: &Shell, address: &str) -> Value {
    let cell: CellAddr = match address.parse() {
        Ok(cell) => cell,
        Err(e) => unreachable!("`{address}` must parse: {e}"),
    };
    let document = match shell.session().active_document() {
        Some(document) => document,
        None => unreachable!("the shell opens a document"),
    };
    let book: &Workbook = match document.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("the active document holds a workbook"),
    };
    book.sheets()[0].cells.get(cell).cached_value().clone()
}

/// Opens a ribbon drop-down by its accessible name and picks one of its entries, as a person
/// does with the Excel-style ribbon, where many commands sit behind a menu button.
pub fn choose(harness: &mut Harness<'static, Shell>, menu: &str, item: &str) {
    use egui_kittest::kittest::Queryable;
    // A narrow window scrolls the ribbon's groups sideways, so bring the button into view first.
    harness.get_by_label(menu).scroll_to_me();
    harness.run();
    harness.get_by_label(menu).click();
    harness.run();
    harness.get_by_label(item).click();
    harness.run();
}
