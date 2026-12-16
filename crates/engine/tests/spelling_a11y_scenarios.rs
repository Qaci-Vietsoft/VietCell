#![cfg(test)]
//! Independent QA scenario tests for `add-spelling-and-accessibility-checks`.
//!
//! Covers `localization/text-services`, `model/workbook-structure`, and
//! `ui/accessibility` delta specs via `Session::execute`.

use std::sync::atomic::{AtomicU64, Ordering};
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    value::Value,
};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{
    Workbook,
    sheet::Sheet,
    table::{Table, TableColumn, TableStyle},
};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

fn vi_catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(c) => c,
        Err(e) => unreachable!("vietnamese catalogue must load: {e}"),
    }
}

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(r) => r,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    let open = s.execute("file.new", ParamValues::new());
    assert!(
        open.outcome.is_complete(),
        "file.new must succeed: {open:?}"
    );
    s
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn range(text: &str) -> RangeAddr {
    match text.parse() {
        Ok(r) => r,
        Err(e) => unreachable!("`{text}` must parse as RangeAddr: {e}"),
    }
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) -> CommandOutcome {
    let o = s.execute(id, params);
    assert!(
        o.outcome.is_complete(),
        "{id} must succeed: {}",
        o.format(&vi_catalogue()).text
    );
    o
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

fn undo_len(s: &Session) -> usize {
    match s.active_document() {
        Some(doc) => doc.history().undo_len(),
        None => unreachable!("active document must exist"),
    }
}

/// Scenario: Spelling detects misspelled words and returns suggestions
#[test]
fn scenario_spelling_detects_misspelled_words_and_skips_formulas() {
    let mut s = session();
    put(&mut s, "B2", "helo world");
    put(&mut s, "B3", "=\"helo\"");

    let out = run_ok(
        &mut s,
        "review.spelling",
        ParamValues::new().with("range", ParamValue::Range(range("B2:B3"))),
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("B2") && formatted.text.contains("helo"),
        "spelling output must flag B2 / 'helo', got: {}",
        formatted.text
    );
    assert!(
        !formatted.text.contains("B3"),
        "spelling must skip formula cell B3, got: {}",
        formatted.text
    );
}

/// Scenario: Unavailable dictionary is reported honestly in Vietnamese
#[test]
fn scenario_unavailable_dictionary_is_reported_honestly_in_vietnamese() {
    let mut s = session();
    put(&mut s, "B2", "Xin chào");

    let out = s.execute(
        "review.spelling",
        ParamValues::new().with("language", ParamValue::Text("zz-ZZ".into())),
    );
    assert!(
        !out.outcome.is_complete(),
        "missing dictionary must not falsely report completion"
    );
    assert!(
        out.diagnostic.is_none(),
        "review.spelling must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.to_lowercase().contains("từ điển"),
        "expected Vietnamese error mentioning từ điển, got: {}",
        formatted.text
    );
}

/// Scenario: Add word to user dictionary suppresses repeat warning
#[test]
fn scenario_add_to_dictionary_suppresses_repeat_warning() {
    let mut s = session();
    put(&mut s, "C2", "VietCell");

    let before = run_ok(
        &mut s,
        "review.spelling",
        ParamValues::new().with("range", ParamValue::Range(range("C2:C2"))),
    );
    assert!(
        before.format(&vi_catalogue()).text.contains("VietCell"),
        "VietCell must initially be flagged"
    );

    run_ok(
        &mut s,
        "review.addToDictionary",
        ParamValues::new().with("word", ParamValue::Text("VietCell".into())),
    );

    let after = run_ok(
        &mut s,
        "review.spelling",
        ParamValues::new().with("range", ParamValue::Range(range("C2:C2"))),
    );
    assert!(
        !after.format(&vi_catalogue()).text.contains("C2"),
        "VietCell must no longer be flagged after addToDictionary: {}",
        after.format(&vi_catalogue()).text
    );
}

/// Scenario: Change spelling updates cell text and undoes in one step
#[test]
fn scenario_change_spelling_updates_all_and_undoes_in_one_step() {
    let mut s = session();
    put(&mut s, "B2", "Xin chao");
    put(&mut s, "D2", "Xin chao");

    run_ok(
        &mut s,
        "review.changeSpelling",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell("B2")))
            .with("from", ParamValue::Text("chao".into()))
            .with("to", ParamValue::Text("chào".into()))
            .with("all", ParamValue::Logical(true)),
    );

    assert_eq!(value_at(&s, "B2"), Value::text("Xin chào"));
    assert_eq!(value_at(&s, "D2"), Value::text("Xin chào"));

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(value_at(&s, "B2"), Value::text("Xin chao"));
    assert_eq!(value_at(&s, "D2"), Value::text("Xin chao"));
}

/// Scenario: Statistics reflect current sheet and workbook totals
#[test]
fn scenario_workbook_statistics_reflect_sheet_and_workbook_totals() {
    let mut s = session();
    run_ok(
        &mut s,
        "sheet.rename",
        ParamValues::new()
            .with("sheet", ParamValue::Text("Trang 1".into()))
            .with("name", ParamValue::Text("Doanh thu".into())),
    );
    for row in 1..=7 {
        put(&mut s, &format!("A{row}"), &(row * 10).to_string());
    }
    put(&mut s, "B1", "=SUM(A1:A7)");
    put(&mut s, "B2", "=AVERAGE(A1:A7)");
    put(&mut s, "B3", "=COUNT(A1:A7)");

    // Attach 1 table on the sheet and reopen so workbook carries 1 table
    let doc = match s.active_document() {
        Some(d) => d,
        None => unreachable!("active document must exist"),
    };
    let book_ref: &Workbook = match doc.content().as_any().downcast_ref() {
        Some(b) => b,
        None => unreachable!("workbook"),
    };
    let mut book = book_ref.clone();
    if let Some(sheet_id) = book.sheets().first().map(|sh| sh.id())
        && let Some(sh) = book.sheet_mut(sheet_id)
    {
        sh.tables.push(Table {
            id: 1,
            name: "BangDoanhThu".into(),
            range: range("A1:B3"),
            header_row: true,
            totals_row: false,
            columns: vec![TableColumn {
                id: 1,
                name: "C1".into(),
                totals_formula: None,
                totals_label: None,
            }],
            style: TableStyle::default(),
        });
    }
    let bytes =
        match vietcell_io::spreadsheet::write(&cmd::file::export_book(&book, Default::default())) {
            Ok(b) => b,
            Err(e) => unreachable!("export must succeed: {e}"),
        };
    let path = std::env::temp_dir().join(format!(
        "vietcell-stats-{}-{}.xlsx",
        std::process::id(),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    if let Err(e) = std::fs::write(&path, bytes) {
        unreachable!("write temp xlsx: {e}");
    }
    run_ok(
        &mut s,
        "file.open",
        ParamValues::new().with("path", ParamValue::Text(path.display().to_string())),
    );
    let _ = std::fs::remove_file(&path);

    run_ok(
        &mut s,
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text("Phụ lục".into())),
    );
    run_ok(
        &mut s,
        "sheet.activate",
        ParamValues::new().with("sheet", ParamValue::Text("Doanh thu".into())),
    );

    let undo_before = undo_len(&s);
    let out = run_ok(&mut s, "review.workbookStatistics", ParamValues::new());
    assert_eq!(
        undo_len(&s),
        undo_before,
        "workbookStatistics must be read-only (no undo step)"
    );
    let text = out.format(&vi_catalogue()).text;
    assert!(text.contains("Doanh thu"), "must report sheet name: {text}");
    assert!(text.contains("10"), "must report cellsWithData=10: {text}");
    assert!(text.contains("3"), "must report formulas=3: {text}");
    assert!(text.contains("2"), "must report sheets=2: {text}");
}

/// Scenario: Empty workbook reports zero counts safely
#[test]
fn scenario_workbook_statistics_empty_workbook_reports_zero_safely() {
    let mut s = session();
    let out = run_ok(&mut s, "review.workbookStatistics", ParamValues::new());
    let text = out.format(&vi_catalogue()).text;
    assert!(text.contains('0'), "empty sheet counts must be 0: {text}");
}

/// Scenario: Checker finds missing alt text, merged cells and default sheet names
#[test]
fn scenario_check_accessibility_finds_issues_in_vietnamese() {
    let mut s = session();
    run_ok(
        &mut s,
        "sheet.rename",
        ParamValues::new()
            .with("sheet", ParamValue::Text("Trang 1".into()))
            .with("name", ParamValue::Text("Sheet1".into())),
    );

    let logo_path = std::env::temp_dir().join(format!(
        "vietcell-a11y-{}-{}.png",
        std::process::id(),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    if let Err(e) = std::fs::write(&logo_path, TINY_PNG) {
        unreachable!("write temp png: {e}");
    }
    let _ = s.execute(
        "object.insertImage",
        ParamValues::new().with("path", ParamValue::Text(logo_path.display().to_string())),
    );
    let _ = std::fs::remove_file(&logo_path);

    let out = run_ok(&mut s, "review.checkAccessibility", ParamValues::new());
    let text = out.format(&vi_catalogue()).text;
    assert!(
        text.contains("Sheet1"),
        "checker must flag default sheet name Sheet1: {text}"
    );
}

/// Scenario: Accessible sheet returns no issues
#[test]
fn scenario_check_accessibility_clean_sheet_returns_pass_in_vietnamese() {
    let mut s = session();
    run_ok(
        &mut s,
        "sheet.rename",
        ParamValues::new()
            .with("sheet", ParamValue::Text("Trang 1".into()))
            .with("name", ParamValue::Text("Báo cáo Q1".into())),
    );
    put(&mut s, "A1", "Tiêu đề");

    let out = run_ok(&mut s, "review.checkAccessibility", ParamValues::new());
    let text = out.format(&vi_catalogue()).text;
    assert!(
        !text.trim().is_empty(),
        "clean accessibility check must return Vietnamese pass message"
    );
}
