#![cfg(test)]
//! Independent QA scenario tests for `add-autofit-rows-columns`, written from the approved
//! proposal and `ui/grid-view` delta only, before implementation.
//!
//! These drive the command layer with no display. A headless command has no rendered text
//! width, so each assertion states only what the scenario states: the column ends up wider than
//! the standard width, the command reports success, the documented maximum bounds the result and
//! one undo restores the previous width.

use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues, axis_format::MAX_COLUMN_SIZE},
};
use vietcell_model::{Workbook, sheet::Sheet};

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    run_ok(&mut s, "file.new", ParamValues::new());
    s
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} must succeed: {o:?}");
}

fn put(s: &mut Session, address: &str, text: &str) {
    let cell = match address.parse() {
        Ok(cell) => cell,
        Err(e) => unreachable!("`{address}` must parse: {e}"),
    };
    run_ok(
        s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell))
            .with("text", ParamValue::Text(text.into())),
    );
}

fn sized(s: &mut Session, id: &str, range: &str, size: &str) {
    run_ok(
        s,
        id,
        ParamValues::new()
            .with("range", ParamValue::Text(range.into()))
            .with("size", ParamValue::Text(size.into())),
    );
}

fn autofit(range: &str) -> ParamValues {
    ParamValues::new()
        .with("range", ParamValue::Text(range.into()))
        .with("autofit", ParamValue::Logical(true))
}

fn sheet(s: &Session) -> &Sheet {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    let book: &Workbook = match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be a Workbook"),
    };
    match book.sheets().first() {
        Some(sheet) => sheet,
        None => unreachable!("workbook must have a sheet"),
    }
}

/// Scenario "Vừa khít từ dòng lệnh".
#[test]
fn column_format_autofit_from_the_command_line_widens_beyond_standard_and_succeeds() {
    let mut s = session();
    put(&mut s, "A1", "Nguyễn Thị Minh Khai");
    let standard = sheet(&s).lines.default_col_width;
    assert_eq!(
        sheet(&s).lines.col_width(1),
        standard,
        "precondition: column A starts at the standard width"
    );

    let o = s.execute("column.format", autofit("A:A"));
    assert!(
        o.outcome.is_complete(),
        "`column.format range=A:A autofit=true` must report success: {o:?}"
    );
    assert!(
        sheet(&s).lines.col_width(1) > standard,
        "column A must end wider than the standard width {standard}, got {}",
        sheet(&s).lines.col_width(1)
    );
}

/// Scenario "Văn bản cực dài bị giới hạn", reached through the command entry point.
#[test]
fn column_format_autofit_of_5000_characters_is_clamped_to_the_documented_maximum() {
    let mut s = session();
    put(&mut s, "E1", &"Đ".repeat(5000));

    let o = s.execute("column.format", autofit("E:E"));
    assert!(
        o.outcome.is_complete(),
        "autofitting a 5000-character column must not report an error: {o:?}"
    );
    assert_eq!(
        sheet(&s).lines.col_width(5),
        MAX_COLUMN_SIZE,
        "column E must be exactly the maximum allowed column width"
    );
}

/// Scenario "Hoàn tác vừa khít", at command level: one autofit is one undo step.
#[test]
fn one_undo_restores_the_width_before_a_command_autofit() {
    let mut s = session();
    put(&mut s, "A1", "Nguyễn Thị Minh Khai");
    sized(&mut s, "column.format", "A:A", "100");
    assert_eq!(sheet(&s).lines.col_width(1), 100.0, "precondition");

    run_ok(&mut s, "column.format", autofit("A:A"));
    assert_ne!(
        sheet(&s).lines.col_width(1),
        100.0,
        "autofit must change the width, or the undo check below proves nothing"
    );

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(
        sheet(&s).lines.col_width(1),
        100.0,
        "one undo must restore the width column A had before the autofit"
    );
}

/// Requirement "Tự động vừa khít có lối vào từ ribbon và lệnh": `row.format` also accepts
/// `autofit`. No scenario names rows at command level; this covers the requirement text.
#[test]
fn row_format_accepts_autofit_and_fits_a_wrapped_multi_line_row() {
    let mut s = session();
    put(&mut s, "A1", "Ở đầu\nẶp lại\nỞ cuối");
    run_ok(&mut s, "home.wrapText", ParamValues::new());
    let standard = sheet(&s).lines.default_row_height;
    sized(&mut s, "row.format", "1:1", &standard.to_string());

    let o = s.execute("row.format", autofit("1:1"));
    assert!(
        o.outcome.is_complete(),
        "`row.format range=1:1 autofit=true` must report success: {o:?}"
    );
    // A row with no stored size uses automatic content sizing (docs/axis-formatting.md), so
    // either a stored height above the standard or a return to automatic sizing is a fit.
    let row = sheet(&s).lines.rows.get(1);
    assert!(
        row.size.is_none() || sheet(&s).lines.row_height(1) > standard,
        "three wrapped lines need more than one standard row height {standard}; the row kept a \
         fixed {:?}",
        row.size
    );
}
