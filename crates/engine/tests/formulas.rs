#![cfg(test)]
use vietcell_core::{
    addr::CellAddr,
    value::{CellError, Value},
};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::{Workbook, cells::CellContent};
fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    s.execute("file.new", ParamValues::new());
    s
}
fn set(s: &mut Session, at: &str, input: &str) {
    let result = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(at.parse().unwrap()))
            .with("text", ParamValue::Text(input.into())),
    );
    assert!(result.outcome.is_complete(), "{result:?}");
}
fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}
fn value(s: &Session, at: &str) -> Value {
    book(s).sheets()[0]
        .cells
        .get(at.parse().unwrap())
        .cached_value()
        .clone()
}
fn source(s: &Session, at: &str) -> String {
    match &book(s).sheets()[0].cells.get(at.parse().unwrap()).content {
        CellContent::Formula { source, .. } => source.clone(),
        other => panic!("{other:?}"),
    }
}
fn select(s: &mut Session, range: &str) {
    s.execute(
        "selection.set",
        ParamValues::new()
            .with(
                "cell",
                ParamValue::Cell(range.split(':').next().unwrap().parse().unwrap()),
            )
            .with("range", ParamValue::Text(range.into())),
    );
}
#[test]
fn vietnamese_formulas_recalculate_dependencies_and_undo_as_one_edit() {
    let mut s = session();
    set(&mut s, "A1", "8,75");
    set(&mut s, "A2", "9,25");
    set(&mut s, "B1", "=SUM(A1:A2;1,5)");
    set(&mut s, "C1", "=B1*2");
    assert_eq!(source(&s, "B1"), "SUM(A1:A2,1.5)");
    assert_eq!(value(&s, "B1"), Value::Number(19.5));
    assert_eq!(value(&s, "C1"), Value::Number(39.0));
    set(&mut s, "A1", "10");
    assert_eq!(value(&s, "C1"), Value::Number(41.5));
    s.execute("history.undo", ParamValues::new());
    assert_eq!(value(&s, "A1"), Value::Number(8.75));
    assert_eq!(value(&s, "C1"), Value::Number(39.0));
    assert_eq!(
        vietcell_engine::calculation::display_formula(&source(&s, "B1"), true),
        "=SUM(A1:A2;1,5)"
    );
}
#[test]
fn function_library_handles_lazy_if_let_lambda_errors_and_financial_functions() {
    let mut s = session();
    for (input, expected) in [
        ("=IF(TRUE;42;1/0)", Value::Number(42.0)),
        ("=LET(x;3;x*4)", Value::Number(12.0)),
        ("=LAMBDA(x;x+1)(4)", Value::Number(5.0)),
        ("=IFERROR(1/0;99)", Value::Number(99.0)),
        ("=ROUND(1,255;2)", Value::Number(1.26)),
        ("=1/0", Value::Error(CellError::DivisionByZero)),
        (
            "=UNDEFINED_FUNCTION(1)",
            Value::Error(CellError::UnknownName),
        ),
    ] {
        set(&mut s, "A1", input);
        assert_eq!(value(&s, "A1"), expected, "{input}");
    }
    set(&mut s, "A1", "=PMT(0,01;12;1000)");
    assert!(matches!(value(&s,"A1"), Value::Number(n) if (n + 88.8487886783).abs() < 1e-8));
    // Parity functions only: the Vietnamese extensions are counted apart.
    assert!(
        vietcell_engine::calculation::functions()
            .iter()
            .filter(|f| !f.extension)
            .count()
            >= 505
    );
    println!(
        "function catalogue {}",
        vietcell_engine::calculation::functions().len()
    );
}
#[test]
fn arrays_spill_resize_protect_children_and_clear_with_the_anchor() {
    let mut s = session();
    set(&mut s, "B1", "3");
    set(&mut s, "A1", "=SEQUENCE(B1)");
    assert_eq!(value(&s, "A3"), Value::Number(3.0));
    let before = book(&s).clone();
    let failed = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A2".parse().unwrap()))
            .with("text", ParamValue::Text("99".into())),
    );
    assert!(!failed.outcome.is_complete());
    assert_eq!(book(&s), &before);
    set(&mut s, "B1", "2");
    assert_eq!(value(&s, "A3"), Value::Blank);
    set(&mut s, "A1", "");
    assert_eq!(value(&s, "A2"), Value::Blank);
    assert!(book(&s).sheets()[0].spill_ranges.is_empty());
    s.execute("history.undo", ParamValues::new());
    assert_eq!(value(&s, "A2"), Value::Number(2.0));
}
#[test]
fn blocked_arrays_preserve_obstructions_and_unblock_after_clear() {
    let mut s = session();
    set(&mut s, "A2", "99");
    set(&mut s, "A1", "=SEQUENCE(3)");
    assert_eq!(value(&s, "A1"), Value::Error(CellError::BlockedSpill));
    assert_eq!(value(&s, "A2"), Value::Number(99.0));
    set(&mut s, "A2", "");
    assert_eq!(value(&s, "A3"), Value::Number(3.0));
}
#[test]
fn copying_a_complete_dynamic_array_recreates_its_children() {
    let mut s = session();
    set(&mut s, "A1", "=SEQUENCE(3)");
    select(&mut s, "A1:A3");
    assert!(
        s.execute("edit.copy", ParamValues::new())
            .outcome
            .is_complete()
    );
    select(&mut s, "C1");
    assert!(
        s.execute("edit.paste", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(source(&s, "C1"), "SEQUENCE(3)");
    assert_eq!(value(&s, "C3"), Value::Number(3.0));
    s.execute("history.undo", ParamValues::new());
    assert_eq!(value(&s, "C3"), Value::Blank);
    assert_eq!(value(&s, "A3"), Value::Number(3.0));
}
#[test]
fn fill_and_copy_adjust_mixed_references() {
    let mut s = session();
    set(&mut s, "A1", "2");
    set(&mut s, "A2", "3");
    set(&mut s, "B1", "=A1*$A$1");
    select(&mut s, "B1:B2");
    assert!(
        s.execute("home.fillDown", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(source(&s, "B2"), "A2*$A$1");
    assert_eq!(value(&s, "B2"), Value::Number(6.0));
    select(&mut s, "B1");
    s.execute("edit.copy", ParamValues::new());
    select(&mut s, "C2");
    assert!(
        s.execute("edit.paste", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(source(&s, "C2"), "B2*$A$1");
    assert_eq!(value(&s, "C2"), Value::Number(12.0));
}
#[test]
fn autosum_places_total_below_selection_and_can_be_undone() {
    let mut s = session();
    set(&mut s, "A1", "8,75");
    set(&mut s, "A2", "9,25");
    select(&mut s, "A1:A2");
    assert!(
        s.execute("home.autoSum", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s, "A3"), Value::Number(18.0));
    assert_eq!(
        s.active_document().unwrap().selection().active_cell,
        "A3".parse::<CellAddr>().unwrap()
    );
    s.execute("history.undo", ParamValues::new());
    assert_eq!(value(&s, "A3"), Value::Blank);
}
#[test]
fn autosum_on_a_single_cell_falls_back_to_the_row_to_the_left() {
    let mut s = session();
    set(&mut s, "B5", "4");
    set(&mut s, "C5", "6");
    select(&mut s, "D5");
    assert!(
        s.execute("home.autoSum", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(source(&s, "D5"), "SUM(B5:C5)");
    assert_eq!(value(&s, "D5"), Value::Number(10.0));
}
#[test]
fn autosum_on_a_single_cell_with_nothing_adjacent_reports_in_vietnamese() {
    let mut s = session();
    select(&mut s, "D5");
    let result = s.execute("home.autoSum", ParamValues::new());
    assert!(!result.outcome.is_complete());
    let formatted = result.format(&vietcell_i18n::Catalogue::vietnamese().unwrap());
    assert!(
        formatted
            .text
            .contains("Nhập số phía trên hoặc bên trái ô tính tổng"),
        "unexpected error text: {}",
        formatted.text
    );
}
#[test]
fn syntax_errors_and_hostile_nesting_leave_the_previous_cell_and_history_intact() {
    let mut s = session();
    set(&mut s, "A1", "7");
    let before = book(&s).clone();
    for input in [
        "=SUM(".into(),
        format!("={}1{}", "(".repeat(1000), ")".repeat(1000)),
        format!("={}1", "-".repeat(9000)),
    ] {
        let result = s.execute(
            "cell.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell("A1".parse().unwrap()))
                .with("text", ParamValue::Text(input)),
        );
        assert!(!result.outcome.is_complete());
        assert_eq!(book(&s), &before);
    }
}
#[test]
fn renamed_and_deleted_sheets_rewrite_formula_references_and_undo_restores_them() {
    let mut s = session();
    set(&mut s, "A1", "5");
    s.execute(
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text("Tổng".into())),
    );
    set(&mut s, "A1", "='Trang 1'!A1*2");
    s.execute(
        "sheet.rename",
        ParamValues::new()
            .with("sheet", ParamValue::Text("Trang 1".into()))
            .with("name", ParamValue::Text("Lớp 12".into())),
    );
    let sheet = book(&s).sheet_named("Tổng").unwrap();
    assert_eq!(
        sheet.cells.get("A1".parse().unwrap()).cached_value(),
        &Value::Number(10.0)
    );
    assert!(
        matches!(&sheet.cells.get("A1".parse().unwrap()).content,CellContent::Formula{source,..} if source.contains("Lớp 12"))
    );
    s.execute(
        "sheet.delete",
        ParamValues::new().with("sheet", ParamValue::Text("Lớp 12".into())),
    );
    assert_eq!(
        book(&s)
            .sheet_named("Tổng")
            .unwrap()
            .cells
            .get("A1".parse().unwrap())
            .cached_value(),
        &Value::Error(CellError::BrokenReference)
    );
    s.execute("history.undo", ParamValues::new());
    assert_eq!(
        book(&s)
            .sheet_named("Tổng")
            .unwrap()
            .cells
            .get("A1".parse().unwrap())
            .cached_value(),
        &Value::Number(10.0)
    );
}
#[test]
fn formulas_and_arrays_survive_xlsx_save_open_and_recalculation() {
    let mut s = session();
    set(&mut s, "A1", "=SEQUENCE(3)");
    set(&mut s, "B1", "=SUM(A1#)");
    set(&mut s, "C1", "=TRUE");
    let path = std::env::temp_dir().join(format!(
        "vietcell-formulas-{}-{}.xlsx",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let p = || ParamValues::new().with("path", ParamValue::Text(path.display().to_string()));
    assert!(s.execute("file.saveAs", p()).outcome.is_complete());
    let bytes = std::fs::read(&path).unwrap();
    let read = vietcell_io::spreadsheet::read(&bytes).unwrap();
    assert_eq!(
        read.workbook.sheets[0]
            .cells
            .iter()
            .find(|c| c.address == "A1".parse().unwrap())
            .unwrap()
            .array_range
            .unwrap()
            .to_string(),
        "A1:A3"
    );
    let opened = s.execute("file.open", p());
    std::fs::remove_file(path).unwrap();
    assert!(opened.outcome.is_complete(), "{opened:?}");
    assert_eq!(value(&s, "A3"), Value::Number(3.0));
    assert!(matches!(
        book(&s).sheets()[0]
            .cells
            .get("A2".parse().unwrap())
            .content,
        CellContent::Spill { .. }
    ));
    assert!(
        s.execute("formula.recalculate", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s, "B1"), Value::Number(6.0));
    assert_eq!(value(&s, "C1"), Value::Logical(true));
}
#[test]
fn english_and_vietnamese_entry_share_canonical_storage() {
    let mut s = session();
    set(&mut s, "A1", "=SUM(1,5;2,5)");
    assert_eq!(value(&s, "A1"), Value::Number(4.0));
    s.execute(
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text("en-US".into())),
    );
    set(&mut s, "B1", "=SUM(1.5,2.5)");
    assert_eq!(value(&s, "B1"), Value::Number(4.0));
    assert_eq!(source(&s, "A1"), source(&s, "B1"));
}
#[test]
fn manual_mode_marks_stale_results_and_f9_refreshes_without_changing_the_mode() {
    let mut s = session();
    set(&mut s, "A1", "2");
    set(&mut s, "B1", "=A1*2");
    assert!(
        s.execute(
            "formula.calculationMode",
            ParamValues::new().with("mode", ParamValue::Choice("manual".into()))
        )
        .outcome
        .is_complete()
    );
    set(&mut s, "A1", "5");
    assert_eq!(value(&s, "B1"), Value::Number(4.0));
    assert!(matches!(
        book(&s).sheets()[0]
            .cells
            .get("B1".parse().unwrap())
            .content,
        CellContent::Formula { dirty: true, .. }
    ));
    assert!(
        s.execute("formula.recalculate", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s, "B1"), Value::Number(10.0));
    assert!(book(&s).manual_calculation);
    let bytes =
        vietcell_io::spreadsheet::write(&cmd::file::export_book(book(&s), Default::default()))
            .unwrap();
    assert!(
        vietcell_io::spreadsheet::read(&bytes)
            .unwrap()
            .workbook
            .manual_calculation
    );
    assert!(
        s.execute(
            "formula.calculationMode",
            ParamValues::new().with("mode", ParamValue::Choice("automatic".into()))
        )
        .outcome
        .is_complete()
    );
    set(&mut s, "A1", "6");
    assert_eq!(value(&s, "B1"), Value::Number(12.0));
}

fn define(
    s: &mut Session,
    name: &str,
    formula: &str,
    scope: &str,
    replace: bool,
) -> cmd::CommandOutcome {
    s.execute(
        "formula.defineName",
        ParamValues::new()
            .with("name", ParamValue::Text(name.into()))
            .with("definition", ParamValue::Text(formula.into()))
            .with("scope", ParamValue::Text(scope.into()))
            .with("replace", ParamValue::Logical(replace)),
    )
}
#[test]
fn defined_ranges_update_dependents_and_delete_and_undo_restore_them() {
    let mut s = session();
    set(&mut s, "A1", "2");
    set(&mut s, "A2", "3");
    select(&mut s, "A1:A2");
    assert!(
        define(&mut s, "DiemToan", "", "", false)
            .outcome
            .is_complete()
    );
    set(&mut s, "B1", "=SUM(DiemToan)");
    assert_eq!(value(&s, "B1"), Value::Number(5.0));
    assert!(
        !define(&mut s, "diemtoan", "10", "", false)
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s, "B1"), Value::Number(5.0));
    assert!(
        define(&mut s, "DiemToan", "10", "", true)
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s, "B1"), Value::Number(10.0));
    s.execute("history.undo", ParamValues::new());
    assert_eq!(value(&s, "B1"), Value::Number(5.0));
    assert!(
        s.execute(
            "formula.deleteName",
            ParamValues::new().with("name", ParamValue::Text("DiemToan".into()))
        )
        .outcome
        .is_complete()
    );
    assert_eq!(value(&s, "B1"), Value::Error(CellError::UnknownName));
    s.execute("history.undo", ParamValues::new());
    assert_eq!(value(&s, "B1"), Value::Number(5.0));
}
#[test]
fn scoped_names_shadow_global_names_and_follow_sheet_identity_through_copy_and_delete() {
    let mut s = session();
    assert!(define(&mut s, "Rate", "2", "", false).outcome.is_complete());
    assert!(
        define(&mut s, "Rate", "9", "Trang 1", false)
            .outcome
            .is_complete()
    );
    set(&mut s, "A1", "=Rate");
    assert_eq!(value(&s, "A1"), Value::Number(9.0));
    s.execute(
        "sheet.copy",
        ParamValues::new()
            .with("sheet", ParamValue::Text("Trang 1".into()))
            .with("name", ParamValue::Text("Copy".into())),
    );
    assert_eq!(book(&s).names.len(), 3);
    set(&mut s, "A1", "=Rate");
    assert_eq!(
        book(&s)
            .sheet_named("Copy")
            .unwrap()
            .cells
            .get("A1".parse().unwrap())
            .cached_value(),
        &Value::Number(9.0)
    );
    s.execute(
        "sheet.delete",
        ParamValues::new().with("sheet", ParamValue::Text("Copy".into())),
    );
    assert_eq!(book(&s).names.len(), 2);
    s.execute(
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text("Other".into())),
    );
    set(&mut s, "A1", "=Rate");
    assert_eq!(
        book(&s)
            .sheet_named("Other")
            .unwrap()
            .cells
            .get("A1".parse().unwrap())
            .cached_value(),
        &Value::Number(2.0)
    );
}
#[test]
fn defined_name_validation_and_named_lambdas_use_the_pinned_parser() {
    let mut s = session();
    let before = book(&s).clone();
    for name in [
        "A1",
        "R",
        "C",
        "RC",
        "R1C1",
        "1bad",
        "Bad name",
        "_xlnm.Test",
    ] {
        assert!(
            !define(&mut s, name, "2", "", false).outcome.is_complete(),
            "{name}"
        );
        assert_eq!(book(&s), &before);
    }
    assert!(
        !define(&mut s, "Relative", "A1", "", false)
            .outcome
            .is_complete()
    );
    assert!(
        define(&mut s, "Double", "LAMBDA(x;x*2)", "", false)
            .outcome
            .is_complete()
    );
    set(&mut s, "A1", "=Double(5)");
    assert_eq!(value(&s, "A1"), Value::Number(10.0));
}
#[test]
fn calling_a_named_lambda_with_the_wrong_argument_count_errors_without_panicking() {
    let mut s = session();
    assert!(
        define(&mut s, "Add", "LAMBDA(x;y;x+y)", "", false)
            .outcome
            .is_complete()
    );
    set(&mut s, "A1", "=Add(5)");
    assert!(matches!(value(&s, "A1"), Value::Error(_)));
}
#[test]
fn calling_a_name_that_is_not_a_lambda_reports_unknown_name() {
    let mut s = session();
    set(&mut s, "B1", "5");
    select(&mut s, "B1");
    assert!(define(&mut s, "Foo", "", "", false).outcome.is_complete());
    set(&mut s, "A1", "=Foo(1)");
    assert_eq!(value(&s, "A1"), Value::Error(CellError::UnknownName));
}
#[test]
fn xlsx_defined_names_keep_scopes_and_renamed_references() {
    let mut s = session();
    set(&mut s, "A1", "5");
    select(&mut s, "A1");
    assert!(
        define(&mut s, "Scores", "", "Trang 1", false)
            .outcome
            .is_complete()
    );
    set(&mut s, "B1", "=SUM(Scores)");
    s.execute(
        "sheet.rename",
        ParamValues::new()
            .with("sheet", ParamValue::Text("Trang 1".into()))
            .with("name", ParamValue::Text("Lớp 12".into())),
    );
    assert!(book(&s).names[0].formula.contains("Lớp 12"));
    s.execute(
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text("Other".into())),
    );
    assert!(
        s.execute(
            "sheet.move",
            ParamValues::new()
                .with("sheet", ParamValue::Text("Other".into()))
                .with("position", ParamValue::Number(1.0))
        )
        .outcome
        .is_complete()
    );
    let file = cmd::file::export_book(book(&s), Default::default());
    assert_eq!(file.names[0].scope, Some(1));
    let bytes = vietcell_io::spreadsheet::write(&file).unwrap();
    let read = vietcell_io::spreadsheet::read(&bytes).unwrap();
    assert_eq!(read.workbook.names, file.names);
    assert_eq!(
        read.workbook.sheets[1]
            .cells
            .iter()
            .find(|c| c.address == "B1".parse().unwrap())
            .unwrap()
            .value,
        Value::Number(5.0)
    );
    let path = std::env::temp_dir().join(format!(
        "vietcell-names-{}-{}.xlsx",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::write(&path, bytes).unwrap();
    assert!(
        s.execute(
            "file.open",
            ParamValues::new().with("path", ParamValue::Text(path.display().to_string()))
        )
        .outcome
        .is_complete()
    );
    std::fs::remove_file(path).unwrap();
    assert!(
        s.execute("formula.recalculate", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(
        book(&s)
            .sheet_named("Lớp 12")
            .unwrap()
            .cells
            .get("B1".parse().unwrap())
            .cached_value(),
        &Value::Number(5.0)
    );
    s.execute(
        "sheet.delete",
        ParamValues::new().with("sheet", ParamValue::Text("Lớp 12".into())),
    );
    assert!(book(&s).names.is_empty());
}

#[test]
fn xlsx_let_lambda_and_spill_operators_use_excel_file_spellings_and_reopen() {
    let mut s = session();
    assert!(
        define(&mut s, "Double", "LAMBDA(x;x*2)", "", false)
            .outcome
            .is_complete()
    );
    set(&mut s, "A1", "=LET(x;2;Double(x))");
    set(&mut s, "B1", "=SEQUENCE(3)");
    set(&mut s, "C1", "=SUM(B1#)");
    let file = cmd::file::export_book(book(&s), Default::default());
    assert_eq!(file.names[0].formula, "_xlfn.LAMBDA(_xlpm.x,_xlpm.x*2)");
    assert!(
        file.sheets[0]
            .cells
            .iter()
            .find(|c| c.address == "A1".parse().unwrap())
            .unwrap()
            .formula
            .as_deref()
            .unwrap()
            .contains("_xlpm.x")
    );
    assert!(
        file.sheets[0]
            .cells
            .iter()
            .find(|c| c.address == "C1".parse().unwrap())
            .unwrap()
            .formula
            .as_deref()
            .unwrap()
            .contains("_xlfn.ANCHORARRAY")
    );
    let path = std::env::temp_dir().join(format!(
        "vietcell-xlsx-lambda-{}-{}.xlsx",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let p = || ParamValues::new().with("path", ParamValue::Text(path.display().to_string()));
    assert!(s.execute("file.saveAs", p()).outcome.is_complete());
    assert!(s.execute("file.open", p()).outcome.is_complete());
    std::fs::remove_file(path).unwrap();
    assert_eq!(book(&s).names[0].formula, "LAMBDA(x,x*2)");
    assert_eq!(source(&s, "A1"), "LET(x,2,DOUBLE(x))");
    assert!(
        s.execute("formula.recalculate", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s, "A1"), Value::Number(4.0));
    assert_eq!(value(&s, "C1"), Value::Number(6.0));
}
