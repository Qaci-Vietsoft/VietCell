//! One demonstration per binding: activate the control a person would use, and show the
//! document changed.
//!
//! `cargo xtask reachability` finds these by name. A test called `reaches_file_new` demonstrates
//! `file.new`; a binding with no such test is reported as bound but undemonstrated, which is a
//! different thing from unreachable and from deliberately absent. The convention exists so the
//! check needs no second table to keep in step with the first.
//!
//! "The document changed" is asserted through the session, not through the drawing: a control
//! that repainted something without executing its command would pass a visual check.

use crate::support::{active_cell, harness, type_and_commit, value_at};
use egui_kittest::kittest::Queryable;
use vietcell_core::value::Value;

#[test]
fn reaches_file_new() {
    let mut harness = harness();
    // Put the document in a state a new one would not be in.
    type_and_commit(&mut harness, "7,5");
    assert_eq!(value_at(harness.state(), "A1"), Value::Number(7.5));

    harness.get_by_label("Sổ tính mới").click();
    harness.run();

    assert_eq!(
        value_at(harness.state(), "A1"),
        Value::Blank,
        "the new workbook control must open a document, not leave the old one in place",
    );
}

#[test]
fn reaches_history_undo() {
    let mut harness = harness();
    type_and_commit(&mut harness, "7,5");
    harness.get_by_label("Hoàn tác").click();
    harness.run();
    assert_eq!(
        value_at(harness.state(), "A1"),
        Value::Blank,
        "the undo control must undo",
    );
}

#[test]
fn reaches_history_redo() {
    let mut harness = harness();
    type_and_commit(&mut harness, "7,5");
    harness.get_by_label("Hoàn tác").click();
    harness.run();
    harness.get_by_label("Làm lại").click();
    harness.run();
    assert_eq!(
        value_at(harness.state(), "A1"),
        Value::Number(7.5),
        "the redo control must reapply what undo took away",
    );
}

#[test]
fn reaches_document_close() {
    let mut harness = harness();
    assert!(
        harness.state().session().active_document().is_some(),
        "a document is open to begin with, or closing proves nothing",
    );

    harness.get_by_label("Đóng tài liệu").click();
    harness.run();

    assert!(
        harness.state().session().active_document().is_none(),
        "the close control must close the document when there is nothing unsaved to lose",
    );
}

#[test]
fn reaches_cell_set() {
    let mut harness = harness();
    // The editor is the control here: characters arrive, the surface takes them, Enter commits.
    type_and_commit(&mut harness, "7,5");
    assert_eq!(
        value_at(harness.state(), "A1"),
        Value::Number(7.5),
        "the editing surface must reach the cell command",
    );
}

#[test]
fn reaches_selection_set() {
    let mut harness = harness();
    assert_eq!(active_cell(harness.state()).to_a1(), "A1");

    // The grid is the control: every cell is a node a person can click.
    harness.get_by_label("Ô C3").click();
    harness.run();

    assert_eq!(
        active_cell(harness.state()).to_a1(),
        "C3",
        "clicking a cell must reach the selection command",
    );
}

#[test]
fn the_toolbar_is_built_from_the_binding_table_and_not_alongside_it() {
    use egui::Role;
    use egui_kittest::kittest::NodeT;
    use vietcell_ui::commands::bindings::{BINDINGS, PathKind};

    let harness = harness();
    let buttons: Vec<String> = harness
        .query_all(egui_kittest::kittest::by())
        .filter(|node| node.accesskit_node().role() == Role::Button)
        .filter_map(|node| node.accesskit_node().label())
        .collect();

    let toolbar: Vec<&str> = BINDINGS
        .iter()
        .filter(|binding| binding.kind == PathKind::Toolbar)
        .map(|binding| binding.label)
        .collect();

    assert!(
        !toolbar.is_empty(),
        "the table declares no toolbar control, so this test would compare two empty lists",
    );
    assert_eq!(
        buttons.len(),
        toolbar.len(),
        "the toolbar draws {} control(s) while the table declares {}; if the controls were \
         written alongside the table rather than from it, the table could be accurate while the \
         interface is wrong.\ndrawn: {buttons:?}\ndeclared: {toolbar:?}",
        buttons.len(),
        toolbar.len(),
    );
}
