#![cfg(test)]
//! Scenario tests for `model/conditional-formatting-and-validation`, requirement "Ô chọn giữ giá
//! trị không phải TRUE/FALSE hiển thị đúng giá trị đó", written by the independent testing agent
//! from the delta of `fix-checkbox-on-number-cell-display` (RT-EDIT-14) before the fix exists.
//!
//! The export parts of these scenarios live here; the grid parts live in
//! `crates/ui/tests/it/fix_checkbox_on_number_cell_display_scenarios.rs`.
//!
//! - "Ô chọn trên ô có số và văn bản xuất ra đúng giá trị"
//! - "Ô chọn trên ô có số thập phân và số âm hiển thị theo General"
//! - "Ô chọn giữ TRUE/FALSE không đổi cách hiển thị" (CSV part)
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, Outcome, ParamValue, ParamValues},
};
use vietcell_io::text::{self, Encoding, TextOptions};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "vietcell-checkbox-display-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A new workbook under vi-VN.
fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    assert!(
        s.execute("file.new", ParamValues::new())
            .outcome
            .is_complete()
    );
    let locale = ParamValues::new().with("locale", ParamValue::Text("vi-VN".into()));
    assert_eq!(s.execute("data.setLocale", locale).outcome, Outcome::Done);
    s
}

fn run_ok(s: &mut Session, id: &str, pairs: &[(&str, &str)]) -> CommandOutcome {
    let spec = s
        .registry()
        .find(id)
        .unwrap_or_else(|| panic!("command `{id}` must be registered"));
    let params = ParamValues::from_text(spec.params, pairs.iter().map(|(k, v)| (*k, *v)))
        .unwrap_or_else(|e| panic!("parameters for `{id}` must be accepted: {e}"));
    let r = s.execute(id, params);
    assert!(
        r.outcome.is_complete(),
        "{id} {pairs:?} must succeed: {r:?}"
    );
    r
}

fn put(s: &mut Session, at: &str, text: &str) {
    run_ok(s, "cell.set", &[("cell", at), ("text", text)]);
}

/// Selects `range` and marks it as checkboxes, as Insert → Checkbox does.
fn checkbox(s: &mut Session, range: &str) {
    let first = range.split(':').next().unwrap();
    run_ok(s, "selection.set", &[("cell", first), ("range", range)]);
    run_ok(s, "insert.checkbox", &[]);
}

/// The fields of a CSV export of the active sheet, by cell address, read back as text.
fn exported(s: &mut Session) -> Vec<(CellAddr, String)> {
    let dir = Directory::new();
    let target = dir.0.join("out.csv");
    let target_text = target.display().to_string();
    run_ok(
        s,
        "file.exportCsv",
        &[("path", &target_text), ("delimiter", "semicolon")],
    );
    let bytes = std::fs::read(&target).unwrap();
    let read = text::read(
        &bytes,
        &TextOptions {
            encoding: Encoding::Auto,
            delimiter: Some(b';'),
            all_text: true,
            ..Default::default()
        },
    )
    .unwrap();
    read.0
        .workbook
        .sheets
        .first()
        .unwrap()
        .cells
        .iter()
        .map(|c| {
            let shown = match &c.value {
                Value::Text(t) => t.clone(),
                Value::Blank => String::new(),
                other => format!("{other:?}"),
            };
            (c.address, shown)
        })
        .collect()
}

fn field(fields: &[(CellAddr, String)], at: &str) -> String {
    let cell: CellAddr = at.parse().unwrap();
    fields
        .iter()
        .find(|(a, _)| *a == cell)
        .map_or_else(String::new, |(_, t)| t.clone())
}

fn assert_no_marker(fields: &[(CellAddr, String)]) {
    for (at, shown) in fields {
        let lower = shown.to_lowercase();
        assert!(
            !lower.contains("checkbox") && !lower.contains("c0eckbox"),
            "{at} must not show the checkbox marker as a number format: {shown:?}"
        );
    }
}

/// Scenario: Ô chọn trên ô có số và văn bản xuất ra đúng giá trị
#[test]
fn scenario_o_chon_tren_o_co_so_va_van_ban_xuat_ra_dung_gia_tri() {
    let mut s = session();
    put(&mut s, "A1", "10");
    put(&mut s, "A2", "Hà");
    checkbox(&mut s, "A1:A3");

    let fields = exported(&mut s);
    assert_no_marker(&fields);
    assert_eq!(field(&fields, "A1"), "10");
    assert_eq!(field(&fields, "A2"), "Hà");
    assert_eq!(field(&fields, "A3"), "FALSE");
}

/// Scenario: Ô chọn trên ô có số thập phân và số âm hiển thị theo General
#[test]
fn scenario_o_chon_tren_o_co_so_thap_phan_va_so_am_hien_thi_theo_general() {
    let mut plain = session();
    put(&mut plain, "B1", "1234,5");
    put(&mut plain, "B2", "-3");
    let general = exported(&mut plain);
    let expected = (field(&general, "B1"), field(&general, "B2"));
    assert!(
        !expected.0.is_empty() && !expected.1.is_empty(),
        "the General export must hold both values: {general:?}"
    );

    let mut s = session();
    put(&mut s, "B1", "1234,5");
    put(&mut s, "B2", "-3");
    checkbox(&mut s, "B1:B2");
    let fields = exported(&mut s);
    assert_no_marker(&fields);
    assert_eq!(
        (field(&fields, "B1"), field(&fields, "B2")),
        expected,
        "a checkbox cell holding a number exports exactly as General"
    );
}

/// Scenario: Ô chọn giữ TRUE/FALSE không đổi cách hiển thị (CSV part)
///
/// Expected to pass before the fix as well: it guards the unchanged TRUE/FALSE export.
#[test]
fn scenario_o_chon_giu_true_false_khong_doi_cach_hien_thi_khi_xuat() {
    let mut s = session();
    checkbox(&mut s, "C1");
    run_ok(&mut s, "cell.toggleCheckbox", &[("cell", "C1")]);

    let fields = exported(&mut s);
    assert_eq!(field(&fields, "C1"), "TRUE");
}
