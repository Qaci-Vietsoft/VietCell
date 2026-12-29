use crate::support::{harness_over, shell_with};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_engine::cmd;
use vietcell_i18n::Catalogue;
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
fn parameter(id: &str, name: &str) -> String {
    let r = cmd::workbook::registry().unwrap();
    label(
        r.find(id)
            .unwrap()
            .params
            .iter()
            .find(|p| p.name == name)
            .unwrap()
            .label,
    )
}
fn open_review_tab(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Tab, &label("Review"))
        .click();
    h.run();
}
fn click(h: &mut Harness<'static, Shell>, key: &str) {
    // The Review tab is wider than the window, so bring the control into view first.
    h.get_by_label(&label(key)).scroll_to_me();
    h.run();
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
fn reaches_review_spelling() {
    let mut h = harness();
    open_review_tab(&mut h);
    click(&mut h, "Spelling");
    // The check opens the spelling window, which walks the sheet's unknown words.
    assert!(
        h.query_by_role_and_label(egui::Role::Window, "Chính tả")
            .is_some()
    );
}
#[test]
fn reaches_review_workbook_statistics() {
    let mut h = harness();
    open_review_tab(&mut h);
    click(&mut h, "Workbook Statistics");
    ok(&h);
}
#[test]
fn reaches_review_check_accessibility() {
    let mut h = harness();
    open_review_tab(&mut h);
    click(&mut h, "Check Accessibility");
    ok(&h);
}
#[test]
fn reaches_review_translate() {
    let mut h = harness();
    open_review_tab(&mut h);
    h.get_by_label(&label("Translate")).click();
    h.run();
    h.get_by_label("Việt -> Anh").click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_review_new_comment() {
    let mut h = harness();
    open_review_tab(&mut h);
    click(&mut h, "Comment");
    let text_label = parameter("review.newComment", "text");
    h.get_by_role_and_label(egui::Role::TextInput, &text_label)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &text_label)
        .type_text("Kiểm tra lại số liệu");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_review_protect_sheet() {
    let mut h = harness();
    open_review_tab(&mut h);
    // Protecting asks for its options (password, allowed actions) before it applies.
    click(&mut h, "Protect sheet");
    click(&mut h, "Apply");
    ok(&h);
}
#[test]
fn reaches_review_protect_workbook() {
    let mut h = harness();
    open_review_tab(&mut h);
    click(&mut h, "Protect workbook");
    ok(&h);
}
#[test]
fn reaches_review_add_to_dictionary() {
    let mut h = harness();
    open_review_tab(&mut h);
    click(&mut h, "Add to dictionary");
    let field = label("Word to add to the dictionary");
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .type_text("vietcell");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_review_change_spelling() {
    let mut h = harness_over(shell_with("A1", "teh"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    open_review_tab(&mut h);
    click(&mut h, "Change spelling");
    let from_field = label("Word to replace");
    h.get_by_role_and_label(egui::Role::TextInput, &from_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &from_field)
        .type_text("teh");
    h.run();
    let to_field = label("Replacement text");
    h.get_by_role_and_label(egui::Role::TextInput, &to_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &to_field)
        .type_text("the");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
