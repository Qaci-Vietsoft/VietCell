#![cfg(test)]
//! Independent QA scenario tests for `add-formula-auditing-tools`.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamKind, ParamSpec, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, sheet::Sheet};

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

fn formatted_text(outcome: &CommandOutcome) -> String {
    let vi = vi_catalogue();
    outcome.format(&vi).text
}

/// Scenario: Precedents of a formula
#[test]
fn scenario_precedents_of_a_formula() {
    let mut s = session();
    put(&mut s, "A1", "2");
    put(&mut s, "B1", "3");
    put(&mut s, "C1", "=A1+B1");
    let before = book(&s).clone();
    let undo_before = undo_len(&s);

    select_cell(&mut s, "C1");
    let res = exec_with_candidates(
        &mut s,
        "formulas.tracePrecedents",
        &[(&["cell", "at"], "C1")],
    );
    assert!(
        res.outcome.is_complete(),
        "tracePrecedents must succeed: {res:?}"
    );
    assert_eq!(
        book(&s),
        &before,
        "tracePrecedents must not alter workbook data"
    );
    assert_eq!(
        undo_len(&s),
        undo_before,
        "tracePrecedents must not add an undo step"
    );

    let text = formatted_text(&res);
    assert!(
        text.contains("A1"),
        "precedents must include A1, got `{text}`"
    );
    assert!(
        text.contains("B1"),
        "precedents must include B1, got `{text}`"
    );
}

/// Scenario: Dependents of a value
#[test]
fn scenario_dependents_of_a_value() {
    let mut s = session();
    put(&mut s, "A1", "5");
    put(&mut s, "B1", "1");
    put(&mut s, "C1", "=A1+B1");
    put(&mut s, "D1", "=A1*2");

    select_cell(&mut s, "A1");
    let res = exec_with_candidates(
        &mut s,
        "formulas.traceDependents",
        &[(&["cell", "at"], "A1")],
    );
    assert!(
        res.outcome.is_complete(),
        "traceDependents must succeed: {res:?}"
    );

    let text = formatted_text(&res);
    assert!(
        text.contains("C1"),
        "dependents must include C1, got `{text}`"
    );
    assert!(
        text.contains("D1"),
        "dependents must include D1, got `{text}`"
    );
}

/// Scenario: Cell without links
#[test]
fn scenario_cell_without_links() {
    let mut s = session();
    put(&mut s, "F9", "42");
    select_cell(&mut s, "F9");

    let res = exec_with_candidates(
        &mut s,
        "formulas.traceDependents",
        &[(&["cell", "at"], "F9")],
    );
    let text = formatted_text(&res);
    assert!(
        text.contains("Ô không có ô phụ thuộc."),
        "expected no-dependents Vietnamese message, got `{text}`"
    );
}

/// Scenario: Cross-sheet precedents
#[test]
fn scenario_cross_sheet_precedents() {
    let mut s = session();
    run_ok(
        &mut s,
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text("Số liệu".into())),
    );
    put(&mut s, "A1", "10");
    run_ok(
        &mut s,
        "sheet.activate",
        ParamValues::new().with("sheet", ParamValue::Text("Trang 1".into())),
    );
    put(&mut s, "C1", "='Số liệu'!A1+1");
    assert_eq!(value_at(&s, "C1"), Value::Number(11.0));

    select_cell(&mut s, "C1");
    let res = exec_with_candidates(
        &mut s,
        "formulas.tracePrecedents",
        &[(&["cell", "at"], "C1")],
    );
    assert!(
        res.outcome.is_complete(),
        "cross-sheet tracePrecedents must succeed: {res:?}"
    );

    let text = formatted_text(&res);
    assert!(
        text.contains("'Số liệu'!A1") || (text.contains("Số liệu") && text.contains("A1")),
        "expected cross-sheet `'Số liệu'!A1` precedent, got `{text}`"
    );
}

/// Scenario: Toggle on under vi-VN & Toggle off restores values (Show Formulas)
#[test]
fn scenario_show_formulas_toggle_under_vi_vn() {
    let mut s = session();
    run_ok(
        &mut s,
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text("vi-VN".into())),
    );
    put(&mut s, "A1", "1");
    put(&mut s, "B1", "2");
    put(&mut s, "C1", "=SUM(A1;B1)");
    assert_eq!(value_at(&s, "C1"), Value::Number(3.0));
    let undo_before = undo_len(&s);

    let on = exec_with_candidates(
        &mut s,
        "formulas.showFormulas",
        &[(&["enabled", "show"], "true")],
    );
    assert!(
        on.outcome.is_complete(),
        "showFormulas ON must succeed: {on:?}"
    );
    assert_eq!(
        value_at(&s, "C1"),
        Value::Number(3.0),
        "calculated value must remain 3"
    );
    assert_eq!(
        undo_len(&s),
        undo_before,
        "showFormulas must not add undo step"
    );

    let off = exec_with_candidates(
        &mut s,
        "formulas.showFormulas",
        &[(&["enabled", "show"], "false")],
    );
    assert!(
        off.outcome.is_complete(),
        "showFormulas OFF must succeed: {off:?}"
    );
    assert_eq!(value_at(&s, "C1"), Value::Number(3.0));
}

/// Scenario: Divide by zero explanation (Error checking)
#[test]
fn scenario_error_checking_divide_by_zero_explanation() {
    let mut s = session();
    put(&mut s, "A1", "=1/0");

    let res = exec_with_candidates(&mut s, "formulas.errorChecking", &[]);
    assert!(
        res.outcome.is_complete(),
        "errorChecking must succeed: {res:?}"
    );

    let text = formatted_text(&res);
    assert!(
        text.contains("A1"),
        "error checking must report A1, got `{text}`"
    );
    assert!(
        text.contains("#DIV/0!"),
        "error checking must report `#DIV/0!`, got `{text}`"
    );
    assert!(
        text.contains("Công thức chia cho 0 hoặc ô trống."),
        "expected Vietnamese `#DIV/0!` explanation, got `{text}`"
    );
}

/// Scenario: Sheet without errors
#[test]
fn scenario_error_checking_sheet_without_errors() {
    let mut s = session();
    put(&mut s, "A1", "10");
    put(&mut s, "B1", "=A1*2");

    let res = exec_with_candidates(&mut s, "formulas.errorChecking", &[]);
    assert!(
        res.outcome.is_complete(),
        "errorChecking must succeed: {res:?}"
    );

    let text = formatted_text(&res);
    assert!(
        text.contains("Không tìm thấy lỗi."),
        "expected no-errors Vietnamese message, got `{text}`"
    );
}

/// Scenario: Two-step evaluation
#[test]
fn scenario_evaluate_formula_two_step_evaluation() {
    let mut s = session();
    put(&mut s, "A1", "1");
    put(&mut s, "B1", "2");
    put(&mut s, "C1", "=(A1+B1)*2");
    let before = book(&s).clone();

    select_cell(&mut s, "C1");
    let res = exec_with_candidates(
        &mut s,
        "formulas.evaluateFormula",
        &[(&["cell", "at"], "C1")],
    );
    assert!(
        res.outcome.is_complete(),
        "evaluateFormula must succeed: {res:?}"
    );
    assert_eq!(
        book(&s),
        &before,
        "evaluateFormula must have no side effects"
    );

    let text = formatted_text(&res);
    assert!(
        text.contains("=(1+2)*2") && text.contains("=3*2") && text.contains('6'),
        "expected step-by-step evaluation `=(1+2)*2`, `=3*2`, `6`, got `{text}`"
    );
}

/// Scenario: Cell without formula
#[test]
fn scenario_evaluate_formula_cell_without_formula() {
    let mut s = session();
    put(&mut s, "A1", "5");

    select_cell(&mut s, "A1");
    let res = exec_with_candidates(
        &mut s,
        "formulas.evaluateFormula",
        &[(&["cell", "at"], "A1")],
    );
    assert!(
        !res.outcome.is_complete(),
        "evaluateFormula on value cell must fail"
    );

    let text = formatted_text(&res);
    assert!(
        text.contains("Ô không chứa công thức."),
        "expected non-formula Vietnamese error, got `{text}`"
    );
}

/// Scenario: Watched value updates
#[test]
fn scenario_watch_window_watched_value_updates() {
    let mut s = session();
    run_ok(
        &mut s,
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text("Số liệu".into())),
    );
    put(&mut s, "B2", "5");
    let undo_before = undo_len(&s);

    select_cell(&mut s, "B2");
    let add = exec_with_candidates(
        &mut s,
        "formulas.watchWindow",
        &[
            (&["action", "op", "mode"], "add"),
            (&["sheet"], "Số liệu"),
            (&["cell", "at"], "B2"),
        ],
    );
    assert!(
        add.outcome.is_complete(),
        "watchWindow add must succeed: {add:?}"
    );
    assert_eq!(
        undo_len(&s),
        undo_before,
        "watchWindow must not create an undo step"
    );

    put(&mut s, "B2", "8");
    let list = exec_with_candidates(
        &mut s,
        "formulas.watchWindow",
        &[(&["action", "op", "mode"], "list")],
    );
    assert!(
        list.outcome.is_complete(),
        "watchWindow list must succeed: {list:?}"
    );
    let text = formatted_text(&list);
    assert!(
        text.contains("B2") && text.contains('8'),
        "watch window must report B2 updated to 8, got `{text}`"
    );
}

/// Scenario: Remove watch
#[test]
fn scenario_watch_window_remove_watch() {
    let mut s = session();
    put(&mut s, "B2", "5");
    select_cell(&mut s, "B2");
    assert!(
        exec_with_candidates(
            &mut s,
            "formulas.watchWindow",
            &[(&["action", "op", "mode"], "add"), (&["cell", "at"], "B2")],
        )
        .outcome
        .is_complete()
    );

    let rem = exec_with_candidates(
        &mut s,
        "formulas.watchWindow",
        &[
            (&["action", "op", "mode"], "remove"),
            (&["cell", "at"], "B2"),
        ],
    );
    assert!(
        rem.outcome.is_complete(),
        "watchWindow remove must succeed: {rem:?}"
    );

    let list = exec_with_candidates(
        &mut s,
        "formulas.watchWindow",
        &[(&["action", "op", "mode"], "list")],
    );
    let text = formatted_text(&list);
    assert!(
        !text.contains("B2"),
        "B2 must be gone after remove, got `{text}`"
    );
}

/// Scenario: Duplicate watch
#[test]
fn scenario_watch_window_duplicate_watch() {
    let mut s = session();
    put(&mut s, "B2", "5");
    select_cell(&mut s, "B2");

    for _ in 0..2 {
        let res = exec_with_candidates(
            &mut s,
            "formulas.watchWindow",
            &[(&["action", "op", "mode"], "add"), (&["cell", "at"], "B2")],
        );
        assert!(res.outcome.is_complete(), "{res:?}");
    }

    let list = exec_with_candidates(
        &mut s,
        "formulas.watchWindow",
        &[(&["action", "op", "mode"], "list")],
    );
    let text = formatted_text(&list);
    let occurrences = text.matches("B2").count();
    assert_eq!(
        occurrences, 1,
        "duplicate watch must not add a second entry for B2, got `{text}`"
    );
}

/// Scenario: Arrows not persisted through XLSX save/reopen
#[test]
fn scenario_arrows_not_persisted() {
    let mut s = session();
    put(&mut s, "A1", "2");
    put(&mut s, "B1", "3");
    put(&mut s, "C1", "=A1+B1");
    select_cell(&mut s, "C1");
    let traced = exec_with_candidates(
        &mut s,
        "formulas.tracePrecedents",
        &[(&["cell", "at"], "C1")],
    );
    assert!(traced.outcome.is_complete(), "{traced:?}");

    let bytes = match vietcell_io::spreadsheet::write(&cmd::file::export_book(
        book(&s),
        Default::default(),
    )) {
        Ok(b) => b,
        Err(e) => unreachable!("xlsx write must succeed: {e}"),
    };
    let path = std::env::temp_dir().join(format!(
        "vietcell-auditing-arrows-{}.xlsx",
        std::process::id()
    ));
    if let Err(e) = std::fs::write(&path, bytes) {
        unreachable!("temp write failed: {e}");
    }
    let mut reopened = session();
    let opened = reopened.execute(
        "file.open",
        ParamValues::new().with("path", ParamValue::Text(path.display().to_string())),
    );
    let _ = std::fs::remove_file(&path);
    assert!(opened.outcome.is_complete(), "{opened:?}");
    assert_eq!(value_at(&reopened, "C1"), Value::Number(5.0));

    let clear = exec_with_candidates(&mut reopened, "formulas.removeArrows", &[]);
    assert!(
        clear.outcome.is_complete(),
        "removeArrows on reopened workbook must succeed: {clear:?}"
    );
}

/// Verify all auditing commands are registered
#[test]
fn scenario_all_auditing_commands_registered() {
    let s = session();
    for cmd_id in [
        "formulas.tracePrecedents",
        "formulas.traceDependents",
        "formulas.traceError",
        "formulas.selectPrecedents",
        "formulas.selectDependents",
        "formulas.removeArrows",
        "formulas.showFormulas",
        "formulas.errorChecking",
        "formulas.evaluateFormula",
        "formulas.watchWindow",
    ] {
        require_command(&s, cmd_id);
    }
}
