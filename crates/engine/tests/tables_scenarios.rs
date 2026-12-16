#![cfg(test)]
//! Independent QA scenario tests for `add-tables-and-design-tab`.

use vietcell_core::{
    addr::CellAddr,
    value::{CellError, Value},
};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamKind, ParamSpec, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, cells::CellContent, sheet::Sheet};

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    s.execute("file.new", ParamValues::new());
    s
}

fn vi_catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(c) => c,
        Err(e) => unreachable!("Vietnamese catalogue must load: {e}"),
    }
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} must succeed: {o:?}");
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

fn select_range(s: &mut Session, range: &str) {
    let start = match range.split(':').next() {
        Some(part) => part,
        None => range,
    };
    run_ok(
        s,
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(start)))
            .with("range", ParamValue::Text(range.into())),
    );
}

fn select_cell(s: &mut Session, address: &str) {
    run_ok(
        s,
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell(address))),
    );
}

fn book(s: &Session) -> &Workbook {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be Workbook"),
    }
}

fn first_sheet(s: &Session) -> &Sheet {
    match book(s).sheets().first() {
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

fn formula_source(s: &Session, address: &str) -> String {
    match &first_sheet(s).cells.get(cell(address)).content {
        CellContent::Formula { source, .. } => source.clone(),
        other => unreachable!("{address} expected formula, got {other:?}"),
    }
}

fn undo_len(s: &Session) -> usize {
    match s.active_document() {
        Some(doc) => doc.history().undo_len(),
        None => unreachable!("active document must exist"),
    }
}

fn require_command(s: &Session, id: &str) -> &'static [ParamSpec] {
    match s.registry().resolve(id) {
        Some((spec, _)) => spec.params,
        None => unreachable!("command `{id}` must be registered in workbook registry"),
    }
}

fn build_params(schema: &[ParamSpec], candidates: &[(&[&str], &str)]) -> ParamValues {
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    for (keys, val) in candidates {
        if let Some(spec) = schema.iter().find(|p| keys.contains(&p.name))
            && !pairs.iter().any(|(existing, _)| *existing == spec.name)
        {
            let chosen = match spec.kind {
                ParamKind::Choice => spec
                    .choices
                    .iter()
                    .copied()
                    .find(|c| c.eq_ignore_ascii_case(val))
                    .unwrap_or(*val),
                _ => *val,
            };
            pairs.push((spec.name, chosen));
        }
    }
    match ParamValues::from_text(schema, pairs) {
        Ok(p) => p,
        Err(e) => unreachable!("failed to build params from schema: {e}"),
    }
}

fn exec_with_candidates(
    s: &mut Session,
    id: &str,
    candidates: &[(&[&str], &str)],
) -> CommandOutcome {
    let schema = require_command(s, id);
    let params = build_params(schema, candidates);
    s.execute(id, params)
}

fn seed_sample_table_cells(s: &mut Session) {
    put(s, "A1", "Tên");
    put(s, "B1", "Lớp");
    put(s, "C1", "Điểm");
    put(s, "A2", "An");
    put(s, "B2", "12A");
    put(s, "C2", "5");
    put(s, "A3", "Bình");
    put(s, "B3", "12A");
    put(s, "C3", "6");
    put(s, "A4", "Cường");
    put(s, "B4", "12B");
    put(s, "C4", "7");
    put(s, "A5", "Dung");
    put(s, "B5", "12B");
    put(s, "C5", "8");
}

fn create_table(s: &mut Session, range: &str, header: bool) -> CommandOutcome {
    select_range(s, range);
    let header_str = if header { "true" } else { "false" };
    exec_with_candidates(
        s,
        "insert.table",
        &[
            (&["range", "ref"], range),
            (
                &["header", "hasHeaders", "hasHeader", "headers"],
                header_str,
            ),
        ],
    )
}

/// Scenario: Create a table with header row
#[test]
fn scenario_create_a_table_with_header_row() {
    let mut s = session();
    seed_sample_table_cells(&mut s);
    let undo_before = undo_len(&s);

    let outcome = create_table(&mut s, "A1:C5", true);
    assert!(
        outcome.outcome.is_complete(),
        "insert.table must succeed: {outcome:?}"
    );

    assert_eq!(
        undo_len(&s),
        undo_before + 1,
        "undo must increase by 1 step"
    );
    let tables = &first_sheet(&s).tables;
    assert_eq!(tables.len(), 1, "workbook must contain 1 table");
    let table = match tables.first() {
        Some(t) => t,
        None => unreachable!("table must exist"),
    };
    assert_eq!(table.name, "Bang1");
    assert_eq!(table.range.to_a1(), "A1:C5");
    assert!(table.header_row);
    let col_names: Vec<&str> = table.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(col_names, vec!["Tên", "Lớp", "Điểm"]);

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert!(
        first_sheet(&s).tables.is_empty(),
        "one undo must remove Bang1"
    );
}

/// Scenario: Header row missing text generates column names
#[test]
fn scenario_header_row_missing_text_generates_column_names() {
    let mut s = session();
    put(&mut s, "B1", "Điểm");
    put(&mut s, "A2", "An");
    put(&mut s, "B2", "8");
    put(&mut s, "A3", "Bình");
    put(&mut s, "B3", "9");

    let outcome = create_table(&mut s, "A1:B3", true);
    assert!(
        outcome.outcome.is_complete(),
        "insert.table must succeed: {outcome:?}"
    );

    let table = match first_sheet(&s).tables.first() {
        Some(t) => t,
        None => unreachable!("table must exist"),
    };
    let first_col = match table.columns.first() {
        Some(c) => c,
        None => unreachable!("first column must exist"),
    };
    assert_eq!(first_col.name, "Cột1");
    assert_eq!(value_at(&s, "A1"), Value::text("Cột1"));
}

/// Scenario: Overlapping table is rejected in Vietnamese
#[test]
fn scenario_overlapping_table_is_rejected_in_vietnamese() {
    let mut s = session();
    seed_sample_table_cells(&mut s);
    let first = create_table(&mut s, "A1:C5", true);
    assert!(first.outcome.is_complete(), "{first:?}");
    let before = book(&s).clone();
    let undo_before = undo_len(&s);

    let overlap = create_table(&mut s, "B3:D8", true);
    assert!(
        !overlap.outcome.is_complete(),
        "overlapping table must be rejected"
    );
    assert_eq!(book(&s), &before, "data must stay unchanged on rejection");
    assert_eq!(undo_len(&s), undo_before);

    let vi = vi_catalogue();
    let text = overlap.format(&vi).text;
    assert!(
        text.contains("Vùng chọn giao với bảng khác."),
        "expected Vietnamese overlap message, got `{text}`"
    );
}

/// Scenario: Rename to duplicate name
#[test]
fn scenario_rename_to_duplicate_name() {
    let mut s = session();
    put(&mut s, "A1", "Tháng");
    put(&mut s, "B1", "Số");
    put(&mut s, "A2", "1");
    put(&mut s, "B2", "100");
    assert!(create_table(&mut s, "A1:B2", true).outcome.is_complete());

    select_cell(&mut s, "A1");
    let rename1 = exec_with_candidates(
        &mut s,
        "table.rename",
        &[
            (&["table", "oldName", "from"], "Bang1"),
            (&["name", "newName", "to"], "DoanhThu"),
        ],
    );
    assert!(rename1.outcome.is_complete(), "{rename1:?}");

    put(&mut s, "D1", "Cột");
    put(&mut s, "E1", "Giá");
    put(&mut s, "D2", "X");
    put(&mut s, "E2", "50");
    assert!(create_table(&mut s, "D1:E2", true).outcome.is_complete());

    select_cell(&mut s, "D1");
    // Table auto-naming reuses the lowest free "BangN" slot, so once "Bang1" is
    // renamed away, the second table takes that name back rather than "Bang2".
    let dup = exec_with_candidates(
        &mut s,
        "table.rename",
        &[
            (&["table", "oldName", "from"], "Bang1"),
            (&["name", "newName", "to"], "DoanhThu"),
        ],
    );
    assert!(
        !dup.outcome.is_complete(),
        "duplicate table name must be rejected"
    );
    let vi = vi_catalogue();
    let msg = dup.format(&vi).text;
    assert!(
        msg.contains("Tên bảng đã tồn tại."),
        "expected duplicate Vietnamese message, got `{msg}`"
    );
}

/// Scenario: Rename to cell-like name
#[test]
fn scenario_rename_to_cell_like_name() {
    let mut s = session();
    seed_sample_table_cells(&mut s);
    assert!(create_table(&mut s, "A1:C5", true).outcome.is_complete());

    select_cell(&mut s, "A1");
    let res = exec_with_candidates(
        &mut s,
        "table.rename",
        &[
            (&["table", "oldName", "from"], "Bang1"),
            (&["name", "newName", "to"], "A1"),
        ],
    );
    assert!(
        !res.outcome.is_complete(),
        "cell-like table name `A1` must be rejected"
    );
    let vi = vi_catalogue();
    let msg = res.format(&vi).text;
    assert!(
        msg.contains("Tên bảng không hợp lệ."),
        "expected invalid name Vietnamese message, got `{msg}`"
    );
}

/// Scenario: Rename with Vietnamese letters
#[test]
fn scenario_rename_with_vietnamese_letters() {
    let mut s = session();
    seed_sample_table_cells(&mut s);
    assert!(create_table(&mut s, "A1:C5", true).outcome.is_complete());
    put(&mut s, "E1", "=SUM(Bang1[Điểm])");
    assert_eq!(value_at(&s, "E1"), Value::Number(26.0));

    select_cell(&mut s, "A1");
    let res = exec_with_candidates(
        &mut s,
        "table.rename",
        &[
            (&["table", "oldName", "from"], "Bang1"),
            (&["name", "newName", "to"], "DoanhThuQuý"),
        ],
    );
    assert!(
        res.outcome.is_complete(),
        "Vietnamese table name must succeed: {res:?}"
    );

    let table = match first_sheet(&s).tables.first() {
        Some(t) => t,
        None => unreachable!("table must exist"),
    };
    assert_eq!(table.name, "DoanhThuQuý");
    let updated_formula = formula_source(&s, "E1");
    assert!(
        updated_formula.contains("DoanhThuQuý["),
        "formula must update to `DoanhThuQuý[...]`, got `{updated_formula}`"
    );
    assert_eq!(value_at(&s, "E1"), Value::Number(26.0));
}

/// Scenario: Convert table to range keeps values
#[test]
fn scenario_convert_table_to_range_keeps_values() {
    let mut s = session();
    seed_sample_table_cells(&mut s);
    assert!(create_table(&mut s, "A1:C5", true).outcome.is_complete());
    put(&mut s, "E1", "=SUM(Bang1[Điểm])");
    assert_eq!(value_at(&s, "E1"), Value::Number(26.0));

    select_cell(&mut s, "B2");
    let res = exec_with_candidates(
        &mut s,
        "table.convertToRange",
        &[(&["table", "name"], "Bang1")],
    );
    assert!(
        res.outcome.is_complete(),
        "convertToRange must succeed: {res:?}"
    );

    assert!(first_sheet(&s).tables.is_empty(), "table must be deleted");
    assert_eq!(value_at(&s, "A1"), Value::text("Tên"));
    assert_eq!(value_at(&s, "C5"), Value::Number(8.0));
    let rewritten = formula_source(&s, "E1");
    assert!(
        !rewritten.contains("Bang1["),
        "structured reference must convert to cell range address, got `{rewritten}`"
    );
    assert_eq!(value_at(&s, "E1"), Value::Number(26.0));
}

/// Scenario: Resize that drops the header row is rejected
#[test]
fn scenario_resize_that_drops_the_header_row_is_rejected() {
    let mut s = session();
    seed_sample_table_cells(&mut s);
    assert!(create_table(&mut s, "A1:C5", true).outcome.is_complete());

    select_cell(&mut s, "A1");
    let res = exec_with_candidates(
        &mut s,
        "table.resize",
        &[(&["table", "name"], "Bang1"), (&["range", "ref"], "A2:C5")],
    );
    assert!(
        !res.outcome.is_complete(),
        "resize dropping header row must be rejected"
    );
    let vi = vi_catalogue();
    let msg = res.format(&vi).text;
    assert!(
        msg.contains("Hàng tiêu đề phải nằm trong vùng bảng."),
        "expected header-row Vietnamese message, got `{msg}`"
    );
    let table = match first_sheet(&s).tables.first() {
        Some(t) => t,
        None => unreachable!("table must remain"),
    };
    assert_eq!(table.range.to_a1(), "A1:C5");
}

/// Scenario: Column reference in SUM
#[test]
fn scenario_column_reference_in_sum() {
    let mut s = session();
    seed_sample_table_cells(&mut s);
    assert!(create_table(&mut s, "A1:C5", true).outcome.is_complete());

    put(&mut s, "E1", "=SUM(Bang1[Điểm])");
    assert_eq!(value_at(&s, "E1"), Value::Number(26.0));
}

/// Scenario: Unknown column yields reference error
#[test]
fn scenario_unknown_column_yields_reference_error() {
    let mut s = session();
    seed_sample_table_cells(&mut s);
    assert!(create_table(&mut s, "A1:C5", true).outcome.is_complete());

    put(&mut s, "E1", "=SUM(Bang1[Xếp loại])");
    assert_eq!(value_at(&s, "E1"), Value::Error(CellError::BrokenReference));
    assert_eq!(first_sheet(&s).tables.len(), 1, "table must stay intact");
}

/// Scenario: Toggle Total Row (and verify all Design tab table commands are registered & undoable)
#[test]
fn scenario_toggle_total_row() {
    let mut s = session();
    seed_sample_table_cells(&mut s);
    assert!(create_table(&mut s, "A1:C5", true).outcome.is_complete());

    for cmd_id in [
        "insert.table",
        "home.formatAsTable",
        "table.rename",
        "table.resize",
        "table.convertToRange",
        "table.headerRow",
        "table.totalRow",
        "table.bandedRows",
        "table.bandedColumns",
        "table.firstColumn",
        "table.lastColumn",
        "table.style",
        "table.totalFunction",
    ] {
        require_command(&s, cmd_id);
    }

    select_cell(&mut s, "B3");
    let undo_before = undo_len(&s);
    let res = exec_with_candidates(
        &mut s,
        "table.totalRow",
        &[
            (&["table", "name"], "Bang1"),
            (&["enabled", "show"], "true"),
        ],
    );
    assert!(
        res.outcome.is_complete(),
        "table.totalRow must succeed: {res:?}"
    );
    assert_eq!(undo_len(&s), undo_before + 1);

    let table = match first_sheet(&s).tables.first() {
        Some(t) => t,
        None => unreachable!("table must exist"),
    };
    assert!(table.totals_row);
    assert_eq!(table.range.bottom_row(), 6, "total row added below table");

    run_ok(&mut s, "history.undo", ParamValues::new());
    let table_after_undo = match first_sheet(&s).tables.first() {
        Some(t) => t,
        None => unreachable!("table must exist"),
    };
    assert!(!table_after_undo.totals_row);
    assert_eq!(table_after_undo.range.bottom_row(), 5);
}

/// Scenario: Structured references (`[@Cột]`, `Bang1[#Headers]`) and XLSX round-trip
#[test]
fn scenario_structured_references_and_xlsx_roundtrip() {
    let mut s = session();
    seed_sample_table_cells(&mut s);
    assert!(create_table(&mut s, "A1:C5", true).outcome.is_complete());
    put(&mut s, "D2", "=[@Điểm]*2");
    assert_eq!(value_at(&s, "D2"), Value::Number(10.0));
    put(&mut s, "E1", "=COUNTA(Bang1[#Headers])");
    assert_eq!(value_at(&s, "E1"), Value::Number(3.0));

    let bytes = match vietcell_io::spreadsheet::write(&cmd::file::export_book(
        book(&s),
        Default::default(),
    )) {
        Ok(b) => b,
        Err(e) => unreachable!("xlsx write must succeed: {e}"),
    };
    let path = std::env::temp_dir().join(format!(
        "vietcell-table-roundtrip-{}.xlsx",
        std::process::id()
    ));
    if let Err(e) = std::fs::write(&path, bytes) {
        unreachable!("temp xlsx write failed: {e}");
    }
    let mut reopened = session();
    let opened = reopened.execute(
        "file.open",
        ParamValues::new().with("path", ParamValue::Text(path.display().to_string())),
    );
    let _ = std::fs::remove_file(&path);
    assert!(
        opened.outcome.is_complete(),
        "file.open must succeed: {opened:?}"
    );

    let tables_back = &first_sheet(&reopened).tables;
    assert_eq!(tables_back.len(), 1);
    let t = match tables_back.first() {
        Some(t) => t,
        None => unreachable!("reopened table must exist"),
    };
    assert_eq!(t.name, "Bang1");
    assert_eq!(t.range.to_a1(), "A1:C5");
    assert_eq!(value_at(&reopened, "D2"), Value::Number(10.0));
}
