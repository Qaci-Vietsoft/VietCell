use crate::support::{harness_over, shell_with};
use egui_kittest::{Harness, kittest::Queryable};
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
fn open_page_layout_tab(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Tab, &label("Page layout"))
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
#[test]
fn reaches_page_layout_theme() {
    let mut h = harness();
    open_page_layout_tab(&mut h);
    h.get_by_label(&label("Themes")).click();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, "VietCell")
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_page_layout_breaks() {
    let mut h = harness();
    open_page_layout_tab(&mut h);
    h.get_by_label(&label("Page breaks")).click();
    h.run();
    h.get_by_label(&label("Insert Page Break")).click();
    h.run();
    ok(&h);
}
