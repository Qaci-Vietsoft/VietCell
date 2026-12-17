//! Independent QA scenario tests for `add-autofit-rows-columns`: double-clicking a header
//! boundary, and the Home > Định dạng menu entries, fit columns and rows to their drawn content.
//!
//! "Shown in full, not clipped" is observed through two proxies, both measured with the fonts
//! the harness installs:
//! - a column is wide enough when its width covers the laid-out text at the cell's font
//!   (`size / 0.75` pixels, proportional family) plus the 2-point cell inset on both sides;
//! - a row is tall enough when its drawn height (the row header's rectangle) covers the ink of
//!   all laid-out lines, stacked diacritics included, plus the same inset above and below.
//!
//! A double-click is delivered as two press/release pairs inside one frame, so the harness clock
//! cannot separate them beyond the double-click delay; the helper asserts egui saw it as one.
//! `double_clicking_a_cell_still_opens_the_editor` proves this gesture registers in the harness.

use crate::support::harness_over;
use egui::{Color32, Event, FontFamily, FontId, Modifiers, PointerButton, Pos2, Rect, Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues, axis_format::MAX_COLUMN_SIZE},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, lines::DEFAULT_COL_WIDTH, sheet::Sheet};
use vietcell_ui::Shell;

/// The grid's cell inset: 2 points on each side, in pixels.
const INSET: f32 = 2.0 / 0.75;
/// Whole-pixel rounding of a fitted width or height may lose at most half a pixel.
const ROUNDING: f32 = 0.5;

const COLUMN_AUTOFIT: &str = "Tự động vừa khít độ rộng cột";
const ROW_AUTOFIT: &str = "Tự động vừa khít chiều cao hàng";
const WRAPPED_LINES: &str = "Ở nhà\nLặng im\nẤm áp";

fn run_ok(s: &mut Session, id: &str, params: ParamValues) {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "setup {id} must succeed: {o:?}");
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

/// The interface over a workbook prepared through the command layer.
fn harness_with(setup: impl FnOnce(&mut Session)) -> Harness<'static, Shell> {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("the workbook registry must build: {e}"),
    };
    let mut session = match Session::new(registry) {
        Ok(session) => session,
        Err(e) => unreachable!("a session must open: {e}"),
    };
    run_ok(&mut session, "file.new", ParamValues::new());
    setup(&mut session);
    let catalogue = match Catalogue::vietnamese() {
        Ok(catalogue) => catalogue,
        Err(e) => unreachable!("the Vietnamese catalogue must load: {e}"),
    };
    let mut h = harness_over(Shell::from_session(session, catalogue));
    h.set_size(egui::vec2(1440.0, 900.0));
    h.run();
    h
}

fn sheet<'a>(h: &'a Harness<'static, Shell>) -> &'a Sheet {
    let document = match h.state().session().active_document() {
        Some(document) => document,
        None => unreachable!("the shell opens a document"),
    };
    let book: &Workbook = match document.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("the active document holds a workbook"),
    };
    &book.sheets()[0]
}

/// The font size, in points, of the cell at `address`.
fn font_points(h: &Harness<'static, Shell>, address: &str) -> f32 {
    let document = match h.state().session().active_document() {
        Some(document) => document,
        None => unreachable!("the shell opens a document"),
    };
    let book: &Workbook = match document.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("the active document holds a workbook"),
    };
    let cell = match address.parse() {
        Ok(cell) => cell,
        Err(e) => unreachable!("`{address}` must parse: {e}"),
    };
    book.styles
        .get(book.sheets()[0].cells.get(cell).style)
        .font
        .size
}

/// The ink and layout box of `text`, laid out without wrapping at the cell's font.
fn laid_out(h: &Harness<'static, Shell>, text: &str, points: f32) -> Rect {
    let font = FontId::new(points / 0.75, FontFamily::Proportional);
    let galley = h
        .ctx
        .fonts_mut(|f| f.layout_no_wrap(text.to_owned(), font, Color32::BLACK));
    assert!(
        galley.size().x > 0.0,
        "the harness fonts must lay out `{text}`, or the comparison proves nothing"
    );
    galley.rect.union(galley.mesh_bounds)
}

/// The narrowest column that shows `text` from `address` in full.
fn width_needed(h: &Harness<'static, Shell>, address: &str, text: &str) -> f32 {
    laid_out(h, text, font_points(h, address)).width() + 2.0 * INSET
}

/// The shortest row that shows every line of `text` from `address` in full.
fn height_needed(h: &Harness<'static, Shell>, address: &str, text: &str) -> f32 {
    laid_out(h, text, font_points(h, address)).height() + 2.0 * INSET
}

fn column_header(h: &Harness<'static, Shell>, letter: &str) -> Rect {
    h.get_by_role_and_label(Role::ColumnHeader, &format!("Cột {letter}"))
        .rect()
}

fn row_header(h: &Harness<'static, Shell>, row: u32) -> Rect {
    h.get_by_role_and_label(Role::RowHeader, &format!("Hàng {row}"))
        .rect()
}

/// Two primary clicks at `at` inside one frame, after moving the pointer there.
///
/// `Harness::event` runs one frame per queued event, and the default frame step (0.25 s) puts
/// the second release past egui's 0.3 s double-click delay, so the four button events go
/// straight into one frame's input instead.
fn double_click_at(h: &mut Harness<'static, Shell>, at: Pos2) {
    h.event(Event::PointerMoved(at));
    h.run();
    for _ in 0..2 {
        for pressed in [true, false] {
            h.input_mut().events.push(Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
    }
    h.step();
    assert!(
        h.ctx
            .input(|i| i.pointer.button_double_clicked(PointerButton::Primary)),
        "the harness must deliver a double-click at {at:?}"
    );
    h.run();
}

/// Double-click the right boundary of a column's header.
fn double_click_column_boundary(h: &mut Harness<'static, Shell>, letter: &str) {
    let header = column_header(h, letter);
    double_click_at(h, egui::pos2(header.right(), header.center().y));
}

/// Double-click the bottom boundary of a row's header.
fn double_click_row_boundary(h: &mut Harness<'static, Shell>, row: u32) {
    let header = row_header(h, row);
    double_click_at(h, egui::pos2(header.center().x, header.bottom()));
}

fn undo(h: &mut Harness<'static, Shell>) {
    h.get_by_role_and_label(Role::Button, "Hoàn tác").click();
    h.run();
}

/// Open Home > Định dạng and choose `entry`.
fn format_menu(h: &mut Harness<'static, Shell>, entry: &str) {
    h.get_by_role_and_label(Role::Button, "Định dạng").click();
    h.run();
    let Some(item) = h.query_by_label(entry) else {
        panic!("Home > Định dạng must offer `{entry}`");
    };
    item.click();
    h.run();
}

/// Text every editable surface shows.
fn editable_surfaces(h: &Harness<'static, Shell>) -> usize {
    h.query_all(egui_kittest::kittest::by())
        .filter(|node| {
            let node = node.accesskit_node();
            matches!(node.role(), Role::TextInput | Role::MultilineTextInput)
                && !node.is_read_only()
        })
        .count()
}

/// Positive control for the gesture helper: the grid already opens an in-place editor on a
/// double-clicked cell, so a red header test below cannot be blamed on the harness.
#[test]
fn double_clicking_a_cell_still_opens_the_editor() {
    let mut h = harness_with(|s| put(s, "B2", "Hà Nội"));
    let before = editable_surfaces(&h);
    let cell = h.get_by_role_and_label(Role::Cell, "Ô B2").rect();
    double_click_at(&mut h, cell.center());
    assert!(
        editable_surfaces(&h) > before,
        "a double-click on B2 must open the in-place editor; the harness did not deliver a \
         double-click ({before} editable surfaces before and after)"
    );
}

/// Scenario "Cột vừa khít chữ dài nhất".
#[test]
fn double_clicking_a_column_boundary_fits_its_longest_text() {
    let longest = "Thành phố Hồ Chí Minh";
    let mut h = harness_with(|s| {
        put(s, "B1", "Hà Nội");
        put(s, "B2", longest);
    });
    let needed = width_needed(&h, "B2", longest);
    assert!(
        sheet(&h).lines.col_width(2) < needed,
        "precondition: B2 must be clipped at the standard width, or the scenario proves nothing"
    );

    double_click_column_boundary(&mut h, "B");

    let width = sheet(&h).lines.col_width(2);
    assert!(
        width + ROUNDING >= needed,
        "column B must show `{longest}` in full without spilling into C: needs {needed} px, \
         is {width} px"
    );
}

/// Scenario "Áp cho nhiều cột được chọn", plus one undo step for the whole fit.
#[test]
fn double_clicking_a_selected_column_boundary_fits_every_selected_column_to_its_own_text() {
    let texts = [
        ("A", "A1", "Đà Lạt mộng mơ"),
        ("B", "B1", "Thành phố Hồ Chí Minh"),
        ("C", "C1", "Ủy ban nhân dân tỉnh Bà Rịa Vũng Tàu"),
    ];
    let mut h = harness_with(|s| {
        for (_, address, text) in texts {
            put(s, address, text);
        }
    });
    h.get_by_role_and_label(Role::ColumnHeader, "Cột A").click();
    h.run();
    h.get_by_role_and_label(Role::ColumnHeader, "Cột C")
        .click_modifiers(Modifiers::SHIFT);
    h.run();
    let areas = match h.state().session().active_document() {
        Some(document) => document.selection().areas.clone(),
        None => unreachable!("the shell opens a document"),
    };
    assert!(
        areas.len() == 1 && areas[0].left_column() == 1 && areas[0].right_column() == 3,
        "precondition: column headers A to C must be selected: {areas:?}"
    );
    let standard = sheet(&h).lines.default_col_width;

    double_click_column_boundary(&mut h, "B");

    let mut widths = Vec::new();
    for (col, (letter, address, text)) in (1u32..).zip(texts) {
        let needed = width_needed(&h, address, text);
        let width = sheet(&h).lines.col_width(col);
        assert!(
            width + ROUNDING >= needed,
            "column {letter} must fit its own `{text}`: needs {needed} px, is {width} px"
        );
        widths.push(width);
    }
    assert!(
        widths[0] < widths[1] && widths[1] < widths[2],
        "each column must fit its own content, not the widest of the selection: {widths:?}"
    );

    undo(&mut h);
    for col in 1..=3 {
        assert_eq!(
            sheet(&h).lines.col_width(col),
            standard,
            "one undo must restore every column the single fit changed"
        );
    }
}

/// Scenario "Cột trống trở về độ rộng chuẩn".
#[test]
fn double_clicking_an_empty_column_boundary_restores_the_standard_width() {
    let mut h = harness_with(|s| {
        let triple = (3.0 * DEFAULT_COL_WIDTH).to_string();
        sized(s, "column.format", "D:D", &triple);
    });
    let standard = sheet(&h).lines.default_col_width;
    assert_eq!(
        sheet(&h).lines.col_width(4),
        3.0 * standard,
        "precondition: column D must start three times the standard width"
    );

    double_click_column_boundary(&mut h, "D");

    assert_eq!(
        sheet(&h).lines.col_width(4),
        standard,
        "an empty column must fit back to the standard width"
    );
}

/// Scenario "Văn bản cực dài bị giới hạn", reached by the pointer.
#[test]
fn double_clicking_a_column_of_5000_characters_clamps_to_the_maximum_width() {
    let mut h = harness_with(|s| put(s, "E1", &"Đ".repeat(5000)));

    double_click_column_boundary(&mut h, "E");

    assert_eq!(
        sheet(&h).lines.col_width(5),
        MAX_COLUMN_SIZE,
        "column E must be exactly the maximum allowed column width"
    );
    if let Some(outcome) = h.state().last_outcome() {
        assert!(
            outcome.outcome.is_complete(),
            "fitting a very long text must not report an error: {outcome:?}"
        );
    }
}

/// Scenario "Hàng vừa khít chữ ngắt dòng có dấu".
///
/// A row with no stored height already grows with its content as drawn, so row 1 starts at a
/// stored standard height that clips the three lines; the double-click must undo that clip.
#[test]
fn double_clicking_a_row_boundary_fits_three_wrapped_lines_with_stacked_diacritics() {
    let mut h = harness_with(|s| {
        put(s, "A1", WRAPPED_LINES);
        run_ok(s, "home.wrapText", ParamValues::new());
        sized(s, "row.format", "1:1", "20");
    });
    let needed = height_needed(&h, "A1", WRAPPED_LINES);
    assert!(
        row_header(&h, 1).height() < needed,
        "precondition: row 1 must clip the three lines before the fit"
    );

    double_click_row_boundary(&mut h, 1);

    let drawn = row_header(&h, 1).height();
    assert!(
        drawn + ROUNDING >= needed,
        "row 1 must show all three lines and their stacked diacritics: needs {needed} px, \
         drawn {drawn} px"
    );
}

/// Scenario "Hoàn tác vừa khít": fitted from the ribbon, undone once.
#[test]
fn reaches_home_autofit_column_width_and_undoes_it_in_one_step() {
    let mut h = harness_with(|s| {
        put(s, "A1", "Nguyễn Thị Minh Khai");
        sized(s, "column.format", "A:A", "40");
    });
    assert_eq!(sheet(&h).lines.col_width(1), 40.0, "precondition");

    format_menu(&mut h, COLUMN_AUTOFIT);
    let fitted = sheet(&h).lines.col_width(1);
    assert!(
        fitted + ROUNDING >= width_needed(&h, "A1", "Nguyễn Thị Minh Khai"),
        "the ribbon entry must fit column A to its text, got {fitted} px"
    );

    undo(&mut h);
    assert_eq!(
        sheet(&h).lines.col_width(1),
        40.0,
        "one undo must return column A to its previous width"
    );
}

/// Requirement "Tự động vừa khít có lối vào từ ribbon và lệnh": the row entry.
#[test]
fn reaches_home_autofit_row_height() {
    let mut h = harness_with(|s| {
        put(s, "A1", WRAPPED_LINES);
        run_ok(s, "home.wrapText", ParamValues::new());
        sized(s, "row.format", "1:1", "20");
    });
    let needed = height_needed(&h, "A1", WRAPPED_LINES);

    format_menu(&mut h, ROW_AUTOFIT);

    let drawn = row_header(&h, 1).height();
    assert!(
        drawn + ROUNDING >= needed,
        "the ribbon entry must fit row 1 to its three lines: needs {needed} px, drawn {drawn} px"
    );
}
