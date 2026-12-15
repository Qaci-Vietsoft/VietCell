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
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}
fn harness() -> Harness<'static, Shell> {
    let mut h = harness_over(shell_with("A1", "8,75"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h
}
fn open_insert_tab(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Tab, &label("Insert"))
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
fn reaches_object_insert_image() {
    let dir = std::env::temp_dir().join(format!("vietcell-objects-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("logo.png");
    std::fs::write(&path, [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]).unwrap();
    let shell = shell_with("A1", "8,75")
        .with_file_picker(Picker(VecDeque::from([(Purpose::InsertImage, Some(path))])));
    let mut h = harness_over(shell);
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Picture")).click();
    h.run();
    ok(&h);
    std::fs::remove_dir_all(&dir).unwrap();
}
#[test]
fn reaches_object_insert_shape() {
    let mut h = harness();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Shapes")).click();
    h.run();
    h.get_by_label(&label("Rectangle")).click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_object_insert_icon() {
    let mut h = harness();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Icons")).click();
    h.run();
    h.get_by_label("Bảng tính").click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_object_insert_smart_chip() {
    let mut h = harness();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Smart Chip")).click();
    h.run();
    h.get_by_label("Người (Person)").click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_object_insert_text_box() {
    let mut h = harness();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Text box")).click();
    h.run();
    h.get_by_label("Hộp văn bản chuẩn").click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_page_set_header_footer() {
    let mut h = harness();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Header & Footer")).click();
    h.run();
    h.get_by_label("Số trang (Trang / Tổng)").click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_object_insert_word_art() {
    let mut h = harness();
    open_insert_tab(&mut h);
    h.get_by_label(&label("WordArt")).click();
    h.run();
    h.get_by_label("Tổng kết").click();
    h.run();
    ok(&h);
}
