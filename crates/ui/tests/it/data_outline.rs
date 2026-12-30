use crate::support::{harness, type_and_commit};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;
use vietcell_ui::Shell;
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}
fn open_data_tab(h: &mut Harness<'static, Shell>) {
    h.set_size(egui::vec2(1920.0, 900.0));
    h.get_by_role_and_label(egui::Role::Tab, &label("Data"))
        .click();
    h.run();
}
fn click(h: &mut Harness<'static, Shell>, key: &str) {
    h.get_by_label(&label(key)).click();
    h.run();
}
fn click_cell(h: &mut Harness<'static, Shell>, address: &str) {
    h.get_by_label(&format!("Ô {address}")).click();
    h.run();
}
fn ok(h: &Harness<'static, Shell>) {
    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome()
    );
}
fn row_group_collapsed(h: &Harness<'static, Shell>) -> bool {
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    b.sheets()[0].outlines.rows.iter().next().unwrap().collapsed
}
#[test]
fn reaches_data_hide_detail() {
    let mut h = harness();
    click_cell(&mut h, "A2");
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    open_data_tab(&mut h);
    click(&mut h, "Group");
    assert!(!row_group_collapsed(&h));
    click(&mut h, "Hide Detail");
    assert!(row_group_collapsed(&h));
}
#[test]
fn reaches_data_show_detail() {
    let mut h = harness();
    click_cell(&mut h, "A2");
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    open_data_tab(&mut h);
    click(&mut h, "Group");
    click(&mut h, "Hide Detail");
    assert!(row_group_collapsed(&h));
    click(&mut h, "Show Detail");
    ok(&h);
}
#[test]
fn reaches_data_show_levels() {
    let mut h = harness();
    click_cell(&mut h, "A2");
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    open_data_tab(&mut h);
    click(&mut h, "Group");
    click(&mut h, "Show outline levels");
    h.get_by_label("Cấp 1").click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_data_outline_settings() {
    let mut h = harness();
    open_data_tab(&mut h);
    click(&mut h, "Outline settings");
    let field = "Dòng tổng hợp nằm dưới chi tiết".to_owned();
    h.get_by_role_and_label(egui::Role::CheckBox, &field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    assert!(!b.sheets()[0].outlines.summary_below);
}
#[test]
fn reaches_data_advanced_filter() {
    let mut h = harness();
    type_and_commit(&mut h, "X");
    open_data_tab(&mut h);
    click(&mut h, "Advanced");
    ok(&h);
}
#[test]
fn reaches_data_filter_by() {
    let mut h = harness();
    type_and_commit(&mut h, "X");
    // Filter from the data itself: committing moved the active cell below it.
    click_cell(&mut h, "A1");
    open_data_tab(&mut h);
    click(&mut h, "Filter by");
    let field = "Cột cần lọc (chỉ số từ 0 hoặc chữ cái cột)".to_owned();
    // The column starts filled with the active cell's; replace it rather than append.
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .type_text("A");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_data_filter_view() {
    let mut h = harness();
    open_data_tab(&mut h);
    click(&mut h, "Filter views");
    h.get_by_label("Danh sách").click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_data_cleanup_suggestions() {
    let mut h = harness();
    type_and_commit(&mut h, "  X  ");
    open_data_tab(&mut h);
    click(&mut h, "Cleanup suggestions");
    ok(&h);
}
#[test]
fn reaches_data_consolidate() {
    let mut h = harness();
    click_cell(&mut h, "B1");
    type_and_commit(&mut h, "10");
    click_cell(&mut h, "B2");
    type_and_commit(&mut h, "20");
    open_data_tab(&mut h);
    click(&mut h, "Consolidate");
    let field = label("Source ranges");
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .click();
    h.run();
    // The field may already have focus with its prefilled text; select it so
    // typing replaces the text wherever the click put the caret.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .type_text("B1:B2");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_data_relationship() {
    let mut h = harness();
    type_and_commit(&mut h, "Lớp");
    click_cell(&mut h, "A2");
    type_and_commit(&mut h, "10A1");
    click_cell(&mut h, "D1");
    type_and_commit(&mut h, "Lớp");
    click_cell(&mut h, "D2");
    type_and_commit(&mut h, "10A1");
    click_cell(&mut h, "A1");
    h.set_size(egui::vec2(1920.0, 900.0));
    h.get_by_role_and_label(egui::Role::Tab, &label("Insert"))
        .click();
    h.run();
    click(&mut h, "Table");
    click_cell(&mut h, "D1");
    h.get_by_role_and_label(egui::Role::Tab, &label("Insert"))
        .click();
    h.run();
    click(&mut h, "Table");
    open_data_tab(&mut h);
    click(&mut h, "Create Relationship");
    let from_field = label("Foreign key table column");
    h.get_by_role_and_label(egui::Role::TextInput, &from_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &from_field)
        .type_text("Bang2[Lớp]");
    h.run();
    let to_field = label("Primary key table column");
    h.get_by_role_and_label(egui::Role::TextInput, &to_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &to_field)
        .type_text("Bang1[Lớp]");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
