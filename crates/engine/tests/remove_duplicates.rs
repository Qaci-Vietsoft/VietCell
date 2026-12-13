#![cfg(test)]
//! `data.removeDuplicates`, through `Session::execute`.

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

fn dedupe(s: &mut Session, range: &str) -> cmd::Outcome {
    s.execute(
        "data.removeDuplicates",
        ParamValues::new().with("range", ParamValue::Text(range.into())),
    )
    .outcome
}

/// Fill a column downwards from row 1.
fn column(s: &mut Session, letter: &str, values: &[&str]) {
    for (offset, value) in values.iter().enumerate() {
        put(s, &format!("{letter}{}", offset + 1), value);
    }
}

/// Task 7.2's first clause: the removed and remaining counts are reported. A removal that only
/// changed the sheet, without saying how much it changed, leaves the user counting rows.
#[test]
fn the_removed_and_remaining_counts_are_reported() {
    let mut s = session();
    column(&mut s, "A", &["Hà Nội", "Huế", "Hà Nội", "Huế", "Đà Nẵng"]);

    let outcome = dedupe(&mut s, "A1:A5");
    assert!(outcome.is_complete(), "{outcome:?}");
    match &outcome {
        cmd::Outcome::DoneWithText { text, .. } => {
            assert_eq!(text, "2/3", "two rows went, three remain");
        }
        other => panic!("expected a reported count, got {other:?}"),
    }

    assert_eq!(text_at(&s, "A1"), "Hà Nội");
    assert_eq!(text_at(&s, "A2"), "Huế");
    assert_eq!(text_at(&s, "A3"), "Đà Nẵng");
    assert_eq!(read(&s, "A4"), Value::Blank, "the gap was closed");
    assert_eq!(read(&s, "A5"), Value::Blank);
}

/// Task 7.2's second clause: values differing only in letter case are duplicates. `HOA` and
/// `hoa` are the same word typed differently, and leaving both means the user deduplicated the
/// column and still has the same name twice.
#[test]
fn values_differing_only_in_letter_case_are_duplicates() {
    let mut s = session();
    column(
        &mut s,
        "A",
        &["Nguyễn Văn An", "NGUYỄN VĂN AN", "nguyễn văn an"],
    );

    let outcome = dedupe(&mut s, "A1:A3");
    assert!(outcome.is_complete(), "{outcome:?}");

    assert_eq!(
        text_at(&s, "A1"),
        "Nguyễn Văn An",
        "the first spelling is the one kept",
    );
    assert_eq!(read(&s, "A2"), Value::Blank);
    assert_eq!(read(&s, "A3"), Value::Blank);
}

/// Task 7.2's third clause, and the one that matters most: values differing in a **tone mark**
/// are *not* duplicates. `hoa` is a flower and `hoà` is peace; `ma`, `má`, `mà`, `mả`, `mã` and
/// `mạ` are six different words. Folding accents here would silently delete somebody's row.
#[test]
fn values_differing_in_a_tone_mark_are_not_duplicates() {
    let mut s = session();
    column(
        &mut s,
        "A",
        &["ma", "má", "mà", "mả", "mã", "mạ", "hoa", "hoà"],
    );

    let outcome = dedupe(&mut s, "A1:A8");
    match &outcome {
        cmd::Outcome::DoneWithText { text, .. } => {
            assert_eq!(text, "0/8", "every one of these is a different word");
        }
        // Nothing repeated, so the command reports that instead of a removal count.
        other => panic!("expected a report, got {other:?}"),
    }
    for (offset, word) in ["ma", "má", "mà", "mả", "mã", "mạ", "hoa", "hoà"]
        .iter()
        .enumerate()
    {
        let address = format!("A{}", offset + 1);
        assert_eq!(&text_at(&s, &address), word, "at {address}");
    }
}

/// The two rules together, on one column, since they pull in opposite directions: case is
/// folded and accents are not, and a test that checked only one of them would pass with the
/// other wrong.
#[test]
fn case_is_folded_and_accents_are_kept_in_the_same_column() {
    let mut s = session();
    column(&mut s, "A", &["hoa", "HOA", "hoà", "HOÀ"]);

    let outcome = dedupe(&mut s, "A1:A4");
    assert!(outcome.is_complete(), "{outcome:?}");
    match &outcome {
        cmd::Outcome::DoneWithText { text, .. } => assert_eq!(text, "2/2"),
        other => panic!("{other:?}"),
    }
    assert_eq!(text_at(&s, "A1"), "hoa");
    assert_eq!(text_at(&s, "A2"), "hoà", "the accented word survived");
    assert_eq!(read(&s, "A3"), Value::Blank);
}

/// Task 7.2's fourth clause: a two-hundred-row removal is one undo step, and undo puts every
/// row back where it was.
#[test]
fn a_two_hundred_row_removal_undoes_in_one_step() {
    let mut s = session();
    // Two hundred rows, each value repeated twice: a hundred rows should go.
    for row in 1..=200u32 {
        put(
            &mut s,
            &format!("A{row}"),
            &format!("Khách {}", row.div_ceil(2)),
        );
    }
    let before: Vec<Value> = (1..=200u32).map(|r| read(&s, &format!("A{r}"))).collect();

    let outcome = dedupe(&mut s, "A1:A200");
    assert!(outcome.is_complete(), "{outcome:?}");
    match &outcome {
        cmd::Outcome::DoneWithText { text, .. } => assert_eq!(text, "100/100"),
        other => panic!("{other:?}"),
    }
    assert_eq!(read(&s, "A101"), Value::Blank, "the tail was cleared");

    let undone = s.execute("history.undo", ParamValues::new()).outcome;
    assert!(undone.is_complete(), "{undone:?}");
    let after: Vec<Value> = (1..=200u32).map(|r| read(&s, &format!("A{r}"))).collect();
    assert_eq!(after, before, "one undo restored all two hundred rows");
}

/// A whole row is the unit: rows are compared across every column of the block, and a row that
/// differs anywhere is kept. Comparing only the first column would merge two different records
/// that happen to share a name.
#[test]
fn a_row_differing_in_any_compared_column_is_kept() {
    let mut s = session();
    column(&mut s, "A", &["An", "An", "An"]);
    column(&mut s, "B", &["Hà Nội", "Huế", "Hà Nội"]);

    let outcome = dedupe(&mut s, "A1:B3");
    assert!(outcome.is_complete(), "{outcome:?}");
    match &outcome {
        cmd::Outcome::DoneWithText { text, .. } => assert_eq!(text, "1/2"),
        other => panic!("{other:?}"),
    }
    assert_eq!(text_at(&s, "B1"), "Hà Nội");
    assert_eq!(text_at(&s, "B2"), "Huế");
}

/// Naming the columns to compare changes which rows are duplicates, which is the point of the
/// option: the same block deduplicates differently by name than by name-and-city.
#[test]
fn comparing_only_the_named_columns_changes_what_counts_as_a_duplicate() {
    let mut s = session();
    column(&mut s, "A", &["An", "An", "Bình"]);
    column(&mut s, "B", &["Hà Nội", "Huế", "Huế"]);

    let outcome = s
        .execute(
            "data.removeDuplicates",
            ParamValues::new()
                .with("range", ParamValue::Text("A1:B3".into()))
                .with("columns", ParamValue::Text("A".into())),
        )
        .outcome;
    assert!(outcome.is_complete(), "{outcome:?}");
    match &outcome {
        cmd::Outcome::DoneWithText { text, .. } => {
            assert_eq!(text, "1/2", "by name alone the two Ans are one row");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(text_at(&s, "A1"), "An");
    assert_eq!(
        text_at(&s, "B1"),
        "Hà Nội",
        "the kept row keeps the whole of its own row, not just the compared column",
    );
    assert_eq!(text_at(&s, "A2"), "Bình");
}

/// A header row stays where it is and is never compared, or the header itself could be removed
/// as a duplicate of a row below it.
#[test]
fn a_header_row_is_left_where_it_is() {
    let mut s = session();
    column(&mut s, "A", &["Tỉnh", "Hà Nội", "Hà Nội", "Tỉnh"]);

    let outcome = s
        .execute(
            "data.removeDuplicates",
            ParamValues::new()
                .with("range", ParamValue::Text("A1:A4".into()))
                .with("headerRow", ParamValue::Logical(true)),
        )
        .outcome;
    assert!(outcome.is_complete(), "{outcome:?}");

    assert_eq!(text_at(&s, "A1"), "Tỉnh", "the header did not move");
    assert_eq!(text_at(&s, "A2"), "Hà Nội");
    assert_eq!(
        text_at(&s, "A3"),
        "Tỉnh",
        "a data row that repeats the header's text is not the header and stays",
    );
    assert_eq!(read(&s, "A4"), Value::Blank);
}

/// Values of different kinds are not equal. The number 1 and the text `1` look alike in a cell
/// and are different values, and deduplicating them together would lose a row to a type
/// coercion nobody asked for.
#[test]
fn a_number_and_the_text_that_looks_like_it_are_not_duplicates() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A2", "'1");

    let outcome = dedupe(&mut s, "A1:A2");
    match &outcome {
        cmd::Outcome::DoneWithText { text, .. } => assert_eq!(text, "0/2"),
        other => panic!("{other:?}"),
    }
    assert_eq!(read(&s, "A1"), Value::Number(1.0));
    assert_eq!(read(&s, "A2"), Value::text("1"));
}

/// A formula is compared by its result, because that is the value the user sees repeated -- and
/// a formula that moves up has its references shifted, like a row deletion.
#[test]
fn formulas_compare_by_result_and_have_their_references_shifted_when_they_move() {
    let mut s = session();
    column(&mut s, "B", &["5", "5", "9"]);
    put(&mut s, "A1", "=B1");
    put(&mut s, "A2", "=B2");
    put(&mut s, "A3", "=B3");

    // A1 and A2 both show 5, so one of them goes and =B3 moves up into A2.
    let outcome = dedupe(&mut s, "A1:A3");
    assert!(outcome.is_complete(), "{outcome:?}");
    match &outcome {
        cmd::Outcome::DoneWithText { text, .. } => assert_eq!(text, "1/2"),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        formula_at(&s, "A2"),
        "B2",
        "the moved formula follows its row, as a deletion would move it",
    );
    assert!(
        outcome
            .warnings()
            .iter()
            .any(|w| w.message.contains("Formulas in the moved rows")),
        "the limit on formulas outside the block must be stated: {:?}",
        outcome.warnings(),
    );
}

/// Blank cells are a value like any other: a column of blanks is not a column of duplicates to
/// be collapsed into one, but two rows that are blank in the compared column are the same row.
#[test]
fn blanks_are_compared_as_blanks_rather_than_ignored() {
    let mut s = session();
    put(&mut s, "A2", "Huế");
    // A1 and A3 are blank, so they are duplicates of each other.
    put(&mut s, "A4", "Huế");

    let outcome = dedupe(&mut s, "A1:A4");
    match &outcome {
        cmd::Outcome::DoneWithText { text, .. } => {
            assert_eq!(text, "2/2", "one repeated blank and one repeated Huế");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(read(&s, "A1"), Value::Blank);
    assert_eq!(text_at(&s, "A2"), "Huế");
}

/// A column with nothing repeated is reported as already unique, rather than as a removal of
/// nothing: the user ran the command for an answer, and "it was already clean" is the answer.
#[test]
fn a_block_with_nothing_repeated_says_so_and_changes_nothing() {
    let mut s = session();
    column(&mut s, "A", &["Hà Nội", "Huế", "Đà Nẵng"]);

    let outcome = dedupe(&mut s, "A1:A3");
    assert!(outcome.is_complete(), "{outcome:?}");
    assert!(
        outcome
            .warnings()
            .iter()
            .any(|w| w.message.contains("No repeated rows")),
        "{:?}",
        outcome.warnings(),
    );
    assert_eq!(text_at(&s, "A3"), "Đà Nẵng", "nothing moved");
}

/// The command is refused on a block too large to rewrite in one step, before it writes
/// anything.
#[test]
fn a_block_too_large_is_refused_before_anything_is_written() {
    let mut s = session();
    column(&mut s, "A", &["Hà Nội", "Hà Nội"]);

    let outcome = dedupe(&mut s, "A1:Z300000");
    assert!(
        matches!(outcome, cmd::Outcome::FailedWithContext { .. }),
        "{outcome:?}",
    );
    assert_eq!(text_at(&s, "A2"), "Hà Nội", "nothing was written");
}

/// A compared column outside the block is a mistake worth naming, not a column silently
/// ignored: the user would get a deduplication by different columns than they asked for.
#[test]
fn a_compared_column_outside_the_block_is_refused() {
    let mut s = session();
    column(&mut s, "A", &["Hà Nội", "Hà Nội"]);

    let outcome = s
        .execute(
            "data.removeDuplicates",
            ParamValues::new()
                .with("range", ParamValue::Text("A1:A2".into()))
                .with("columns", ParamValue::Text("C".into())),
        )
        .outcome;
    assert!(
        matches!(outcome, cmd::Outcome::Failed { .. }),
        "{outcome:?}"
    );
    assert_eq!(text_at(&s, "A2"), "Hà Nội", "nothing was written");
}
