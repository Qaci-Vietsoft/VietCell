//! Independent QA scenario tests for `fix-range-field-prefill-selection` (RT-X-10), written from
//! the approved proposal and the `ui/dialogs-and-panes` delta only, before the fix exists.
//!
//! Requirement under test: "A field prefilled from the selection is replaced by typing". Every
//! test drives the interface the way a person does: it selects cells on the grid, opens a real
//! parameter dialog from the ribbon or the File backstage, types with keyboard events, confirms
//! with the dialog's Apply button, and then reads what the command actually did -- the stored
//! workbook state and the command outcome -- or the field text exposed through AccessKit.
//!
//! Dialogs used, chosen because their fields are filled from the selection today:
//! - Khoá vùng (File > Lock range, `collab.lockRange`): first field "Vùng cần khóa" is filled with
//!   the selected range and has focus when the dialog opens.
//! - Lưu kịch bản (Data > Save Scenario, `whatif.scenarioSave`): the second field "Ô thay đổi" is
//!   filled with the selected range; the first field (scenario name) is not selection-derived.
//! - Thêm vào từ điển (Review > Add to dictionary, `review.addWord`): its only field is empty.

use crate::support::harness;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;
use vietcell_ui::Shell;

/// The Vietnamese text a person sees for a catalogue key.
fn label(key: &str) -> String {
    Catalogue::vietnamese().unwrap().translate(key).to_owned()
}

/// The interface at a size where every dialog used here fits without scrolling.
fn wide_harness() -> Harness<'static, Shell> {
    let mut h = harness();
    h.set_size(egui::vec2(1920.0, 900.0));
    h.run();
    h
}

/// Click one cell on the grid, then extend the selection downwards with Shift+ArrowDown.
fn select_cells_down(h: &mut Harness<'static, Shell>, first: &str, extra_rows: usize) {
    h.get_by_label(&format!("Ô {first}")).click();
    h.run();
    for _ in 0..extra_rows {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
        h.run();
    }
}

/// File > Khoá vùng, the way `files.rs` reaches it.
fn open_lock_range(h: &mut Harness<'static, Shell>) {
    h.get_by_label(&label("File")).click();
    h.run();
    h.get_by_label(&label("Lock range")).scroll_to_me();
    h.run();
    h.get_by_label(&label("Lock range")).click();
    h.run();
}

/// Data > Lưu kịch bản.
fn open_save_scenario(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Tab, &label("Data"))
        .click();
    h.run();
    h.get_by_label(&label("Save Scenario")).click();
    h.run();
}

/// Review > Thêm vào từ điển.
fn open_add_to_dictionary(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Tab, &label("Review"))
        .click();
    h.run();
    h.get_by_label(&label("Add to dictionary")).click();
    h.run();
}

/// Type text with the keyboard into whatever has focus, with no pointer interaction.
fn type_keys(h: &mut Harness<'static, Shell>, text: &str) {
    h.event(egui::Event::Text(text.to_owned()));
    h.run();
}

/// Confirm the open dialog with its Apply button.
fn apply(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(egui::Role::Button, &label("Apply"))
        .click();
    h.run();
}

/// The text a dialog field currently shows, read through AccessKit.
fn field_text(h: &Harness<'static, Shell>, field: &str) -> String {
    h.get_by_role_and_label(egui::Role::TextInput, field)
        .value()
        .unwrap_or_default()
}

fn field_is_focused(h: &Harness<'static, Shell>, field: &str) -> bool {
    h.get_by_role_and_label(egui::Role::TextInput, field)
        .is_focused()
}

/// The (anchor, focus) character indices of the field's text selection, if it has one.
fn field_selection(h: &Harness<'static, Shell>, field: &str) -> Option<(usize, usize)> {
    h.get_by_role_and_label(egui::Role::TextInput, field)
        .accesskit_node()
        .raw_text_selection()
        .map(|s| (s.anchor.character_index, s.focus.character_index))
}

/// Whether the field's whole text is selected (in either direction).
fn whole_text_selected(h: &Harness<'static, Shell>, field: &str) -> bool {
    let len = field_text(h, field).chars().count();
    matches!(field_selection(h, field), Some((a, b)) if len > 0 && a.min(b) == 0 && a.max(b) == len)
}

/// Assert the last executed command completed, showing what happened otherwise.
fn assert_completed(h: &Harness<'static, Shell>, context: &str) {
    let outcome = h.state().last_outcome();
    assert!(
        outcome.is_some_and(|o| o.outcome.is_complete()),
        "{context}: the command must complete, got {outcome:?}",
    );
}

/// The stored text of a workbook-level defined name, where these commands persist their state.
fn stored_name(h: &Harness<'static, Shell>, name: &str) -> String {
    let document = h.state().session().active_document().unwrap();
    let book: &Workbook = document.content().as_any().downcast_ref().unwrap();
    book.names
        .iter()
        .find(|n| n.scope.is_none() && n.name.eq_ignore_ascii_case(name))
        .map(|n| n.formula.clone())
        .unwrap_or_default()
}

/// Range locks are stored as JSON in the hidden name `_vc_locks`.
fn stored_locks(h: &Harness<'static, Shell>) -> String {
    stored_name(h, "_vc_locks")
}

/// Scenarios are stored as quoted JSON (quotes doubled) in the hidden name `_sc_scenarios`.
fn stored_scenarios(h: &Harness<'static, Shell>) -> String {
    stored_name(h, "_sc_scenarios")
}

/// Press the primary button at `pos` and release it, the same events `Node::click` sends but at
/// an exact point instead of the node centre.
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

/// The on-screen point of the caret boundary just before character `index` of a single-line
/// field, computed from the AccessKit `TextRun` egui publishes for the field: its bounds (in
/// physical pixels) plus the per-character positions (in points, relative to the run start).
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
    let offset = f64::from(positions[index]);
    let x = bounds.x0 / ppp + offset;
    let y = (bounds.y0 + bounds.y1) / 2.0 / ppp;
    egui::pos2(x as f32, y as f32)
}

/// Scenario "Typing into the initially focused prefilled field replaces it".
///
/// GIVEN A1 is selected, WHEN Khoá vùng opens (its first field is filled from the selection) and
/// the user types `B2:C3` without touching the pointer and confirms, THEN the lock is created on
/// `B2:C3`, not on `A1B2:C3`.
#[test]
fn typing_into_initially_focused_prefilled_field_replaces_the_suggestion() {
    let mut h = wide_harness();
    select_cells_down(&mut h, "A1", 0);
    open_lock_range(&mut h);
    let field = label("Range to lock");
    assert_eq!(
        field_text(&h, &field),
        "A1",
        "precondition: the first field must be filled from the selection"
    );
    assert!(
        field_is_focused(&h, &field),
        "precondition: the prefilled field must have focus when the dialog opens"
    );

    // No pointer interaction between opening the dialog and typing.
    type_keys(&mut h, "B2:C3");
    let shown = field_text(&h, &field);
    apply(&mut h);

    assert_completed(
        &h,
        &format!("lock range with the field showing `{shown}` after typing `B2:C3`"),
    );
    let locks = stored_locks(&h);
    assert!(
        locks.contains("\"range\":\"B2:C3\""),
        "the command must run with exactly the typed `B2:C3`; field showed `{shown}`, stored locks: {locks}"
    );
    assert!(
        !locks.contains("A1B2"),
        "the typed text must not be appended to the suggestion; stored locks: {locks}"
    );
}

/// Scenario "Reaching a prefilled field by Tab selects it whole".
///
/// GIVEN Lưu kịch bản, whose second field is filled from the selection (B2), WHEN the user moves
/// to it with Tab and types `C3`, THEN `C3` replaces the prefilled value and the scenario is saved
/// for C3.
#[test]
fn tabbing_to_a_prefilled_field_and_typing_replaces_the_suggestion() {
    let mut h = wide_harness();
    select_cells_down(&mut h, "B2", 0);
    open_save_scenario(&mut h);
    let field = label("Changing cells");
    assert_eq!(
        field_text(&h, &field),
        "B2",
        "precondition: the second field must be filled from the selection"
    );
    assert!(
        !field_is_focused(&h, &field),
        "precondition: the prefilled field must not be the one focused at open"
    );

    h.key_press(egui::Key::Tab);
    h.run();
    assert!(
        field_is_focused(&h, &field),
        "Tab from the first field must reach the changing-cells field"
    );
    type_keys(&mut h, "C3");

    assert_eq!(
        field_text(&h, &field),
        "C3",
        "the typed reference must replace the prefilled `B2`"
    );
    apply(&mut h);
    assert_completed(
        &h,
        "save scenario after replacing the changing cells by Tab",
    );
    let scenarios = stored_scenarios(&h);
    assert!(
        scenarios.contains("\"\"cells\"\":[\"\"C3\"\"]"),
        "the scenario must be saved for exactly C3; stored: {scenarios}"
    );
}

/// Scenario "Clicking into a prefilled field from outside selects it whole".
///
/// GIVEN Lưu kịch bản with the selection-filled field "Ô thay đổi" not focused, WHEN the user
/// clicks that field and types `C3`, THEN `C3` replaces the prefilled value.
#[test]
fn clicking_into_an_unfocused_prefilled_field_and_typing_replaces_the_suggestion() {
    let mut h = wide_harness();
    select_cells_down(&mut h, "B2", 0);
    open_save_scenario(&mut h);
    let field = label("Changing cells");
    assert_eq!(
        field_text(&h, &field),
        "B2",
        "precondition: the field must be filled from the selection"
    );
    assert!(
        !field_is_focused(&h, &field),
        "precondition: the field must not have focus before the click"
    );

    h.get_by_role_and_label(egui::Role::TextInput, &field)
        .click();
    h.run();
    assert!(
        field_is_focused(&h, &field),
        "clicking the field must focus it"
    );
    type_keys(&mut h, "C3");

    assert_eq!(
        field_text(&h, &field),
        "C3",
        "the typed reference must replace the prefilled `B2`"
    );
    apply(&mut h);
    assert_completed(&h, "save scenario after clicking into the changing cells");
    let scenarios = stored_scenarios(&h);
    assert!(
        scenarios.contains("\"\"cells\"\":[\"\"C3\"\"]"),
        "the scenario must be saved for exactly C3; stored: {scenarios}"
    );
}

/// Scenario "Clicking inside the focused field edits in place".
///
/// GIVEN the focused field shows `A1:A5` with all of its text selected, WHEN the user clicks
/// between the `A` and the `5` of the second reference and types `1`, THEN the field shows
/// `A1:A15`.
///
/// The GIVEN is the field that has focus when Khoá vùng opens over the selection A1:A5 -- the
/// field this change makes select its prefilled value -- checked through the AccessKit text
/// selection before clicking. This guards against a fix that keeps reselecting the initially
/// focused field. The click is a real pointer press/release at the exact caret boundary before
/// character 4 (`5`), computed from the AccessKit `TextRun` character positions egui publishes
/// for the field.
#[test]
fn clicking_inside_the_focused_prefilled_field_places_the_caret_for_in_place_editing() {
    let mut h = wide_harness();
    select_cells_down(&mut h, "A1", 4);
    open_lock_range(&mut h);
    let field = label("Range to lock");
    assert!(
        field_is_focused(&h, &field),
        "precondition: the prefilled field must have focus when the dialog opens"
    );
    assert_eq!(
        field_text(&h, &field),
        "A1:A5",
        "precondition: the field must show the selection A1:A5"
    );
    assert!(
        whole_text_selected(&h, &field),
        "precondition: the field's whole text must be selected, selection is {:?}",
        field_selection(&h, &field)
    );

    // "A1:A5": characters A(0) 1(1) :(2) A(3) 5(4); click on the boundary before the `5`.
    let point = caret_point_before(&h, &field, 4);
    click_at(&mut h, point);
    assert!(
        field_is_focused(&h, &field),
        "the field must keep focus after a click inside it"
    );
    type_keys(&mut h, "1");

    assert_eq!(
        field_text(&h, &field),
        "A1:A15",
        "a click inside the focused field must place the caret, not reselect the whole value"
    );
    apply(&mut h);
    assert_completed(&h, "lock range A1:A15 after editing in place");
    let locks = stored_locks(&h);
    assert!(
        locks.contains("\"range\":\"A1:A15\""),
        "the lock must be created on exactly A1:A15; stored locks: {locks}"
    );
}

/// Scenario "Empty fields are unaffected".
///
/// WHEN Thêm vào từ điển opens with a selection on the grid but no selection-derived value in its
/// first field, and the user types, THEN the field contains exactly what was typed.
#[test]
fn typing_into_an_empty_first_field_keeps_exactly_the_typed_text() {
    let mut h = wide_harness();
    select_cells_down(&mut h, "B2", 1);
    open_add_to_dictionary(&mut h);
    let field = label("Word to add to the dictionary");
    assert_eq!(
        field_text(&h, &field),
        "",
        "precondition: the first field must have no selection-derived value"
    );
    assert!(
        field_is_focused(&h, &field),
        "precondition: the first field must have focus when the dialog opens"
    );

    type_keys(&mut h, "vietcell");

    assert_eq!(
        field_text(&h, &field),
        "vietcell",
        "the field must contain exactly what was typed"
    );
    apply(&mut h);
    assert_completed(&h, "add the typed word to the dictionary");
}
