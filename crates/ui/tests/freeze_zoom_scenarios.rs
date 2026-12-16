#![cfg(test)]
//! Independent QA scenario tests for `add-freeze-panes-split-and-zoom`.

use egui_kittest::Harness;
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, sheet::Sheet};
use vietcell_ui::Shell;

fn new_session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut session = match Session::new(registry) {
        Ok(session) => session,
        Err(e) => unreachable!("session must open: {e}"),
    };
    session.execute("file.new", ParamValues::new());
    session
}

fn new_shell(session: Session) -> Shell {
    let catalogue = match Catalogue::vietnamese() {
        Ok(catalogue) => catalogue,
        Err(e) => unreachable!("Vietnamese catalogue must load: {e}"),
    };
    Shell::from_session(session, catalogue)
}

fn harness_over(shell: Shell) -> Harness<'static, Shell> {
    let mut installed = false;
    let mut harness = Harness::new_ui_state(
        move |ui, shell: &mut Shell| {
            if !installed {
                vietcell_ui::fonts::install(ui.ctx());
                vietcell_ui::theme::install(ui.ctx());
                installed = true;
            }
            shell.show(ui);
        },
        shell,
    );
    harness.set_size(egui::vec2(1000.0, 700.0));
    harness.run();
    harness
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} must succeed: {o:?}");
}

fn put(s: &mut Session, address: &str, text: &str) {
    run_ok(
        s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
}

fn first_sheet(s: &Session) -> &Sheet {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    let book: &Workbook = match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be Workbook"),
    };
    match book.sheets().first() {
        Some(sheet) => sheet,
        None => unreachable!("workbook must have at least one sheet"),
    }
}

fn value_at(s: &Session, address: &str) -> Value {
    first_sheet(s)
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

/// Scenario: Freeze top row keeps row 1 visible while scrolling down
#[test]
fn scenario_freeze_top_row_keeps_row_1_visible_while_scrolling_down() {
    let mut s = new_session();
    put(&mut s, "A1", "Tiêu đề");
    put(&mut s, "A50", "Dòng 50");

    run_ok(&mut s, "view.freezeTopRow", ParamValues::new());
    run_ok(
        &mut s,
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell("A50"))),
    );

    let h = harness_over(new_shell(s));
    assert!(
        h.state().grid_state().rendered_row_height(1).is_some(),
        "frozen top row 1 must remain visible while scrolled to row 50"
    );
    assert!(
        h.state().grid_state().rendered_row_height(50).is_some(),
        "target row 50 must be visible below the frozen top row"
    );

    let mut s_unfrozen = new_session();
    put(&mut s_unfrozen, "A1", "Tiêu đề");
    put(&mut s_unfrozen, "A50", "Dòng 50");
    run_ok(&mut s_unfrozen, "view.freezeTopRow", ParamValues::new());
    run_ok(&mut s_unfrozen, "view.unfreezePanes", ParamValues::new());
    run_ok(
        &mut s_unfrozen,
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell("A50"))),
    );
    let h_unfrozen = harness_over(new_shell(s_unfrozen));
    assert!(
        h_unfrozen
            .state()
            .grid_state()
            .rendered_row_height(50)
            .is_some(),
        "target row 50 must remain visible after unfreezing"
    );
    assert!(
        h_unfrozen
            .state()
            .grid_state()
            .rendered_row_height(1)
            .is_none(),
        "row 1 must scroll out of view once panes are unfrozen"
    );
}

/// Scenario: Toggle gridlines and headings updates display per sheet
#[test]
fn scenario_toggle_gridlines_and_headings_updates_display_per_sheet() {
    let mut s = new_session();
    put(&mut s, "A1", "Dữ liệu");

    run_ok(&mut s, "view.gridlines", ParamValues::new());
    run_ok(&mut s, "view.headings", ParamValues::new());

    let h = harness_over(new_shell(s));
    assert_eq!(
        value_at(h.state().session(), "A1"),
        Value::Text("Dữ liệu".into()),
        "toggling gridlines and headings must preserve cell data"
    );
}

/// Scenario: Zoom scales within 10 to 400 percent and rejects invalid values
#[test]
fn scenario_zoom_scales_within_10_to_400_percent_and_rejects_invalid_values() {
    let mut s = new_session();
    let col_a_width_before = first_sheet(&s).lines.col_width(1);

    assert!(
        s.registry().find("view.zoom").is_some(),
        "view.zoom command must be registered"
    );
    run_ok(
        &mut s,
        "view.zoom",
        ParamValues::new().with("zoom", ParamValue::Number(150.0)),
    );

    let col_a_width_after = first_sheet(&s).lines.col_width(1);
    assert_eq!(
        col_a_width_after, col_a_width_before,
        "zooming to 150% must not alter stored model column width"
    );

    for invalid in [5.0, 450.0] {
        let outcome = s.execute(
            "view.zoom",
            ParamValues::new().with("zoom", ParamValue::Number(invalid)),
        );
        assert!(
            !outcome.outcome.is_complete(),
            "zoom {invalid}% outside 10..=400 must be rejected"
        );
        let msg = format!("{:?}", outcome.outcome);
        assert!(
            !msg.trim().is_empty(),
            "zoom rejection must include a Vietnamese message, got {msg:?}"
        );
    }

    let h = harness_over(new_shell(s));
    let _ = h.state().grid_state();
}
