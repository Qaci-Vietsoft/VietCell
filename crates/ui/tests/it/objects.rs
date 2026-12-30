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
    // A chip kind opens the chip dialog; the chip is inserted once it has a label.
    h.get_by_label("Người…").click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, "Nội dung hiển thị")
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, "Nội dung hiển thị")
        .type_text("Nguyễn Văn An");
    h.run();
    h.get_by_label("Chèn chip").click();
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
fn make_shape(h: &mut Harness<'static, Shell>) {
    open_insert_tab(h);
    h.get_by_label(&label("Shapes")).click();
    h.run();
    h.get_by_label(&label("Rectangle")).click();
    h.run();
}
fn apply_object_id(h: &mut Harness<'static, Shell>, key: &str) {
    h.get_by_label(&label(key)).click();
    h.run();
    let id_field = label("Object ID");
    h.get_by_role_and_label(egui::Role::TextInput, &id_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &id_field)
        .type_text("shape1");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
}
#[test]
fn reaches_object_update() {
    let mut h = harness();
    make_shape(&mut h);
    open_insert_tab(&mut h);
    h.get_by_label(&label("Update object")).click();
    h.run();
    let id_field = label("Object ID");
    h.get_by_role_and_label(egui::Role::TextInput, &id_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &id_field)
        .type_text("shape1");
    h.run();
    let width_field = label("Width");
    h.get_by_role_and_label(egui::Role::TextInput, &width_field)
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &width_field)
        .type_text("120");
    h.run();
    let height_field = label("Height");
    h.get_by_role_and_label(egui::Role::TextInput, &height_field)
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &height_field)
        .type_text("80");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_object_delete() {
    let mut h = harness();
    make_shape(&mut h);
    open_insert_tab(&mut h);
    apply_object_id(&mut h, "Delete object");
    ok(&h);
}
fn make_chart(h: &mut Harness<'static, Shell>) {
    h.get_by_label("Ô A1").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    open_insert_tab(h);
    h.get_by_label(&label("Chart")).click();
    h.run();
}
fn apply_chart_id(h: &mut Harness<'static, Shell>, key: &str) {
    h.get_by_label(&label(key)).click();
    h.run();
    let id_field = label("Chart ID");
    // Focus the field directly: the new chart floats over the sheet beside the dialog, so a
    // pointer click at the field's position can land on the chart instead.
    h.get_by_role_and_label(egui::Role::TextInput, &id_field)
        .focus();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &id_field)
        .type_text("chart1");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
}
#[test]
fn reaches_chart_update() {
    let mut h = harness();
    make_chart(&mut h);
    open_insert_tab(&mut h);
    apply_chart_id(&mut h, "Update chart");
    ok(&h);
}
#[test]
fn reaches_chart_delete() {
    let mut h = harness();
    make_chart(&mut h);
    open_insert_tab(&mut h);
    apply_chart_id(&mut h, "Delete chart");
    ok(&h);
}
#[test]
fn reaches_sparkline_clear() {
    let mut h = harness();
    h.get_by_label("Ô A1").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Sparklines")).click();
    h.run();
    h.get_by_label("Đường (Line)").click();
    h.run();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Clear sparkline")).click();
    h.run();
    let range_field = label("Range to clear sparklines from");
    h.get_by_role_and_label(egui::Role::TextInput, &range_field)
        .click();
    h.run();
    // The field may already have focus with its prefilled text; select it so
    // typing replaces the text wherever the click put the caret.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &range_field)
        .type_text("B1:B2");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    ok(&h);
}
