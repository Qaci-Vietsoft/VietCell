#![cfg(test)]
//! Independent QA scenario tests for `fix-sheet-protection-enforcement`.
//!
//! Written from the approved proposal and the delta spec
//! `openspec/changes/fix-sheet-protection-enforcement/specs/model/workbook-structure/spec.md`
//! only, before implementation. Every command is driven through `Session::execute`, the single
//! execution boundary the interface, `vietcell-cli` and agent clients share.
//!
//! Requirement "Every cell write path honours sheet protection":
//! - Scenario "Every write path refuses a locked cell": one test per listed operation,
//!   `every_write_path_refuses_a_locked_cell_<operation>`.
//! - Scenario "Mixed range is refused as a whole except for paste":
//!   `mixed_range_is_refused_as_a_whole_<operation>` plus the paste regression
//!   `mixed_range_paste_still_writes_the_unlocked_part` (existing editing-operations scenario
//!   "Partial paste over protected cells").
//! - Scenario "Protection option allows the matching action only":
//!   `protection_option_allows_the_matching_action_only*`.
//! - Scenario "Automation write paths are checked too":
//!   `automation_write_paths_are_checked_too`.
//!
//! Requirement "Workbook protection needs its password to turn off": the three
//! `workbook_password_*` scenario tests.

use vietcell_core::{addr::CellAddr, style::Style, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamKind, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, sheet::Sheet};

// ---------------------------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------------------------

fn session() -> Session {
    let registry = cmd::workbook::registry().expect("workbook registry must build");
    let mut s = Session::new(registry).expect("session must open");
    let opened = s.execute("file.new", ParamValues::new());
    assert!(opened.outcome.is_complete(), "file.new: {opened:?}");
    s
}

fn vi() -> Catalogue {
    Catalogue::vietnamese().expect("Vietnamese catalogue must load")
}

fn cell(text: &str) -> CellAddr {
    text.parse().expect("a cell address")
}

/// Typed parameters, built the way an in-process caller (the interface) builds them: each
/// value already carries its declared kind.
fn typed(s: &Session, id: &str, pairs: &[(&str, &str)]) -> ParamValues {
    let spec = s
        .registry()
        .find(id)
        .unwrap_or_else(|| panic!("command `{id}` must be registered"));
    let mut params = ParamValues::new();
    for (name, text) in pairs {
        let declared = spec
            .params
            .iter()
            .find(|p| p.name == *name)
            .unwrap_or_else(|| panic!("command `{id}` must declare parameter `{name}`"));
        let value = match declared.kind {
            ParamKind::Number => ParamValue::Number(text.parse().expect("a number")),
            ParamKind::Text => ParamValue::Text((*text).to_owned()),
            ParamKind::Logical => ParamValue::Logical(text.parse().expect("true or false")),
            ParamKind::Cell => ParamValue::Cell(cell(text)),
            ParamKind::Range => ParamValue::Range(text.parse().expect("a range")),
            ParamKind::Choice => ParamValue::Choice((*text).to_owned()),
        };
        params = params.with(*name, value);
    }
    params
}

/// Text-transport parameters, built the way an automation client (CLI `run id name=value`,
/// command script, MCP gateway) sends them: plain `name=value` text validated against the
/// command's declared schema.
fn transported(s: &Session, id: &str, pairs: &[(&str, &str)]) -> ParamValues {
    let spec = s
        .registry()
        .find(id)
        .unwrap_or_else(|| panic!("command `{id}` must be registered"));
    ParamValues::from_text(spec.params, pairs.iter().copied())
        .unwrap_or_else(|e| panic!("`{id}` text parameters must validate: {e:?}"))
}

fn exec(s: &mut Session, id: &str, pairs: &[(&str, &str)]) -> CommandOutcome {
    let params = typed(s, id, pairs);
    s.execute(id, params)
}

fn run_ok(s: &mut Session, id: &str, pairs: &[(&str, &str)]) {
    let o = exec(s, id, pairs);
    assert!(
        o.outcome.is_complete(),
        "{id} {pairs:?} must succeed: {o:?}"
    );
}

fn put(s: &mut Session, address: &str, text: &str) {
    run_ok(s, "cell.set", &[("cell", address), ("text", text)]);
}

fn select(s: &mut Session, range: &str) {
    let active = range.split(':').next().unwrap_or(range);
    run_ok(s, "selection.set", &[("cell", active), ("range", range)]);
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .expect("an open document")
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .expect("the document is a workbook")
}

fn first_sheet(s: &Session) -> &Sheet {
    book(s).sheets().first().expect("a sheet")
}

fn value_at(s: &Session, address: &str) -> Value {
    first_sheet(s)
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

fn style_at(s: &Session, address: &str) -> Style {
    let b = book(s);
    let id = first_sheet(s).cells.get(cell(address)).style;
    b.styles.get(id).clone()
}

fn undo_len(s: &Session) -> usize {
    s.active_document()
        .expect("an open document")
        .history()
        .undo_len()
}

/// Everything a refused command must leave untouched.
struct Snapshot {
    book: Workbook,
    undo: usize,
    a1_value: Value,
    a1_style: Style,
}

fn snapshot(s: &Session) -> Snapshot {
    Snapshot {
        book: book(s).clone(),
        undo: undo_len(s),
        a1_value: value_at(s, "A1"),
        a1_style: style_at(s, "A1"),
    }
}

/// The command failed with a protection reason in the interface language.
///
/// The existing `cell.set` refusal on a locked cell reads, in vi-VN,
/// "Ô đang được bảo vệ, không thể chỉnh sửa." and the operation refusal reads
/// "Thao tác không được phép trên trang tính đã bảo vệ.". The spec only guarantees "the
/// protection reason in the interface language", so this asserts the weakest observable of that
/// kind: the Vietnamese text names protection ("bảo vệ"), the source (English) text names
/// protection ("protect"), and the Vietnamese text is a translation, not the English source.
fn assert_protection_failure(o: &CommandOutcome, what: &str) {
    assert_eq!(
        o.outcome.kind(),
        "failed",
        "{what} must fail on a locked cell of a protected sheet: {o:?}"
    );
    assert!(
        o.ui_request.is_none(),
        "{what} must fail, not ask for input: {o:?}"
    );
    let vi_text = o.format(&vi()).text;
    let en_text = o.format(&Catalogue::source()).text;
    assert!(
        vi_text.to_lowercase().contains("bảo vệ"),
        "{what}: the Vietnamese reason must name the protection, got `{vi_text}`"
    );
    assert!(
        en_text.to_lowercase().contains("protect"),
        "{what}: the reason must be a protection reason, got source text `{en_text}`"
    );
    assert_ne!(
        vi_text, en_text,
        "{what}: the reason must be in the interface language (vi-VN), not the English source"
    );
}

/// The refused command wrote nothing: A1 still holds 10 with its old format, no undo step was
/// added, and the workbook as a whole is unchanged ("thất bại, không ghi gì").
fn assert_nothing_written(s: &Session, before: &Snapshot, what: &str) {
    assert_eq!(
        value_at(s, "A1"),
        Value::Number(10.0),
        "{what}: A1 must still hold 10"
    );
    assert_eq!(
        value_at(s, "A1"),
        before.a1_value,
        "{what}: A1 value changed"
    );
    assert_eq!(
        style_at(s, "A1"),
        before.a1_style,
        "{what}: A1 must keep its old format"
    );
    assert_eq!(
        undo_len(s),
        before.undo,
        "{what}: no undo step may be added"
    );
    assert!(
        book(s) == &before.book,
        "{what}: a refused command must not write anything to the workbook"
    );
}

/// GIVEN a protected sheet with default options where A1 holds 10 and is locked.
///
/// A1 also carries a non-default number format ("0.0") so that "with its old format" is
/// observable for the clear-formats and format commands. Every other cell keeps the default
/// (locked) protection, as a new workbook does.
fn protected_fixture(extra: &[(&str, &str)]) -> Session {
    let mut s = session();
    put(&mut s, "A1", "10");
    for (address, text) in extra {
        put(&mut s, address, text);
    }
    select(&mut s, "A1");
    run_ok(&mut s, "home.numberFormat", &[("code", "0.0")]);
    assert_eq!(style_at(&s, "A1").num_fmt.as_str(), "0.0");
    assert!(
        style_at(&s, "A1").protection.locked,
        "A1 must be locked by default"
    );
    run_ok(&mut s, "review.protectSheet", &[]);
    assert!(first_sheet(&s).protect_sheet, "the sheet must be protected");
    s
}

/// Run one write command against the default fixture and check every THEN clause.
fn refuses(extra: &[(&str, &str)], selection: Option<&str>, id: &str, pairs: &[(&str, &str)]) {
    let mut s = protected_fixture(extra);
    if let Some(range) = selection {
        select(&mut s, range);
    }
    let before = snapshot(&s);
    let o = exec(&mut s, id, pairs);
    let what = format!("{id} {pairs:?} (selection {selection:?})");
    assert_protection_failure(&o, &what);
    assert_nothing_written(&s, &before, &what);
}

// ---------------------------------------------------------------------------------------------
// Scenario: Every write path refuses a locked cell
// ---------------------------------------------------------------------------------------------

/// Baseline that the fixture reproduces the behaviour the spec calls "the same as `cell.set`".
#[test]
fn every_write_path_refuses_a_locked_cell_cell_set_baseline() {
    refuses(&[], None, "cell.set", &[("cell", "A1"), ("text", "5")]);
}

// Replace leaves number cells alone by design ("Cells holding a number, a date or a logical
// value were left alone"), so replacing "10" in A1 would never write A1. The replace cases
// therefore target a range that includes A1 and a locked text cell (A2) that replace would
// otherwise rewrite; see the evidence file's ambiguity note.

#[test]
fn every_write_path_refuses_a_locked_cell_replace() {
    refuses(
        &[("A2", "mười")],
        Some("A1"),
        "edit.replace",
        &[("query", "mười"), ("replacement", "x"), ("range", "A1:A3")],
    );
}

#[test]
fn every_write_path_refuses_a_locked_cell_replace_whole_sheet() {
    // An empty range searches the sheet, which includes A1.
    refuses(
        &[("A2", "mười")],
        Some("A1"),
        "edit.replace",
        &[("query", "mười"), ("replacement", "x")],
    );
}

#[test]
fn every_write_path_refuses_a_locked_cell_fill_down() {
    // A1 is the seed; the filled cells A2:A3 are locked too (default protection).
    refuses(
        &[],
        None,
        "edit.fill",
        &[("direction", "down"), ("range", "A1:A3")],
    );
}

#[test]
fn every_write_path_refuses_a_locked_cell_fill_down_ribbon() {
    // The Home > Fill down command, which works on the selection.
    refuses(&[], Some("A1:A3"), "home.fillDown", &[]);
}

#[test]
fn every_write_path_refuses_a_locked_cell_fill_up_into_a1() {
    // A1 itself is the written cell.
    refuses(
        &[("A3", "7")],
        None,
        "edit.fill",
        &[("direction", "up"), ("range", "A1:A3")],
    );
}

#[test]
fn every_write_path_refuses_a_locked_cell_fill_series() {
    // Two seeds 10 and 20 would continue 30, 40 into locked A3:A4.
    refuses(
        &[("A2", "20")],
        None,
        "edit.fill",
        &[("direction", "down"), ("range", "A1:A4")],
    );
}

#[test]
fn every_write_path_refuses_a_locked_cell_clear_contents() {
    refuses(&[], Some("A1"), "home.clear", &[]);
}

#[test]
fn every_write_path_refuses_a_locked_cell_clear_formats() {
    refuses(&[], Some("A1"), "home.clearFormat", &[]);
}

#[test]
fn every_write_path_refuses_a_locked_cell_cut() {
    refuses(&[], Some("A1"), "edit.cut", &[]);
}

#[test]
fn every_write_path_refuses_a_locked_cell_sort() {
    // 10, 30, 20 sorted descending would move 30 into A1.
    refuses(
        &[("A2", "30"), ("A3", "20")],
        Some("A1"),
        "data.sort",
        &[("keys", "A:desc"), ("range", "A1:A3"), ("expand", "no")],
    );
}

#[test]
fn every_write_path_refuses_a_locked_cell_merge() {
    refuses(&[], Some("A1:B1"), "home.mergeCells", &[]);
}

#[test]
fn every_write_path_refuses_a_locked_cell_merge_and_centre() {
    refuses(&[], Some("A1:B1"), "home.mergeCenter", &[]);
}

#[test]
fn every_write_path_refuses_a_locked_cell_text_to_columns() {
    // A2 "x,y" would split into A2/B2; the range includes A1.
    refuses(
        &[("A2", "x,y")],
        Some("A1:A2"),
        "data.textToColumns",
        &[
            ("range", "A1:A2"),
            ("mode", "delimited"),
            ("delimiter", ","),
            ("overwrite", "true"),
        ],
    );
}

#[test]
fn every_write_path_refuses_a_locked_cell_bold() {
    refuses(&[], Some("A1"), "home.bold", &[]);
}

#[test]
fn every_write_path_refuses_a_locked_cell_number_format() {
    refuses(&[], Some("A1"), "home.numberFormat", &[("code", "0.00%")]);
}

#[test]
fn every_write_path_refuses_a_locked_cell_conditional_format() {
    refuses(
        &[],
        Some("A1"),
        "home.conditionalFormat",
        &[
            ("kind", "greaterThan"),
            ("value", "5"),
            ("fill", "FF0000"),
            ("range", "A1"),
        ],
    );
}

#[test]
fn every_write_path_refuses_a_locked_cell_data_validation() {
    refuses(
        &[],
        Some("A1"),
        "data.validation",
        &[
            ("range", "A1"),
            ("kind", "integer"),
            ("min", "0"),
            ("max", "100"),
            ("mode", "stop"),
        ],
    );
}

#[test]
fn every_write_path_refuses_a_locked_cell_hyperlink() {
    refuses(
        &[],
        Some("A1"),
        "insert.hyperlink",
        &[("url", "https://example.com"), ("label", "Trang chủ")],
    );
}

#[test]
fn every_write_path_refuses_a_locked_cell_note() {
    refuses(
        &[],
        Some("A1"),
        "insert.note",
        &[("text", "Ghi chú thử"), ("author", "QA")],
    );
}

#[test]
fn every_write_path_refuses_a_locked_cell_checkbox() {
    refuses(&[], Some("A1"), "insert.checkbox", &[("range", "A1")]);
}

#[test]
fn every_write_path_refuses_a_locked_cell_table_creation() {
    refuses(
        &[("B1", "Tên"), ("A2", "1"), ("B2", "An")],
        Some("A1:B2"),
        "insert.table",
        &[("range", "A1:B2"), ("header", "true")],
    );
}

#[test]
fn every_write_path_refuses_a_locked_cell_format_as_table() {
    refuses(
        &[("B1", "Tên"), ("A2", "1"), ("B2", "An")],
        Some("A1:B2"),
        "home.formatAsTable",
        &[("range", "A1:B2"), ("header", "true")],
    );
}

// ---------------------------------------------------------------------------------------------
// Scenario: Mixed range is refused as a whole except for paste
// ---------------------------------------------------------------------------------------------

/// GIVEN a protected sheet where A1 is locked and A2 is unlocked. `a1`/`a2` are what each cell
/// holds beforehand (`None` leaves it empty), so that each command has something to write: a
/// fill needs an empty cell to fill into, a clear or format needs cells holding something.
fn mixed_fixture_with(a1: Option<&str>, a2: Option<&str>) -> Session {
    let mut s = session();
    if let Some(text) = a1 {
        put(&mut s, "A1", text);
    }
    if let Some(text) = a2 {
        put(&mut s, "A2", text);
    }
    run_ok(
        &mut s,
        "review.lockCell",
        &[("range", "A2"), ("locked", "false")],
    );
    assert!(style_at(&s, "A1").protection.locked, "A1 must be locked");
    assert!(!style_at(&s, "A2").protection.locked, "A2 must be unlocked");
    run_ok(&mut s, "review.protectSheet", &[]);
    assert!(first_sheet(&s).protect_sheet);
    s
}

/// A1 locked holding 10, A2 unlocked holding 20.
fn mixed_fixture() -> Session {
    mixed_fixture_with(Some("10"), Some("20"))
}

/// THEN the command fails and neither A1 nor A2 changes.
///
/// The scenario itself only says "fails"; the reason is also checked to be the protection reason
/// (the requirement says the *same sheet-protection check* applies), so that a command failing
/// for an unrelated reason (e.g. "nothing to fill from") cannot pass this test.
fn mixed_refuses(s: &mut Session, selection: &str, id: &str, pairs: &[(&str, &str)]) {
    select(s, selection);
    let before_book = book(s).clone();
    let before_undo = undo_len(s);
    let before = [
        (value_at(s, "A1"), style_at(s, "A1")),
        (value_at(s, "A2"), style_at(s, "A2")),
    ];
    let o = exec(s, id, pairs);
    let what = format!("{id} {pairs:?} on mixed A1 (locked) : A2 (unlocked)");
    assert_protection_failure(&o, &what);
    for (i, address) in ["A1", "A2"].into_iter().enumerate() {
        assert_eq!(
            value_at(s, address),
            before[i].0,
            "{what}: {address} value changed"
        );
        assert_eq!(
            style_at(s, address),
            before[i].1,
            "{what}: {address} format changed"
        );
    }
    assert_eq!(
        undo_len(s),
        before_undo,
        "{what}: no undo step may be added"
    );
    assert!(book(s) == &before_book, "{what}: nothing may be written");
}

#[test]
fn mixed_range_is_refused_as_a_whole_fill_down() {
    // Read literally from the spec: fill targeting A1:A2 fails even though the only cell a
    // downward fill from A1 would write (the empty, unlocked A2) is unlocked. See the evidence
    // file's ambiguity note.
    let mut s = mixed_fixture_with(Some("10"), None);
    mixed_refuses(
        &mut s,
        "A1:A2",
        "edit.fill",
        &[("direction", "down"), ("range", "A1:A2")],
    );
}

#[test]
fn mixed_range_is_refused_as_a_whole_fill_up() {
    // The seed in unlocked A2 would be filled up into the empty, locked A1.
    let mut s = mixed_fixture_with(None, Some("20"));
    mixed_refuses(
        &mut s,
        "A1:A2",
        "edit.fill",
        &[("direction", "up"), ("range", "A1:A2")],
    );
}

#[test]
fn mixed_range_is_refused_as_a_whole_clear() {
    let mut s = mixed_fixture();
    mixed_refuses(&mut s, "A1:A2", "home.clear", &[]);
}

#[test]
fn mixed_range_is_refused_as_a_whole_bold() {
    let mut s = mixed_fixture();
    mixed_refuses(&mut s, "A1:A2", "home.bold", &[]);
}

#[test]
fn mixed_range_is_refused_as_a_whole_number_format() {
    let mut s = mixed_fixture();
    mixed_refuses(&mut s, "A1:A2", "home.numberFormat", &[("code", "0.00%")]);
}

/// Regression for the existing editing-operations scenario "Partial paste over protected
/// cells": paste over a mixed range still writes the unlocked part and reports a partial outcome
/// naming the cell that was not written.
#[test]
fn mixed_range_paste_still_writes_the_unlocked_part() {
    let mut s = mixed_fixture();
    select(&mut s, "A1");
    let o = exec(&mut s, "edit.paste", &[("text", "7\n8")]);
    assert_eq!(
        o.outcome.kind(),
        "partial",
        "paste over locked A1 and unlocked A2 must be a partial outcome: {o:?}"
    );
    assert_eq!(
        value_at(&s, "A1"),
        Value::Number(10.0),
        "locked A1 is not written"
    );
    assert_eq!(
        value_at(&s, "A2"),
        Value::Number(8.0),
        "unlocked A2 is written"
    );
    let text = o.format(&vi()).text;
    assert!(
        text.contains("A1"),
        "the partial outcome must name the cell that was not written, got `{text}`"
    );
}

// ---------------------------------------------------------------------------------------------
// Scenario: Protection option allows the matching action only
// ---------------------------------------------------------------------------------------------

#[test]
fn protection_option_allows_the_matching_action_only() {
    let mut s = session();
    put(&mut s, "A1", "10");
    run_ok(&mut s, "review.protectSheet", &[("formatCells", "true")]);
    assert!(first_sheet(&s).protect_sheet);
    assert!(style_at(&s, "A1").protection.locked);

    select(&mut s, "A1");
    let bold = exec(&mut s, "home.bold", &[]);
    assert!(
        bold.outcome.is_complete(),
        "bold must succeed when formatCells is allowed: {bold:?}"
    );
    assert!(style_at(&s, "A1").font.bold, "A1 must now be bold");

    let before = undo_len(&s);
    let typed_value = exec(&mut s, "cell.set", &[("cell", "A1"), ("text", "5")]);
    assert_protection_failure(&typed_value, "cell.set with only formatCells allowed");
    assert_eq!(
        value_at(&s, "A1"),
        Value::Number(10.0),
        "the value is refused"
    );
    assert!(style_at(&s, "A1").font.bold, "the bold stays");
    assert_eq!(undo_len(&s), before, "the refused value adds no undo step");
}

/// formatCells allows formatting, not other writes: clearing A1's contents stays refused.
#[test]
fn protection_option_allows_the_matching_action_only_clear_contents_still_refused() {
    let mut s = session();
    put(&mut s, "A1", "10");
    run_ok(&mut s, "review.protectSheet", &[("formatCells", "true")]);
    select(&mut s, "A1");
    let before = undo_len(&s);
    let o = exec(&mut s, "home.clear", &[]);
    assert_protection_failure(&o, "home.clear with only formatCells allowed");
    assert_eq!(value_at(&s, "A1"), Value::Number(10.0));
    assert_eq!(undo_len(&s), before);
}

// ---------------------------------------------------------------------------------------------
// Scenario: Automation write paths are checked too
// ---------------------------------------------------------------------------------------------

struct Case {
    extra: &'static [(&'static str, &'static str)],
    selection: Option<&'static str>,
    id: &'static str,
    pairs: &'static [(&'static str, &'static str)],
}

const CASES: &[Case] = &[
    Case {
        extra: &[],
        selection: None,
        id: "cell.set",
        pairs: &[("cell", "A1"), ("text", "5")],
    },
    Case {
        extra: &[("A2", "mười")],
        selection: Some("A1"),
        id: "edit.replace",
        pairs: &[("query", "mười"), ("replacement", "x"), ("range", "A1:A3")],
    },
    Case {
        extra: &[("A3", "7")],
        selection: None,
        id: "edit.fill",
        pairs: &[("direction", "up"), ("range", "A1:A3")],
    },
    Case {
        extra: &[("A2", "20")],
        selection: None,
        id: "edit.fill",
        pairs: &[("direction", "down"), ("range", "A1:A4")],
    },
    Case {
        extra: &[],
        selection: Some("A1"),
        id: "home.clear",
        pairs: &[],
    },
    Case {
        extra: &[],
        selection: Some("A1"),
        id: "home.clearFormat",
        pairs: &[],
    },
    Case {
        extra: &[],
        selection: Some("A1"),
        id: "edit.cut",
        pairs: &[],
    },
    Case {
        extra: &[("A2", "30"), ("A3", "20")],
        selection: Some("A1"),
        id: "data.sort",
        pairs: &[("keys", "A:desc"), ("range", "A1:A3"), ("expand", "no")],
    },
    Case {
        extra: &[],
        selection: Some("A1:B1"),
        id: "home.mergeCells",
        pairs: &[],
    },
    Case {
        extra: &[("A2", "x,y")],
        selection: Some("A1:A2"),
        id: "data.textToColumns",
        pairs: &[
            ("range", "A1:A2"),
            ("delimiter", ","),
            ("overwrite", "true"),
        ],
    },
    Case {
        extra: &[],
        selection: Some("A1"),
        id: "home.bold",
        pairs: &[],
    },
    Case {
        extra: &[],
        selection: Some("A1"),
        id: "home.numberFormat",
        pairs: &[("code", "0.00%")],
    },
    Case {
        extra: &[],
        selection: Some("A1"),
        id: "home.conditionalFormat",
        pairs: &[
            ("kind", "greaterThan"),
            ("value", "5"),
            ("fill", "FF0000"),
            ("range", "A1"),
        ],
    },
    Case {
        extra: &[],
        selection: Some("A1"),
        id: "data.validation",
        pairs: &[
            ("range", "A1"),
            ("kind", "integer"),
            ("min", "0"),
            ("max", "100"),
        ],
    },
    Case {
        extra: &[],
        selection: Some("A1"),
        id: "insert.hyperlink",
        pairs: &[("url", "https://example.com")],
    },
    Case {
        extra: &[],
        selection: Some("A1"),
        id: "insert.note",
        pairs: &[("text", "Ghi chú")],
    },
    Case {
        extra: &[],
        selection: Some("A1"),
        id: "insert.checkbox",
        pairs: &[("range", "A1")],
    },
    Case {
        extra: &[("B1", "Tên"), ("A2", "1"), ("B2", "An")],
        selection: Some("A1:B2"),
        id: "insert.table",
        pairs: &[("range", "A1:B2")],
    },
];

/// Every cell-writing command, sent as text `name=value` parameters the way an automation
/// client sends them, fails on the locked A1 exactly as the interface call does: same machine
/// outcome, same translated reason, nothing written, no undo step.
#[test]
fn automation_write_paths_are_checked_too() {
    let mut failures = Vec::new();
    for case in CASES {
        let what = format!(
            "{} {:?} (selection {:?})",
            case.id, case.pairs, case.selection
        );

        // The interface path.
        let mut ui = protected_fixture(case.extra);
        if let Some(range) = case.selection {
            select(&mut ui, range);
        }
        let ui_outcome = exec(&mut ui, case.id, case.pairs);

        // The automation path: the same command over the text transport.
        let mut auto = protected_fixture(case.extra);
        if let Some(range) = case.selection {
            let active = range.split(':').next().unwrap_or(range);
            let params = transported(
                &auto,
                "selection.set",
                &[("cell", active), ("range", range)],
            );
            let o = auto.execute("selection.set", params);
            assert!(o.outcome.is_complete(), "selection.set over text: {o:?}");
        }
        let before = snapshot(&auto);
        let params = transported(&auto, case.id, case.pairs);
        let auto_outcome = auto.execute(case.id, params);

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_protection_failure(&auto_outcome, &format!("automation {what}"));
            assert_nothing_written(&auto, &before, &format!("automation {what}"));
            assert_eq!(
                auto_outcome.outcome.kind(),
                ui_outcome.outcome.kind(),
                "{what}: automation and interface outcomes must match"
            );
            assert_eq!(
                auto_outcome.format(&vi()).text,
                ui_outcome.format(&vi()).text,
                "{what}: automation and interface reasons must match"
            );
        }));
        if result.is_err() {
            failures.push(what);
        }
    }
    assert!(
        failures.is_empty(),
        "automation write paths that did not fail like the interface ({} of {}): {failures:#?}",
        failures.len(),
        CASES.len()
    );
}

// ---------------------------------------------------------------------------------------------
// Requirement: Workbook protection needs its password to turn off
// ---------------------------------------------------------------------------------------------

fn assert_sheet_add_refused(s: &mut Session, name: &str) {
    let sheets = book(s).sheets().len();
    let o = exec(s, "sheet.add", &[("name", name)]);
    assert!(
        !o.outcome.is_complete(),
        "adding a sheet must still be refused while the workbook is protected: {o:?}"
    );
    assert_eq!(book(s).sheets().len(), sheets, "no sheet may be added");
}

/// The reason is in the interface language: a non-empty Vietnamese translation that differs
/// from the English source text. (The spec does not fix the wording.)
fn assert_interface_language_reason(o: &CommandOutcome, what: &str) {
    let vi_text = o.format(&vi()).text;
    let en_text = o.format(&Catalogue::source()).text;
    assert!(!vi_text.trim().is_empty(), "{what}: a reason must be given");
    assert_ne!(
        vi_text, en_text,
        "{what}: the reason must be translated into the interface language"
    );
    assert!(
        vi_text.chars().any(|c| !c.is_ascii()),
        "{what}: a vi-VN reason is expected, got `{vi_text}`"
    );
}

fn protect_workbook_with_password(s: &mut Session, password: &str) {
    run_ok(
        s,
        "review.protectWorkbook",
        &[("on", "true"), ("password", password)],
    );
    assert!(book(s).protect_workbook, "the workbook must be protected");
}

/// Scenario: Wrong or empty password keeps the workbook protected — wrong password.
#[test]
fn workbook_password_wrong_password_keeps_the_workbook_protected() {
    let mut s = session();
    protect_workbook_with_password(&mut s, "abc123");

    let o = exec(
        &mut s,
        "review.protectWorkbook",
        &[("on", "false"), ("password", "sai")],
    );
    assert_eq!(
        o.outcome.kind(),
        "failed",
        "a wrong password must be refused: {o:?}"
    );
    assert_interface_language_reason(&o, "wrong workbook password");
    assert!(
        book(&s).protect_workbook,
        "the workbook must stay protected"
    );
    assert_sheet_add_refused(&mut s, "Trang2");
}

/// Scenario: Wrong or empty password keeps the workbook protected — empty password, given
/// explicitly as `password=` and omitted altogether.
#[test]
fn workbook_password_empty_password_keeps_the_workbook_protected() {
    let mut s = session();
    protect_workbook_with_password(&mut s, "abc123");

    let explicit = exec(
        &mut s,
        "review.protectWorkbook",
        &[("on", "false"), ("password", "")],
    );
    assert_eq!(
        explicit.outcome.kind(),
        "failed",
        "an empty password must be refused: {explicit:?}"
    );
    assert_interface_language_reason(&explicit, "empty workbook password");
    assert!(
        book(&s).protect_workbook,
        "the workbook must stay protected"
    );
    assert_sheet_add_refused(&mut s, "Trang2");

    let omitted = exec(&mut s, "review.protectWorkbook", &[("on", "false")]);
    assert_eq!(
        omitted.outcome.kind(),
        "failed",
        "a missing password must be refused: {omitted:?}"
    );
    assert_interface_language_reason(&omitted, "missing workbook password");
    assert!(
        book(&s).protect_workbook,
        "the workbook must stay protected"
    );
    assert_sheet_add_refused(&mut s, "Trang3");
}

/// Scenario: Correct password turns workbook protection off.
#[test]
fn workbook_password_correct_password_turns_protection_off() {
    let mut s = session();
    protect_workbook_with_password(&mut s, "abc123");
    assert_sheet_add_refused(&mut s, "Trang2");

    let o = exec(
        &mut s,
        "review.protectWorkbook",
        &[("on", "false"), ("password", "abc123")],
    );
    assert!(
        o.outcome.is_complete(),
        "the correct password must succeed: {o:?}"
    );
    assert!(
        !book(&s).protect_workbook,
        "the workbook must no longer be protected"
    );

    let sheets = book(&s).sheets().len();
    let add = exec(&mut s, "sheet.add", &[("name", "Trang2")]);
    assert!(
        add.outcome.is_complete(),
        "adding a sheet must be allowed: {add:?}"
    );
    assert_eq!(book(&s).sheets().len(), sheets + 1);
}

/// Scenario: Protection without a password turns off freely.
#[test]
fn workbook_password_protection_without_password_turns_off_freely() {
    let mut s = session();
    run_ok(&mut s, "review.protectWorkbook", &[("on", "true")]);
    assert!(book(&s).protect_workbook);

    let o = exec(&mut s, "review.protectWorkbook", &[("on", "false")]);
    assert!(
        o.outcome.is_complete(),
        "turning off without a password must succeed: {o:?}"
    );
    assert!(!book(&s).protect_workbook);
}
