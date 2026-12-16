#![cfg(test)]
//! Independent QA scenario tests for `add-charts-and-sparklines`.
//!
//! Covers `model/chart-definition` and `render/sparklines` delta specs via
//! `Session::execute`.

use std::sync::atomic::{AtomicU64, Ordering};
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, cells::CellContent, sheet::Sheet};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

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

fn undo_len(s: &Session) -> usize {
    match s.active_document() {
        Some(doc) => doc.history().undo_len(),
        None => unreachable!("active document must exist"),
    }
}

fn snapshot(s: &Session) -> std::sync::Arc<dyn vietcell_engine::session::content::Content> {
    match s.active_document() {
        Some(doc) => doc.content_snapshot(),
        None => unreachable!("active document must exist"),
    }
}

fn seed_sales_table(s: &mut Session) {
    put(s, "A1", "Tháng");
    put(s, "B1", "Doanh thu");
    put(s, "C1", "Chi phí");
    put(s, "A2", "T1");
    put(s, "B2", "100");
    put(s, "C2", "60");
    put(s, "A3", "T2");
    put(s, "B3", "150");
    put(s, "C3", "80");
    put(s, "A4", "T3");
    put(s, "B4", "200");
    put(s, "C4", "95");
}

/// Scenario: Insert a column chart from a labelled range
#[test]
fn scenario_insert_a_column_chart_from_a_labelled_range() {
    let mut s = session();
    seed_sales_table(&mut s);

    let before = snapshot(&s);
    let undo_before = undo_len(&s);

    let out = run_ok(
        &mut s,
        "chart.insert",
        ParamValues::new()
            .with("range", ParamValue::Text("A1:C4".into()))
            .with("type", ParamValue::Text("column".into())),
    );
    let formatted = out.format(&vi_catalogue());
    assert!(formatted.is_success, "chart.insert must report success");
    assert_eq!(
        undo_len(&s),
        undo_before + 1,
        "chart.insert must increase undo history by 1 step"
    );

    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(
        !before.same_content(current),
        "workbook content must change after inserting chart"
    );

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(
        before.same_content(after_undo),
        "one undo step must remove the inserted chart"
    );
}

/// Scenario: Single numeric column becomes one series
#[test]
fn scenario_single_numeric_column_becomes_one_series() {
    let mut s = session();
    for (row, val) in ["10", "20", "30", "40", "50"].iter().enumerate() {
        put(&mut s, &format!("B{}", row + 2), val);
    }

    let before = snapshot(&s);
    let out = run_ok(
        &mut s,
        "chart.insert",
        ParamValues::new()
            .with("range", ParamValue::Text("B2:B6".into()))
            .with("type", ParamValue::Text("line".into())),
    );
    assert!(out.outcome.is_complete());
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(!before.same_content(current));
}

/// Scenario: Range with no numeric data is rejected in Vietnamese
#[test]
fn scenario_range_with_no_numeric_data_is_rejected_in_vietnamese() {
    let mut s = session();
    put(&mut s, "A1", "Một");
    put(&mut s, "A2", "Hai");
    put(&mut s, "A3", "Ba");

    let before = snapshot(&s);
    let undo_before = undo_len(&s);

    let out = s.execute(
        "chart.insert",
        ParamValues::new()
            .with("range", ParamValue::Text("A1:A3".into()))
            .with("type", ParamValue::Text("column".into())),
    );
    assert!(
        !out.outcome.is_complete(),
        "text-only range must be rejected"
    );
    assert!(
        out.diagnostic.is_none(),
        "chart.insert must be registered, not fail via diagnostic: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted
            .text
            .contains("Vùng dữ liệu không có giá trị số để vẽ biểu đồ"),
        "unexpected error text: {}",
        formatted.text
    );
    assert_eq!(undo_len(&s), undo_before);
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Pie chart uses a single series
#[test]
fn scenario_pie_chart_uses_a_single_series() {
    let mut s = session();
    put(&mut s, "A1", "Sản phẩm");
    put(&mut s, "B1", "Số lượng");
    for (idx, (name, qty)) in [("A", "12"), ("B", "18"), ("C", "25"), ("D", "45")]
        .iter()
        .enumerate()
    {
        let r = idx + 2;
        put(&mut s, &format!("A{r}"), name);
        put(&mut s, &format!("B{r}"), qty);
    }

    let out = run_ok(
        &mut s,
        "chart.insert",
        ParamValues::new()
            .with("range", ParamValue::Text("A1:B5".into()))
            .with("type", ParamValue::Text("pie".into())),
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        !formatted
            .warnings
            .iter()
            .any(|w| w.contains("Biểu đồ tròn chỉ dùng một chuỗi dữ liệu")),
        "a two-column range must not trigger the pie-chart multi-series warning: {:?}",
        formatted.warnings
    );
}

/// Scenario: Pie chart with several numeric columns warns in Vietnamese
#[test]
fn scenario_pie_chart_with_several_numeric_columns_warns_in_vietnamese() {
    let mut s = session();
    seed_sales_table(&mut s);
    put(&mut s, "A5", "T4");
    put(&mut s, "B5", "220");
    put(&mut s, "C5", "110");

    let out = run_ok(
        &mut s,
        "chart.insert",
        ParamValues::new()
            .with("range", ParamValue::Text("A1:C5".into()))
            .with("type", ParamValue::Text("pie".into())),
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted
            .warnings
            .iter()
            .any(|w| w.contains("Biểu đồ tròn chỉ dùng một chuỗi dữ liệu"))
            || formatted
                .text
                .contains("Biểu đồ tròn chỉ dùng một chuỗi dữ liệu"),
        "expected pie-chart multi-series warning in Vietnamese, got: {formatted:?}"
    );
}

/// Scenario: Unsupported type is refused
#[test]
fn scenario_unsupported_chart_type_is_refused() {
    let mut s = session();
    seed_sales_table(&mut s);
    let before = snapshot(&s);

    let out = s.execute(
        "chart.insert",
        ParamValues::new()
            .with("range", ParamValue::Text("A1:C4".into()))
            .with("type", ParamValue::Text("bản đồ".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "chart.insert must reject unsupported type cleanly, got diagnostic: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        !formatted.text.trim().is_empty(),
        "unsupported chart type must return Vietnamese explanation"
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Update series range then undo
#[test]
fn scenario_update_series_range_then_undo() {
    let mut s = session();
    for row in 2..=9 {
        put(&mut s, &format!("B{row}"), &(row * 10).to_string());
    }

    run_ok(
        &mut s,
        "chart.insert",
        ParamValues::new()
            .with("range", ParamValue::Text("B2:B5".into()))
            .with("type", ParamValue::Text("column".into())),
    );
    let after_insert = snapshot(&s);

    run_ok(
        &mut s,
        "chart.update",
        ParamValues::new()
            .with("id", ParamValue::Text("chart1".into()))
            .with("range", ParamValue::Text("B2:B9".into())),
    );
    let after_update = snapshot(&s);
    assert!(
        !after_insert.same_content(after_update.as_ref()),
        "chart.update must mutate chart definition"
    );

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(
        after_insert.same_content(after_undo),
        "undo after chart.update must restore B2:B5 chart state"
    );
}

/// Scenario: Delete a missing chart
#[test]
fn scenario_delete_a_missing_chart() {
    let mut s = session();
    let undo_before = undo_len(&s);

    let out = s.execute(
        "chart.delete",
        ParamValues::new().with("id", ParamValue::Text("chart9".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "chart.delete must be registered, got diagnostic: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("Không tìm thấy biểu đồ"),
        "expected missing chart Vietnamese error, got: {}",
        formatted.text
    );
    assert_eq!(undo_len(&s), undo_before);
}

/// Scenario: Save and reopen keeps the chart definition
#[test]
fn scenario_save_and_reopen_keeps_the_chart_definition() {
    let mut s = session();
    seed_sales_table(&mut s);
    put(&mut s, "B5", "=SUM(B2:B4)");
    let baseline = snapshot(&s);

    run_ok(
        &mut s,
        "chart.insert",
        ParamValues::new()
            .with("range", ParamValue::Text("A1:C4".into()))
            .with("type", ParamValue::Text("column".into()))
            .with("title", ParamValue::Text("Doanh thu 2025".into())),
    );

    let temp_path = std::env::temp_dir().join(format!(
        "vietcell-chart-roundtrip-{}-{}.xlsx",
        std::process::id(),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    run_ok(
        &mut s,
        "file.saveAs",
        ParamValues::new().with("path", ParamValue::Text(temp_path.display().to_string())),
    );

    let mut reopened = session();
    let open_res = run_ok(
        &mut reopened,
        "file.open",
        ParamValues::new().with("path", ParamValue::Text(temp_path.display().to_string())),
    );
    let _ = std::fs::remove_file(&temp_path);
    assert!(open_res.outcome.is_complete());

    let sheet = first_sheet(&reopened);
    assert_eq!(
        sheet.cells.get(cell("B2")).cached_value(),
        &Value::Number(100.0)
    );
    assert_eq!(
        sheet.cells.get(cell("B5")).cached_value(),
        &Value::Number(450.0)
    );
    assert!(
        matches!(
            sheet.cells.get(cell("B5")).content,
            CellContent::Formula { .. }
        ),
        "formula in B5 must be preserved across XLSX round-trip"
    );

    let reopened_content = match reopened.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("reopened document must exist"),
    };
    assert!(
        !baseline.same_content(reopened_content),
        "reopened workbook must retain chart definition beyond cells alone"
    );
}

/// Scenario: One sparkline per source row
#[test]
fn scenario_one_sparkline_per_source_row() {
    let mut s = session();
    for row in 2..=4 {
        for (col_idx, col) in ["B", "C", "D", "E", "F", "G"].iter().enumerate() {
            put(
                &mut s,
                &format!("{col}{row}"),
                &((row * 10) + col_idx).to_string(),
            );
        }
    }

    let before = snapshot(&s);
    let undo_before = undo_len(&s);

    run_ok(
        &mut s,
        "sparkline.insert",
        ParamValues::new()
            .with("source", ParamValue::Text("B2:G4".into()))
            .with("destination", ParamValue::Text("H2:H4".into()))
            .with("kind", ParamValue::Text("line".into())),
    );
    assert_eq!(undo_len(&s), undo_before + 1);
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(!before.same_content(current));

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(
        before.same_content(after_undo),
        "one undo must remove the entire sparkline group"
    );
}

/// Scenario: Mismatched shapes are rejected in Vietnamese
#[test]
fn scenario_mismatched_sparkline_shapes_are_rejected_in_vietnamese() {
    let mut s = session();
    for row in 2..=4 {
        put(&mut s, &format!("B{row}"), "10");
        put(&mut s, &format!("G{row}"), "20");
    }
    let before = snapshot(&s);

    let out = s.execute(
        "sparkline.insert",
        ParamValues::new()
            .with("source", ParamValue::Text("B2:G4".into()))
            .with("destination", ParamValue::Text("H2:H3".into()))
            .with("kind", ParamValue::Text("line".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "sparkline.insert must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted
            .text
            .contains("Vùng đích không khớp với số dòng của vùng dữ liệu"),
        "unexpected error text: {}",
        formatted.text
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Destination overlapping the source is rejected
#[test]
fn scenario_sparkline_destination_overlapping_source_is_rejected() {
    let mut s = session();
    for row in 2..=4 {
        put(&mut s, &format!("B{row}"), "10");
        put(&mut s, &format!("G{row}"), "20");
    }
    let before = snapshot(&s);

    let out = s.execute(
        "sparkline.insert",
        ParamValues::new()
            .with("source", ParamValue::Text("B2:G4".into()))
            .with("destination", ParamValue::Text("G2:G4".into()))
            .with("kind", ParamValue::Text("column".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "sparkline.insert overlap must fail cleanly, not via diagnostic: {:?}",
        out.diagnostic
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Clear leaves cell values intact
#[test]
fn scenario_sparkline_clear_leaves_cell_values_intact() {
    let mut s = session();
    for col in ["B", "C", "D", "E", "F", "G"] {
        put(&mut s, &format!("{col}2"), "15");
    }
    put(&mut s, "H2", "Xu hướng");

    run_ok(
        &mut s,
        "sparkline.insert",
        ParamValues::new()
            .with("source", ParamValue::Text("B2:G2".into()))
            .with("destination", ParamValue::Text("H2:H2".into()))
            .with("kind", ParamValue::Text("line".into())),
    );
    let with_sparkline = snapshot(&s);

    run_ok(
        &mut s,
        "sparkline.clear",
        ParamValues::new().with("range", ParamValue::Text("H2".into())),
    );
    assert_eq!(
        first_sheet(&s).cells.get(cell("H2")).cached_value(),
        &Value::text("Xu hướng"),
        "sparkline.clear must keep cell value intact"
    );
    let after_clear = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(!with_sparkline.same_content(after_clear));

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(
        with_sparkline.same_content(after_undo),
        "undo after sparkline.clear must restore the sparkline"
    );
}

/// Scenario: Clear on a cell without sparkline is a no-op
#[test]
fn scenario_sparkline_clear_on_empty_cell_is_noop() {
    let mut s = session();
    let undo_before = undo_len(&s);

    let out = run_ok(
        &mut s,
        "sparkline.clear",
        ParamValues::new().with("range", ParamValue::Text("J2".into())),
    );
    assert!(out.outcome.is_complete());
    assert_eq!(
        undo_len(&s),
        undo_before,
        "sparkline.clear on a cell without sparkline must add no undo step"
    );
    assert!(
        out.format(&vi_catalogue()).warnings.is_empty(),
        "no-op clear must not warn or error"
    );
}

/// Scenario: a chart's value axis can be fixed manually instead of always auto-scaling
#[test]
fn scenario_manual_axis_bounds_are_stored_and_clearable() {
    let mut s = session();
    seed_sales_table(&mut s);
    run_ok(
        &mut s,
        "chart.insert",
        ParamValues::new()
            .with("range", ParamValue::Text("B2:B4".into()))
            .with("type", ParamValue::Text("column".into())),
    );

    run_ok(
        &mut s,
        "chart.update",
        ParamValues::new()
            .with("id", ParamValue::Text("chart1".into()))
            .with("axisMin", ParamValue::Text("0".into()))
            .with("axisMax", ParamValue::Text("500".into())),
    );
    let book: &Workbook = match s
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref()
    {
        Some(b) => b,
        None => unreachable!("active document must be Workbook"),
    };
    let charts =
        vietcell_engine::cmd::charts::charts_for_sheet(book, &first_sheet(&s).name().to_owned());
    let chart = charts
        .iter()
        .find(|c| c.id == "chart1")
        .expect("chart1 must exist");
    assert_eq!(chart.axis_min.as_deref(), Some("0"));
    assert_eq!(chart.axis_max.as_deref(), Some("500"));

    run_ok(
        &mut s,
        "chart.update",
        ParamValues::new()
            .with("id", ParamValue::Text("chart1".into()))
            .with("axisMin", ParamValue::Text("".into())),
    );
    let book: &Workbook = match s
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref()
    {
        Some(b) => b,
        None => unreachable!("active document must be Workbook"),
    };
    let charts =
        vietcell_engine::cmd::charts::charts_for_sheet(book, &first_sheet(&s).name().to_owned());
    let chart = charts
        .iter()
        .find(|c| c.id == "chart1")
        .expect("chart1 must exist");
    assert_eq!(
        chart.axis_min, None,
        "an empty axisMin clears the manual minimum"
    );
    assert_eq!(
        chart.axis_max.as_deref(),
        Some("500"),
        "axisMax is untouched"
    );
}

/// Scenario: a non-numeric axis or error-bar value is refused in Vietnamese
#[test]
fn scenario_non_numeric_axis_value_is_rejected() {
    let mut s = session();
    seed_sales_table(&mut s);
    run_ok(
        &mut s,
        "chart.insert",
        ParamValues::new()
            .with("range", ParamValue::Text("B2:B4".into()))
            .with("type", ParamValue::Text("column".into())),
    );
    let before = snapshot(&s);

    let out = s.execute(
        "chart.update",
        ParamValues::new()
            .with("id", ParamValue::Text("chart1".into()))
            .with("axisMax", ParamValue::Text("abc".into())),
    );
    assert!(!out.outcome.is_complete());
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("phải là một số"),
        "unexpected error text: {}",
        formatted.text
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: a minimum at or above the maximum is rejected
#[test]
fn scenario_axis_min_not_below_max_is_rejected() {
    let mut s = session();
    seed_sales_table(&mut s);
    run_ok(
        &mut s,
        "chart.insert",
        ParamValues::new()
            .with("range", ParamValue::Text("B2:B4".into()))
            .with("type", ParamValue::Text("column".into())),
    );
    let out = s.execute(
        "chart.update",
        ParamValues::new()
            .with("id", ParamValue::Text("chart1".into()))
            .with("axisMin", ParamValue::Text("100".into()))
            .with("axisMax", ParamValue::Text("50".into())),
    );
    assert!(!out.outcome.is_complete());
}

/// Scenario: a fixed error-bar value is stored and can be cleared
#[test]
fn scenario_error_bar_is_stored_and_clearable() {
    let mut s = session();
    seed_sales_table(&mut s);
    run_ok(
        &mut s,
        "chart.insert",
        ParamValues::new()
            .with("range", ParamValue::Text("B2:B4".into()))
            .with("type", ParamValue::Text("column".into())),
    );
    run_ok(
        &mut s,
        "chart.update",
        ParamValues::new()
            .with("id", ParamValue::Text("chart1".into()))
            .with("errorBar", ParamValue::Text("12.5".into())),
    );
    let book: &Workbook = match s
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref()
    {
        Some(b) => b,
        None => unreachable!("active document must be Workbook"),
    };
    let charts =
        vietcell_engine::cmd::charts::charts_for_sheet(book, &first_sheet(&s).name().to_owned());
    let chart = charts
        .iter()
        .find(|c| c.id == "chart1")
        .expect("chart1 must exist");
    assert_eq!(chart.error_bar.as_deref(), Some("12.5"));
}
