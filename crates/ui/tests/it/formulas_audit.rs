use crate::support::{harness_over, shell_with};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_i18n::Catalogue;
use vietcell_ui::Shell;
fn harness() -> Harness<'static, Shell> {
    let mut h = harness_over(shell_with("A1", "=1+1"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h
}
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}
fn open_formulas_tab(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Tab, &label("Formulas"))
        .click();
    h.run();
}
fn click(h: &mut Harness<'static, Shell>, key: &str) {
    h.get_by_label(&label(key)).click();
    h.run();
}
fn ok(h: &Harness<'static, Shell>) {
    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome()
    );
}
#[test]
fn reaches_formulas_trace_precedents() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "Trace Precedents");
    ok(&h);
}
#[test]
fn reaches_formulas_trace_dependents() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "Trace Dependents");
    ok(&h);
}
#[test]
fn reaches_formulas_remove_arrows() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "Trace Precedents");
    click(&mut h, "Remove Arrows");
    ok(&h);
}
#[test]
fn reaches_formulas_show_formulas() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "Show Formulas");
    ok(&h);
}
#[test]
fn reaches_formulas_error_checking() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "Error Checking");
    ok(&h);
}
#[test]
fn reaches_formulas_evaluate_formula() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "Evaluate Formula");
    ok(&h);
}
#[test]
fn reaches_formulas_watch_window() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    h.get_by_label(&label("Watch Window")).click();
    h.run();
    h.get_by_label("Thêm ô đang chọn vào Watch").click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_formulas_calculation_options() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    h.get_by_label(&label("Calculation Options")).click();
    h.run();
    h.get_by_label(&label("Manual")).click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_formulas_calculate_sheet() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "Calculate Sheet");
    ok(&h);
}
#[test]
fn reaches_formulas_list_names() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "List names");
    ok(&h);
}
#[test]
fn reaches_formulas_select_precedents() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "Select Precedents");
    ok(&h);
}
#[test]
fn reaches_formulas_select_dependents() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "Select Dependents");
    ok(&h);
}
#[test]
fn reaches_formulas_trace_error() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "Trace Error");
    ok(&h);
}
#[test]
fn reaches_formulas_define_lambda() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "Define LAMBDA");
    let name_field = label("Defined name");
    h.get_by_role_and_label(egui::Role::TextInput, &name_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &name_field)
        .type_text("DOUBLE");
    h.run();
    let body_field = "LAMBDA body".to_owned();
    h.get_by_role_and_label(egui::Role::TextInput, &body_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &body_field)
        .type_text("x*2");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_formulas_eval_let() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    click(&mut h, "Evaluate LET");
    let field = label("Formula using the current locale");
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .type_text("LET(x;5;x+1)");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_formulas_vn_function() {
    let mut h = harness();
    open_formulas_tab(&mut h);
    h.get_by_label("Hàm Việt Nam").click();
    h.run();
    h.get_by_label("BODAU - Bỏ dấu tiếng Việt").click();
    h.run();
    ok(&h);
}
