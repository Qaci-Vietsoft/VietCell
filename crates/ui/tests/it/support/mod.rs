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
