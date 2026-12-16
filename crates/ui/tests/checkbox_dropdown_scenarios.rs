#![cfg(test)]
//! Independent QA scenario tests for `add-checkbox-and-dropdown`.

use egui::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, sheet::Sheet};
use vietcell_ui::Shell;

fn new_session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut session = match Session::new(registry) {
        Ok(session) => session,
        Err(e) => unreachable!("session must open: {e}"),
    };
    session.execute("file.new", ParamValues::new());
    session
}

fn new_shell(session: Session) -> Shell {
    let catalogue = match Catalogue::vietnamese() {
        Ok(catalogue) => catalogue,
        Err(e) => unreachable!("Vietnamese catalogue must load: {e}"),
    };
    Shell::from_session(session, catalogue)
}

fn harness_over(shell: Shell) -> Harness<'static, Shell> {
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

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} must succeed: {o:?}");
}

fn put(s: &mut Session, address: &str, text: &str) {
    run_ok(
        s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
}

fn first_sheet(s: &Session) -> &Sheet {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    let book: &Workbook = match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be Workbook"),
    };
    match book.sheets().first() {
        Some(sheet) => sheet,
        None => unreachable!("workbook must have at least one sheet"),
    }
}

fn value_at(s: &Session, address: &str) -> Value {
    first_sheet(s)
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

fn undo_len(s: &Session) -> usize {
    match s.active_document() {
        Some(doc) => doc.history().undo_len(),
        None => unreachable!("active document must exist"),
    }
}

/// Scenario: Insert checkbox on empty and populated cells
#[test]
fn scenario_insert_checkbox_on_empty_and_populated_cells() {
    let mut s = new_session();
    put(&mut s, "B3", "TRUE");

    let before = match s.active_document() {
        Some(doc) => doc.content_snapshot(),
        None => unreachable!("active document must exist"),
    };

    run_ok(
        &mut s,
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell("B2")))
            .with("range", ParamValue::Text("B2:B3".into())),
    );
    run_ok(
        &mut s,
        "insert.checkbox",
        ParamValues::new().with("range", ParamValue::Text("B2:B3".into())),
    );

    assert_eq!(
        value_at(&s, "B2"),
        Value::Logical(false),
        "empty cell B2 converted to checkbox must default to FALSE"
    );
    assert_eq!(
        value_at(&s, "B3"),
        Value::Logical(true),
        "populated cell B3 must retain TRUE"
    );

    run_ok(&mut s, "history.undo", ParamValues::new());
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(
        before.same_content(current),
        "one undo step must restore state before inserting checkboxes"
    );
}

/// Scenario: Toggle checkbox updates value and recalculates formulas
#[test]
fn scenario_toggle_checkbox_updates_value_and_recalculates_formulas() {
    let mut s = new_session();
    run_ok(
        &mut s,
        "insert.checkbox",
        ParamValues::new().with("range", ParamValue::Text("B2:B2".into())),
    );
    put(&mut s, "C2", "=IF(B2;\"Đạt\";\"Chưa đạt\")");
    assert_eq!(value_at(&s, "B2"), Value::Logical(false));
    assert_eq!(value_at(&s, "C2"), Value::Text("Chưa đạt".into()));

    run_ok(
        &mut s,
        "cell.toggleCheckbox",
        ParamValues::new().with("cell", ParamValue::Cell(cell("B2"))),
    );
    assert_eq!(value_at(&s, "B2"), Value::Logical(true));
    assert_eq!(value_at(&s, "C2"), Value::Text("Đạt".into()));

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(value_at(&s, "B2"), Value::Logical(false));
    assert_eq!(value_at(&s, "C2"), Value::Text("Chưa đạt".into()));
}

/// Scenario: Checkbox on formula cell refuses direct toggle overwrite
#[test]
fn scenario_checkbox_on_formula_cell_refuses_direct_toggle_overwrite() {
    let mut s = new_session();
    put(&mut s, "A2", "5");
    put(&mut s, "B2", "=A2>0");
    run_ok(
        &mut s,
        "insert.checkbox",
        ParamValues::new().with("range", ParamValue::Text("B2:B2".into())),
    );

    let before_doc = match s.active_document() {
        Some(doc) => doc.content_snapshot(),
        None => unreachable!("active document must exist"),
    };

    let outcome = s.execute(
        "cell.toggleCheckbox",
        ParamValues::new().with("cell", ParamValue::Cell(cell("B2"))),
    );
    assert!(
        !outcome.outcome.is_complete(),
        "toggling a formula checkbox cell must be refused"
    );
    let reason = format!("{:?}", outcome.outcome);
    assert!(
        !reason.trim().is_empty(),
        "refusal must include a Vietnamese message, got {reason:?}"
    );

    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(
        before_doc.same_content(current),
        "formula cell B2 must not be overwritten"
    );
}

/// Scenario: Clicking a checkbox cell toggles state via command layer
#[test]
fn scenario_clicking_a_checkbox_cell_toggles_state_via_command_layer() {
    let mut s = new_session();
    run_ok(
        &mut s,
        "insert.checkbox",
        ParamValues::new().with("range", ParamValue::Text("B2:B2".into())),
    );
    let undo_before = undo_len(&s);

    let mut h = harness_over(new_shell(s));
    let checkbox = h.get_by_role(Role::CheckBox);
    checkbox.click();
    h.run();

    assert_eq!(
        value_at(h.state().session(), "B2"),
        Value::Logical(true),
        "clicking checkbox B2 must toggle value to TRUE"
    );
    assert_eq!(
        undo_len(h.state().session()),
        undo_before + 1,
        "toggling checkbox must record 1 undo step"
    );
    let open_editors = h
        .query_all(egui_kittest::kittest::by())
        .filter(|node| {
            let n = node.accesskit_node();
            matches!(n.role(), Role::TextInput | Role::MultilineTextInput) && !n.is_read_only()
        })
        .count();
    assert!(
        open_editors <= 1,
        "clicking a checkbox cell must not open an in-place text editor"
    );
}

/// Scenario: Selecting an item from a list dropdown writes Vietnamese text
#[test]
fn scenario_selecting_an_item_from_a_list_dropdown_writes_vietnamese_text() {
    let mut s = new_session();
    run_ok(
        &mut s,
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell("D2"))),
    );
    run_ok(
        &mut s,
        "data.validation",
        ParamValues::new()
            .with("range", ParamValue::Text("D2:D2".into()))
            .with("kind", ParamValue::Choice("list".into()))
            .with("items", ParamValue::Text("Giỏi,Khá,Trung bình".into())),
    );

    let mut h = harness_over(new_shell(s));
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
    h.run();
    h.get_by_label("Giỏi").click();
    h.run();

    assert_eq!(
        value_at(h.state().session(), "D2"),
        Value::Text("Giỏi".into()),
        "selecting item from dropdown must write Vietnamese text to D2"
    );

    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(
        value_at(h.state().session(), "D2"),
        Value::Blank,
        "one undo step must restore D2"
    );
}

/// Scenario: Invalid manual entry on blocking list rule is rejected in Vietnamese
#[test]
fn scenario_invalid_manual_entry_on_blocking_list_rule_is_rejected_in_vietnamese() {
    let mut s = new_session();
    run_ok(
        &mut s,
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell("D2"))),
    );
    run_ok(
        &mut s,
        "data.validation",
        ParamValues::new()
            .with("range", ParamValue::Text("D2:D2".into()))
            .with("kind", ParamValue::Choice("list".into()))
            .with("items", ParamValue::Text("Giỏi,Khá".into()))
            .with("mode", ParamValue::Choice("stop".into())),
    );
    put(&mut s, "D2", "Giỏi");

    let mut h = harness_over(new_shell(s));
    h.event(egui::Event::Text("Không hợp lệ".to_owned()));
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();

    assert_eq!(
        value_at(h.state().session(), "D2"),
        Value::Text("Giỏi".into()),
        "invalid manual entry must be rejected and preserve previous value"
    );
}
