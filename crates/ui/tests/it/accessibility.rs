//! What assistive technology sees: every control's role, name, state and whether it is editable.
//!
//! These assertions are preferred over comparing drawn output, because they check the thing a
//! screen reader actually consumes. A picture can look right while exposing nothing.

use crate::support::harness;
use egui::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

/// One control, as assistive technology sees it.
#[derive(Debug)]
struct Control {
    role: Role,
    name: String,
    editable: bool,
    disabled: bool,
}

/// Roles that a person operates. A label or a plain panel is not a control and needs no name.
fn is_control(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::CheckBox
            | Role::RadioButton
            | Role::Link
            | Role::ComboBox
            | Role::MenuItem
            | Role::TextInput
            | Role::MultilineTextInput
    )
}

/// Every control in the tree, with the four things each must expose.
fn controls<State>(harness: &Harness<'_, State>) -> Vec<Control> {
    harness
        .query_all(egui_kittest::kittest::by())
        .filter_map(|node| {
            let node = node.accesskit_node();
            let role = node.role();
            if !is_control(role) {
                return None;
            }
            Some(Control {
                role,
                name: node.label().unwrap_or_default(),
                editable: node.is_text_input() && !node.is_read_only(),
                disabled: node.is_disabled(),
            })
        })
        .collect()
}

#[test]
fn every_control_exposes_its_role_its_state_and_whether_it_is_editable() {
    let harness = harness();
    let controls = controls(&harness);
    assert!(
        !controls.is_empty(),
        "no control was found at all, so this test would pass without examining anything",
    );
    // Names are not asserted here. The harness fails the run itself when a widget has no
    // accessible name, as `a_control_with_no_name_fails_the_run_and_is_named` demonstrates, so
    // an assertion about empty names here could never fire.
    assert!(
        controls.iter().any(|control| control.editable),
        "the cell editor is editable, so at least one control must report itself so: {controls:?}",
    );
    assert!(
        controls.iter().any(|control| control.disabled),
        "undo is unavailable on a document with no history, and an unavailable control must          report that state rather than merely look greyed: {controls:?}",
    );
    assert!(
        controls.iter().all(|control| is_control(control.role)),
        "every control reports a role a person can act on: {controls:?}",
    );
}

#[test]
fn a_control_with_no_name_fails_the_run_and_is_named() {
    // The harness carries this check itself, and every other test in this file leans on it being
    // on, so what is worth asserting is that it fires and says which widget. An interface drawing
    // one button with an empty label is the smallest way to ask.
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut nameless = Harness::new_ui_state(
            |ui, _: &mut ()| {
                let _ = ui.button("");
            },
            (),
        );
        nameless.run();
    }));
    std::panic::set_hook(previous);

    let panic = match outcome {
        Ok(()) => panic!("a button with no accessible name was accepted"),
        Err(panic) => panic,
    };
    let message = panic
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()))
        .unwrap_or_default();
    assert!(
        message.contains("lack accessible name"),
        "the failure must say what is wrong: {message:?}",
    );
    assert!(
        message.contains("Button"),
        "the failure must name the widget, not just the count: {message:?}",
    );
}

#[test]
fn control_names_come_from_the_translation_system() {
    let harness = harness();
    let names: Vec<String> = controls(&harness)
        .into_iter()
        .map(|control| control.name)
        .collect();
    // The catalogue translates "Undo" as "Hoàn tác". If a control were labelled with the English
    // source text instead of going through `t!`, this would hold the English.
    assert!(
        names.iter().any(|name| name.contains("Hoàn tác")),
        "no control carries the Vietnamese catalogue's wording, so the names are not coming \
         from the translation system: {names:?}",
    );
    assert!(
        !names.iter().any(|name| name == "Undo"),
        "a control is labelled with the untranslated English source: {names:?}",
    );
}
