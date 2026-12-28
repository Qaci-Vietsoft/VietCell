//! Additional black-box QA checks for `fix-range-field-prefill-selection` (RT-X-10), written by the
//! independent testing agent from the approved proposal and the `ui/dialogs-and-panes` delta only.
//!
//! Requirement: "A field prefilled from the selection is replaced by typing". These checks extend
//! the scenario tests in `prefill_selection_scenarios.rs` to more dialogs and more ways of reaching
//! a field. Every check drives the interface as a person does (grid clicks, ribbon clicks,
//! keyboard events, the dialog's own buttons) and reads the result through AccessKit or through
//! the command outcome and workbook state.
//!
//! Typing is sent one character per frame, so a fix that re-selects the whole value on every
//! frame or keypress while the field is focused fails here, which a single `Event::Text` holding
//! the whole string cannot reveal.
//!
//! Fields that show `A1` whatever the selection is (data table input cells, consolidate
//! destination, descriptive statistics output) are defaults, not selection-derived, and are not
//! asserted on. Subtotal has no text field and is not covered.

use crate::support::{harness, type_and_commit, value_at};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use vietcell_core::value::Value;
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;
use vietcell_ui::Shell;

fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}

fn wide_harness() -> Harness<'static, Shell> {
    let mut h = harness();
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h
}

/// Click `first` on the grid and extend the selection `extra_rows` rows down with Shift+Down.
fn select_cells_down(h: &mut Harness<'static, Shell>, first: &str, extra_rows: usize) {
    h.get_by_label(&format!("Ô {first}")).click();
    h.run();
    for _ in 0..extra_rows {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
        h.run();
    }
}

/// Open a ribbon tab and click one of its commands.
fn open_from_tab(h: &mut Harness<'static, Shell>, tab: &str, command: &str) {
    h.get_by_role_and_label(egui::Role::Tab, &label(tab))
        .click();
    h.run();
    h.get_by_label(&label(command)).click();
    h.run();
}

/// File > Khoá vùng.
fn open_lock_range(h: &mut Harness<'static, Shell>) {
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Lock range")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Lock range")).click();
    h.run();
}

/// Type `text` one character per frame into whatever has focus, with no pointer interaction.
fn type_chars(h: &mut Harness<'static, Shell>, text: &str) {
    for c in text.chars() {
        h.event(egui::Event::Text(c.to_string()));
        h.run();
    }
}

fn press(h: &mut Harness<'static, Shell>, key: egui::Key) {
    h.key_press(key);
    h.run();
}

fn apply(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
}

fn field_exists(h: &Harness<'static, Shell>, field: &str) -> bool {
    h.query_by_role_and_label(egui::Role::TextInput, field)
        .is_some()
}

fn field_text(h: &Harness<'static, Shell>, field: &str) -> String {
    h.get_by_role_and_label(egui::Role::TextInput, field)
        .value()
        .unwrap_or_default()
}

fn field_is_focused(h: &Harness<'static, Shell>, field: &str) -> bool {
    h.get_by_role_and_label(egui::Role::TextInput, field)
        .is_focused()
}

fn field_selection(h: &Harness<'static, Shell>, field: &str) -> Option<(usize, usize)> {
    h.get_by_role_and_label(egui::Role::TextInput, field)
        .accesskit_node()
        .raw_text_selection()
        .map(|s| (s.anchor.character_index, s.focus.character_index))
}

fn whole_text_selected(h: &Harness<'static, Shell>, field: &str) -> bool {
    let len = field_text(h, field).chars().count();
    matches!(field_selection(h, field), Some((a, b)) if len > 0 && a.min(b) == 0 && a.max(b) == len)
}

/// Precondition shared by most checks: `field` shows `value`, has focus, and is wholly selected.
fn assert_focused_and_wholly_selected(h: &Harness<'static, Shell>, field: &str, value: &str) {
    assert_eq!(field_text(h, field), value, "precondition: `{field}` value");
    assert!(field_is_focused(h, field), "`{field}` must have focus");
    assert!(
        whole_text_selected(h, field),
        "`{field}` showing `{value}` must be wholly selected, selection is {:?}",
        field_selection(h, field)
    );
}

fn assert_completed(h: &Harness<'static, Shell>, context: &str) {
    let outcome = h.state().last_outcome();
    assert!(
        outcome.is_some_and(|o| o.outcome.is_complete()),
        "{context}: the command must complete, got {outcome:?}",
    );
}

fn stored_locks(h: &Harness<'static, Shell>) -> String {
    let document = h.state().session().active_document().unwrap();
    let book: &Workbook = document.content().as_any().downcast_ref().unwrap();
    book.names
        .iter()
        .find(|n| n.scope.is_none() && n.name.eq_ignore_ascii_case("_vc_locks"))
        .map(|n| n.formula.clone())
        .unwrap_or_default()
}

/// Press and release the primary button at an exact point.
fn click_at(h: &mut Harness<'static, Shell>, pos: egui::Pos2) {
    h.event(egui::Event::PointerMoved(pos));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        });
    }
    h.run();
}

/// The on-screen caret boundary just before character `index` of a single-line field, from the
/// AccessKit `TextRun` egui publishes (bounds in physical pixels, positions in points).
fn caret_point_before(h: &Harness<'static, Shell>, field: &str, index: usize) -> egui::Pos2 {
    let ppp = f64::from(h.ctx.pixels_per_point());
    let node = h.get_by_role_and_label(egui::Role::TextInput, field);
    let run = node
        .accesskit_node()
        .children()
        .find(|c| c.role() == egui::Role::TextRun)
        .expect("a text field publishes a TextRun child");
    let bounds = run.bounding_box().expect("the TextRun has bounds");
    let positions = run
        .data()
        .character_positions()
        .expect("the TextRun publishes character positions");
    let x = bounds.x0 / ppp + f64::from(positions[index]);
    let y = (bounds.y0 + bounds.y1) / 2.0 / ppp;
    egui::pos2(x as f32, y as f32)
}

/// Goal Seek: A1 holds `=A2*2`, A2 holds 5, and B2:B3 is selected when the dialog opens.
fn goal_seek_over_b2_b3() -> Harness<'static, Shell> {
    let mut h = wide_harness();
    type_and_commit(&mut h, "=A2*2");
    h.get_by_label("Ô A2").click();
    h.run();
    type_and_commit(&mut h, "5");
    select_cells_down(&mut h, "B2", 1);
    open_from_tab(&mut h, "Data", "Goal Seek");
    h
}

/// Scenario 1 on Goal Seek: the initially focused prefilled field is replaced by keyboard-only
/// typing, and the whole dialog can then be filled with Tab and confirmed.
#[test]
fn goal_seek_first_field_is_replaced_by_typing_and_the_command_uses_the_typed_cell() {
    let mut h = goal_seek_over_b2_b3();
    let target = label("Target formula cell");
    let prefill = field_text(&h, &target);
    assert!(
        !prefill.is_empty(),
        "precondition: the first field is prefilled from the selection"
    );
    assert_focused_and_wholly_selected(&h, &target, &prefill);

    type_chars(&mut h, "A1");
    assert_eq!(
        field_text(&h, &target),
        "A1",
        "typing must replace `{prefill}`"
    );
    press(&mut h, egui::Key::Tab);
    type_chars(&mut h, "20");
    press(&mut h, egui::Key::Tab);
    type_chars(&mut h, "A2");
    assert_eq!(field_text(&h, &label("Target value")), "20");
    assert_eq!(field_text(&h, &label("Changing input cell")), "A2");
    apply(&mut h);

    assert_completed(&h, "goal seek A1 -> 20 by changing A2");
    assert_eq!(value_at(h.state(), "A2"), Value::Number(10.0));
}

/// Scenario 1 on Data Table, Consolidate, Descriptive Statistics: each first field is filled with
/// the selection B2:B3, wholly selected at open, and replaced by keyboard-only typing.
#[test]
fn data_table_consolidate_and_describe_first_fields_are_replaced_by_typing() {
    // Data table: keep the table range clear of the default A1 input cells.
    let mut h = wide_harness();
    select_cells_down(&mut h, "B2", 1);
    open_from_tab(&mut h, "Data", "Data Table");
    let field = label("Data table range");
    assert_focused_and_wholly_selected(&h, &field, "B2:B3");
    type_chars(&mut h, "C1:D2");
    assert_eq!(field_text(&h, &field), "C1:D2");
    apply(&mut h);
    assert_completed(&h, "data table on C1:D2");

    // Consolidate B1:B2 (10, 20) into the default destination.
    let mut h = wide_harness();
    h.get_by_label("Ô B1").click();
    h.run();
    type_and_commit(&mut h, "10");
    h.get_by_label("Ô B2").click();
    h.run();
    type_and_commit(&mut h, "20");
    select_cells_down(&mut h, "B2", 1);
    open_from_tab(&mut h, "Data", "Consolidate");
    let field = label("Source ranges");
    assert_focused_and_wholly_selected(&h, &field, "B2:B3");
    type_chars(&mut h, "B1:B2");
    assert_eq!(field_text(&h, &field), "B1:B2");
    apply(&mut h);
    assert_completed(&h, "consolidate B1:B2");

    // Descriptive statistics over A1:A3 = 1, 2, 3.
    let mut h = wide_harness();
    for (cell, text) in [("A1", "1"), ("A2", "2"), ("A3", "3")] {
        h.get_by_label(&format!("Ô {cell}")).click();
        h.run();
        type_and_commit(&mut h, text);
    }
    select_cells_down(&mut h, "B2", 1);
    open_from_tab(&mut h, "Data", "Descriptive Statistics");
    let field = label("Input numeric range");
    assert_focused_and_wholly_selected(&h, &field, "B2:B3");
    type_chars(&mut h, "A1:A3");
    assert_eq!(field_text(&h, &field), "A1:A3");
    apply(&mut h);
    assert_completed(&h, "describe A1:A3");
}

/// Scenario 1 on Clear sparkline (its only field) after inserting sparklines from A1:A2.
#[test]
fn clear_sparkline_field_is_replaced_by_typing() {
    let mut h = wide_harness();
    select_cells_down(&mut h, "A1", 1);
    open_from_tab(&mut h, "Insert", "Sparklines");
    h.get_by_label("Đường (Line)").click();
    h.run();
    open_from_tab(&mut h, "Insert", "Clear sparkline");
    let field = label("Range to clear sparklines from");
    let prefill = field_text(&h, &field);
    assert!(
        !prefill.is_empty(),
        "precondition: the field is prefilled from the selection"
    );
    assert_focused_and_wholly_selected(&h, &field, &prefill);
    type_chars(&mut h, "B1:B2");
    assert_eq!(
        field_text(&h, &field),
        "B1:B2",
        "typing must replace `{prefill}`"
    );
    apply(&mut h);
    assert_completed(&h, "clear sparklines from B1:B2");
}

/// Scenario 1 with a multi-cell selection, typed one character per frame, and a value that would
/// stay a valid but wrong address if appended (`A1:A5` + `0` = `A1:A50`).
#[test]
fn lock_range_multi_cell_prefill_is_replaced_character_by_character() {
    let mut h = wide_harness();
    select_cells_down(&mut h, "A1", 4);
    open_lock_range(&mut h);
    let field = label("Range to lock");
    assert_focused_and_wholly_selected(&h, &field, "A1:A5");
    type_chars(&mut h, "0");
    assert_eq!(
        field_text(&h, &field),
        "0",
        "the first keystroke must replace the suggestion"
    );
    press(&mut h, egui::Key::Backspace);
    type_chars(&mut h, "C2:D4");
    assert_eq!(field_text(&h, &field), "C2:D4");
    apply(&mut h);
    assert_completed(&h, "lock range C2:D4");
    let locks = stored_locks(&h);
    assert!(
        locks.contains("\"range\":\"C2:D4\""),
        "stored locks: {locks}"
    );
}

/// Ordinary text-field behaviour: Home or End first collapses the selection, so typing inserts
/// at the caret instead of replacing, on every following keystroke as well.
#[test]
fn home_or_end_before_typing_inserts_at_the_caret_like_an_ordinary_field() {
    let mut h = wide_harness();
    select_cells_down(&mut h, "A1", 4);
    open_lock_range(&mut h);
    let field = label("Range to lock");
    assert_focused_and_wholly_selected(&h, &field, "A1:A5");
    press(&mut h, egui::Key::Home);
    type_chars(&mut h, "$$");
    assert_eq!(
        field_text(&h, &field),
        "$$A1:A5",
        "Home then typing inserts at the start"
    );
    h.get_by_label(&label("Cancel")).click();
    h.run();
    assert!(!field_exists(&h, &field), "Cancel closes the dialog");

    open_lock_range(&mut h);
    assert_focused_and_wholly_selected(&h, &field, "A1:A5");
    press(&mut h, egui::Key::End);
    type_chars(&mut h, "0");
    assert_eq!(
        field_text(&h, &field),
        "A1:A50",
        "End then typing appends at the end"
    );
    apply(&mut h);
    assert_completed(&h, "lock range A1:A50");
    let locks = stored_locks(&h);
    assert!(
        locks.contains("\"range\":\"A1:A50\""),
        "stored locks: {locks}"
    );
}

/// "Whenever that field receives keyboard focus": Tab away from the initially focused field to
/// an empty one, then Shift+Tab back; the prefilled value is selected again and replaced.
#[test]
fn shift_tab_back_into_the_prefilled_first_field_selects_it_whole_again() {
    let mut h = goal_seek_over_b2_b3();
    let target = label("Target formula cell");
    let value_field = label("Target value");
    let prefill = field_text(&h, &target);
    assert_focused_and_wholly_selected(&h, &target, &prefill);

    press(&mut h, egui::Key::Tab);
    assert!(
        field_is_focused(&h, &value_field),
        "Tab reaches the target value field"
    );
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
    h.run();
    assert_focused_and_wholly_selected(&h, &target, &prefill);
    type_chars(&mut h, "A1");
    assert_eq!(field_text(&h, &target), "A1");
}

/// Scenario 3 on Goal Seek: click another field, then click the prefilled field from outside.
#[test]
fn clicking_back_into_the_prefilled_goal_seek_field_from_outside_selects_it_whole() {
    let mut h = goal_seek_over_b2_b3();
    let target = label("Target formula cell");
    let value_field = label("Target value");
    let prefill = field_text(&h, &target);

    h.get_by_role_and_label(egui::Role::TextInput, &value_field)
        .click();
    h.run();
    assert!(field_is_focused(&h, &value_field));
    h.get_by_role_and_label(egui::Role::TextInput, &target)
        .click();
    h.run();
    assert_focused_and_wholly_selected(&h, &target, &prefill);
    type_chars(&mut h, "A1");
    assert_eq!(
        field_text(&h, &target),
        "A1",
        "typing must replace `{prefill}`"
    );
}

/// Scenario 4 on Consolidate: a click inside the focused, wholly selected `B2:B3` before the `3`
/// places the caret, and typing `1` gives `B2:B13`; a second keystroke continues in place.
#[test]
fn clicking_inside_the_focused_consolidate_field_edits_in_place() {
    let mut h = wide_harness();
    select_cells_down(&mut h, "B2", 1);
    open_from_tab(&mut h, "Data", "Consolidate");
    let field = label("Source ranges");
    assert_focused_and_wholly_selected(&h, &field, "B2:B3");

    // "B2:B3": B(0) 2(1) :(2) B(3) 3(4).
    let point = caret_point_before(&h, &field, 4);
    click_at(&mut h, point);
    assert!(
        field_is_focused(&h, &field),
        "the field keeps focus after a click inside it"
    );
    type_chars(&mut h, "1");
    assert_eq!(field_text(&h, &field), "B2:B13");
    type_chars(&mut h, "0");
    assert_eq!(
        field_text(&h, &field),
        "B2:B103",
        "later keystrokes keep editing in place"
    );
}

/// Close and reopen: after Cancel, a new selection's prefill is wholly selected again on the next
/// opening and replaced by typing (no state left over from the first opening).
#[test]
fn reopening_a_dialog_with_a_new_selection_selects_the_new_prefill_whole() {
    let mut h = wide_harness();
    select_cells_down(&mut h, "B2", 1);
    open_from_tab(&mut h, "Data", "Descriptive Statistics");
    let field = label("Input numeric range");
    assert_focused_and_wholly_selected(&h, &field, "B2:B3");
    type_chars(&mut h, "Z");
    h.get_by_label(&label("Cancel")).click();
    h.run();
    assert!(!field_exists(&h, &field), "Cancel closes the dialog");

    select_cells_down(&mut h, "D4", 2);
    open_from_tab(&mut h, "Data", "Descriptive Statistics");
    assert_focused_and_wholly_selected(&h, &field, "D4:D6");
    type_chars(&mut h, "E1:E2");
    assert_eq!(field_text(&h, &field), "E1:E2");
}

/// Scenario 2 with a multi-cell selection, typed one character per frame.
#[test]
fn tabbing_to_the_multi_cell_changing_cells_field_replaces_it_character_by_character() {
    let mut h = wide_harness();
    select_cells_down(&mut h, "B2", 1);
    open_from_tab(&mut h, "Data", "Save Scenario");
    let field = label("Changing cells");
    assert_eq!(
        field_text(&h, &field),
        "B2:B3",
        "precondition: prefilled from the selection"
    );
    assert!(!field_is_focused(&h, &field));

    press(&mut h, egui::Key::Tab);
    assert_focused_and_wholly_selected(&h, &field, "B2:B3");
    type_chars(&mut h, "C3:C4");
    assert_eq!(field_text(&h, &field), "C3:C4");
    apply(&mut h);
    assert_completed(&h, "save scenario for C3:C4");
}

/// Scenario 5 variant: an empty field reached by Tab contains exactly what is typed.
#[test]
fn tabbing_into_an_empty_field_keeps_exactly_the_typed_text() {
    let mut h = goal_seek_over_b2_b3();
    let value_field = label("Target value");
    assert_eq!(
        field_text(&h, &value_field),
        "",
        "precondition: the field is empty"
    );
    press(&mut h, egui::Key::Tab);
    assert!(field_is_focused(&h, &value_field));
    type_chars(&mut h, "20");
    assert_eq!(field_text(&h, &value_field), "20");
}
