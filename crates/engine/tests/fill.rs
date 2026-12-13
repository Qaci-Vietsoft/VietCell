#![cfg(test)]
//! `edit.fill`, through `Session::execute`.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::Workbook;

fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().expect("registry")).expect("session");
    s.execute("file.new", ParamValues::new());
    s
}

fn cell(text: &str) -> CellAddr {
    text.parse().expect("a cell address")
}

fn put(s: &mut Session, address: &str, text: &str) {
    let outcome = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(
        outcome.outcome.is_complete(),
        "{address} = {text}: {outcome:?}"
    );
}

fn read(s: &Session, address: &str) -> Value {
    let book = s
        .active_document()
        .and_then(|d| d.content().as_any().downcast_ref::<Workbook>())
        .expect("a workbook");
    let sheet = book.sheets().first().expect("a sheet");
    sheet.cells.get(cell(address)).cached_value().clone()
}

fn number_at(s: &Session, address: &str) -> f64 {
    match read(s, address) {
        Value::Number(n) => n,
        other => panic!("{address} holds {other:?}, not a number"),
    }
}

fn text_at(s: &Session, address: &str) -> String {
    match read(s, address) {
        Value::Text(text) => text,
        other => panic!("{address} holds {other:?}, not text"),
    }
}

fn formula_at(s: &Session, address: &str) -> String {
    let book = s
        .active_document()
        .and_then(|d| d.content().as_any().downcast_ref::<Workbook>())
        .expect("a workbook");
    let sheet = book.sheets().first().expect("a sheet");
    match &sheet.cells.get(cell(address)).content {
        vietcell_model::cells::CellContent::Formula { source, .. } => source.clone(),
        other => panic!("{address} holds {other:?}, not a formula"),
    }
}

fn format_at(s: &Session, address: &str) -> String {
    let book = s
        .active_document()
        .and_then(|d| d.content().as_any().downcast_ref::<Workbook>())
        .expect("a workbook");
    let sheet = book.sheets().first().expect("a sheet");
    let style = sheet.cells.get(cell(address)).style;
    book.styles.get(style).num_fmt.as_str().to_owned()
}

fn fill(s: &mut Session, range: &str, direction: &str) -> cmd::Outcome {
    s.execute(
        "edit.fill",
        ParamValues::new()
            .with("range", ParamValue::Text(range.into()))
            .with("direction", ParamValue::Choice(direction.into())),
    )
    .outcome
}

/// Task 7.5's first clause, and the requirement's own scenario: two seeds of 2 and 4 continue
/// 6, 8, 10 -- not 2, 4, 2, 4, which is what a fill that copies instead of extrapolating gives.
#[test]
fn two_seeds_of_two_and_four_continue_six_eight_ten() {
    let mut s = session();
    put(&mut s, "A1", "2");
    put(&mut s, "A2", "4");

    let outcome = fill(&mut s, "A1:A5", "down");
    assert!(outcome.is_complete(), "{outcome:?}");

    assert_eq!(number_at(&s, "A3"), 6.0);
    assert_eq!(number_at(&s, "A4"), 8.0);
    assert_eq!(number_at(&s, "A5"), 10.0);
    assert_eq!(number_at(&s, "A1"), 2.0, "the seeds are left as they were");
    assert_eq!(number_at(&s, "A2"), 4.0);
}

/// A step that is not one, and a step that goes backwards, follow the same rule. A fill that
/// only understood "add one" would look right on the commonest case and wrong on the rest.
#[test]
fn the_step_is_the_distance_between_the_seeds_whichever_way_it_runs() {
    let mut s = session();
    put(&mut s, "A1", "10");
    put(&mut s, "A2", "7");
    fill(&mut s, "A1:A4", "down");
    assert_eq!(number_at(&s, "A3"), 4.0);
    assert_eq!(number_at(&s, "A4"), 1.0);

    let mut d = session();
    put(&mut d, "A1", "0,5");
    put(&mut d, "A2", "1");
    fill(&mut d, "A1:A4", "down");
    assert!(
        (number_at(&d, "A3") - 1.5).abs() < 1e-9,
        "a half step continues: {}",
        number_at(&d, "A3"),
    );
    assert!((number_at(&d, "A4") - 2.0).abs() < 1e-9);
}

/// One number states a value, not an intention. Filling a single 5 down gives fives: inventing
/// 6, 7, 8 from it would put numbers in the sheet that nobody typed or implied.
#[test]
fn a_single_number_is_copied_rather_than_turned_into_a_series() {
    let mut s = session();
    put(&mut s, "A1", "5");
    fill(&mut s, "A1:A4", "down");
    for address in ["A2", "A3", "A4"] {
        assert_eq!(number_at(&s, address), 5.0, "{address}");
    }
}

/// Task 7.5's second clause: consecutive month-start dates continue **by month**, which is not
/// the same as continuing by a count of days -- months are 28 to 31 days long.
#[test]
fn month_start_dates_continue_by_month_and_not_by_thirty_days() {
    let mut s = session();
    put(&mut s, "A1", "1/1/2026");
    put(&mut s, "A2", "1/2/2026");
    assert_eq!(
        format_at(&s, "A1"),
        "dd/mm/yyyy",
        "typed entry should have made these dates",
    );

    let outcome = fill(&mut s, "A1:A5", "down");
    assert!(outcome.is_complete(), "{outcome:?}");

    // The serials for the first of March, April and May 2026 under the 1900 system.
    let serial = |month: u32| {
        let date = chrono::NaiveDate::from_ymd_opt(2026, month, 1).expect("a real date");
        vietcell_core::serial::serial_from_date(date, vietcell_core::serial::DateSystem::Y1900)
            .expect("a date in range") as f64
    };
    assert_eq!(number_at(&s, "A3"), serial(3), "the first of March");
    assert_eq!(number_at(&s, "A4"), serial(4), "the first of April");
    assert_eq!(number_at(&s, "A5"), serial(5), "the first of May");

    // The distance between consecutive filled cells is not constant, which is the whole point:
    // a day-step series could not produce this column.
    let gaps: Vec<f64> = ["A1", "A2", "A3", "A4", "A5"]
        .windows(2)
        .map(|pair| match pair {
            [a, b] => number_at(&s, b) - number_at(&s, a),
            _ => 0.0,
        })
        .collect();
    assert!(
        gaps.windows(2).any(|pair| match pair {
            [a, b] => (a - b).abs() > 0.5,
            _ => false,
        }),
        "every gap was the same, so this column is a day series, not a month series: {gaps:?}",
    );
}

/// A column of month-ends stays a column of month-ends: the 31st of a month the next one has no
/// 31st of lands on that month's last day instead of spilling into the month after.
#[test]
fn a_month_step_from_a_day_the_next_month_does_not_have_lands_on_its_last_day() {
    let mut s = session();
    put(&mut s, "A1", "31/12/2025");
    put(&mut s, "A2", "31/1/2026");
    fill(&mut s, "A1:A3", "down");

    let serial = |year: i32, month: u32, day: u32| {
        let date = chrono::NaiveDate::from_ymd_opt(year, month, day).expect("a real date");
        vietcell_core::serial::serial_from_date(date, vietcell_core::serial::DateSystem::Y1900)
            .expect("a date in range") as f64
    };
    assert_eq!(
        number_at(&s, "A3"),
        serial(2026, 2, 28),
        "February 2026 has 28 days, so the 31st clamps to the 28th rather than becoming March",
    );
}

/// A plain number that happens to look like a date must not be stepped by month. Without the
/// format being consulted, a column of 45000-ish quantities would be read as a date series.
#[test]
fn numbers_without_a_date_format_are_stepped_as_numbers() {
    let mut s = session();
    put(&mut s, "A1", "46023");
    put(&mut s, "A2", "46054");
    fill(&mut s, "A1:A4", "down");
    assert_eq!(
        number_at(&s, "A3"),
        46085.0,
        "an unformatted number continues by its own difference",
    );
}

/// Task 7.5's third clause: a Vietnamese list extends from its first entry and wraps at its end.
#[test]
fn a_vietnamese_weekday_list_extends_and_wraps() {
    let mut s = session();
    put(&mut s, "A1", "Thứ Hai");

    let outcome = fill(&mut s, "A1:A9", "down");
    assert!(outcome.is_complete(), "{outcome:?}");

    let expected = [
        "Thứ Hai",
        "Thứ Ba",
        "Thứ Tư",
        "Thứ Năm",
        "Thứ Sáu",
        "Thứ Bảy",
        "Chủ Nhật",
        // and round again
        "Thứ Hai",
        "Thứ Ba",
    ];
    for (offset, want) in expected.iter().enumerate() {
        let address = format!("A{}", offset + 1);
        assert_eq!(&text_at(&s, &address), want, "at {address}");
    }
}

/// A list typed without diacritics is still that list -- which is how a great many Vietnamese
/// columns arrive -- and the fill continues in the list's own spelling.
#[test]
fn a_list_entry_typed_without_diacritics_still_walks_the_list() {
    let mut s = session();
    put(&mut s, "A1", "Thu Hai");
    fill(&mut s, "A1:A3", "down");
    assert_eq!(text_at(&s, "A2"), "Thứ Ba");
    assert_eq!(text_at(&s, "A3"), "Thứ Tư");
    assert_eq!(
        text_at(&s, "A1"),
        "Thu Hai",
        "the seed the user typed is not rewritten",
    );
}

/// Text that is not in any list has no pattern to continue, so it repeats. Guessing one would
/// produce words nobody wrote.
#[test]
fn text_outside_every_list_repeats_rather_than_being_guessed_at() {
    let mut s = session();
    put(&mut s, "A1", "Hà Nội");
    fill(&mut s, "A1:A3", "down");
    assert_eq!(text_at(&s, "A2"), "Hà Nội");
    assert_eq!(text_at(&s, "A3"), "Hà Nội");
}

/// Task 7.5's fourth clause: fill without formatting moves the contents and leaves the
/// destination's look alone.
#[test]
fn filling_without_formatting_keeps_the_destination_format() {
    let mut s = session();
    // A1 is the seed and carries a date format. A2 is blank, which is what ends the seeds, so
    // A3 is a destination even though something is in it -- and its percentage format is the
    // look this fill must not disturb.
    put(&mut s, "A1", "1/1/2026");
    put(&mut s, "A3", "60%");
    let kept = format_at(&s, "A3");
    assert_ne!(
        kept,
        format_at(&s, "A1"),
        "the two formats differ to begin with"
    );

    let outcome = s
        .execute(
            "edit.fill",
            ParamValues::new()
                .with("range", ParamValue::Text("A1:A3".into()))
                .with("direction", ParamValue::Choice("down".into()))
                .with("formats", ParamValue::Logical(false)),
        )
        .outcome;
    assert!(outcome.is_complete(), "{outcome:?}");

    assert_eq!(
        format_at(&s, "A3"),
        kept,
        "the destination kept the look it had",
    );
    assert_eq!(
        read(&s, "A3"),
        read(&s, "A1"),
        "while the contents did travel",
    );
}

/// With formatting -- the default -- the seed's look travels too. The opposite behaviour to the
/// test above, on the same sheet, so the choice is what makes the difference and not the setup.
#[test]
fn filling_with_formatting_carries_the_seed_format() {
    let mut s = session();
    put(&mut s, "A1", "1/1/2026");
    put(&mut s, "A3", "60%");
    let seed_format = format_at(&s, "A1");
    assert_ne!(seed_format, format_at(&s, "A3"));

    let outcome = fill(&mut s, "A1:A3", "down");
    assert!(outcome.is_complete(), "{outcome:?}");
    assert_eq!(
        format_at(&s, "A3"),
        seed_format,
        "the seed's format travelled with its contents",
    );
}

/// A filled formula moves with the fill, exactly as copying it would.
#[test]
fn a_filled_formula_has_its_relative_references_shifted() {
    let mut s = session();
    put(&mut s, "B1", "10");
    put(&mut s, "B2", "20");
    put(&mut s, "B3", "30");
    put(&mut s, "C1", "=B1*2");

    let outcome = fill(&mut s, "C1:C3", "down");
    assert!(outcome.is_complete(), "{outcome:?}");

    assert_eq!(formula_at(&s, "C2"), "B2*2");
    assert_eq!(formula_at(&s, "C3"), "B3*2");
    assert_eq!(number_at(&s, "C2"), 40.0, "and it recalculated");
    assert_eq!(number_at(&s, "C3"), 60.0);
}

/// An absolute reference is pinned and must not move, or a fill would quietly repoint every
/// formula at a rate or a total the user fixed on purpose.
#[test]
fn an_absolute_reference_stays_where_it_was_pinned() {
    let mut s = session();
    put(&mut s, "A1", "2");
    put(&mut s, "B1", "5");
    put(&mut s, "B2", "7");
    put(&mut s, "C1", "=B1*$A$1");

    fill(&mut s, "C1:C2", "down");
    assert_eq!(formula_at(&s, "C2"), "B2*$A$1");
    assert_eq!(number_at(&s, "C2"), 14.0);
}

/// Filling right steps along the row, and filling up and left run backwards from the far edge.
/// All four directions are required, and three of them are the ones an implementation written
/// for "down" gets wrong.
#[test]
fn all_four_directions_fill_from_their_own_leading_edge() {
    let mut right = session();
    put(&mut right, "A1", "2");
    put(&mut right, "B1", "4");
    fill(&mut right, "A1:D1", "right");
    assert_eq!(number_at(&right, "C1"), 6.0);
    assert_eq!(number_at(&right, "D1"), 8.0);

    let mut up = session();
    put(&mut up, "A4", "2");
    put(&mut up, "A3", "4");
    fill(&mut up, "A1:A4", "up");
    assert_eq!(number_at(&up, "A2"), 6.0, "filling up continues upwards");
    assert_eq!(number_at(&up, "A1"), 8.0);

    let mut left = session();
    put(&mut left, "D1", "2");
    put(&mut left, "C1", "4");
    fill(&mut left, "A1:D1", "left");
    assert_eq!(number_at(&left, "B1"), 6.0);
    assert_eq!(number_at(&left, "A1"), 8.0);
}

/// A block of several lines fills each line from its own seeds, which is what dragging a
/// multi-column selection does.
#[test]
fn each_column_of_a_block_is_filled_from_its_own_seeds() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A2", "2");
    put(&mut s, "B1", "10");
    put(&mut s, "B2", "20");

    fill(&mut s, "A1:B4", "down");
    assert_eq!(number_at(&s, "A3"), 3.0);
    assert_eq!(number_at(&s, "A4"), 4.0);
    assert_eq!(number_at(&s, "B3"), 30.0);
    assert_eq!(number_at(&s, "B4"), 40.0);
}

/// A line with nothing to fill from is reported, not filled with blanks and not silently
/// skipped: the user asked for something that could not be done for part of the block.
#[test]
fn a_line_with_no_seed_is_reported_rather_than_passed_over_in_silence() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A2", "2");
    // Column B is empty.

    let outcome = fill(&mut s, "A1:B4", "down");
    assert!(
        !outcome.is_complete(),
        "a fill that could not do part of its work must not report success: {outcome:?}",
    );
    assert!(
        matches!(outcome, cmd::Outcome::Partial { .. }),
        "{outcome:?}",
    );
    assert!(!outcome.warnings().is_empty(), "with a warning saying so");
    assert_eq!(
        number_at(&s, "A3"),
        3.0,
        "the column that could be filled was"
    );
    assert_eq!(
        read(&s, "B3"),
        Value::Blank,
        "and the empty one was left alone"
    );
}

/// A block with nothing in it at all is a failure, not a partial success: there was no work to
/// do and nothing was written.
#[test]
fn a_block_with_no_seeds_anywhere_fails_and_writes_nothing() {
    let mut s = session();
    let outcome = fill(&mut s, "A1:B4", "down");
    assert!(
        matches!(outcome, cmd::Outcome::Failed { .. }),
        "{outcome:?}"
    );
    assert_eq!(read(&s, "A2"), Value::Blank);
}

/// However many cells it wrote, one fill is one undo step -- and undo puts back exactly what
/// was there, including the cells the fill overwrote.
#[test]
fn a_fill_of_many_cells_undoes_in_one_step() {
    let mut s = session();
    put(&mut s, "A1", "2");
    put(&mut s, "A2", "4");
    put(&mut s, "A50", "nguyên");

    let outcome = fill(&mut s, "A1:A60", "down");
    assert!(outcome.is_complete(), "{outcome:?}");
    assert_eq!(number_at(&s, "A60"), 120.0);

    let undone = s.execute("history.undo", ParamValues::new()).outcome;
    assert!(undone.is_complete(), "{undone:?}");
    assert_eq!(
        read(&s, "A60"),
        Value::Blank,
        "one undo put the whole fill back"
    );
    assert_eq!(
        text_at(&s, "A50"),
        "nguyên",
        "including the cell the fill had overwritten",
    );
    assert_eq!(number_at(&s, "A1"), 2.0, "and the seeds are untouched");
}

/// The command is refused on a block too large to write in one step, before it writes anything,
/// rather than part-way through a million cells.
#[test]
fn a_block_too_large_is_refused_before_anything_is_written() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A2", "2");

    let outcome = fill(&mut s, "A1:Z300000", "down");
    assert!(
        matches!(outcome, cmd::Outcome::FailedWithContext { .. }),
        "{outcome:?}",
    );
    assert_eq!(read(&s, "A3"), Value::Blank, "nothing was written");
}
