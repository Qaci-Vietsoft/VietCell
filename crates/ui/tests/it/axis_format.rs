use crate::support::{harness_over, shell_with, value_at};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_engine::cmd;
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;
use vietcell_ui::Shell;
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
fn harness() -> Harness<'static, Shell> {
    let mut h = harness_over(shell_with("A1", "keep"));
    h.set_size(egui::vec2(1440.0, 900.0));
    h.run();
    h
}
fn book<'a>(h: &'a Harness<'static, Shell>) -> &'a Workbook {
    h.state()
        .session()
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}
fn open(h: &mut Harness<'static, Shell>, key: &str) {
    // Row and column formatting sit in the Home tab's Cells > Format menu.
    match key {
        "Format columns" => return crate::support::choose(h, "Định dạng", "Độ rộng cột..."),
        "Format rows" => return crate::support::choose(h, "Định dạng", "Chiều cao hàng..."),
        _ => {}
    }
    h.get_by_role_and_label(egui::Role::Button, &label(key))
        .scroll_to_me();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label(key))
        .focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
}
fn field(h: &mut Harness<'static, Shell>, id: &str, name: &str, value: &str) {
    let key = parameter(id, name);
    h.get_by_role_and_label(egui::Role::TextInput, &key).click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.key_press(egui::Key::Backspace);
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &key)
        .type_text(value);
    h.run();
}
fn visibility(h: &mut Harness<'static, Shell>, id: &str, key: &str) {
    h.get_by_role_and_label(egui::Role::ComboBox, &parameter(id, "visibility"))
        .click();
    h.run();
    h.get_by_label(&label(key)).click();
    h.run();
}
fn apply(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
}
fn undo(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Button, &label("Undo"))
        .click();
    h.run();
}

#[test]
fn reaches_column_format() {
    let mut h = harness();
    open(&mut h, "Format columns");
    field(&mut h, "column.format", "range", "B:D");
    field(&mut h, "column.format", "size", "120,5");
    apply(&mut h);
    for col in 2..=4 {
        assert_eq!(book(&h).sheets()[0].lines.cols.get(col).size, Some(121.0));
    }
    open(&mut h, "Format columns");
    field(&mut h, "column.format", "range", "B:D");
    visibility(&mut h, "column.format", "Hidden");
    apply(&mut h);
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert_eq!(
        h.state()
            .session()
            .active_document()
            .unwrap()
            .selection()
            .active_cell,
        "E1".parse().unwrap()
    );
    assert_eq!(
        value_at(h.state(), "A1"),
        vietcell_core::value::Value::text("keep")
    );
    undo(&mut h);
    assert!(!book(&h).sheets()[0].lines.cols.is_hidden(3));
    assert_eq!(book(&h).sheets()[0].lines.cols.get(3).size, Some(121.0));
}

#[test]
fn reaches_row_format() {
    let mut h = harness();
    open(&mut h, "Format rows");
    field(&mut h, "row.format", "range", "2:3");
    field(&mut h, "row.format", "size", "31,5");
    apply(&mut h);
    assert_eq!(book(&h).sheets()[0].lines.row_height(2), 31.5);
    open(&mut h, "Format rows");
    field(&mut h, "row.format", "range", "2:3");
    visibility(&mut h, "row.format", "Hidden");
    apply(&mut h);
    h.key_press(egui::Key::ArrowDown);
    h.run();
    assert_eq!(
        h.state()
            .session()
            .active_document()
            .unwrap()
            .selection()
            .active_cell,
        "A4".parse().unwrap()
    );
    open(&mut h, "Format rows");
    field(&mut h, "row.format", "range", "2:3");
    visibility(&mut h, "row.format", "Visible");
    h.get_by_role_and_label(egui::Role::CheckBox, &parameter("row.format", "resetSize"))
        .click();
    h.run();
    apply(&mut h);
    assert_eq!(book(&h).sheets()[0].lines.rows.get(2).size, None);
    assert!(!book(&h).sheets()[0].lines.rows.is_hidden(2));
    undo(&mut h);
    assert_eq!(book(&h).sheets()[0].lines.rows.get(2).size, Some(31.5));
    assert!(book(&h).sheets()[0].lines.rows.is_hidden(2));
}

#[test]
fn axis_dialog_errors_keep_parameters_and_escape_preserves_the_workbook() {
    let mut h = harness();
    let before = h
        .state()
        .session()
        .active_document()
        .unwrap()
        .content_snapshot();
    open(&mut h, "Format rows");
    field(&mut h, "row.format", "range", "2:5");
    field(&mut h, "row.format", "size", "1.2.3");
    apply(&mut h);
    assert!(!h.state().last_outcome().unwrap().outcome.is_complete());
    assert!(
        h.query_by_role_and_label(egui::Role::TextInput, &parameter("row.format", "size"))
            .is_some()
    );
    field(&mut h, "row.format", "size", "42");
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(before.same_content(h.state().session().active_document().unwrap().content()));
}
