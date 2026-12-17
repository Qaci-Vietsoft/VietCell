//! Independent scenario test for `add-go-to-special`: "Chạy từ tự động hóa".
//!
//! Written from the approved proposal and delta only, before any implementation existed. The
//! script runs through the command line's own code (`vietcell_cli::open` and `script`), the same
//! path `vietcell-cli script` takes.

use std::collections::BTreeSet;
use vietcell_cli::output::{self, Form};
use vietcell_core::addr::CellAddr;
use vietcell_engine::session::Selection;

/// Every cell a selection covers, as A1 text.
fn selected_cells(selection: &Selection) -> BTreeSet<String> {
    if selection.areas.is_empty() {
        return BTreeSet::from([selection.active_cell.to_a1()]);
    }
    let mut cells = BTreeSet::new();
    for area in &selection.areas {
        assert!(area.cell_count() <= 100_000, "{}", area.to_a1());
        for row in area.top_row()..=area.bottom_row() {
            for column in area.left_column()..=area.right_column() {
                if let Ok(cell) = CellAddr::new(row, column) {
                    cells.insert(cell.to_a1());
                }
            }
        }
    }
    cells
}

/// The A1 cell addresses a text mentions, so "A3" inside a longer word does not count.
fn mentioned_cells(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| word.parse::<CellAddr>().is_ok())
        .map(str::to_owned)
        .collect()
}

/// Scenario: Chạy từ tự động hóa.
#[test]
fn scenario_automation_go_to_special_blanks_reports_the_selected_areas() {
    let (mut session, catalogue) = match vietcell_cli::open() {
        Ok(pair) => pair,
        Err(e) => panic!("the headless session must open: {e}"),
    };
    let setup = "cell.set cell=A1 text=\"Họ tên\"\n\
                 cell.set cell=B1 text=\"Điểm\"\n\
                 cell.set cell=A2 text=An\n\
                 cell.set cell=B3 text=7\n\
                 cell.set cell=A4 text=\"Bình\"\n\
                 cell.set cell=B4 text=8\n\
                 selection.set cell=A1 range=A1:B4\n";
    let done = match vietcell_cli::script(&mut session, &catalogue, setup) {
        Ok(done) => done,
        Err(e) => panic!("the setup script must run: {e}"),
    };
    assert!(
        done.iter().all(|one| one.outcome.is_complete()),
        "every setup step must complete: {done:?}"
    );

    let reported =
        match vietcell_cli::script(&mut session, &catalogue, "edit.goToSpecial kind=blanks\n") {
            Ok(reported) => reported,
            Err(e) => panic!("automation could not run edit.goToSpecial kind=blanks: {e}"),
        };
    assert_eq!(reported.len(), 1, "one command, one outcome");
    let one = &reported[0];
    assert!(one.outcome.is_complete(), "{:?}", one.outcome);

    // What the interface would now show: the session's own selection.
    let selection = session
        .active_document()
        .map(|d| d.selection().clone())
        .expect("a workbook is open");
    let expected: BTreeSet<String> = ["A3", "B2"].into_iter().map(str::to_owned).collect();
    assert_eq!(selected_cells(&selection), expected);

    // The returned result lists the selected areas, in both the human and the machine form.
    for form in [Form::Human, Form::Machine] {
        let text = output::outcome(one, &catalogue, form);
        assert_eq!(
            mentioned_cells(&text),
            expected,
            "the {form:?} result must name exactly the selected cells: {text}"
        );
    }
}
