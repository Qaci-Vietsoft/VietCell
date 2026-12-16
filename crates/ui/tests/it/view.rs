use crate::support::harness;
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_i18n::Catalogue;
use vietcell_ui::Shell;
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}
fn open_view_tab(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Tab, &label("View"))
        .click();
    h.run();
}
fn sheet_flag(
    h: &Harness<'static, Shell>,
    flag: impl Fn(&vietcell_model::sheet::Sheet) -> bool,
) -> bool {
    let document = h.state().session().active_document().unwrap();
    let book: &vietcell_model::Workbook = document.content().as_any().downcast_ref().unwrap();
    flag(&book.sheets()[0])
}
#[test]
fn reaches_view_gridlines() {
    let mut h = harness();
    open_view_tab(&mut h);
    assert!(sheet_flag(&h, |s| s.show_gridlines));
    h.get_by_label(&label("Gridlines")).click();
    h.run();
    assert!(!sheet_flag(&h, |s| s.show_gridlines));
}
#[test]
fn reaches_view_headings() {
    let mut h = harness();
    open_view_tab(&mut h);
    assert!(sheet_flag(&h, |s| s.show_headings));
    h.get_by_label(&label("Headings")).click();
    h.run();
    assert!(!sheet_flag(&h, |s| s.show_headings));
}
#[test]
fn reaches_view_zoom100() {
    let mut h = harness();
    open_view_tab(&mut h);
    h.get_by_label("100%").click();
    h.run();
    assert_eq!(sheet_flag(&h, |s| s.view_zoom == 100), true);
}
#[test]
fn reaches_view_zoom() {
    let mut h = harness();
    open_view_tab(&mut h);
    h.get_by_label(&label("Zoom")).click();
    h.run();
    h.get_by_label("150%").click();
    h.run();
    assert!(sheet_flag(&h, |s| s.view_zoom == 150));
}
#[test]
fn reaches_view_freeze_top_row() {
    let mut h = harness();
    open_view_tab(&mut h);
    assert!(sheet_flag(&h, |s| s.freeze.is_none()));
    h.get_by_label(&label("Freeze Top Row")).click();
    h.run();
    assert!(sheet_flag(&h, |s| s.freeze.is_some()));
}
#[test]
fn reaches_view_freeze_first_column() {
    let mut h = harness();
    open_view_tab(&mut h);
    h.get_by_label(&label("Freeze First Column")).click();
    h.run();
    assert!(sheet_flag(&h, |s| s.freeze.is_some()));
}
#[test]
fn reaches_view_unfreeze_panes() {
    let mut h = harness();
    open_view_tab(&mut h);
    h.get_by_label(&label("Freeze Top Row")).click();
    h.run();
    assert!(sheet_flag(&h, |s| s.freeze.is_some()));
    h.get_by_label(&label("Unfreeze Panes")).click();
    h.run();
    assert!(sheet_flag(&h, |s| s.freeze.is_none()));
}
#[test]
fn reaches_view_normal() {
    let mut h = harness();
    open_view_tab(&mut h);
    h.get_by_label(&label("Normal view")).click();
    h.run();
    let outcome = h.state().last_outcome().unwrap();
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
}
#[test]
fn reaches_view_page_break_preview() {
    let mut h = harness();
    open_view_tab(&mut h);
    h.get_by_label(&label("Page Break Preview")).click();
    h.run();
    let outcome = h.state().last_outcome().unwrap();
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
}
#[test]
fn reaches_view_page_layout() {
    let mut h = harness();
    open_view_tab(&mut h);
    h.get_by_role_and_label(egui::Role::Button, &label("Page layout"))
        .click();
    h.run();
    let outcome = h.state().last_outcome().unwrap();
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
}
#[test]
fn reaches_view_freeze_panes() {
    let mut h = harness();
    open_view_tab(&mut h);
    assert!(sheet_flag(&h, |s| s.freeze.is_none()));
    h.get_by_label(&label("Freeze panes")).click();
    h.run();
    assert!(sheet_flag(&h, |s| s.freeze.is_some()));
}
fn ok(h: &Harness<'static, Shell>) {
    assert!(
        h.state().last_outcome().unwrap().outcome.is_complete(),
        "{:?}",
        h.state().last_outcome()
    );
}
#[test]
fn reaches_view_split() {
    let mut h = harness();
    open_view_tab(&mut h);
    h.get_by_label(&label("Split")).click();
    h.run();
    ok(&h);
    assert!(sheet_flag(&h, |s| s.freeze.is_some()));
}
#[test]
fn reaches_view_sheet_view() {
    let mut h = harness();
    open_view_tab(&mut h);
    h.get_by_label(&label("Sheet view")).click();
    h.run();
    h.get_all_by_role_and_label(egui::Role::Button, "Bố cục trang")
        .last()
        .unwrap()
        .click();
    h.run();
    ok(&h);
}
#[test]
fn reaches_view_custom_views() {
    let mut h = harness();
    open_view_tab(&mut h);
    h.get_by_label(&label("Custom Views")).click();
    h.run();
    h.get_by_label("Danh sách").click();
    h.run();
    ok(&h);
}
