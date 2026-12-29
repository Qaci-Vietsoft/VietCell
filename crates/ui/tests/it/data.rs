use crate::support::{harness_over, shell_with};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;
use vietcell_ui::Shell;
fn harness() -> Harness<'static, Shell> {
    let mut h = harness_over(shell_with("A1", "8,75"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h
}
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}
fn open_data_tab(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Tab, &label("Data"))
        .click();
    h.run();
}
fn click(h: &mut Harness<'static, Shell>, key: &str) {
    // The Data tab is wider than the window, so bring the control into view first.
    h.get_by_label(&label(key)).scroll_to_me();
    h.run();
    h.get_by_label(&label(key)).click();
    h.run();
}
fn has_filter(h: &Harness<'static, Shell>) -> bool {
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    b.sheets()[0].autofilter.is_some()
}
fn ok(h: &Harness<'static, Shell>) {
    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome()
    );
}
#[test]
fn reaches_data_filter() {
    let mut h = harness();
    open_data_tab(&mut h);
    assert!(!has_filter(&h));
    click(&mut h, "Filter");
    assert!(has_filter(&h));
}
#[test]
fn reaches_data_clear_filter() {
    let mut h = harness();
    open_data_tab(&mut h);
    click(&mut h, "Filter");
    assert!(has_filter(&h));
    click(&mut h, "Clear");
    assert!(has_filter(&h), "clearing only empties the filter list");
    ok(&h);
}
#[test]
fn reaches_data_reapply() {
    let mut h = harness();
    open_data_tab(&mut h);
    click(&mut h, "Filter");
    click(&mut h, "Reapply");
    ok(&h);
}
#[test]
fn reaches_data_text_to_columns() {
    let mut h = harness();
    open_data_tab(&mut h);
    // Splitting asks for its delimiter first; the default is accepted here.
    click(&mut h, "Text to Columns");
    click(&mut h, "Apply");
    ok(&h);
}
#[test]
fn reaches_data_flash_fill() {
    let mut h = crate::support::harness();
    crate::support::type_and_commit(&mut h, "Nguyễn Văn A");
    h.get_by_label("Ô B1").click();
    h.run();
    crate::support::type_and_commit(&mut h, "Nguyễn");
    h.get_by_label("Ô A2").click();
    h.run();
    crate::support::type_and_commit(&mut h, "Trần Thị B");
    h.get_by_label("Ô B2").click();
    h.run();
    open_data_tab(&mut h);
    click(&mut h, "Flash Fill");
    assert_eq!(
        crate::support::value_at(h.state(), "B2"),
        vietcell_core::value::Value::text("Trần")
    );
}
#[test]
fn reaches_data_trim_whitespace() {
    let mut h = harness();
    open_data_tab(&mut h);
    click(&mut h, "Trim Whitespace");
    ok(&h);
}
#[test]
fn reaches_data_column_stats() {
    let mut h = harness();
    open_data_tab(&mut h);
    click(&mut h, "Column Stats");
    ok(&h);
}
#[test]
fn reaches_data_validation() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::Tab, &label("Insert"))
        .click();
    h.run();
    h.get_by_label(&label("List validation")).click();
    h.run();
    h.get_by_label("Có, Không").click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_data_group() {
    let mut h = harness();
    open_data_tab(&mut h);
    click(&mut h, "Group");
    ok(&h);
}
#[test]
fn reaches_data_ungroup() {
    let mut h = harness();
    open_data_tab(&mut h);
    click(&mut h, "Group");
    click(&mut h, "Ungroup");
    ok(&h);
}
#[test]
fn reaches_data_subtotal() {
    let mut h = crate::support::harness();
    crate::support::type_and_commit(&mut h, "Nhóm");
    h.get_by_label("Ô B1").click();
    h.run();
    crate::support::type_and_commit(&mut h, "Giá trị");
    h.get_by_label("Ô A2").click();
    h.run();
    crate::support::type_and_commit(&mut h, "X");
    h.get_by_label("Ô B2").click();
    h.run();
    crate::support::type_and_commit(&mut h, "10");
    h.get_by_label("Ô A1").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    open_data_tab(&mut h);
    crate::support::choose(&mut h, &label("Subtotal"), "Tổng (SUM)");
    ok(&h);
}
