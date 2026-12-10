//! The same sequence through the command line and through the interface, compared cell by cell.

use egui_kittest::Harness;
use vietcell_core::addr::CellAddr;
use vietcell_model::Workbook;
use vietcell_ui::Shell;

/// The sequence, written once so neither side can quietly do something the other does not:
/// write a value, undo it, redo it.
const TEXT: &str = "1.234,5";

/// The workbook a session is holding.
fn workbook(session: &vietcell_engine::Session) -> Workbook {
    let document = match session.active_document() {
        Some(document) => document,
        None => unreachable!("both paths open a document"),
    };
    match document.content().as_any().downcast_ref::<Workbook>() {
        Some(book) => book.clone(),
        None => unreachable!("the active document holds a workbook"),
    }
}

/// Run the sequence through the command line's own code, with no interface anywhere.
fn headless() -> Workbook {
    let (mut session, catalogue) = match vietcell_cli::open() {
        Ok(pair) => pair,
        Err(e) => unreachable!("the headless session must open: {e}"),
    };
    let script = format!("cell.set cell=A1 text={TEXT}\nhistory.undo\nhistory.redo\n");
    let reported = match vietcell_cli::script(&mut session, &catalogue, &script) {
        Ok(reported) => reported,
        Err(e) => unreachable!("the script must run: {e}"),
    };
    assert_eq!(reported.len(), 3, "three commands, three outcomes");
    for one in &reported {
        assert!(
            one.outcome.is_complete(),
            "every step must complete, or the comparison is between two broken documents: {:?}",
            one.outcome,
        );
    }
    workbook(&session)
}

/// Run the same sequence by typing into the interface.
fn through_the_interface() -> Workbook {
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
        match Shell::new(&egui::Context::default()) {
            Ok(shell) => shell,
            Err(e) => unreachable!("the shell must open: {e}"),
        },
    );
    harness.set_size(egui::vec2(1000.0, 700.0));
    harness.run();

    harness.event(egui::Event::Text(TEXT.to_owned()));
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Y);
    harness.run();

    workbook(harness.state().session())
}

#[test]
fn the_command_line_and_the_interface_produce_the_same_document() {
    let headless = headless();
    let interface = through_the_interface();

    // Cell by cell, so a failure says which cell rather than only that something differs.
    let used = headless
        .sheets()
        .first()
        .and_then(|sheet| sheet.cells.used_range());
    let other = interface
        .sheets()
        .first()
        .and_then(|sheet| sheet.cells.used_range());
    assert_eq!(
        used, other,
        "the two documents do not even cover the same cells",
    );
    let Some(used) = used else {
        unreachable!("the sequence writes a cell, so something must be used");
    };

    let mut compared = 0usize;
    for row in used.top..=used.bottom {
        for column in used.left..=used.right {
            let Ok(address) = CellAddr::new(row, column) else {
                continue;
            };
            let (Some(first), Some(second)) =
                (headless.sheets().first(), interface.sheets().first())
            else {
                unreachable!("both documents have a sheet");
            };
            assert_eq!(
                first.cells.get(address).cached_value(),
                second.cells.get(address).cached_value(),
                "{} differs between the headless path and the interface",
                address.to_a1(),
            );
            compared += 1;
        }
    }
    assert!(
        compared > 0,
        "no cell was compared, so this test would pass on two empty documents",
    );

    // And the whole document, which catches anything outside the used range.
    assert_eq!(
        headless, interface,
        "the documents differ somewhere outside the cells that were compared",
    );
}
