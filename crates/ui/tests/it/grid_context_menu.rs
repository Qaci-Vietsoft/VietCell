//! Right-clicking a cell opens Excel's own cell context menu (cut/copy/paste, clear contents,
//! insert/delete row and column), reusing the commands already bound to the ribbon.

use egui_kittest::{Harness, kittest::Queryable};
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;
use vietcell_ui::Shell;

fn cell(text: &str) -> CellAddr {
    text.parse().unwrap()
}

fn put(session: &mut Session, address: &str, text: &str) {
    let outcome = session.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.to_owned())),
    );
    assert!(
        outcome.outcome.is_complete(),
        "{address}: {:?}",
        outcome.outcome
    );
}

fn harness() -> Harness<'static, Shell> {
    let registry = cmd::workbook::registry().unwrap();
    let mut session = Session::new(registry).unwrap();
    session.execute("file.new", ParamValues::new());
    put(&mut session, "A1", "Một");
    put(&mut session, "A2", "Hai");
    put(&mut session, "A3", "Ba");

    let catalogue = Catalogue::vietnamese().unwrap();
    let mut installed = false;
    let mut h = Harness::new_ui_state(
        move |ui, shell: &mut Shell| {
            if !installed {
                vietcell_ui::fonts::install(ui.ctx());
                vietcell_ui::theme::install(ui.ctx());
                installed = true;
            }
            shell.show(ui);
        },
        Shell::from_session(session, catalogue),
    );
    h.set_size(egui::vec2(1000.0, 700.0));
    h.run();
    h
}

fn value_at(h: &Harness<'static, Shell>, address: &str) -> Value {
    let d = h.state().session().active_document().unwrap();
    let b: &Workbook = d.content().as_any().downcast_ref().unwrap();
    b.sheets()[0]
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

#[test]
fn right_clicking_a_cell_opens_a_menu_with_insert_and_delete_row() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Cell, "Ô A2")
        .click_secondary();
    h.run();
    assert!(
        h.query_by_label("Chèn hàng").is_some(),
        "context menu must offer Insert row"
    );
    assert!(
        h.query_by_label("Xoá hàng").is_some(),
        "context menu must offer Delete row"
    );
    assert!(
        h.query_by_label("Xoá nội dung").is_some(),
        "context menu must offer Clear contents"
    );
}

#[test]
fn insert_row_from_the_context_menu_shifts_data_down() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Cell, "Ô A2")
        .click_secondary();
    h.run();
    h.get_by_label("Chèn hàng").click();
    h.run();

    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome(),
    );
    assert_eq!(
        value_at(&h, "A1"),
        Value::text("Một"),
        "row above stays put"
    );
    assert_eq!(
        value_at(&h, "A2"),
        Value::Blank,
        "a new blank row is inserted at the click point"
    );
    assert_eq!(
        value_at(&h, "A3"),
        Value::text("Hai"),
        "Hai shifts down to make room"
    );
    assert_eq!(value_at(&h, "A4"), Value::text("Ba"));
}

#[test]
fn clear_contents_from_the_context_menu_blanks_the_selected_cell() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Cell, "Ô A2")
        .click_secondary();
    h.run();
    h.get_by_label("Xoá nội dung").click();
    h.run();

    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome(),
    );
    assert_eq!(value_at(&h, "A2"), Value::Blank);
    assert_eq!(
        value_at(&h, "A1"),
        Value::text("Một"),
        "other cells are untouched"
    );
}
