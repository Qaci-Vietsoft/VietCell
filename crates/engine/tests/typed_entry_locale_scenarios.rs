#![cfg(test)]
//! Scenario tests for `core/value-model`, requirement "Typed entry resolves what the user
//! meant", written from the approved proposal and delta of `fix-typed-entry-follows-locale`
//! (defect RT-CALC-02) before the fix exists.
//!
//! Scenarios covered:
//! - "Vietnamese date order is recognized" (control): `31/12/2026` under vi-VN is the serial
//!   46387 with a day-month-year number format.
//! - "Ambiguous date is read in locale order" (control): `03/04/2026` under vi-VN is 3 April
//!   2026 (46115), not 4 March (46085).
//! - "Leading apostrophe forces text" (control): `'0912345678` is the text `0912345678`.
//! - "US English entry follows its own conventions": under en-US, `8.5`, `1,234.5` and
//!   `2/17/2026` are 8.5, 1234.5 and the serial 46070 with a date format, and a formula adding 1
//!   to the first gives 9.5. Checked with the locale switched both through `data.setLocale` and
//!   through `workbook.settings`, the two paths named by the proposal and the QA report.
//! - "Switching the locale changes how later entry is read, not stored values": a number typed
//!   under vi-VN keeps its value after switching to en-US, and `8.5` typed afterwards is 8.5.
//! - Proposal claim (What Changes): plain-text paste reads numbers and dates the en-US way under
//!   en-US. Only the values are checked; the proposal assigns the date format to typed entry.
//!
//! Every test goes through the real workbook registry and `Session::execute`, the boundary the
//! command line, scripts and the automation gateway share (`docs/commands.md`). All serials are
//! in the 1900 date system, which a new workbook uses.
use vietcell_core::{serial::DateSystem, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::Workbook;

/// Serial of 31 December 2026 in the 1900 date system.
const DEC_31_2026: f64 = 46387.0;
/// Serial of 17 February 2026 in the 1900 date system.
const FEB_17_2026: f64 = 46070.0;
/// Serial of 3 April 2026 (day-first reading of `03/04/2026`).
const APR_3_2026: f64 = 46115.0;
/// Serial of 4 March 2026 (month-first reading of `03/04/2026`).
const MAR_4_2026: f64 = 46085.0;

/// A new workbook in the 1900 date system, with no locale chosen yet.
fn new_workbook() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    let r = s.execute("file.new", ParamValues::new());
    assert!(r.outcome.is_complete(), "file.new: {r:?}");
    assert_eq!(
        s.active_document().unwrap().date_system(),
        DateSystem::Y1900,
        "the serial constants assume the 1900 date system"
    );
    s
}

/// Switches the data locale through `data.setLocale` and checks it took effect.
fn set_locale(s: &mut Session, tag: &str) {
    let r = s.execute(
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text(tag.into())),
    );
    assert!(r.outcome.is_complete(), "data.setLocale {tag}: {r:?}");
    assert_eq!(locale_tag(s), Some(tag.to_owned()));
}

/// Switches the data locale through `workbook.settings` and checks it took effect.
fn set_locale_through_settings(s: &mut Session, tag: &str) {
    let r = s.execute(
        "workbook.settings",
        ParamValues::new().with("locale", ParamValue::Text(tag.into())),
    );
    assert!(
        r.outcome.is_complete(),
        "workbook.settings locale={tag}: {r:?}"
    );
    assert_eq!(
        locale_tag(s),
        Some(tag.to_owned()),
        "workbook.settings locale={tag} must change the active data locale"
    );
}

fn locale_tag(s: &Session) -> Option<String> {
    s.locale().map(|l| l.tag().to_owned())
}

/// A new workbook with the data locale set explicitly, so the test does not depend on the
/// machine's default.
fn workbook_in(tag: &str) -> Session {
    let mut s = new_workbook();
    set_locale(&mut s, tag);
    s
}

/// Types `text` into `addr` as a user would, through `cell.set`.
fn type_into(s: &mut Session, addr: &str, text: &str) {
    let r = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(addr.parse().unwrap()))
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(r.outcome.is_complete(), "cell.set {addr} {text:?}: {r:?}");
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}

/// The value a cell holds (for a formula, its calculated result).
fn value(s: &Session, addr: &str) -> Value {
    book(s).sheets()[0]
        .cells
        .get(addr.parse().unwrap())
        .cached_value()
        .clone()
}

/// The number format code of a cell.
fn format_code(s: &Session, addr: &str) -> String {
    let b = book(s);
    let style = b.sheets()[0].cells.get(addr.parse().unwrap()).style;
    b.styles.get(style).num_fmt.as_str().to_owned()
}

/// The date tokens of a format code, in order, with quoted literals, escaped characters and
/// bracketed sections removed. Consecutive repeats collapse (`dd` -> `d`). `m` is kept even
/// though it could be minutes; date-only codes are what typed dates are expected to carry.
fn date_tokens(code: &str) -> String {
    let mut out = String::new();
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                for q in chars.by_ref() {
                    if q == '"' {
                        break;
                    }
                }
            }
            '\\' => {
                chars.next();
            }
            '[' => {
                for q in chars.by_ref() {
                    if q == ']' {
                        break;
                    }
                }
            }
            _ => {
                let lower = c.to_ascii_lowercase();
                if matches!(lower, 'd' | 'm' | 'y') && !out.ends_with(lower) {
                    out.push(lower);
                }
            }
        }
    }
    out
}

/// True when the code is a date format: it shows a day, a month and a year.
fn is_date_format(code: &str) -> bool {
    let tokens = date_tokens(code);
    ['d', 'm', 'y'].iter().all(|t| tokens.contains(*t))
}

/// Scenario: Vietnamese date order is recognized.
/// WHEN the active locale is vi-VN and the user types the last day of 2026 in day-month-year
/// order with slashes, THEN the cell holds the matching serial with a day-month-year format.
#[test]
fn scenario_vietnamese_date_order_is_recognized() {
    let mut s = workbook_in("vi-VN");
    type_into(&mut s, "A1", "31/12/2026");
    assert_eq!(value(&s, "A1"), Value::Number(DEC_31_2026));
    let code = format_code(&s, "A1");
    assert_eq!(
        date_tokens(&code),
        "dmy",
        "a typed vi-VN date must carry a day-month-year format, got {code:?}"
    );
}

/// Scenario: Ambiguous date is read in locale order.
/// WHEN the active locale is vi-VN and the user types a date whose first two components are both
/// valid as a day and as a month, THEN the first component is read as the day.
#[test]
fn scenario_ambiguous_date_is_read_day_first_under_vietnamese() {
    let mut s = workbook_in("vi-VN");
    type_into(&mut s, "A1", "03/04/2026");
    assert_eq!(
        value(&s, "A1"),
        Value::Number(APR_3_2026),
        "03/04/2026 under vi-VN is 3 April 2026 ({APR_3_2026}), not 4 March ({MAR_4_2026})"
    );
}

/// Scenario: Leading apostrophe forces text.
/// WHEN the user types an apostrophe followed by a Vietnamese phone number with a leading zero,
/// THEN the cell holds that number as text with its leading zero, without the apostrophe.
#[test]
fn scenario_leading_apostrophe_forces_text() {
    let mut s = workbook_in("vi-VN");
    type_into(&mut s, "A1", "'0912345678");
    assert_eq!(value(&s, "A1"), Value::text("0912345678"));
}

/// Shared body of "US English entry follows its own conventions", once the locale is en-US.
fn check_us_english_entry(s: &mut Session, how: &str) {
    type_into(s, "A1", "8.5");
    type_into(s, "A2", "1,234.5");
    type_into(s, "A3", "2/17/2026");
    assert_eq!(
        value(s, "A1"),
        Value::Number(8.5),
        "{how}: `8.5` under en-US must be the number 8.5"
    );
    assert_eq!(
        value(s, "A2"),
        Value::Number(1234.5),
        "{how}: `1,234.5` under en-US must be the number 1234.5"
    );
    assert_eq!(
        value(s, "A3"),
        Value::Number(FEB_17_2026),
        "{how}: `2/17/2026` under en-US must be the serial of 17 February 2026"
    );
    let code = format_code(s, "A3");
    assert!(
        is_date_format(&code),
        "{how}: a typed en-US date must carry a date format, got {code:?}"
    );

    // "a formula adding 1 to the first gives 9.5"; the second form is the QA reproduction.
    type_into(s, "B1", "=A1+1");
    assert_eq!(
        value(s, "B1"),
        Value::Number(9.5),
        "{how}: =A1+1 must give 9.5"
    );
    type_into(s, "B2", "=SUM(A1,1)");
    assert_eq!(
        value(s, "B2"),
        Value::Number(9.5),
        "{how}: =SUM(A1,1) must give 9.5"
    );
}

/// Scenario: US English entry follows its own conventions (locale set with `data.setLocale`).
/// WHEN the active data locale is en-US and the user types `8.5`, `1,234.5` and `2/17/2026`,
/// THEN the cells hold 8.5, 1234.5 and the serial of 17 February 2026 with a date format, and a
/// formula adding 1 to the first gives 9.5.
#[test]
fn scenario_us_english_entry_follows_its_own_conventions() {
    let mut s = workbook_in("en-US");
    check_us_english_entry(&mut s, "data.setLocale");
}

/// Scenario: US English entry follows its own conventions (locale set with
/// `workbook.settings locale=en-US`, the second reproduction path of RT-CALC-02).
#[test]
fn scenario_us_english_entry_follows_its_own_conventions_after_workbook_settings() {
    let mut s = new_workbook();
    set_locale(&mut s, "vi-VN");
    set_locale_through_settings(&mut s, "en-US");
    check_us_english_entry(&mut s, "workbook.settings");
}

/// Scenario: Switching the locale changes how later entry is read, not stored values.
/// WHEN a number is typed under vi-VN, the data locale is switched to en-US, and `8.5` is typed
/// into another cell, THEN the first cell's value is unchanged and the second holds 8.5.
#[test]
fn scenario_switching_locale_changes_later_entry_not_stored_values() {
    let mut s = workbook_in("vi-VN");
    type_into(&mut s, "A1", "7,5");
    assert_eq!(
        value(&s, "A1"),
        Value::Number(7.5),
        "precondition: `7,5` under vi-VN is the number 7.5"
    );
    let format_before = format_code(&s, "A1");

    set_locale(&mut s, "en-US");
    type_into(&mut s, "A2", "8.5");

    assert_eq!(
        value(&s, "A1"),
        Value::Number(7.5),
        "switching the locale must not change a stored value"
    );
    assert_eq!(
        format_code(&s, "A1"),
        format_before,
        "switching the locale must not change a stored cell's format"
    );
    assert_eq!(
        value(&s, "A2"),
        Value::Number(8.5),
        "`8.5` typed after switching to en-US must be the number 8.5"
    );
}

/// Proposal claim (What Changes): entry by plain-text paste reads numbers and dates by the active
/// data locale. Under en-US, pasting `8.5`, `1,234.5` and `2/17/2026` as one tab-separated row
/// gives 8.5, 1234.5 and the serial of 17 February 2026.
#[test]
fn proposal_plain_text_paste_follows_us_english_conventions() {
    let mut s = workbook_in("en-US");
    let r = s.execute(
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("range", ParamValue::Text("A1".into())),
    );
    assert!(r.outcome.is_complete(), "selection.set: {r:?}");
    let r = s.execute(
        "edit.paste",
        ParamValues::new().with("text", ParamValue::Text("8.5\t1,234.5\t2/17/2026".into())),
    );
    assert!(r.outcome.is_complete(), "edit.paste: {r:?}");
    assert_eq!(
        value(&s, "A1"),
        Value::Number(8.5),
        "pasted `8.5` under en-US must be the number 8.5"
    );
    assert_eq!(
        value(&s, "B1"),
        Value::Number(1234.5),
        "pasted `1,234.5` under en-US must be the number 1234.5"
    );
    assert_eq!(
        value(&s, "C1"),
        Value::Number(FEB_17_2026),
        "pasted `2/17/2026` under en-US must be the serial of 17 February 2026"
    );
}

/// Control for the paste claim: under vi-VN, pasted text keeps reading the Vietnamese way.
#[test]
fn control_plain_text_paste_follows_vietnamese_conventions() {
    let mut s = workbook_in("vi-VN");
    let r = s.execute(
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("range", ParamValue::Text("A1".into())),
    );
    assert!(r.outcome.is_complete(), "selection.set: {r:?}");
    let r = s.execute(
        "edit.paste",
        ParamValues::new().with("text", ParamValue::Text("8,5\t1.234,5\t17/02/2026".into())),
    );
    assert!(r.outcome.is_complete(), "edit.paste: {r:?}");
    assert_eq!(value(&s, "A1"), Value::Number(8.5));
    assert_eq!(value(&s, "B1"), Value::Number(1234.5));
    assert_eq!(value(&s, "C1"), Value::Number(FEB_17_2026));
}
