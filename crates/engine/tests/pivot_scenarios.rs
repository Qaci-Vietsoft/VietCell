#![cfg(test)]
//! Independent QA scenario tests for `add-pivot-tables`.
//!
//! Covers `analysis/pivot-tables` delta spec via `Session::execute`.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, sheet::Sheet};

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
    assert!(open.outcome.is_complete(), "file.new must succeed: {open:?}");
    s
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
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
    first_sheet(s).cells.get(cell(address)).cached_value().clone()
}

fn snapshot(s: &Session) -> std::sync::Arc<dyn vietcell_engine::session::content::Content> {
    match s.active_document() {
        Some(doc) => doc.content_snapshot(),
        None => unreachable!("active document must exist"),
    }
}

fn seed_sales_records(s: &mut Session) {
    put(s, "A1", "Khu vực");
    put(s, "B1", "Sản phẩm");
    put(s, "C1", "Doanh thu");

    let rows = [
        ("Bắc", "Bút", "100"),
        ("Bắc", "Sách", "200"),
        ("Trung", "Bút", "150"),
        ("Nam", "Sách", "300"),
        ("Nam", "Vở", "120"),
    ];
    for (idx, (region, product, amount)) in rows.iter().enumerate() {
        let r = idx + 2;
        put(s, &format!("A{r}"), region);
        put(s, &format!("B{r}"), product);
        put(s, &format!("C{r}"), amount);
    }
}

fn pivot_has_number(s: &Session, expected: f64) -> bool {
    let sh = first_sheet(s);
    for col in 6..=10u32 {
        for row in 1..=15u32 {
            if let Ok(addr) = CellAddr::new(row, col)
                && let Value::Number(v) = sh.cells.get(addr).cached_value()
                && (*v - expected).abs() < 1e-6
            {
                return true;
            }
        }
    }
    false
}

/// Scenario: Create a pivot summing sales by region
#[test]
fn scenario_create_a_pivot_summing_sales_by_region() {
    let mut s = session();
    seed_sales_records(&mut s);
    let before = snapshot(&s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with("values", ParamValue::Text("Doanh thu:sum".into())),
    );

    assert!(pivot_has_number(&s, 300.0), "Bắc sum must be 300");
    assert!(pivot_has_number(&s, 150.0), "Trung sum must be 150");
    assert!(pivot_has_number(&s, 420.0), "Nam sum must be 420");
    assert!(pivot_has_number(&s, 870.0), "Grand total must be 870");

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(
        before.same_content(after_undo),
        "one undo must clear the entire pivot result"
    );
}

/// Scenario: Blank header is rejected in Vietnamese
#[test]
fn scenario_blank_or_duplicate_header_is_rejected_in_vietnamese() {
    let mut s = session();
    put(&mut s, "A1", "Khu vực");
    // B1 intentionally left blank
    put(&mut s, "C1", "Doanh thu");
    put(&mut s, "A2", "Bắc");
    put(&mut s, "B2", "Bút");
    put(&mut s, "C2", "100");
    let before = snapshot(&s);

    let out = s.execute(
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C2".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with("values", ParamValue::Text("Doanh thu:sum".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "pivot.create must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted
            .text
            .contains("Hàng tiêu đề có ô trống hoặc trùng tên"),
        "unexpected error text: {}",
        formatted.text
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Output would overwrite existing data
#[test]
fn scenario_pivot_output_overwrite_is_rejected() {
    let mut s = session();
    seed_sales_records(&mut s);
    for r in 1..=5 {
        put(&mut s, &format!("F{r}"), "Giữ nguyên");
    }
    let before = snapshot(&s);

    let out = s.execute(
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with("values", ParamValue::Text("Doanh thu:sum".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "pivot.create must detect overwrite conflict cleanly: {:?}",
        out.diagnostic
    );
    assert_eq!(value_at(&s, "F1"), Value::text("Giữ nguyên"));
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Source edit is not visible until refresh & Refresh picks up the new value
#[test]
fn scenario_source_edit_waits_for_refresh_then_updates_and_undoes() {
    let mut s = session();
    seed_sales_records(&mut s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with("values", ParamValue::Text("Doanh thu:sum".into())),
    );
    assert!(pivot_has_number(&s, 300.0));

    // Change C2 from 100 to 150 without refreshing yet
    put(&mut s, "C2", "150");
    assert!(
        pivot_has_number(&s, 300.0) && !pivot_has_number(&s, 350.0),
        "pivot must stay at 300 before pivot.refresh runs"
    );

    let before_refresh = snapshot(&s);
    run_ok(
        &mut s,
        "pivot.refresh",
        ParamValues::new().with("id", ParamValue::Text("pivot1".into())),
    );
    assert!(
        pivot_has_number(&s, 350.0),
        "pivot must reflect +50 increase after refresh"
    );
    assert!(
        pivot_has_number(&s, 920.0),
        "grand total must reflect +50 increase after refresh"
    );

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(
        before_refresh.same_content(after_undo),
        "undo after pivot.refresh must restore old pivot result"
    );
}

/// Scenario: Refresh after the source was deleted
#[test]
fn scenario_refresh_after_source_deleted_is_rejected() {
    let mut s = session();
    run_ok(
        &mut s,
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text("Nguồn".into())),
    );
    seed_sales_records(&mut s);
    run_ok(
        &mut s,
        "sheet.activate",
        ParamValues::new().with("sheet", ParamValue::Text("Trang 1".into())),
    );

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("Nguồn!A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with("values", ParamValue::Text("Doanh thu:sum".into())),
    );

    run_ok(
        &mut s,
        "sheet.delete",
        ParamValues::new().with("sheet", ParamValue::Text("Nguồn".into())),
    );
    let before = snapshot(&s);

    let out = s.execute(
        "pivot.refresh",
        ParamValues::new().with("id", ParamValue::Text("pivot1".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "pivot.refresh must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("Không tìm thấy vùng dữ liệu nguồn"),
        "unexpected error text: {}",
        formatted.text
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Text and numeric columns produce a deterministic recommendation
#[test]
fn scenario_text_and_numeric_columns_produce_deterministic_recommendation() {
    let mut s = session();
    seed_sales_records(&mut s);

    let first = run_ok(
        &mut s,
        "pivot.recommend",
        ParamValues::new().with("source", ParamValue::Text("A1:C6".into())),
    );
    let second = run_ok(
        &mut s,
        "pivot.recommend",
        ParamValues::new().with("source", ParamValue::Text("A1:C6".into())),
    );
    let t1 = first.format(&vi_catalogue()).text;
    let t2 = second.format(&vi_catalogue()).text;
    assert_eq!(t1, t2, "consecutive pivot.recommend calls must be deterministic");
    assert!(
        t1.contains("Khu vực") && t1.contains("Doanh thu"),
        "recommendation must mention Khu vực and Doanh thu, got: {t1}"
    );
}

/// Scenario: Source without numeric columns
#[test]
fn scenario_recommend_without_numeric_columns_notifies_in_vietnamese() {
    let mut s = session();
    put(&mut s, "A1", "Khu vực");
    put(&mut s, "B1", "Sản phẩm");
    put(&mut s, "A2", "Bắc");
    put(&mut s, "B2", "Bút");
    put(&mut s, "A3", "Nam");
    put(&mut s, "B3", "Sách");

    let out = s.execute(
        "pivot.recommend",
        ParamValues::new().with("source", ParamValue::Text("A1:B3".into())),
    );
    assert!(
        out.diagnostic.is_none(),
        "pivot.recommend must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    let combined = format!("{}\n{}", formatted.text, formatted.warnings.join("\n"));
    assert!(
        combined.contains("Không có cột số để gợi ý tổng hợp"),
        "expected Vietnamese message for text-only source, got: {combined}"
    );
}

/// Scenario: Chart follows refresh
#[test]
fn scenario_pivot_chart_follows_refresh() {
    let mut s = session();
    seed_sales_records(&mut s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with("values", ParamValue::Text("Doanh thu:sum".into())),
    );

    run_ok(
        &mut s,
        "pivot.insertChart",
        ParamValues::new().with("id", ParamValue::Text("pivot1".into())),
    );

    // Change one row to introduce a 4th region "Tây" and refresh
    put(&mut s, "A6", "Tây");
    let after_edit = snapshot(&s);
    run_ok(
        &mut s,
        "pivot.refresh",
        ParamValues::new().with("id", ParamValue::Text("pivot1".into())),
    );
    let after_refresh = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(!after_edit.same_content(after_refresh));
}

/// Scenario: Chart for a deleted pivot
#[test]
fn scenario_chart_for_a_deleted_pivot_is_rejected() {
    let mut s = session();
    seed_sales_records(&mut s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with("values", ParamValue::Text("Doanh thu:sum".into())),
    );
    run_ok(
        &mut s,
        "pivot.delete",
        ParamValues::new().with("id", ParamValue::Text("pivot1".into())),
    );

    let out = s.execute(
        "pivot.insertChart",
        ParamValues::new().with("id", ParamValue::Text("pivot1".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "pivot.insertChart must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("Không tìm thấy PivotTable"),
        "unexpected error text: {}",
        formatted.text
    );
}

/// Scenario: Add a field to Rows by keyboard (engine `pivot.update` contract)
#[test]
fn scenario_pivot_update_adds_row_field_and_undoes() {
    let mut s = session();
    seed_sales_records(&mut s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Sản phẩm".into()))
            .with("values", ParamValue::Text("Doanh thu:sum".into())),
    );
    let before_update = snapshot(&s);

    run_ok(
        &mut s,
        "pivot.update",
        ParamValues::new()
            .with("id", ParamValue::Text("pivot1".into()))
            .with("rows", ParamValue::Text("Sản phẩm,Khu vực".into())),
    );
    let after_update = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(!before_update.same_content(after_update));

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before_update.same_content(after_undo));
}
