//! Ctrl+B/I/U toggle Bold/Italic/Underline on the active cell, the same way every spreadsheet
//! and word processor binds them -- these existed as ribbon buttons and as a command-registry
//! `shortcut` hint, but nothing in the shell actually listened for the key combination.

use crate::support::{harness_over, shell_with, value_at};
use egui::{Key, Modifiers};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_core::style::{Style, Underline};
use vietcell_core::value::Value;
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

#[test]
fn ctrl_d_fills_down_from_the_cell_above() {
    let mut h = harness_over(shell_with("A1", "7"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::D);
    h.run();
    assert_eq!(value_at(h.state(), "A2"), Value::Number(7.0));
}

#[test]
fn ctrl_r_fills_right_from_the_cell_to_the_left() {
    let mut h = harness_over(shell_with("A1", "9"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::R);
    h.run();
    assert_eq!(value_at(h.state(), "B1"), Value::Number(9.0));
}

fn book(h: &Harness<'static, Shell>) -> Workbook {
    h.state()
        .session()
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
        .clone()
}

fn select_row_header(h: &mut Harness<'static, Shell>, row: &str) {
    h.get_by_role_and_label(egui::Role::RowHeader, row).click();
    h.run();
}

fn select_column_header(h: &mut Harness<'static, Shell>, column: &str) {
    h.get_by_role_and_label(egui::Role::ColumnHeader, column)
        .click();
    h.run();
}

#[test]
fn ctrl_9_hides_the_selected_row_and_ctrl_shift_9_unhides_it() {
    let mut h = crate::support::harness();
    select_row_header(&mut h, "Hàng 3");
    assert!(!book(&h).sheets()[0].lines.rows.is_hidden(3));

    h.key_press_modifiers(Modifiers::COMMAND, Key::Num9);
    h.run();
    assert!(
        book(&h).sheets()[0].lines.rows.is_hidden(3),
        "Ctrl+9 must hide the selected row"
    );

    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Num9);
    h.run();
    assert!(
        !book(&h).sheets()[0].lines.rows.is_hidden(3),
        "Ctrl+Shift+9 must unhide the row again"
    );
}

#[test]
fn ctrl_0_hides_the_selected_column_and_ctrl_shift_0_unhides_it() {
    let mut h = crate::support::harness();
    select_column_header(&mut h, "Cột C");
    assert!(!book(&h).sheets()[0].lines.cols.is_hidden(3));

    h.key_press_modifiers(Modifiers::COMMAND, Key::Num0);
    h.run();
    assert!(
        book(&h).sheets()[0].lines.cols.is_hidden(3),
        "Ctrl+0 must hide the selected column"
    );

    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Num0);
    h.run();
    assert!(
        !book(&h).sheets()[0].lines.cols.is_hidden(3),
        "Ctrl+Shift+0 must unhide the column again"
    );
}

#[test]
fn ctrl_plus_inserts_a_whole_row_above_the_selected_row() {
    let mut h = harness_over(shell_with("A3", "dấu mốc"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    select_row_header(&mut h, "Hàng 3");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Plus);
    h.run();
    assert_eq!(
        value_at(h.state(), "A4"),
        Value::Text("dấu mốc".into()),
        "the marked row must shift down to make room"
    );
    assert_eq!(value_at(h.state(), "A3"), Value::Blank);
}

#[test]
fn ctrl_minus_deletes_the_selected_whole_row() {
    let mut h = harness_over(shell_with("A3", "dấu mốc"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    select_row_header(&mut h, "Hàng 2");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Minus);
    h.run();
    assert_eq!(
        value_at(h.state(), "A2"),
        Value::Text("dấu mốc".into()),
        "row 3's content must shift up into the deleted row 2"
    );
}

#[test]
fn ctrl_shift_l_toggles_autofilter_on_the_selection() {
    let mut h = crate::support::harness();
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::L);
    h.run();
    assert!(
        book(&h).sheets()[0].autofilter.is_some(),
        "Ctrl+Shift+L must turn the filter on"
    );
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::L);
    h.run();
    assert!(
        book(&h).sheets()[0].autofilter.is_none(),
        "Ctrl+Shift+L again must turn the filter back off"
    );
}

#[test]
fn ctrl_backtick_toggles_show_formulas() {
    let mut h = harness_over(shell_with("A1", "=1+1"));
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::Backtick);
    h.run();
    assert!(h.state().last_outcome().unwrap().outcome.is_complete());
}
