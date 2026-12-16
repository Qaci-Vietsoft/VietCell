//! A Table's header row draws a filter arrow on each column, the same affordance Excel and
//! Google Sheets give every table automatically. Clicking it opens a menu that can sort the
//! table by that column -- directly from the grid, not only through a ribbon dialog typed as
//! comma-separated text.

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

/// A shell with a small table (header + three rows of names) already created.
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
fn the_header_row_draws_a_filter_arrow_per_column() {
    let h = harness_with_table();
    assert!(
        h.query_by_role_and_label(egui::Role::Button, "Lọc cột A")
            .is_some(),
        "the table's one column must have a filter arrow",
    );
}

#[test]
fn clicking_the_filter_arrow_and_sort_a_to_z_sorts_the_table_body() {
    let mut h = harness_with_table();
    assert_eq!(
        value_at(&h, "A2"),
        Value::text("Trần"),
        "unsorted order, as typed"
    );

    h.get_by_role_and_label(egui::Role::Button, "Lọc cột A")
        .click();
    h.run();
    h.get_by_label("Sắp xếp A -> Z").click();
    h.run();

    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome(),
    );
    assert_eq!(
        value_at(&h, "A2"),
        Value::text("An"),
        "sorted: An, Bình, Trần"
    );
    assert_eq!(value_at(&h, "A3"), Value::text("Bình"));
    assert_eq!(value_at(&h, "A4"), Value::text("Trần"));
}
