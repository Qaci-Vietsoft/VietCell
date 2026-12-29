use crate::support::{harness, value_at};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_core::value::Value;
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
fn sheet_protected(h: &Harness<'static, Shell>) -> bool {
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    b.sheets()[0].protect_sheet
}
fn a1_locked(h: &Harness<'static, Shell>) -> bool {
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    let sheet = &b.sheets()[0];
    b.styles
        .get(sheet.cells.get("A1".parse().unwrap()).style)
        .protection
        .locked
}
#[test]
fn reaches_review_unprotect_sheet() {
    let mut h = harness();
    open_review_tab(&mut h);
    // Both ask for the password in a dialog first; none is set here.
    click(&mut h, "Protect sheet");
    click(&mut h, "Apply");
    assert!(sheet_protected(&h));
    click(&mut h, "Unprotect sheet");
    click(&mut h, "Apply");
    assert!(!sheet_protected(&h));
}
#[test]
fn reaches_review_allow_edit_ranges() {
    let mut h = harness();
    open_review_tab(&mut h);
    click(&mut h, "Allow edit ranges");
    click(&mut h, "Apply");
    ok(&h);
    assert_eq!(value_at(h.state(), "A1"), Value::Blank);
}
#[test]
fn reaches_review_lock_cell() {
    let mut h = harness();
    open_review_tab(&mut h);
    assert!(a1_locked(&h));
    click(&mut h, "Lock cells");
    assert!(a1_locked(&h));
    ok(&h);
}
