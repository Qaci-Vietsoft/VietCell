#![cfg(test)]
//! Independent QA scenario tests for `fix-insert-pushing-data-off-grid` (RT-EDIT-21).
//!
//! Written from the approved proposal and the `engine/editing-operations` delta only, before
//! the fix exists. Requirement: "Structural insert and delete shift and adjust".
//!
//! Content at the grid edge (values, formulas, notes, comments, hyperlinks) must never be pushed
//! off the sheet by `row.insert`, `column.insert` or `data.subtotal`: the command fails naming
//! the cell, nothing changes and no undo step is recorded. Formatting alone does not block.

use std::sync::Arc;

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, CommandSpec, ParamValue, ParamValues},
    session::content::Content,
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, sheet::Sheet};

const LAST_ROW: u32 = 1_048_576;

// ---------------------------------------------------------------------------------------------
// Session helpers
// ---------------------------------------------------------------------------------------------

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

fn vi_catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(cat) => cat,
        Err(e) => unreachable!("Vietnamese catalogue must load: {e}"),
    }
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn command_spec<'a>(s: &'a Session, id: &str) -> &'a CommandSpec {
    match s.registry().find(id) {
        Some(spec) => spec,
        None => unreachable!("command `{id}` must be registered"),
    }
}

fn run(s: &mut Session, id: &str, params: ParamValues) -> CommandOutcome {
    let _ = command_spec(s, id);
    s.execute(id, params)
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) -> CommandOutcome {
    let outcome = run(s, id, params);
    assert!(
        outcome.outcome.is_complete(),
        "{id} must succeed: {outcome:?}"
    );
    outcome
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

fn select(s: &mut Session, address: &str) {
    run_ok(
        s,
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell(address))),
    );
}

fn add_note(s: &mut Session, address: &str, text: &str) {
    select(s, address);
    run_ok(
        s,
        "insert.note",
        ParamValues::new().with("text", ParamValue::Text(text.into())),
    );
}

fn add_comment(s: &mut Session, address: &str, text: &str) {
    run_ok(
        s,
        "review.newComment",
        ParamValues::new()
            .with("cell", ParamValue::Text(address.into()))
            .with("text", ParamValue::Text(text.into())),
    );
}

fn add_hyperlink(s: &mut Session, address: &str, url: &str) {
    select(s, address);
    run_ok(
        s,
        "insert.hyperlink",
        ParamValues::new().with("url", ParamValue::Text(url.into())),
    );
}

fn make_bold(s: &mut Session, address: &str) {
    select(s, address);
    run_ok(s, "home.bold", ParamValues::new());
}

fn row_insert(s: &mut Session, at: u32, count: u32) -> CommandOutcome {
    run(
        s,
        "row.insert",
        ParamValues::new()
            .with("at", ParamValue::Text(at.to_string()))
            .with("count", ParamValue::Text(count.to_string())),
    )
}

fn column_insert(s: &mut Session, at: &str, count: u32) -> CommandOutcome {
    run(
        s,
        "column.insert",
        ParamValues::new()
            .with("at", ParamValue::Text(at.into()))
            .with("count", ParamValue::Text(count.to_string())),
    )
}

fn subtotal(s: &mut Session, range: &str, group_by: &str, columns: &str) -> CommandOutcome {
    let spec = command_spec(s, "data.subtotal").clone();
    let params = match ParamValues::from_text(
        spec.params,
        vec![
            ("range", range),
            ("groupBy", group_by),
            ("function", "sum"),
            ("columns", columns),
        ],
    ) {
        Ok(values) => values,
        Err(e) => unreachable!("valid data.subtotal parameters: {e}"),
    };
    run(s, "data.subtotal", params)
}

// ---------------------------------------------------------------------------------------------
// Inspection helpers
// ---------------------------------------------------------------------------------------------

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

fn text_at(s: &Session, address: &str) -> String {
    match value_at(s, address) {
        Value::Text(t) => t.to_string(),
        other => panic!("{address} holds {other:?}, not text"),
    }
}

fn is_blank(s: &Session, address: &str) -> bool {
    matches!(value_at(s, address), Value::Blank)
}

/// Whether the cell carries formatting other than the default style.
fn is_formatted(s: &Session, address: &str) -> bool {
    first_sheet(s).cells.get(cell(address)).style != first_sheet(s).cells.get(cell("Z99")).style
}

fn undo_len(s: &Session) -> usize {
    match s.active_document() {
        Some(doc) => doc.history().undo_len(),
        None => unreachable!("active document must exist"),
    }
}

/// The workbook content and undo depth before a command, to prove the command left no trace.
struct Before {
    content: Arc<dyn Content>,
    undo_len: usize,
}

fn capture(s: &Session) -> Before {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    Before {
        content: doc.content_snapshot(),
        undo_len: doc.history().undo_len(),
    }
}

/// The outcome is a failure whose Vietnamese text names `address`, the workbook is exactly as
/// it was before and no undo step was recorded.
fn assert_refused_unchanged(s: &Session, outcome: &CommandOutcome, address: &str, before: &Before) {
    assert_eq!(
        outcome.outcome.kind(),
        "failed",
        "the command must fail rather than push {address} off the grid: {outcome:?}"
    );
    let formatted = outcome.format(&vi_catalogue());
    assert!(
        !formatted.is_success,
        "the formatted outcome must not report success: {formatted:?}"
    );
    assert!(
        formatted.text.contains(address),
        "the message must name {address}; got `{}`",
        formatted.text
    );
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    assert!(
        doc.content().same_content(before.content.as_ref()),
        "no cell, formula or range may change when the insert is refused"
    );
    assert_eq!(
        doc.history().undo_len(),
        before.undo_len,
        "a refused insert must not record an undo step"
    );
}

// ---------------------------------------------------------------------------------------------
// Scenario: Insert that would push content off the grid is refused
// ---------------------------------------------------------------------------------------------

/// GIVEN A1048576 holds a value, WHEN a row is inserted above it (the RT-EDIT-21 reproduction,
/// `row.insert at=5`), THEN the command fails naming A1048576, nothing changes and no undo step
/// is recorded.
#[test]
fn scenario_row_insert_pushing_value_off_grid_is_refused() {
    let mut s = session();
    put(&mut s, "A1", "đầu");
    put(&mut s, "A5", "giữa");
    put(&mut s, "A1048576", "cuối");
    let before = capture(&s);

    let outcome = row_insert(&mut s, 5, 1);

    assert_refused_unchanged(&s, &outcome, "A1048576", &before);
    assert_eq!(text_at(&s, "A1048576"), "cuối", "the edge value is kept");
    assert_eq!(text_at(&s, "A5"), "giữa", "nothing above the edge shifted");
    assert_eq!(text_at(&s, "A1"), "đầu");
}

/// "Anywhere above it": inserting at the very first row and at the last row itself are refused
/// the same way.
#[test]
fn scenario_row_insert_refused_at_first_row_and_at_last_row() {
    for at in [1, LAST_ROW] {
        let mut s = session();
        put(&mut s, "A1048576", "cuối");
        let before = capture(&s);

        let outcome = row_insert(&mut s, at, 1);

        assert_refused_unchanged(&s, &outcome, "A1048576", &before);
        assert_eq!(text_at(&s, "A1048576"), "cuối", "at={at}: value kept");
    }
}

/// A formula in the last row is content too.
#[test]
fn scenario_row_insert_refused_when_last_row_holds_a_formula() {
    let mut s = session();
    put(&mut s, "C1048576", "=1+1");
    let before = capture(&s);

    let outcome = row_insert(&mut s, 2, 1);

    assert_refused_unchanged(&s, &outcome, "C1048576", &before);
}

/// Inserting several rows pushes off the last `count` rows: content anywhere in that band is
/// named, not only content in the very last row.
#[test]
fn scenario_multi_row_insert_refused_when_content_is_in_last_count_rows() {
    let mut s = session();
    put(&mut s, "B1048574", "gần cuối");
    let before = capture(&s);

    let outcome = row_insert(&mut s, 10, 3);

    assert_refused_unchanged(&s, &outcome, "B1048574", &before);
    assert_eq!(text_at(&s, "B1048574"), "gần cuối");
}

/// Content just above the pushed-off band does not block: it shifts down into the last row.
#[test]
fn scenario_multi_row_insert_allowed_when_content_is_above_the_band() {
    let mut s = session();
    put(&mut s, "A1", "đầu");
    put(&mut s, "B1048573", "gần cuối");
    let undo_before = undo_len(&s);

    let outcome = row_insert(&mut s, 1, 3);

    assert!(
        outcome.outcome.is_complete(),
        "content outside the pushed-off band must not block: {outcome:?}"
    );
    assert_eq!(text_at(&s, "A4"), "đầu", "A1 shifted down by three rows");
    assert_eq!(
        text_at(&s, "B1048576"),
        "gần cuối",
        "B1048573 shifted into the last row"
    );
    assert!(is_blank(&s, "B1048573"));
    assert_eq!(
        undo_len(&s),
        undo_before + 1,
        "a successful insert is one undo step"
    );
}

// ---------------------------------------------------------------------------------------------
// Annotations at the edge count as content
// ---------------------------------------------------------------------------------------------

/// A note alone in the last row blocks a row insert.
#[test]
fn scenario_row_insert_refused_when_last_row_holds_a_note() {
    let mut s = session();
    add_note(&mut s, "A1048576", "ghi chú cuối");
    assert!(
        first_sheet(&s).notes.contains_key(&cell("A1048576")),
        "precondition: the note is stored on A1048576"
    );
    assert!(
        is_blank(&s, "A1048576"),
        "precondition: the note cell has no value"
    );
    let before = capture(&s);

    let outcome = row_insert(&mut s, 5, 1);

    assert_refused_unchanged(&s, &outcome, "A1048576", &before);
    assert!(
        first_sheet(&s).notes.contains_key(&cell("A1048576")),
        "the note stays on A1048576"
    );
}

/// A comment thread alone in the last row blocks a row insert.
#[test]
fn scenario_row_insert_refused_when_last_row_holds_a_comment() {
    let mut s = session();
    add_comment(&mut s, "D1048576", "bình luận cuối");
    assert!(
        first_sheet(&s).threads.contains_key(&cell("D1048576")),
        "precondition: the comment thread is stored on D1048576"
    );
    assert!(
        is_blank(&s, "D1048576"),
        "precondition: the comment cell has no value"
    );
    let before = capture(&s);

    let outcome = row_insert(&mut s, 5, 1);

    assert_refused_unchanged(&s, &outcome, "D1048576", &before);
}

/// A hyperlink in the last row blocks a row insert. (`insert.hyperlink` on an empty cell also
/// writes the link address as display text, so through commands a link never stands alone.)
#[test]
fn scenario_row_insert_refused_when_last_row_holds_a_hyperlink() {
    let mut s = session();
    add_hyperlink(&mut s, "E1048576", "https://example.com/cuoi");
    assert!(
        first_sheet(&s).hyperlinks.contains_key(&cell("E1048576")),
        "precondition: the hyperlink is stored on E1048576"
    );
    let before = capture(&s);

    let outcome = row_insert(&mut s, 5, 1);

    assert_refused_unchanged(&s, &outcome, "E1048576", &before);
    assert!(
        first_sheet(&s).hyperlinks.contains_key(&cell("E1048576")),
        "the hyperlink stays on E1048576"
    );
}

// ---------------------------------------------------------------------------------------------
// Scenario: Column insert at the right edge is refused the same way
// ---------------------------------------------------------------------------------------------

/// GIVEN XFD1 holds a value, WHEN a column is inserted to its left (`column.insert at=B`),
/// THEN the command fails naming XFD1 and the workbook is unchanged.
#[test]
fn scenario_column_insert_pushing_value_off_grid_is_refused() {
    let mut s = session();
    put(&mut s, "A1", "trái");
    put(&mut s, "B1", "kế");
    put(&mut s, "XFD1", "phải");
    let before = capture(&s);

    let outcome = column_insert(&mut s, "B", 1);

    assert_refused_unchanged(&s, &outcome, "XFD1", &before);
    assert_eq!(text_at(&s, "XFD1"), "phải", "the edge value is kept");
    assert_eq!(text_at(&s, "B1"), "kế", "nothing left of the edge shifted");
    assert_eq!(text_at(&s, "A1"), "trái");
}

/// Inserting several columns pushes off the last `count` columns.
#[test]
fn scenario_multi_column_insert_refused_when_content_is_in_last_count_columns() {
    let mut s = session();
    put(&mut s, "XFC5", "gần phải");
    let before = capture(&s);

    let outcome = column_insert(&mut s, "C", 2);

    assert_refused_unchanged(&s, &outcome, "XFC5", &before);
}

/// A note alone in the last column blocks a column insert.
#[test]
fn scenario_column_insert_refused_when_last_column_holds_a_note() {
    let mut s = session();
    add_note(&mut s, "XFD10", "ghi chú phải");
    assert!(
        first_sheet(&s).notes.contains_key(&cell("XFD10")),
        "precondition: the note is stored on XFD10"
    );
    assert!(
        is_blank(&s, "XFD10"),
        "precondition: the note cell has no value"
    );
    let before = capture(&s);

    let outcome = column_insert(&mut s, "A", 1);

    assert_refused_unchanged(&s, &outcome, "XFD10", &before);
}

/// Content in the column next to the edge does not block a one-column insert: it shifts into
/// the last column.
#[test]
fn scenario_column_insert_allowed_when_content_is_not_in_last_column() {
    let mut s = session();
    put(&mut s, "XFC1", "gần phải");

    let outcome = column_insert(&mut s, "B", 1);

    assert!(
        outcome.outcome.is_complete(),
        "content outside the pushed-off band must not block: {outcome:?}"
    );
    assert_eq!(text_at(&s, "XFD1"), "gần phải", "XFC1 shifted into XFD1");
    assert!(is_blank(&s, "XFC1"));
}

// ---------------------------------------------------------------------------------------------
// Scenario: Formatting alone at the edge does not block
// ---------------------------------------------------------------------------------------------

/// GIVEN the last row holds only formatting, WHEN a row is inserted, THEN the insert succeeds
/// and every cell with content shifts down by one row.
#[test]
fn scenario_formatting_only_last_row_does_not_block_row_insert() {
    let mut s = session();
    put(&mut s, "A1", "đầu");
    put(&mut s, "A5", "giữa");
    put(&mut s, "B1048575", "áp chót");
    make_bold(&mut s, "A1048576");
    make_bold(&mut s, "C1048576");
    for edge in ["A1048576", "C1048576"] {
        assert!(is_blank(&s, edge), "precondition: {edge} has no value");
        assert!(
            is_formatted(&s, edge),
            "precondition: {edge} carries formatting"
        );
    }
    let undo_before = undo_len(&s);

    let outcome = row_insert(&mut s, 3, 1);

    assert!(
        outcome.outcome.is_complete(),
        "formatting alone at the edge must not block: {outcome:?}"
    );
    assert_eq!(text_at(&s, "A1"), "đầu", "content above the insert stays");
    assert_eq!(text_at(&s, "A6"), "giữa", "A5 shifted down by one row");
    assert!(is_blank(&s, "A5"));
    assert_eq!(
        text_at(&s, "B1048576"),
        "áp chót",
        "B1048575 shifted into the last row"
    );
    assert_eq!(
        undo_len(&s),
        undo_before + 1,
        "a successful insert is one undo step"
    );
}

/// The same for the last column: formatting alone in column XFD does not block.
#[test]
fn scenario_formatting_only_last_column_does_not_block_column_insert() {
    let mut s = session();
    put(&mut s, "B2", "giữa");
    make_bold(&mut s, "XFD2");
    assert!(is_blank(&s, "XFD2"), "precondition: XFD2 has no value");
    assert!(
        is_formatted(&s, "XFD2"),
        "precondition: XFD2 carries formatting"
    );

    let outcome = column_insert(&mut s, "A", 1);

    assert!(
        outcome.outcome.is_complete(),
        "formatting alone at the edge must not block: {outcome:?}"
    );
    assert_eq!(text_at(&s, "C2"), "giữa", "B2 shifted right by one column");
}

// ---------------------------------------------------------------------------------------------
// Scenario: Subtotals do not push content off the grid
// ---------------------------------------------------------------------------------------------

fn subtotal_data(s: &mut Session) {
    for (addr, val) in [
        ("A1", "Vùng"),
        ("B1", "Số"),
        ("A2", "Bắc"),
        ("B2", "1"),
        ("A3", "Bắc"),
        ("B3", "2"),
        ("A4", "Nam"),
        ("B4", "3"),
        ("A5", "Nam"),
        ("B5", "4"),
    ] {
        put(s, addr, val);
    }
}

/// Control: the same subtotal succeeds when the last row is empty, so the refusal below is
/// about the edge content and not about the data.
#[test]
fn control_subtotal_without_edge_content_succeeds() {
    let mut s = session();
    subtotal_data(&mut s);

    let outcome = subtotal(&mut s, "A1:B5", "A", "B");

    assert!(
        outcome.outcome.is_complete(),
        "subtotal on plain data must succeed: {outcome:?}"
    );
}

/// GIVEN a data range whose subtotal rows would push a value in the last row off the grid,
/// WHEN subtotals are applied, THEN the command fails with the same message (naming the cell)
/// and the workbook is unchanged.
#[test]
fn scenario_subtotal_pushing_value_off_grid_is_refused() {
    let mut s = session();
    subtotal_data(&mut s);
    put(&mut s, "A1048576", "cuối");
    let before = capture(&s);

    let outcome = subtotal(&mut s, "A1:B5", "A", "B");

    assert_refused_unchanged(&s, &outcome, "A1048576", &before);
    assert_eq!(text_at(&s, "A1048576"), "cuối", "the edge value is kept");
    assert_eq!(text_at(&s, "A4"), "Nam", "the data range is untouched");
}

/// "The same message": the subtotal refusal reads exactly like the row-insert refusal for the
/// same edge cell.
#[test]
fn scenario_subtotal_refusal_uses_the_same_message_as_row_insert() {
    let cat = vi_catalogue();

    let mut by_insert = session();
    subtotal_data(&mut by_insert);
    put(&mut by_insert, "A1048576", "cuối");
    let insert_outcome = row_insert(&mut by_insert, 3, 1);

    let mut by_subtotal = session();
    subtotal_data(&mut by_subtotal);
    put(&mut by_subtotal, "A1048576", "cuối");
    let subtotal_outcome = subtotal(&mut by_subtotal, "A1:B5", "A", "B");

    assert_eq!(
        insert_outcome.outcome.kind(),
        "failed",
        "{insert_outcome:?}"
    );
    assert_eq!(
        subtotal_outcome.outcome.kind(),
        "failed",
        "{subtotal_outcome:?}"
    );
    assert_eq!(
        subtotal_outcome.format(&cat).text,
        insert_outcome.format(&cat).text,
        "subtotal must refuse with the same message as row insert"
    );
}
