#![cfg(test)]
//! Scenario tests for `calc/evaluation` — "Evaluation is deterministic and side-effect free",
//! change `fix-local-time-now-today` (RT-CALC-07). Written by the independent testing agent from
//! the proposal and the delta spec only, before implementation. The implementer must not alter
//! or disable these tests.
//!
//! The expected values come from the operating system's clock and time zone, read through
//! `chrono::Local` around the recalculation. When the OS offset is zero (a CI runner in UTC),
//! local time equals UTC and the assertions hold trivially. The "local date already a day ahead
//! of UTC" clause is exercised only when the suite runs in that window (00:00-07:00 at UTC+7):
//! a test cannot move the OS clock or time zone.
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, Utc};
use vietcell_core::value::Value;
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::Workbook;

/// Slack on each side of the clock window for the recalculation and the test's own steps.
const TOLERANCE_DAYS: f64 = 2.0 / 1440.0;

fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    s.execute("file.new", ParamValues::new());
    s
}

fn set(s: &mut Session, at: &str, input: &str) {
    let result = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(at.parse().unwrap()))
            .with("text", ParamValue::Text(input.into())),
    );
    assert!(result.outcome.is_complete(), "{result:?}");
}

fn recalculate(s: &mut Session) {
    let result = s.execute("formula.recalculate", ParamValues::new());
    assert!(result.outcome.is_complete(), "{result:?}");
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}

fn number(s: &Session, at: &str) -> f64 {
    match book(s).sheets()[0]
        .cells
        .get(at.parse().unwrap())
        .cached_value()
    {
        Value::Number(n) => *n,
        other => panic!("{at} should hold a date serial number, got {other:?}"),
    }
}

fn epoch() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(1899, 12, 30)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
}

/// The 1900-system serial of a wall-clock date and time.
fn serial(at: NaiveDateTime) -> f64 {
    // Exact in f64 for any date this test can meet (well under 2^53 microseconds).
    let micros = (at - epoch()).num_microseconds().unwrap();
    micros as f64 / 86_400_000_000.0
}

fn date_serial(day: NaiveDate) -> f64 {
    serial(day.and_hms_opt(0, 0, 0).unwrap())
}

/// Renders a serial as a wall-clock date and time for failure messages and evidence.
fn show(value: f64) -> String {
    let millis = (value * 86_400_000.0).round();
    if !millis.is_finite() || millis.abs() > 1.0e15 {
        return format!("{value}");
    }
    (epoch() + chrono::TimeDelta::milliseconds(millis as i64))
        .format("%Y-%m-%d %H:%M:%S%.3f")
        .to_string()
}

struct Clock {
    local: DateTime<Local>,
    utc: DateTime<Utc>,
}

fn read_clock() -> Clock {
    let local = Local::now();
    Clock {
        utc: local.with_timezone(&Utc),
        local,
    }
}

/// Checks NOW and TODAY cells against the local clock window `[before, after]` and returns every
/// mismatch, so one failure cannot hide another.
fn check_now_today(
    s: &Session,
    now_cell: &str,
    today_cell: &str,
    before: &Clock,
    after: &Clock,
    stage: &str,
) -> Vec<String> {
    let now = number(s, now_cell);
    let today = number(s, today_cell);
    let low = serial(before.local.naive_local()) - TOLERANCE_DAYS;
    let high = serial(after.local.naive_local()) + TOLERANCE_DAYS;
    let utc = serial(after.utc.naive_utc());
    let offset_hours = f64::from(after.local.offset().local_minus_utc()) / 3600.0;
    let mut failures = Vec::new();
    if !(low..=high).contains(&now) {
        failures.push(format!(
            "[{stage}] {now_cell} =NOW() observed {now} ({}), expected local time in \
             [{}, {}] (±2 min); UTC at the time was {utc} ({}); OS offset {offset_hours:+} h",
            show(now),
            show(low),
            show(high),
            show(utc),
        ));
    }
    let today_before = date_serial(before.local.date_naive());
    let today_after = date_serial(after.local.date_naive());
    let utc_today = date_serial(after.utc.date_naive());
    if today.to_bits() != today_before.to_bits() && today.to_bits() != today_after.to_bits() {
        failures.push(format!(
            "[{stage}] {today_cell} =TODAY() observed {today} ({}), expected the local date {} \
             ({today_after}); UTC date was {} ({utc_today}); OS offset {offset_hours:+} h",
            show(today),
            after.local.date_naive(),
            after.utc.date_naive(),
        ));
    }
    // One clock reading per recalculation: TODAY is the date part of the same instant as NOW.
    if today.to_bits() != now.floor().to_bits() {
        failures.push(format!(
            "[{stage}] {today_cell} =TODAY() {today} is not the date of {now_cell} =NOW() {now}"
        ));
    }
    failures
}

/// Scenario: NOW and TODAY use local time.
/// WHEN the OS time zone is ahead of UTC and a workbook containing `=NOW()` and `=TODAY()` is
/// recalculated, THEN NOW equals the local date and time (within the recalculation's duration),
/// not UTC, and TODAY equals the local calendar date.
#[test]
fn now_and_today_return_the_local_date_and_time_not_utc() {
    let mut s = session();
    // Calibrates the test's own serial conversion against the engine's date system, so an epoch
    // mistake here cannot pass for (or hide) RT-CALC-07.
    set(&mut s, "D1", "=DATE(2026;12;28)");
    let calibration = number(&s, "D1");
    let expected_calibration = date_serial(NaiveDate::from_ymd_opt(2026, 12, 28).unwrap());
    assert_eq!(
        calibration.to_bits(),
        expected_calibration.to_bits(),
        "DATE(2026;12;28) is {calibration}, the test's conversion gives {expected_calibration}"
    );

    let mut failures = Vec::new();

    // A user types the formulas; each entry recalculates the workbook.
    let before = read_clock();
    set(&mut s, "A1", "=NOW()");
    set(&mut s, "A2", "=TODAY()");
    set(&mut s, "A3", "=HOUR(NOW())");
    let after = read_clock();
    failures.extend(check_now_today(
        &s,
        "A1",
        "A2",
        &before,
        &after,
        "after entry",
    ));

    // Then presses F9 (Calculate Now).
    let before = read_clock();
    recalculate(&mut s);
    let after = read_clock();
    failures.extend(check_now_today(&s, "A1", "A2", &before, &after, "after F9"));

    // HOUR(NOW()) shows the local hour, as in the RT-CALC-07 report (5 instead of 12 at UTC+7).
    let hour = number(&s, "A3");
    let local_hour = |c: &Clock| f64::from(chrono::Timelike::hour(&c.local.naive_local()));
    if hour.to_bits() != local_hour(&before).to_bits()
        && hour.to_bits() != local_hour(&after).to_bits()
    {
        failures.push(format!(
            "[after F9] A3 =HOUR(NOW()) observed {hour}, expected the local hour {} (UTC hour {})",
            local_hour(&after),
            chrono::Timelike::hour(&after.utc.naive_utc()),
        ));
    }

    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Scenario: One instant per recalculation.
/// WHEN several cells use `NOW()` in one recalculation, THEN they all return the same value.
#[test]
fn every_now_cell_in_one_recalculation_shows_the_same_instant() {
    let mut s = session();
    let rows = 150;
    for row in 1..=rows {
        set(&mut s, &format!("A{row}"), "=NOW()");
        set(&mut s, &format!("B{row}"), "=NOW()+0");
    }
    set(&mut s, "C1", "=TODAY()");
    recalculate(&mut s);

    let first = number(&s, "A1");
    let mut differing = Vec::new();
    for row in 1..=rows {
        for col in ["A", "B"] {
            let at = format!("{col}{row}");
            let value = number(&s, &at);
            if value.to_bits() != first.to_bits() {
                differing.push(format!("{at}={value} ({})", show(value)));
            }
        }
    }
    assert!(
        differing.is_empty(),
        "A1 =NOW() is {first} ({}), but these NOW() cells differ in the same recalculation: {}",
        show(first),
        differing.join(", ")
    );
    assert_eq!(
        number(&s, "C1").to_bits(),
        first.floor().to_bits(),
        "TODAY() must be the date of the same instant NOW() shows"
    );
}
