#![cfg(test)]
//! QA-RT: round-trip tests. A fixture workbook is built through commands, saved, the session is
//! dropped (the workbook is closed), the file is reopened in a fresh session, and everything in
//! the format's supported scope is compared: values, value types, formulas, number formats,
//! bold, merged cells, defined names, and sheet names and order.

mod qa_common;
use qa_common::*;
use vietcell_core::value::Value;
use vietcell_engine::{
    Session,
    cmd::{ParamValue, ParamValues},
};
use vietcell_model::{Workbook, cells::CellContent};

/// Text chosen to break naive handling: combining marks vs precomposed, zero-width joiners,
/// right-to-left, emoji outside the BMP, XML-special characters, leading apostrophe-like text,
/// leading/trailing spaces and a newline inside a cell.
const AWKWARD: &[(&str, &str)] = &[
    ("A2", "Nguyễn Văn Ánh"),
    ("A3", "Trần Thị Ượt"),
    ("A4", "Đặng Quốc Đạt"),
    ("A5", "Họ tên có <thẻ> & \"ngoặc\""),
    ("A6", "emoji 🇻🇳 😀 𝔘"),
    ("A7", "RTL مرحبا"),
    ("A8", "zero\u{200B}width\u{200D}joiner"),
    ("A9", "  khoảng trắng hai đầu  "),
    ("A11", "dòng 1\ndòng 2"),
];

fn build_fixture() -> Session {
    let mut s = session("vi-VN");
    let first = first_sheet(&s).name().to_owned();
    ok(
        &mut s,
        "sheet.rename",
        ParamValues::new()
            .with("sheet", ParamValue::Text(first))
            .with("name", ParamValue::Text("Dữ liệu".into())),
    );
    put(&mut s, "A1", "Họ và tên");
    put(&mut s, "B1", "Doanh thu");
    put(&mut s, "C1", "Ngày");
    put(&mut s, "D1", "Tỷ lệ");
    for (address, text) in AWKWARD {
        put(&mut s, address, text);
    }
    // Numbers: integers, negatives, decimals (vi-VN entry), large and tiny magnitudes.
    put(&mut s, "B2", "1.250.000");
    put(&mut s, "B3", "-3.500,75");
    put(&mut s, "B4", "0,1");
    put(&mut s, "B5", "123456789012");
    put(&mut s, "B6", "0,000001");
    // B7 left blank on purpose.
    put(&mut s, "B8", "=SUM(B2:B6)");
    put(&mut s, "B9", "=AVERAGE(B2:B4)");
    put(&mut s, "B11", "=IF(B3<0;\"âm\";\"dương\")");
    // Dates entered the Vietnamese way, with an explicit date format.
    put(&mut s, "C2", "29/02/2024");
    put(&mut s, "C3", "01/01/1900");
    put(&mut s, "C4", "31/12/2099");
    select(&mut s, "C2", "C2:C4");
    ok(
        &mut s,
        "home.numberFormat",
        ParamValues::new().with("code", ParamValue::Text("dd/mm/yyyy".into())),
    );
    // Percentages and a logical value.
    put(&mut s, "D2", "12,5%");
    put(&mut s, "D3", "TRUE");
    put(&mut s, "D4", "=1/0");
    // Bold header and a merged title row.
    select(&mut s, "A1", "A1:D1");
    ok(&mut s, "home.bold", ParamValues::new());
    put(&mut s, "A10", "Tiêu đề gộp");
    select(&mut s, "A10", "A10:C10");
    ok(&mut s, "home.mergeCells", ParamValues::new());
    // A defined name and a formula that uses it.
    select(&mut s, "B2", "B2:B4");
    ok(
        &mut s,
        "formula.defineName",
        ParamValues::new()
            .with("name", ParamValue::Text("DoanhThu".into()))
            .with("definition", ParamValue::Text(String::new())),
    );
    put(&mut s, "E2", "=SUM(DoanhThu)");
    // A second sheet with cross-sheet references.
    ok(
        &mut s,
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text("Tổng hợp".into())),
    );
    ok(
        &mut s,
        "sheet.activate",
        ParamValues::new().with("sheet", ParamValue::Text("Tổng hợp".into())),
    );
    put(&mut s, "A1", "='Dữ liệu'!B2*2");
    put(&mut s, "A2", "=SUM('Dữ liệu'!B2:B4)");
    put(&mut s, "A3", "Tổng kết quý I");
    s
}

/// Everything in the round-trip scope of one cell.
#[derive(Debug, PartialEq)]
struct CellView {
    value: String,
    formula: Option<String>,
    num_fmt: String,
    bold: bool,
}

fn cells_of(book: &Workbook) -> Vec<(String, String, CellView)> {
    let mut out = Vec::new();
    for sheet in book.sheets() {
        for (address, cell) in sheet.cells.iter() {
            let style = book.styles.get(cell.style);
            let formula = match &cell.content {
                CellContent::Formula { source, .. } => Some(source.clone()),
                _ => None,
            };
            out.push((
                sheet.name().to_owned(),
                address.to_string(),
                CellView {
                    value: show(cell.cached_value()),
                    formula,
                    num_fmt: style.num_fmt.as_str().to_owned(),
                    bold: style.font.bold,
                },
            ));
        }
    }
    out.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    out
}

fn reopen(path: &std::path::Path) -> Session {
    let mut fresh = Session::new(vietcell_engine::cmd::workbook::registry().unwrap()).unwrap();
    ok(
        &mut fresh,
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text("vi-VN".into())),
    );
    ok(&mut fresh, "file.open", path_param(path));
    fresh
}

fn diff(before: &Workbook, after: &Workbook) -> Vec<String> {
    let mut problems = Vec::new();
    let names = |b: &Workbook| {
        b.sheets()
            .iter()
            .map(|s| s.name().to_owned())
            .collect::<Vec<_>>()
    };
    if names(before) != names(after) {
        problems.push(format!("sheets {:?} -> {:?}", names(before), names(after)));
    }
    let a = cells_of(before);
    let b = cells_of(after);
    for (sheet, address, view) in &a {
        match b.iter().find(|(s, ad, _)| s == sheet && ad == address) {
            None => problems.push(format!("{sheet}!{address}: lost ({view:?})")),
            Some((_, _, other)) if other != view => {
                problems.push(format!("{sheet}!{address}: {view:?} -> {other:?}"))
            }
            _ => {}
        }
    }
    for (sheet, address, view) in &b {
        if !a.iter().any(|(s, ad, _)| s == sheet && ad == address) {
            problems.push(format!(
                "{sheet}!{address}: appeared from nowhere ({view:?})"
            ));
        }
    }
    for (bs, as_) in before.sheets().iter().zip(after.sheets()) {
        let mut m1: Vec<String> = bs.merges.areas().map(|r| r.to_string()).collect();
        let mut m2: Vec<String> = as_.merges.areas().map(|r| r.to_string()).collect();
        m1.sort();
        m2.sort();
        if m1 != m2 {
            problems.push(format!("{} merges {m1:?} -> {m2:?}", bs.name()));
        }
    }
    let defined = |b: &Workbook| {
        let mut v: Vec<(String, String)> = b
            .names
            .iter()
            .filter(|n| !n.name.starts_with('_'))
            .map(|n| (n.name.clone(), n.formula.clone()))
            .collect();
        v.sort();
        v
    };
    if defined(before) != defined(after) {
        problems.push(format!(
            "names {:?} -> {:?}",
            defined(before),
            defined(after)
        ));
    }
    problems
}

/// QA-RT-001: XLSX save, close, reopen keeps everything in scope.
#[test]
fn qa_rt_xlsx_round_trip_keeps_the_fixture_intact() {
    let s = build_fixture();
    let before = book(&s).clone();
    let dir = TempDir::new("rt");
    let file = dir.file("fixture.xlsx");
    let mut s = s;
    ok(&mut s, "file.saveAs", path_param(&file));
    drop(s);
    let reopened = reopen(&file);
    let problems = diff(&before, book(&reopened));
    for p in &problems {
        println!("QA-RT-001 diff: {p}");
    }
    assert!(
        problems.is_empty(),
        "{} difference(s):\n{}",
        problems.len(),
        problems.join("\n")
    );
}

/// QA-RT-002: saving twice in a row produces the same workbook (save is idempotent).
#[test]
fn qa_rt_xlsx_second_save_changes_nothing() {
    let mut s = build_fixture();
    let dir = TempDir::new("rt2");
    let first = dir.file("a.xlsx");
    let second = dir.file("b.xlsx");
    ok(&mut s, "file.saveAs", path_param(&first));
    let mut reopened = reopen(&first);
    let once = book(&reopened).clone();
    ok(&mut reopened, "file.saveAs", path_param(&second));
    let twice = reopen(&second);
    let problems = diff(&once, book(&twice));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// QA-RT-003: formulas still compute the same results after reopening.
#[test]
fn qa_rt_formulas_recompute_to_the_same_results_after_reopen() {
    let mut s = build_fixture();
    let dir = TempDir::new("rt3");
    let file = dir.file("calc.xlsx");
    ok(&mut s, "file.saveAs", path_param(&file));
    let mut reopened = reopen(&file);
    ok(&mut reopened, "formula.recalculate", ParamValues::new());
    for address in ["B8", "B9", "B11", "E2"] {
        assert_eq!(
            show(&value_on(&s, "Dữ liệu", address)),
            show(&value_on(&reopened, "Dữ liệu", address)),
            "Dữ liệu!{address}"
        );
    }
    for address in ["A1", "A2"] {
        assert_eq!(
            show(&value_on(&s, "Tổng hợp", address)),
            show(&value_on(&reopened, "Tổng hợp", address)),
            "Tổng hợp!{address}"
        );
    }
}

/// QA-RT-004: CSV keeps every value of the active sheet (CSV carries values only).
#[test]
fn qa_rt_csv_round_trip_keeps_values() {
    let mut s = session("vi-VN");
    let rows = [
        ["Họ tên", "Điểm", "Ghi chú"],
        ["Nguyễn Văn Ánh", "8,5", "giỏi; chăm"],
        ["Trần \"Ượt\"", "-1", "dòng 1\ndòng 2"],
    ];
    for (r, row) in rows.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            put(&mut s, &format!("{}{}", (b'A' + c as u8) as char, r + 1), v);
        }
    }
    let before: Vec<String> = (1..=3)
        .flat_map(|r| ["A", "B", "C"].map(|c| format!("{c}{r}")))
        .map(|a| show(&value(&s, &a)))
        .collect();
    let dir = TempDir::new("rtcsv");
    let file = dir.file("bang.csv");
    ok(&mut s, "file.exportCsv", path_param(&file));
    let reopened = reopen(&file);
    let after: Vec<String> = (1..=3)
        .flat_map(|r| ["A", "B", "C"].map(|c| format!("{c}{r}")))
        .map(|a| show(&value(&reopened, &a)))
        .collect();
    assert_eq!(before, after);
}

/// QA-RT-006: ODS export is documented as "Export active sheet as ODS" and writes values
/// (`vietcell_io::ods::write_values`), so the comparison covers the active sheet's values only.
#[test]
fn qa_rt_ods_export_keeps_the_active_sheets_values() {
    let mut s = build_fixture();
    ok(
        &mut s,
        "sheet.activate",
        ParamValues::new().with("sheet", ParamValue::Text("Dữ liệu".into())),
    );
    let dir = TempDir::new("rtods");
    let file = dir.file("fixture.ods");
    ok(&mut s, "file.exportOds", path_param(&file));
    let reopened = reopen(&file);
    let mut problems = Vec::new();
    for (address, _) in AWKWARD {
        let (want, got) = (value_on(&s, "Dữ liệu", address), value(&reopened, address));
        if show(&want) != show(&got) {
            problems.push(format!("{address}: {} -> {}", show(&want), show(&got)));
        }
    }
    for address in ["B2", "B3", "B4", "B5", "B6", "B8", "C2", "D2", "D3"] {
        let (want, got) = (value_on(&s, "Dữ liệu", address), value(&reopened, address));
        if show(&want) != show(&got) {
            problems.push(format!("{address}: {} -> {}", show(&want), show(&got)));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// QA-RT-005: the cached value of a formula survives even if the file is read without
/// recalculating (what another application would show before recalculation).
#[test]
fn qa_rt_cached_formula_values_are_written_to_the_file() {
    let s = build_fixture();
    let bytes = vietcell_io::spreadsheet::write(&vietcell_engine::cmd::file::export_book(
        book(&s),
        Default::default(),
    ))
    .expect("write");
    let read = vietcell_io::spreadsheet::read(&bytes)
        .expect("read")
        .workbook;
    let sheet = read
        .sheets
        .iter()
        .find(|s| s.name == "Dữ liệu")
        .expect("sheet");
    let b8 = sheet
        .cells
        .iter()
        .find(|c| c.address == cell("B8"))
        .expect("B8 present");
    assert!(b8.formula.is_some(), "B8 keeps its formula");
    assert!(
        matches!(b8.value, Value::Number(n) if (n - (1_250_000.0 - 3_500.75 + 0.1 + 123_456_789_012.0 + 0.000_001)).abs() < 1e-3),
        "B8's cached value is written: {:?}",
        b8.value
    );
}

/// QA-RT-007: reading a file back stores only the cells the file holds -- the empty positions
/// inside the used rectangle are not materialised as styled blank cells (which would grow every
/// save/open cycle's memory and file size with the rectangle, not with the data).
#[test]
fn qa_rt_reopening_does_not_fill_the_used_rectangle_with_blank_cells() {
    let mut s = session("en-US");
    put(&mut s, "A1", "góc trên");
    put(&mut s, "Z500", "góc dưới");
    let saved = first_sheet(&s).cells.iter().count();
    let bytes = vietcell_io::spreadsheet::write(&vietcell_engine::cmd::file::export_book(
        book(&s),
        Default::default(),
    ))
    .expect("write");
    let read = vietcell_io::spreadsheet::read(&bytes)
        .expect("read")
        .workbook;
    assert_eq!(
        read.sheets[0].cells.len(),
        saved,
        "the file holds {saved} cells; reading it produced {}",
        read.sheets[0].cells.len()
    );
}

/// QA-RT-008: a blank cell that does carry formatting keeps it across save and reopen.
#[test]
fn qa_rt_a_formatted_blank_cell_keeps_its_format() {
    let mut s = session("en-US");
    put(&mut s, "A1", "giá trị");
    select(&mut s, "C3", "C3:C3");
    ok(&mut s, "home.bold", ParamValues::new());
    let bytes = vietcell_io::spreadsheet::write(&vietcell_engine::cmd::file::export_book(
        book(&s),
        Default::default(),
    ))
    .expect("write");
    let read = vietcell_io::spreadsheet::read(&bytes)
        .expect("read")
        .workbook;
    let c3 = read.sheets[0]
        .cells
        .iter()
        .find(|c| c.address == cell("C3"))
        .expect("the formatted blank C3 is kept");
    assert!(read.styles.get(c3.style).font.bold, "C3 stays bold");
}
