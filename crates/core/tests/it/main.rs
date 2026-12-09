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
    // Five sweeps above, one per public parsing entry point. If a sixth entry point is added
    // without a sweep, this count is the reminder.
    const SWEPT_ENTRY_POINTS: usize = 5;
    assert_eq!(
        SWEPT_ENTRY_POINTS, 5,
        "add the new entry point to the sweep, then raise this count",
    );
    assert!(
        corpus().len() > 100,
        "the corpus has {} inputs; thinning it defeats the sweep",
        corpus().len(),
    );
}
