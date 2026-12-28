#![cfg(test)]
//! Independent scenario tests for `fix-xlsx-sheet-settings-round-trip`, written from the
//! approved delta of `io/spreadsheet-package` ("Everything the model carries round-trips"):
//!
//! - Validation rules survive and still enforce
//! - The sheet view survives
//! - Outlines survive with their collapsed state
//! - Settings written by another application are read
//! - An unreadable setting is reported, not fatal
//!
//! Every test drives the real command surface (`file.saveAs` / `file.open`) and inspects the
//! public sheet model. Files "written by another application" are hand-crafted, uncompressed
//! (stored) ZIP packages built in this file so the test needs no extra dependency.

use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues, *},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{
    Workbook,
    sheet::{Sheet, outline::OutlineAxis, panes::FreezePoint},
    validation::{ErrorStyle, Validation, ValidationKind, ValidationMessage},
};

// ---------------------------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------------------------

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A temporary directory removed when the test ends.
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "vietcell-xlsx-settings-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Test-only fixture command: the product `data.validation` command has no parameters for the
/// error title/message, the input message or the drop-down flag, so this command decorates the
/// rules already on the first sheet with distinct, authored settings. It changes no product
/// code; it only writes public model fields through the normal command boundary.
fn decorate_validations(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed("no workbook");
    };
    let id = book.sheets()[0].id();
    let sheet = book.sheet_mut(id).unwrap();
    for rule in &mut sheet.validations {
        let first = rule.ranges[0].to_string();
        let (title, body, input, dropdown) = match first.as_str() {
            "B2:B10" => (
                "Sai lựa chọn",
                "Chỉ được chọn Có hoặc Không",
                Some(("Gợi ý", "Chọn một giá trị trong danh sách")),
                true,
            ),
            "G2:G10" => ("Ngoài danh sách", "Chỉ nhận Bắc, Trung, Nam", None, false),
            "C2:C10" => (
                "Số không hợp lệ",
                "Nhập số nguyên từ 1 đến 10",
                Some(("Số lượng", "Số nguyên 1–10")),
                true,
            ),
            "D2:D10" => (
                "Ngày ngoài năm 2026",
                "Ngày phải nằm trong năm 2026",
                Some(("Ngày", "Nhập ngày trong năm 2026")),
                true,
            ),
            "E2:E10" => ("Độ dài", "Từ 2 đến 5 ký tự", None, true),
            "F2:F10" => (
                "Công thức",
                "Giá trị phải lớn hơn 0",
                Some(("Điều kiện", "Phải lớn hơn 0")),
                true,
            ),
            _ => continue,
        };
        rule.message = ValidationMessage {
            title: title.to_owned(),
            body: body.to_owned(),
            authored: true,
        };
        rule.show_dropdown = dropdown;
        match input {
            Some((t, b)) => {
                rule.show_input_message = true;
                rule.input_title = t.to_owned();
                rule.input_body = b.to_owned();
            }
            None => {
                rule.show_input_message = false;
                rule.input_title = String::new();
                rule.input_body = String::new();
            }
        }
    }
    Outcome::Done
}

fn registry_with_fixture() -> Registry {
    let mut registry = cmd::workbook::registry().unwrap();
    registry
        .register(CommandSpec {
            id: CommandId::new("test.decorateValidations").unwrap(),
            label: "Fixture",
            description: "Fixture",
            menu: None,
            shortcut: None,
            params: &[],
            enabled: cmd::spec::needs_document,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run: decorate_validations,
        })
        .unwrap();
    registry
}

/// The session used to build the workbook before saving (may carry the fixture command).
fn authoring_session() -> Session {
    let mut s = Session::new(registry_with_fixture()).unwrap();
    run_ok(&mut s, "file.new", ParamValues::new());
    s
}

/// A plain production session, as a user reopening the file would have.
fn fresh_session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    run_ok(&mut s, "file.new", ParamValues::new());
    s
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) -> CommandOutcome {
    let out = s.execute(id, params);
    assert!(out.outcome.is_complete(), "{id} must succeed: {out:?}");
    out
}

fn path_param(path: &Path) -> ParamValues {
    ParamValues::new().with("path", ParamValue::Text(path.display().to_string()))
}

fn cell(text: &str) -> CellAddr {
    text.parse().unwrap()
}

fn select(s: &mut Session, address: &str) {
    run_ok(
        s,
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell(address))),
    );
}

fn set_cell(s: &mut Session, address: &str, text: &str) -> CommandOutcome {
    s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.to_owned())),
    )
}

fn first_sheet(s: &Session) -> &Sheet {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
        .sheets()
        .first()
        .unwrap()
}

fn sheet_by_name<'a>(s: &'a Session, name: &str) -> &'a Sheet {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
        .sheet_named(name)
        .unwrap_or_else(|| panic!("sheet `{name}` must exist"))
}

fn value_at(s: &Session, address: &str) -> Value {
    first_sheet(s)
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

fn save_and_reopen(s: &mut Session, dir: &Directory, name: &str) -> (Session, CommandOutcome) {
    let target = dir.file(name);
    run_ok(s, "file.saveAs", path_param(&target));
    assert!(target.is_file(), "the saved workbook must exist on disk");
    let mut reopened = fresh_session();
    let out = run_ok(&mut reopened, "file.open", path_param(&target));
    (reopened, out)
}

/// All warning text an open result carries: the raw message, its subject and the Vietnamese
/// rendering a user would see.
fn warning_texts(out: &CommandOutcome) -> Vec<String> {
    let mut texts: Vec<String> = out
        .outcome
        .warnings()
        .iter()
        .map(|w| format!("{} {}", w.message, w.about.clone().unwrap_or_default()))
        .collect();
    let shown = out.format(&Catalogue::vietnamese().unwrap());
    texts.extend(shown.warnings);
    texts.push(shown.text);
    texts
}

fn add_validation(s: &mut Session, range: &str, kind: &str, extra: &[(&str, &str)], mode: &str) {
    let mut params = ParamValues::new()
        .with("range", ParamValue::Text(range.to_owned()))
        .with("kind", ParamValue::Choice(kind.to_owned()))
        .with("mode", ParamValue::Choice(mode.to_owned()));
    for (name, value) in extra {
        params = params.with(*name, ParamValue::Text((*value).to_owned()));
    }
    run_ok(s, "data.validation", params);
}

fn rule_for<'a>(sheet: &'a Sheet, range: &str) -> Option<&'a Validation> {
    sheet
        .validations
        .iter()
        .find(|v| v.ranges.iter().any(|r| r.to_string() == range))
}

/// Builds the validation scenario's sheet: a list rule (stop), a second list rule without a
/// drop-down (information), a whole-number rule with bounds (stop), a date rule (warning), a
/// text-length rule (information) and a custom-formula rule (warning).
fn validation_workbook() -> Session {
    let mut s = authoring_session();
    add_validation(&mut s, "B2:B10", "list", &[("items", "Có,Không")], "stop");
    add_validation(
        &mut s,
        "G2:G10",
        "list",
        &[("items", "Bắc,Trung,Nam")],
        "info",
    );
    add_validation(
        &mut s,
        "C2:C10",
        "integer",
        &[("min", "1"), ("max", "10")],
        "stop",
    );
    add_validation(
        &mut s,
        "D2:D10",
        "date",
        &[("min", "01/01/2026"), ("max", "31/12/2026")],
        "warning",
    );
    add_validation(
        &mut s,
        "E2:E10",
        "length",
        &[("min", "2"), ("max", "5")],
        "info",
    );
    add_validation(
        &mut s,
        "F2:F10",
        "custom",
        &[("formula", "=A2>0")],
        "warning",
    );
    run_ok(&mut s, "test.decorateValidations", ParamValues::new());

    // The fixture must really hold what the scenario describes before anything is saved.
    let sheet = first_sheet(&s);
    assert_eq!(sheet.validations.len(), 6, "{:#?}", sheet.validations);
    let styles: Vec<ErrorStyle> = sheet.validations.iter().map(|v| v.error_style).collect();
    for style in [
        ErrorStyle::Stop,
        ErrorStyle::Warning,
        ErrorStyle::Information,
    ] {
        assert!(styles.contains(&style), "fixture must use {style:?}");
    }
    assert!(matches!(
        rule_for(sheet, "C2:C10").unwrap().kind,
        ValidationKind::Integer {
            min: Some(_),
            max: Some(_)
        }
    ));
    assert!(matches!(
        rule_for(sheet, "D2:D10").unwrap().kind,
        ValidationKind::Date { .. }
    ));
    assert!(matches!(
        rule_for(sheet, "E2:E10").unwrap().kind,
        ValidationKind::Length { .. }
    ));
    assert!(matches!(
        rule_for(sheet, "F2:F10").unwrap().kind,
        ValidationKind::Custom { .. }
    ));
    assert!(!rule_for(sheet, "G2:G10").unwrap().show_dropdown);
    assert!(rule_for(sheet, "B2:B10").unwrap().show_input_message);
    assert!(sheet.validations.iter().all(|v| v.message.authored));
    s
}

// ---------------------------------------------------------------------------------------------
// Scenario: Validation rules survive and still enforce
// ---------------------------------------------------------------------------------------------

/// Scenario: Validation rules survive and still enforce -- every rule covers the same ranges
/// with the same settings after save and reopen.
#[test]
fn scenario_validation_rules_survive_with_the_same_ranges_and_settings() {
    let dir = Directory::new();
    let mut s = validation_workbook();
    let before = first_sheet(&s).validations.clone();
    let (reopened, _) = save_and_reopen(&mut s, &dir, "Ràng buộc.xlsx");
    let after = &first_sheet(&reopened).validations;
    assert_eq!(
        after.len(),
        before.len(),
        "every rule must come back: before {before:#?}\nafter {after:#?}"
    );
    for rule in &before {
        let back = after
            .iter()
            .find(|v| v.ranges == rule.ranges)
            .unwrap_or_else(|| {
                panic!(
                    "no rule covers {:?} after reopening: {after:#?}",
                    rule.ranges
                )
            });
        assert_eq!(back, rule, "rule on {:?} changed across save", rule.ranges);
    }
}

/// Scenario: Validation rules survive and still enforce -- entering a value that breaks a stop
/// rule is still refused after reopening, and a valid value is still accepted.
#[test]
fn scenario_stop_rules_still_refuse_invalid_values_after_reopening() {
    let dir = Directory::new();
    let mut s = validation_workbook();
    let (mut reopened, _) = save_and_reopen(&mut s, &dir, "Chặn nhập.xlsx");

    let out = set_cell(&mut reopened, "C3", "11");
    assert!(
        !out.outcome.is_complete(),
        "11 breaks the stop rule 1..10 on C2:C10 and must be refused: {out:?}"
    );
    assert_eq!(value_at(&reopened, "C3"), Value::Blank);

    let out = set_cell(&mut reopened, "B3", "Có lẽ");
    assert!(
        !out.outcome.is_complete(),
        "a value outside the stop list on B2:B10 must be refused: {out:?}"
    );
    assert_eq!(value_at(&reopened, "B3"), Value::Blank);

    assert!(set_cell(&mut reopened, "C3", "7").outcome.is_complete());
    assert_eq!(value_at(&reopened, "C3"), Value::number(7.0));
}

// ---------------------------------------------------------------------------------------------
// Scenario: The sheet view survives
// ---------------------------------------------------------------------------------------------

/// Scenario: The sheet view survives -- frozen rows and columns, zoom, gridlines and headings.
#[test]
fn scenario_sheet_view_survives_freeze_zoom_gridlines_and_headings() {
    let dir = Directory::new();
    let mut s = authoring_session();
    run_ok(&mut s, "cell.set", {
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell("A1")))
            .with("text", ParamValue::Text("Tiêu đề".to_owned()))
    });
    select(&mut s, "C4");
    run_ok(&mut s, "view.freezePanes", ParamValues::new());
    run_ok(
        &mut s,
        "view.zoom",
        ParamValues::new().with("zoom", ParamValue::Number(135.0)),
    );
    run_ok(
        &mut s,
        "view.gridlines",
        ParamValues::new().with("on", ParamValue::Text("false".to_owned())),
    );
    run_ok(
        &mut s,
        "view.headings",
        ParamValues::new().with("on", ParamValue::Text("false".to_owned())),
    );

    let sheet = first_sheet(&s);
    let expected_freeze = Some(FreezePoint {
        frozen_rows: 3,
        frozen_cols: 2,
    });
    assert_eq!(sheet.freeze, expected_freeze, "fixture freeze");
    assert_eq!(sheet.view_zoom, 135, "fixture zoom");
    assert!(
        !sheet.show_gridlines && !sheet.show_headings,
        "fixture flags"
    );
    // A second sheet left at the defaults: the settings must stay on the sheet they belong to.
    let main_name = sheet.name().to_owned();
    run_ok(
        &mut s,
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text("Phụ lục".to_owned())),
    );
    let assert_defaults = |other: &Sheet, when: &str| {
        assert_eq!(other.freeze, None, "{when}: second sheet freeze");
        assert_eq!(other.view_zoom, 100, "{when}: second sheet zoom");
        assert!(other.show_gridlines, "{when}: second sheet gridlines");
        assert!(other.show_headings, "{when}: second sheet headings");
    };
    assert_defaults(sheet_by_name(&s, "Phụ lục"), "fixture");
    assert_eq!(sheet_by_name(&s, &main_name).view_zoom, 135, "fixture zoom");

    let (reopened, _) = save_and_reopen(&mut s, &dir, "Khung nhìn.xlsx");
    assert_defaults(sheet_by_name(&reopened, "Phụ lục"), "after reopening");
    let back = sheet_by_name(&reopened, &main_name);
    assert_eq!(
        back.freeze, expected_freeze,
        "frozen rows/columns must survive"
    );
    assert_eq!(back.view_zoom, 135, "zoom must survive");
    assert!(!back.show_gridlines, "hidden gridlines must stay hidden");
    assert!(!back.show_headings, "hidden headings must stay hidden");
    assert_eq!(value_at(&reopened, "A1"), Value::text("Tiêu đề"));
}

// ---------------------------------------------------------------------------------------------
// Scenario: Outlines survive with their collapsed state
// ---------------------------------------------------------------------------------------------

fn groups(axis: &OutlineAxis) -> Vec<(u32, u32, u8, bool)> {
    axis.iter()
        .map(|g| {
            (
                g.start,
                g.end,
                axis.group_depth(g.start, g.end),
                g.collapsed,
            )
        })
        .collect()
}

/// Scenario: Outlines survive with their collapsed state -- nested row groups, a column group,
/// one collapsed group with hidden detail, and summary rows above their details.
#[test]
fn scenario_outlines_survive_with_levels_collapsed_state_and_summary_position() {
    let dir = Directory::new();
    let mut s = authoring_session();
    for row in 1..=10 {
        assert!(
            set_cell(&mut s, &format!("A{row}"), &format!("Dòng {row}"))
                .outcome
                .is_complete()
        );
    }
    run_ok(
        &mut s,
        "data.outlineSettings",
        ParamValues::new().with("summaryBelow", ParamValue::Logical(false)),
    );
    let rows = |r: &str| ParamValues::new().with("rows", ParamValue::Text(r.to_owned()));
    run_ok(&mut s, "data.group", rows("2:9"));
    run_ok(&mut s, "data.group", rows("3:5"));
    run_ok(
        &mut s,
        "data.group",
        ParamValues::new().with("cols", ParamValue::Text("C:D".to_owned())),
    );
    run_ok(&mut s, "data.hideDetail", rows("3:5"));

    let sheet = first_sheet(&s);
    let row_groups = groups(&sheet.outlines.rows);
    let col_groups = groups(&sheet.outlines.cols);
    assert_eq!(sheet.outlines.rows.max_depth(), 2, "fixture must nest rows");
    assert!(
        row_groups.iter().any(|g| g.3) && row_groups.iter().any(|g| !g.3),
        "fixture must have one collapsed and one expanded row group: {row_groups:?}"
    );
    assert_eq!(col_groups.len(), 1, "fixture column group");
    assert!(!sheet.outlines.summary_below, "fixture summary above");
    let hidden_before: Vec<u32> = (1..=12)
        .filter(|l| sheet.lines.rows.is_hidden(*l))
        .collect();
    assert!(
        !hidden_before.is_empty(),
        "collapsing must hide detail rows"
    );
    let summary_right = sheet.outlines.summary_right;

    let (reopened, _) = save_and_reopen(&mut s, &dir, "Phân cấp.xlsx");
    let back = first_sheet(&reopened);
    assert_eq!(
        groups(&back.outlines.rows),
        row_groups,
        "row groups (span, level, collapsed) must survive"
    );
    assert_eq!(
        groups(&back.outlines.cols),
        col_groups,
        "column groups must survive"
    );
    let hidden_after: Vec<u32> = (1..=12).filter(|l| back.lines.rows.is_hidden(*l)).collect();
    assert_eq!(
        hidden_after, hidden_before,
        "the collapsed group's detail rows must still be hidden"
    );
    assert!(
        !back.outlines.summary_below,
        "summary rows above details must stay above"
    );
    assert_eq!(back.outlines.summary_right, summary_right);
}

// ---------------------------------------------------------------------------------------------
// Hand-crafted packages ("written by another application")
// ---------------------------------------------------------------------------------------------

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// An uncompressed (stored) ZIP archive holding `parts`.
fn stored_zip(parts: &[(&str, String)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    let dos_date: u16 = (46 << 9) | (12 << 5) | 28; // 2026-12-28
    for (name, body) in parts {
        let data = body.as_bytes();
        let crc = crc32(data);
        let size = u32::try_from(data.len()).unwrap();
        let name_len = u16::try_from(name.len()).unwrap();
        let offset = u32::try_from(out.len()).unwrap();
        out.extend_from_slice(&0x0403_4b50_u32.to_le_bytes());
        out.extend_from_slice(&20_u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0_u16.to_le_bytes()); // flags
        out.extend_from_slice(&0_u16.to_le_bytes()); // method: stored
        out.extend_from_slice(&0_u16.to_le_bytes()); // time
        out.extend_from_slice(&dos_date.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0_u16.to_le_bytes()); // extra
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);

        central.extend_from_slice(&0x0201_4b50_u32.to_le_bytes());
        central.extend_from_slice(&20_u16.to_le_bytes()); // made by
        central.extend_from_slice(&20_u16.to_le_bytes()); // needed
        central.extend_from_slice(&0_u16.to_le_bytes()); // flags
        central.extend_from_slice(&0_u16.to_le_bytes()); // method
        central.extend_from_slice(&0_u16.to_le_bytes()); // time
        central.extend_from_slice(&dos_date.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&name_len.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes()); // extra
        central.extend_from_slice(&0_u16.to_le_bytes()); // comment
        central.extend_from_slice(&0_u16.to_le_bytes()); // disk
        central.extend_from_slice(&0_u16.to_le_bytes()); // internal attrs
        central.extend_from_slice(&0_u32.to_le_bytes()); // external attrs
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let count = u16::try_from(parts.len()).unwrap();
    let central_offset = u32::try_from(out.len()).unwrap();
    let central_size = u32::try_from(central.len()).unwrap();
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50_u32.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&central_size.to_le_bytes());
    out.extend_from_slice(&central_offset.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out
}

const MAIN_NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// A minimal SpreadsheetML package whose single sheet is named `sheet_name`. `before_data` is
/// placed between `<sheetPr>`/`<sheetViews>`/`<sheetFormatPr>`/`<cols>` slots and `sheet_data`
/// is the inner XML of `<sheetData>`; `after_data` follows `</sheetData>`.
fn foreign_package(
    sheet_name: &str,
    before_data: &str,
    sheet_data: &str,
    after_data: &str,
) -> Vec<u8> {
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/></Types>"#;
    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
    let workbook = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="{MAIN_NS}" xmlns:r="{REL_NS}"><bookViews><workbookView/></bookViews><sheets><sheet name="{sheet_name}" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    );
    let workbook_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;
    let styles = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="{MAIN_NS}"><fonts count="1"><font><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#
    );
    let sheet = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="{MAIN_NS}" xmlns:r="{REL_NS}">{before_data}<sheetData>{sheet_data}</sheetData>{after_data}<pageMargins left="0.7" right="0.7" top="0.75" bottom="0.75" header="0.3" footer="0.3"/></worksheet>"#
    );
    stored_zip(&[
        ("[Content_Types].xml", content_types.to_owned()),
        ("_rels/.rels", root_rels.to_owned()),
        ("xl/workbook.xml", workbook),
        ("xl/_rels/workbook.xml.rels", workbook_rels.to_owned()),
        ("xl/styles.xml", styles),
        ("xl/worksheets/sheet1.xml", sheet),
    ])
}

fn open_bytes(dir: &Directory, name: &str, bytes: &[u8]) -> (Session, CommandOutcome) {
    let target = dir.file(name);
    std::fs::write(&target, bytes).unwrap();
    let mut s = fresh_session();
    let out = run_ok(&mut s, "file.open", path_param(&target));
    (s, out)
}

/// Opens a file that holds an unreadable setting. The spec only asks that "the file still
/// opens", so a partial outcome (opened, something skipped) is accepted as well as a complete
/// one; the document must be open on that path either way.
fn open_bytes_tolerant(dir: &Directory, name: &str, bytes: &[u8]) -> (Session, CommandOutcome) {
    let target = dir.file(name);
    std::fs::write(&target, bytes).unwrap();
    let mut s = fresh_session();
    let out = s.execute("file.open", path_param(&target));
    assert!(
        out.outcome.is_complete() || matches!(out.outcome, Outcome::Partial { .. }),
        "the file must still open: {out:?}"
    );
    assert_eq!(
        s.active_document()
            .and_then(|d| d.file())
            .and_then(|f| f.path.clone()),
        Some(target),
        "the opened document must be the damaged file"
    );
    (s, out)
}

fn inline(address: &str, text: &str) -> String {
    format!(r#"<c r="{address}" t="inlineStr"><is><t>{text}</t></is></c>"#)
}

/// The sheet a desktop spreadsheet application writes for the foreign-file scenario: rows 3..8
/// grouped at level 1 with rows 4..6 nested at level 2 and collapsed (summary above, so the
/// collapsed flag sits on row 3), columns C:D grouped, two rows and one column frozen, zoom
/// 85%, gridlines and headings hidden, and five validation rules.
fn foreign_settings_package() -> Vec<u8> {
    let before = r#"<sheetPr><outlinePr summaryBelow="0" summaryRight="1"/></sheetPr><dimension ref="A1:G10"/><sheetViews><sheetView showGridLines="0" showRowColHeaders="0" zoomScale="85" zoomScaleNormal="85" workbookViewId="0"><pane xSplit="1" ySplit="2" topLeftCell="B3" activePane="bottomRight" state="frozen"/><selection pane="topRight" activeCell="B1" sqref="B1"/><selection pane="bottomLeft" activeCell="A3" sqref="A3"/><selection pane="bottomRight" activeCell="B3" sqref="B3"/></sheetView></sheetViews><sheetFormatPr defaultRowHeight="15" outlineLevelRow="2" outlineLevelCol="1"/><cols><col min="3" max="4" width="9.140625" outlineLevel="1"/></cols>"#;
    let mut data = String::new();
    data.push_str(&format!(r#"<row r="1">{}</row>"#, inline("A1", "Bảng kê")));
    data.push_str(&format!(r#"<row r="2">{}</row>"#, inline("A2", "Tiêu đề")));
    data.push_str(&format!(
        r#"<row r="3" outlineLevel="1" collapsed="1">{}</row>"#,
        inline("A3", "Tổng nhóm")
    ));
    for r in 4..=6 {
        data.push_str(&format!(
            r#"<row r="{r}" outlineLevel="2" hidden="1">{}</row>"#,
            inline(&format!("A{r}"), "Chi tiết")
        ));
    }
    for r in 7..=8 {
        data.push_str(&format!(
            r#"<row r="{r}" outlineLevel="1">{}</row>"#,
            inline(&format!("A{r}"), "Mục")
        ));
    }
    let after = r#"<dataValidations count="6"><dataValidation type="list" allowBlank="1" showInputMessage="1" showErrorMessage="1" errorTitle="Sai lựa chọn" error="Chỉ được chọn Có hoặc Không" promptTitle="Gợi ý" prompt="Chọn trong danh sách" sqref="B2:B10"><formula1>"Có,Không"</formula1></dataValidation><dataValidation type="list" allowBlank="1" showDropDown="1" showErrorMessage="1" errorStyle="information" sqref="G2:G10"><formula1>"Bắc,Trung,Nam"</formula1></dataValidation><dataValidation type="whole" errorStyle="warning" allowBlank="1" showErrorMessage="1" errorTitle="Số lượng" error="Từ 1 đến 100" sqref="C2:C10 E2:E3"><formula1>1</formula1><formula2>100</formula2></dataValidation><dataValidation type="date" operator="between" allowBlank="1" showErrorMessage="1" sqref="D2:D10"><formula1>46023</formula1><formula2>46387</formula2></dataValidation><dataValidation type="textLength" errorStyle="information" allowBlank="1" showErrorMessage="1" sqref="F2:F10"><formula1>2</formula1><formula2>5</formula2></dataValidation><dataValidation type="custom" allowBlank="1" showErrorMessage="1" sqref="H2:H10"><formula1>ISNUMBER(H2)</formula1></dataValidation></dataValidations>"#;
    foreign_package("Dữ liệu", before, &data, after)
}

/// Control (not a scenario): a hand-crafted package without any of the settings opens on the
/// current code and its cell text reads. If this fails, the package builder is at fault and the
/// foreign-file scenario results below say nothing about the feature.
#[test]
fn control_hand_crafted_package_without_settings_opens() {
    let dir = Directory::new();
    let bytes = foreign_package(
        "Dữ liệu",
        "",
        &format!(r#"<row r="1">{}</row>"#, inline("A1", "Xin chào")),
        "",
    );
    let (s, _) = open_bytes(&dir, "Đối chứng.xlsx", &bytes);
    assert_eq!(first_sheet(&s).name(), "Dữ liệu");
    assert_eq!(value_at(&s, "A1"), Value::text("Xin chào"));
}

/// Control (not a scenario): the settings package itself opens and its cells read, so the
/// foreign-file scenario fails only on the settings it asserts.
#[test]
fn control_hand_crafted_settings_package_opens_with_its_cells() {
    let dir = Directory::new();
    let (s, _) = open_bytes(&dir, "Ứng dụng khác.xlsx", &foreign_settings_package());
    assert_eq!(first_sheet(&s).name(), "Dữ liệu");
    assert_eq!(value_at(&s, "A1"), Value::text("Bảng kê"));
    assert_eq!(value_at(&s, "A5"), Value::text("Chi tiết"));
}

/// Scenario: Settings written by another application are read -- validation rules.
#[test]
fn scenario_foreign_file_validation_rules_are_read() {
    let dir = Directory::new();
    let (s, _) = open_bytes(&dir, "Ứng dụng khác.xlsx", &foreign_settings_package());
    let sheet = first_sheet(&s);
    assert_eq!(sheet.validations.len(), 6, "{:#?}", sheet.validations);

    let list = rule_for(sheet, "B2:B10").expect("list rule on B2:B10");
    assert_eq!(
        list.kind,
        ValidationKind::List {
            items: vec!["Có".to_owned(), "Không".to_owned()]
        }
    );
    assert_eq!(list.error_style, ErrorStyle::Stop);
    assert_eq!(list.message.title, "Sai lựa chọn");
    assert_eq!(list.message.body, "Chỉ được chọn Có hoặc Không");
    assert!(list.message.authored);
    assert!(
        list.show_dropdown,
        "no showDropDown attribute means the arrow is shown"
    );
    assert!(list.show_input_message);
    assert_eq!(list.input_title, "Gợi ý");
    assert_eq!(list.input_body, "Chọn trong danh sách");

    let hidden_arrow = rule_for(sheet, "G2:G10").expect("list rule on G2:G10");
    assert!(
        !hidden_arrow.show_dropdown,
        "showDropDown=\"1\" means the in-cell arrow is suppressed"
    );
    assert_eq!(hidden_arrow.error_style, ErrorStyle::Information);
    assert!(!hidden_arrow.show_input_message);

    let whole = rule_for(sheet, "C2:C10").expect("whole-number rule on C2:C10");
    assert_eq!(
        whole
            .ranges
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        vec!["C2:C10".to_owned(), "E2:E3".to_owned()],
        "a space-separated sqref covers every listed range"
    );
    assert_eq!(
        whole.kind,
        ValidationKind::Integer {
            min: Some(1.0),
            max: Some(100.0)
        }
    );
    assert_eq!(whole.error_style, ErrorStyle::Warning);
    assert_eq!(whole.message.title, "Số lượng");
    assert_eq!(whole.message.body, "Từ 1 đến 100");

    let date = rule_for(sheet, "D2:D10").expect("date rule on D2:D10");
    assert_eq!(
        date.kind,
        ValidationKind::Date {
            min: Some(46023.0),
            max: Some(46387.0)
        }
    );
    assert_eq!(date.error_style, ErrorStyle::Stop);

    let length = rule_for(sheet, "F2:F10").expect("text-length rule on F2:F10");
    assert_eq!(
        length.kind,
        ValidationKind::Length {
            min: Some(2),
            max: Some(5)
        }
    );
    assert_eq!(length.error_style, ErrorStyle::Information);

    let custom = rule_for(sheet, "H2:H10").expect("custom rule on H2:H10");
    match &custom.kind {
        ValidationKind::Custom { formula } => assert!(
            formula.to_ascii_uppercase().contains("ISNUMBER(H2)"),
            "custom formula must be kept: {formula}"
        ),
        other => panic!("H2:H10 must be a custom rule, got {other:?}"),
    }
}

/// Scenario: Settings written by another application are read -- a rule read from another
/// application's file enforces like one entered in VietCell.
#[test]
fn scenario_foreign_file_stop_rule_enforces() {
    let dir = Directory::new();
    let (mut s, _) = open_bytes(&dir, "Ứng dụng khác.xlsx", &foreign_settings_package());
    let out = set_cell(&mut s, "B4", "Có lẽ");
    assert!(
        !out.outcome.is_complete(),
        "the stop list rule on B2:B10 must refuse a value outside it: {out:?}"
    );
    assert_eq!(value_at(&s, "B4"), Value::Blank);
}

/// Scenario: Settings written by another application are read -- frozen panes, zoom,
/// gridlines and headings.
#[test]
fn scenario_foreign_file_sheet_view_is_read() {
    let dir = Directory::new();
    let (s, _) = open_bytes(&dir, "Ứng dụng khác.xlsx", &foreign_settings_package());
    let sheet = first_sheet(&s);
    assert_eq!(
        sheet.freeze,
        Some(FreezePoint {
            frozen_rows: 2,
            frozen_cols: 1
        }),
        "pane xSplit=1 ySplit=2 state=frozen"
    );
    assert_eq!(sheet.view_zoom, 85, "zoomScale=85");
    assert!(!sheet.show_gridlines, "showGridLines=0");
    assert!(!sheet.show_headings, "showRowColHeaders=0");
}

/// Scenario: Settings written by another application are read -- outlines with their levels,
/// collapsed state and summary position.
#[test]
fn scenario_foreign_file_outlines_are_read() {
    let dir = Directory::new();
    let (s, _) = open_bytes(&dir, "Ứng dụng khác.xlsx", &foreign_settings_package());
    let sheet = first_sheet(&s);
    assert_eq!(
        groups(&sheet.outlines.rows),
        vec![(3, 8, 1, false), (4, 6, 2, true)],
        "rows 3..8 at level 1, rows 4..6 at level 2 and collapsed"
    );
    assert_eq!(
        groups(&sheet.outlines.cols),
        vec![(3, 4, 1, false)],
        "columns C:D at level 1"
    );
    for line in 4..=6 {
        assert!(sheet.lines.rows.is_hidden(line), "detail row {line} hidden");
    }
    for line in [1, 2, 3, 7, 8] {
        assert!(!sheet.lines.rows.is_hidden(line), "row {line} visible");
    }
    assert!(!sheet.outlines.summary_below, "summaryBelow=0");
    assert!(sheet.outlines.summary_right, "summaryRight=1");
}

// ---------------------------------------------------------------------------------------------
// Scenario: An unreadable setting is reported, not fatal
// ---------------------------------------------------------------------------------------------

/// Whether `text` names line `n` as a stand-alone number (not as part of a larger number).
fn mentions_number(text: &str, n: u32) -> bool {
    let needle = n.to_string();
    text.match_indices(&needle).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + needle.len()..].chars().next();
        !before.is_some_and(|c| c.is_ascii_digit()) && !after.is_some_and(|c| c.is_ascii_digit())
    })
}

fn assert_warns_about(out: &CommandOutcome, sheet: &str, what: impl Fn(&str) -> bool, label: &str) {
    let texts = warning_texts(out);
    assert!(
        texts.iter().any(|t| t.contains(sheet) && what(t)),
        "the open result must warn naming sheet `{sheet}` and {label}; got {texts:#?}"
    );
}

const GOOD_RULE: &str = r#"<dataValidation type="whole" allowBlank="1" showErrorMessage="1" sqref="B2:B5"><formula1>1</formula1><formula2>10</formula2></dataValidation>"#;

/// Scenario: An unreadable setting is reported, not fatal -- a validation rule whose formula
/// cannot be parsed is skipped with a warning naming the sheet and range; the rest loads.
#[test]
fn scenario_unparsable_validation_formula_is_skipped_with_a_warning() {
    let dir = Directory::new();
    let after = format!(
        r#"<dataValidations count="2">{GOOD_RULE}<dataValidation type="whole" allowBlank="1" showErrorMessage="1" sqref="D2:D5"><formula1>((1+</formula1><formula2>10</formula2></dataValidation></dataValidations>"#
    );
    let bytes = foreign_package(
        "Báo cáo",
        "",
        &format!(r#"<row r="1">{}</row>"#, inline("A1", "Vẫn mở được")),
        &after,
    );
    let (s, out) = open_bytes_tolerant(&dir, "Hỏng một phần.xlsx", &bytes);
    let sheet = first_sheet(&s);
    assert_eq!(value_at(&s, "A1"), Value::text("Vẫn mở được"));
    assert!(
        rule_for(sheet, "D2:D5").is_none(),
        "the unreadable rule must be skipped"
    );
    let good = rule_for(sheet, "B2:B5").expect("the readable rule must still load");
    assert_eq!(
        good.kind,
        ValidationKind::Integer {
            min: Some(1.0),
            max: Some(10.0)
        }
    );
    assert_warns_about(&out, "Báo cáo", |t| t.contains("D2:D5"), "range D2:D5");
}

/// Scenario: An unreadable setting is reported, not fatal -- a validation rule of an unknown
/// type is skipped with a warning naming the sheet and range; the rest loads.
#[test]
fn scenario_uninterpretable_validation_type_is_skipped_with_a_warning() {
    let dir = Directory::new();
    let after = format!(
        r#"<dataValidations count="2">{GOOD_RULE}<dataValidation type="bogusKind" allowBlank="1" showErrorMessage="1" sqref="E2:E5"><formula1>1</formula1></dataValidation></dataValidations>"#
    );
    let bytes = foreign_package(
        "Báo cáo",
        "",
        &format!(r#"<row r="1">{}</row>"#, inline("A1", "Vẫn mở được")),
        &after,
    );
    let (s, out) = open_bytes_tolerant(&dir, "Kiểu lạ.xlsx", &bytes);
    let sheet = first_sheet(&s);
    assert_eq!(value_at(&s, "A1"), Value::text("Vẫn mở được"));
    assert!(
        rule_for(sheet, "E2:E5").is_none(),
        "the unknown rule must be skipped"
    );
    assert!(
        rule_for(sheet, "B2:B5").is_some(),
        "the readable rule must still load"
    );
    assert_warns_about(&out, "Báo cáo", |t| t.contains("E2:E5"), "range E2:E5");
}

/// Scenario: An unreadable setting is reported, not fatal -- an outline entry that cannot be
/// interpreted (a non-numeric outline level) is skipped with a warning naming the sheet and the
/// row; the valid groups and the cells still load.
#[test]
fn scenario_uninterpretable_outline_entry_is_skipped_with_a_warning() {
    let dir = Directory::new();
    let before = r#"<sheetFormatPr defaultRowHeight="15" outlineLevelRow="1"/>"#;
    let mut data = format!(r#"<row r="1">{}</row>"#, inline("A1", "Vẫn mở được"));
    for r in 2..=4 {
        data.push_str(&format!(
            r#"<row r="{r}" outlineLevel="1">{}</row>"#,
            inline(&format!("A{r}"), "Nhóm")
        ));
    }
    data.push_str(&format!(
        r#"<row r="7" outlineLevel="abc">{}</row>"#,
        inline("A7", "Cấp lạ")
    ));
    let bytes = foreign_package("Báo cáo", before, &data, "");
    let (s, out) = open_bytes_tolerant(&dir, "Phân cấp lạ.xlsx", &bytes);
    let sheet = first_sheet(&s);
    assert_eq!(value_at(&s, "A1"), Value::text("Vẫn mở được"));
    assert_eq!(value_at(&s, "A7"), Value::text("Cấp lạ"));
    assert_eq!(
        groups(&sheet.outlines.rows),
        vec![(2, 4, 1, false)],
        "the readable group 2..4 must load and row 7 must not join any group"
    );
    assert_warns_about(&out, "Báo cáo", |t| mentions_number(t, 7), "row 7");
}
