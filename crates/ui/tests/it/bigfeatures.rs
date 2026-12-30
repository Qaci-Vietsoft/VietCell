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
    // The big button's caption is set on two lines; its accessible name reads as one.
    h.get_by_label(&label("Recommended\nPivotTables").replace('\n', " "))
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_home_analyze_data() {
    let mut h = harness();
    type_and_commit(&mut h, "Khu vực");
    h.get_by_label("Ô B1").click();
    h.run();
    type_and_commit(&mut h, "Doanh thu");
    h.get_by_label("Ô A2").click();
    h.run();
    type_and_commit(&mut h, "Bắc");
    h.get_by_label("Ô B2").click();
    h.run();
    type_and_commit(&mut h, "100");
    h.get_by_label("Ô A1").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    h.get_by_label(&label("Analyze data")).click();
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
    // The field may already have focus with its prefilled text; select it so
    // typing replaces the text wherever the click put the caret.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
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
fn make_pivot(h: &mut Harness<'static, Shell>) {
    type_and_commit(h, "Lớp");
    h.get_by_label("Ô B1").click();
    h.run();
    type_and_commit(h, "Điểm");
    h.get_by_label("Ô A2").click();
    h.run();
    type_and_commit(h, "10A1");
    h.get_by_label("Ô B2").click();
    h.run();
    type_and_commit(h, "8");
    h.get_by_label("Ô A1").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    open_insert_tab(h);
    h.get_by_label(&label("Pivot table")).click();
    h.run();
    h.get_by_label("Tạo nhanh từ vùng chọn").click();
    h.run();
}
fn apply_pivot_id(h: &mut Harness<'static, Shell>, key: &str) {
    h.get_by_label(&label(key)).click();
    h.run();
    let id_field = label("PivotTable ID");
    h.get_by_role_and_label(egui::Role::TextInput, &id_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &id_field)
        .type_text("pivot1");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
}
#[test]
fn reaches_analysis_describe() {
    let mut h = harness();
    type_and_commit(&mut h, "1");
    h.key_press(egui::Key::ArrowDown);
    h.run();
    type_and_commit(&mut h, "2");
    h.key_press(egui::Key::ArrowDown);
    h.run();
    type_and_commit(&mut h, "3");
    open_data_tab(&mut h);
    h.get_by_label(&label("Descriptive Statistics")).click();
    h.run();
    let field = label("Input numeric range");
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .click();
    h.run();
    // The field may already have focus with its prefilled text; select it so
    // typing replaces the text wherever the click put the caret.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .type_text("A1:A3");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_whatif_data_table() {
    let mut h = harness();
    open_data_tab(&mut h);
    h.get_by_label(&label("Data Table")).click();
    h.run();
    // The generic dialog sends every field's current text explicitly, so the untouched
    // rowInput/columnInput fields (default "A1") count as supplied, not defaulted; keep the
    // table range away from A1 rather than fight that.
    let range_field = label("Data table range");
    h.get_by_role_and_label(egui::Role::TextInput, &range_field)
        .click();
    h.run();
    // The field may already have focus with its prefilled text; select it so
    // typing replaces the text wherever the click put the caret.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &range_field)
        .type_text("C1:D2");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_whatif_scenario_save() {
    let mut h = harness();
    open_data_tab(&mut h);
    h.get_by_label(&label("Save Scenario")).click();
    h.run();
    let name_field = label("Scenario name");
    h.get_by_role_and_label(egui::Role::TextInput, &name_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &name_field)
        .type_text("KichBan1");
    h.run();
    let cells_field = label("Changing cells");
    h.get_by_role_and_label(egui::Role::TextInput, &cells_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &cells_field)
        .type_text("A1");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
fn save_scenario(h: &mut Harness<'static, Shell>) {
    open_data_tab(h);
    h.get_by_label(&label("Save Scenario")).click();
    h.run();
    let name_field = label("Scenario name");
    h.get_by_role_and_label(egui::Role::TextInput, &name_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &name_field)
        .type_text("KichBan1");
    h.run();
    let cells_field = label("Changing cells");
    h.get_by_role_and_label(egui::Role::TextInput, &cells_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &cells_field)
        .type_text("A1");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
}
fn apply_scenario_name(h: &mut Harness<'static, Shell>, key: &str) {
    open_data_tab(h);
    h.get_by_label(&label(key)).click();
    h.run();
    let name_field = label("Scenario name");
    h.get_by_role_and_label(egui::Role::TextInput, &name_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &name_field)
        .type_text("KichBan1");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
}
#[test]
fn reaches_whatif_scenario_apply() {
    let mut h = harness();
    save_scenario(&mut h);
    apply_scenario_name(&mut h, "Apply Scenario");
    ok(&h);
}
#[test]
fn reaches_whatif_scenario_delete() {
    let mut h = harness();
    save_scenario(&mut h);
    apply_scenario_name(&mut h, "Delete Scenario");
    ok(&h);
}
#[test]
fn reaches_solver_run() {
    let mut h = harness();
    type_and_commit(&mut h, "=A2*2");
    h.get_by_label("Ô A2").click();
    h.run();
    type_and_commit(&mut h, "5");
    open_data_tab(&mut h);
    h.get_by_label(&label("Solver")).click();
    h.run();
    // The objective starts as the active cell; focus it directly and replace it.
    let obj_field = label("Objective cell");
    h.get_by_role_and_label(egui::Role::TextInput, &obj_field)
        .focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &obj_field)
        .type_text("A1");
    h.run();
    let var_field = label("Decision variable cells");
    h.get_by_role_and_label(egui::Role::TextInput, &var_field)
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &var_field)
        .type_text("A2");
    h.run();
    let cons_field = label("Solver constraints");
    h.get_by_role_and_label(egui::Role::TextInput, &cons_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &cons_field)
        .type_text("A2<=10");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_pivot_refresh() {
    let mut h = harness();
    make_pivot(&mut h);
    open_insert_tab(&mut h);
    apply_pivot_id(&mut h, "Refresh PivotTable");
    ok(&h);
}
#[test]
fn reaches_pivot_update() {
    let mut h = harness();
    make_pivot(&mut h);
    open_insert_tab(&mut h);
    h.get_by_label(&label("Update PivotTable")).click();
    h.run();
    let id_field = label("PivotTable ID");
    h.get_by_role_and_label(egui::Role::TextInput, &id_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &id_field)
        .type_text("pivot1");
    h.run();
    let values_field = label("Value fields");
    h.get_by_role_and_label(egui::Role::TextInput, &values_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &values_field)
        .type_text("Điểm:sum");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_pivot_insert_chart() {
    let mut h = harness();
    make_pivot(&mut h);
    open_insert_tab(&mut h);
    apply_pivot_id(&mut h, "PivotChart");
    ok(&h);
}
#[test]
fn reaches_pivot_delete() {
    let mut h = harness();
    make_pivot(&mut h);
    open_insert_tab(&mut h);
    apply_pivot_id(&mut h, "Delete PivotTable");
    ok(&h);
}
