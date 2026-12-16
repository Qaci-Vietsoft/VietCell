#![cfg(test)]
//! `data.validation`'s three error styles (`stop`, `warning`, `info`): `check_cell_write`
//! blocks on `stop`, but previously let `warning` and `info` through with no sign anything
//! was wrong -- functionally identical to having no rule at all. Both now surface a warning;
//! only `stop` refuses the write.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;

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

fn select(s: &mut Session, address: &str) {
    let o = s.execute(
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell(address))),
    );
    assert!(o.outcome.is_complete(), "selection.set must succeed: {o:?}");
}

fn set_list_validation(s: &mut Session, at: &str, items: &str, mode: &str) {
    select(s, at);
    let o = s.execute(
        "data.validation",
        ParamValues::new()
            .with("kind", ParamValue::Choice("list".into()))
            .with("items", ParamValue::Text(items.into()))
            .with("mode", ParamValue::Choice(mode.into())),
    );
    assert!(
        o.outcome.is_complete(),
        "data.validation must succeed: {o:?}"
    );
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

/// Scenario: "stop" refuses an invalid value and leaves the cell unchanged
#[test]
fn scenario_stop_refuses_an_invalid_value() {
    let mut s = session();
    set_list_validation(&mut s, "A1", "Có,Không", "stop");
    let out = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell("A1")))
            .with("text", ParamValue::Text("Có lẽ".into())),
    );
    assert!(!out.outcome.is_complete());
    assert_eq!(value_at(&s, "A1"), Value::Blank);
}

/// Scenario: "warning" lets an invalid value through but says so
#[test]
fn scenario_warning_keeps_the_value_and_reports_a_warning() {
    let mut s = session();
    set_list_validation(&mut s, "A1", "Có,Không", "warning");
    let out = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell("A1")))
            .with("text", ParamValue::Text("Có lẽ".into())),
    );
    assert!(out.outcome.is_complete(), "{:?}", out.outcome);
    assert_eq!(value_at(&s, "A1"), Value::text("Có lẽ"));
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted
            .warnings
            .iter()
            .any(|w| w.contains("nhưng vẫn được giữ lại")),
        "unexpected warnings: {:?}",
        formatted.warnings
    );
}

/// Scenario: "info" lets an invalid value through with its own, milder wording
#[test]
fn scenario_info_keeps_the_value_with_informational_wording() {
    let mut s = session();
    set_list_validation(&mut s, "A1", "Có,Không", "info");
    let out = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell("A1")))
            .with("text", ParamValue::Text("Có lẽ".into())),
    );
    assert!(out.outcome.is_complete(), "{:?}", out.outcome);
    assert_eq!(value_at(&s, "A1"), Value::text("Có lẽ"));
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted
            .warnings
            .iter()
            .any(|w| w.contains("chỉ mang tính thông tin")),
        "unexpected warnings: {:?}",
        formatted.warnings
    );
    assert!(
        !formatted
            .warnings
            .iter()
            .any(|w| w.contains("nhưng vẫn được giữ lại")),
        "info-level wording must not be the warning-level wording: {:?}",
        formatted.warnings
    );
}

/// Scenario: a value that does match the rule produces no warning at all, under any style
#[test]
fn scenario_matching_value_produces_no_warning() {
    let mut s = session();
    set_list_validation(&mut s, "A1", "Có,Không", "warning");
    let out = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell("A1")))
            .with("text", ParamValue::Text("Có".into())),
    );
    assert!(out.outcome.is_complete(), "{:?}", out.outcome);
    assert_eq!(out.format(&vi_catalogue()).warnings, Vec::<String>::new());
}
