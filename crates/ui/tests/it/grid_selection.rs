//! Clicking a column or row header selects the whole column or row, the same gesture Excel
//! and Google Sheets use.

use crate::support::harness;
use egui_kittest::kittest::Queryable;
use vietcell_core::addr::{MAX_COLUMN, MAX_ROW, RangeAddr};
use vietcell_i18n::Catalogue;

fn label(key_with_args: &str) -> String {
    // The header labels carry a placeholder already filled in by the caller ("Column B"), so
    // this just needs the Vietnamese word order, not a translation lookup by key.
    key_with_args.to_owned()
}

fn selection_areas(h: &egui_kittest::Harness<'static, vietcell_ui::Shell>) -> Vec<RangeAddr> {
    h.state()
        .session()
        .active_document()
        .unwrap()
        .selection()
        .areas
        .clone()
}

#[test]
fn clicking_a_column_header_selects_the_whole_column() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::ColumnHeader, &label("Cột B"))
        .click();
    h.run();
    let areas = selection_areas(&h);
    assert_eq!(
        areas.len(),
        1,
        "clicking a column header must select exactly one area: {areas:?}"
    );
    let area = areas[0];
    assert_eq!(area.left_column(), 2, "column B is column 2");
    assert_eq!(area.right_column(), 2);
    assert_eq!(area.top_row(), 1);
    assert_eq!(area.bottom_row(), MAX_ROW);
}

#[test]
fn clicking_a_row_header_selects_the_whole_row() {
    let mut h = harness();
    h.get_by_role_and_label(egui::Role::RowHeader, &label("Hàng 3"))
        .click();
    h.run();
    let areas = selection_areas(&h);
    assert_eq!(
        areas.len(),
        1,
        "clicking a row header must select exactly one area: {areas:?}"
    );
    let area = areas[0];
    assert_eq!(area.top_row(), 3);
    assert_eq!(area.bottom_row(), 3);
    assert_eq!(area.left_column(), 1);
    assert_eq!(area.right_column(), MAX_COLUMN);
}

#[allow(dead_code)]
fn vi_catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(c) => c,
        Err(e) => unreachable!("vietnamese catalogue must load: {e}"),
    }
}
