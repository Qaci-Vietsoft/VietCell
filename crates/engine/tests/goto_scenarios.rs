#![cfg(test)]
//! Independent scenario tests for `add-go-to-special`, written from the approved proposal and the
//! `engine/editing-operations` delta only, before any implementation existed.
//!
//! Every go-to call goes through `run`, which first insists the command is registered. Without
//! that guard the two "nothing changes" scenarios would pass today simply because an unknown
//! command fails and leaves the selection alone.
//!
//! Selections are compared as sets of A1 cells, so neither the order of the areas nor whether
//! adjacent cells are merged into one area decides the result.

use std::collections::BTreeSet;
use vietcell_core::addr::CellAddr;
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamKind, ParamValue, ParamValues},
    session::Selection,
};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;

fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().expect("registry")).expect("session");
    assert!(
        s.execute("file.new", ParamValues::new())
            .outcome
            .is_complete()
    );
    s
}

/// Run a command from `name=value` text, the way automation does, so the test does not depend on
/// whether a parameter is declared as text or as a choice.
fn run(s: &mut Session, id: &str, pairs: &[(&str, &str)]) -> CommandOutcome {
    let Some(spec) = s.registry().find(id) else {
        panic!("{id} is not registered yet, so this scenario cannot run");
    };
    let params = ParamValues::from_text(spec.params, pairs.iter().copied())
        .unwrap_or_else(|e| panic!("{id} {pairs:?} was refused before running: {e}"));
    s.execute(id, params)
}

/// Run a setup command and insist it completed, so a red test is red at the go-to step only.
fn setup(s: &mut Session, id: &str, pairs: &[(&str, &str)]) {
    let outcome = run(s, id, pairs);
    assert!(
        outcome.outcome.is_complete(),
        "setup step {id} {pairs:?} failed: {:?}",
        outcome.outcome
    );
}

fn put(s: &mut Session, address: &str, text: &str) {
    let outcome = s.execute(
        "cell.set",
        ParamValues::new()
            .with(
                "cell",
                ParamValue::Cell(address.parse().expect("a cell address")),
            )
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(
        outcome.outcome.is_complete(),
        "{address} = {text}: {outcome:?}"
    );
}

fn select(s: &mut Session, cell: &str, range: &str) {
    setup(s, "selection.set", &[("cell", cell), ("range", range)]);
}

fn selection(s: &Session) -> Selection {
    s.active_document()
        .expect("an open workbook")
        .selection()
        .clone()
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .and_then(|d| d.content().as_any().downcast_ref::<Workbook>())
        .expect("a workbook")
}

/// Every cell the selection covers, as A1 text. A selection with no areas is its active cell.
fn selected_cells(selection: &Selection) -> BTreeSet<String> {
    if selection.areas.is_empty() {
        return BTreeSet::from([selection.active_cell.to_a1()]);
    }
    let mut cells = BTreeSet::new();
    for area in &selection.areas {
        assert!(
            area.cell_count() <= 100_000,
            "{} covers far more cells than any scenario here could select",
            area.to_a1()
        );
        for row in area.top_row()..=area.bottom_row() {
            for column in area.left_column()..=area.right_column() {
                cells.insert(CellAddr::new(row, column).expect("inside the grid").to_a1());
            }
        }
    }
    cells
}

fn cells(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|c| (*c).to_owned()).collect()
}

fn range_cells(range: &str) -> BTreeSet<String> {
    let area = range.parse().expect("a range");
    let mut selection = Selection::new("", CellAddr::new(1, 1).expect("A1"));
    selection.areas = vec![area];
    selected_cells(&selection)
}

/// The parameter of `edit.goTo` that takes the target the user types. Assumed to be called
/// `reference`; failing that, the command's only text parameter, or its only required one. Read
/// from the registry so the scenarios do not hinge on the exact name.
fn goto_target(s: &Session) -> &'static str {
    let Some(spec) = s.registry().find("edit.goTo") else {
        panic!("edit.goTo is not registered yet, so this scenario cannot run");
    };
    if let Some(p) = spec.params.iter().find(|p| p.name == "reference") {
        return p.name;
    }
    let text: Vec<_> = spec
        .params
        .iter()
        .filter(|p| p.kind == ParamKind::Text)
        .collect();
    if let [only] = text.as_slice() {
        return only.name;
    }
    let required: Vec<_> = spec.params.iter().filter(|p| p.default.is_none()).collect();
    match required.as_slice() {
        [only] => only.name,
        _ => panic!(
            "edit.goTo has no single target parameter: {:?}",
            spec.params.iter().map(|p| p.name).collect::<Vec<_>>()
        ),
    }
}

fn go_to(s: &mut Session, target: &str) -> CommandOutcome {
    let name = goto_target(s);
    run(s, "edit.goTo", &[(name, target)])
}

fn go_to_special(s: &mut Session, kind: &str) -> CommandOutcome {
    run(s, "edit.goToSpecial", &[("kind", kind)])
}

/// The active cell lies inside one of the selected areas, as `selection.set` already insists.
fn active_cell_is_selected(selection: &Selection) {
    assert!(
        selected_cells(selection).contains(&selection.active_cell.to_a1()),
        "the active cell {} is outside the selected areas {:?}",
        selection.active_cell.to_a1(),
        selection.areas
    );
}

/// A refusal or a "nothing found" must be reported, not completed silently.
fn reported(outcome: &CommandOutcome) {
    let vi = Catalogue::vietnamese().expect("catalogue");
    let formatted = outcome.format(&vi);
    assert!(
        !matches!(outcome.outcome, cmd::Outcome::Done),
        "the command finished with a plain Done, so the user is told nothing: {:?}",
        outcome.outcome
    );
    assert!(
        !formatted.text.trim().is_empty(),
        "the command reported an empty message: {formatted:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// Requirement: Đi tới một ô, vùng hoặc tên vùng
// ---------------------------------------------------------------------------------------------

/// Scenario: Đi tới tên vùng trên trang tính khác (engine half; Ctrl+G is in the UI suite).
#[test]
fn scenario_go_to_a_name_on_another_sheet_activates_that_sheet_and_selects_the_range() {
    let mut s = session();
    setup(
        &mut s,
        "sheet.rename",
        &[("sheet", "Trang 1"), ("name", "Dữ liệu")],
    );
    setup(&mut s, "sheet.add", &[("name", "Tổng hợp")]);
    setup(&mut s, "sheet.activate", &[("sheet", "Dữ liệu")]);
    setup(
        &mut s,
        "formula.defineName",
        &[
            ("name", "DoanhThu"),
            ("definition", "='Tổng hợp'!$B$2:$B$13"),
        ],
    );
    assert_eq!(selection(&s).sheet, "Dữ liệu");

    let outcome = go_to(&mut s, "DoanhThu");
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
    let after = selection(&s);
    assert_eq!(
        after.sheet, "Tổng hợp",
        "the name's sheet must be activated"
    );
    assert_eq!(selected_cells(&after), range_cells("B2:B13"));
    active_cell_is_selected(&after);
}

/// Scenario: Đi tới ô bằng F5 (engine half; F5 and scrolling are in the UI suite).
#[test]
fn scenario_go_to_a_cell_makes_it_the_active_cell() {
    let mut s = session();
    let outcome = go_to(&mut s, "X200");
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
    let after = selection(&s);
    assert_eq!(after.active_cell.to_a1(), "X200");
    assert_eq!(selected_cells(&after), cells(&["X200"]));
}

/// Requirement text: a range qualified with its sheet name activates that sheet.
#[test]
fn requirement_go_to_a_sheet_qualified_range_activates_the_sheet() {
    let mut s = session();
    setup(&mut s, "sheet.add", &[("name", "Tổng hợp")]);
    setup(&mut s, "sheet.activate", &[("sheet", "Trang 1")]);

    let outcome = go_to(&mut s, "'Tổng hợp'!C3:D4");
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
    let after = selection(&s);
    assert_eq!(after.sheet, "Tổng hợp");
    assert_eq!(selected_cells(&after), range_cells("C3:D4"));
    active_cell_is_selected(&after);
}

/// Scenario: Đích không tồn tại.
#[test]
fn scenario_go_to_an_unknown_name_is_refused_and_keeps_the_selection() {
    let mut s = session();
    put(&mut s, "A1", "1");
    select(&mut s, "B2", "B2:C3");
    let before = selection(&s);
    let content = book(&s).clone();

    let outcome = go_to(&mut s, "KhongCo");
    assert!(
        !outcome.outcome.is_complete(),
        "an undefined name must be refused: {:?}",
        outcome.outcome
    );
    reported(&outcome);
    assert_eq!(selection(&s), before, "the selection must not move");
    assert_eq!(book(&s), &content, "the workbook must not change");
}

// ---------------------------------------------------------------------------------------------
// Requirement: Đi tới mục đặc biệt chọn các ô theo loại
// ---------------------------------------------------------------------------------------------

/// Scenario: Chọn mọi ô trống trong bảng. D6 holds data outside the selection, so the used range
/// has blanks the command must not pick.
#[test]
fn scenario_blanks_inside_the_selection_select_exactly_a3_and_b2() {
    let mut s = session();
    for (address, text) in [
        ("A1", "Họ tên"),
        ("B1", "Điểm"),
        ("A2", "An"),
        ("B3", "7"),
        ("A4", "Bình"),
        ("B4", "8"),
        ("D6", "ngoài bảng"),
    ] {
        put(&mut s, address, text);
    }
    select(&mut s, "A1", "A1:B4");

    let outcome = go_to_special(&mut s, "blanks");
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
    let after = selection(&s);
    assert_eq!(selected_cells(&after), cells(&["A3", "B2"]));
    active_cell_is_selected(&after);
}

/// Scenario: Chọn ô công thức trên cả trang tính. The selection is one cell, so the search covers
/// the used range; A1 and E12 are constants outside the C5:D9 box.
#[test]
fn scenario_formulas_from_a_single_cell_selection_search_the_used_range() {
    let mut s = session();
    for (address, text) in [
        ("A1", "10"),
        ("B2", "Hà Nội"),
        ("C5", "=A1*2"),
        ("D9", "=SUM(A1;5)"),
        ("D6", "3"),
        ("E12", "cuối"),
    ] {
        put(&mut s, address, text);
    }
    select(&mut s, "A1", "");

    let outcome = go_to_special(&mut s, "formulas");
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
    let after = selection(&s);
    assert_eq!(selected_cells(&after), cells(&["C5", "D9"]));
    active_cell_is_selected(&after);
}

/// Scenario: Không có ô nào khớp.
#[test]
fn scenario_no_error_cells_keeps_the_selection_and_reports_nothing_found() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A2", "hai");
    put(&mut s, "A3", "3");
    select(&mut s, "A1", "A1:A3");
    let before = selection(&s);
    let content = book(&s).clone();

    let outcome = go_to_special(&mut s, "errors");
    reported(&outcome);
    assert_eq!(selection(&s), before, "the selection must not move");
    assert_eq!(book(&s), &content, "the workbook must not change");
}

/// Scenario: Ô cuối cùng đã dùng. The farthest row (40) and the farthest column (F) hold data in
/// different cells, so F40 itself is empty: the last cell is where they meet.
#[test]
fn scenario_last_cell_is_the_farthest_used_row_and_column() {
    let mut s = session();
    put(&mut s, "A1", "đầu");
    put(&mut s, "B40", "hàng cuối");
    put(&mut s, "F3", "cột cuối");
    select(&mut s, "A1", "");

    let outcome = go_to_special(&mut s, "lastCell");
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
    assert_eq!(selection(&s).active_cell.to_a1(), "F40");
}

/// Requirement text: constants are the non-empty cells without a formula.
#[test]
fn requirement_constants_select_values_but_not_formulas_or_blanks() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A2", "=A1+1");
    put(&mut s, "B1", "chữ");
    put(&mut s, "B3", "5");
    select(&mut s, "A1", "A1:B3");

    let outcome = go_to_special(&mut s, "constants");
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
    let after = selection(&s);
    assert_eq!(selected_cells(&after), cells(&["A1", "B1", "B3"]));
    active_cell_is_selected(&after);
}

/// Requirement text: error cells are selected, whether typed or produced by a formula.
#[test]
fn requirement_errors_select_cells_holding_an_error() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "A2", "=1/0");
    put(&mut s, "A3", "3");
    put(&mut s, "B2", "=A1+1");
    select(&mut s, "A1", "A1:B3");

    let outcome = go_to_special(&mut s, "errors");
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
    assert_eq!(selected_cells(&selection(&s)), cells(&["A2"]));
}

/// Requirement text: cells carrying a note are selected.
#[test]
fn requirement_notes_select_cells_carrying_a_note() {
    let mut s = session();
    // E6 holds data so both noted cells lie inside the range the sheet already uses.
    put(&mut s, "A1", "1");
    put(&mut s, "E6", "2");
    select(&mut s, "B2", "");
    setup(&mut s, "insert.note", &[("text", "kiểm tra lại")]);
    select(&mut s, "D5", "");
    setup(&mut s, "insert.note", &[("text", "nguồn số liệu")]);
    select(&mut s, "A1", "");

    let outcome = go_to_special(&mut s, "notes");
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
    assert_eq!(selected_cells(&selection(&s)), cells(&["B2", "D5"]));
}

/// Requirement text: the current region is the block of data around the active cell, bounded by
/// empty rows and columns; a separate block is not included.
#[test]
fn requirement_current_region_selects_the_data_block_around_the_active_cell() {
    let mut s = session();
    for (address, text) in [
        ("B2", "Tên"),
        ("C2", "Số"),
        ("B3", "An"),
        ("C3", "1"),
        ("B4", "Bình"),
        ("C4", "2"),
        ("F8", "khối khác"),
    ] {
        put(&mut s, address, text);
    }
    select(&mut s, "C3", "");

    let outcome = go_to_special(&mut s, "currentRegion");
    assert!(outcome.outcome.is_complete(), "{:?}", outcome.outcome);
    let after = selection(&s);
    assert_eq!(selected_cells(&after), range_cells("B2:C4"));
    active_cell_is_selected(&after);
}
