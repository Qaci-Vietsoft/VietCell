use crate::support::{harness_over, shell_with, value_at};
use egui_kittest::kittest::Queryable;
use vietcell_core::value::Value;
use vietcell_i18n::Catalogue;
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).into()
}
#[test]
fn reaches_edit_copy() {
    let mut h = harness_over(shell_with("A1", "Nguyễn Thị Tú"));
    h.get_by_label(&label("Copy")).click();
    h.run();
    let text = h.state().session().clipboard().unwrap().text().to_owned();
    assert!(text.contains("Nguyễn Thị Tú"));
    h.key_press(egui::Key::ArrowRight);
    h.run();
    h.event(egui::Event::Paste(text));
    h.run();
    assert_eq!(value_at(h.state(), "B1"), Value::text("Nguyễn Thị Tú"));
}
#[test]
fn reaches_edit_cut() {
    let mut h = harness_over(shell_with("A1", "001 học sinh"));
    h.get_by_label(&label("Cut")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::Blank);
    assert!(
        h.state()
            .session()
            .clipboard()
            .unwrap()
            .text()
            .contains("001 học sinh")
    );
    h.get_by_label(&label("Undo")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("001 học sinh"));
}
#[test]
fn reaches_edit_paste() {
    let mut h = harness_over(shell_with("A1", "cũ"));
    h.get_by_label(&label("Paste")).click();
    h.run();
    // Native clipboard requests become an Event::Paste. Supply that host event headlessly.
    h.event(egui::Event::Paste("00123\t8,75\nTiếng Việt\tTRUE".into()));
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("00123"));
    assert_eq!(value_at(h.state(), "B1"), Value::Number(8.75));
    assert_eq!(value_at(h.state(), "A2"), Value::text("Tiếng Việt"));
    assert_eq!(value_at(h.state(), "B2"), Value::Logical(true));
    h.get_by_label(&label("Undo")).click();
    h.run();
    assert_eq!(value_at(h.state(), "A1"), Value::text("cũ"));
    assert_eq!(value_at(h.state(), "B1"), Value::Blank);
}
