//! That a cell is editable in place and in the formula bar, consistently, through one command.

use crate::support::{harness, value_at};
use egui::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use vietcell_core::value::Value;

/// The text every editable surface currently shows.
fn editable_texts<State>(harness: &egui_kittest::Harness<'_, State>) -> Vec<String> {
    harness
        .query_all(egui_kittest::kittest::by())
        .filter(|node| {
            let node = node.accesskit_node();
            matches!(node.role(), Role::TextInput | Role::MultilineTextInput)
                && !node.is_read_only()
        })
        .map(|node| node.accesskit_node().value().unwrap_or_default())
        .collect()
}

/// Whether the active document has anything to undo. Only an executed command records one.
fn can_undo(shell: &vietcell_ui::Shell) -> bool {
    match shell.session().active_document() {
        Some(document) => document.history().can_undo(),
        None => unreachable!("the shell opens a document"),
    }
}

#[test]
fn text_typed_in_one_surface_appears_in_the_other_and_reaches_the_cell() {
    let mut harness = harness();

    // Typing a character starts an in-place edit, so both the cell and the formula bar are now
    // editable surfaces over the same draft.
    harness.event(egui::Event::Text("7,5".to_owned()));
    harness.run();

    let showing = editable_texts(&harness);
    assert!(
        showing.len() >= 2,
        "a cell is meant to be editable in place and in the formula bar, so there should be two \
         editable surfaces while editing, found {}: {showing:?}",
        showing.len(),
    );
    assert!(
        showing.iter().all(|text| text == "7,5"),
        "the surfaces disagree about what is being edited, so they are not one draft: {showing:?}",
    );

    harness.key_press(egui::Key::Enter);
    harness.run();
    assert_eq!(
        value_at(harness.state(), "A1"),
        Value::Number(7.5),
        "committing must put the value in the cell, under Vietnamese decimal conventions",
    );
}

#[test]
fn committing_an_edit_goes_through_the_command_layer() {
    let mut harness = harness();
    let before = can_undo(harness.state());

    harness.event(egui::Event::Text("7,5".to_owned()));
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();

    assert!(
        !before,
        "a freshly opened document has nothing to undo, or the next assertion proves nothing",
    );
    assert!(
        can_undo(harness.state()),
        "the edit left no history, so it did not go through the command layer -- only an \
         executed command records one",
    );
}
