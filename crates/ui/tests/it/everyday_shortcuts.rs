//! Independent scenario tests for the change `add-everyday-keyboard-shortcuts`, written from its
//! approved proposal and `ui/grid-view` delta only, before any implementation existed.
//!
//! Each test drives the real shell through the headless harness the way a person would: keys
//! arrive as `egui::Event::Key` with the modifiers Windows delivers (Ctrl sets both `ctrl` and
//! `command`), text arrives as `egui::Event::Text`, and every assertion reads the workbook, the
//! selection, the editable surfaces or the drawn output -- never the shell's internals.

use crate::support::{harness_over, value_at};
use egui::{Key, Modifiers};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use std::collections::BTreeSet;
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr},
    serial::{DateSystem, date_from_serial},
    value::Value,
};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, cells::CellContent};
use vietcell_ui::Shell;

const CTRL: Modifiers = Modifiers {
    alt: false,
    ctrl: true,
    shift: false,
    mac_cmd: false,
    command: true,
};
const CTRL_SHIFT: Modifiers = Modifiers {
    alt: false,
    ctrl: true,
    shift: true,
    mac_cmd: false,
    command: true,
};
const ALT: Modifiers = Modifiers {
    alt: true,
    ctrl: false,
    shift: false,
    mac_cmd: false,
    command: false,
};
const SHIFT: Modifiers = Modifiers {
    alt: false,
    ctrl: false,
    shift: true,
    mac_cmd: false,
    command: false,
};

// ---------------------------------------------------------------------------------------------
// Setup: a real session prepared through the command layer, then handed to the shell.
// ---------------------------------------------------------------------------------------------

/// A file picker that never opens a native dialog: any shortcut reaching a file command in a
/// test sees a cancelled choice instead of blocking on a window nobody can click.
struct NoPicker;
impl vietcell_ui::files::FilePicker for NoPicker {
    fn choose(
        &mut self,
        _purpose: vietcell_ui::files::Purpose,
        _catalogue: &Catalogue,
    ) -> Option<std::path::PathBuf> {
        None
    }
}

/// A session over one new, empty workbook.
fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("the workbook registry must build: {e}"),
    };
    let mut session = match Session::new(registry) {
        Ok(session) => session,
        Err(e) => unreachable!("a session over that registry must open: {e}"),
    };
    session.execute("file.new", ParamValues::new());
    session
}

/// Run a setup command, insisting it worked so a broken GIVEN cannot pass for a red THEN.
fn run(session: &mut Session, id: &str, params: ParamValues) {
    let outcome = session.execute(id, params);
    assert!(
        outcome.outcome.is_complete(),
        "setup command `{id}` must succeed for the scenario to mean anything: {:?}",
        outcome.outcome,
    );
}

fn cell(address: &str) -> CellAddr {
    match address.parse() {
        Ok(cell) => cell,
        Err(e) => unreachable!("`{address}` must parse: {e}"),
    }
}

fn range(text: &str) -> RangeAddr {
    match text.parse() {
        Ok(range) => range,
        Err(e) => unreachable!("`{text}` must parse: {e}"),
    }
}

/// Put `text` into `address` on the active sheet, as typed.
fn set(session: &mut Session, address: &str, text: &str) {
    run(
        session,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.to_owned())),
    );
}

/// Make `active` the active cell, optionally inside a selected `area`.
fn select(session: &mut Session, active: &str, area: &str) {
    run(
        session,
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(active)))
            .with("range", ParamValue::Text(area.to_owned())),
    );
}

fn sheet_command(session: &mut Session, id: &str, sheet: &str, extra: Option<(&str, ParamValue)>) {
    let mut params = ParamValues::new().with("sheet", ParamValue::Text(sheet.to_owned()));
    if let Some((name, value)) = extra {
        params = params.with(name, value);
    }
    run(session, id, params);
}

fn add_sheet(session: &mut Session, name: &str) {
    run(
        session,
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text(name.to_owned())),
    );
}

/// The name of the first sheet of a fresh workbook, whatever the template calls it.
fn first_sheet_name(session: &Session) -> String {
    match book_of(session).sheets().first() {
        Some(sheet) => sheet.name().to_owned(),
        None => unreachable!("a new workbook has a sheet"),
    }
}

fn book_of(session: &Session) -> &Workbook {
    let document = match session.active_document() {
        Some(document) => document,
        None => unreachable!("the session holds a document"),
    };
    match document.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("the active document holds a workbook"),
    }
}

fn catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(catalogue) => catalogue,
        Err(e) => unreachable!("the Vietnamese catalogue must load: {e}"),
    }
}

/// The interface over a prepared session, wide enough for the whole ribbon.
fn harness_for(session: Session) -> Harness<'static, Shell> {
    let shell = Shell::from_session(session, catalogue()).with_file_picker(NoPicker);
    let mut h = harness_over(shell);
    h.set_size(egui::vec2(1440.0, 900.0));
    h.run();
    h
}

// ---------------------------------------------------------------------------------------------
// Observation: what a person could see or what the document now holds.
// ---------------------------------------------------------------------------------------------

fn press(h: &mut Harness<'static, Shell>, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

fn type_text(h: &mut Harness<'static, Shell>, text: &str) {
    h.event(egui::Event::Text(text.to_owned()));
    h.run();
}

fn book<'a>(h: &'a Harness<'static, Shell>) -> &'a Workbook {
    book_of(h.state().session())
}

fn active_sheet(h: &Harness<'static, Shell>) -> String {
    match h.state().session().active_document() {
        Some(document) => document.selection().sheet.clone(),
        None => unreachable!("the shell opens a document"),
    }
}

fn selection_areas(h: &Harness<'static, Shell>) -> Vec<RangeAddr> {
    match h.state().session().active_document() {
        Some(document) => document.selection().areas.clone(),
        None => unreachable!("the shell opens a document"),
    }
}

fn active_cell(h: &Harness<'static, Shell>) -> CellAddr {
    match h.state().session().active_document() {
        Some(document) => document.selection().active_cell,
        None => unreachable!("the shell opens a document"),
    }
}

fn undo_len(h: &Harness<'static, Shell>) -> usize {
    match h.state().session().active_document() {
        Some(document) => document.history().undo_len(),
        None => unreachable!("the shell opens a document"),
    }
}

/// The stored formula of a cell on the first sheet, without its leading `=`.
fn formula_at(h: &Harness<'static, Shell>, address: &str) -> Option<String> {
    match &book(h).sheets()[0].cells.get(cell(address)).content {
        CellContent::Formula { source, .. } => Some(source.trim_start_matches('=').to_owned()),
        _ => None,
    }
}

/// The text every editable surface currently shows (the in-cell editor and the formula bar).
fn editable_texts(h: &Harness<'static, Shell>) -> Vec<String> {
    h.query_all(egui_kittest::kittest::by())
        .filter(|node| {
            let node = node.accesskit_node();
            matches!(
                node.role(),
                egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput
            ) && !node.is_read_only()
        })
        .map(|node| node.accesskit_node().value().unwrap_or_default())
        .collect()
}

/// Every string drawn in the last frame.
fn drawn_texts(h: &Harness<'static, Shell>) -> BTreeSet<String> {
    fn collect(shape: &egui::Shape, out: &mut BTreeSet<String>) {
        match shape {
            egui::Shape::Text(text) => {
                out.insert(text.galley.text().to_owned());
            }
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    collect(shape, out);
                }
            }
            _ => {}
        }
    }
    let mut found = BTreeSet::new();
    for clipped in &h.output().shapes {
        collect(&clipped.shape, &mut found);
    }
    found
}

fn click_undo(h: &mut Harness<'static, Shell>) {
    let undo = catalogue().translate("Undo").to_owned();
    h.get_by_role_and_label(egui::Role::Button, &undo).click();
    h.run();
}

fn is_failure(h: &Harness<'static, Shell>) -> bool {
    h.state().last_outcome().is_some_and(|o| {
        matches!(
            o.outcome,
            cmd::Outcome::Failed { .. }
                | cmd::Outcome::FailedWithContext { .. }
                | cmd::Outcome::FileFailed { .. }
        )
    })
}

// ---------------------------------------------------------------------------------------------
// Today, as the system clock gives it, without a date library in this crate's dev-dependencies.
// ---------------------------------------------------------------------------------------------

/// The 1900-system serials that can be "today" on this machine right now.
///
/// The standard library has no local time zone, so this takes the UTC day and its neighbours:
/// local midnight is never more than fourteen hours from UTC, so the local date is always one of
/// these. The test then insists the draft and the stored value agree on one single day, so the
/// tolerance cannot hide a draft and a value that disagree.
fn today_candidates() -> Vec<i64> {
    let seconds = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_secs(),
        Err(e) => unreachable!("the clock is after 1970: {e}"),
    };
    let utc_day = i64::try_from(seconds / 86_400).unwrap_or(i64::MAX);
    // 1970-01-01 is serial 25569 in the 1900 system.
    let serial = utc_day + 25_569;
    vec![serial - 1, serial, serial + 1]
}

/// A 1900-system serial written dd/mm/yyyy, the vi-VN short date.
fn vietnamese_date(serial: i64) -> String {
    let written = match date_from_serial(serial, DateSystem::Y1900) {
        Ok(date) => date.written(),
        Err(e) => unreachable!("today is a representable date: {e:?}"),
    };
    // `written` is yyyy-mm-dd.
    let parts: Vec<&str> = written.split('-').collect();
    format!("{}/{}/{}", parts[2], parts[1], parts[0])
}

// ---------------------------------------------------------------------------------------------
// Requirement: Phím nhập nhanh khi ở ô hoặc đang sửa ô
// ---------------------------------------------------------------------------------------------

/// Scenario: Ctrl+; nhập ngày theo vi-VN
///
/// GIVEN locale vi-VN, ngày hệ thống là hôm nay và A1 đang được chọn; WHEN Ctrl+;; THEN ô đang
/// sửa có ngày hôm nay dạng dd/mm/yyyy, và sau Enter A1 là một giá trị ngày hiển thị như vậy.
#[test]
fn ctrl_semicolon_enters_todays_date_in_vietnamese_format() {
    // Column A is widened first: at the default width a ten-character date is drawn as `####`,
    // which would hide the display this scenario is about. Column width is not part of it.
    let mut s = session();
    run(
        &mut s,
        "column.format",
        ParamValues::new()
            .with("range", ParamValue::Text("A:A".to_owned()))
            .with("size", ParamValue::Text("160".to_owned())),
    );
    let mut h = harness_for(s);
    let tag = h
        .state()
        .session()
        .locale()
        .map(|l| l.tag().to_owned())
        .unwrap_or_default();
    assert_eq!(tag, "vi-VN", "GIVEN: the session must use the vi-VN locale");
    assert_eq!(
        active_cell(&h),
        cell("A1"),
        "GIVEN: A1 must be the selected cell"
    );

    press(&mut h, CTRL, Key::Semicolon);

    let candidates = today_candidates();
    let drafts = editable_texts(&h);
    let today = candidates
        .iter()
        .copied()
        .find(|&serial| {
            let shown = vietnamese_date(serial);
            !drafts.is_empty() && drafts.iter().all(|text| *text == shown)
        })
        .unwrap_or_else(|| {
            panic!(
                "after Ctrl+; the cell being edited must hold today's date as dd/mm/yyyy (one of \
                 {:?}), but the editable surfaces show {drafts:?}",
                candidates
                    .iter()
                    .map(|&s| vietnamese_date(s))
                    .collect::<Vec<_>>(),
            )
        });
    let shown = vietnamese_date(today);

    press(&mut h, Modifiers::NONE, Key::Enter);
    #[allow(clippy::cast_precision_loss)]
    let expected = Value::Number(today as f64);
    assert_eq!(
        value_at(h.state(), "A1"),
        expected,
        "after Enter, A1 must hold the date value for {shown} (serial {today}), not text",
    );
    assert!(
        drawn_texts(&h).contains(&shown),
        "A1 must be displayed as {shown} under vi-VN",
    );
}

/// Scenario: Alt+Enter xuống dòng trong ô
#[test]
fn alt_enter_breaks_the_line_inside_the_cell() {
    let mut h = harness_for(session());
    type_text(&mut h, "Họ tên");
    assert!(
        editable_texts(&h).iter().any(|t| t == "Họ tên"),
        "GIVEN: A1 must be in edit with \"Họ tên\" typed",
    );

    press(&mut h, ALT, Key::Enter);
    type_text(&mut h, "Lớp");
    press(&mut h, Modifiers::NONE, Key::Enter);

    let value = value_at(h.state(), "A1");
    let lines: Vec<String> = match &value {
        Value::Text(text) => text.lines().map(str::to_owned).collect(),
        _ => Vec::new(),
    };
    assert_eq!(
        lines,
        vec!["Họ tên".to_owned(), "Lớp".to_owned()],
        "A1 must hold \"Họ tên\" and \"Lớp\" on two lines, found {value:?} (A2 holds {:?})",
        value_at(h.state(), "A2"),
    );
    assert_eq!(
        active_cell(&h),
        cell("A2"),
        "the final Enter must commit and move the selection down to A2",
    );
}

/// Scenario: F4 luân phiên tham chiếu
#[test]
fn f4_cycles_the_reference_under_the_caret() {
    let mut h = harness_for(session());
    type_text(&mut h, "=SUM(B2:B5)");
    // Put the caret between `B` and `2` independently of where focus left it.
    press(&mut h, Modifiers::NONE, Key::Home);
    for _ in 0..6 {
        press(&mut h, Modifiers::NONE, Key::ArrowRight);
    }
    // Prove the caret really is inside `B2` before relying on it, then undo the probe.
    type_text(&mut h, "X");
    assert!(
        editable_texts(&h).iter().any(|t| t == "=SUM(BX2:B5)"),
        "GIVEN: the caret must sit inside B2, found {:?}",
        editable_texts(&h),
    );
    press(&mut h, Modifiers::NONE, Key::Backspace);
    assert!(
        editable_texts(&h).iter().any(|t| t == "=SUM(B2:B5)"),
        "GIVEN: the formula `=SUM(B2:B5)` must be in edit, found {:?}",
        editable_texts(&h),
    );

    press(&mut h, Modifiers::NONE, Key::F4);
    press(&mut h, Modifiers::NONE, Key::F4);

    let drafts = editable_texts(&h);
    assert!(
        !drafts.is_empty() && drafts.iter().all(|t| t == "=SUM(B$2:B5)"),
        "two F4 presses must turn B2 into B$2 (A1 -> $A$1 -> A$1), the editor shows {drafts:?}",
    );
    assert_eq!(
        value_at(h.state(), "A1"),
        Value::Blank,
        "F4 must not commit the edit",
    );
}

/// Scenario: F4 ngoài tham chiếu không đổi gì
#[test]
fn f4_outside_a_reference_changes_nothing() {
    let mut h = harness_for(session());
    type_text(&mut h, "abc");
    assert!(
        editable_texts(&h).iter().any(|t| t == "abc"),
        "GIVEN: A1 must be in edit with \"abc\"",
    );

    press(&mut h, Modifiers::NONE, Key::F4);

    let drafts = editable_texts(&h);
    assert!(
        !drafts.is_empty() && drafts.iter().all(|t| t == "abc"),
        "F4 on plain text must leave the draft as \"abc\" and keep editing, found {drafts:?}",
    );
    assert_eq!(
        value_at(h.state(), "A1"),
        Value::Blank,
        "F4 must not commit the edit",
    );
}

// ---------------------------------------------------------------------------------------------
// Requirement: Phím chọn vùng và chuyển trang tính
// ---------------------------------------------------------------------------------------------

/// Scenario: Ctrl+A chọn vùng dữ liệu rồi cả trang tính
#[test]
fn ctrl_a_selects_the_data_region_then_the_whole_sheet() {
    let mut s = session();
    for column in ["A", "B", "C"] {
        for row in 1..=4 {
            set(&mut s, &format!("{column}{row}"), &format!("{column}{row}"));
        }
    }
    select(&mut s, "B2", "");
    let mut h = harness_for(s);
    assert_eq!(active_cell(&h), cell("B2"), "GIVEN: B2 must be active");

    press(&mut h, CTRL, Key::A);
    let first = selection_areas(&h);
    let bounds: Vec<(u32, u32, u32, u32)> = first
        .iter()
        .map(|a| {
            (
                a.top_row(),
                a.bottom_row(),
                a.left_column(),
                a.right_column(),
            )
        })
        .collect();
    assert_eq!(
        bounds,
        vec![(1, 4, 1, 3)],
        "the first Ctrl+A must select the contiguous data region A1:C4, found {first:?}",
    );

    press(&mut h, CTRL, Key::A);
    let second = selection_areas(&h);
    assert_eq!(second.len(), 1, "the second Ctrl+A selects one area");
    let area = second[0];
    assert_eq!(
        (
            area.top_row(),
            area.bottom_row(),
            area.left_column(),
            area.right_column()
        ),
        (1, MAX_ROW, 1, MAX_COLUMN),
        "the second Ctrl+A must select the whole sheet, found {area:?}",
    );
}

/// The workbook "Tháng 1", "Tháng 2" (hidden), "Tháng 3", with "Tháng 1" active.
fn months_with_a_hidden_february() -> Session {
    let mut s = session();
    let first = first_sheet_name(&s);
    sheet_command(
        &mut s,
        "sheet.rename",
        &first,
        Some(("name", ParamValue::Text("Tháng 1".to_owned()))),
    );
    add_sheet(&mut s, "Tháng 2");
    add_sheet(&mut s, "Tháng 3");
    sheet_command(
        &mut s,
        "sheet.visibility",
        "Tháng 2",
        Some(("state", ParamValue::Choice("hidden".to_owned()))),
    );
    sheet_command(&mut s, "sheet.activate", "Tháng 1", None);
    s
}

/// Scenario: Ctrl+PageDown bỏ qua trang tính ẩn
#[test]
fn ctrl_page_down_skips_a_hidden_sheet() {
    let mut h = harness_for(months_with_a_hidden_february());
    let names: Vec<String> = book(&h)
        .sheets()
        .iter()
        .map(|s| s.name().to_owned())
        .collect();
    assert_eq!(
        names,
        ["Tháng 1", "Tháng 2", "Tháng 3"],
        "GIVEN: the three month sheets in order",
    );
    assert!(
        book(&h).sheet_named("Tháng 2").is_some_and(|s| !matches!(
            s.visibility(),
            vietcell_model::sheet::visibility::Visibility::Visible
        )),
        "GIVEN: Tháng 2 must be hidden",
    );
    assert_eq!(active_sheet(&h), "Tháng 1", "GIVEN: Tháng 1 must be active");

    press(&mut h, CTRL, Key::PageDown);

    assert_eq!(
        active_sheet(&h),
        "Tháng 3",
        "Ctrl+PageDown must skip the hidden Tháng 2 and open Tháng 3",
    );
}

/// Scenario: Ctrl+PageDown ở trang cuối
#[test]
fn ctrl_page_down_on_the_last_sheet_stays_without_error() {
    let mut s = months_with_a_hidden_february();
    sheet_command(&mut s, "sheet.activate", "Tháng 3", None);
    let mut h = harness_for(s);
    assert_eq!(
        active_sheet(&h),
        "Tháng 3",
        "GIVEN: the last sheet must be active"
    );

    press(&mut h, CTRL, Key::PageDown);

    assert_eq!(
        active_sheet(&h),
        "Tháng 3",
        "Ctrl+PageDown on the last sheet must stay there",
    );
    assert!(
        !is_failure(&h),
        "Ctrl+PageDown on the last sheet must not report an error: {:?}",
        h.state().last_outcome(),
    );
}

// ---------------------------------------------------------------------------------------------
// Requirement: Phím tắt lệnh chạy lệnh đã đăng ký
// ---------------------------------------------------------------------------------------------

/// Scenario: Ctrl+9 ẩn hàng đang chọn
#[test]
fn ctrl_9_hides_the_selected_rows_and_one_undo_restores_them() {
    let mut s = session();
    select(&mut s, "A3", "3:4");
    let mut h = harness_for(s);
    let hidden = |h: &Harness<'static, Shell>, row: u32| book(h).sheets()[0].row_hidden(row);
    assert!(
        (2..=5).all(|row| !hidden(&h, row)),
        "GIVEN: rows 2 to 5 start visible",
    );
    assert_eq!(
        selection_areas(&h),
        vec![range("3:4")],
        "GIVEN: rows 3 to 4 must be selected",
    );

    press(&mut h, CTRL, Key::Num9);

    assert!(
        hidden(&h, 3) && hidden(&h, 4),
        "Ctrl+9 must hide rows 3 and 4"
    );
    assert!(
        !hidden(&h, 2) && !hidden(&h, 5),
        "Ctrl+9 must hide only the selected rows",
    );

    click_undo(&mut h);
    assert!(
        !hidden(&h, 3) && !hidden(&h, 4),
        "one undo must show rows 3 and 4 again",
    );
}

/// Scenario: Ctrl+Minus trên vùng không trọn hàng
#[test]
fn ctrl_minus_on_a_partial_selection_deletes_nothing_and_explains() {
    let mut s = session();
    let sentinels = [
        ("A1", "a1"),
        ("B2", "b2"),
        ("C3", "c3"),
        ("D5", "d5"),
        ("A4", "a4"),
    ];
    for (address, text) in sentinels {
        set(&mut s, address, text);
    }
    select(&mut s, "B2", "B2:C3");
    let mut h = harness_for(s);
    assert_eq!(
        selection_areas(&h),
        vec![range("B2:C3")],
        "GIVEN: B2:C3 must be selected",
    );
    let mentions_rows_and_columns =
        |text: &String| text.to_lowercase().contains("hàng") && text.to_lowercase().contains("cột");
    let before: BTreeSet<String> = drawn_texts(&h);
    let undo_before = undo_len(&h);

    press(&mut h, CTRL, Key::Minus);

    for (address, text) in sentinels {
        assert_eq!(
            value_at(h.state(), address),
            Value::text(text),
            "no row or column may be deleted: {address} must still hold {text}",
        );
    }
    assert_eq!(
        undo_len(&h),
        undo_before,
        "a refused delete must leave nothing to undo",
    );
    let after = drawn_texts(&h);
    let explained: Vec<&String> = after
        .difference(&before)
        .filter(|t| mentions_rows_and_columns(t))
        .collect();
    assert!(
        !explained.is_empty(),
        "Ctrl+Minus on B2:C3 must tell the person to select whole rows or whole columns (a new \
         message naming both hàng and cột); newly drawn text: {:?}",
        after.difference(&before).collect::<Vec<_>>(),
    );
}

/// Scenario: Alt+= tính tổng phía trên
#[test]
fn alt_equals_sums_the_cells_above() {
    let mut s = session();
    set(&mut s, "A1", "1");
    set(&mut s, "A2", "2");
    set(&mut s, "A3", "3");
    select(&mut s, "A4", "");
    let mut h = harness_for(s);
    assert_eq!(active_cell(&h), cell("A4"), "GIVEN: A4 must be active");

    press(&mut h, ALT, Key::Equals);
    press(&mut h, Modifiers::NONE, Key::Enter);

    assert_eq!(
        formula_at(&h, "A4").map(|f| f.to_uppercase()),
        Some("SUM(A1:A3)".to_owned()),
        "Alt+= then Enter must leave =SUM(A1:A3) in A4",
    );
    assert_eq!(
        value_at(h.state(), "A4"),
        Value::Number(6.0),
        "A4 must show 6",
    );
}

// ---------------------------------------------------------------------------------------------
// Scenario: Bảng phím tắt khớp với phím đã cài
// ---------------------------------------------------------------------------------------------

/// One binding the table must list, with the spellings accepted for it (compared after removing
/// whitespace and case), and, for the bindings of this change, how to prove the interface
/// handles it.
struct Binding {
    spellings: &'static [&'static str],
    probe: Option<Probe>,
}

/// A prepared state; the key presses, any one of which may be the one the platform sends for the
/// binding; and the effect the binding's command must leave. The effect must be absent before
/// the press, so a state that already shows it cannot pass for a handled key.
struct Probe {
    setup: fn() -> Harness<'static, Shell>,
    presses: &'static [(Modifiers, Key)],
    effect: fn(&Harness<'static, Shell>) -> bool,
}

/// What became of a probe.
enum Driven {
    Handled,
    NotHandled,
    BadSetup,
}

fn drive(probe: &Probe) -> Driven {
    for &(modifiers, key) in probe.presses {
        let mut h = (probe.setup)();
        if (probe.effect)(&h) {
            return Driven::BadSetup;
        }
        press(&mut h, modifiers, key);
        if (probe.effect)(&h) {
            return Driven::Handled;
        }
    }
    Driven::NotHandled
}

fn plain() -> Harness<'static, Shell> {
    let mut s = session();
    set(&mut s, "A1", "1250");
    select(&mut s, "A1", "");
    harness_for(s)
}
fn two_sheets_on_first() -> Harness<'static, Shell> {
    let mut s = session();
    add_sheet(&mut s, "Hai");
    let first = first_sheet_name(&s);
    sheet_command(&mut s, "sheet.activate", &first, None);
    harness_for(s)
}
fn two_sheets_on_second() -> Harness<'static, Shell> {
    let mut s = session();
    add_sheet(&mut s, "Hai");
    sheet_command(&mut s, "sheet.activate", "Hai", None);
    harness_for(s)
}
fn editing_text() -> Harness<'static, Shell> {
    let mut h = harness_for(session());
    type_text(&mut h, "x");
    h
}
fn editing_reference() -> Harness<'static, Shell> {
    let mut h = harness_for(session());
    type_text(&mut h, "=B2");
    press(&mut h, Modifiers::NONE, Key::End);
    h
}
fn hidden_row_inside_selection() -> Harness<'static, Shell> {
    let mut s = session();
    run(
        &mut s,
        "row.format",
        ParamValues::new()
            .with("range", ParamValue::Text("2:2".to_owned()))
            .with("visibility", ParamValue::Choice("hidden".to_owned())),
    );
    select(&mut s, "A1", "1:3");
    harness_for(s)
}
fn hidden_column_inside_selection() -> Harness<'static, Shell> {
    let mut s = session();
    run(
        &mut s,
        "column.format",
        ParamValues::new()
            .with("range", ParamValue::Text("B:B".to_owned()))
            .with("visibility", ParamValue::Choice("hidden".to_owned())),
    );
    select(&mut s, "A1", "A:C");
    harness_for(s)
}
fn whole_row_selected() -> Harness<'static, Shell> {
    let mut s = session();
    set(&mut s, "A2", "hai");
    set(&mut s, "A3", "ba");
    select(&mut s, "A2", "2:2");
    harness_for(s)
}
fn numbers_above_a_blank() -> Harness<'static, Shell> {
    let mut s = session();
    set(&mut s, "A1", "1");
    set(&mut s, "A2", "2");
    select(&mut s, "A3", "");
    harness_for(s)
}
fn small_table() -> Harness<'static, Shell> {
    let mut s = session();
    for (address, text) in [("A1", "Tên"), ("B1", "Điểm"), ("A2", "An"), ("B2", "9")] {
        set(&mut s, address, text);
    }
    select(&mut s, "A1", "");
    harness_for(s)
}

fn first_sheet<'a>(h: &'a Harness<'static, Shell>) -> &'a vietcell_model::sheet::Sheet {
    &book(h).sheets()[0]
}
fn a1_number_format(h: &Harness<'static, Shell>) -> String {
    let b = book(h);
    let id = first_sheet(h).cells.get(cell("A1")).style;
    b.styles.get(id).num_fmt.as_str().to_owned()
}
fn single_area(h: &Harness<'static, Shell>) -> Option<(u32, u32, u32, u32)> {
    match selection_areas(h).as_slice() {
        [area] => Some((
            area.top_row(),
            area.bottom_row(),
            area.left_column(),
            area.right_column(),
        )),
        _ => None,
    }
}

fn bindings() -> Vec<Binding> {
    let probe = |setup, presses, effect| {
        Some(Probe {
            setup,
            presses,
            effect,
        })
    };
    let mut all = vec![
        // The three requirements of this change, as the delta spells them.
        Binding {
            spellings: &["Ctrl+;"],
            probe: probe(plain, &[(CTRL, Key::Semicolon)], |h| {
                editable_texts(h)
                    .iter()
                    .any(|t| t.matches('/').count() == 2)
            }),
        },
        Binding {
            spellings: &["Ctrl+Shift+;", "Ctrl+:"],
            probe: probe(
                plain,
                &[
                    (CTRL_SHIFT, Key::Semicolon),
                    (CTRL_SHIFT, Key::Colon),
                    (CTRL, Key::Colon),
                ],
                |h| editable_texts(h).iter().any(|t| t.contains(':')),
            ),
        },
        Binding {
            spellings: &["Alt+Enter"],
            probe: probe(editing_text, &[(ALT, Key::Enter)], |h| {
                value_at(h.state(), "A1") == Value::Blank
                    && editable_texts(h).iter().any(|t| t.contains('\n'))
            }),
        },
        Binding {
            spellings: &["F4"],
            probe: probe(editing_reference, &[(Modifiers::NONE, Key::F4)], |h| {
                editable_texts(h).iter().any(|t| t == "=$B$2")
            }),
        },
        Binding {
            spellings: &["Ctrl+A"],
            probe: probe(small_table, &[(CTRL, Key::A)], |h| {
                matches!(
                    single_area(h),
                    Some((1, 2, 1, 2) | (1, MAX_ROW, 1, MAX_COLUMN))
                )
            }),
        },
        Binding {
            spellings: &["Ctrl+Space", "Ctrl+Dấu cách", "Ctrl+Phím cách"],
            probe: probe(plain, &[(CTRL, Key::Space)], |h| {
                single_area(h) == Some((1, MAX_ROW, 1, 1))
            }),
        },
        Binding {
            spellings: &["Shift+Space", "Shift+Dấu cách", "Shift+Phím cách"],
            probe: probe(plain, &[(SHIFT, Key::Space)], |h| {
                single_area(h) == Some((1, 1, 1, MAX_COLUMN))
            }),
        },
        Binding {
            spellings: &["Ctrl+PageDown", "Ctrl+Page Down", "Ctrl+PgDn"],
            probe: probe(two_sheets_on_first, &[(CTRL, Key::PageDown)], |h| {
                active_sheet(h) == "Hai"
            }),
        },
        Binding {
            spellings: &["Ctrl+PageUp", "Ctrl+Page Up", "Ctrl+PgUp"],
            probe: probe(two_sheets_on_second, &[(CTRL, Key::PageUp)], |h| {
                active_sheet(h) != "Hai"
            }),
        },
        Binding {
            spellings: &["Ctrl+9"],
            probe: probe(plain, &[(CTRL, Key::Num9)], |h| {
                first_sheet(h).row_hidden(1)
            }),
        },
        Binding {
            spellings: &["Ctrl+0"],
            probe: probe(plain, &[(CTRL, Key::Num0)], |h| {
                first_sheet(h).col_hidden(1)
            }),
        },
        Binding {
            spellings: &["Ctrl+Shift+9", "Ctrl+("],
            probe: probe(
                hidden_row_inside_selection,
                &[(CTRL_SHIFT, Key::Num9)],
                |h| !first_sheet(h).row_hidden(2),
            ),
        },
        Binding {
            spellings: &["Ctrl+Shift+0", "Ctrl+)"],
            probe: probe(
                hidden_column_inside_selection,
                &[(CTRL_SHIFT, Key::Num0)],
                |h| !first_sheet(h).col_hidden(2),
            ),
        },
        Binding {
            spellings: &["Ctrl+Plus", "Ctrl++", "Ctrl+Shift+="],
            probe: probe(
                whole_row_selected,
                &[
                    (CTRL, Key::Plus),
                    (CTRL_SHIFT, Key::Plus),
                    (CTRL_SHIFT, Key::Equals),
                ],
                |h| value_at(h.state(), "A3") == Value::text("hai"),
            ),
        },
        Binding {
            spellings: &["Ctrl+Minus", "Ctrl+-"],
            probe: probe(whole_row_selected, &[(CTRL, Key::Minus)], |h| {
                value_at(h.state(), "A2") == Value::text("ba")
            }),
        },
        Binding {
            spellings: &["Alt+="],
            probe: probe(numbers_above_a_blank, &[(ALT, Key::Equals)], |h| {
                formula_at(h, "A3").is_some()
                    || editable_texts(h)
                        .iter()
                        .any(|t| t.to_uppercase().starts_with("=SUM("))
            }),
        },
        Binding {
            spellings: &["Ctrl+T"],
            probe: probe(small_table, &[(CTRL, Key::T)], |h| {
                !first_sheet(h).tables.is_empty()
            }),
        },
        Binding {
            spellings: &["Ctrl+Shift+4", "Ctrl+$"],
            probe: probe(plain, &[(CTRL_SHIFT, Key::Num4)], |h| {
                a1_number_format(h).contains('₫')
            }),
        },
        Binding {
            spellings: &["Ctrl+Shift+5", "Ctrl+%"],
            probe: probe(plain, &[(CTRL_SHIFT, Key::Num5)], |h| {
                a1_number_format(h).contains('%')
            }),
        },
    ];
    // The shortcuts the proposal says already exist; the table must list every shortcut.
    for spelling in EXISTING {
        all.push(Binding {
            spellings: std::slice::from_ref(spelling),
            probe: None,
        });
    }
    all.push(Binding {
        spellings: &["mũi tên", "arrow"],
        probe: None,
    });
    all
}

/// The shortcuts the proposal lists as already handled before this change.
const EXISTING: &[&str] = &[
    "Ctrl+O",
    "Ctrl+S",
    "Ctrl+N",
    "Ctrl+Z",
    "Ctrl+Y",
    "Ctrl+F",
    "Ctrl+H",
    "Ctrl+K",
    "Ctrl+B",
    "Ctrl+I",
    "Ctrl+U",
    "Ctrl+D",
    "Ctrl+R",
    "Ctrl+`",
    "Ctrl+Shift+L",
    "F2",
    "F9",
];

fn normalised(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Scenario: Bảng phím tắt khớp với phím đã cài
///
/// Forward direction: every binding the spec names (and every shortcut the proposal says already
/// exists) is listed in `docs/keyboard-shortcuts.md`, and each binding of this change is driven
/// in the harness and must leave its command's effect. The reverse direction ("every handled key
/// is in the table") has no seam to enumerate the handled keys yet; see the test report.
#[test]
fn shortcut_table_matches_the_handled_keys() {
    let mut problems = Vec::new();

    // A shortcut that already works must register through the same driving code, or a failure
    // below could be the probe's fault rather than the interface's.
    let control = Probe {
        setup: plain,
        presses: &[(CTRL, Key::B)],
        effect: |h| {
            let b = book(h);
            b.styles
                .get(first_sheet(h).cells.get(cell("A1")).style)
                .font
                .bold
        },
    };
    if !matches!(drive(&control), Driven::Handled) {
        problems.push("control: Ctrl+B did not make A1 bold through the probe".to_owned());
    }

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("docs")
        .join("keyboard-shortcuts.md");
    let table = match std::fs::read_to_string(&path) {
        Ok(text) => Some(normalised(&text)),
        Err(e) => {
            problems.push(format!("docs/keyboard-shortcuts.md cannot be read: {e}"));
            None
        }
    };

    for binding in bindings() {
        let name = binding.spellings[0];
        if let Some(table) = &table
            && !binding
                .spellings
                .iter()
                .any(|spelling| table.contains(&normalised(spelling)))
        {
            problems.push(format!(
                "{name} is not listed in docs/keyboard-shortcuts.md"
            ));
        }
        if let Some(probe) = &binding.probe {
            match drive(probe) {
                Driven::Handled => {}
                Driven::NotHandled => {
                    problems.push(format!("{name} is not handled: its effect did not appear"));
                }
                Driven::BadSetup => {
                    problems.push(format!("{name}: the probe state already shows the effect"));
                }
            }
        }
    }

    assert!(
        problems.is_empty(),
        "the shortcut table and the handled keys disagree:\n  {}",
        problems.join("\n  "),
    );
}
