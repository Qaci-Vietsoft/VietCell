use crate::support::{active_cell, harness, harness_over, shell_with};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;
use vietcell_ui::Shell;
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}
fn open_review_tab(h: &mut Harness<'static, Shell>) {
    h.set_size(egui::vec2(1920.0, 900.0));
    h.get_by_role_and_label(egui::Role::Tab, &label("Review"))
        .click();
    h.run();
}
fn click(h: &mut Harness<'static, Shell>, key: &str) {
    h.get_by_label(&label(key)).click();
    h.run();
}
fn click_cell(h: &mut Harness<'static, Shell>, address: &str) {
    h.get_by_label(&format!("Ô {address}")).click();
    h.run();
}
fn ok(h: &Harness<'static, Shell>) {
    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome()
    );
}
fn thread_count(h: &Harness<'static, Shell>) -> usize {
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    b.sheets()[0].threads.len()
}
fn entries(h: &Harness<'static, Shell>, address: &str) -> usize {
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    b.sheets()[0]
        .threads
        .get(&address.parse().unwrap())
        .map_or(0, |t| t.entries.len())
}
fn resolved(h: &Harness<'static, Shell>, address: &str) -> bool {
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    b.sheets()[0]
        .threads
        .get(&address.parse().unwrap())
        .is_some_and(|t| t.entries.iter().all(|e| e.resolved))
}
fn new_comment(h: &mut Harness<'static, Shell>, text: &str) {
    click(h, "Comment");
    let text_field = label("Comment text");
    h.get_by_role_and_label(egui::Role::TextInput, &text_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &text_field)
        .type_text(text);
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
}
#[test]
fn reaches_review_reply_comment() {
    let mut h = harness();
    open_review_tab(&mut h);
    new_comment(&mut h, "Kiểm tra lại số liệu");
    assert_eq!(entries(&h, "A1"), 1);
    click(&mut h, "Reply to comment");
    let reply_field = label("Reply text");
    h.get_by_role_and_label(egui::Role::TextInput, &reply_field)
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::TextInput, &reply_field)
        .type_text("Đã kiểm tra xong");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    assert_eq!(entries(&h, "A1"), 2);
}
#[test]
fn reaches_review_resolve_comment() {
    let mut h = harness();
    open_review_tab(&mut h);
    new_comment(&mut h, "Kiểm tra lại số liệu");
    assert!(!resolved(&h, "A1"));
    click(&mut h, "Resolve comment");
    assert!(resolved(&h, "A1"));
}
#[test]
fn reaches_review_delete_comment() {
    let mut h = harness();
    open_review_tab(&mut h);
    new_comment(&mut h, "Kiểm tra lại số liệu");
    assert_eq!(thread_count(&h), 1);
    click(&mut h, "Delete comment");
    assert_eq!(thread_count(&h), 0);
}
#[test]
fn reaches_review_show_comments() {
    let mut h = harness();
    open_review_tab(&mut h);
    click(&mut h, "Show comments");
    ok(&h);
}
#[test]
fn reaches_review_convert_to_comments() {
    let mut h = harness_over(shell_with("A1", "8,75"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h.get_by_role_and_label(egui::Role::Tab, &label("Insert"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Edit note"))
        .scroll_to_me();
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Edit note"))
        .click();
    h.run();
    h.get_by_role_and_label(egui::Role::MultilineTextInput, &label("Note text"))
        .type_text("Kiểm tra lại số liệu");
    h.run();
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
    open_review_tab(&mut h);
    click(&mut h, "Convert to comments");
    ok(&h);
    assert_eq!(thread_count(&h), 1);
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    assert!(b.sheets()[0].notes.is_empty());
}
#[test]
fn reaches_review_next_comment() {
    let mut h = harness();
    open_review_tab(&mut h);
    new_comment(&mut h, "Bình luận A1");
    click_cell(&mut h, "C1");
    open_review_tab(&mut h);
    new_comment(&mut h, "Bình luận C1");
    click_cell(&mut h, "A1");
    open_review_tab(&mut h);
    click(&mut h, "Next comment");
    assert_eq!(active_cell(h.state()).to_a1(), "C1");
}
#[test]
fn reaches_review_previous_comment() {
    let mut h = harness();
    open_review_tab(&mut h);
    new_comment(&mut h, "Bình luận A1");
    click_cell(&mut h, "C1");
    open_review_tab(&mut h);
    new_comment(&mut h, "Bình luận C1");
    click(&mut h, "Previous comment");
    assert_eq!(active_cell(h.state()).to_a1(), "A1");
}
