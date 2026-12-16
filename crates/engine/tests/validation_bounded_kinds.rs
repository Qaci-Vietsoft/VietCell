#![cfg(test)]
//! `data.validation`'s bounded rule kinds (integer, decimal, date, time, length): the model
//! already carried `ValidationKind::Integer`/`Decimal`/`Date`/`Time`/`Length`, but the command
//! only ever built `List`/`Range`, so these kinds had no way to reach a workbook. `check_cell_write`
//! then only ever checked `List`/`Range` membership, so even a hand-built rule of these kinds
//! would never have blocked anything.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};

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

fn select(s: &mut Session, address: &str) {
    let o = s.execute(
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell(address))),
    );
    assert!(o.outcome.is_complete(), "selection.set must succeed: {o:?}");
}

fn set_validation(s: &mut Session, at: &str, kind: &str, min: &str, max: &str) {
    select(s, at);
    let o = s.execute(
        "data.validation",
        ParamValues::new()
            .with("kind", ParamValue::Choice(kind.into()))
            .with("min", ParamValue::Text(min.into()))
            .with("max", ParamValue::Text(max.into())),
    );
    assert!(
        o.outcome.is_complete(),
        "data.validation must succeed: {o:?}"
    );
}

fn set_cell(s: &mut Session, address: &str, text: &str) -> bool {
    let out = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
    out.outcome.is_complete()
}

fn value_at(s: &Session, address: &str) -> Value {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    let book: &vietcell_model::Workbook = match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be Workbook"),
    };
    book.sheets()[0]
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

#[test]
fn scenario_integer_rule_rejects_a_fraction_and_an_out_of_range_whole_number() {
    let mut s = session();
    set_validation(&mut s, "A1", "integer", "1", "10");

    assert!(!set_cell(&mut s, "A1", "5,5"));
    assert_eq!(value_at(&s, "A1"), Value::Blank);

    assert!(!set_cell(&mut s, "A1", "11"));
    assert_eq!(value_at(&s, "A1"), Value::Blank);

    assert!(set_cell(&mut s, "A1", "7"));
    assert_eq!(value_at(&s, "A1"), Value::number(7.0));
}

#[test]
fn scenario_decimal_rule_accepts_a_fraction_within_bounds() {
    let mut s = session();
    set_validation(&mut s, "A1", "decimal", "0", "1");

    assert!(set_cell(&mut s, "A1", "0,5"));
    assert_eq!(value_at(&s, "A1"), Value::number(0.5));

    assert!(!set_cell(&mut s, "A1", "1,5"));
    assert_eq!(
        value_at(&s, "A1"),
        Value::number(0.5),
        "a rejected write must keep the prior value"
    );
}

#[test]
fn scenario_date_rule_blocks_a_date_before_the_lower_bound() {
    let mut s = session();
    set_validation(&mut s, "A1", "date", "01/01/2026", "31/12/2026");

    assert!(!set_cell(&mut s, "A1", "15/03/2025"));
    assert_eq!(value_at(&s, "A1"), Value::Blank);

    assert!(set_cell(&mut s, "A1", "15/03/2026"));
}

#[test]
fn scenario_length_rule_rejects_text_outside_bounds() {
    let mut s = session();
    set_validation(&mut s, "A1", "length", "2", "5");

    assert!(!set_cell(&mut s, "A1", "a"));
    assert_eq!(value_at(&s, "A1"), Value::Blank);

    assert!(!set_cell(&mut s, "A1", "toolongbyfar"));
    assert_eq!(value_at(&s, "A1"), Value::Blank);

    assert!(set_cell(&mut s, "A1", "abc"));
}

#[test]
fn scenario_bound_text_that_is_not_a_number_is_rejected_when_the_rule_is_set() {
    let mut s = session();
    select(&mut s, "A1");
    let o = s.execute(
        "data.validation",
        ParamValues::new()
            .with("kind", ParamValue::Choice("integer".into()))
            .with("min", ParamValue::Text("not a number".into())),
    );
    assert!(
        !o.outcome.is_complete(),
        "a non-numeric bound must be refused: {o:?}"
    );
}
