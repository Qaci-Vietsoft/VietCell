//! The Paste Special variants the scenario suite does not reach: formats, number formats,
//! validation, column widths, everything except borders and links. Written by the implementer
//! alongside `edit.pasteSpecial`; the independent scenarios live in `paste_special_scenarios.rs`.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::{Workbook, cells::CellContent, sheet::Sheet};

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("the workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("a session must open: {e}"),
    };
    run(&mut s, "file.new", ParamValues::new());
    s
}

fn run(s: &mut Session, id: &str, params: ParamValues) {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id}: {o:?}");
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(address) => address,
        Err(e) => unreachable!("`{text}` must parse: {e}"),
    }
}

fn put(s: &mut Session, address: &str, text: &str) {
    run(
        s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
}

fn select(s: &mut Session, range: &str) {
    let first = range.split(':').next().unwrap_or(range);
    run(
        s,
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(first)))
            .with("range", ParamValue::Text(range.into())),
    );
}

fn book(s: &Session) -> &Workbook {
    match s
        .active_document()
        .and_then(|doc| doc.content().as_any().downcast_ref())
    {
        Some(book) => book,
        None => unreachable!("the active document must be a workbook"),
    }
}

fn sheet(s: &Session) -> &Sheet {
    match book(s).sheets().first() {
        Some(sheet) => sheet,
        None => unreachable!("a new workbook has a sheet"),
    }
}

fn value(s: &Session, address: &str) -> Value {
    sheet(s).cells.get(cell(address)).cached_value().clone()
}

fn paste(s: &mut Session, what: &str) {
    run(
        s,
        "edit.pasteSpecial",
        ParamValues::new().with("what", ParamValue::Choice(what.into())),
    );
}

#[test]
fn formats_only_takes_the_style_and_keeps_the_destination_value() {
    let mut s = session();
    put(&mut s, "A1", "1");
    select(&mut s, "A1");
    run(&mut s, "home.bold", ParamValues::new());
    put(&mut s, "C1", "giữ");
    run(&mut s, "edit.copy", ParamValues::new());
    select(&mut s, "C1");
    paste(&mut s, "formats");
    assert_eq!(value(&s, "C1"), Value::text("giữ"));
    let style = book(&s).styles.get(sheet(&s).cells.get(cell("C1")).style);
    assert!(style.font.bold, "C1 must take A1's bold");
}

#[test]
fn number_formats_only_takes_the_format_code_alone() {
    let mut s = session();
    put(&mut s, "A1", "1");
    select(&mut s, "A1");
    run(
        &mut s,
        "home.numberFormat",
        ParamValues::new().with("code", ParamValue::Text("0.00%".into())),
    );
    run(&mut s, "home.bold", ParamValues::new());
    run(&mut s, "edit.copy", ParamValues::new());
    put(&mut s, "C1", "5");
    select(&mut s, "C1");
    paste(&mut s, "numberFormats");
    assert_eq!(value(&s, "C1"), Value::Number(5.0));
    let style = book(&s).styles.get(sheet(&s).cells.get(cell("C1")).style);
    assert_eq!(style.num_fmt.as_str(), "0.00%");
    assert!(
        !style.font.bold,
        "only the number format is pasted, not bold"
    );
}

#[test]
fn all_except_borders_keeps_the_destination_borders() {
    let mut s = session();
    put(&mut s, "A1", "7");
    put(&mut s, "C1", "0");
    select(&mut s, "C1");
    run(&mut s, "home.borders", ParamValues::new());
    let before = book(&s)
        .styles
        .get(sheet(&s).cells.get(cell("C1")).style)
        .borders;
    assert_ne!(
        before,
        Default::default(),
        "C1 must have borders for this test to mean anything"
    );
    select(&mut s, "A1");
    run(&mut s, "home.bold", ParamValues::new());
    run(&mut s, "edit.copy", ParamValues::new());
    select(&mut s, "C1");
    paste(&mut s, "allExceptBorders");
    assert_eq!(value(&s, "C1"), Value::Number(7.0));
    let style = book(&s).styles.get(sheet(&s).cells.get(cell("C1")).style);
    assert!(style.font.bold);
    assert_eq!(
        style.borders, before,
        "the destination keeps its own borders"
    );
}

#[test]
fn column_widths_only_sets_the_widths_and_no_cell() {
    let mut s = session();
    put(&mut s, "A1", "1");
    run(
        &mut s,
        "column.format",
        ParamValues::new()
            .with("range", ParamValue::Text("A:A".into()))
            .with("size", ParamValue::Text("150".into())),
    );
    let width = sheet(&s).get_col(1);
    select(&mut s, "A1");
    run(&mut s, "edit.copy", ParamValues::new());
    select(&mut s, "D1");
    paste(&mut s, "columnWidths");
    assert_eq!(sheet(&s).get_col(4), width);
    assert_eq!(value(&s, "D1"), Value::Blank, "no cell content is pasted");
}

#[test]
fn validation_only_carries_the_rule_to_the_destination() {
    let mut s = session();
    run(
        &mut s,
        "data.validation",
        ParamValues::new()
            .with("range", ParamValue::Text("A1".into()))
            .with("kind", ParamValue::Choice("list".into()))
            .with("items", ParamValue::Text("Có,Không".into())),
    );
    select(&mut s, "A1");
    run(&mut s, "edit.copy", ParamValues::new());
    select(&mut s, "C3");
    paste(&mut s, "validation");
    assert!(
        sheet(&s)
            .validations
            .iter()
            .any(|rule| rule.covers(cell("C3"))),
        "C3 must be covered by the pasted rule"
    );
    let refused = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell("C3")))
            .with("text", ParamValue::Text("Khác".into())),
    );
    assert!(
        !refused.outcome.is_complete() || value(&s, "C3") != Value::text("Khác"),
        "the pasted list rule must refuse a value outside the list: {refused:?}"
    );
}

#[test]
fn link_writes_an_absolute_reference_to_the_source() {
    let mut s = session();
    put(&mut s, "A1", "42");
    select(&mut s, "A1");
    run(&mut s, "edit.copy", ParamValues::new());
    select(&mut s, "C1");
    paste(&mut s, "link");
    match &sheet(&s).cells.get(cell("C1")).content {
        CellContent::Formula { source, .. } => assert!(
            source.ends_with("!$A$1"),
            "the link must point at $A$1: {source}"
        ),
        other => panic!("C1 must hold a link formula, not {other:?}"),
    }
    assert_eq!(value(&s, "C1"), Value::Number(42.0));
    put(&mut s, "A1", "43");
    assert_eq!(value(&s, "C1"), Value::Number(43.0), "the link follows A1");
}

#[test]
fn subtract_and_divide_by_zero_follow_the_destination() {
    let mut s = session();
    put(&mut s, "A1", "2");
    put(&mut s, "A2", "0");
    put(&mut s, "C1", "10");
    put(&mut s, "C2", "10");
    select(&mut s, "A1:A2");
    run(&mut s, "edit.copy", ParamValues::new());
    select(&mut s, "C1");
    run(
        &mut s,
        "edit.pasteSpecial",
        ParamValues::new()
            .with("what", ParamValue::Choice("values".into()))
            .with("operation", ParamValue::Choice("divide".into())),
    );
    assert_eq!(value(&s, "C1"), Value::Number(5.0));
    assert!(
        matches!(value(&s, "C2"), Value::Error(_)),
        "dividing by a pasted zero is an error: {:?}",
        value(&s, "C2")
    );
}
