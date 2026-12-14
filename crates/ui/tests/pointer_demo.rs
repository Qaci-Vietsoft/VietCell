//! Independent scenarios derived from the approved add-grid-pointer-controls delta.
//! Fixtures use registered commands; every gesture uses ordinary egui pointer/key events.

#[path = "it/support/mod.rs"]
#[allow(dead_code)]
mod support;

use egui::{CursorIcon, Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2};
use egui_kittest::{Harness, kittest::Queryable};
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, cells::CellContent};
use vietcell_ui::Shell;

type Ui = Harness<'static, Shell>;

fn execute(session: &mut Session, id: &str, pairs: &[(&str, &str)]) {
    let spec = session
        .registry()
        .find(id)
        .expect("registered fixture command");
    let params = ParamValues::from_text(&spec.params, pairs.iter().copied())
        .unwrap_or_else(|error| panic!("fixture {id}: {error:?}; schema={:?}", spec.params));
    let outcome = session.execute(id, params);
    assert!(outcome.outcome.is_complete(), "fixture {id}: {outcome:?}");
}

fn fixture(cells: &[(&str, &str)], selection: &str, bold: bool) -> Ui {
    let mut session =
        Session::new(cmd::workbook::registry().expect("workbook registry")).expect("session");
    execute(&mut session, "file.new", &[]);
    for &(address, text) in cells {
        execute(
            &mut session,
            "cell.set",
            &[("cell", address), ("text", text)],
        );
    }
    let active = selection.split(':').next().expect("selection start");
    execute(
        &mut session,
        "selection.set",
        &[("cell", active), ("range", selection)],
    );
    if bold {
        execute(&mut session, "home.bold", &[]);
    }
    support::harness_over(Shell::from_session(
        session,
        Catalogue::vietnamese().expect("Vietnamese"),
    ))
}

fn book(harness: &Ui) -> &Workbook {
    harness
        .state()
        .session()
        .active_document()
        .expect("document")
        .content()
        .as_any()
        .downcast_ref()
        .expect("workbook")
}

fn undo_len(harness: &Ui) -> usize {
    harness
        .state()
        .session()
        .active_document()
        .expect("document")
        .history()
        .undo_len()
}

fn formula(harness: &Ui, address: &str) -> String {
    match &book(harness).sheets()[0]
        .cells
        .get(address.parse().expect("address"))
        .content
    {
        CellContent::Formula { source, .. } => source.trim_start_matches('=').to_owned(),
        other => panic!("{address} must hold a formula, got {other:?}"),
    }
}

fn value(harness: &Ui, address: &str) -> Value {
    support::value_at(harness.state(), address)
}

fn cell_rect(harness: &Ui, address: &str) -> Rect {
    harness
        .get_by_role_and_label(egui::accesskit::Role::Cell, &format!("Ô {address}"))
        .rect()
}

fn last_visible_b_row(harness: &Ui) -> u32 {
    use egui_kittest::kittest::NodeT;
    harness
        .query_all_by_role(egui::accesskit::Role::Cell)
        .filter_map(|node| {
            node.accesskit_node()
                .label()?
                .strip_prefix("Ô B")?
                .parse::<u32>()
                .ok()
        })
        .max()
        .expect("visible B cells")
}

fn point(harness: &mut Ui, position: Pos2) {
    harness.event(Event::PointerMoved(position));
    harness.step();
}

fn button(harness: &mut Ui, position: Pos2, pressed: bool) {
    harness.event(Event::PointerButton {
        pos: position,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::default(),
    });
    harness.step();
}

fn drag_start(harness: &mut Ui, from: Pos2, to: Pos2) {
    point(harness, from);
    button(harness, from, true);
    point(harness, to);
    // A held pointer is observed over a second frame, as in an ordinary desktop drag.
    harness.step();
}

fn drag(harness: &mut Ui, from: Pos2, to: Pos2) {
    drag_start(harness, from, to);
    button(harness, to, false);
    harness.run();
}

fn fill_corner(harness: &Ui, rightmost_source_cell: &str) -> Pos2 {
    cell_rect(harness, rightmost_source_cell).right_bottom()
}

fn undo(harness: &mut Ui) {
    // Native Windows input sets both ctrl and the logical command modifier.
    harness.key_press_modifiers(
        Modifiers {
            ctrl: true,
            command: true,
            ..Modifiers::default()
        },
        Key::Z,
    );
    harness.run();
}

#[test]
fn column_resize_previews_then_commits_one_undo_preserving_vietnamese_and_selection() {
    let mut ui = fixture(&[("A1", "Bảng tính Việt Nam")], "B2", false);
    let selection = ui
        .state()
        .session()
        .active_document()
        .unwrap()
        .selection()
        .clone();
    let before = book(&ui).sheets()[0].lines.col_width(1);
    let history = undo_len(&ui);
    let a1 = cell_rect(&ui, "A1");
    let from = pos2(a1.right(), a1.top() - 10.0);
    let to = from + egui::vec2(40.0, 0.0);
    point(&mut ui, from);
    assert_eq!(
        ui.output().platform_output.cursor_icon,
        CursorIcon::ResizeHorizontal,
        "column header boundary advertises resizing"
    );
    drag_start(&mut ui, from, to);
    assert_eq!(
        book(&ui).sheets()[0].lines.col_width(1),
        before,
        "preview does not resize workbook"
    );
    assert_eq!(undo_len(&ui), history, "preview adds no undo step");
    button(&mut ui, to, false);
    ui.run();
    assert_eq!(book(&ui).sheets()[0].lines.col_width(1), before + 40.0);
    assert_eq!(undo_len(&ui), history + 1);
    assert_eq!(value(&ui, "A1"), Value::text("Bảng tính Việt Nam"));
    assert_eq!(
        ui.state().session().active_document().unwrap().selection(),
        &selection
    );
    undo(&mut ui);
    assert_eq!(book(&ui).sheets()[0].lines.col_width(1), before);
    assert_eq!(undo_len(&ui), history);
}

#[test]
fn row_resize_and_escape_keep_the_cancelled_drag_out_of_history() {
    let mut ui = fixture(&[("A2", "Hàng hai")], "B2", false);
    let before = book(&ui).sheets()[0].lines.row_height(2);
    let history = undo_len(&ui);
    let a2 = cell_rect(&ui, "A2");
    let from = pos2(a2.left() - 10.0, a2.bottom());
    let to = from + egui::vec2(0.0, 20.0);
    point(&mut ui, from);
    assert_eq!(
        ui.output().platform_output.cursor_icon,
        CursorIcon::ResizeVertical
    );
    drag(&mut ui, from, to);
    assert_eq!(book(&ui).sheets()[0].lines.row_height(2), before + 20.0);
    assert_eq!(undo_len(&ui), history + 1);
    let a2 = cell_rect(&ui, "A2");
    let from = pos2(a2.left() - 10.0, a2.bottom());
    let to = from + egui::vec2(0.0, 35.0);
    drag_start(&mut ui, from, to);
    ui.key_press(Key::Escape);
    ui.step();
    button(&mut ui, to, false);
    ui.run();
    assert_eq!(book(&ui).sheets()[0].lines.row_height(2), before + 20.0);
    assert_eq!(undo_len(&ui), history + 1);
    assert_eq!(value(&ui, "A2"), Value::text("Hàng hai"));
    undo(&mut ui);
    assert_eq!(book(&ui).sheets()[0].lines.row_height(2), before);
}

#[test]
fn fill_handle_rebases_relative_absolute_and_mixed_references_and_undoes_once() {
    let mut ui = fixture(
        &[
            ("A1", "10"),
            ("D1", "2"),
            ("A2", "2"),
            ("A3", "3"),
            ("A4", "4"),
            ("A5", "5"),
            ("A6", "6"),
            ("B2", "=A2*$D$1+$A2+A$1"),
        ],
        "B2",
        false,
    );
    let history = undo_len(&ui);
    let from = fill_corner(&ui, "B2");
    let to = cell_rect(&ui, "B6").center();
    drag(&mut ui, from, to);
    for row in 3..=6 {
        assert_eq!(
            formula(&ui, &format!("B{row}")),
            format!("A{row}*$D$1+$A{row}+A$1")
        );
        assert_eq!(
            value(&ui, &format!("B{row}")),
            Value::number(f64::from(row * 3 + 10))
        );
    }
    assert_eq!(undo_len(&ui), history + 1);
    undo(&mut ui);
    for row in 3..=6 {
        assert_eq!(value(&ui, &format!("B{row}")), Value::Blank);
    }
    assert_eq!(formula(&ui, "B2"), "A2*$D$1+$A2+A$1");
    assert_eq!(value(&ui, "A6"), Value::number(6.0));
    assert_eq!(undo_len(&ui), history);
}

#[test]
fn a_source_row_fills_all_columns_with_style_over_old_values_and_undo_restores_them() {
    let mut ui = fixture(
        &[
            ("A1", "10"),
            ("A2", "2"),
            ("A3", "3"),
            ("A4", "4"),
            ("A5", "5"),
            ("B2", "=A2*2"),
            ("C2", "=$A2+A$1"),
            ("B3", "31"),
            ("C3", "32"),
            ("B4", "41"),
            ("C4", "42"),
            ("B5", "51"),
            ("C5", "52"),
        ],
        "B2:C2",
        true,
    );
    let history = undo_len(&ui);
    let source_style = book(&ui).sheets()[0].cells.get("B2".parse().unwrap()).style;
    let from = fill_corner(&ui, "C2");
    let to = cell_rect(&ui, "C5").center();
    drag(&mut ui, from, to);
    for row in 3..=5 {
        assert_eq!(formula(&ui, &format!("B{row}")), format!("A{row}*2"));
        assert_eq!(formula(&ui, &format!("C{row}")), format!("$A{row}+A$1"));
        for column in ["B", "C"] {
            let address: CellAddr = format!("{column}{row}").parse().unwrap();
            assert_eq!(book(&ui).sheets()[0].cells.get(address).style, source_style);
        }
    }
    assert_eq!(undo_len(&ui), history + 1);
    undo(&mut ui);
    for (address, number) in [
        ("B3", 31.0),
        ("C3", 32.0),
        ("B4", 41.0),
        ("C4", 42.0),
        ("B5", 51.0),
        ("C5", 52.0),
    ] {
        assert_eq!(value(&ui, address), Value::number(number));
        assert_ne!(
            book(&ui).sheets()[0]
                .cells
                .get(address.parse().unwrap())
                .style,
            source_style
        );
    }
    assert_eq!(undo_len(&ui), history);
}

#[test]
fn fill_preview_and_escape_leave_cells_and_undo_unchanged() {
    let mut ui = fixture(&[("A2", "2"), ("B2", "=A2*2")], "B2", false);
    let history = undo_len(&ui);
    let from = fill_corner(&ui, "B2");
    let to = cell_rect(&ui, "B8").center();
    drag_start(&mut ui, from, to);
    for row in 3..=8 {
        assert_eq!(value(&ui, &format!("B{row}")), Value::Blank);
    }
    assert_eq!(undo_len(&ui), history);
    ui.key_press(Key::Escape);
    ui.step();
    button(&mut ui, to, false);
    ui.run();
    for row in 3..=8 {
        assert_eq!(value(&ui, &format!("B{row}")), Value::Blank);
    }
    assert_eq!(formula(&ui, "B2"), "A2*2");
    assert_eq!(undo_len(&ui), history);
}

#[test]
fn double_click_fills_only_through_the_adjacent_contiguous_data_end() {
    let owned = (2..=20)
        .map(|row| (format!("A{row}"), row.to_string()))
        .collect::<Vec<_>>();
    let mut cells = owned
        .iter()
        .map(|(address, text)| (address.as_str(), text.as_str()))
        .collect::<Vec<_>>();
    cells.push(("B2", "=A2*2"));
    cells.push(("B21", "Giữ nguyên"));
    let mut ui = fixture(&cells, "B2", false);
    let history = undo_len(&ui);
    let handle = fill_corner(&ui, "B2");
    point(&mut ui, handle);
    // The public harness defaults to 4 fps. Supply native click timing explicitly so two
    // releases are 80 ms apart, within egui's ordinary 300 ms double-click threshold.
    let started = ui.ctx.input(|input| input.time);
    for (index, pressed) in [true, false, true, false].into_iter().enumerate() {
        ui.input_mut().time = Some(started + (index + 1) as f64 * 0.04);
        button(&mut ui, handle, pressed);
    }
    assert!(
        ui.ctx
            .input(|input| input.pointer.button_double_clicked(PointerButton::Primary)),
        "the ordinary pointer event sequence must be recognized by egui as a double click"
    );
    ui.input_mut().time = None;
    ui.run();
    for row in 3..=20 {
        assert_eq!(formula(&ui, &format!("B{row}")), format!("A{row}*2"));
    }
    assert_eq!(value(&ui, "B21"), Value::text("Giữ nguyên"));
    assert_eq!(undo_len(&ui), history + 1);
    undo(&mut ui);
    assert_eq!(value(&ui, "B20"), Value::Blank);
    assert_eq!(value(&ui, "B21"), Value::text("Giữ nguyên"));
}

#[test]
fn holding_the_fill_pointer_at_viewport_bottom_scrolls_and_commits_beyond_initial_view() {
    let mut ui = fixture(&[("B2", "7")], "B2", false);
    let last_row = last_visible_b_row(&ui);
    let last = cell_rect(&ui, &format!("B{last_row}"));
    let from = fill_corner(&ui, "B2");
    let to = pos2(last.center().x, last.bottom() - 2.0);
    let history = undo_len(&ui);
    drag_start(&mut ui, from, to);
    ui.run_steps(90);
    let now_last = last_visible_b_row(&ui);
    assert!(
        now_last > last_row,
        "held pointer must reveal rows below {last_row}, got {now_last}"
    );
    assert_eq!(undo_len(&ui), history, "auto-scroll still only previews");
    assert_eq!(value(&ui, &format!("B{}", last_row + 1)), Value::Blank);
    button(&mut ui, to, false);
    ui.run();
    assert_eq!(
        value(&ui, &format!("B{}", last_row + 1)),
        Value::number(7.0)
    );
    assert_eq!(undo_len(&ui), history + 1);
    undo(&mut ui);
    assert_eq!(value(&ui, &format!("B{}", last_row + 1)), Value::Blank);
}

#[test]
fn fill_pointer_stops_at_the_last_sheet_row_and_can_undo_the_final_row() {
    use vietcell_core::addr::MAX_ROW;
    let source = format!("B{}", MAX_ROW - 1);
    let destination = format!("B{MAX_ROW}");
    let mut ui = fixture(&[(&source, "7")], &source, false);
    // Existing keyboard navigation reveals a distant source without a test-only scroll API.
    ui.key_press(Key::ArrowDown);
    ui.run();
    ui.key_press(Key::ArrowUp);
    ui.run();
    assert!(
        ui.query_by_role_and_label(egui::accesskit::Role::Cell, &format!("Ô {source}"))
            .is_some(),
        "the source next to the sheet boundary must be visible after ordinary navigation"
    );
    let from = fill_corner(&ui, &source);
    let last = cell_rect(&ui, &destination);
    let to = pos2(last.center().x, last.bottom() + 40.0);
    let history = undo_len(&ui);
    drag_start(&mut ui, from, to);
    ui.run_steps(90);
    assert_eq!(
        last_visible_b_row(&ui),
        MAX_ROW,
        "scroll stops at the real workbook row limit"
    );
    assert_eq!(value(&ui, &destination), Value::Blank);
    assert_eq!(undo_len(&ui), history);
    button(&mut ui, to, false);
    ui.run();
    assert_eq!(value(&ui, &destination), Value::number(7.0));
    assert_eq!(undo_len(&ui), history + 1);
    undo(&mut ui);
    assert_eq!(value(&ui, &destination), Value::Blank);
}

#[test]
fn a_pointer_fill_exceeding_the_real_engine_limit_fails_in_vietnamese_without_mutation() {
    // Check the real registered command contract with the same proposed destination first.
    // The source and limit are never substituted with test-only values.
    let mut engine = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    execute(&mut engine, "file.new", &[]);
    execute(&mut engine, "cell.set", &[("cell", "A2"), ("text", "7")]);
    execute(
        &mut engine,
        "selection.set",
        &[("cell", "A2"), ("range", "A2:XFD30")],
    );
    let refusal = engine.execute("home.fillDown", ParamValues::new());
    let expected_message = refusal.format(&Catalogue::vietnamese().unwrap());
    eprintln!("real engine budget refusal: {expected_message:?}");
    assert!(
        !expected_message.is_success,
        "the public engine must reject this real range for the limit scenario to be valid"
    );
    let mut ui = fixture(&[("A2", "7")], "A2:XFD2", false);
    ui.set_size(egui::vec2(1000.0, 1100.0));
    ui.run();
    let cell = cell_rect(&ui, "B2");
    point(&mut ui, cell.center());
    ui.event(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(-10_000_000.0, 0.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::default(),
    });
    ui.run_steps(12);
    let from = fill_corner(&ui, "XFD2");
    let to = cell_rect(&ui, "XFD30").center();
    let history = undo_len(&ui);
    let before = ui
        .state()
        .session()
        .active_document()
        .unwrap()
        .content_snapshot();
    eprintln!(
        "public fill command metadata: {:?}",
        ui.state().session().registry().find("home.fillDown")
    );
    drag(&mut ui, from, to);
    let outcome = ui
        .state()
        .last_outcome()
        .expect("a rejected fill reports its outcome");
    let message = outcome.format(&Catalogue::vietnamese().unwrap());
    assert!(
        !message.is_success,
        "a 16,384-column fill to row 30 exceeds the real engine budget: {message:?}"
    );
    assert!(
        message.text.chars().any(|character| !character.is_ascii()),
        "failure text is Vietnamese: {message:?}"
    );
    assert!(
        ui.state()
            .session()
            .active_document()
            .unwrap()
            .content()
            .same_content(before.as_ref()),
        "a rejected fill leaves all workbook content and formatting unchanged"
    );
    assert_eq!(undo_len(&ui), history);
}
