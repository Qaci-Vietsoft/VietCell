//! That undo and redo are interface paths to the history commands, by keyboard and by control.

use crate::support::{active_cell, harness, type_and_commit, value_at};
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use vietcell_core::value::Value;

#[test]
fn undo_restores_the_cell_and_the_selection_and_redo_reapplies_it() {
    let mut harness = harness();

    // Move off the first cell, so undo has a selection to restore as well as content.
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(active_cell(harness.state()).to_a1(), "B1");

    type_and_commit(&mut harness, "7,5");
    assert_eq!(value_at(harness.state(), "B1"), Value::Number(7.5));

    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    harness.run();
    assert_eq!(
        value_at(harness.state(), "B1"),
        Value::Blank,
        "undo must restore what the cell held before the edit",
    );
    assert_eq!(
        active_cell(harness.state()).to_a1(),
        "B1",
        "and must leave the selection where the edit happened, so the next action is predictable",
    );

    harness.key_press_modifiers(Modifiers::COMMAND, Key::Y);
    harness.run();
    assert_eq!(
        value_at(harness.state(), "B1"),
        Value::Number(7.5),
        "redo must reapply it",
    );
}

#[test]
fn undo_is_reachable_by_a_control_as_well_as_by_the_keyboard() {
    let mut harness = harness();
    type_and_commit(&mut harness, "7,5");
    assert_eq!(value_at(harness.state(), "A1"), Value::Number(7.5));

    // "Hoàn tác" is the catalogue's wording for Undo; the control carries it as its name.
    harness.get_by_label("Hoàn tác").click();
    harness.run();
    assert_eq!(
        value_at(harness.state(), "A1"),
        Value::Blank,
        "clicking the undo control must do what the shortcut does, through the same command",
    );
}
