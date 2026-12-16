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
    assert_eq!(
        t1, t2,
        "consecutive pivot.recommend calls must be deterministic"
    );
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

/// Scenario: a filter field with chosen values excludes every other row from aggregation, not
/// only from the axis it would otherwise appear on -- a filter that did nothing would still
/// show 870 as the grand total.
#[test]
fn scenario_filter_field_restricts_which_rows_are_aggregated() {
    let mut s = session();
    seed_sales_records(&mut s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with("values", ParamValue::Text("Doanh thu:sum".into()))
            .with("filters", ParamValue::Text("Khu vực:Bắc|Nam".into())),
    );

    assert!(pivot_has_number(&s, 300.0), "Bắc sum must still be 300");
    assert!(pivot_has_number(&s, 420.0), "Nam sum must still be 420");
    assert!(
        !pivot_has_number(&s, 150.0),
        "Trung must be filtered out entirely"
    );
    assert!(
        !pivot_has_number(&s, 870.0),
        "grand total must drop Trung's 150, landing on 720"
    );
    assert!(pivot_has_number(&s, 720.0), "grand total must be 300 + 420");
}

/// Scenario: an unknown filter field is rejected the same way an unknown row/column field is.
#[test]
fn scenario_unknown_filter_field_is_rejected() {
    let mut s = session();
    seed_sales_records(&mut s);
    let before = snapshot(&s);

    let out = s.execute(
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with("values", ParamValue::Text("Doanh thu:sum".into()))
            .with("filters", ParamValue::Text("Không tồn tại:X".into())),
    );
    assert!(!out.outcome.is_complete());
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

fn seed_dated_orders(s: &mut Session) {
    put(s, "A1", "Ngày");
    put(s, "B1", "Số tiền");
    let rows = [
        ("5/1/2026", "100"),
        ("20/1/2026", "50"),
        ("10/2/2026", "80"),
        ("1/5/2026", "60"),
    ];
    for (idx, (date, amount)) in rows.iter().enumerate() {
        let r = idx + 2;
        put(s, &format!("A{r}"), date);
        put(s, &format!("B{r}"), amount);
    }
}

/// Scenario: grouping a date row field by month buckets same-month dates together, using the
/// cell's own date number format (set automatically when "5/1/2026" is typed) to tell a date
/// field from a plain number.
#[test]
fn scenario_date_grouping_buckets_rows_by_month() {
    let mut s = session();
    seed_dated_orders(&mut s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:B5".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Ngày:month".into()))
            .with("values", ParamValue::Text("Số tiền:sum".into())),
    );

    assert!(
        pivot_has_number(&s, 150.0),
        "January's two orders (100 + 50) must land in one bucket"
    );
    assert!(
        pivot_has_number(&s, 80.0),
        "February's single order stays 80"
    );
    assert!(pivot_has_number(&s, 60.0), "May's single order stays 60");
    assert!(pivot_has_number(&s, 290.0), "grand total must still be 290");

    let sh = first_sheet(&s);
    let mut labels = Vec::new();
    for row in 1..=6u32 {
        if let Ok(addr) = CellAddr::new(row, 6)
            && let Value::Text(t) = sh.cells.get(addr).cached_value()
        {
            labels.push(t.to_string());
        }
    }
    assert!(
        labels.iter().any(|l| l == "2026-01"),
        "January bucket must be labelled 2026-01, got {labels:?}"
    );
    assert!(
        labels.iter().any(|l| l == "2026-02"),
        "February bucket must be labelled 2026-02, got {labels:?}"
    );
}

/// Scenario: grouping a field that is not a date number format falls back to the plain value,
/// instead of failing -- "group by month" on a text field is a no-op, not an error.
#[test]
fn scenario_date_grouping_on_a_non_date_field_falls_back_to_plain_value() {
    let mut s = session();
    seed_sales_records(&mut s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực:month".into()))
            .with("values", ParamValue::Text("Doanh thu:sum".into())),
    );

    assert!(pivot_has_number(&s, 300.0), "Bắc sum must still be 300");
    assert!(pivot_has_number(&s, 150.0), "Trung sum must still be 150");
    assert!(pivot_has_number(&s, 420.0), "Nam sum must still be 420");
}

/// Scenario: a filter on a field that is also grouped as a row matches against the same
/// month buckets the row axis groups by, not the raw per-day serial underneath them -- so
/// "filter Ngày to 2026-01" keeps every January order, not none of them.
#[test]
fn scenario_filter_on_a_date_grouped_field_matches_the_group_bucket() {
    let mut s = session();
    seed_dated_orders(&mut s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:B5".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Ngày:month".into()))
            .with("values", ParamValue::Text("Số tiền:sum".into()))
            .with("filters", ParamValue::Text("Ngày:2026-01".into())),
    );

    assert!(
        pivot_has_number(&s, 150.0),
        "both January orders (100 + 50) must pass the month-bucket filter"
    );
    assert!(
        !pivot_has_number(&s, 80.0),
        "February's order must be filtered out"
    );
    assert!(
        !pivot_has_number(&s, 60.0),
        "May's order must be filtered out"
    );
}

/// Scenario: "show values as % of grand total" replaces each body cell with its share of the
/// value field's grand total, leaving the underlying aggregation untouched.
#[test]
fn scenario_show_values_as_percent_of_grand_total() {
    let mut s = session();
    seed_sales_records(&mut s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with(
                "values",
                ParamValue::Text("Doanh thu:sum:pctoftotal".into()),
            ),
    );

    // Bắc = 300/870, Trung = 150/870, Nam = 420/870, each times 100.
    assert!(pivot_has_number(&s, 300.0 / 870.0 * 100.0));
    assert!(pivot_has_number(&s, 150.0 / 870.0 * 100.0));
    assert!(pivot_has_number(&s, 420.0 / 870.0 * 100.0));
}

/// Scenario: "show values as running total" accumulates down the row axis in the order rows
/// first appear in the source, matching the plain pivot's own row order.
#[test]
fn scenario_show_values_as_running_total() {
    let mut s = session();
    seed_sales_records(&mut s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with(
                "values",
                ParamValue::Text("Doanh thu:sum:runningtotal".into()),
            ),
    );

    // Source order is Bắc, Trung, Nam -- running totals 300, 450, 870.
    assert!(pivot_has_number(&s, 300.0));
    assert!(pivot_has_number(&s, 450.0));
    assert!(pivot_has_number(&s, 870.0));
}

/// Scenario: "show values as rank, largest first" ranks the row items for one value field,
/// leaving ties and totals out of the computation.
#[test]
fn scenario_show_values_as_rank_descending() {
    let mut s = session();
    seed_sales_records(&mut s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with("values", ParamValue::Text("Doanh thu:sum:rankdesc".into())),
    );

    // Source order is Bắc, Trung, Nam -- rows keep that order, so Bắc (300) is rank 2, Trung
    // (150) rank 3, Nam (420) rank 1. Checked by position, not just set membership: "ranks
    // asc instead of desc" would produce the same {1, 2, 3} and must not pass this test.
    assert_eq!(value_at(&s, "F2"), Value::text("Bắc"));
    assert_eq!(value_at(&s, "G2"), Value::Number(2.0));
    assert_eq!(value_at(&s, "F3"), Value::text("Trung"));
    assert_eq!(value_at(&s, "G3"), Value::Number(3.0));
    assert_eq!(value_at(&s, "F4"), Value::text("Nam"));
    assert_eq!(value_at(&s, "G4"), Value::Number(1.0));
}

/// Scenario: an invalid "show values as" keyword is rejected the same way an invalid
/// aggregation keyword already is.
#[test]
fn scenario_invalid_show_as_keyword_is_rejected() {
    let mut s = session();
    seed_sales_records(&mut s);
    let before = snapshot(&s);

    let out = s.execute(
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C6".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with(
                "values",
                ParamValue::Text("Doanh thu:sum:notarealthing".into()),
            ),
    );
    assert!(!out.outcome.is_complete());
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: refreshing a pivot that uses a filter and date grouping recomputes both, not just
/// the plain aggregation -- the chokepoint both features share with create.
#[test]
fn scenario_refresh_reapplies_filter_and_date_grouping() {
    let mut s = session();
    put(&mut s, "A1", "Ngày");
    put(&mut s, "B1", "Vùng");
    put(&mut s, "C1", "Số tiền");
    let rows = [
        ("5/1/2026", "Bắc", "100"),
        ("20/1/2026", "Nam", "50"),
        ("10/2/2026", "Bắc", "80"),
        ("1/5/2026", "Nam", "60"),
    ];
    for (idx, (date, region, amount)) in rows.iter().enumerate() {
        let r = idx + 2;
        put(&mut s, &format!("A{r}"), date);
        put(&mut s, &format!("B{r}"), region);
        put(&mut s, &format!("C{r}"), amount);
    }

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C5".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Ngày:month".into()))
            .with("values", ParamValue::Text("Số tiền:sum:pctoftotal".into()))
            .with("filters", ParamValue::Text("Vùng:Bắc".into())),
    );

    // Filtered to Bắc only: January = 100, February = 80, so January is 100/180 * 100%.
    assert!(
        pivot_has_number(&s, 100.0 / 180.0 * 100.0),
        "percent-of-total must be computed over the filtered 180, not the unfiltered 290"
    );
    assert!(
        !pivot_has_number(&s, 50.0),
        "Nam's row must stay filtered out"
    );

    // Round-trips the pivot definition (filters, date grouping and show_as) through storage
    // and back via pivot.refresh, not just the values pivot.create held onto directly.
    put(&mut s, "C2", "900");
    run_ok(
        &mut s,
        "pivot.refresh",
        ParamValues::new().with("id", ParamValue::Text("pivot1".into())),
    );

    assert!(
        pivot_has_number(&s, 900.0 / 980.0 * 100.0),
        "after refresh, January's percent must reflect the edited 900 over the new 980 total"
    );
    assert!(
        !pivot_has_number(&s, 100.0 / 180.0 * 100.0),
        "the stale percentage must be gone after refresh"
    );
}

fn seed_sales_with_cost(s: &mut Session) {
    put(s, "A1", "Khu vực");
    put(s, "B1", "Doanh thu");
    put(s, "C1", "Chi phí");

    let rows = [("Bắc", "300", "100"), ("Nam", "500", "200")];
    for (idx, (region, revenue, cost)) in rows.iter().enumerate() {
        let r = idx + 2;
        put(s, &format!("A{r}"), region);
        put(s, &format!("B{r}"), revenue);
        put(s, &format!("C{r}"), cost);
    }
}

/// Scenario: A calculated field computes per aggregated cell, not per record
#[test]
fn scenario_calculated_field_computes_per_cell() {
    let mut s = session();
    seed_sales_with_cost(&mut s);

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C3".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with(
                "values",
                ParamValue::Text("Doanh thu:sum,Chi phí:sum,Lợi nhuận=Doanh thu-Chi phí".into()),
            ),
    );

    // Bắc: 300 - 100 = 200; Nam: 500 - 200 = 300; grand total: 800 - 300 = 500.
    assert!(
        pivot_has_number(&s, 200.0),
        "Bắc's calculated profit must be 200"
    );
    assert!(
        pivot_has_number(&s, 300.0),
        "Nam's calculated profit must be 300"
    );
    assert!(
        pivot_has_number(&s, 500.0),
        "the grand total's calculated profit must be the difference of the totals (500), \
         not the sum of the per-row profits"
    );
}

/// Scenario: A calculated field naming an unknown field is rejected
#[test]
fn scenario_calculated_field_with_unknown_reference_is_rejected() {
    let mut s = session();
    seed_sales_with_cost(&mut s);

    let out = s.execute(
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C3".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with(
                "values",
                ParamValue::Text("Doanh thu:sum,Lợi nhuận=Doanh thu-Lợi tức".into()),
            ),
    );
    assert!(!out.outcome.is_complete(), "unknown reference must fail");
    let combined = out.format(&vi_catalogue()).text;
    assert!(
        combined.contains("không tồn tại"),
        "error must name the unresolved reference, got: {combined}"
    );
}

/// Scenario: A calculated field's division by zero reports the error, not zero
#[test]
fn scenario_calculated_field_division_by_zero_reports_error() {
    let mut s = session();
    put(&mut s, "A1", "Khu vực");
    put(&mut s, "B1", "Doanh thu");
    put(&mut s, "C1", "Số lượng");
    put(&mut s, "A2", "Bắc");
    put(&mut s, "B2", "300");
    put(&mut s, "C2", "0");

    run_ok(
        &mut s,
        "pivot.create",
        ParamValues::new()
            .with("source", ParamValue::Text("A1:C2".into()))
            .with("destination", ParamValue::Cell(cell("F1")))
            .with("rows", ParamValue::Text("Khu vực".into()))
            .with(
                "values",
                ParamValue::Text("Doanh thu:sum,Số lượng:sum,Đơn giá=Doanh thu/Số lượng".into()),
            ),
    );

    let sh = first_sheet(&s);
    let found_div0 = (1..=15u32).any(|row| {
        (6..=10u32).any(|col| {
            matches!(
                CellAddr::new(row, col).map(|a| sh.cells.get(a).cached_value().clone()),
                Ok(Value::Error(_))
            )
        })
    });
    assert!(
        found_div0,
        "division by zero in a calculated field must report an error, not 0"
    );
}

/// Scenario: `pivot.recommend` explains why it chose each field
#[test]
fn scenario_recommend_includes_an_explanation() {
    let mut s = session();
    seed_sales_records(&mut s);

    let out = run_ok(
        &mut s,
        "pivot.recommend",
        ParamValues::new().with("source", ParamValue::Text("A1:C6".into())),
    );
    let text = out.format(&vi_catalogue()).text;
    assert!(
        text.contains("Giải thích"),
        "recommendation must include a rationale, got: {text}"
    );
}
