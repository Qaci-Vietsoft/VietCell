#![cfg(test)]
//! Independent QA scenario tests for `add-what-if-and-solver-tools`.
//!
//! Covers `analysis/what-if` and `analysis/data-tools` delta specs via
//! `Session::execute`.

use std::sync::atomic::{AtomicU64, Ordering};
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    value::{CellError, Value},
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

fn number_at(s: &Session, address: &str) -> f64 {
    match value_at(s, address) {
        Value::Number(v) => v,
        other => unreachable!("{address} expected number, got {other:?}"),
    }
}

fn snapshot(s: &Session) -> std::sync::Arc<dyn vietcell_engine::session::content::Content> {
    match s.active_document() {
        Some(doc) => doc.content_snapshot(),
        None => unreachable!("active document must exist"),
    }
}

fn assert_approx(actual: f64, expected: f64, tol: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{label}: expected {expected} +/- {tol}, got {actual}"
    );
}

/// Scenario: Goal seek converges
#[test]
fn scenario_goal_seek_converges_and_undoes() {
    let mut s = session();
    put(&mut s, "B1", "10");
    put(&mut s, "B2", "=B1*2");

    run_ok(
        &mut s,
        "whatif.goalSeek",
        ParamValues::new()
            .with("targetCell", ParamValue::Cell(cell("B2")))
            .with("targetValue", ParamValue::Number(50.0))
            .with("changingCell", ParamValue::Cell(cell("B1"))),
    );

    assert_approx(number_at(&s, "B1"), 25.0, 1e-4, "B1 after goal seek");
    assert_approx(number_at(&s, "B2"), 50.0, 1e-4, "B2 after goal seek");

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_approx(number_at(&s, "B1"), 10.0, 1e-9, "B1 restored after undo");
}

/// Scenario: Unreachable target restores the input
#[test]
fn scenario_goal_seek_unreachable_target_restores_input() {
    let mut s = session();
    put(&mut s, "B1", "10");
    put(&mut s, "B2", "=ABS(B1)");

    let out = s.execute(
        "whatif.goalSeek",
        ParamValues::new()
            .with("targetCell", ParamValue::Cell(cell("B2")))
            .with("targetValue", ParamValue::Number(-5.0))
            .with("changingCell", ParamValue::Cell(cell("B1"))),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "whatif.goalSeek must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("Goal Seek không tìm được nghiệm"),
        "unexpected error text: {}",
        formatted.text
    );
    assert_approx(
        number_at(&s, "B1"),
        10.0,
        1e-9,
        "B1 must remain 10 when unreachable",
    );
}

/// Scenario: Target cell is not a formula
#[test]
fn scenario_goal_seek_non_formula_target_is_rejected() {
    let mut s = session();
    put(&mut s, "B1", "10");
    put(&mut s, "B2", "7");

    let out = s.execute(
        "whatif.goalSeek",
        ParamValues::new()
            .with("targetCell", ParamValue::Cell(cell("B2")))
            .with("targetValue", ParamValue::Number(50.0))
            .with("changingCell", ParamValue::Cell(cell("B1"))),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "whatif.goalSeek must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("Ô đặt phải chứa công thức"),
        "unexpected error text: {}",
        formatted.text
    );
}

/// Scenario: One-variable table
#[test]
fn scenario_data_table_one_variable() {
    let mut s = session();
    put(&mut s, "B1", "10");
    put(&mut s, "D1", "=B1*1,1");
    put(&mut s, "C2", "100");
    put(&mut s, "C3", "200");
    put(&mut s, "C4", "300");

    run_ok(
        &mut s,
        "whatif.dataTable",
        ParamValues::new()
            .with("range", ParamValue::Range(range("C1:D4")))
            .with("columnInput", ParamValue::Cell(cell("B1"))),
    );

    assert_approx(number_at(&s, "D2"), 110.0, 1e-6, "D2");
    assert_approx(number_at(&s, "D3"), 220.0, 1e-6, "D3");
    assert_approx(number_at(&s, "D4"), 330.0, 1e-6, "D4");
}

/// Scenario: Table exceeding the limit is rejected
#[test]
fn scenario_data_table_exceeding_limit_is_rejected() {
    let mut s = session();
    put(&mut s, "B1", "10");
    put(&mut s, "D1", "=B1*2");
    let before = snapshot(&s);

    let out = s.execute(
        "whatif.dataTable",
        ParamValues::new()
            .with("range", ParamValue::Range(range("C1:ZZ2000")))
            .with("columnInput", ParamValue::Cell(cell("B1"))),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "whatif.dataTable must reject oversized table cleanly: {:?}",
        out.diagnostic
    );
    let current = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(current));
}

/// Scenario: Apply a saved scenario (plus delete)
#[test]
fn scenario_save_apply_and_delete_scenario() {
    let mut s = session();
    put(&mut s, "B1", "100");
    put(&mut s, "B2", "0,05");

    run_ok(
        &mut s,
        "whatif.scenarioSave",
        ParamValues::new()
            .with("name", ParamValue::Text("Lạc quan".into()))
            .with("cells", ParamValue::Text("B1,B2".into()))
            .with("values", ParamValue::Text("120;0.1".into())),
    );

    run_ok(
        &mut s,
        "whatif.scenarioApply",
        ParamValues::new().with("name", ParamValue::Text("Lạc quan".into())),
    );
    assert_approx(number_at(&s, "B1"), 120.0, 1e-6, "B1 after scenarioApply");
    assert_approx(number_at(&s, "B2"), 0.1, 1e-6, "B2 after scenarioApply");

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_approx(number_at(&s, "B1"), 100.0, 1e-6, "B1 after undo");
    assert_approx(number_at(&s, "B2"), 0.05, 1e-6, "B2 after undo");

    run_ok(
        &mut s,
        "whatif.scenarioDelete",
        ParamValues::new().with("name", ParamValue::Text("Lạc quan".into())),
    );
}

/// Scenario: Duplicate scenario name
#[test]
fn scenario_duplicate_scenario_name_is_rejected() {
    let mut s = session();
    put(&mut s, "B1", "100");

    run_ok(
        &mut s,
        "whatif.scenarioSave",
        ParamValues::new()
            .with("name", ParamValue::Text("Lạc quan".into()))
            .with("cells", ParamValue::Text("B1".into()))
            .with("values", ParamValue::Text("120".into())),
    );

    let out = s.execute(
        "whatif.scenarioSave",
        ParamValues::new()
            .with("name", ParamValue::Text("Lạc quan".into()))
            .with("cells", ParamValue::Text("B1".into()))
            .with("values", ParamValue::Text("150".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "whatif.scenarioSave must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("Tên kịch bản đã tồn tại"),
        "unexpected error text: {}",
        formatted.text
    );
}

/// Scenario: Apply a missing scenario
#[test]
fn scenario_apply_missing_scenario_is_rejected() {
    let mut s = session();

    let out = s.execute(
        "whatif.scenarioApply",
        ParamValues::new().with("name", ParamValue::Text("Bi quan".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "whatif.scenarioApply must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("Không tìm thấy kịch bản"),
        "unexpected error text: {}",
        formatted.text
    );
}

/// Scenario: Feasible linear problem
#[test]
fn scenario_solver_feasible_linear_problem() {
    let mut s = session();
    put(&mut s, "B1", "0");
    put(&mut s, "B2", "0");
    put(&mut s, "C1", "=3*B1+2*B2");
    put(&mut s, "C2", "=B1+B2");

    let out = run_ok(
        &mut s,
        "solver.run",
        ParamValues::new()
            .with("objective", ParamValue::Cell(cell("C1")))
            .with("goal", ParamValue::Text("max".into()))
            .with("variables", ParamValue::Text("B1,B2".into()))
            .with(
                "constraints",
                ParamValue::Text("C2<=4;B1<=3;B1>=0;B2>=0".into()),
            ),
    );
    assert_approx(number_at(&s, "B1"), 3.0, 1e-3, "solver B1");
    assert_approx(number_at(&s, "B2"), 1.0, 1e-3, "solver B2");
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.to_lowercase().contains("tối ưu"),
        "solver report must state tối ưu, got: {}",
        formatted.text
    );
}

/// Scenario: Infeasible constraints
#[test]
fn scenario_solver_infeasible_constraints_restores_inputs() {
    let mut s = session();
    put(&mut s, "B1", "1");
    put(&mut s, "C1", "=B1");

    let out = s.execute(
        "solver.run",
        ParamValues::new()
            .with("objective", ParamValue::Cell(cell("C1")))
            .with("goal", ParamValue::Text("max".into()))
            .with("variables", ParamValue::Text("B1".into()))
            .with("constraints", ParamValue::Text("B1>=5;B1<=2".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "solver.run must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted
            .text
            .contains("Các ràng buộc mâu thuẫn, không có nghiệm"),
        "unexpected error text: {}",
        formatted.text
    );
    assert_approx(
        number_at(&s, "B1"),
        1.0,
        1e-9,
        "B1 unchanged when infeasible",
    );
}

/// Scenario: Time limit reached
#[test]
fn scenario_solver_time_limit_reached_restores_inputs() {
    let mut s = session();
    let mut vars = Vec::new();
    let mut terms = Vec::new();
    let mut constraints = Vec::new();
    for i in 1..=20 {
        let addr = format!("B{i}");
        put(&mut s, &addr, "0");
        vars.push(addr.clone());
        terms.push(format!("{i}*{addr}"));
        constraints.push(format!("{addr}>=0"));
        constraints.push(format!("{addr}<=10"));
    }
    put(&mut s, "C1", &format!("={}", terms.join("+")));

    let out = s.execute(
        "solver.run",
        ParamValues::new()
            .with("objective", ParamValue::Cell(cell("C1")))
            .with("goal", ParamValue::Text("max".into()))
            .with("variables", ParamValue::Text(vars.join(",")))
            .with("constraints", ParamValue::Text(constraints.join(";")))
            .with("timeLimitMs", ParamValue::Number(0.001)),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "solver.run must handle time limit cleanly: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.to_lowercase().contains("hết giới hạn"),
        "expected time-limit status in Vietnamese, got: {}",
        formatted.text
    );
    assert_approx(number_at(&s, "B1"), 0.0, 1e-9, "B1 restored on timeout");
}

/// Scenario: Describe a numeric column
#[test]
fn scenario_analysis_describe_numeric_column_and_undo() {
    let mut s = session();
    put(&mut s, "A1", "Điểm");
    put(&mut s, "A2", "2");
    put(&mut s, "A3", "4");
    put(&mut s, "A4", "4");
    put(&mut s, "A5", "6");
    let before = snapshot(&s);

    run_ok(
        &mut s,
        "analysis.describe",
        ParamValues::new()
            .with("range", ParamValue::Range(range("A2:A5")))
            .with("destination", ParamValue::Cell(cell("C1"))),
    );

    let sh = first_sheet(&s);
    let mut found_numbers = Vec::new();
    for col in 3..=6u32 {
        for row in 1..=10u32 {
            if let Ok(addr) = CellAddr::new(row, col)
                && let Value::Number(v) = sh.cells.get(addr).cached_value()
            {
                found_numbers.push(*v);
            }
        }
    }
    for expected in [4.0, 2.0, 6.0] {
        assert!(
            found_numbers.iter().any(|v| (*v - expected).abs() < 1e-6),
            "describe table must contain {expected}, got {found_numbers:?}"
        );
    }

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(after_undo));
}

/// Scenario: Range without numbers is rejected
#[test]
fn scenario_analysis_describe_without_numbers_is_rejected() {
    let mut s = session();
    put(&mut s, "A2", "Một");
    put(&mut s, "A3", "Hai");
    put(&mut s, "A4", "Ba");
    put(&mut s, "A5", "Bốn");

    let out = s.execute(
        "analysis.describe",
        ParamValues::new()
            .with("range", ParamValue::Range(range("A2:A5")))
            .with("destination", ParamValue::Cell(cell("C1"))),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "analysis.describe must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("Vùng dữ liệu không có giá trị số"),
        "unexpected error text: {}",
        formatted.text
    );
}

/// Scenario: Single value has no sample deviation
#[test]
fn scenario_analysis_describe_single_value_handles_sample_deviation() {
    let mut s = session();
    put(&mut s, "A2", "5");

    run_ok(
        &mut s,
        "analysis.describe",
        ParamValues::new()
            .with("range", ParamValue::Range(range("A2:A2")))
            .with("destination", ParamValue::Cell(cell("C1"))),
    );

    let sh = first_sheet(&s);
    let mut count_five = 0usize;
    let mut count_one = 0usize;
    for col in 3..=6u32 {
        for row in 1..=10u32 {
            if let Ok(addr) = CellAddr::new(row, col) {
                match sh.cells.get(addr).cached_value() {
                    Value::Number(v) if (*v - 5.0).abs() < 1e-6 => count_five += 1,
                    Value::Number(v) if (*v - 1.0).abs() < 1e-6 => count_one += 1,
                    Value::Error(CellError::DivisionByZero) | Value::Blank | Value::Text(_) => {}
                    _ => {}
                }
            }
        }
    }
    assert!(count_one >= 1, "single-value count=1 must be populated");
    assert!(
        count_five >= 3,
        "mean=5, min=5, max=5 must all be populated"
    );
}

/// Scenario: Linked consolidation updates with source
#[test]
fn scenario_linked_consolidation_updates_with_source() {
    let mut s = session();
    put(&mut s, "A1", "Mục");
    put(&mut s, "B1", "Giá trị");
    put(&mut s, "A2", "A");
    put(&mut s, "B2", "10");

    put(&mut s, "D1", "Mục");
    put(&mut s, "E1", "Giá trị");
    put(&mut s, "D2", "A");
    put(&mut s, "E2", "20");

    run_ok(
        &mut s,
        "data.consolidate",
        ParamValues::new()
            .with("sources", ParamValue::Text("A1:B2;D1:E2".into()))
            .with("destination", ParamValue::Cell(cell("G1")))
            .with("function", ParamValue::Text("sum".into()))
            .with("byLabels", ParamValue::Logical(true))
            .with("createLinks", ParamValue::Logical(true)),
    );

    let sh = first_sheet(&s);
    let mut initial_30 = None;
    for col in 7..=10u32 {
        for row in 1..=6u32 {
            if let Ok(addr) = CellAddr::new(row, col)
                && let Value::Number(v) = sh.cells.get(addr).cached_value()
                && (*v - 30.0).abs() < 1e-6
            {
                initial_30 = Some(addr);
            }
        }
    }
    let target_cell = match initial_30 {
        Some(a) => a,
        None => unreachable!("linked consolidation must produce 30"),
    };

    put(&mut s, "B2", "15");
    assert_approx(
        number_at(&s, &target_cell.to_string()),
        35.0,
        1e-6,
        "linked consolidation must update from 30 to 35 when source changes from 10 to 15",
    );
}

/// Scenario: No source ranges provided
#[test]
fn scenario_consolidate_no_sources_is_rejected() {
    let mut s = session();

    let out = s.execute(
        "data.consolidate",
        ParamValues::new()
            .with("sources", ParamValue::Text(String::new()))
            .with("destination", ParamValue::Cell(cell("G1"))),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "data.consolidate must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted.text.contains("Chưa chọn vùng nguồn để hợp nhất"),
        "unexpected error text: {}",
        formatted.text
    );
}

fn seed_workbook_with_tables(s: &mut Session, duplicate_customer_key: bool) {
    put(s, "A1", "Mã");
    put(s, "B1", "Tên");
    put(s, "A2", "KH01");
    put(s, "B2", "An");
    put(
        s,
        "A3",
        if duplicate_customer_key {
            "KH01"
        } else {
            "KH02"
        },
    );
    put(s, "B3", "Bình");

    put(s, "D1", "MãĐơn");
    put(s, "E1", "MãKH");
    put(s, "D2", "DH01");
    put(s, "E2", "KH01");
    put(s, "D3", "DH02");
    put(s, "E3", "KH02");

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
            name: "KhachHang".into(),
            range: range("A1:B3"),
            header_row: true,
            totals_row: false,
            columns: vec![
                TableColumn {
                    id: 1,
                    name: "Mã".into(),
                    totals_formula: None,
                    totals_label: None,
                },
                TableColumn {
                    id: 2,
                    name: "Tên".into(),
                    totals_formula: None,
                    totals_label: None,
                },
            ],
            style: TableStyle::default(),
        });
        sh.tables.push(Table {
            id: 2,
            name: "DonHang".into(),
            range: range("D1:E3"),
            header_row: true,
            totals_row: false,
            columns: vec![
                TableColumn {
                    id: 1,
                    name: "MãĐơn".into(),
                    totals_formula: None,
                    totals_label: None,
                },
                TableColumn {
                    id: 2,
                    name: "MãKH".into(),
                    totals_formula: None,
                    totals_label: None,
                },
            ],
            style: TableStyle::default(),
        });
    }

    let bytes =
        match vietcell_io::spreadsheet::write(&cmd::file::export_book(&book, Default::default())) {
            Ok(b) => b,
            Err(e) => unreachable!("export must succeed: {e}"),
        };
    let path = std::env::temp_dir().join(format!(
        "vietcell-rel-{}-{}.xlsx",
        std::process::id(),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    if let Err(e) = std::fs::write(&path, bytes) {
        unreachable!("write temp xlsx must succeed: {e}");
    }
    run_ok(
        s,
        "file.open",
        ParamValues::new().with("path", ParamValue::Text(path.display().to_string())),
    );
    let _ = std::fs::remove_file(&path);
}

/// Scenario: Create a valid relationship
#[test]
fn scenario_create_valid_table_relationship_and_undo() {
    let mut s = session();
    seed_workbook_with_tables(&mut s, false);
    let before = snapshot(&s);

    run_ok(
        &mut s,
        "data.relationship",
        ParamValues::new()
            .with("from", ParamValue::Text("DonHang[MãKH]".into()))
            .with("to", ParamValue::Text("KhachHang[Mã]".into())),
    );
    let after = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(!before.same_content(after));

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after_undo = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(after_undo));
}

/// Scenario: Duplicate key on the one side
#[test]
fn scenario_relationship_duplicate_key_on_one_side_is_rejected() {
    let mut s = session();
    seed_workbook_with_tables(&mut s, true);

    let out = s.execute(
        "data.relationship",
        ParamValues::new()
            .with("from", ParamValue::Text("DonHang[MãKH]".into()))
            .with("to", ParamValue::Text("KhachHang[Mã]".into())),
    );
    assert!(!out.outcome.is_complete());
    assert!(
        out.diagnostic.is_none(),
        "data.relationship must be registered: {:?}",
        out.diagnostic
    );
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted
            .text
            .contains("Cột khoá bên một phải có giá trị duy nhất"),
        "unexpected error text: {}",
        formatted.text
    );
}
