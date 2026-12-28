#![cfg(test)]
//! Scenario tests for `localization/number-format-codes`, requirement "Date and time patterns
//! format a serial", written from the approved spec of `fix-time-only-value-display` before the
//! fix exists.
//!
//! - "A time without a date is shown": 0,5, 0,999 and a typed `12:30` with `hh:mm`, `hh:mm:ss`
//!   and `h:mm AM/PM` under vi-VN in the 1900 date system show `12:00`, `23:58`, `12:30`,
//!   `12:00:00` and `12:00` followed by the locale's afternoon designator (`12:00 CH` under
//!   vi-VN), never an empty cell.
//! - "Day zero with a date code": 0,25 with `dd/mm/yyyy hh:mm` shows `00/01/1900 06:00`.
//!
//! The displayed text is read through the user-visible path: the value is typed into a cell,
//! the format is applied with `home.numberFormat`, and the cell's text is read back from a
//! `file.exportCsv` file, which writes the formatted display text of each cell.
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use vietcell_core::{addr::CellAddr, serial::DateSystem, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, Outcome, ParamValue, ParamValues},
};
use vietcell_io::text::{self, Encoding, TextOptions};
use vietcell_model::Workbook;

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "vietcell-time-only-display-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}

/// A new workbook under vi-VN in the 1900 date system.
fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    assert!(
        s.execute("file.new", ParamValues::new())
            .outcome
            .is_complete()
    );
    let locale = ParamValues::new().with("locale", ParamValue::Text("vi-VN".into()));
    assert_eq!(s.execute("data.setLocale", locale).outcome, Outcome::Done);
    assert_eq!(
        s.active_document().unwrap().date_system(),
        DateSystem::Y1900
    );
    s
}

/// Types `text` into A1 as a user would and returns the stored value.
fn type_into_a1(s: &mut Session, text: &str) -> Value {
    let r = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(r.outcome.is_complete(), "{r:?}");
    book(s)
        .sheets()
        .first()
        .unwrap()
        .cells
        .get("A1".parse().unwrap())
        .content
        .value()
        .clone()
}

/// Applies a number format code to A1 through the Home command.
fn format_a1(s: &mut Session, code: &str) {
    let r = s.execute(
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("range", ParamValue::Text("A1".into())),
    );
    assert!(r.outcome.is_complete(), "{r:?}");
    let r = s.execute(
        "home.numberFormat",
        ParamValues::new().with("code", ParamValue::Text(code.into())),
    );
    assert!(r.outcome.is_complete(), "{code}: {r:?}");
}

/// The text A1 shows, as written by CSV export.
fn shown_a1(s: &mut Session) -> Value {
    let dir = Directory::new();
    let target = dir.0.join("shown.csv");
    let r = s.execute(
        "file.exportCsv",
        ParamValues::new().with("path", ParamValue::Text(target.display().to_string())),
    );
    assert!(r.outcome.is_complete(), "{r:?}");
    let bytes = std::fs::read(&target).unwrap();
    let read = text::read(
        &bytes,
        &TextOptions {
            encoding: Encoding::Auto,
            delimiter: Some(b';'),
            all_text: true,
            ..Default::default()
        },
    )
    .unwrap();
    read.0
        .workbook
        .sheets
        .first()
        .unwrap()
        .cells
        .iter()
        .find(|c| c.address == "A1".parse::<CellAddr>().unwrap())
        .map_or(Value::Blank, |c| c.value.clone())
}

/// Types `typed`, checks it is stored as a number, applies `code` and returns what is shown.
fn shown(typed: &str, code: &str) -> Value {
    let mut s = session();
    let stored = type_into_a1(&mut s, typed);
    assert!(
        matches!(stored, Value::Number(_)),
        "`{typed}` should be stored as a number under vi-VN, got {stored:?}"
    );
    format_a1(&mut s, code);
    shown_a1(&mut s)
}

fn assert_shown(typed: &str, code: &str, expected: &str) {
    let actual = shown(typed, code);
    assert_ne!(
        actual,
        Value::Blank,
        "`{typed}` with `{code}` must never show an empty cell"
    );
    assert_eq!(
        actual,
        Value::text(expected),
        "`{typed}` with `{code}` should show `{expected}`"
    );
}

// Scenario: A time without a date is shown

#[test]
fn time_only_half_day_with_hh_mm_shows_12_00() {
    assert_shown("0,5", "hh:mm", "12:00");
}

#[test]
fn time_only_0_999_with_hh_mm_shows_23_58() {
    assert_shown("0,999", "hh:mm", "23:58");
}

#[test]
fn time_only_typed_12_30_with_hh_mm_shows_12_30() {
    assert_shown("12:30", "hh:mm", "12:30");
}

#[test]
fn time_only_typed_12_30_with_its_default_format_is_not_empty() {
    let mut s = session();
    let stored = type_into_a1(&mut s, "12:30");
    assert!(
        matches!(stored, Value::Number(n) if n > 0.0 && n < 1.0),
        "typed `12:30` should be stored as a time serial below 1, got {stored:?}"
    );
    let actual = shown_a1(&mut s);
    assert_ne!(actual, Value::Blank, "typed `12:30` must not show empty");
    match actual {
        Value::Text(text) => assert!(
            text.starts_with("12:30"),
            "typed `12:30` should show 12:30 in its default time format, got {text:?}"
        ),
        other => panic!("typed `12:30` should show 12:30, got {other:?}"),
    }
}

#[test]
fn time_only_half_day_with_hh_mm_ss_shows_12_00_00() {
    assert_shown("0,5", "hh:mm:ss", "12:00:00");
}

#[test]
fn time_only_half_day_with_h_mm_am_pm_shows_12_00_ch_under_vi_vn() {
    assert_shown("0,5", "h:mm AM/PM", "12:00 CH");
}

// Scenario: Day zero with a date code

#[test]
fn day_zero_quarter_day_with_date_and_time_code_shows_00_01_1900_06_00() {
    assert_shown("0,25", "dd/mm/yyyy hh:mm", "00/01/1900 06:00");
}

// Control: a serial of one day or more is already shown correctly.

#[test]
fn control_one_and_a_half_days_with_hh_mm_shows_12_00() {
    assert_shown("1,5", "hh:mm", "12:00");
}
