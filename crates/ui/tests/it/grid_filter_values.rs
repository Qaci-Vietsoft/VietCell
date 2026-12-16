//! A table's filter arrow menu offers Excel's checkbox value list, not only sort/clear: each
//! distinct value in the column is individually includable or excludable.

use egui_kittest::{Harness, kittest::Queryable};
use vietcell_core::addr::CellAddr;
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, lines::Hidden};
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

fn harness_with_table() -> Harness<'static, Shell> {
    let registry = cmd::workbook::registry().unwrap();
    let mut session = Session::new(registry).unwrap();
    session.execute("file.new", ParamValues::new());
    put(&mut session, "A1", "Tên");
    put(&mut session, "A2", "Trần");
    put(&mut session, "A3", "An");
    put(&mut session, "A4", "Bình");
    let outcome = session.execute(
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell("A1")))
            .with("range", ParamValue::Text("A1:A4".to_owned())),
    );
    assert!(outcome.outcome.is_complete());
    let outcome = session.execute("insert.table", ParamValues::new());
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);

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

fn row_hidden(h: &Harness<'static, Shell>, row: u32) -> bool {
    let d = h.state().session().active_document().unwrap();
    let b: &Workbook = d.content().as_any().downcast_ref().unwrap();
    b.sheets()[0].lines.rows.get(row).hidden == Hidden::ByFilter
}

#[test]
fn filter_arrow_menu_lists_each_distinct_value_as_a_checkbox() {
    let mut h = harness_with_table();
    h.get_by_role_and_label(egui::Role::Button, "Lọc cột A")
        .click();
    h.run();
    assert!(
        h.query_by_label("An").is_some(),
        "distinct value \"An\" must be listed"
    );
    assert!(
        h.query_by_label("Bình").is_some(),
        "distinct value \"Bình\" must be listed"
    );
    assert!(
        h.query_by_label("Trần").is_some(),
        "distinct value \"Trần\" must be listed"
    );
    assert!(
        h.query_by_label("(Chọn tất cả)").is_some(),
        "a select-all toggle must be offered"
    );
}

#[test]
fn unchecking_a_value_then_confirming_hides_only_its_rows() {
    let mut h = harness_with_table();
    h.get_by_role_and_label(egui::Role::Button, "Lọc cột A")
        .click();
    h.run();
    h.get_by_label("Trần").click();
    h.run();
    h.get_by_label("Đồng ý").click();
    h.run();

    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome(),
    );
    assert!(
        row_hidden(&h, 2),
        "Trần's row (A2) must be hidden once unchecked"
    );
    assert!(!row_hidden(&h, 3), "An's row (A3) must stay visible");
    assert!(!row_hidden(&h, 4), "Bình's row (A4) must stay visible");
}

#[test]
fn cancel_leaves_the_filter_unchanged() {
    let mut h = harness_with_table();
    h.get_by_role_and_label(egui::Role::Button, "Lọc cột A")
        .click();
    h.run();
    h.get_by_label("Trần").click();
    h.run();
    h.get_by_label("Huỷ").click();
    h.run();

    assert!(
        !row_hidden(&h, 2),
        "cancel must not apply the in-progress uncheck"
    );
}
