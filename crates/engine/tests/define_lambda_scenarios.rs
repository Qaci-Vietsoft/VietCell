#![cfg(test)]
//! Independent QA scenario tests for `fix-define-lambda-params-vi-vn` (RT-CALC-03).
//!
//! Written from the proposal and the delta of `model/defined-names-and-tables` only, before the
//! fix. Scenario under test: "A named lambda is defined from parameters and a body".
//!
//! The implementation agent must not alter, weaken or disable these tests.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, sheet::Sheet};

fn session_in(locale: &str) -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    let o = s.execute("file.new", ParamValues::new());
    assert!(o.outcome.is_complete(), "file.new must succeed: {o:?}");
    let o = s.execute(
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text(locale.into())),
    );
    assert!(
        o.outcome.is_complete(),
        "data.setLocale {locale} must succeed: {o:?}"
    );
    s
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn formatted(outcome: &CommandOutcome) -> String {
    match Catalogue::vietnamese() {
        Ok(vi) => outcome.format(&vi).text,
        Err(e) => unreachable!("Vietnamese catalogue must load: {e}"),
    }
}

/// Runs `formulas.defineLambda` and asserts that it succeeds. `params: None` omits the
/// parameter list entirely.
fn define_lambda(s: &mut Session, name: &str, params: Option<&str>, body: &str) {
    let mut values = ParamValues::new()
        .with("name", ParamValue::Text(name.into()))
        .with("body", ParamValue::Text(body.into()));
    if let Some(params) = params {
        values = values.with("params", ParamValue::Text(params.into()));
    }
    let o = s.execute("formulas.defineLambda", values);
    assert!(
        o.outcome.is_complete(),
        "formulas.defineLambda name={name:?} params={params:?} body={body:?} must succeed; \
         observed: `{}` / {o:?}",
        formatted(&o),
    );
}

fn put(s: &mut Session, address: &str, text: &str) {
    let o = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(
        o.outcome.is_complete(),
        "cell.set {address} {text:?} must succeed: {o:?}"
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

/// Enters `formula` in `address` and asserts the calculated value.
fn assert_formula(s: &mut Session, address: &str, formula: &str, expected: f64) {
    put(s, address, formula);
    assert_eq!(
        value_at(s, address),
        Value::Number(expected),
        "`{formula}` in {address} must evaluate to {expected}"
    );
}

// ---------------------------------------------------------------------------------------------
// vi-VN: parameters separated by the locale's list separator, by commas or by spaces.
// `a+b*2` with (1;2) gives 5 while swapped parameters would give 4, so the value also proves the
// parameters keep their order.
// ---------------------------------------------------------------------------------------------

/// Scenario example: under vi-VN, name `Cong`, parameters `a;b`, body `a+b*2` makes `=Cong(1;2)`
/// give 5.
#[test]
fn vi_vn_params_separated_by_semicolon() {
    let mut s = session_in("vi-VN");
    define_lambda(&mut s, "Cong", Some("a;b"), "a+b*2");
    assert_formula(&mut s, "A1", "=Cong(1;2)", 5.0);
}

#[test]
fn vi_vn_params_separated_by_comma() {
    let mut s = session_in("vi-VN");
    define_lambda(&mut s, "Cong", Some("a,b"), "a+b*2");
    assert_formula(&mut s, "A1", "=Cong(1;2)", 5.0);
}

#[test]
fn vi_vn_params_separated_by_space() {
    let mut s = session_in("vi-VN");
    define_lambda(&mut s, "Cong", Some("a b"), "a+b*2");
    assert_formula(&mut s, "A1", "=Cong(1;2)", 5.0);
}

/// Separator followed by a space; the proposal drops empty parts.
#[test]
fn vi_vn_params_separated_by_semicolon_and_space() {
    let mut s = session_in("vi-VN");
    define_lambda(&mut s, "Cong", Some("a; b"), "a+b*2");
    assert_formula(&mut s, "A1", "=Cong(1;2)", 5.0);
}

/// Parameters keep the order given: `a-b-c*10` with (100;20;3) is 50; any other binding of the
/// arguments to `a`, `b`, `c` gives a different value.
#[test]
fn vi_vn_three_params_keep_their_order() {
    let mut s = session_in("vi-VN");
    define_lambda(&mut s, "Tru3", Some("a;b;c"), "a-b-c*10");
    assert_formula(&mut s, "A1", "=Tru3(100;20;3)", 50.0);
}

#[test]
fn vi_vn_single_param() {
    let mut s = session_in("vi-VN");
    define_lambda(&mut s, "Nhan", Some("x"), "x*2");
    assert_formula(&mut s, "A1", "=Nhan(21)", 42.0);
}

#[test]
fn vi_vn_no_param_omitted() {
    let mut s = session_in("vi-VN");
    define_lambda(&mut s, "Hai", None, "1+1");
    assert_formula(&mut s, "A1", "=Hai()", 2.0);
}

#[test]
fn vi_vn_no_param_empty_text() {
    let mut s = session_in("vi-VN");
    define_lambda(&mut s, "Hai", Some(""), "1+1");
    assert_formula(&mut s, "A1", "=Hai()", 2.0);
}

/// The body is written in the locale's formula form: a function with `;` argument separators.
/// Both branches are exercised.
#[test]
fn vi_vn_body_uses_function_with_locale_separators() {
    let mut s = session_in("vi-VN");
    define_lambda(&mut s, "Duong", Some("a"), "IF(a>0;a;0)");
    assert_formula(&mut s, "A1", "=Duong(4)", 4.0);
    assert_formula(&mut s, "A2", "=Duong(-3)", 0.0);
}

/// The body uses the vi-VN decimal comma: `1,5` is one number, not two arguments.
#[test]
fn vi_vn_body_uses_decimal_comma() {
    let mut s = session_in("vi-VN");
    define_lambda(&mut s, "NhanRuoi", Some("a"), "a*1,5");
    assert_formula(&mut s, "A1", "=NhanRuoi(2)", 3.0);
}

/// Decimal comma in the body together with two parameters.
#[test]
fn vi_vn_two_params_and_decimal_comma_in_body() {
    let mut s = session_in("vi-VN");
    define_lambda(&mut s, "TrungBinhCong", Some("a;b"), "(a+b)*0,5");
    assert_formula(&mut s, "A1", "=TrungBinhCong(3;4)", 3.5);
}

// ---------------------------------------------------------------------------------------------
// en-US controls (comma is the list separator and `.` the decimal point).
// ---------------------------------------------------------------------------------------------

#[test]
fn en_us_control_params_separated_by_comma() {
    let mut s = session_in("en-US");
    define_lambda(&mut s, "Cong", Some("a,b"), "a+b*2");
    assert_formula(&mut s, "A1", "=Cong(1,2)", 5.0);
}

#[test]
fn en_us_control_single_param() {
    let mut s = session_in("en-US");
    define_lambda(&mut s, "Nhan", Some("x"), "x*2");
    assert_formula(&mut s, "A1", "=Nhan(21)", 42.0);
}

#[test]
fn en_us_control_body_with_function_and_decimal_point() {
    let mut s = session_in("en-US");
    define_lambda(&mut s, "Duong", Some("a"), "IF(a>0,a*1.5,0)");
    assert_formula(&mut s, "A1", "=Duong(2)", 3.0);
    assert_formula(&mut s, "A2", "=Duong(-3)", 0.0);
}

/// Not a control: space-separated parameters under en-US are new behaviour from the delta.
#[test]
fn en_us_params_separated_by_space() {
    let mut s = session_in("en-US");
    define_lambda(&mut s, "Cong", Some("a b"), "a+b*2");
    assert_formula(&mut s, "A1", "=Cong(1,2)", 5.0);
}
