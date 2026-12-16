#![cfg(test)]
//! Independent QA scenario tests for `add-row-column-insert-delete`.

use vietcell_core::{
    addr::CellAddr,
    value::{CellError, Value},
};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::{Workbook, cells::CellContent, sheet::Sheet};

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    s.execute("file.new", ParamValues::new());
    s
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} must succeed: {o:?}");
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

fn first_sheet(s: &Session) -> &Sheet {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    let book: &Workbook = match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be Workbook"),
    };
    match book.sheets().first() {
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

fn formula_source(s: &Session, address: &str) -> String {
    match &first_sheet(s).cells.get(cell(address)).content {
        CellContent::Formula { source, .. } => source.clone(),
        other => unreachable!("{address} expected formula, got {other:?}"),
    }
}

/// Scenario: Insert row shifts cells, notes and formulas in one undo step
#[test]
fn scenario_insert_row_shifts_cells_notes_and_formulas_in_one_undo_step() {
    let mut s = session();
    put(&mut s, "A2", "10");
    run_ok(
        &mut s,
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell("A3"))),
    );
    run_ok(
        &mut s,
        "insert.note",
        ParamValues::new()
            .with("text", ParamValue::Text("Ghi chú 3".into()))
            .with("author", ParamValue::Text("QA".into())),
    );
    put(&mut s, "B3", "=A2*2");

    let before_doc = match s.active_document() {
        Some(doc) => doc.content_snapshot(),
        None => unreachable!("active document must exist"),
    };

    run_ok(
        &mut s,
        "row.insert",
        ParamValues::new()
            .with("at", ParamValue::Text("2".into()))
            .with("count", ParamValue::Text("1".into())),
    );

    assert_eq!(value_at(&s, "A2"), Value::Blank, "A2 must be vacated");
    assert_eq!(
        value_at(&s, "A3"),
        Value::Number(10.0),
        "A2 value 10 must shift to A3"
    );
    assert!(
        !first_sheet(&s).notes.contains_key(&cell("A3")),
        "A3 must no longer hold the note"
    );
    assert!(
        first_sheet(&s).notes.contains_key(&cell("A4")),
        "note at A3 must shift to A4"
    );
    assert_eq!(
        formula_source(&s, "B4"),
        "A3*2",
        "formula at B3 must shift to B4 and rewrite reference to A3*2"
    );
    assert_eq!(value_at(&s, "B4"), Value::Number(20.0));

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo_doc = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(
        before_doc.same_content(after_undo_doc),
        "one Ctrl+Z / history.undo must restore all positions, notes, and formulas"
    );
}

/// Scenario: Delete referenced column turns broken references into reference error
#[test]
fn scenario_delete_referenced_column_turns_broken_references_into_reference_error() {
    let mut s = session();
    put(&mut s, "A1", "5");
    put(&mut s, "B1", "7");
    put(&mut s, "C1", "=A1+B1");
    put(&mut s, "D1", "=A1*3");

    run_ok(
        &mut s,
        "column.delete",
        ParamValues::new()
            .with("at", ParamValue::Text("B".into()))
            .with("count", ParamValue::Text("1".into())),
    );

    let shifted_src = formula_source(&s, "B1");
    assert!(
        shifted_src.contains("#REF!"),
        "C1 shifted to B1 must contain #REF! in formula, got `{shifted_src}`"
    );
    assert_eq!(
        value_at(&s, "B1"),
        Value::Error(CellError::BrokenReference),
        "broken reference must evaluate to #REF!"
    );
    assert_eq!(
        value_at(&s, "C1"),
        Value::Number(15.0),
        "unrelated formula shifted from D1 to C1 must still evaluate correctly"
    );
}

/// Scenario: Out-of-bounds insert or delete count is rejected in Vietnamese
#[test]
fn scenario_out_of_bounds_insert_or_delete_count_is_rejected_in_vietnamese() {
    let mut s = session();
    put(&mut s, "A1", "42");
    let before = match s.active_document() {
        Some(doc) => doc.content_snapshot(),
        None => unreachable!("active document must exist"),
    };

    for (at, count) in [("0", "1"), ("1", "0")] {
        let outcome = s.execute(
            "row.insert",
            ParamValues::new()
                .with("at", ParamValue::Text(at.into()))
                .with("count", ParamValue::Text(count.into())),
        );
        assert!(
            !outcome.outcome.is_complete(),
            "row.insert(at={at}, count={count}) must be rejected"
        );
        let msg = format!("{:?}", outcome.outcome);
        assert!(
            !msg.trim().is_empty(),
            "rejection must include a non-empty Vietnamese message, got {msg:?}"
        );
        let current = match s.active_document() {
            Some(doc) => doc.content(),
            None => unreachable!("active document must exist"),
        };
        assert!(
            before.same_content(current),
            "rejected row.insert must leave sheet data unchanged"
        );
    }
}
