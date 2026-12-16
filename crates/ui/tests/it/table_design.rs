use crate::support::{harness, type_and_commit};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, table::Table};
use vietcell_ui::Shell;
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}
fn click(h: &mut Harness<'static, Shell>, key: &str) {
    h.get_by_label(&label(key)).click();
    h.run();
}
fn click_cell(h: &mut Harness<'static, Shell>, address: &str) {
    h.get_by_label(&format!("Ô {address}")).click();
    h.run();
}
fn table0(h: &Harness<'static, Shell>) -> Table {
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    b.sheets()[0].tables[0].clone()
}
fn open_table_design_tab(h: &mut Harness<'static, Shell>) {
    h.set_size(egui::vec2(1920.0, 900.0));
    h.get_by_role_and_label(egui::Role::Tab, &label("Table design"))
        .click();
    h.run();
}
/// A 2x2 table (headers "Lớp"/"Điểm", one data row) with the active cell left inside it, so
/// every table.* command resolves it without a `table` argument.
fn table_harness() -> Harness<'static, Shell> {
    let mut h = harness();
    type_and_commit(&mut h, "Lớp");
    click_cell(&mut h, "B1");
    type_and_commit(&mut h, "Điểm");
    click_cell(&mut h, "A2");
    type_and_commit(&mut h, "10A1");
    click_cell(&mut h, "B2");
    type_and_commit(&mut h, "8");
    click_cell(&mut h, "A1");
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    h.set_size(egui::vec2(1920.0, 900.0));
    h.get_by_role_and_label(egui::Role::Tab, &label("Insert"))
        .click();
    h.run();
    click(&mut h, "Table");
    click_cell(&mut h, "A1");
    open_table_design_tab(&mut h);
    h
}
#[test]
fn reaches_table_header_row() {
    let mut h = table_harness();
    assert!(table0(&h).header_row);
    click(&mut h, "Header row");
    assert!(!table0(&h).header_row);
}
#[test]
fn reaches_table_total_row() {
    let mut h = table_harness();
    assert!(!table0(&h).totals_row);
    click(&mut h, "Total row");
    assert!(table0(&h).totals_row);
}
#[test]
fn reaches_table_first_column() {
    let mut h = table_harness();
    assert!(!table0(&h).style.show_first_column);
    click(&mut h, "First column");
    assert!(table0(&h).style.show_first_column);
}
#[test]
fn reaches_table_last_column() {
    let mut h = table_harness();
    assert!(!table0(&h).style.show_last_column);
    click(&mut h, "Last column");
    assert!(table0(&h).style.show_last_column);
}
#[test]
fn reaches_table_banded_rows() {
    let mut h = table_harness();
    assert!(table0(&h).style.show_row_stripes);
    click(&mut h, "Banded rows");
    assert!(!table0(&h).style.show_row_stripes);
}
#[test]
fn reaches_table_banded_columns() {
    let mut h = table_harness();
    assert!(!table0(&h).style.show_column_stripes);
    click(&mut h, "Banded columns");
    assert!(table0(&h).style.show_column_stripes);
}
#[test]
fn reaches_table_style() {
    let mut h = table_harness();
    click(&mut h, "Table style");
    h.get_by_label("Cam (Medium 3)").click();
    h.run();
    assert_eq!(table0(&h).style.name, "TableStyleMedium3");
}
#[test]
fn reaches_table_rename() {
    let mut h = table_harness();
    click(&mut h, "Rename table");
    let new_name = label("New table name");
    h.get_by_role_and_label(egui::Role::TextInput, &new_name)
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &new_name)
        .type_text("BangDiem");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    assert_eq!(table0(&h).name, "BangDiem");
}
#[test]
fn reaches_table_resize() {
    let mut h = table_harness();
    click_cell(&mut h, "A3");
    type_and_commit(&mut h, "10A2");
    click_cell(&mut h, "A1");
    open_table_design_tab(&mut h);
    click(&mut h, "Resize table");
    let range_field = label("New table range");
    h.get_by_role_and_label(egui::Role::TextInput, &range_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &range_field)
        .type_text("A1:B3");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    assert_eq!(table0(&h).range.to_string(), "A1:B3");
}
#[test]
fn reaches_table_convert_to_range() {
    let mut h = table_harness();
    click(&mut h, "Convert to range");
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    assert!(b.sheets()[0].tables.is_empty());
}
#[test]
fn reaches_table_total_function() {
    let mut h = table_harness();
    click(&mut h, "Total row");
    click(&mut h, "Total function");
    h.get_by_label("Tuỳ chỉnh...").click();
    h.run();
    let column_field = label("Column name");
    h.get_by_role_and_label(egui::Role::TextInput, &column_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &column_field)
        .type_text("Điểm");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    assert!(
        table0(&h)
            .columns
            .iter()
            .any(|c| c.name == "Điểm" && c.totals_formula.is_some()),
        "{:?}",
        table0(&h)
    );
}
