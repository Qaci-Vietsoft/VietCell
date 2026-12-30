#![cfg(test)]
//! Scenario tests for `io/delimited-text`, requirement "Columns are typed on import with a
//! preview and per-column control", written by the independent testing agent from the delta of
//! `fix-csv-import-keeps-date-format` (RT-FILE-06) before the fix exists.
//!
//! - "Nhập CSV vào sổ đang mở giữ định dạng ngày"
//! - "Nhập CSV vào trang mới cũng giữ định dạng ngày, giờ và phần trăm"
//! - "Hoàn tác lần nhập CSV bỏ cả định dạng đã thêm"
//!
//! The shown text is computed through `vietcell_model::display::value` with the cell's number
//! format and the session's vi-VN conventions, the same path every display surface reads.
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, Outcome, ParamValue, ParamValues},
};
use vietcell_model::{Workbook, sheet::Sheet};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "vietcell-csv-import-date-format-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn write(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text.as_bytes()).unwrap();
        path.display().to_string()
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The file of the first scenario: column B is `Ngày` with two dates (vi-VN, UTF-8).
const DATES: &str = "Tên;Ngày\nAn;21/12/2026\nBình;03/04/2025\n";

/// The file of the second scenario: the same dates, a time column C and a percent column D. A
/// text column A and a plain-number column E are added so the "General" clause has a subject.
/// The file is semicolon-separated because `12,5%` holds the vi-VN decimal comma.
const MIXED: &str = "Tên;Ngày;Giờ;Tỷ lệ;Số lượng\nAn;21/12/2026;08:30:00;12,5%;42\nBình;03/04/2025;17:05:00;50%;7\n";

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

/// Runs a command from text parameters, the way the command line passes them.
fn run(s: &mut Session, id: &str, pairs: &[(&str, &str)]) -> CommandOutcome {
    let spec = s
        .registry()
        .find(id)
        .unwrap_or_else(|| panic!("command `{id}` must be registered"));
    let params = ParamValues::from_text(spec.params, pairs.iter().map(|(k, v)| (*k, *v)))
        .unwrap_or_else(|e| panic!("parameters for `{id}` must be accepted: {e}"));
    s.execute(id, params)
}

fn run_ok(s: &mut Session, id: &str, pairs: &[(&str, &str)]) -> CommandOutcome {
    let r = run(s, id, pairs);
    assert!(
        r.outcome.is_complete(),
        "{id} {pairs:?} must succeed: {r:?}"
    );
    r
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}

fn sheet<'a>(s: &'a Session, name: Option<&str>) -> &'a Sheet {
    let b = book(s);
    match name {
        None => b.sheets().first().unwrap(),
        Some(name) => b
            .sheets()
            .iter()
            .find(|sheet| sheet.name() == name)
            .unwrap_or_else(|| panic!("sheet `{name}` must exist")),
    }
}

fn addr(text: &str) -> CellAddr {
    text.parse().unwrap()
}

fn value(s: &Session, name: Option<&str>, at: &str) -> Value {
    sheet(s, name).cells.get(addr(at)).cached_value().clone()
}

fn code(s: &Session, name: Option<&str>, at: &str) -> String {
    let id = sheet(s, name).cells.get(addr(at)).style;
    book(s).styles.get(id).num_fmt.as_str().to_owned()
}

/// What the cell shows, under the session's locale and the document's date system.
fn shown(s: &Session, name: Option<&str>, at: &str) -> String {
    let locale = s.locale().expect("a locale").locale.clone();
    let borrowed = vietcell_model::display::Borrowed::new(&locale);
    let conventions = borrowed.conventions();
    vietcell_model::display::value(
        &value(s, name, at),
        &code(s, name, at),
        s.active_document().unwrap().date_system(),
        &conventions,
    )
}

fn is_general(code: &str) -> bool {
    code.is_empty() || code.eq_ignore_ascii_case("General")
}

fn number(v: &Value) -> f64 {
    match v {
        Value::Number(n) => *n,
        other => panic!("expected a number, got {other:?}"),
    }
}

/// Number formats of `cells` when the same file is opened with `file.open`.
fn opened_codes(path: &str, cells: &[&str]) -> Vec<String> {
    let mut s = session();
    run_ok(&mut s, "file.open", &[("path", path)]);
    cells.iter().map(|at| code(&s, None, at)).collect()
}

/// Scenario: Nhập CSV vào sổ đang mở giữ định dạng ngày
#[test]
fn scenario_nhap_csv_vao_so_dang_mo_giu_dinh_dang_ngay() {
    let dir = Directory::new();
    let path = dir.write("utf8.csv", DATES);
    let mut s = session();
    run_ok(&mut s, "file.importCsv", &[("path", &path)]);

    assert_eq!(value(&s, None, "B1"), Value::Text("Ngày".into()));
    run_ok(&mut s, "cell.set", &[("cell", "Z1"), ("text", "=DAY(B2)")]);
    run_ok(
        &mut s,
        "cell.set",
        &[("cell", "Z2"), ("text", "=MONTH(B2)")],
    );
    assert_eq!(value(&s, None, "Z1"), Value::Number(21.0), "=DAY(B2)");
    assert_eq!(value(&s, None, "Z2"), Value::Number(12.0), "=MONTH(B2)");

    assert_eq!(
        code(&s, None, "B2"),
        "dd/mm/yyyy",
        "B2 must carry the date format the reader assigned"
    );
    assert_eq!(code(&s, None, "B3"), "dd/mm/yyyy", "B3 date format");
    assert_eq!(shown(&s, None, "B2"), "21/12/2026");
    assert_eq!(shown(&s, None, "B3"), "03/04/2025");

    let opened = opened_codes(&path, &["B2", "B3"]);
    assert_eq!(
        vec![code(&s, None, "B2"), code(&s, None, "B3")],
        opened,
        "importCsv must give B2, B3 the same number format as file.open"
    );
}

/// Scenario: Nhập CSV vào trang mới cũng giữ định dạng ngày, giờ và phần trăm
#[test]
fn scenario_nhap_csv_vao_trang_moi_cung_giu_dinh_dang_ngay_gio_va_phan_tram() {
    let dir = Directory::new();
    let path = dir.write("mixed.csv", MIXED);
    let mut s = session();
    run_ok(
        &mut s,
        "file.importCsv",
        &[("path", &path), ("sheet", "Mới")],
    );

    let new = Some("Mới");
    assert_eq!(value(&s, new, "B1"), Value::Text("Ngày".into()));
    assert_eq!(value(&s, new, "D1"), Value::Text("Tỷ lệ".into()));

    assert_eq!(shown(&s, new, "B2"), "21/12/2026", "date cell");
    assert_eq!(shown(&s, new, "C2"), "08:30:00", "time cell");
    assert_eq!(shown(&s, new, "D2"), "12,50%", "percent cell");
    assert!(
        (number(&value(&s, new, "D2")) - 0.125).abs() < 1e-12,
        "percent value must be 0,125: {:?}",
        value(&s, new, "D2")
    );

    for at in ["A1", "A2", "A3", "E2", "E3"] {
        assert!(
            is_general(&code(&s, new, at)),
            "{at} (text or plain number) must stay General, got `{}`",
            code(&s, new, at)
        );
    }
    assert_eq!(value(&s, new, "A2"), Value::Text("An".into()));
    assert_eq!(value(&s, new, "E2"), Value::Number(42.0));
}

/// Scenario: Hoàn tác lần nhập CSV bỏ cả định dạng đã thêm (into the open sheet, whose target
/// cells held content and formats before the import).
#[test]
fn scenario_hoan_tac_lan_nhap_csv_bo_ca_dinh_dang_da_them() {
    let dir = Directory::new();
    let path = dir.write("mixed.csv", MIXED);
    let mut s = session();

    run_ok(&mut s, "cell.set", &[("cell", "B2"), ("text", "5")]);
    run_ok(&mut s, "selection.set", &[("cell", "B2"), ("range", "B2")]);
    run_ok(&mut s, "home.numberFormat", &[("code", "0.00")]);
    run_ok(&mut s, "cell.set", &[("cell", "C2"), ("text", "cũ")]);
    let before: Vec<(Value, String)> = ["A1", "B2", "C2", "D2", "E2"]
        .iter()
        .map(|at| (value(&s, None, at), code(&s, None, at)))
        .collect();
    assert_eq!(before[1], (Value::Number(5.0), "0.00".into()));

    run_ok(&mut s, "file.importCsv", &[("path", &path)]);
    assert_eq!(
        code(&s, None, "B2"),
        "dd/mm/yyyy",
        "precondition: the import must have added the date format"
    );
    assert_eq!(
        code(&s, None, "D2"),
        "0.00%",
        "precondition: percent format"
    );

    run_ok(&mut s, "history.undo", &[]);
    let after: Vec<(Value, String)> = ["A1", "B2", "C2", "D2", "E2"]
        .iter()
        .map(|at| (value(&s, None, at), code(&s, None, at)))
        .collect();
    assert_eq!(after, before, "one undo restores content and format");
}

/// Scenario: Hoàn tác lần nhập CSV bỏ cả định dạng đã thêm (the import of the second scenario,
/// into a new sheet). Whether the new sheet must disappear is a question for the PIC; this test
/// asks only that no imported content or format remains.
#[test]
fn scenario_hoan_tac_lan_nhap_csv_vao_trang_moi_bo_ca_dinh_dang_da_them() {
    let dir = Directory::new();
    let path = dir.write("mixed.csv", MIXED);
    let mut s = session();
    run_ok(
        &mut s,
        "file.importCsv",
        &[("path", &path), ("sheet", "Mới")],
    );
    assert_eq!(
        code(&s, Some("Mới"), "B2"),
        "dd/mm/yyyy",
        "precondition: the import must have added the date format"
    );

    run_ok(&mut s, "history.undo", &[]);
    if let Some(left) = book(&s).sheets().iter().find(|sheet| sheet.name() == "Mới") {
        for at in ["A1", "B2", "C2", "D2", "E2"] {
            let cell = left.cells.get(addr(at));
            assert_eq!(cell.cached_value(), &Value::Blank, "{at} after undo");
            assert!(
                is_general(book(&s).styles.get(cell.style).num_fmt.as_str()),
                "{at} keeps no imported format after undo"
            );
        }
    }
}
