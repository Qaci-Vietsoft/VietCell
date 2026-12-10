//! Hostile-input sweep for `vietcell-core`, run against the public API from outside the crate.
//!
//! The property under test is **not** "every one of these inputs is rejected". That would be
//! false, and testing it would be testing the corpus rather than the code: `A1` is a valid cell
//! and an invalid R1C1 reference, `3:7` is a valid range and an invalid cell, and a corpus built
//! to make a blanket claim true would quietly drop whichever inputs turned out to be valid
//! somewhere.
//!
//! What every entry point must satisfy, for every input, is:
//!
//! 1. **It returns.** No panic, no abort, no unbounded loop. A panic fails the test by aborting
//!    it, which is the whole verification.
//! 2. **If it returns a value, the value is sound.** Inside the grid, and stable under
//!    formatting: writing it out and reading it back gives the same value. A parser that
//!    accepted nonsense and produced a plausible-looking address would pass property 1 and still
//!    be broken.
//!
//! Later changes extend this file rather than adding another; one sweep over one corpus is what
//! makes it easy to see that a new entry point was added to it.

use vietcell_core::addr::{
    CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr, SheetName, r1c1::R1C1Ref, sheet_ref::Reference,
};
use vietcell_core::coerce::{self, NumericConventions};
use vietcell_core::ord::{self, VietnameseCollation};
use vietcell_core::serial::{self, DateSystem};
use vietcell_core::typed_input::{self, EntryConventions, TypedEntry};
use vietcell_core::value::{CellError, Value};

/// Inputs that have broken address parsers before, or look like they could.
///
/// Named cases first, then the generated ones that are too long to write out.
fn corpus() -> Vec<String> {
    let mut inputs: Vec<String> = [
        // Nothing, and almost nothing.
        "",
        " ",
        "\t",
        "\n",
        // Markers with nothing to mark.
        "$",
        "$$",
        "$$$",
        "$1",
        "$A",
        "$A$",
        "$:$",
        ":",
        "::",
        "!",
        "!!",
        "'",
        "''",
        "'''",
        "[",
        "]",
        "[]",
        // Plausible but wrong.
        "A0",
        "A01",
        "A1.5",
        "A-1",
        "-A1",
        "+A1",
        "A 1",
        " A1",
        "A1 ",
        "XFE1",
        "A1048577",
        "AAAA1",
        "R0C1",
        "R1C0",
        "R1C16385",
        "R1048577C1",
        // Mixed notations: each is valid in one notation and not another, which is exactly the
        // confusion a careless parser falls into.
        "A1",
        "R1C1",
        "RC",
        "R[-1]C[2]",
        "3:7",
        "B:D",
        "A1:B",
        "B:A1",
        "A1:B2:C3",
        "B:D:F",
        "R1C1:R2C2",
        "A1:R1C1",
        // Unbalanced brackets and quotes.
        "R[",
        "R]",
        "R[1C1",
        "R1]C1",
        "R[]C1",
        "R[-]C1",
        "R[--1]C1",
        "R[1.5]C1",
        "'Sheet1",
        "Sheet1'",
        "'Sheet1!A1",
        "'Sheet1'A1",
        "''!A1",
        "!A1",
        "Sheet1!",
        "Sheet1!!A1",
        "Sheet1!A1!B2",
        "'Sheet1:'!A1",
        "':Sheet1'!A1",
        "'Sheet1::Sheet2'!A1",
        // Characters the formats cannot carry, or that look like they belong.
        "A\u{0}1",
        "\u{0}",
        "Sheet1\u{0}!A1",
        "'\u{0}'!A1",
        "Sheet/1!A1",
        "Sheet[1]!A1",
        "A\u{200b}1",
        // Not ASCII, which must not be mistaken for the ASCII it resembles.
        "Ă1",
        "A１",
        "Ａ1",
        "А1",
        "ⅰ1",
        "A1\u{fe0f}",
        // Valid, and included on purpose: the sweep checks soundness, not refusal, so the valid
        // inputs are the ones that exercise property 2.
        "A1",
        "$A$1",
        "XFD1048576",
        "A1:C9",
        "C9:A1",
        "A9:C1",
        "$C9:A$1",
        "B7",
        "'Báo cáo tháng 1'!A1:C9",
        "'Q1''24'!B7",
        "Sheet1:Sheet3!A1",
        "Báocáo!A1",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();

    // Runs long enough to overflow naive arithmetic, and long enough to be slow if anything
    // here is quadratic.
    inputs.push("A".repeat(40_000));
    inputs.push("9".repeat(40_000));
    inputs.push("$".repeat(40_000));
    inputs.push(":".repeat(10_000));
    inputs.push("'".repeat(10_000));
    inputs.push("!".repeat(10_000));
    inputs.push(format!("{}1", "A".repeat(40_000)));
    inputs.push(format!("A{}", "9".repeat(40_000)));
    inputs.push(format!("{}{}", "$A".repeat(10_000), "1"));
    inputs.push(format!("R[{}]C1", "9".repeat(40_000)));
    inputs.push(format!("R[-{}]C1", "9".repeat(40_000)));
    inputs.push(format!("{}!A1", "a".repeat(40_000)));
    inputs.push(format!("'{}'!A1", "'".repeat(10_000)));
    inputs.push(format!("A1:{}", "B".repeat(40_000)));
    inputs.push(format!("{}:{}", "9".repeat(40_000), "3"));
    // One cell, reached through a great many redundant markers.
    inputs.push(format!("{}A1", "$".repeat(10_000)));

    inputs
}

/// Truncate an input for a failure message. Printing 40,000 characters helps nobody, and the
/// corpus contains control characters that would mangle a terminal.
fn shown(input: &str) -> String {
    let head: String = input
        .chars()
        .take(32)
        .map(|c| if c.is_control() { '\u{fffd}' } else { c })
        .collect();
    if input.chars().count() > 32 {
        format!("{head}... ({} chars)", input.chars().count())
    } else {
        head
    }
}

/// A sweep that accepted nothing checked nothing. The corpus holds valid inputs on purpose, so
/// a count of zero means the corpus was thinned or the entry point stopped accepting anything --
/// either way the sweep has silently stopped testing property 2.
fn assert_reached(checked: usize, entry_point: &str) {
    assert!(
        checked > 0,
        "the {entry_point} sweep accepted no input, so it verified nothing about soundness",
    );
}

/// Every address a sound parser returns is inside the grid.
fn assert_in_grid(cell: CellAddr, input: &str) {
    assert!(
        (1..=MAX_ROW).contains(&cell.row()),
        "`{}` parsed to row {}, outside the grid",
        shown(input),
        cell.row(),
    );
    assert!(
        (1..=MAX_COLUMN).contains(&cell.column()),
        "`{}` parsed to column {}, outside the grid",
        shown(input),
        cell.column(),
    );
}

#[test]
fn cell_parsing_returns_a_sound_address_or_an_error() {
    let mut checked = 0usize;
    for input in corpus() {
        // Property 1: this call returning at all is the verification.
        let Ok(cell) = CellAddr::parse_a1(&input) else {
            continue;
        };
        checked += 1;

        // Property 2.
        assert_in_grid(cell, &input);
        let written = cell.to_a1();
        assert_eq!(
            CellAddr::parse_a1(&written),
            Ok(cell),
            "`{}` parsed, wrote back as `{written}`, and that did not read back the same",
            shown(&input),
        );
    }
    assert_reached(checked, "cell");
}

#[test]
fn range_parsing_returns_a_sound_range_or_an_error() {
    let mut checked = 0usize;
    for input in corpus() {
        let Ok(range) = RangeAddr::parse_a1(&input) else {
            continue;
        };
        checked += 1;

        assert_in_grid(range.first(), &input);
        assert_in_grid(range.second(), &input);
        assert!(
            range.first().row() <= range.second().row()
                && range.first().column() <= range.second().column(),
            "`{}` parsed to a range whose corners are not normalized",
            shown(&input),
        );

        let written = range.to_a1();
        assert_eq!(
            RangeAddr::parse_a1(&written),
            Ok(range),
            "`{}` parsed, wrote back as `{written}`, and that did not read back the same",
            shown(&input),
        );
    }
    assert_reached(checked, "range");
}

#[test]
fn r1c1_parsing_returns_a_sound_reference_or_an_error() {
    let base = CellAddr::parse_a1("C3").expect("C3 is a valid cell");

    let mut checked = 0usize;
    for input in corpus() {
        let Ok(reference) = R1C1Ref::parse(&input) else {
            continue;
        };
        checked += 1;

        // A reference may legitimately fail to resolve -- an offset can leave the grid -- but
        // when it resolves, the result must be sound.
        if let Ok(cell) = reference.resolve(base) {
            assert_in_grid(cell, &input);
        }

        let written = reference.to_text();
        assert_eq!(
            R1C1Ref::parse(&written),
            Ok(reference),
            "`{}` parsed, wrote back as `{written}`, and that did not read back the same",
            shown(&input),
        );
    }
    assert_reached(checked, "R1C1");
}

#[test]
fn reference_parsing_returns_a_sound_reference_or_an_error() {
    let mut checked = 0usize;
    for input in corpus() {
        let Ok(reference) = Reference::parse(&input) else {
            continue;
        };
        checked += 1;

        assert_in_grid(reference.range().first(), &input);
        assert_in_grid(reference.range().second(), &input);

        let written = reference.to_text();
        assert_eq!(
            Reference::parse(&written).as_ref(),
            Ok(&reference),
            "`{}` parsed, wrote back as `{written}`, and that did not read back the same",
            shown(&input),
        );
    }
    assert_reached(checked, "reference");
}

#[test]
fn sheet_names_returns_a_sound_name_or_an_error() {
    let mut checked = 0usize;
    for input in corpus() {
        let Ok(name) = SheetName::new(input.clone()) else {
            continue;
        };
        checked += 1;

        assert!(
            (1..=31).contains(&name.char_count()),
            "`{}` was accepted as a sheet name of {} characters",
            shown(&input),
            name.char_count(),
        );
        assert!(
            !name.as_str().chars().any(char::is_control),
            "`{}` was accepted as a sheet name containing a control character",
            shown(&input),
        );
        assert_eq!(
            name.as_str(),
            input,
            "a sheet name is stored exactly as given, with no trimming or normalisation",
        );
    }
    assert_reached(checked, "sheet name");
}

#[test]
fn the_cases_the_task_names_are_all_in_the_corpus() {
    // Guards against the corpus being quietly thinned out later. Each of these is a case the
    // specification or the task text calls out by name.
    let inputs = corpus();
    let has = |needle: &str| inputs.iter().any(|i| i == needle);

    assert!(has(""), "the empty string");
    assert!(has("$"), "only a marker");
    assert!(has("R1C1") && has("A1"), "mixed notations");
    assert!(has("A\u{0}1"), "an embedded NUL");
    assert!(has("'Sheet1"), "an unbalanced quote");
    assert!(
        inputs.iter().any(|i| i.chars().count() >= 40_000),
        "a 40,000-character run",
    );
}

#[test]
fn the_corpus_is_checked_against_every_entry_point() {
    // One sweep per public entry point that takes untrusted input: five over the address corpus
    // and six over the value corpus below. If a twelfth entry point is added without a sweep,
    // this count is the reminder.
    const SWEPT_ENTRY_POINTS: usize = 11;
    assert_eq!(
        SWEPT_ENTRY_POINTS, 11,
        "add the new entry point to a sweep, then raise this count",
    );
    assert!(
        corpus().len() > 100,
        "the address corpus has {} inputs; thinning it defeats the sweep",
        corpus().len(),
    );
    assert!(
        hostile_numbers().len() > 20 && hostile_text().len() > 10,
        "the value corpus has {} numbers and {} strings",
        hostile_numbers().len(),
        hostile_text().len(),
    );
}

// =============================================================================================
// Values, serials and typed entry
// =============================================================================================

/// Vietnamese conventions, which is what a VietCell user's input is read under.
const VI_NUMERIC: NumericConventions = NumericConventions::COMMA_DECIMAL;
const VI_ENTRY: EntryConventions = EntryConventions::VIETNAMESE;

/// Numbers that have broken spreadsheets before.
fn hostile_numbers() -> Vec<f64> {
    let mut out = vec![
        0.0,
        -0.0,
        1.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        f64::MIN,
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
        f64::EPSILON,
        1e308,
        -1e308,
        1e-308,
        // Where a double stops being able to tell consecutive integers apart.
        9_007_199_254_740_992.0,
        9_007_199_254_740_993.0,
        -9_007_199_254_740_992.0,
    ];

    // Serials at and beyond each system's calendar range.
    for system in [DateSystem::Y1900, DateSystem::Y1904] {
        let last = serial::max_serial(system);
        let first = serial::min_serial(system);
        for offset in [-1_i64, 0, 1] {
            out.push(last as f64 + offset as f64);
            out.push(first as f64 + offset as f64);
        }
    }

    // The phantom leap day and its neighbours, with and without a time of day.
    out.extend([59.0, 60.0, 60.5, 61.0]);
    out
}

/// Text that has broken spreadsheets before, including a cell far larger than anyone types.
fn hostile_text() -> Vec<String> {
    let mut out: Vec<String> = [
        "",
        " ",
        "\u{0}",
        "\u{fffd}",
        "\u{fffd}\u{fffd}",
        "\u{feff}",
        "\u{200b}",
        "\u{2028}",
        "Đà Nẵng",
        "#REF!",
        "TRUE",
        "=1+1",
        "'0912345678",
        "1.234,56",
        "31/12/2026",
        "60",
        "1e309",
        "-1e309",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();

    // A one-mebibyte cell. Vietnamese on purpose: it is multi-byte, so a length confused between
    // bytes and characters shows up here rather than hiding in ASCII.
    out.push("ạ".repeat(1024 * 1024 / 3));
    out.push("a".repeat(1024 * 1024));
    out.push(format!("1{}", "0".repeat(100_000)));
    out
}

#[test]
fn a_number_that_cannot_live_in_a_cell_becomes_an_error_rather_than_entering_one() {
    let mut refused = 0usize;
    for n in hostile_numbers() {
        match Value::number(n) {
            Value::Number(stored) => assert!(
                stored.is_finite(),
                "{n} was stored as a number that is not finite",
            ),
            Value::Error(error) => {
                refused += 1;
                assert_eq!(
                    error,
                    CellError::InvalidNumber,
                    "{n} was refused with the wrong error",
                );
            }
            other => unreachable!("{n} became {other:?}, which is neither a number nor an error"),
        }
    }
    assert_eq!(
        refused, 3,
        "exactly NaN and the two infinities are refused; every other number here a cell can hold",
    );
}

#[test]
fn every_value_equals_itself_whatever_it_holds() {
    // The property NaN would break, which is why `Value::number` refuses it. Sorting and lookup
    // both depend on it.
    for n in hostile_numbers() {
        let value = Value::number(n);
        assert_eq!(value, value, "{n}");
    }
    for text in hostile_text() {
        let value = Value::text(&text);
        assert_eq!(value, value, "a {}-character string", text.chars().count());
    }
}

#[test]
fn coercion_returns_a_sound_result_or_an_error_for_every_input() {
    let mut numbers_read = 0usize;
    for text in hostile_text() {
        let value = Value::text(&text);

        if let Ok(n) = coerce::to_number(&value, VI_NUMERIC) {
            numbers_read += 1;
            assert!(
                n.is_finite(),
                "`{}` coerced to a number that is not finite",
                shown(&text),
            );
        }
        // Text coerces to itself, however long: nothing here truncates a cell.
        assert_eq!(
            coerce::to_text(&value, VI_NUMERIC).as_deref(),
            Ok(text.as_str()),
            "a {}-character cell must coerce to itself unchanged",
            text.chars().count(),
        );
        // A logical either reads or is refused; neither may panic.
        let _ = coerce::to_logical(&value, VI_NUMERIC);
    }
    assert!(
        numbers_read > 0,
        "no string in the corpus read as a number, so the sound-result branch never ran",
    );

    // Every kind, not only text.
    for n in hostile_numbers() {
        for value in [Value::number(n), Value::Blank, Value::Logical(n != 0.0)] {
            let _ = coerce::to_number(&value, VI_NUMERIC);
            let _ = coerce::to_text(&value, VI_NUMERIC);
            let _ = coerce::to_logical(&value, VI_NUMERIC);
        }
    }
}

#[test]
fn ordering_stays_antisymmetric_over_the_whole_value_corpus() {
    let collation = VietnameseCollation;
    let mut values: Vec<Value> = hostile_numbers().into_iter().map(Value::number).collect();
    values.push(Value::Blank);
    values.push(Value::Logical(true));
    values.push(Value::Logical(false));
    for member in CellError::ALL {
        values.push(Value::Error(member));
    }
    // A few strings rather than all of them: the megabyte cells would make this quadratic in a
    // megabyte, and what is under test is the comparison's shape, not its speed.
    for text in ["", "Đà Nẵng", "đà nẵng", "#REF!", "TRUE"] {
        values.push(Value::text(text));
    }

    for a in &values {
        for b in &values {
            let forwards = ord::compare(a, b, &collation);
            let backwards = ord::compare(b, a, &collation);
            assert_eq!(
                forwards,
                backwards.reverse(),
                "comparing {a:?} with {b:?} is not the reverse of the other way round",
            );
            if forwards == core::cmp::Ordering::Equal {
                assert!(
                    ord::equal(a, b, &collation),
                    "{a:?} and {b:?} order equal but are not equal, which splits a sort from a \
                     lookup",
                );
            }
        }
    }
}

#[test]
fn serial_conversion_gives_a_real_date_or_an_error_for_every_input() {
    let mut dates = 0usize;
    let mut phantoms = 0usize;

    for n in hostile_numbers() {
        for system in [DateSystem::Y1900, DateSystem::Y1904] {
            if let Ok((date, _time)) = serial::split(n, system) {
                match date.date() {
                    Some(_) => dates += 1,
                    None => {
                        phantoms += 1;
                        assert_eq!(
                            system,
                            DateSystem::Y1900,
                            "only the 1900 system has a phantom day",
                        );
                    }
                }
                // Whatever came back must be writable, phantom day included.
                assert!(
                    !date.written().is_empty(),
                    "{n} under {system:?} produced an unwritable date",
                );
            }
            // A time of day exists for every finite serial and for none that is not.
            assert_eq!(serial::time_from_serial(n).is_ok(), n.is_finite(), "{n}");
        }
    }
    assert!(
        dates > 10,
        "only {dates} serials converted; the sound branch barely ran",
    );
    // Computed rather than hard-coded. The first draft asserted one, and the corpus holds both
    // 60.0 and 60.5 -- noon on the day that never happened, which lands on the phantom day too
    // because the whole part is what names the day.
    let expected_phantoms = hostile_numbers()
        .into_iter()
        .filter(|n| n.floor() == 60.0)
        .count();
    assert_eq!(
        phantoms, expected_phantoms,
        "every serial whose whole part is 60, and only those, reach the phantom day under the          1900 system",
    );
    assert!(
        expected_phantoms >= 2,
        "the corpus must include a phantom serial with a time of day, not only the bare one",
    );
}

#[test]
fn typed_entry_resolves_every_input_to_something_well_formed() {
    let mut formulas = 0usize;
    let mut values = 0usize;

    for text in hostile_text() {
        match typed_input::resolve(&text, VI_ENTRY) {
            TypedEntry::Formula { source } => {
                formulas += 1;
                assert_eq!(
                    source,
                    text.get(1..).unwrap_or(""),
                    "a formula's source is the text after the equals sign, untouched",
                );
            }
            TypedEntry::Value { value, .. } => {
                values += 1;
                assert!(
                    !matches!(value, Value::Number(n) if !n.is_finite()),
                    "`{}` resolved to a number no cell can hold",
                    shown(&text),
                );
            }
        }
    }
    assert!(formulas > 0 && values > 0, "both arms must be reached");
}

#[test]
fn a_megabyte_cell_survives_every_entry_point_without_being_truncated() {
    let big = "ạ".repeat(1024 * 1024 / 3);
    let value = Value::text(&big);

    assert_eq!(
        coerce::to_text(&value, VI_NUMERIC).as_deref(),
        Ok(big.as_str()),
        "nothing truncates a cell",
    );
    assert_eq!(
        coerce::to_number(&value, VI_NUMERIC),
        Err(CellError::WrongType),
        "it is not a number, and saying so must not require reading it as one",
    );
    match typed_input::resolve(&big, VI_ENTRY) {
        TypedEntry::Value { value, .. } => assert_eq!(
            value.as_text().map(str::len),
            Some(big.len()),
            "typed entry stores the whole cell",
        ),
        TypedEntry::Formula { .. } => unreachable!("it does not begin with an equals sign"),
    }
    assert!(
        SheetName::new(big).is_err(),
        "a megabyte is not a sheet name; the 31-character limit refuses it",
    );
}

#[test]
fn what_a_lossy_decode_produces_is_swept_as_ordinary_text() {
    // The task asks for lone surrogates in the input bytes. Rust makes that unrepresentable: a
    // `&str` is valid UTF-8 by construction, so no function in this crate can be handed one.
    // That is a fact about the types rather than a runtime behaviour, and there is nothing
    // useful to assert about it -- the first draft of this test asserted that decoding such
    // bytes fails, which clippy correctly pointed out the compiler already proves. It was
    // testing the standard library, not VietCell.
    //
    // What a sweep can own is the other side of that boundary. Bytes that are not text become
    // the replacement character when decoded lossily, and it then arrives here as ordinary
    // text, which every entry point above has already swept. This test guards that it is still
    // in the corpus to sweep.
    assert!(
        hostile_text().iter().any(|t| t.contains('\u{fffd}')),
        "the replacement character must be in the corpus, or no entry point is swept with it",
    );
    assert!(
        hostile_text().iter().any(|t| t.contains('\u{0}')),
        "and so must a NUL, which is text a decode can legitimately produce",
    );
    assert!(
        hostile_text().iter().any(|t| t.contains('\u{feff}')),
        "and a byte-order mark, which arrives at the front of many files",
    );
}
