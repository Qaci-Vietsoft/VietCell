#![cfg(test)]
//! Independent QA scenario tests for `fix-describe-refuses-overwrite` (defect RT-ANA-05).
//!
//! Written from the approved proposal and the `analysis/data-tools` delta spec only, before
//! implementation. Delta scenario under test (requirement "Every data tool is a command
//! available headless and reports its effect"):
//!
//! > A tool that writes a result block does not overwrite data silently.
//! > WHEN descriptive statistics are asked for A1:A3 with the result placed at C1 while C2 holds
//! > text, or placed at A3 so the result would cover the input
//! > THEN the command fails naming the destination, nothing is written and no undo step is
//! > added; with an empty destination the result is written and the command reports the range
//! > it wrote.
//!
//! Tests marked "proposal" cover claims of `proposal.md` ("What Changes" and "Agent đã chọn, PIC
//! cần xác nhận") that the delta scenario does not spell out. The implementation must not alter,
//! ignore or disable these tests.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, Outcome, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, sheet::Sheet};

fn vi_catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(c) => c,
        Err(e) => unreachable!("vietnamese catalogue must load: {e}"),
    }
}

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(r) => r,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    let open = s.execute("file.new", ParamValues::new());
    assert!(
        open.outcome.is_complete(),
        "file.new must succeed: {open:?}"
    );
    s
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) -> CommandOutcome {
    let o = s.execute(id, params);
    assert!(
        o.outcome.is_complete(),
        "{id} must succeed: {} / {o:?}",
        o.format(&vi_catalogue()).text
    );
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

fn book(s: &Session) -> &Workbook {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be Workbook"),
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

fn value_rc(s: &Session, row: u32, col: u32) -> Value {
    match CellAddr::new(row, col) {
        Ok(addr) => first_sheet(s).cells.get(addr).cached_value().clone(),
        Err(e) => unreachable!("row {row} col {col} must be a valid cell: {e}"),
    }
}

fn undo_len(s: &Session) -> usize {
    match s.active_document() {
        Some(doc) => doc.history().undo_len(),
        None => unreachable!("active document must exist"),
    }
}

fn describe(s: &mut Session, range: &str, destination: &str) -> CommandOutcome {
    let range = match range.parse() {
        Ok(r) => r,
        Err(e) => unreachable!("`{range}` must parse as RangeAddr: {e}"),
    };
    s.execute(
        "analysis.describe",
        ParamValues::new()
            .with("range", ParamValue::Range(range))
            .with("destination", ParamValue::Cell(cell(destination))),
    )
}

/// Every message of a formatted outcome (text and warnings), with `$` removed so absolute and
/// relative references read the same.
fn all_text(out: &CommandOutcome) -> String {
    let f = out.format(&vi_catalogue());
    let mut text = f.text.clone();
    for w in &f.warnings {
        text.push('\n');
        text.push_str(w);
    }
    text.replace('$', "")
}

/// A refusal must be a real command failure: the command was found, its parameters were valid,
/// and the body itself failed. A schema or lookup error would otherwise satisfy "not complete".
fn assert_refused(out: &CommandOutcome, label: &str) {
    assert!(
        out.diagnostic.is_none(),
        "{label}: analysis.describe must be registered and its parameters valid: {out:?}"
    );
    assert!(
        matches!(
            out.outcome,
            Outcome::Failed { .. } | Outcome::FailedWithContext { .. }
        ),
        "{label}: expected the command to fail, got {:?} / {}",
        out.outcome,
        out.format(&vi_catalogue()).text
    );
    assert!(
        !out.format(&vi_catalogue()).is_success,
        "{label}: a refusal must not be presented as success: {out:?}"
    );
}

/// Column letters to a 1-based column number.
fn column_number(letters: &str) -> u32 {
    letters
        .bytes()
        .fold(0, |n, b| n * 26 + u32::from(b - b'A') + 1)
}

/// Splits `D16` into (row 16, column 4); `None` when the text is not an A1 cell reference.
fn split_cell(text: &str) -> Option<(u32, u32)> {
    let letters: String = text
        .chars()
        .take_while(|c| c.is_ascii_uppercase())
        .collect();
    let digits = &text[letters.len()..];
    if letters.is_empty() || digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let row = digits.parse().ok()?;
    Some((row, column_number(&letters)))
}

/// The first `<anchor>:<cell>` range named in `text`, as its bottom-right (row, column).
fn reported_block_end(text: &str, anchor: &str) -> Option<(u32, u32)> {
    let needle = format!("{anchor}:");
    let mut rest = text;
    while let Some(at) = rest.find(&needle) {
        let tail = &rest[at + needle.len()..];
        let end: String = tail
            .chars()
            .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            .collect();
        if let Some(found) = split_cell(&end) {
            return Some(found);
        }
        rest = tail;
    }
    None
}

/// Non-blank cells in columns `first_col..=12`, rows 1..=80: the area a result placed at
/// column `first_col` would occupy.
fn written_cells(s: &Session, first_col: u32) -> Vec<(u32, u32)> {
    let mut found = Vec::new();
    for row in 1..=80u32 {
        for col in first_col..=12u32 {
            if value_rc(s, row, col) != Value::Blank {
                found.push((row, col));
            }
        }
    }
    found
}

fn numbers_in(s: &Session, cells: &[(u32, u32)]) -> Vec<f64> {
    cells
        .iter()
        .filter_map(|&(row, col)| match value_rc(s, row, col) {
            Value::Number(v) => Some(v),
            _ => None,
        })
        .collect()
}

fn assert_contains_number(numbers: &[f64], expected: f64, label: &str) {
    assert!(
        numbers.iter().any(|v| (*v - expected).abs() < 1e-9),
        "{label}: result must contain {expected}, got {numbers:?}"
    );
}

/// A1:A3 = 5, 7, 9 as in the defect repro `R08.vcs`.
fn seed_five_seven_nine(s: &mut Session) {
    put(s, "A1", "5");
    put(s, "A2", "7");
    put(s, "A3", "9");
}

/// Scenario (delta): A tool that writes a result block does not overwrite data silently —
/// result placed at C1 while C2 holds text. The command fails naming the destination, C2 still
/// holds "Quan trọng", no other cell changes and no undo step is added.
#[test]
fn scenario_describe_refuses_destination_holding_text() {
    let mut s = session();
    seed_five_seven_nine(&mut s);
    put(&mut s, "C2", "Quan trọng");
    let before = book(&s).clone();
    let undo_before = undo_len(&s);

    let out = describe(&mut s, "A1:A3", "C1");

    assert_refused(&out, "destination C1 with text in C2");
    let text = all_text(&out);
    assert!(
        text.contains("C1"),
        "the failure must name the destination C1, got `{text}`"
    );
    assert_eq!(value_at(&s, "C2"), Value::text("Quan trọng"));
    assert!(
        book(&s) == &before,
        "nothing may be written when the command is refused"
    );
    assert_eq!(
        undo_len(&s),
        undo_before,
        "a refused command must not add an undo step"
    );
}

/// Scenario (delta): A tool that writes a result block does not overwrite data silently —
/// result placed at A3 over the input A1:A8. The command fails naming the destination and the
/// input A1:A8 stays intact, with no undo step added.
#[test]
fn scenario_describe_refuses_destination_covering_input() {
    let mut s = session();
    for row in 1..=8u32 {
        put(&mut s, &format!("A{row}"), &row.to_string());
    }
    let before = book(&s).clone();
    let undo_before = undo_len(&s);

    let out = describe(&mut s, "A1:A8", "A3");

    assert_refused(&out, "destination A3 inside input A1:A8");
    let text = all_text(&out);
    assert!(
        text.contains("A3"),
        "the failure must name the destination A3, got `{text}`"
    );
    for row in 1..=8u32 {
        assert_eq!(
            value_at(&s, &format!("A{row}")),
            Value::Number(f64::from(row)),
            "input cell A{row} must stay intact"
        );
    }
    assert!(
        book(&s) == &before,
        "nothing may be written when the command is refused"
    );
    assert_eq!(
        undo_len(&s),
        undo_before,
        "a refused command must not add an undo step"
    );
}

/// Scenario (delta): with an empty destination the result is written — part one: the
/// statistics of A1:A3 = 5, 7, 9 appear at C1, the operation is exactly one undo step, and one
/// undo returns the workbook to its exact previous state (also the existing scenario "Each
/// operation is one undo step").
#[test]
fn scenario_describe_writes_to_empty_destination_as_one_undo_step() {
    let mut s = session();
    seed_five_seven_nine(&mut s);
    let before = book(&s).clone();
    let undo_before = undo_len(&s);

    let out = run_ok(
        &mut s,
        "analysis.describe",
        ParamValues::new()
            .with(
                "range",
                ParamValue::Range(match "A1:A3".parse() {
                    Ok(r) => r,
                    Err(e) => unreachable!("A1:A3 must parse: {e}"),
                }),
            )
            .with("destination", ParamValue::Cell(cell("C1"))),
    );
    assert!(out.format(&vi_catalogue()).is_success);

    let written = written_cells(&s, 3);
    assert!(
        written.contains(&(1, 3)),
        "the result block must start at C1, written cells: {written:?}"
    );
    let numbers = numbers_in(&s, &written);
    for (expected, label) in [(3.0, "count"), (7.0, "mean"), (5.0, "min"), (9.0, "max")] {
        assert_contains_number(&numbers, expected, label);
    }
    assert_eq!(
        undo_len(&s),
        undo_before + 1,
        "the operation must add exactly one undo step"
    );

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert!(
        book(&s) == &before,
        "one undo must return the workbook to its exact previous state"
    );
}

/// Scenario (delta): with an empty destination the command reports the range it wrote — part
/// two: the result names a block `C1:<cell>` that covers every cell the command wrote (it may
/// be larger, for example to include blank label cells).
#[test]
fn scenario_describe_reports_the_range_it_wrote() {
    let mut s = session();
    seed_five_seven_nine(&mut s);

    let out = describe(&mut s, "A1:A3", "C1");
    assert!(
        out.outcome.is_complete(),
        "describe to an empty destination must succeed: {out:?}"
    );
    let text = all_text(&out);
    let written = written_cells(&s, 3);
    assert!(!written.is_empty(), "the result must be written");

    let Some((last_row, last_col)) = reported_block_end(&text, "C1") else {
        unreachable!(
            "the result must report the range it wrote as C1:<cell>; got outcome {:?} / text `{text}`",
            out.outcome
        )
    };
    for &(row, col) in &written {
        assert!(
            row <= last_row && col <= last_col,
            "reported block C1:..(row {last_row}, col {last_col}) must cover written cell \
             (row {row}, col {col}); text `{text}`"
        );
    }
}

/// Proposal ("What Changes"): the refusal uses the same message as `data.textToColumns`,
/// "Vùng đích đã có dữ liệu.", together with the destination.
#[test]
fn proposal_describe_refusal_uses_destination_has_data_message() {
    let mut s = session();
    seed_five_seven_nine(&mut s);
    put(&mut s, "C2", "Quan trọng");

    let out = describe(&mut s, "A1:A3", "C1");

    assert_refused(&out, "destination C1 with text in C2");
    let text = all_text(&out);
    assert!(
        text.contains("Vùng đích đã có dữ liệu."),
        "expected the Vietnamese destination-has-data message, got `{text}`"
    );
}

/// Proposal ("What Changes"): a destination that overlaps the input is refused even when the
/// overlapped input cells are empty — input A1:A8 with only A1:A3 filled, destination A5.
#[test]
fn proposal_describe_refuses_overlap_with_empty_input_cells() {
    let mut s = session();
    seed_five_seven_nine(&mut s);
    let before = book(&s).clone();
    let undo_before = undo_len(&s);

    let out = describe(&mut s, "A1:A8", "A5");

    assert_refused(&out, "destination A5 inside input A1:A8");
    let text = all_text(&out);
    assert!(
        text.contains("A5"),
        "the failure must name the destination A5, got `{text}`"
    );
    assert!(
        book(&s) == &before,
        "nothing may be written when the command is refused"
    );
    assert_eq!(undo_len(&s), undo_before);
}

/// Proposal ("What Changes": a non-empty cell blocks the write): a formula in the destination
/// block counts as data, so the command is refused and the formula cell is kept.
#[test]
fn proposal_describe_refuses_destination_holding_formula() {
    let mut s = session();
    seed_five_seven_nine(&mut s);
    put(&mut s, "C3", "=1+1");
    let before = book(&s).clone();
    let undo_before = undo_len(&s);

    let out = describe(&mut s, "A1:A3", "C1");

    assert_refused(&out, "destination C1 with a formula in C3");
    assert!(
        book(&s) == &before,
        "nothing may be written when the command is refused"
    );
    assert_eq!(undo_len(&s), undo_before);
}

/// Proposal ("Agent đã chọn, PIC cần xác nhận"): a cell with only formatting (no value, no
/// formula) counts as empty. The destination block C1:E20 is made bold first; describe at C1
/// must still write the result. Regression guard: expected to pass before and after the fix.
#[test]
fn proposal_describe_treats_formatting_only_cells_as_empty() {
    let mut s = session();
    seed_five_seven_nine(&mut s);
    let unformatted = book(&s).clone();
    run_ok(
        &mut s,
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell("C1")))
            .with("range", ParamValue::Text("C1:E20".into())),
    );
    run_ok(&mut s, "home.bold", ParamValues::new());
    assert!(
        book(&s) != &unformatted,
        "home.bold must record formatting, otherwise this test proves nothing"
    );
    assert_eq!(value_at(&s, "C2"), Value::Blank, "formatting adds no value");
    let undo_before = undo_len(&s);

    let out = describe(&mut s, "A1:A3", "C1");

    assert!(
        out.outcome.is_complete(),
        "formatting-only cells must count as empty: {out:?} / {}",
        out.format(&vi_catalogue()).text
    );
    let numbers = numbers_in(&s, &written_cells(&s, 3));
    assert_contains_number(&numbers, 3.0, "count");
    assert_contains_number(&numbers, 7.0, "mean");
    assert_eq!(undo_len(&s), undo_before + 1);
}

/// Control: data outside the result block does not block the command (no false refusal) and
/// is left untouched.
#[test]
fn control_describe_ignores_data_outside_result_block() {
    let mut s = session();
    seed_five_seven_nine(&mut s);
    put(&mut s, "Z50", "Ghi chú");

    let out = describe(&mut s, "A1:A3", "C1");

    assert!(
        out.outcome.is_complete(),
        "data far from the result block must not block it: {out:?} / {}",
        out.format(&vi_catalogue()).text
    );
    assert_eq!(value_at(&s, "Z50"), Value::text("Ghi chú"));
    assert_contains_number(&numbers_in(&s, &written_cells(&s, 3)), 7.0, "mean");
}

/// Control: after a refusal the session stays usable — retrying with an empty destination
/// succeeds and adds exactly one undo step, and C2 keeps its text.
#[test]
fn control_describe_retry_at_empty_destination_after_refusal() {
    let mut s = session();
    seed_five_seven_nine(&mut s);
    put(&mut s, "C2", "Quan trọng");
    let undo_before = undo_len(&s);

    let refused = describe(&mut s, "A1:A3", "C1");
    assert_refused(&refused, "destination C1 with text in C2");

    let out = describe(&mut s, "A1:A3", "F1");
    assert!(
        out.outcome.is_complete(),
        "describe to the empty destination F1 must succeed: {out:?}"
    );
    assert_eq!(value_at(&s, "C2"), Value::text("Quan trọng"));
    assert_contains_number(&numbers_in(&s, &written_cells(&s, 6)), 7.0, "mean");
    assert_eq!(undo_len(&s), undo_before + 1);
}
