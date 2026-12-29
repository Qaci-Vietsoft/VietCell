use crate::support::{harness, value_at};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_core::value::Value;
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;
use vietcell_ui::Shell;
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}
/// Brings a ribbon control into view (the Insert tab scrolls sideways) and presses it.
fn press(h: &mut Harness<'static, Shell>, name: &str) {
    h.get_by_role_and_label(egui::Role::Button, name)
        .scroll_to_me();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, name).click();
    h.run();
}
fn insert(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Tab, &label("Insert"))
        .click();
    h.run();
    press(h, &label("Link"));
    h.get_by_role_and_label(egui::Role::TextInput, &label("Link address"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Link address"))
        .type_text("https://vietcell.example");
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Link text"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &label("Link text"))
        .type_text("Bảng điểm");
    h.run();
    h.get_by_label(&label("Apply")).click();
    h.run();
    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome()
    );
}
fn count(h: &Harness<'static, Shell>) -> usize {
    h.state()
        .session()
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
        .sheets()
        .first()
        .unwrap()
        .hyperlinks
        .len()
}
#[test]
fn reaches_insert_hyperlink() {
    let mut h = harness();
    insert(&mut h);
    assert_eq!(count(&h), 1);
    assert_eq!(value_at(h.state(), "A1"), Value::text("Bảng điểm"));
    h.get_by_label(&label("Undo")).click();
    h.run();
    assert_eq!(count(&h), 0);
}
#[test]
fn reaches_insert_remove_hyperlink() {
    let mut h = harness();
    insert(&mut h);
    press(&mut h, &label("Remove link"));
    assert_eq!(count(&h), 0);
    assert_eq!(value_at(h.state(), "A1"), Value::text("Bảng điểm"));
}
#[test]
fn reaches_insert_symbol() {
    let mut h = crate::support::harness_over(crate::support::shell_with("A1", "Diện tích m"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h.get_by_role_and_label(egui::Role::Tab, &label("Insert"))
        .click();
    h.run();
    press(&mut h, &label("Insert symbol"));
    // Picking a symbol from the ribbon's list inserts it at once.
    h.get_by_label("²").click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("Diện tích m²"));
    h.get_by_label(&label("Undo")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("Diện tích m"));
}

fn note_count(h: &Harness<'static, Shell>) -> usize {
    h.state()
        .session()
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
        .sheets()
        .first()
        .unwrap()
        .notes
        .len()
}

fn add_note(h: &mut Harness<'static, Shell>) {
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h.get_by_role_and_label(egui::Role::Tab, &label("Insert"))
        .click();
    h.run();
    press(h, &label("Edit note"));
    h.get_by_role_and_label(egui::Role::MultilineTextInput, &label("Note text"))
        .type_text("Kiểm tra lại điểm học kỳ");
    h.run();
    h.get_by_label(&label("Apply")).click();
    h.run();
    assert!(h.state().last_outcome().unwrap().outcome.is_complete());
    assert_eq!(note_count(h), 1);
}

#[test]
fn reaches_insert_note() {
    let mut h = crate::support::harness_over(crate::support::shell_with("A1", "8,75"));
    add_note(&mut h);
    assert_eq!(value_at(h.state(), "A1"), Value::Number(8.75));
    h.get_by_label(&label("Undo")).click();
    h.run();
    assert_eq!(note_count(&h), 0);
    assert_eq!(value_at(h.state(), "A1"), Value::Number(8.75));
}

#[test]
fn reaches_insert_remove_note() {
    let mut h = harness();
    add_note(&mut h);
    press(&mut h, &label("Remove note"));
    assert_eq!(note_count(&h), 0);
    h.get_by_label(&label("Undo")).click();
    h.run();
    assert_eq!(note_count(&h), 1);
}
fn open_insert_tab(h: &mut Harness<'static, Shell>) {
    h.set_size(egui::vec2(1920.0, 900.0));
    h.get_by_role_and_label(egui::Role::Tab, &label("Insert"))
        .click();
    h.run();
}
#[test]
fn reaches_insert_checkbox() {
    let mut h = harness();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Checkbox")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Logical(false));
}
#[test]
fn reaches_insert_table() {
    let mut h = harness();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Table")).click();
    h.run();
    assert!(h.state().last_outcome().unwrap().outcome.is_complete());
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    assert_eq!(b.sheets()[0].tables.len(), 1);
}
#[test]
fn reaches_cell_toggle_checkbox() {
    let mut h = harness();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Checkbox")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Logical(false));
    h.get_by_role_and_label(egui::Role::CheckBox, "Ô chọn A1")
        .click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Logical(true));
}
#[test]
fn reaches_insert_equation() {
    let mut h = harness();
    open_insert_tab(&mut h);
    h.get_by_label(&label("Equation")).click();
    h.run();
    h.get_by_label("E = mc²").click();
    h.run();
    assert!(h.state().last_outcome().unwrap().outcome.is_complete());
}
