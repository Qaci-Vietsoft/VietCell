#![cfg(test)]
//! Scenario tests for `engine/editing-operations`, requirement "Structural insert and delete
//! shift and adjust", as modified by the change `fix-validation-ranges-on-row-column-edit`
//! (defect RT-EDIT-20).
//!
//! Written by the independent testing agent from the proposal and delta spec only, before the
//! fix was implemented. The three scenarios the requirement already had are kept as controls;
//! the two new scenarios ("Insert and delete move validation ranges", "A list rule's source
//! range follows the edit") are covered through both the rule's stored ranges and the
//! behaviour a user sees when typing into the moved cells.
//!
//! The implementation must not alter, ignore or disable these tests.

use vietcell_core::{
    addr::CellAddr,
    value::{CellError, Value},
};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues, controls},
};
use vietcell_model::{
    Workbook,
    validation::{Validation, ValidationKind},
};

// ---------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------

fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().expect("registry")).expect("session");
    let open = s.execute("file.new", ParamValues::new());
    assert!(open.outcome.is_complete(), "file.new failed: {open:?}");
    s
}

fn cell(text: &str) -> CellAddr {
    text.parse().expect("a cell address")
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} failed: {o:?}");
}

/// Types `text` into `address`; returns whether the write was accepted.
fn try_put(s: &mut Session, address: &str, text: &str) -> bool {
    s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    )
    .outcome
    .is_complete()
}

/// Types `text` into `address` where no rule is expected to refuse it (test setup).
fn put(s: &mut Session, address: &str, text: &str) {
    assert!(
        try_put(s, address, text),
        "setup write {address} = {text} was refused"
    );
}

fn assert_accepts(s: &mut Session, address: &str, text: &str, why: &str) {
    assert!(
        try_put(s, address, text),
        "{address} must accept `{text}`: {why}"
    );
}

fn assert_refuses(s: &mut Session, address: &str, text: &str, why: &str) {
    let before = read(s, address);
    assert!(
        !try_put(s, address, text),
        "{address} must refuse `{text}`: {why}"
    );
    assert_eq!(
        read(s, address),
        before,
        "a refused write must leave {address} unchanged"
    );
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .expect("an open document")
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .expect("the document is a Workbook")
}

fn read(s: &Session, address: &str) -> Value {
    book(s).sheets()[0]
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

fn validations(s: &Session) -> &[Validation] {
    &book(s).sheets()[0].validations
}

/// Every validation rule's ranges, as A1 text (only multi-cell ranges are used in this file).
fn rule_ranges(s: &Session) -> Vec<Vec<String>> {
    validations(s)
        .iter()
        .map(|v| v.ranges.iter().map(|r| r.to_a1()).collect())
        .collect()
}

fn ranges_of(list: &[&str]) -> Vec<Vec<String>> {
    vec![list.iter().map(|r| (*r).to_string()).collect()]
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

fn undo_once(s: &mut Session) {
    run_ok(s, "history.undo", ParamValues::new());
}

/// A `stop` list rule with fixed items on `range`.
fn list_rule(s: &mut Session, range: &str, items: &str) {
    run_ok(
        s,
        "data.validation",
        ParamValues::new()
            .with("range", ParamValue::Text(range.into()))
            .with("kind", ParamValue::Choice("list".into()))
            .with("items", ParamValue::Text(items.into()))
            .with("mode", ParamValue::Choice("stop".into())),
    );
}

/// A `stop` whole-number rule between 1 and 10 on `range`.
fn integer_rule(s: &mut Session, range: &str) {
    run_ok(
        s,
        "data.validation",
        ParamValues::new()
            .with("range", ParamValue::Text(range.into()))
            .with("kind", ParamValue::Choice("integer".into()))
            .with("min", ParamValue::Text("1".into()))
            .with("max", ParamValue::Text("10".into()))
            .with("mode", ParamValue::Choice("stop".into())),
    );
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

fn cf_ranges(s: &Session) -> Vec<String> {
    book(s).sheets()[0]
        .cf_rules
        .iter()
        .next()
        .expect("a conditional formatting rule")
        .1
        .ranges
        .iter()
        .map(|r| r.to_a1())
        .collect()
}

/// Asserts the sheet holds exactly one rule, on exactly `expected`.
fn assert_single_rule_on(s: &Session, expected: &[&str], when: &str) {
    assert_eq!(
        rule_ranges(s),
        ranges_of(expected),
        "{when}: the validation rule must apply to {expected:?}",
    );
}

// ---------------------------------------------------------------------------
// Controls: scenarios the requirement already had
// ---------------------------------------------------------------------------

/// Scenario: Deleting a referenced row breaks only that reference.
/// WHEN a row containing a cell referenced by a formula is deleted
/// THEN that formula reports a reference error and formulas referring to other rows are
/// adjusted and still correct.
#[test]
fn control_deleting_a_referenced_row_breaks_only_that_reference() {
    let mut s = session();
    put(&mut s, "A1", "5");
    put(&mut s, "A2", "7");
    put(&mut s, "A3", "9");
    put(&mut s, "D1", "=A2*2");
    put(&mut s, "E1", "=A3+A1");
    assert_eq!(read(&s, "D1"), Value::Number(14.0), "precondition");
    assert_eq!(read(&s, "E1"), Value::Number(14.0), "precondition");

    row_delete(&mut s, 2, 1);

    assert_eq!(
        read(&s, "D1"),
        Value::Error(CellError::BrokenReference),
        "the formula that referred to the deleted row reports a reference error",
    );
    assert_eq!(
        read(&s, "E1"),
        Value::Number(14.0),
        "the formula referring to rows 1 and 3 (now 1 and 2) is adjusted and still correct",
    );
}

/// Scenario: Insert shifts conditional ranges.
/// WHEN a row is inserted inside a range carrying a conditional rule
/// THEN the rule's range grows to include the new row.
#[test]
fn control_insert_shifts_conditional_ranges() {
    let mut s = session();
    put(&mut s, "A1", "10");
    put(&mut s, "A2", "20");
    put(&mut s, "A3", "30");
    make_cf_rule(&mut s, "A1:A3");
    assert_eq!(cf_ranges(&s), vec!["A1:A3".to_string()], "precondition");

    row_insert(&mut s, 2, 1);

    assert_eq!(
        cf_ranges(&s),
        vec!["A1:A4".to_string()],
        "the conditional rule's range grows to include the inserted row",
    );
}

/// Scenario: Insert is one undo step.
/// WHEN a column insert that adjusts hundreds of formulas is undone
/// THEN every formula and range returns to its previous state in one step.
#[test]
fn control_column_insert_adjusting_hundreds_of_formulas_is_one_undo_step() {
    const FORMULAS: u32 = 200;
    let mut s = session();
    put(&mut s, "B1", "7");
    for row in 1..=FORMULAS {
        put(&mut s, &format!("C{row}"), &format!("=$B$1+{row}"));
    }
    make_cf_rule(&mut s, &format!("C1:C{FORMULAS}"));
    assert_eq!(read(&s, "C1"), Value::Number(8.0), "precondition");

    let snapshot = s
        .active_document()
        .expect("an open document")
        .content_snapshot();

    col_insert(&mut s, "B", 1);
    assert_eq!(
        read(&s, "D1"),
        Value::Number(8.0),
        "the formulas moved right with their references adjusted",
    );
    assert_eq!(
        read(&s, &format!("D{FORMULAS}")),
        Value::Number(f64::from(7 + FORMULAS)),
        "the last formula moved right with its reference adjusted",
    );
    assert_eq!(cf_ranges(&s), vec![format!("D1:D{FORMULAS}")]);

    undo_once(&mut s);

    assert!(
        snapshot.same_content(s.active_document().expect("an open document").content()),
        "one undo restores the whole workbook as it was before the insert",
    );
    assert_eq!(read(&s, "C1"), Value::Number(8.0));
    assert_eq!(cf_ranges(&s), vec![format!("C1:C{FORMULAS}")]);
}

// ---------------------------------------------------------------------------
// New scenario: Insert and delete move validation ranges
// ---------------------------------------------------------------------------

/// Scenario: Insert and delete move validation ranges (the sequence exactly as specified).
/// WHEN a validation rule applies to A3:A5, a row is inserted above row 1, and later a row
/// inside the rule's range is deleted
/// THEN after the insert the rule applies to A4:A6 (A3 accepts any value and A4 is checked),
/// after the delete it applies to the two remaining rows.
#[test]
fn scenario_insert_then_delete_moves_the_validation_range() {
    let mut s = session();
    list_rule(&mut s, "A3:A5", "Có,Không");
    assert_single_rule_on(&s, &["A3:A5"], "precondition");
    assert_refuses(&mut s, "A3", "50", "precondition: A3 is inside the rule");

    // A row is inserted above row 1.
    row_insert(&mut s, 1, 1);

    assert_single_rule_on(&s, &["A4:A6"], "after inserting a row above row 1");
    assert_accepts(
        &mut s,
        "A3",
        "50",
        "A3 left the rule's range when the rows moved down",
    );
    assert_refuses(&mut s, "A4", "50", "A4 now holds the rule's first row");
    assert_refuses(&mut s, "A6", "50", "A6 now holds the rule's last row");
    assert_accepts(&mut s, "A7", "50", "A7 is below the moved range");
    assert_accepts(&mut s, "A4", "Có", "a listed item is still accepted");

    // A row inside the rule's range (row 5, between A4 and A6) is deleted.
    row_delete(&mut s, 5, 1);

    assert_single_rule_on(&s, &["A4:A5"], "after deleting a row inside the range");
    assert_eq!(
        read(&s, "A4"),
        Value::text("Có"),
        "the row above the deletion is untouched",
    );
    assert_refuses(&mut s, "A5", "50", "A5 is the rule's remaining second row");
    assert_accepts(&mut s, "A6", "50", "A6 is no longer covered by the rule");
}

/// Scenario: Insert and delete move validation ranges -- inserting rows inside the range
/// grows it, as a conditional range does.
#[test]
fn scenario_row_insert_inside_the_range_grows_the_validation_range() {
    let mut s = session();
    integer_rule(&mut s, "A3:A5");
    assert_single_rule_on(&s, &["A3:A5"], "precondition");

    row_insert(&mut s, 4, 2);

    assert_single_rule_on(&s, &["A3:A7"], "after inserting two rows at row 4");
    assert_refuses(
        &mut s,
        "A4",
        "50",
        "an inserted row inside the range is checked",
    );
    assert_refuses(
        &mut s,
        "A7",
        "50",
        "the old last row moved to A7 and is checked",
    );
    assert_accepts(&mut s, "A8", "50", "A8 is below the grown range");
    assert_accepts(&mut s, "A5", "5", "a valid value is still accepted");
}

/// Scenario: Insert and delete move validation ranges -- a row inserted below the range does
/// not touch it.
#[test]
fn scenario_row_insert_below_the_range_leaves_it_alone() {
    let mut s = session();
    integer_rule(&mut s, "A3:A5");

    row_insert(&mut s, 6, 3);

    assert_single_rule_on(&s, &["A3:A5"], "after inserting rows below the range");
    assert_refuses(&mut s, "A5", "50", "the range is unchanged");
    assert_accepts(&mut s, "A6", "50", "A6 is still outside the range");
}

/// Scenario: Insert and delete move validation ranges -- deleting rows that overlap the top of
/// the range keeps the remaining rows covered.
#[test]
fn scenario_row_delete_overlapping_the_top_keeps_the_remaining_rows() {
    let mut s = session();
    integer_rule(&mut s, "A3:A5");

    // Rows 2 and 3 are deleted: old rows 4 and 5 become rows 2 and 3.
    row_delete(&mut s, 2, 2);

    assert_single_rule_on(&s, &["A2:A3"], "after deleting rows 2-3");
    assert_refuses(
        &mut s,
        "A2",
        "50",
        "old A4 moved to A2 and is still checked",
    );
    assert_refuses(
        &mut s,
        "A3",
        "50",
        "old A5 moved to A3 and is still checked",
    );
    assert_accepts(&mut s, "A4", "50", "A4 is below the remaining range");
}

/// Scenario: Insert and delete move validation ranges -- a rule whose whole range is deleted
/// no longer exists; another rule outside the deleted rows survives unchanged.
#[test]
fn scenario_rule_whose_whole_range_is_deleted_no_longer_exists() {
    let mut s = session();
    list_rule(&mut s, "A3:A5", "Có,Không");
    integer_rule(&mut s, "C1:C2");
    assert_eq!(
        rule_ranges(&s),
        vec![vec!["A3:A5".to_string()], vec!["C1:C2".to_string()]],
        "precondition: two rules",
    );

    row_delete(&mut s, 3, 3);

    assert_eq!(
        rule_ranges(&s),
        vec![vec!["C1:C2".to_string()]],
        "the rule on the deleted rows A3:A5 no longer exists; the rule on C1:C2 is untouched",
    );
    assert!(
        matches!(validations(&s)[0].kind, ValidationKind::Integer { .. }),
        "the surviving rule is the whole-number rule",
    );
    assert_accepts(&mut s, "A3", "50", "no rule covers the rows that moved up");
    assert_accepts(&mut s, "A4", "50", "no rule covers the rows that moved up");
    assert_refuses(&mut s, "C1", "50", "the surviving rule still checks C1");
}

/// Scenario: Insert and delete move validation ranges -- deleting rows that strictly contain
/// the whole range also removes the rule.
#[test]
fn scenario_deleting_rows_around_the_whole_range_removes_the_rule() {
    let mut s = session();
    integer_rule(&mut s, "A3:A5");

    row_delete(&mut s, 2, 5);

    assert!(
        validations(&s).is_empty(),
        "a rule whose whole range was deleted no longer exists, found {:?}",
        rule_ranges(&s),
    );
    for address in ["A1", "A2", "A3", "A4", "A5", "A6"] {
        assert_accepts(&mut s, address, "50", "no rule remains on the sheet");
    }
}

/// Scenario: Insert and delete move validation ranges -- a column inserted left of the range
/// moves it right.
#[test]
fn scenario_column_insert_left_of_the_range_moves_it_right() {
    let mut s = session();
    integer_rule(&mut s, "C2:E2");
    assert_single_rule_on(&s, &["C2:E2"], "precondition");
    assert_refuses(&mut s, "C2", "50", "precondition: C2 is inside the rule");

    col_insert(&mut s, "A", 1);

    assert_single_rule_on(&s, &["D2:F2"], "after inserting a column at A");
    assert_accepts(&mut s, "C2", "50", "C2 left the rule's range");
    assert_refuses(&mut s, "D2", "50", "D2 now holds the rule's first column");
    assert_refuses(&mut s, "F2", "50", "F2 now holds the rule's last column");
    assert_accepts(&mut s, "G2", "50", "G2 is right of the moved range");
}

/// Scenario: Insert and delete move validation ranges -- a column inserted inside the range
/// grows it.
#[test]
fn scenario_column_insert_inside_the_range_grows_it() {
    let mut s = session();
    integer_rule(&mut s, "C2:E2");

    col_insert(&mut s, "D", 1);

    assert_single_rule_on(&s, &["C2:F2"], "after inserting a column at D");
    assert_refuses(
        &mut s,
        "D2",
        "50",
        "the inserted column inside the range is checked",
    );
    assert_refuses(
        &mut s,
        "F2",
        "50",
        "the old last column moved to F and is checked",
    );
    assert_accepts(&mut s, "G2", "50", "G2 is right of the grown range");
}

/// Scenario: Insert and delete move validation ranges -- a column deleted left of the range
/// moves it left.
#[test]
fn scenario_column_delete_left_of_the_range_moves_it_left() {
    let mut s = session();
    integer_rule(&mut s, "C2:E2");

    col_delete(&mut s, "A", 1);

    assert_single_rule_on(&s, &["B2:D2"], "after deleting column A");
    assert_refuses(&mut s, "B2", "50", "B2 now holds the rule's first column");
    assert_refuses(&mut s, "D2", "50", "D2 now holds the rule's last column");
    assert_accepts(&mut s, "E2", "50", "E2 left the rule's range");
}

/// Scenario: Insert and delete move validation ranges -- a column deleted inside the range
/// shrinks it to the remaining columns.
#[test]
fn scenario_column_delete_inside_the_range_shrinks_it() {
    let mut s = session();
    integer_rule(&mut s, "C2:E2");

    col_delete(&mut s, "D", 1);

    assert_single_rule_on(&s, &["C2:D2"], "after deleting column D");
    assert_refuses(&mut s, "C2", "50", "C2 is still covered");
    assert_refuses(
        &mut s,
        "D2",
        "50",
        "old E2 moved to D2 and is still covered",
    );
    assert_accepts(&mut s, "E2", "50", "E2 is no longer covered");
}

/// Scenario: Insert and delete move validation ranges -- deleting every column of the range
/// removes the rule.
#[test]
fn scenario_deleting_the_whole_column_range_removes_the_rule() {
    let mut s = session();
    integer_rule(&mut s, "C2:E2");

    col_delete(&mut s, "C", 3);

    assert!(
        validations(&s).is_empty(),
        "a rule whose whole range was deleted no longer exists, found {:?}",
        rule_ranges(&s),
    );
    assert_accepts(&mut s, "C2", "50", "no rule remains on the sheet");
}

/// Scenario: Insert and delete move validation ranges, with "Insert is one undo step": the
/// row insert that moved the rule is undone in one step and the rule applies to A3:A5 again.
#[test]
fn scenario_one_undo_restores_the_validation_range_after_a_row_insert() {
    let mut s = session();
    list_rule(&mut s, "A3:A5", "Có,Không");
    put(&mut s, "B3", "giữ");
    let snapshot = s
        .active_document()
        .expect("an open document")
        .content_snapshot();

    row_insert(&mut s, 1, 1);
    assert_single_rule_on(&s, &["A4:A6"], "after inserting a row above row 1");

    undo_once(&mut s);

    assert_single_rule_on(&s, &["A3:A5"], "after one undo");
    assert_eq!(
        read(&s, "B3"),
        Value::text("giữ"),
        "cell data is back in row 3"
    );
    assert!(
        snapshot.same_content(s.active_document().expect("an open document").content()),
        "one undo restores the workbook as it was before the insert",
    );
    assert_refuses(&mut s, "A3", "50", "A3 is checked again after the undo");
    assert_accepts(&mut s, "A6", "50", "A6 is outside the restored range");
}

/// Scenario: Insert and delete move validation ranges, with one undo: deleting the rule's whole
/// range and undoing once brings the rule back on its original range.
#[test]
fn scenario_one_undo_restores_a_rule_whose_whole_range_was_deleted() {
    let mut s = session();
    list_rule(&mut s, "A3:A5", "Có,Không");

    row_delete(&mut s, 3, 3);
    assert!(
        validations(&s).is_empty(),
        "the rule on the deleted rows no longer exists, found {:?}",
        rule_ranges(&s),
    );

    undo_once(&mut s);

    assert_single_rule_on(&s, &["A3:A5"], "after one undo of the delete");
    assert_refuses(&mut s, "A4", "50", "the restored rule checks A4 again");
}

/// Scenario: Insert and delete move validation ranges, with one undo: a column delete that
/// shrank the range is undone in one step.
#[test]
fn scenario_one_undo_restores_the_validation_range_after_a_column_delete() {
    let mut s = session();
    integer_rule(&mut s, "C2:E2");

    col_delete(&mut s, "D", 1);
    assert_single_rule_on(&s, &["C2:D2"], "after deleting column D");

    undo_once(&mut s);

    assert_single_rule_on(&s, &["C2:E2"], "after one undo");
    assert_refuses(&mut s, "E2", "50", "E2 is checked again after the undo");
}

// ---------------------------------------------------------------------------
// New scenario: A list rule's source range follows the edit
// ---------------------------------------------------------------------------

const SOURCE_ITEMS: [&str; 3] = ["Táo", "Cam", "Chuối"];

/// Builds a `stop` list rule on `range` whose items come from C1:C3, and checks the rule was
/// stored as a same-sheet source range (not as literal text). The items text `=C1:C3` is the
/// spelling `data.validation` reads as a cell range.
fn source_list_rule(s: &mut Session, range: &str) {
    for (row, item) in SOURCE_ITEMS.iter().enumerate() {
        put(s, &format!("C{}", row + 1), item);
    }
    list_rule(s, range, "=C1:C3");
    let rules = validations(s);
    assert_eq!(rules.len(), 1, "precondition: one rule");
    match &rules[0].kind {
        ValidationKind::Range { source } => {
            assert_eq!(source.to_a1(), "C1:C3", "precondition: source range");
        }
        other => {
            panic!("precondition: items `=C1:C3` must give a source-range rule, got {other:?}")
        }
    }
    assert_eq!(
        offered(s),
        SOURCE_ITEMS.map(String::from).to_vec(),
        "precondition: the rule offers the source items",
    );
}

/// The items the sheet's only rule currently offers.
fn offered(s: &Session) -> Vec<String> {
    let sheet = &book(s).sheets()[0];
    controls::list_items(sheet, &sheet.validations[0])
}

/// Scenario: A list rule's source range follows the edit.
/// WHEN a list rule takes its items from a range on the same sheet and a column is inserted
/// before that range
/// THEN the rule still offers and accepts the same items, read from the shifted range.
#[test]
fn scenario_list_source_range_follows_a_column_insert_before_it() {
    let mut s = session();
    source_list_rule(&mut s, "A1:A3");
    assert_refuses(&mut s, "A1", "Xoài", "precondition: unlisted item");

    // Column B is inserted: the source C1:C3 moves to D1:D3; the rule on A1:A3 stays put.
    col_insert(&mut s, "B", 1);

    assert_eq!(
        read(&s, "D1"),
        Value::text("Táo"),
        "the source items moved to column D",
    );
    assert_single_rule_on(&s, &["A1:A3"], "the rule's own range is left of the insert");
    match &validations(&s)[0].kind {
        ValidationKind::Range { source } => assert_eq!(
            source.to_a1(),
            "D1:D3",
            "the rule's source range follows the inserted column",
        ),
        other => panic!("the rule must still take its items from a range, got {other:?}"),
    }
    assert_eq!(
        offered(&s),
        SOURCE_ITEMS.map(String::from).to_vec(),
        "the rule still offers the same items, read from D1:D3",
    );
    assert_accepts(&mut s, "A1", "Cam", "a source item is still accepted");
    assert_accepts(&mut s, "A2", "Chuối", "a source item is still accepted");
    assert_refuses(&mut s, "A3", "Xoài", "an unlisted item is still refused");

    // Probe: write into the vacated old source cell. A rule still reading C1:C3 would now
    // offer and accept it; the rule reading D1:D3 must not.
    put(&mut s, "C1", "Xoài");
    assert_eq!(
        offered(&s),
        SOURCE_ITEMS.map(String::from).to_vec(),
        "the rule must not read its items from the vacated column C",
    );
    assert_refuses(
        &mut s,
        "A3",
        "Xoài",
        "a value typed into the vacated column C is not a source item",
    );
}

/// Scenario: A list rule's source range follows the edit -- a column inserted before both the
/// rule and its source moves both, and the rule keeps offering and accepting the same items.
#[test]
fn scenario_list_source_range_and_rule_range_both_follow_a_column_insert() {
    let mut s = session();
    source_list_rule(&mut s, "A1:A3");

    col_insert(&mut s, "A", 1);

    assert_single_rule_on(&s, &["B1:B3"], "the rule's own range moved right");
    match &validations(&s)[0].kind {
        ValidationKind::Range { source } => assert_eq!(
            source.to_a1(),
            "D1:D3",
            "the rule's source range moved right",
        ),
        other => panic!("the rule must still take its items from a range, got {other:?}"),
    }
    assert_eq!(
        offered(&s),
        SOURCE_ITEMS.map(String::from).to_vec(),
        "the rule still offers the same items",
    );
    assert_accepts(
        &mut s,
        "B1",
        "Táo",
        "a source item is accepted in the moved range",
    );
    assert_refuses(
        &mut s,
        "B2",
        "Xoài",
        "an unlisted item is refused in the moved range",
    );
    assert_accepts(&mut s, "A1", "Xoài", "A1 left the rule's range");
}
