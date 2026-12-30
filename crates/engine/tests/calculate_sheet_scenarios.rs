#![cfg(test)]
//! Independent QA scenario tests for `fix-calculate-sheet-dependency-order` (RT-CALC-05).
//!
//! Written from the proposal and the `calc/dependency-recalculation` delta only, before the
//! implementation. Requirement "Calculation mode is explicit and reportable", scenario
//! "Calculating one sheet evaluates its chains in order":
//!
//! WHEN calculation is manual, a cell feeds a chain of formulas on the same sheet (`A1`,
//! `B1 =A1*10`, `C1 =B1+1`), `A1` is changed from 1 to 3 and the user calculates the active
//! sheet only, THEN every formula on that sheet is evaluated after the formulas it reads, so `B1`
//! is 30 and `C1` is 31, formulas on other sheets keep the values they had, and the sheet's
//! formulas are no longer reported stale.
//!
//! The implementation must not alter or disable these tests.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::{Workbook, cells::CellContent, sheet::Sheet};

const FIRST: &str = "Trang 1";
const SECOND: &str = "Trang 2";

fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    let opened = s.execute("file.new", ParamValues::new());
    assert!(opened.outcome.is_complete(), "{opened:?}");
    s
}

fn cell(text: &str) -> CellAddr {
    text.parse().unwrap()
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} must succeed: {o:?}");
}

fn put(s: &mut Session, at: &str, text: &str) {
    run_ok(
        s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(at)))
            .with("text", ParamValue::Text(text.into())),
    );
}

fn manual(s: &mut Session) {
    run_ok(
        s,
        "formula.calculationMode",
        ParamValues::new().with("mode", ParamValue::Choice("manual".into())),
    );
    assert!(book(s).manual_calculation, "mode must read back as manual");
}

fn add_sheet(s: &mut Session, name: &str) {
    run_ok(
        s,
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text(name.into())),
    );
}

fn activate(s: &mut Session, name: &str) {
    run_ok(
        s,
        "sheet.activate",
        ParamValues::new().with("sheet", ParamValue::Text(name.into())),
    );
}

fn calculate_sheet(s: &mut Session) {
    run_ok(s, "formulas.calculateSheet", ParamValues::new());
}

fn recalculate_all(s: &mut Session) {
    run_ok(s, "formula.recalculate", ParamValues::new());
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}

fn sheet<'a>(s: &'a Session, name: &str) -> &'a Sheet {
    book(s)
        .sheet_named(name)
        .unwrap_or_else(|| panic!("sheet `{name}` must exist"))
}

fn value_on(s: &Session, name: &str, at: &str) -> Value {
    sheet(s, name).cells.get(cell(at)).cached_value().clone()
}

fn num(n: f64) -> Value {
    Value::Number(n)
}

fn is_formula(s: &Session, name: &str, at: &str) -> bool {
    matches!(
        sheet(s, name).cells.get(cell(at)).content,
        CellContent::Formula { .. }
    )
}

fn is_stale(s: &Session, name: &str, at: &str) -> bool {
    match &sheet(s, name).cells.get(cell(at)).content {
        CellContent::Formula { dirty, .. } => *dirty,
        other => panic!("{name}!{at} must hold a formula, found {other:?}"),
    }
}

fn assert_values(s: &Session, name: &str, expected: &[(&str, f64)], when: &str) {
    for (at, n) in expected {
        assert_eq!(
            value_on(s, name, at),
            num(*n),
            "{when}: {name}!{at} should be {n}"
        );
    }
}

fn assert_not_stale(s: &Session, name: &str, cells: &[&str], when: &str) {
    for at in cells {
        assert!(is_formula(s, name, at), "{name}!{at} must hold a formula");
        assert!(
            !is_stale(s, name, at),
            "{when}: {name}!{at} must no longer be reported stale"
        );
    }
}

/// The delta's scenario verbatim: A1=1, B1=A1*10, C1=B1+1; manual; A1 := 3; calculate the
/// active sheet. Expected B1=30 and C1=31 (RT-CALC-05 observed 3; 30; 11).
#[test]
fn scenario_calculate_sheet_evaluates_two_link_chain_in_order() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "B1", "=A1*10");
    put(&mut s, "C1", "=B1+1");
    assert_values(
        &s,
        FIRST,
        &[("A1", 1.0), ("B1", 10.0), ("C1", 11.0)],
        "setup",
    );

    manual(&mut s);
    put(&mut s, "A1", "3");
    assert_values(
        &s,
        FIRST,
        &[("A1", 3.0), ("B1", 10.0), ("C1", 11.0)],
        "manual edit must not recalculate",
    );
    assert!(is_stale(&s, FIRST, "B1"), "B1 must be reported stale");

    calculate_sheet(&mut s);
    assert_values(
        &s,
        FIRST,
        &[("A1", 3.0), ("B1", 30.0), ("C1", 31.0)],
        "after calculating the sheet",
    );
    assert_not_stale(&s, FIRST, &["B1", "C1"], "after calculating the sheet");
    assert!(
        book(&s).manual_calculation,
        "calculating must keep manual mode"
    );
}

/// A six-formula chain laid out against address order and typed last-link first, so neither
/// row-major storage order nor entry order matches dependency order.
///
/// Input F1; E1=F1*2; D1=E1+1; C1=D1*3; B1=C1+5; A1=B1*2; A2=A1+1.
#[test]
fn scenario_calculate_sheet_long_chain_entered_out_of_dependency_order() {
    let mut s = session();
    // Last link first.
    put(&mut s, "A2", "=A1+1");
    put(&mut s, "A1", "=B1*2");
    put(&mut s, "B1", "=C1+5");
    put(&mut s, "C1", "=D1*3");
    put(&mut s, "D1", "=E1+1");
    put(&mut s, "E1", "=F1*2");
    put(&mut s, "F1", "1");
    // F1=1 -> E1=2 -> D1=3 -> C1=9 -> B1=14 -> A1=28 -> A2=29
    let before = [
        ("E1", 2.0),
        ("D1", 3.0),
        ("C1", 9.0),
        ("B1", 14.0),
        ("A1", 28.0),
        ("A2", 29.0),
    ];
    assert_values(&s, FIRST, &before, "automatic setup");

    manual(&mut s);
    put(&mut s, "F1", "4");
    assert_values(&s, FIRST, &before, "manual edit must not recalculate");
    assert!(is_stale(&s, FIRST, "E1"), "E1 must be reported stale");

    calculate_sheet(&mut s);
    // F1=4 -> E1=8 -> D1=9 -> C1=27 -> B1=32 -> A1=64 -> A2=65
    assert_values(
        &s,
        FIRST,
        &[
            ("F1", 4.0),
            ("E1", 8.0),
            ("D1", 9.0),
            ("C1", 27.0),
            ("B1", 32.0),
            ("A1", 64.0),
            ("A2", 65.0),
        ],
        "after calculating the sheet",
    );
    assert_not_stale(
        &s,
        FIRST,
        &["E1", "D1", "C1", "B1", "A1", "A2"],
        "after calculating the sheet",
    );
}

/// A zig-zag chain across rows and columns: input C4; A1=C4*10; B2=A1+1; A3=B2*2; D1=A3-1.
/// Neither row-major nor column-major order equals dependency order.
#[test]
fn scenario_calculate_sheet_zigzag_chain_across_rows_and_columns() {
    let mut s = session();
    put(&mut s, "D1", "=A3-1");
    put(&mut s, "A3", "=B2*2");
    put(&mut s, "B2", "=A1+1");
    put(&mut s, "A1", "=C4*10");
    put(&mut s, "C4", "1");
    // C4=1 -> A1=10 -> B2=11 -> A3=22 -> D1=21
    let before = [("A1", 10.0), ("B2", 11.0), ("A3", 22.0), ("D1", 21.0)];
    assert_values(&s, FIRST, &before, "automatic setup");

    manual(&mut s);
    put(&mut s, "C4", "2");
    assert_values(&s, FIRST, &before, "manual edit must not recalculate");

    calculate_sheet(&mut s);
    // C4=2 -> A1=20 -> B2=21 -> A3=42 -> D1=41
    assert_values(
        &s,
        FIRST,
        &[("A1", 20.0), ("B2", 21.0), ("A3", 42.0), ("D1", 41.0)],
        "after calculating the sheet",
    );
    assert_not_stale(
        &s,
        FIRST,
        &["A1", "B2", "A3", "D1"],
        "after calculating the sheet",
    );
}

/// A range aggregate over formulas that depend on inputs: Bi=Ai*2, C1=SUM(B1:B5), D1=C1+1.
#[test]
fn scenario_calculate_sheet_range_aggregate_over_dependent_formulas() {
    let mut s = session();
    put(&mut s, "D1", "=C1+1");
    put(&mut s, "C1", "=SUM(B1:B5)");
    for row in 1..=5 {
        put(&mut s, &format!("B{row}"), &format!("=A{row}*2"));
        put(&mut s, &format!("A{row}"), &row.to_string());
    }
    // A = 1..5 -> B = 2,4,6,8,10 -> C1 = 30 -> D1 = 31
    assert_values(&s, FIRST, &[("C1", 30.0), ("D1", 31.0)], "automatic setup");

    manual(&mut s);
    for row in 1..=5 {
        put(&mut s, &format!("A{row}"), &(row * 10).to_string());
    }
    assert_values(
        &s,
        FIRST,
        &[("B1", 2.0), ("B5", 10.0), ("C1", 30.0), ("D1", 31.0)],
        "manual edit must not recalculate",
    );

    calculate_sheet(&mut s);
    // A = 10..50 -> B = 20,40,60,80,100 -> C1 = 300 -> D1 = 301
    assert_values(
        &s,
        FIRST,
        &[
            ("B1", 20.0),
            ("B2", 40.0),
            ("B3", 60.0),
            ("B4", 80.0),
            ("B5", 100.0),
            ("C1", 300.0),
            ("D1", 301.0),
        ],
        "after calculating the sheet",
    );
    assert_not_stale(
        &s,
        FIRST,
        &["B1", "B2", "B3", "B4", "B5", "C1", "D1"],
        "after calculating the sheet",
    );
}

/// Builds the two-sheet workbook used by the cross-sheet scenarios.
///
/// Trang 1: A1=1, B1=A1*10, C1='Trang 2'!A1+100, D1=C1+B1
/// Trang 2: A1='Trang 1'!A1*2, B1='Trang 1'!B1+1, C1=A1+B1
///
/// Automatic values: T1 B1=10, T2 A1=2, T2 B1=11, T2 C1=13, T1 C1=102, T1 D1=112.
/// Then manual mode and Trang 1!A1 := 3.
fn two_sheet_book() -> Session {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "B1", "=A1*10");
    add_sheet(&mut s, SECOND);
    put(&mut s, "A1", "='Trang 1'!A1*2");
    put(&mut s, "B1", "='Trang 1'!B1+1");
    put(&mut s, "C1", "=A1+B1");
    activate(&mut s, FIRST);
    put(&mut s, "C1", "='Trang 2'!A1+100");
    put(&mut s, "D1", "=C1+B1");
    assert_values(
        &s,
        FIRST,
        &[("A1", 1.0), ("B1", 10.0), ("C1", 102.0), ("D1", 112.0)],
        "automatic setup",
    );
    assert_values(
        &s,
        SECOND,
        &[("A1", 2.0), ("B1", 11.0), ("C1", 13.0)],
        "automatic setup",
    );

    manual(&mut s);
    put(&mut s, "A1", "3");
    assert_values(
        &s,
        FIRST,
        &[("A1", 3.0), ("B1", 10.0), ("C1", 102.0), ("D1", 112.0)],
        "manual edit must not recalculate",
    );
    assert_values(
        &s,
        SECOND,
        &[("A1", 2.0), ("B1", 11.0), ("C1", 13.0)],
        "manual edit must not recalculate",
    );
    s
}

/// Calculating the active sheet (Trang 1) updates its chain, leaves Trang 2's formulas at the
/// values they had, and reads Trang 2!A1 through its current stored (stale) value.
#[test]
fn scenario_calculate_sheet_leaves_other_sheets_and_reads_their_stored_values() {
    let mut s = two_sheet_book();
    calculate_sheet(&mut s);
    // B1 = 3*10 = 30; C1 = stored Trang 2!A1 (2) + 100 = 102; D1 = C1 + B1 = 132.
    assert_values(
        &s,
        FIRST,
        &[("A1", 3.0), ("B1", 30.0), ("C1", 102.0), ("D1", 132.0)],
        "after calculating Trang 1",
    );
    assert_values(
        &s,
        SECOND,
        &[("A1", 2.0), ("B1", 11.0), ("C1", 13.0)],
        "other sheet must keep its values after calculating Trang 1",
    );
    assert_not_stale(&s, FIRST, &["B1", "C1", "D1"], "after calculating Trang 1");
}

/// Derived from the base requirement ("in manual mode SHALL report that values are stale until a
/// recalculation is requested"): formulas on the sheet that was not calculated and that read a
/// changed cell are still reported stale after calculating another sheet.
#[test]
fn derived_other_sheet_formulas_remain_stale_after_calculating_active_sheet() {
    let mut s = two_sheet_book();
    assert!(
        is_stale(&s, SECOND, "A1"),
        "Trang 2!A1 must be stale after the manual edit"
    );
    calculate_sheet(&mut s);
    assert!(
        is_stale(&s, SECOND, "A1"),
        "Trang 2!A1 was not recalculated and must still be reported stale"
    );
}

/// Calculating Trang 2 as the active sheet updates only Trang 2, reading Trang 1's constant A1
/// (3) and Trang 1's formula B1 through its stored value (10); Trang 1's formulas keep theirs.
#[test]
fn scenario_calculate_second_sheet_only_uses_stored_values_of_first_sheet() {
    let mut s = two_sheet_book();
    activate(&mut s, SECOND);
    calculate_sheet(&mut s);
    // A1 = 3*2 = 6; B1 = stored Trang 1!B1 (10) + 1 = 11; C1 = A1 + B1 = 17.
    assert_values(
        &s,
        SECOND,
        &[("A1", 6.0), ("B1", 11.0), ("C1", 17.0)],
        "after calculating Trang 2",
    );
    assert_values(
        &s,
        FIRST,
        &[("A1", 3.0), ("B1", 10.0), ("C1", 102.0), ("D1", 112.0)],
        "Trang 1 must keep its values after calculating Trang 2",
    );
    assert_not_stale(&s, SECOND, &["A1", "B1", "C1"], "after calculating Trang 2");
}

/// Control: F9 (full recalculation) after a sheet calculation gives fully fresh results on every
/// sheet and keeps manual mode.
#[test]
fn control_full_recalculation_gives_fresh_results_everywhere() {
    let mut s = two_sheet_book();
    calculate_sheet(&mut s);
    recalculate_all(&mut s);
    // T1 B1=30; T2 A1=6; T2 B1=31; T2 C1=37; T1 C1=106; T1 D1=136.
    assert_values(
        &s,
        FIRST,
        &[("A1", 3.0), ("B1", 30.0), ("C1", 106.0), ("D1", 136.0)],
        "after F9",
    );
    assert_values(
        &s,
        SECOND,
        &[("A1", 6.0), ("B1", 31.0), ("C1", 37.0)],
        "after F9",
    );
    assert_not_stale(&s, FIRST, &["B1", "C1", "D1"], "after F9");
    assert_not_stale(&s, SECOND, &["A1", "B1", "C1"], "after F9");
    assert!(book(&s).manual_calculation, "F9 must keep manual mode");
}

/// Control: F9 alone on the delta's single-sheet chain gives 3; 30; 31.
#[test]
fn control_full_recalculation_on_single_sheet_chain() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "B1", "=A1*10");
    put(&mut s, "C1", "=B1+1");
    manual(&mut s);
    put(&mut s, "A1", "3");
    recalculate_all(&mut s);
    assert_values(
        &s,
        FIRST,
        &[("A1", 3.0), ("B1", 30.0), ("C1", 31.0)],
        "after F9",
    );
    assert_not_stale(&s, FIRST, &["B1", "C1"], "after F9");
}
