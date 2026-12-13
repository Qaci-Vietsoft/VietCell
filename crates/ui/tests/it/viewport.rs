//! That one frame reads cells in proportion to what is on screen, not to the sheet.

use crate::support::{harness_over, shell, shell_with};
use vietcell_core::addr::{MAX_COLUMN, MAX_ROW};

#[test]
fn one_frame_reads_cells_in_proportion_to_the_viewport_not_the_sheet() {
    let empty = harness_over(shell());
    let empty_read = empty.state().grid_state().cells_read;
    assert!(
        empty_read > 0,
        "no cell was read at all, so nothing was drawn and this test would prove nothing",
    );

    // A value in the very last cell of the sheet. Nothing about the viewport changed, so nothing
    // about the work of one frame may change either.
    let far = harness_over(shell_with("XFD1048576", "1"));
    let far_read = far.state().grid_state().cells_read;

    assert_eq!(
        far_read, empty_read,
        "a value a million rows below the viewport changed how much one frame reads, so the \
         grid is walking the sheet rather than the window over it",
    );

    // And the absolute scale: whole sheet is MAX_ROW * MAX_COLUMN cells.
    let sheet = u64::from(MAX_ROW) * u64::from(MAX_COLUMN);
    assert!(
        (far_read as u64) * 1_000_000 < sheet,
        "one frame read {far_read} of the sheet's {sheet} cells, which is not a window over it",
    );
}

#[test]
fn arrow_keys_move_the_selection_and_stop_at_the_sheet_edge() {
    use crate::support::active_cell;
    let mut harness = harness_over(shell());
    assert_eq!(
        active_cell(harness.state()).to_a1(),
        "A1",
        "the shell starts on the first cell",
    );

    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    assert_eq!(
        active_cell(harness.state()).to_a1(),
        "A2",
        "pressing an arrow key must move the selection through the command layer",
    );

    harness.key_press(egui::Key::ArrowUp);
    harness.run();
    harness.key_press(egui::Key::ArrowUp);
    harness.run();
    assert_eq!(
        active_cell(harness.state()).to_a1(),
        "A1",
        "at the top edge the selection stops rather than wrapping to the last row",
    );
}

#[test]
fn grid_wrapped_vietnamese_height_matches_print_and_cache_refreshes_after_undo() {
    use egui_kittest::kittest::Queryable;
    use vietcell_engine::{
        Session,
        cmd::{self, ParamValues},
    };
    use vietcell_i18n::Catalogue;
    use vietcell_model::Workbook;
    let mut session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    for (id, values) in [
        ("file.new", vec![]),
        (
            "cell.set",
            vec![
                ("cell", "A1"),
                ("text", "Nguyễn Văn Minh Trường Việt Nam Ấ Ở ệ ỹ"),
            ],
        ),
        ("home.wrapText", vec![]),
    ] {
        let params =
            ParamValues::from_text(session.registry().find(id).unwrap().params, values).unwrap();
        assert!(session.execute(id, params).outcome.is_complete());
    }
    let cat = Catalogue::vietnamese().unwrap();
    let mut h = harness_over(vietcell_ui::Shell::from_session(session, cat.clone()));
    let height = h.state().grid_state().rendered_row_height(1).unwrap();
    assert!(height > 20.0);
    let s = h.state().session();
    let d = s.active_document().unwrap();
    let b = d.content().as_any().downcast_ref::<Workbook>().unwrap();
    let layout = vietcell_engine::printing::paginate(
        b,
        &b.sheets()[0],
        &s.locale().unwrap().locale,
        d.date_system(),
    )
    .unwrap();
    assert!((layout.pages[0].rows[0].size - height * 0.75).abs() < 0.001);
    assert_eq!(
        b.sheets()[0].lines.rows.get(1).size,
        None,
        "auto-height is derived, never a document write"
    );
    if let Ok(folder) = std::env::var("VIETCELL_GRID_FIXTURE") {
        h.snapshot_options(
            "wrapped-vietnamese",
            &egui_kittest::SnapshotOptions::new().output_path(folder),
        );
    }
    let builds = h.state().grid_state().layout_builds;
    h.key_press(egui::Key::ArrowRight);
    h.run();
    h.key_press(egui::Key::ArrowLeft);
    h.run();
    assert_eq!(
        h.state().grid_state().layout_builds,
        builds,
        "selection does not reshape the workbook"
    );
    h.get_by_label(cat.translate("Wrap text")).click();
    h.run();
    assert!(h.state().grid_state().rendered_row_height(1).unwrap() < height);
    h.get_by_label(cat.translate("Undo")).click();
    h.run();
    assert!((h.state().grid_state().rendered_row_height(1).unwrap() - height).abs() < 0.001);
}
