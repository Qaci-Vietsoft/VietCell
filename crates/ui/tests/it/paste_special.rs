//! Independent QA scenario tests for `add-paste-special`, driven through the interface.
//!
//! Written from the approved proposal and delta of `openspec/changes/add-paste-special` before
//! any implementation existed. Labels the spec states literally ("Giá trị", "Định dạng") are
//! looked up as written; the confirm button is assumed to be the dialogs' usual Apply
//! ("Áp dụng"), with "OK" accepted as well.

use crate::support::{harness_over, shell, shell_with, value_at};
use egui::{Key, Modifiers};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use vietcell_core::value::Value;
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, cells::CellContent};
use vietcell_ui::Shell;

const VALUES: &str = "Giá trị";
const FORMATS: &str = "Định dạng";
/// Words the spec's reason for the locked option carries: the source has no formatting.
const REASON: &[&str] = &["không", "định dạng"];

fn label(key: &str) -> String {
    match Catalogue::vietnamese() {
        Ok(c) => c.translate(key).to_owned(),
        Err(e) => unreachable!("the Vietnamese catalogue must load: {e}"),
    }
}

fn book(h: &Harness<'static, Shell>) -> Workbook {
    let doc = match h.state().session().active_document() {
        Some(doc) => doc,
        None => unreachable!("the shell opens a document"),
    };
    match doc.content().as_any().downcast_ref::<Workbook>() {
        Some(book) => book.clone(),
        None => unreachable!("the active document holds a workbook"),
    }
}

fn is_formula(h: &Harness<'static, Shell>, address: &str) -> bool {
    let cell = match address.parse() {
        Ok(cell) => cell,
        Err(e) => unreachable!("`{address}` must parse: {e}"),
    };
    matches!(
        book(h).sheets()[0].cells.get(cell).content,
        CellContent::Formula { .. }
    )
}

/// Ctrl+Alt+V, the Paste Special shortcut named by the delta.
fn press_paste_special(h: &mut Harness<'static, Shell>) {
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::ALT, Key::V);
    h.run();
}

/// Whether `node` is an option a person can act on, rather than static text that kittest also
/// matches by label (a `Role::Label` node is matched through its value).
fn is_control<'t>(node: &impl NodeT<'t>) -> bool {
    node.accesskit_node().role() != egui::Role::Label
}

/// Accessibility ids of the controls labelled exactly `text` that are on screen now.
///
/// The ribbon can already carry a control with the same wording as a dialog option (it does for
/// "Định dạng"), so options are told apart from it by comparing ids before and after the dialog
/// opens.
fn ids_labelled(h: &Harness<'static, Shell>, text: &str) -> Vec<String> {
    h.query_all_by_label(text)
        .map(|node| node_id(&node))
        .collect()
}

/// A stable identity for an accessibility node across frames.
fn node_id<'t>(node: &impl NodeT<'t>) -> String {
    format!("{:?}", node.accesskit_node().id())
}

/// Whether a control labelled `text` appeared since `before` was taken (the dialog's option),
/// and if so whether it is enabled.
fn option_enabled(h: &Harness<'static, Shell>, text: &str, before: &[String]) -> Option<bool> {
    let mut found = None;
    for node in h.query_all_by_label(text) {
        if !is_control(&node) || before.contains(&node_id(&node)) {
            continue;
        }
        found = Some(found.unwrap_or(false) || !node.accesskit_node().is_disabled());
    }
    found
}

/// Every piece of static text on screen (labels, tooltips, paragraphs -- never a control such as
/// a radio button or another option) that contains all of `needles`, case-insensitively.
fn texts_mentioning(h: &Harness<'static, Shell>, needles: &[&str]) -> Vec<String> {
    let needles: Vec<String> = needles.iter().map(|n| n.to_lowercase()).collect();
    h.query_all(egui_kittest::kittest::By::new().predicate(move |node| {
        matches!(
            node.role(),
            egui::Role::Label | egui::Role::Tooltip | egui::Role::Paragraph
        ) && node.label().or_else(|| node.value()).is_some_and(|text| {
            let text = text.to_lowercase();
            needles.iter().all(|n| text.contains(n.as_str()))
        })
    }))
    .filter_map(|node| {
        let n = node.accesskit_node();
        n.label().or_else(|| n.value())
    })
    .collect()
}

/// Confirm the dialog through its Apply (or OK) button, by keyboard as the other dialogs do.
fn confirm(h: &mut Harness<'static, Shell>) {
    let candidates = [label("Apply"), "OK".to_owned()];
    let Some(name) = candidates.iter().find(|name| {
        h.query_by_role_and_label(egui::Role::Button, name)
            .is_some()
    }) else {
        panic!("the Paste Special dialog must offer a confirm button named one of {candidates:?}");
    };
    let name = name.clone();
    h.get_by_role_and_label(egui::Role::Button, &name).focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

/// Scenario: Dán chỉ giá trị bằng bàn phím
#[test]
fn paste_special_values_by_keyboard_drops_the_formula() {
    let mut h = harness_over(shell_with("A1", "=1+1"));
    assert_eq!(value_at(h.state(), "A1"), Value::Number(2.0));
    h.get_by_role_and_label(egui::Role::Cell, "Ô A1").click();
    h.run();
    h.get_by_label(&label("Copy")).click();
    h.run();
    assert!(
        h.state().session().clipboard().is_some(),
        "copying A1 must leave an internal clipboard"
    );
    h.get_by_role_and_label(egui::Role::Cell, "Ô C1").click();
    h.run();
    let values_before = ids_labelled(&h, VALUES);

    press_paste_special(&mut h);

    assert_eq!(
        option_enabled(&h, VALUES, &values_before),
        Some(true),
        "Ctrl+Alt+V must open the Paste Special dialog with an enabled \"{VALUES}\" option"
    );
    let Some(values) = h.query_all_by_label(VALUES).find(|node| {
        is_control(node)
            && !values_before.contains(&node_id(node))
            && !node.accesskit_node().is_disabled()
    }) else {
        unreachable!("checked just above");
    };
    values.click();
    h.run();
    confirm(&mut h);

    assert_eq!(value_at(h.state(), "C1"), Value::Number(2.0));
    assert!(
        !is_formula(&h, "C1"),
        "C1 must hold the value 2, not a formula"
    );
}

/// Scenario: Chưa sao chép gì
#[test]
fn paste_special_with_nothing_copied_changes_no_cell_and_reports() {
    let mut h = harness_over(shell_with("A1", "giữ nguyên"));
    assert!(h.state().session().clipboard().is_none());
    assert!(h.state().last_outcome().is_none());
    let before = book(&h);
    let notices_before = texts_mentioning(&h, &["để dán"]);

    press_paste_special(&mut h);
    // No host paste event arrives: the system clipboard is empty too.
    h.run();

    let refused_by_command = h
        .state()
        .last_outcome()
        .is_some_and(|o| !o.outcome.is_complete());
    let notice_shown = texts_mentioning(&h, &["để dán"])
        .iter()
        .any(|text| !notices_before.contains(text));
    assert!(
        refused_by_command || notice_shown,
        "Ctrl+Alt+V with nothing copied must report that there is nothing to paste \
         (a refused command outcome or a visible notice); last outcome: {:?}",
        h.state().last_outcome()
    );
    assert_eq!(book(&h), before, "no cell may change");
}

/// Scenario: Văn bản từ ứng dụng khác
#[test]
fn paste_special_from_another_applications_text_offers_only_values() {
    let mut h = harness_over(shell());
    assert!(h.state().session().clipboard().is_none());
    let values_before = ids_labelled(&h, VALUES);
    let formats_before = ids_labelled(&h, FORMATS);
    let reasons_before = texts_mentioning(&h, REASON);

    press_paste_special(&mut h);
    // The host answers the clipboard request with plain text, as for the Paste button.
    h.event(egui::Event::Paste("1\t2".into()));
    h.run();

    assert_eq!(
        option_enabled(&h, VALUES, &values_before),
        Some(true),
        "the dialog must open with \"{VALUES}\" selectable"
    );
    assert_eq!(
        option_enabled(&h, FORMATS, &formats_before),
        Some(false),
        "\"{FORMATS}\" must be shown and locked for a plain-text source"
    );
    let Some(formats) = h
        .query_all_by_label(FORMATS)
        .find(|node| is_control(node) && !formats_before.contains(&node_id(node)))
    else {
        unreachable!("checked just above");
    };
    let described = formats
        .accesskit_node()
        .description()
        .is_some_and(|d| !d.trim().is_empty());
    formats.hover();
    h.run();
    // A reason shown inline or on hover is new static text, not on screen before the dialog
    // opened, saying the source has no formatting ("nguồn không có định dạng"). Another option
    // such as "Định dạng số" is a control, so it does not count.
    let reason_shown = texts_mentioning(&h, REASON)
        .iter()
        .any(|text| !reasons_before.contains(text));
    assert!(
        described || reason_shown,
        "the locked \"{FORMATS}\" option must say why (the source has no formatting)"
    );
    assert_eq!(
        value_at(h.state(), "A1"),
        Value::Blank,
        "opening the dialog must not paste the text straight away"
    );
    assert_eq!(value_at(h.state(), "B1"), Value::Blank);
}
