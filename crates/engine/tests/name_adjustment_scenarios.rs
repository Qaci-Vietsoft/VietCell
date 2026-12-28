#![cfg(test)]
//! Scenario tests for `calc/reference-adjustment`, requirement "Names, structured references and
//! whole-range references adjust by rule", as modified by the OpenSpec change
//! `fix-defined-names-on-row-column-edit` (RT-CALC-04).
//!
//! Written by an independent testing agent from the proposal and delta spec only, before the
//! implementation. The implementation agent must not alter or disable these tests.
//!
//! Definitions are compared after a tolerant normalisation (leading `=`, sheet-name quotes,
//! surrounding whitespace and letter case are ignored) but the referenced sheet, cells and `$`
//! anchors are compared strictly.

use vietcell_core::value::Value;
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::{Workbook, cells::CellContent, sheet::SheetId};

const SHEET1: &str = "Trang 1";
const SHEET2: &str = "Trang 2";

// ---------------------------------------------------------------------------------------------
// Session helpers
// ---------------------------------------------------------------------------------------------

fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().expect("registry")).expect("session");
    s.execute("file.new", ParamValues::new());
    s
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} failed: {o:?}");
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .expect("a document")
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .expect("a workbook")
}

fn put(s: &mut Session, address: &str, text: &str) {
    run_ok(
        s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(address.parse().expect("address")))
            .with("text", ParamValue::Text(text.into())),
    );
}

fn activate(s: &mut Session, sheet: &str) {
    run_ok(
        s,
        "sheet.activate",
        ParamValues::new().with("sheet", ParamValue::Text(sheet.into())),
    );
}

fn add_sheet(s: &mut Session, name: &str) {
    run_ok(
        s,
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text(name.into())),
    );
}

fn row_cmd(s: &mut Session, id: &str, at: &str, count: u32) {
    run_ok(
        s,
        id,
        ParamValues::new()
            .with("at", ParamValue::Text(at.into()))
            .with("count", ParamValue::Text(count.to_string())),
    );
}

fn undo(s: &mut Session) {
    run_ok(s, "history.undo", ParamValues::new());
}

fn read(s: &Session, sheet: &str, address: &str) -> Value {
    book(s)
        .sheet_named(sheet)
        .unwrap_or_else(|| panic!("sheet {sheet} exists"))
        .cells
        .get(address.parse().expect("address"))
        .cached_value()
        .clone()
}

fn formula_source(s: &Session, sheet: &str, address: &str) -> Option<String> {
    match &book(s)
        .sheet_named(sheet)
        .unwrap_or_else(|| panic!("sheet {sheet} exists"))
        .cells
        .get(address.parse().expect("address"))
        .content
    {
        CellContent::Formula { source, .. } => Some(source.clone()),
        _ => None,
    }
}

fn sheet_id(s: &Session, sheet: &str) -> SheetId {
    book(s)
        .sheet_named(sheet)
        .unwrap_or_else(|| panic!("sheet {sheet} exists"))
        .id()
}

// ---------------------------------------------------------------------------------------------
// Name helpers
// ---------------------------------------------------------------------------------------------

/// Defines `name` with an explicit definition; `scope` is a sheet name or `""` for the workbook.
fn define(s: &mut Session, name: &str, definition: &str, scope: &str) {
    run_ok(
        s,
        "formula.defineName",
        ParamValues::new()
            .with("name", ParamValue::Text(name.into()))
            .with("definition", ParamValue::Text(definition.into()))
            .with("scope", ParamValue::Text(scope.into())),
    );
    let stored = definition_of(s, name, scope);
    assert_eq!(
        norm(&stored),
        norm(definition),
        "precondition: {name} must be stored as {definition}, got {stored}"
    );
}

/// Formatting-tolerant form of a definition: no leading `=`, no quotes, no whitespace at the
/// ends, upper case. Sheet, cells and `$` anchors stay significant.
fn norm(definition: &str) -> String {
    let t = definition.trim();
    let t = t.strip_prefix('=').unwrap_or(t).trim();
    t.replace('\'', "").to_uppercase()
}

fn scope_id(s: &Session, scope: &str) -> Option<SheetId> {
    if scope.is_empty() {
        None
    } else {
        Some(sheet_id(s, scope))
    }
}

/// The stored definition of the name `name` in `scope` (sheet name, or `""` for the workbook).
fn definition_of(s: &Session, name: &str, scope: &str) -> String {
    let wanted = scope_id(s, scope);
    book(s)
        .names
        .iter()
        .find(|n| n.name.eq_ignore_ascii_case(name) && n.scope == wanted)
        .unwrap_or_else(|| panic!("name {name} (scope {scope:?}) must still exist"))
        .formula
        .clone()
}

fn assert_name(s: &Session, name: &str, scope: &str, expected: &str, context: &str) {
    let actual = definition_of(s, name, scope);
    assert_eq!(
        norm(&actual),
        norm(expected),
        "{context}: name {name} (scope {scope:?}) should refer to {expected}, but its definition is {actual}"
    );
}

/// Every name as (lower-case name, scope, normalised definition), in a stable order, so the
/// comparison ignores storage order and printing differences but not a lost or changed name.
fn all_names(s: &Session) -> Vec<(String, Option<SheetId>, String)> {
    let mut names: Vec<_> = book(s)
        .names
        .iter()
        .map(|n| (n.name.to_lowercase(), n.scope, norm(&n.formula)))
        .collect();
    names.sort_by(|a, b| (&a.0, &a.2).cmp(&(&b.0, &b.2)));
    names
}

/// Text of `formulas.listNames`.
fn name_list(s: &mut Session) -> String {
    let o = s.execute("formulas.listNames", ParamValues::new());
    match o.outcome {
        cmd::Outcome::DoneWithText { text, .. } => text,
        other => panic!("formulas.listNames must answer with text, got {other:?}"),
    }
}

/// The line of the name list whose name token is exactly `name`.
fn list_line<'a>(list: &'a str, name: &str) -> &'a str {
    list.lines()
        .find(|line| {
            line.split([' ', '[', ':'])
                .next()
                .is_some_and(|token| token.eq_ignore_ascii_case(name))
        })
        .unwrap_or_else(|| panic!("name list must contain {name}; list was:\n{list}"))
}

/// A line of the name list reports a broken name when it shows a reference error or says so.
fn reports_broken(line: &str) -> bool {
    let lower = line.to_lowercase();
    lower.contains("#ref!") || lower.contains("hỏng") || lower.contains("broken")
}

// ---------------------------------------------------------------------------------------------
// Scenario: Names follow row and column commands
// ---------------------------------------------------------------------------------------------

/// Exact sequence of the delta scenario: Qual over 'Trang 1'!$A$1:$A$3, CotB = 'Trang 1'!$B$1,
/// C1 = SUM(Qual), insert a row at 2, type 5 in A2, delete column B.
#[test]
fn scenario_names_follow_row_and_column_commands() {
    let mut s = session();
    put(&mut s, "A1", "10");
    put(&mut s, "A2", "20");
    put(&mut s, "A3", "30");
    put(&mut s, "B1", "Cột B");
    put(&mut s, "C2", "Cột C");
    define(&mut s, "Qual", "='Trang 1'!$A$1:$A$3", "");
    define(&mut s, "CotB", "='Trang 1'!$B$1", "");
    put(&mut s, "C1", "=SUM(Qual)");
    assert_eq!(read(&s, SHEET1, "C1"), Value::Number(60.0), "precondition");

    row_cmd(&mut s, "row.insert", "2", 1);
    put(&mut s, "A2", "5");
    row_cmd(&mut s, "column.delete", "B", 1);

    // The first name grew with the inserted row and the formula sees the new value.
    assert_name(
        &s,
        "Qual",
        "",
        "'Trang 1'!$A$1:$A$4",
        "after row.insert 2 + column.delete B",
    );
    // C1 moved to B1 when column B was deleted.
    let moved = formula_source(&s, SHEET1, "B1");
    assert!(
        moved
            .as_deref()
            .is_some_and(|src| src.to_uppercase().contains("SUM(QUAL)")),
        "the SUM(Qual) formula must now be in B1, found {moved:?}"
    );
    assert_eq!(
        read(&s, SHEET1, "B1"),
        Value::Number(65.0),
        "SUM(Qual) must include the value typed in the inserted row (10+5+20+30)"
    );

    // The second name is broken, not removed and not silently retargeted.
    let cotb = definition_of(&s, "CotB", "");
    assert!(
        cotb.to_uppercase().contains("#REF!"),
        "CotB's definition must hold a reference error after column B is deleted, got {cotb}"
    );
    assert_ne!(
        norm(&cotb),
        norm("'Trang 1'!$B$1"),
        "CotB must not point at the old column C"
    );

    // The name list reports CotB as broken and Qual as healthy.
    let list = name_list(&mut s);
    assert!(
        reports_broken(list_line(&list, "CotB")),
        "the name list must report CotB as broken; list was:\n{list}"
    );
    assert!(
        !reports_broken(list_line(&list, "Qual")),
        "the name list must not report Qual as broken; list was:\n{list}"
    );

    // Undoing the column delete restores CotB in the same undo step.
    undo(&mut s);
    assert_name(
        &s,
        "CotB",
        "",
        "'Trang 1'!$B$1",
        "after undoing column.delete B",
    );
    assert_name(
        &s,
        "Qual",
        "",
        "'Trang 1'!$A$1:$A$4",
        "after undoing column.delete B",
    );
    assert_eq!(read(&s, SHEET1, "C1"), Value::Number(65.0));
}

/// row.delete strictly inside a named range shrinks the name.
#[test]
fn row_delete_inside_a_named_range_shrinks_the_name() {
    let mut s = session();
    for (i, v) in ["1", "2", "4", "8", "16"].iter().enumerate() {
        put(&mut s, &format!("A{}", i + 1), v);
    }
    define(&mut s, "Vung", "='Trang 1'!$A$1:$A$5", "");
    put(&mut s, "C1", "=SUM(Vung)");
    assert_eq!(read(&s, SHEET1, "C1"), Value::Number(31.0), "precondition");

    row_cmd(&mut s, "row.delete", "3", 1);

    assert_name(&s, "Vung", "", "'Trang 1'!$A$1:$A$4", "after row.delete 3");
    assert_eq!(read(&s, SHEET1, "C1"), Value::Number(27.0));
}

/// row.delete of every row a name covers leaves the name with a reference error.
#[test]
fn row_delete_of_every_named_row_leaves_a_broken_name() {
    let mut s = session();
    put(&mut s, "A3", "7");
    put(&mut s, "A4", "9");
    define(&mut s, "Mat", "='Trang 1'!$A$3", "");

    row_cmd(&mut s, "row.delete", "3", 1);

    let def = definition_of(&s, "Mat", "");
    assert!(
        def.to_uppercase().contains("#REF!"),
        "Mat must remain with a reference error after its row is deleted, got {def}"
    );
    let list = name_list(&mut s);
    assert!(
        reports_broken(list_line(&list, "Mat")),
        "the name list must report Mat as broken; list was:\n{list}"
    );
}

/// column.insert before a named range shifts the name; a name left of the insertion stays.
#[test]
fn column_insert_before_a_named_range_shifts_the_name() {
    let mut s = session();
    put(&mut s, "B2", "3");
    put(&mut s, "C3", "4");
    define(&mut s, "Khoi", "='Trang 1'!$B$2:$C$3", "");
    define(&mut s, "Trai", "='Trang 1'!$A$1:$A$3", "");
    put(&mut s, "E1", "=SUM(Khoi)");
    assert_eq!(read(&s, SHEET1, "E1"), Value::Number(7.0), "precondition");

    row_cmd(&mut s, "column.insert", "B", 1);

    assert_name(
        &s,
        "Khoi",
        "",
        "'Trang 1'!$C$2:$D$3",
        "after column.insert B",
    );
    assert_name(
        &s,
        "Trai",
        "",
        "'Trang 1'!$A$1:$A$3",
        "after column.insert B",
    );
    put(&mut s, "C2", "10");
    assert_eq!(
        read(&s, SHEET1, "F1"),
        Value::Number(14.0),
        "SUM(Khoi) moved to F1 and must follow the shifted cells"
    );
}

// ---------------------------------------------------------------------------------------------
// Scenario: Sheet-scoped names and other sheets
// ---------------------------------------------------------------------------------------------

#[test]
fn scenario_sheet_scoped_names_and_other_sheets() {
    let mut s = session();
    add_sheet(&mut s, SHEET2);
    activate(&mut s, SHEET1);
    put(&mut s, "A3", "dấu");

    // Names that refer to Trang 1 (workbook scope, Trang 1 scope, Trang 2 scope).
    define(&mut s, "SoTinh_T1", "='Trang 1'!$A$1:$A$5", "");
    define(&mut s, "Trang1_T1", "='Trang 1'!$B$4", SHEET1);
    define(&mut s, "Trang2_T1", "='Trang 1'!$C$4", SHEET2);
    // Names that refer only to Trang 2 (workbook scope, Trang 2 scope, Trang 1 scope).
    define(&mut s, "SoTinh_T2", "='Trang 2'!$A$1:$A$5", "");
    define(&mut s, "Trang2_T2", "='Trang 2'!$B$4", SHEET2);
    define(&mut s, "Trang1_T2", "='Trang 2'!$D$3:$D$6", SHEET1);
    let before = all_names(&s);

    row_cmd(&mut s, "row.insert", "3", 2);
    assert!(
        matches!(read(&s, SHEET1, "A5"), Value::Text(_)),
        "precondition: the insert must have happened on Trang 1 (marker A3 -> A5)"
    );

    let ctx = "after row.insert 3 x2 on Trang 1";
    assert_name(&s, "SoTinh_T1", "", "'Trang 1'!$A$1:$A$7", ctx);
    assert_name(&s, "Trang1_T1", SHEET1, "'Trang 1'!$B$6", ctx);
    assert_name(&s, "Trang2_T1", SHEET2, "'Trang 1'!$C$6", ctx);
    assert_name(&s, "SoTinh_T2", "", "'Trang 2'!$A$1:$A$5", ctx);
    assert_name(&s, "Trang2_T2", SHEET2, "'Trang 2'!$B$4", ctx);
    assert_name(&s, "Trang1_T2", SHEET1, "'Trang 2'!$D$3:$D$6", ctx);

    undo(&mut s);
    assert!(
        matches!(read(&s, SHEET1, "A3"), Value::Text(_)),
        "one undo must undo the row insert (marker back in A3)"
    );
    let after = all_names(&s);
    assert_eq!(after.len(), before.len(), "undo must keep every name");
    assert_eq!(
        after, before,
        "one undo must restore every name's definition"
    );
}
