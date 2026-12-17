//! Independent scenario tests for `add-go-to-special`, written from the approved proposal and the
//! `engine/editing-operations` delta only, before any implementation existed.
//!
//! The dialog's target field is found by the translated label of `edit.goTo`'s target parameter,
//! read from the registry, so these tests assume the dialog labels its field the way every other
//! command dialog does.

use crate::support::harness_over;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use std::collections::BTreeSet;
use vietcell_core::addr::CellAddr;
use vietcell_engine::{
    Session,
    cmd::{self, ParamKind, ParamValue, ParamValues},
    session::Selection,
};
use vietcell_i18n::Catalogue;
use vietcell_ui::Shell;

fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}

/// Run a setup command from `name=value` text and insist it completed.
fn setup(session: &mut Session, id: &str, pairs: &[(&str, &str)]) {
    let schema = session.registry().find(id).unwrap().params;
    let params = ParamValues::from_text(schema, pairs.iter().copied()).unwrap();
    let outcome = session.execute(id, params);
    assert!(
        outcome.outcome.is_complete(),
        "setup step {id} {pairs:?} failed: {:?}",
        outcome.outcome
    );
}

fn put(session: &mut Session, address: &str, text: &str) {
    let outcome = session.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(address.parse().unwrap()))
            .with("text", ParamValue::Text(text.to_owned())),
    );
    assert!(outcome.outcome.is_complete(), "{address}: {outcome:?}");
}

fn new_session() -> Session {
    let mut session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    assert!(
        session
            .execute("file.new", ParamValues::new())
            .outcome
            .is_complete()
    );
    session
}

fn harness(session: Session) -> Harness<'static, Shell> {
    let mut h = harness_over(Shell::from_session(
        session,
        Catalogue::vietnamese().unwrap(),
    ));
    h.set_size(egui::vec2(1440.0, 900.0));
    h.run();
    h
}

fn selection(h: &Harness<'static, Shell>) -> Selection {
    h.state()
        .session()
        .active_document()
        .unwrap()
        .selection()
        .clone()
}

fn selected_cells(selection: &Selection) -> BTreeSet<String> {
    if selection.areas.is_empty() {
        return BTreeSet::from([selection.active_cell.to_a1()]);
    }
    let mut cells = BTreeSet::new();
    for area in &selection.areas {
        assert!(area.cell_count() <= 100_000, "{}", area.to_a1());
        for row in area.top_row()..=area.bottom_row() {
            for column in area.left_column()..=area.right_column() {
                cells.insert(CellAddr::new(row, column).unwrap().to_a1());
            }
        }
    }
    cells
}

/// The translated label of the field where the user types the go-to target: `edit.goTo`'s
/// `reference` parameter, or failing that its only text parameter.
fn target_field() -> String {
    let registry = cmd::workbook::registry().unwrap();
    let Some(spec) = registry.find("edit.goTo") else {
        panic!("edit.goTo is not registered yet, so there is no go-to dialog to fill in");
    };
    let param = spec
        .params
        .iter()
        .find(|p| p.name == "reference")
        .or_else(|| {
            let text: Vec<_> = spec
                .params
                .iter()
                .filter(|p| p.kind == ParamKind::Text)
                .collect();
            (text.len() == 1).then(|| text[0])
        })
        .expect("edit.goTo has a single target parameter");
    label(param.label)
}

/// Type the target into the go-to dialog and confirm it.
fn type_target_and_confirm(h: &mut Harness<'static, Shell>, target: &str) {
    let field = target_field();
    assert!(
        h.query_by_role_and_label(egui::Role::TextInput, &field)
            .is_some(),
        "the shortcut did not open a dialog with the {field:?} field"
    );
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.key_press(egui::Key::Backspace);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .type_text(target);
    h.run();
    confirm(h);
}

/// Confirm the open dialog: its Apply button when it has one, otherwise Enter.
fn confirm(h: &mut Harness<'static, Shell>) {
    let apply = label("Apply");
    if h.query_by_role_and_label(egui::Role::Button, &apply)
        .is_some()
    {
        h.get_by_role_and_label(egui::Role::Button, &apply).focus();
        h.run();
    }
    h.key_press(egui::Key::Enter);
    h.run();
    h.run();
}

/// Scenario: Đi tới tên vùng trên trang tính khác.
#[test]
fn ctrl_g_goes_to_a_name_on_another_sheet() {
    let mut session = new_session();
    setup(
        &mut session,
        "sheet.rename",
        &[("sheet", "Trang 1"), ("name", "Dữ liệu")],
    );
    setup(&mut session, "sheet.add", &[("name", "Tổng hợp")]);
    setup(&mut session, "sheet.activate", &[("sheet", "Dữ liệu")]);
    setup(
        &mut session,
        "formula.defineName",
        &[
            ("name", "DoanhThu"),
            ("definition", "='Tổng hợp'!$B$2:$B$13"),
        ],
    );
    let mut h = harness(session);
    assert_eq!(selection(&h).sheet, "Dữ liệu");

    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::G);
    h.run();
    type_target_and_confirm(&mut h, "DoanhThu");

    let after = selection(&h);
    assert_eq!(
        after.sheet, "Tổng hợp",
        "the name's sheet must be activated"
    );
    let expected: BTreeSet<String> = (2..=13).map(|row| format!("B{row}")).collect();
    assert_eq!(selected_cells(&after), expected);
}

/// Scenario: Đi tới ô bằng F5. The grid must scroll so the cell is drawn.
#[test]
fn f5_goes_to_x200_and_scrolls_the_grid_to_it() {
    let mut h = harness(new_session());
    let cell = label("Cell {address}").replace("{address}", "X200");
    assert!(
        h.query_by_role_and_label(egui::Role::Cell, &cell).is_none(),
        "X200 is already drawn before going there, so this test would prove nothing"
    );
    assert!(h.state().grid_state().rendered_row_height(200).is_none());

    h.key_press(egui::Key::F5);
    h.run();
    type_target_and_confirm(&mut h, "X200");

    assert_eq!(selection(&h).active_cell.to_a1(), "X200");
    assert!(
        h.state().grid_state().rendered_row_height(200).is_some(),
        "row 200 is not drawn, so the grid did not scroll to the cell"
    );
    assert!(
        h.query_by_role_and_label(egui::Role::Cell, &cell).is_some(),
        "the grid does not show {cell}, so it did not scroll to it"
    );
}

/// Scenario: Đích không tồn tại, through the dialog.
#[test]
fn ctrl_g_to_an_unknown_name_keeps_the_selection_and_reports_it() {
    let mut session = new_session();
    put(&mut session, "A1", "1");
    setup(
        &mut session,
        "selection.set",
        &[("cell", "B2"), ("range", "B2:C3")],
    );
    let mut h = harness(session);
    let before = selection(&h);

    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::G);
    h.run();
    type_target_and_confirm(&mut h, "KhongCo");

    assert_eq!(selection(&h), before, "the selection must not move");
    let outcome = h
        .state()
        .last_outcome()
        .expect("the go-to attempt must be reported");
    assert!(
        !outcome.outcome.is_complete(),
        "going to an undefined name must be refused: {:?}",
        outcome.outcome
    );
}

/// Scenario: Chọn mọi ô trống trong bảng, from the Home tab's Find & Select group (the proposal
/// names the "Đi tới mục đặc biệt..." button; the delta names the "Ô trống" choice).
#[test]
fn home_go_to_special_blanks_selects_exactly_a3_and_b2() {
    let mut session = new_session();
    for (address, text) in [
        ("A1", "Họ tên"),
        ("B1", "Điểm"),
        ("A2", "An"),
        ("B3", "7"),
        ("A4", "Bình"),
        ("B4", "8"),
    ] {
        put(&mut session, address, text);
    }
    setup(
        &mut session,
        "selection.set",
        &[("cell", "A1"), ("range", "A1:B4")],
    );
    let mut h = harness(session);

    let button = "Đi tới mục đặc biệt";
    let found = h
        .query_all_by_label_contains(button)
        .any(|node| node.accesskit_node().role() == egui::Role::Button);
    assert!(found, "the Home tab has no {button:?} button");
    h.query_all_by_label_contains(button)
        .find(|node| node.accesskit_node().role() == egui::Role::Button)
        .unwrap()
        .scroll_to_me();
    h.run();
    h.query_all_by_label_contains(button)
        .find(|node| node.accesskit_node().role() == egui::Role::Button)
        .unwrap()
        .focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();

    // "Ô trống" is either shown directly or behind the kind picker.
    let blanks = "Ô trống";
    if h.query_by_label(blanks).is_none() {
        let registry = cmd::workbook::registry().unwrap();
        let kind = registry
            .find("edit.goToSpecial")
            .expect("edit.goToSpecial is registered")
            .params
            .iter()
            .find(|p| p.name == "kind")
            .expect("edit.goToSpecial takes a kind");
        h.get_by_role_and_label(egui::Role::ComboBox, &label(kind.label))
            .click();
        h.run();
    }
    h.query_all_by_label(blanks)
        .find(|node| node.accesskit_node().role() != egui::Role::ComboBox)
        .expect("the dialog offers Ô trống")
        .click();
    h.run();
    confirm(&mut h);

    let expected: BTreeSet<String> = ["A3", "B2"].into_iter().map(str::to_owned).collect();
    assert_eq!(selected_cells(&selection(&h)), expected);
}
