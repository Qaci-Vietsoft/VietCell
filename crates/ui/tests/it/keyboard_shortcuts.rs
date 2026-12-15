//! Ctrl+B/I/U toggle Bold/Italic/Underline on the active cell, the same way every spreadsheet
//! and word processor binds them -- these existed as ribbon buttons and as a command-registry
//! `shortcut` hint, but nothing in the shell actually listened for the key combination.

use crate::support::{harness_over, shell_with};
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use vietcell_core::style::{Style, Underline};
use vietcell_model::Workbook;
use vietcell_ui::Shell;

fn harness() -> Harness<'static, Shell> {
    let mut h = harness_over(shell_with("A1", "8,75"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h
}

fn style(h: &Harness<'static, Shell>) -> Style {
    let d = h.state().session().active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    b.styles
        .get(
            b.sheets()
                .first()
                .unwrap()
                .cells
                .get("A1".parse().unwrap())
                .style,
        )
        .clone()
}

#[test]
fn ctrl_b_toggles_bold() {
    let mut h = harness();
    assert!(!style(&h).font.bold);
    h.key_press_modifiers(Modifiers::COMMAND, Key::B);
    h.run();
    assert!(style(&h).font.bold, "Ctrl+B must turn bold on");
    h.key_press_modifiers(Modifiers::COMMAND, Key::B);
    h.run();
    assert!(!style(&h).font.bold, "Ctrl+B again must turn it back off");
}

#[test]
fn ctrl_i_toggles_italic() {
    let mut h = harness();
    h.key_press_modifiers(Modifiers::COMMAND, Key::I);
    h.run();
    assert!(style(&h).font.italic, "Ctrl+I must turn italic on");
}

#[test]
fn ctrl_u_toggles_underline() {
    let mut h = harness();
    h.key_press_modifiers(Modifiers::COMMAND, Key::U);
    h.run();
    assert_eq!(
        style(&h).font.underline,
        Underline::Single,
        "Ctrl+U must turn single underline on",
    );
}

#[test]
fn the_shortcuts_do_not_fire_while_editing_a_cells_text() {
    let mut h = harness();
    h.key_press(Key::F2); // enters cell-edit mode on the active cell
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::B);
    h.run();
    assert!(
        !style(&h).font.bold,
        "Ctrl+B must not bold the whole cell while its text is being edited",
    );
}
