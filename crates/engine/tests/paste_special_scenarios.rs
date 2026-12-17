#![cfg(test)]
//! Independent QA scenario tests for `add-paste-special`.
//!
//! Written from the approved proposal and delta of `openspec/changes/add-paste-special` and the
//! existing requirement "Paste special selects what is pasted" in
//! `openspec/specs/engine/editing-operations/spec.md`, before any implementation existed.
//!
//! Parameter names are not fixed by the spec. The tests look them up in the command's declared
//! schema from a short list of candidates (the proposal names `what`, `operation`, `transpose`
//! and `skipBlanks`) and fail with a clear message when none is declared, so a naming mismatch is
//! reported as such rather than as a wrong cell value.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamKind, ParamSpec, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, cells::CellContent, sheet::Sheet};

const PASTE_SPECIAL: &str = "edit.pasteSpecial";

/// Candidate parameter names for each concept, in order of preference.
const WHAT: &[&str] = &["what", "paste", "kind", "mode"];
const OPERATION: &[&str] = &["operation", "op"];
const TRANSPOSE: &[&str] = &["transpose"];
const SKIP_BLANKS: &[&str] = &["skipBlanks", "skip_blanks", "skipBlank"];
const TEXT: &[&str] = &["text"];

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    run_ok(&mut s, "file.new", ParamValues::new());
    s
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as a cell address: {e}"),
    }
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) -> CommandOutcome {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} must succeed: {o:?}");
    o
}

fn put(s: &mut Session, address: &str, text: &str) {
    run_ok(
        s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
}

/// Select `range` (a cell or `A1:C3`), with its first cell active.
fn select(s: &mut Session, range: &str) {
    let first = range.split(':').next().unwrap_or(range);
    run_ok(
        s,
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(first)))
            .with("range", ParamValue::Text(range.into())),
    );
}

fn copy(s: &mut Session, range: &str) {
    select(s, range);
    run_ok(s, "edit.copy", ParamValues::new());
    assert!(
        s.clipboard().is_some(),
        "edit.copy must leave an internal clipboard for the scenario to mean anything"
    );
}

fn book(s: &Session) -> &Workbook {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be a Workbook"),
    }
}

fn first_sheet(s: &Session) -> &Sheet {
    match book(s).sheets().first() {
        Some(sheet) => sheet,
        None => unreachable!("workbook must have at least one sheet"),
    }
}

fn value_at(s: &Session, address: &str) -> Value {
    first_sheet(s)
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

fn is_formula(s: &Session, address: &str) -> bool {
    matches!(
        first_sheet(s).cells.get(cell(address)).content,
        CellContent::Formula { .. }
    )
}

fn undo_len(s: &Session) -> usize {
    match s.active_document() {
        Some(doc) => doc.history().undo_len(),
        None => unreachable!("active document must exist"),
    }
}

/// The schema of `edit.pasteSpecial`. Every test calls this first, so before the feature exists
/// each test fails here, for the right reason, rather than passing on a refused command.
fn require_paste_special(s: &Session) -> &'static [ParamSpec] {
    match s.registry().resolve(PASTE_SPECIAL) {
        Some((spec, _)) => spec.params,
        None => panic!(
            "command `{PASTE_SPECIAL}` is not registered in the workbook registry \
             (feature add-paste-special not implemented)"
        ),
    }
}

/// Build parameters for `edit.pasteSpecial` from (candidate names, value) pairs.
///
/// A concept whose candidates are all missing from the schema panics: a silently dropped
/// parameter would otherwise surface as a misleading value assertion. Choice values are matched
/// case-insensitively against the declared choices from a list of synonyms.
fn params(schema: &[ParamSpec], wanted: &[(&[&str], &[&str])]) -> ParamValues {
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    for (names, values) in wanted {
        let Some(spec) = schema.iter().find(|p| names.contains(&p.name)) else {
            let declared: Vec<&str> = schema.iter().map(|p| p.name).collect();
            panic!(
                "`{PASTE_SPECIAL}` must declare one of the parameters {names:?}; \
                 it declares {declared:?}"
            );
        };
        let chosen = match spec.kind {
            ParamKind::Choice => {
                match values.iter().find_map(|v| {
                    spec.choices
                        .iter()
                        .copied()
                        .find(|c| c.eq_ignore_ascii_case(v))
                }) {
                    Some(choice) => choice,
                    None => panic!(
                        "parameter `{}` of `{PASTE_SPECIAL}` offers none of {values:?}; \
                         its choices are {:?}",
                        spec.name, spec.choices
                    ),
                }
            }
            _ => values.first().copied().unwrap_or_default(),
        };
        pairs.push((spec.name, chosen));
    }
    match ParamValues::from_text(schema, pairs) {
        Ok(p) => p,
        Err(e) => panic!("parameters for `{PASTE_SPECIAL}` must parse against its schema: {e}"),
    }
}

fn paste_special(s: &mut Session, wanted: &[(&[&str], &[&str])]) -> CommandOutcome {
    let schema = require_paste_special(s);
    let p = params(schema, wanted);
    s.execute(PASTE_SPECIAL, p)
}

fn vi_text(outcome: &CommandOutcome) -> String {
    match Catalogue::vietnamese() {
        Ok(vi) => outcome.format(&vi).text,
        Err(e) => unreachable!("Vietnamese catalogue must load: {e}"),
    }
}

/// Scenario: Values only drops formulas
/// (existing requirement "Paste special selects what is pasted").
#[test]
fn scenario_values_only_drops_formulas() {
    let mut s = session();
    put(&mut s, "A1", "=1+1");
    put(&mut s, "A2", "=2*3");
    assert_eq!(value_at(&s, "A1"), Value::Number(2.0));
    assert_eq!(value_at(&s, "A2"), Value::Number(6.0));
    copy(&mut s, "A1:A2");
    select(&mut s, "C1");

    let o = paste_special(&mut s, &[(WHAT, &["values", "value"])]);

    assert!(
        o.outcome.is_complete(),
        "values-only paste must succeed: {o:?}"
    );
    assert_eq!(value_at(&s, "C1"), Value::Number(2.0));
    assert_eq!(value_at(&s, "C2"), Value::Number(6.0));
    assert!(!is_formula(&s, "C1"), "C1 must hold a value, not a formula");
    assert!(!is_formula(&s, "C2"), "C2 must hold a value, not a formula");
    assert!(is_formula(&s, "A1"), "the source keeps its formula");
}

/// Scenario: Transpose turns rows into columns
/// (existing requirement "Paste special selects what is pasted").
#[test]
fn scenario_transpose_turns_rows_into_columns() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "B1", "2");
    put(&mut s, "C1", "3");
    copy(&mut s, "A1:C1");
    select(&mut s, "E1");

    let o = paste_special(&mut s, &[(TRANSPOSE, &["true"])]);

    assert!(
        o.outcome.is_complete(),
        "transposed paste must succeed: {o:?}"
    );
    assert_eq!(value_at(&s, "E1"), Value::Number(1.0));
    assert_eq!(value_at(&s, "E2"), Value::Number(2.0));
    assert_eq!(value_at(&s, "E3"), Value::Number(3.0));
    assert_eq!(
        value_at(&s, "F1"),
        Value::Blank,
        "nothing is written across"
    );
    assert_eq!(
        value_at(&s, "G1"),
        Value::Blank,
        "nothing is written across"
    );
}

/// Scenario: Arithmetic paste combines with the destination
/// (existing requirement "Paste special selects what is pasted").
#[test]
fn scenario_arithmetic_paste_combines_with_the_destination() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A2", "2");
    put(&mut s, "A3", "3");
    put(&mut s, "B1", "10");
    put(&mut s, "B2", "20");
    put(&mut s, "B3", "30");
    copy(&mut s, "A1:A3");
    select(&mut s, "B1");

    let o = paste_special(&mut s, &[(OPERATION, &["add"])]);

    assert!(o.outcome.is_complete(), "add paste must succeed: {o:?}");
    assert_eq!(value_at(&s, "B1"), Value::Number(11.0));
    assert_eq!(value_at(&s, "B2"), Value::Number(22.0));
    assert_eq!(value_at(&s, "B3"), Value::Number(33.0));
}

/// Scenario: Skip-blanks leaves destinations alone
/// (existing requirement "Paste special selects what is pasted").
#[test]
fn scenario_skip_blanks_leaves_destinations_alone() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A3", "3");
    assert_eq!(value_at(&s, "A2"), Value::Blank);
    put(&mut s, "C1", "x");
    put(&mut s, "C2", "y");
    put(&mut s, "C3", "z");
    copy(&mut s, "A1:A3");
    select(&mut s, "C1");

    let o = paste_special(&mut s, &[(SKIP_BLANKS, &["true"])]);

    assert!(
        o.outcome.is_complete(),
        "skip-blanks paste must succeed: {o:?}"
    );
    assert_eq!(value_at(&s, "C1"), Value::Number(1.0));
    assert_eq!(
        value_at(&s, "C2"),
        Value::text("y"),
        "the cell under the blank source cell must be unchanged"
    );
    assert_eq!(value_at(&s, "C3"), Value::Number(3.0));
}

/// Scenario: Hoàn tác một lần trả lại toàn bộ vùng
/// (ADDED requirement "Hộp thoại Dán đặc biệt mở được từ bàn phím, menu và ribbon").
#[test]
fn scenario_one_undo_restores_the_whole_multiplied_range() {
    let mut s = session();
    let source = [["A1", "B1", "C1"], ["A2", "B2", "C2"], ["A3", "B3", "C3"]];
    let destination = [["E1", "F1", "G1"], ["E2", "F2", "G2"], ["E3", "F3", "G3"]];
    for (r, row) in source.iter().enumerate() {
        for (c, address) in row.iter().enumerate() {
            put(&mut s, address, "2");
            let before = (r * 3 + c + 1) * 10;
            put(&mut s, destination[r][c], &before.to_string());
        }
    }
    copy(&mut s, "A1:C3");
    select(&mut s, "E1");
    let undo_before = undo_len(&s);

    let o = paste_special(&mut s, &[(OPERATION, &["multiply"])]);

    assert!(
        o.outcome.is_complete(),
        "multiply paste must succeed: {o:?}"
    );
    for (r, row) in destination.iter().enumerate() {
        for (c, address) in row.iter().enumerate() {
            let before = ((r * 3 + c + 1) * 10) as f64;
            assert_eq!(
                value_at(&s, address),
                Value::Number(before * 2.0),
                "{address} must be multiplied by the pasted 2"
            );
        }
    }
    assert_eq!(
        undo_len(&s),
        undo_before + 1,
        "one paste special must be exactly one undo step"
    );

    run_ok(&mut s, "history.undo", ParamValues::new());

    for (r, row) in destination.iter().enumerate() {
        for (c, address) in row.iter().enumerate() {
            let before = ((r * 3 + c + 1) * 10) as f64;
            assert_eq!(
                value_at(&s, address),
                Value::Number(before),
                "{address} must be back to its value before the paste after one undo"
            );
        }
    }
}

/// Scenario: Chưa sao chép gì
/// (ADDED requirement "Hộp thoại Dán đặc biệt mở được từ bàn phím, menu và ribbon").
///
/// Engine-level counterpart: with neither an internal copy nor clipboard text, the command
/// refuses, writes nothing, records no undo step and says why.
#[test]
fn scenario_nothing_copied_changes_no_cell_and_reports() {
    let mut s = session();
    put(&mut s, "A1", "giữ nguyên");
    assert!(
        s.clipboard().is_none(),
        "a fresh session has no internal copy"
    );
    select(&mut s, "C1");
    let before = book(&s).clone();
    let undo_before = undo_len(&s);

    let o = paste_special(&mut s, &[(WHAT, &["values", "value"])]);

    assert!(
        !o.outcome.is_complete(),
        "paste special with nothing copied must not report success: {o:?}"
    );
    assert_eq!(book(&s), &before, "no cell may change");
    assert_eq!(undo_len(&s), undo_before, "no undo step may be recorded");
    assert!(
        !vi_text(&o).trim().is_empty(),
        "the refusal must tell the person there is nothing to paste"
    );
}

/// Scenario: Văn bản từ ứng dụng khác
/// (ADDED requirement "Nguồn văn bản từ ứng dụng khác chỉ dán được giá trị").
///
/// Engine-level counterpart: text from another application (passed as `text`, as `edit.paste`
/// already receives it) pastes as values, and a formats-only paste of that text is refused
/// without changing anything.
#[test]
fn scenario_text_from_another_application_pastes_values_only() {
    let mut s = session();
    assert!(s.clipboard().is_none(), "the internal clipboard is empty");
    select(&mut s, "A1");
    let before = book(&s).clone();
    let undo_before = undo_len(&s);

    let refused = paste_special(&mut s, &[(TEXT, &["1\t2"]), (WHAT, &["formats", "format"])]);

    assert!(
        !refused.outcome.is_complete(),
        "formats-only from plain text must be unavailable: {refused:?}"
    );
    assert_eq!(
        book(&s),
        &before,
        "the refused paste may not change any cell"
    );
    assert_eq!(
        undo_len(&s),
        undo_before,
        "the refused paste records no undo step"
    );

    let o = paste_special(&mut s, &[(TEXT, &["1\t2"]), (WHAT, &["values", "value"])]);

    assert!(
        o.outcome.is_complete(),
        "values from plain text must paste: {o:?}"
    );
    assert_eq!(value_at(&s, "A1"), Value::Number(1.0));
    assert_eq!(value_at(&s, "B1"), Value::Number(2.0));
}
