use crate::support::{harness_over, shell_with};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_core::style::Style;
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;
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
fn open_tab(h: &mut Harness<'static, Shell>, key: &str) {
    h.get_by_role_and_label(egui::Role::Tab, &label(key))
        .click();
    h.run();
}
fn click(h: &mut Harness<'static, Shell>, key: &str) {
    h.get_by_label(&label(key)).click();
    h.run();
}
fn style_at(h: &Harness<'static, Shell>, address: &str) -> Style {
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    b.styles
        .get(b.sheets()[0].cells.get(address.parse().unwrap()).style)
        .clone()
}
#[test]
fn reaches_macro_record() {
    let mut h = harness();
    open_tab(&mut h, "Automate");
    click(&mut h, "Record action");
    open_tab(&mut h, "Home");
    click(&mut h, "Bold");
    assert!(style_at(&h, "A1").font.bold);
    open_tab(&mut h, "Automate");
    click(&mut h, "Record action");
    let outcome = h.state().last_outcome().unwrap();
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
}
#[test]
fn reaches_macro_play() {
    let mut h = harness();
    open_tab(&mut h, "Automate");
    click(&mut h, "Record action");
    open_tab(&mut h, "Home");
    click(&mut h, "Bold");
    open_tab(&mut h, "Automate");
    click(&mut h, "Record action");
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert!(!style_at(&h, "B1").font.bold);
    click(&mut h, "Replay action");
    assert!(style_at(&h, "B1").font.bold);
}
#[test]
fn reaches_automation_script() {
    let mut h = harness();
    open_tab(&mut h, "Automate");
    click(&mut h, "Command script");
    // The window opens with a runnable example; running it writes through registered commands.
    h.get_by_role_and_label(egui::Role::Button, "Chạy kịch bản")
        .click();
    h.run();
    assert_eq!(
        crate::support::value_at(h.state(), "A1"),
        vietcell_core::value::Value::text("Doanh thu")
    );
    assert_eq!(
        crate::support::value_at(h.state(), "A4"),
        vietcell_core::value::Value::Number(200.0)
    );
}
