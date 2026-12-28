#![cfg(test)]
//! Independent QA scenario tests for `fix-array-constant-display-separators` (RT-CALC-06).
//!
//! Written before implementation from the proposal and the delta specs only:
//! - `calc/formula-syntax`, "Entry uses the locale's separators; storage uses the interchange
//!   form", scenario "Array constant separators under vi-VN";
//! - `calc/formula-printing`, "Dialect controls separators and decimal marks", scenarios
//!   "Display dialect under vi-VN" and "Array constants print in the vi-VN entry form".
//!
//! The displayed formula is read through `vietcell_engine::calculation::display_formula`, the
//! public printer the formula bar and "Show formulas" use. The stored (interchange) formula is
//! the cell's `CellContent::Formula` source, which carries no leading `=`.
//!
//! The implementation agent must not alter or disable these tests.

use vietcell_core::value::Value;
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::{Workbook, cells::CellContent};

fn session_vi() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    assert!(
        s.execute("file.new", ParamValues::new())
            .outcome
            .is_complete()
    );
    let locale = s.execute(
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text("vi-VN".into())),
    );
    assert!(locale.outcome.is_complete(), "{locale:?}");
    assert_eq!(
        s.locale().map(|l| l.tag().to_owned()),
        Some("vi-VN".to_owned())
    );
    s
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}

/// Types `text` into `at` and asserts the entry was accepted.
fn set(s: &mut Session, at: &str, text: &str) {
    let result = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(at.parse().unwrap()))
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(
        result.outcome.is_complete(),
        "typing `{text}` into {at} must be accepted: {result:?}"
    );
}

/// Types `text` into `at` without asserting; returns whether the entry was accepted and a
/// debug rendering of the outcome, so a refused re-entry is reported, not panicked on.
fn try_set(s: &mut Session, at: &str, text: &str) -> (bool, String) {
    let result = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(at.parse().unwrap()))
            .with("text", ParamValue::Text(text.into())),
    );
    (
        result.outcome.is_complete(),
        format!("{:?}", result.outcome),
    )
}

fn value(s: &Session, at: &str) -> Value {
    book(s).sheets()[0]
        .cells
        .get(at.parse().unwrap())
        .cached_value()
        .clone()
}

fn content(s: &Session, at: &str) -> CellContent {
    book(s).sheets()[0]
        .cells
        .get(at.parse().unwrap())
        .content
        .clone()
}

/// The stored (interchange) formula of `at`, if the cell holds a formula.
fn stored(s: &Session, at: &str) -> Option<String> {
    match content(s, at) {
        CellContent::Formula { source, .. } => Some(source),
        _ => None,
    }
}

/// The formula as the formula bar / "Show formulas" shows it under vi-VN.
fn shown_vi(stored_source: &str) -> String {
    vietcell_engine::calculation::display_formula(stored_source, true)
}

// ---------------------------------------------------------------------------------------------
// (1) calc/formula-syntax — Scenario: Array constant separators under vi-VN
// ---------------------------------------------------------------------------------------------

/// WHEN a vi-VN user types `=COLUMNS({1\2\3})` and `=ROWS({1;2;3})`
/// THEN both evaluate to 3, and the stored formulas are `COLUMNS({1,2,3})` and `ROWS({1;2;3})`.
#[test]
fn scenario_array_constant_entry_under_vi_vn_columns_and_rows() {
    let mut s = session_vi();
    set(&mut s, "A1", r"=COLUMNS({1\2\3})");
    set(&mut s, "A2", "=ROWS({1;2;3})");
    assert_eq!(
        value(&s, "A1"),
        Value::Number(3.0),
        r"`\` is the array column separator under vi-VN"
    );
    assert_eq!(
        value(&s, "A2"),
        Value::Number(3.0),
        "`;` is the array row separator under vi-VN"
    );
    assert_eq!(stored(&s, "A1").as_deref(), Some("COLUMNS({1,2,3})"));
    assert_eq!(stored(&s, "A2").as_deref(), Some("ROWS({1;2;3})"));
}

// ---------------------------------------------------------------------------------------------
// (2) calc/formula-printing — Scenario: Array constants print in the vi-VN entry form
// ---------------------------------------------------------------------------------------------

/// WHEN stored formulas containing `{1,2,3}` and `{1,2;3,4}` are printed for display (vi-VN)
/// THEN they print as `{1\2\3}` and `{1\2;3\4}`.
///
/// The stored strings are passed straight to the printer so a failure points only at display.
#[test]
fn scenario_stored_array_constants_display_in_vi_vn_entry_form() {
    let mut failures = Vec::new();
    for (stored_source, expected) in [
        ("COLUMNS({1,2,3})", r"=COLUMNS({1\2\3})"),
        ("SUM({1,2;3,4})", r"=SUM({1\2;3\4})"),
        ("ROWS({1;2;3})", "=ROWS({1;2;3})"),
    ] {
        let observed = shown_vi(stored_source);
        if observed != expected {
            failures.push(format!(
                "stored `{stored_source}`: expected display `{expected}`, observed `{observed}`"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Same scenario through a session: the formula typed in vi-VN, stored, then displayed back
/// (what the formula bar and "Show formulas" show for the cell).
#[test]
fn scenario_typed_array_formulas_display_as_typed_under_vi_vn() {
    let mut s = session_vi();
    set(&mut s, "A1", r"=COLUMNS({1\2\3})");
    set(&mut s, "A2", r"=SUM({1\2;3\4})");
    let a1 = shown_vi(&stored(&s, "A1").unwrap());
    let a2 = shown_vi(&stored(&s, "A2").unwrap());
    assert_eq!(
        (a1.as_str(), a2.as_str()),
        (r"=COLUMNS({1\2\3})", r"=SUM({1\2;3\4})"),
        "the displayed formula must be the vi-VN entry form (RT-CALC-06)"
    );
}

// ---------------------------------------------------------------------------------------------
// (3) Round trip — "typing the displayed text back gives a formula with the same meaning"
// ---------------------------------------------------------------------------------------------

struct Trip {
    typed: &'static str,
    stored: Option<&'static str>,
    value: f64,
}

/// For each case: type the vi-VN text (S1, V1), display it (D), type D into another cell
/// (S2, V2). Expect D == typed text, S2 == S1, V2 == V1, and V1 == the expected value.
fn round_trip(cases: &[Trip]) {
    let mut s = session_vi();
    let mut failures = Vec::new();
    for (i, case) in cases.iter().enumerate() {
        let first = format!("A{}", i + 1);
        let second = format!("B{}", i + 1);
        set(&mut s, &first, case.typed);
        let s1 = stored(&s, &first).unwrap();
        let v1 = value(&s, &first);
        if v1 != Value::Number(case.value) {
            failures.push(format!(
                "`{}`: expected value {}, observed {v1:?}",
                case.typed, case.value
            ));
        }
        if let Some(expected_stored) = case.stored
            && s1 != expected_stored
        {
            failures.push(format!(
                "`{}`: expected stored `{expected_stored}`, observed `{s1}`",
                case.typed
            ));
        }
        let displayed = shown_vi(&s1);
        if displayed != case.typed {
            failures.push(format!(
                "`{}`: displayed as `{displayed}` (stored `{s1}`), expected the typed text",
                case.typed
            ));
        }
        let (accepted, outcome) = try_set(&mut s, &second, &displayed);
        if !accepted {
            failures.push(format!(
                "`{}`: re-typing displayed `{displayed}` was refused: {outcome}",
                case.typed
            ));
            continue;
        }
        match stored(&s, &second) {
            Some(s2) if s2 == s1 => {}
            Some(s2) => failures.push(format!(
                "`{}`: re-typed `{displayed}` stored `{s2}`, expected `{s1}`",
                case.typed
            )),
            None => failures.push(format!(
                "`{}`: re-typed `{displayed}` is not a formula: {:?}",
                case.typed,
                content(&s, &second)
            )),
        }
        let v2 = value(&s, &second);
        if v2 != v1 {
            failures.push(format!(
                "`{}`: re-typed `{displayed}` gives {v2:?}, original gives {v1:?}",
                case.typed
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Shape-sensitive arrays: a swapped row/column separator changes the result, not only the text.
#[test]
fn scenario_round_trip_shape_sensitive_arrays() {
    round_trip(&[
        Trip {
            typed: r"=COLUMNS({1\2\3})",
            stored: Some("COLUMNS({1,2,3})"),
            value: 3.0,
        },
        Trip {
            typed: "=ROWS({1;2;3})",
            stored: Some("ROWS({1;2;3})"),
            value: 3.0,
        },
        // Row 2, column 1 of [[1,2],[3,4]] is 3; a transposed array would give 2.
        Trip {
            typed: r"=INDEX({1\2;3\4};2;1)",
            stored: Some("INDEX({1,2;3,4},2,1)"),
            value: 3.0,
        },
    ]);
}

/// A 2x2 array inside SUM.
#[test]
fn scenario_round_trip_two_by_two_array_in_sum() {
    round_trip(&[Trip {
        typed: r"=SUM({1\2;3\4})",
        stored: Some("SUM({1,2;3,4})"),
        value: 10.0,
    }]);
}

/// Function arguments and an array constant in the same formula.
#[test]
fn scenario_round_trip_function_arguments_and_array() {
    round_trip(&[
        Trip {
            typed: r"=SUM({1\2;3\4};5)",
            stored: Some("SUM({1,2;3,4},5)"),
            value: 15.0,
        },
        Trip {
            typed: r"=SUMPRODUCT({1\2};{3\4})",
            stored: Some("SUMPRODUCT({1,2},{3,4})"),
            value: 11.0,
        },
    ]);
}

/// Comma decimals inside an array, and inside and outside an array together.
#[test]
fn scenario_round_trip_decimals_inside_array() {
    round_trip(&[
        Trip {
            typed: r"=SUM({1,5\2,5})",
            stored: Some("SUM({1.5,2.5})"),
            value: 4.0,
        },
        Trip {
            typed: r"=SUM({1,5\2};3,25)",
            stored: Some("SUM({1.5,2},3.25)"),
            value: 6.75,
        },
    ]);
}

// ---------------------------------------------------------------------------------------------
// Existing behaviour kept — calc/formula-printing, Scenario: Display dialect under vi-VN
// ---------------------------------------------------------------------------------------------

/// WHEN a stored formula is printed for display with the vi-VN dialect
/// THEN its function arguments are separated by semicolons and its numeric literals use comma
/// decimals (outside arrays).
#[test]
fn scenario_function_arguments_and_decimals_outside_arrays_keep_vi_vn_display() {
    let mut s = session_vi();
    set(&mut s, "A1", "8,75");
    set(&mut s, "A2", "9,25");
    set(&mut s, "B1", "=SUM(A1:A2;1,5)");
    set(&mut s, "B2", "=ROUND(2,5;0)");
    set(&mut s, "B3", "=IF(A1>2;\"đúng\";\"sai\")");
    assert_eq!(stored(&s, "B1").as_deref(), Some("SUM(A1:A2,1.5)"));
    assert_eq!(value(&s, "B1"), Value::Number(19.5));
    assert_eq!(value(&s, "B2"), Value::Number(3.0));
    assert_eq!(value(&s, "B3"), Value::Text("đúng".into()));
    assert_eq!(shown_vi(&stored(&s, "B1").unwrap()), "=SUM(A1:A2;1,5)");
    assert_eq!(shown_vi(&stored(&s, "B2").unwrap()), "=ROUND(2,5;0)");
    assert_eq!(
        shown_vi(&stored(&s, "B3").unwrap()),
        "=IF(A1>2;\"đúng\";\"sai\")"
    );
    // Printing an interchange formula directly also keeps `;` and comma decimals.
    assert_eq!(shown_vi("ROUND(1.255,2)"), "=ROUND(1,255;2)");
}

/// Round trip of formulas without arrays stays intact (regression guard).
#[test]
fn scenario_round_trip_without_arrays_is_unchanged() {
    round_trip(&[
        Trip {
            typed: "=SUM(1,5;2,5;3)",
            stored: Some("SUM(1.5,2.5,3)"),
            value: 7.0,
        },
        Trip {
            typed: "=ROUND(1,255;2)",
            stored: Some("ROUND(1.255,2)"),
            value: 1.26,
        },
    ]);
}
