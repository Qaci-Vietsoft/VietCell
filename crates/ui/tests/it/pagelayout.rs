use crate::support::{harness_over, shell_with};
use egui_kittest::{Harness, kittest::Queryable};
use std::{collections::VecDeque, path::PathBuf};
use vietcell_i18n::Catalogue;
use vietcell_ui::{
    Shell,
    files::{FilePicker, Purpose},
};
struct Picker(VecDeque<(Purpose, Option<PathBuf>)>);
impl FilePicker for Picker {
    fn choose(&mut self, p: Purpose, _: &Catalogue) -> Option<PathBuf> {
        let (expected, path) = self.0.pop_front().expect("unexpected file dialog");
        assert_eq!(p, expected);
        path
    }
}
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
#[test]
fn reaches_page_set_background() {
    let dir = std::env::temp_dir().join(format!("vietcell-pagelayout-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("bg.png");
    std::fs::write(&path, [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]).unwrap();
    let shell = shell_with("A1", "8,75")
        .with_file_picker(Picker(VecDeque::from([(Purpose::InsertImage, Some(path))])));
    let mut h = harness_over(shell);
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    open_page_layout_tab(&mut h);
    h.get_by_label(&label("Background")).click();
    h.run();
    ok(&h);
    std::fs::remove_dir_all(&dir).unwrap();
}
#[test]
fn reaches_page_clear_background() {
    // Clicking "Background" both opens its attached "Clear Background" menu and fires
    // page.setBackground's file picker immediately; a cancelled (`None`) pick keeps this test
    // from blocking on a real native dialog.
    let shell = shell_with("A1", "8,75")
        .with_file_picker(Picker(VecDeque::from([(Purpose::InsertImage, None)])));
    let mut h = harness_over(shell);
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    open_page_layout_tab(&mut h);
    h.get_by_label(&label("Background")).click();
    h.run();
    h.get_by_label(&label("Clear Background")).click();
    h.run();
    ok(&h);
}
