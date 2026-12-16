#![cfg(test)]
//! Integration tests for row.insert, row.delete, column.insert, column.delete.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::Workbook;

fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().expect("registry")).expect("session");
    s.execute("file.new", ParamValues::new());
    s
}

fn cell(text: &str) -> CellAddr {
    text.parse().expect("a cell address")
}

fn put(s: &mut Session, address: &str, text: &str) {
    let outcome = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(
        outcome.outcome.is_complete(),
        "{address} = {text}: {outcome:?}"
    );
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}

fn read(s: &Session, address: &str) -> Value {
    let b = book(s);
    let sheet = b.sheets().first().expect("a sheet");
    sheet.cells.get(cell(address)).cached_value().clone()
}

fn at_num(s: &Session, address: &str) -> f64 {
    match read(s, address) {
        Value::Number(n) => n,
        other => panic!("{address} holds {other:?}, not a number"),
    }
}

fn is_blank(s: &Session, address: &str) -> bool {
    matches!(read(s, address), Value::Blank)
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} failed: {o:?}");
}

fn row_insert(s: &mut Session, at: u32, count: u32) {
    run_ok(
        s,
        "row.insert",
        ParamValues::new()
            .with("at", ParamValue::Text(at.to_string()))
            .with("count", ParamValue::Text(count.to_string())),
    );
}

fn row_delete(s: &mut Session, at: u32, count: u32) {
    run_ok(
        s,
        "row.delete",
        ParamValues::new()
            .with("at", ParamValue::Text(at.to_string()))
            .with("count", ParamValue::Text(count.to_string())),
    );
}

fn col_insert(s: &mut Session, at: &str, count: u32) {
    run_ok(
        s,
        "column.insert",
        ParamValues::new()
            .with("at", ParamValue::Text(at.into()))
            .with("count", ParamValue::Text(count.to_string())),
    );
}

fn col_delete(s: &mut Session, at: &str, count: u32) {
    run_ok(
        s,
        "column.delete",
        ParamValues::new()
            .with("at", ParamValue::Text(at.into()))
            .with("count", ParamValue::Text(count.to_string())),
    );
}

/// Inserting 2 rows at row 2 pushes A2="b" down to A4 and leaves A1="a" in place.
#[test]
fn insert_2_rows_shifts_data_down() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A2", "2");
    put(&mut s, "A3", "3");

    row_insert(&mut s, 2, 2);

    assert_eq!(at_num(&s, "A1"), 1.0, "A1 unchanged");
    assert!(is_blank(&s, "A2"), "A2 vacated");
    assert!(is_blank(&s, "A3"), "A3 vacated");
    assert_eq!(at_num(&s, "A4"), 2.0, "old A2 shifted to A4");
    assert_eq!(at_num(&s, "A5"), 3.0, "old A3 shifted to A5");
}

/// Deleting row 2 shifts A3="c" up to A2 and clears A3.
#[test]
fn delete_row_shifts_data_up() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A2", "2");
    put(&mut s, "A3", "3");

    row_delete(&mut s, 2, 1);

    assert_eq!(at_num(&s, "A1"), 1.0, "A1 unchanged");
    assert_eq!(at_num(&s, "A2"), 3.0, "old A3 moved up to A2");
    assert!(is_blank(&s, "A3"), "old A3 slot now empty");
}

/// Inserting a column at B shifts B data to C.
#[test]
fn insert_column_shifts_data_right() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "B1", "2");
    put(&mut s, "C1", "3");

    col_insert(&mut s, "B", 1);

    assert_eq!(at_num(&s, "A1"), 1.0, "A1 unchanged");
    assert!(is_blank(&s, "B1"), "B1 vacated");
    assert_eq!(at_num(&s, "C1"), 2.0, "old B1 shifted to C1");
    assert_eq!(at_num(&s, "D1"), 3.0, "old C1 shifted to D1");
}

/// Deleting column B shifts C to B.
#[test]
fn delete_column_shifts_data_left() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "B1", "2");
    put(&mut s, "C1", "3");

    col_delete(&mut s, "B", 1);

    assert_eq!(at_num(&s, "A1"), 1.0, "A1 unchanged");
    assert_eq!(at_num(&s, "B1"), 3.0, "old C1 moved to B1");
    assert!(is_blank(&s, "C1"), "old C1 slot now empty");
}

/// Notes travel with their row when rows are inserted above them.
#[test]
fn notes_move_with_their_row_on_row_insert() {
    let mut s = session();
    put(&mut s, "A2", "data");
    // Add a note at A2.
    run_ok(
        &mut s,
        "insert.note",
        ParamValues::new()
            .with("text", ParamValue::Text("my note".into()))
            .with("author", ParamValue::Text("test".into())),
    );
    // The selection is at A1 by default; move to A2 first.
    run_ok(
        &mut s,
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell("A2"))),
    );
    run_ok(
        &mut s,
        "insert.note",
        ParamValues::new()
            .with("text", ParamValue::Text("my note".into()))
            .with("author", ParamValue::Text("test".into())),
    );

    // Insert a row above row 2.
    row_insert(&mut s, 1, 1);

    let b = book(&s);
    let sheet = b.sheets().first().unwrap();
    // Note should now be at A3 (shifted from A2 to A3).
    let note_a3 = sheet.notes.contains_key(&cell("A3"));
    let note_a2 = sheet.notes.contains_key(&cell("A2"));
    assert!(note_a3, "note moved from A2 to A3");
    assert!(!note_a2, "A2 no longer has a note");
}

/// Inserting a row is undoable: undo restores the original layout.
#[test]
fn row_insert_is_undoable() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A2", "2");

    let snapshot = s.active_document().unwrap().content_snapshot();

    row_insert(&mut s, 2, 1);
    assert!(is_blank(&s, "A2"), "row was inserted");

    s.execute("history.undo", ParamValues::new());
    assert!(
        snapshot.same_content(s.active_document().unwrap().content()),
        "undo restored the original workbook"
    );
}

/// Deleting a row is undoable.
#[test]
fn row_delete_is_undoable() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A2", "2");

    let snapshot = s.active_document().unwrap().content_snapshot();

    row_delete(&mut s, 1, 1);
    assert_eq!(at_num(&s, "A1"), 2.0, "row was deleted");

    s.execute("history.undo", ParamValues::new());
    assert!(
        snapshot.same_content(s.active_document().unwrap().content()),
        "undo restored the original workbook"
    );
}

/// Column insert is undoable.
#[test]
fn column_insert_is_undoable() {
    let mut s = session();
    put(&mut s, "B1", "2");

    let snapshot = s.active_document().unwrap().content_snapshot();

    col_insert(&mut s, "B", 1);
    assert!(is_blank(&s, "B1"), "column was inserted");
    assert_eq!(at_num(&s, "C1"), 2.0, "data shifted right");

    s.execute("history.undo", ParamValues::new());
    assert!(
        snapshot.same_content(s.active_document().unwrap().content()),
        "undo restored the original workbook"
    );
}

/// Column delete is undoable.
#[test]
fn column_delete_is_undoable() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "B1", "2");

    let snapshot = s.active_document().unwrap().content_snapshot();

    col_delete(&mut s, "A", 1);
    assert_eq!(at_num(&s, "A1"), 2.0, "column was deleted");

    s.execute("history.undo", ParamValues::new());
    assert!(
        snapshot.same_content(s.active_document().unwrap().content()),
        "undo restored the original workbook"
    );
}

/// Count can be specified as a column letter for column ops.
#[test]
fn column_ops_accept_column_letter_strings() {
    let mut s = session();
    put(&mut s, "C1", "3");

    // Insert at column "C" (letter), count 1.
    run_ok(
        &mut s,
        "column.insert",
        ParamValues::new()
            .with("at", ParamValue::Text("C".into()))
            .with("count", ParamValue::Text("1".into())),
    );
    assert!(is_blank(&s, "C1"), "C vacated");
    assert_eq!(at_num(&s, "D1"), 3.0, "data shifted to D1");
}

// ---------------------------------------------------------------------------
// A table's range and a conditional-formatting rule's ranges are structural-edit-aware, the
// same coverage a formula reference already gets: inserting or deleting rows through them grows,
// shrinks or shifts them, rather than leaving a stale range behind.
// ---------------------------------------------------------------------------

fn make_table(s: &mut Session, range: &str) {
    run_ok(
        s,
        "selection.set",
        ParamValues::new()
            .with(
                "cell",
                ParamValue::Cell(cell(range.split(':').next().unwrap())),
            )
            .with("range", ParamValue::Text(range.into())),
    );
    run_ok(s, "insert.table", ParamValues::new());
}

fn make_cf_rule(s: &mut Session, range: &str) {
    run_ok(
        s,
        "home.conditionalFormat",
        ParamValues::new()
            .with("range", ParamValue::Text(range.into()))
            .with("kind", ParamValue::Text("cellIs".into()))
            .with("operator", ParamValue::Text("greater".into()))
            .with("value", ParamValue::Text("0".into())),
    );
}

fn table_range(s: &Session) -> String {
    book(s).sheets().first().unwrap().tables[0].range.to_a1()
}

fn cf_rule_range(s: &Session) -> String {
    book(s)
        .sheets()
        .first()
        .unwrap()
        .cf_rules
        .iter()
        .next()
        .unwrap()
        .1
        .ranges[0]
        .to_a1()
}

#[test]
fn inserting_a_row_through_a_tables_middle_grows_it() {
    let mut s = session();
    put(&mut s, "A1", "Tên");
    put(&mut s, "A2", "An");
    put(&mut s, "A3", "Bình");
    make_table(&mut s, "A1:A3");
    row_insert(&mut s, 2, 1);
    assert_eq!(
        table_range(&s),
        "A1:A4",
        "the table must grow by the inserted row"
    );
}

#[test]
fn inserting_a_row_entirely_above_a_table_shifts_it_without_growing() {
    let mut s = session();
    put(&mut s, "C1", "Tên");
    put(&mut s, "C2", "An");
    make_table(&mut s, "C1:C2");
    row_insert(&mut s, 1, 1);
    assert_eq!(
        table_range(&s),
        "C2:C3",
        "a row inserted above the table shifts it down, not growing it",
    );
}

#[test]
fn inserting_a_row_below_a_table_leaves_it_unchanged() {
    let mut s = session();
    put(&mut s, "A1", "Tên");
    put(&mut s, "A2", "An");
    make_table(&mut s, "A1:A2");
    row_insert(&mut s, 5, 1);
    assert_eq!(
        table_range(&s),
        "A1:A2",
        "a row inserted well below the table must not touch it"
    );
}

#[test]
fn deleting_a_row_through_a_tables_middle_shrinks_it() {
    let mut s = session();
    put(&mut s, "A1", "Tên");
    put(&mut s, "A2", "An");
    put(&mut s, "A3", "Bình");
    put(&mut s, "A4", "Cường");
    make_table(&mut s, "A1:A4");
    row_delete(&mut s, 3, 1);
    assert_eq!(
        table_range(&s),
        "A1:A3",
        "the table must shrink by the deleted row"
    );
}

#[test]
fn deleting_a_row_entirely_above_a_table_shifts_it_up() {
    let mut s = session();
    put(&mut s, "A1", "pad");
    put(&mut s, "A2", "Tên");
    put(&mut s, "A3", "An");
    make_table(&mut s, "A2:A3");
    row_delete(&mut s, 1, 1);
    assert_eq!(
        table_range(&s),
        "A1:A2",
        "the table shifts up by the deleted row"
    );
}

#[test]
fn inserting_a_row_through_a_cf_rules_middle_grows_it() {
    let mut s = session();
    put(&mut s, "A1", "10");
    put(&mut s, "A2", "20");
    put(&mut s, "A3", "30");
    make_cf_rule(&mut s, "A1:A3");
    row_insert(&mut s, 2, 1);
    assert_eq!(
        cf_rule_range(&s),
        "A1:A4",
        "the conditional formatting rule must grow by the inserted row",
    );
}

#[test]
fn deleting_a_row_through_a_cf_rules_middle_shrinks_it() {
    let mut s = session();
    put(&mut s, "A1", "10");
    put(&mut s, "A2", "20");
    put(&mut s, "A3", "30");
    put(&mut s, "A4", "40");
    make_cf_rule(&mut s, "A1:A4");
    row_delete(&mut s, 2, 1);
    assert_eq!(
        cf_rule_range(&s),
        "A1:A3",
        "the conditional formatting rule must shrink by the deleted row",
    );
}

// ---------------------------------------------------------------------------
// The column-side counterpart: a table's range and a CF rule's ranges must track a column
// insert/delete exactly as they already track a row insert/delete.
// ---------------------------------------------------------------------------

#[test]
fn inserting_a_column_through_a_tables_middle_grows_it() {
    let mut s = session();
    put(&mut s, "A1", "Tên");
    put(&mut s, "B1", "Tuổi");
    put(&mut s, "C1", "Email");
    make_table(&mut s, "A1:C1");
    col_insert(&mut s, "B", 1);
    assert_eq!(
        table_range(&s),
        "A1:D1",
        "the table must grow by the inserted column"
    );
}

#[test]
fn inserting_a_column_entirely_left_of_a_table_shifts_it_without_growing() {
    let mut s = session();
    put(&mut s, "A1", "Tên");
    put(&mut s, "B1", "Tuổi");
    make_table(&mut s, "A1:B1");
    col_insert(&mut s, "A", 1);
    assert_eq!(
        table_range(&s),
        "B1:C1",
        "a column inserted left of the table shifts it right, not growing it",
    );
}

#[test]
fn inserting_a_column_right_of_a_table_leaves_it_unchanged() {
    let mut s = session();
    put(&mut s, "A1", "Tên");
    put(&mut s, "B1", "Tuổi");
    make_table(&mut s, "A1:B1");
    col_insert(&mut s, "E", 1);
    assert_eq!(
        table_range(&s),
        "A1:B1",
        "a column inserted well to the right must not touch it"
    );
}

#[test]
fn deleting_a_column_through_a_tables_middle_shrinks_it() {
    let mut s = session();
    put(&mut s, "A1", "Tên");
    put(&mut s, "B1", "Tuổi");
    put(&mut s, "C1", "Email");
    put(&mut s, "D1", "SĐT");
    make_table(&mut s, "A1:D1");
    col_delete(&mut s, "C", 1);
    assert_eq!(
        table_range(&s),
        "A1:C1",
        "the table must shrink by the deleted column"
    );
}

#[test]
fn deleting_a_column_entirely_left_of_a_table_shifts_it_left() {
    let mut s = session();
    put(&mut s, "A1", "pad");
    put(&mut s, "B1", "Tên");
    put(&mut s, "C1", "Tuổi");
    make_table(&mut s, "B1:C1");
    col_delete(&mut s, "A", 1);
    assert_eq!(
        table_range(&s),
        "A1:B1",
        "the table shifts left by the deleted column"
    );
}

#[test]
fn inserting_a_column_through_a_cf_rules_middle_grows_it() {
    let mut s = session();
    put(&mut s, "A1", "10");
    put(&mut s, "B1", "20");
    put(&mut s, "C1", "30");
    make_cf_rule(&mut s, "A1:C1");
    col_insert(&mut s, "B", 1);
    assert_eq!(
        cf_rule_range(&s),
        "A1:D1",
        "the conditional formatting rule must grow by the inserted column",
    );
}

#[test]
fn deleting_a_column_through_a_cf_rules_middle_shrinks_it() {
    let mut s = session();
    put(&mut s, "A1", "10");
    put(&mut s, "B1", "20");
    put(&mut s, "C1", "30");
    put(&mut s, "D1", "40");
    make_cf_rule(&mut s, "A1:D1");
    col_delete(&mut s, "B", 1);
    assert_eq!(
        cf_rule_range(&s),
        "A1:C1",
        "the conditional formatting rule must shrink by the deleted column",
    );
}
