use crate::support::{harness, type_and_commit, value_at};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_core::value::Value;
use vietcell_i18n::Catalogue;
use vietcell_ui::Shell;
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}
fn open_insert_tab(h: &mut Harness<'static, Shell>) {
    h.set_size(egui::vec2(1920.0, 900.0));
    h.get_by_role_and_label(egui::Role::Tab, &label("Insert"))
        .click();
    h.run();
}
fn open_data_tab(h: &mut Harness<'static, Shell>) {
    h.set_size(egui::vec2(1920.0, 900.0));
    h.get_by_role_and_label(egui::Role::Tab, &label("Data"))
        .click();
    h.run();
}
fn ok(h: &Harness<'static, Shell>) {
    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome()
    );
}
fn select_down(h: &mut Harness<'static, Shell>, times: usize) {
    for _ in 0..times {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
        h.run();
    }
}
#[test]
fn reaches_chart_insert() {
    let mut h = harness();
    type_and_commit(&mut h, "1");
    h.key_press(egui::Key::ArrowDown);
    h.run();
    type_and_commit(&mut h, "2");
    h.key_press(egui::Key::ArrowDown);
    h.run();
    type_and_commit(&mut h, "3");
    h.get_by_label("Ô A1").click();
    h.run();
    select_down(&mut h, 2);
    open_insert_tab(&mut h);
    h.get_by_label(&label("Chart")).click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_sparkline_insert() {
    let mut h = harness();
    type_and_commit(&mut h, "1");
    h.key_press(egui::Key::ArrowDown);
    h.run();
    type_and_commit(&mut h, "2");
    h.key_press(egui::Key::ArrowDown);
    h.run();
    type_and_commit(&mut h, "3");
    h.get_by_label("Ô A1").click();
    h.run();
    select_down(&mut h, 2);
    open_insert_tab(&mut h);
    h.get_by_label(&label("Sparklines")).click();
    h.run();
    h.get_by_label("Đường (Line)").click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_pivot_create() {
    let mut h = harness();
    type_and_commit(&mut h, "Lớp");
    h.get_by_label("Ô B1").click();
    h.run();
    type_and_commit(&mut h, "Điểm");
    h.get_by_label("Ô A2").click();
    h.run();
    type_and_commit(&mut h, "10A1");
    h.get_by_label("Ô B2").click();
    h.run();
    type_and_commit(&mut h, "8");
    h.get_by_label("Ô A1").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Pivot table")).click();
    h.run();
    h.get_by_label("Tạo nhanh từ vùng chọn").click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_pivot_recommend() {
    let mut h = harness();
    type_and_commit(&mut h, "Lớp");
    h.get_by_label("Ô B1").click();
    h.run();
    type_and_commit(&mut h, "Điểm");
    h.get_by_label("Ô A2").click();
    h.run();
    type_and_commit(&mut h, "10A1");
    h.get_by_label("Ô B2").click();
    h.run();
    type_and_commit(&mut h, "8");
    h.get_by_label("Ô A1").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    open_insert_tab(&mut h);
    h.get_by_label("Recommended PivotTables").click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_whatif_goal_seek() {
    let mut h = harness();
    type_and_commit(&mut h, "=A2*2");
    h.get_by_label("Ô A2").click();
    h.run();
    type_and_commit(&mut h, "5");
    open_data_tab(&mut h);
    h.get_by_label(&label("Goal Seek")).click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Target formula cell"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Target formula cell"))
        .type_text("A1");
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Target value"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Target value"))
        .type_text("20");
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Changing input cell"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Changing input cell"))
        .type_text("A2");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
    assert_eq!(value_at(h.state(), "A2"), Value::Number(10.0));
}
#[test]
fn reaches_analysis_forecast_sheet() {
    let mut h = harness();
    type_and_commit(&mut h, "1");
    h.key_press(egui::Key::ArrowDown);
    h.run();
    type_and_commit(&mut h, "2");
    h.key_press(egui::Key::ArrowDown);
    h.run();
    type_and_commit(&mut h, "3");
    open_data_tab(&mut h);
    h.get_by_label(&label("Forecast Sheet")).click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Values range"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Values range"))
        .type_text("A1:A3");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
