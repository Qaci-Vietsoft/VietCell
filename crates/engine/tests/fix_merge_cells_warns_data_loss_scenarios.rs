#![cfg(test)]
//! Scenario tests for `engine/command-registry`, requirement "Results report warnings and
//! unsupported outcomes", written by the independent testing agent from the delta of
//! `fix-merge-cells-warns-data-loss` (RT-EDIT-17) before the fix exists.
//!
//! - "Gộp ô có dữ liệu báo các ô bị xoá giá trị"
//! - "Gộp theo hàng và gộp căn giữa cũng báo ô bị xoá giá trị"
//! - "Gộp ô không mất dữ liệu thì không cảnh báo mất dữ liệu"
//!
//! The interface, the command line and the agent interface all run a command through
//! `Session::execute` and present `CommandOutcome::format`; the status checked here
//! (`done-with-warnings`) is the one the command line and the agent interface report.
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    value::Value,
};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValues, outcome::FormattedOutcome},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, sheet::Sheet};

fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    assert!(
        s.execute("file.new", ParamValues::new())
            .outcome
            .is_complete()
    );
    s
}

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

fn put(s: &mut Session, at: &str, text: &str) {
    run_ok(s, "cell.set", &[("cell", at), ("text", text)]);
}

fn select(s: &mut Session, range: &str) {
    let first = range.split(':').next().unwrap();
    run_ok(s, "selection.set", &[("cell", first), ("range", range)]);
}

fn first_sheet(s: &Session) -> &Sheet {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
        .sheets()
        .first()
        .unwrap()
}

fn addr(text: &str) -> CellAddr {
    text.parse().unwrap()
}

fn range(text: &str) -> RangeAddr {
    text.parse().unwrap()
}

fn value(s: &Session, at: &str) -> Value {
    first_sheet(s).cells.get(addr(at)).cached_value().clone()
}

fn text(t: &str) -> Value {
    Value::Text(t.into())
}

fn vietnamese() -> Catalogue {
    Catalogue::vietnamese().unwrap()
}

/// All warning text of a formatted result, Vietnamese interface.
fn warning_text(formatted: &FormattedOutcome) -> String {
    formatted.warnings.join("\n")
}

/// The words of `text`, split on anything that cannot be part of a cell reference, so that
/// `A12` does not count as `A1` while `A1:B2` counts as both `A1` and `B2`.
fn tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '$')
        .map(|t| t.replace('$', "").to_ascii_uppercase())
        .filter(|t| !t.is_empty())
        .collect()
}

fn names(text: &str, cell: &str) -> bool {
    tokens(text).iter().any(|t| t == cell)
}

/// Asserts the result is success with warnings whose text names every cell in `lost`.
fn assert_warns_lost(outcome: &CommandOutcome, lost: &[&str]) -> String {
    let formatted = outcome.format(&vietnamese());
    assert!(
        outcome.outcome.is_complete(),
        "the merge must still succeed: {outcome:?}"
    );
    assert_eq!(
        formatted.status, "done-with-warnings",
        "merging over data must be success with warnings, not plain success: {formatted:?}"
    );
    let warnings = warning_text(&formatted);
    for cell in lost {
        assert!(
            names(&warnings, cell),
            "the warning must name {cell}, whose value was removed: {warnings:?}"
        );
    }
    warnings
}

/// Scenario: Gộp ô có dữ liệu báo các ô bị xoá giá trị
#[test]
fn scenario_gop_o_co_du_lieu_bao_cac_o_bi_xoa_gia_tri() {
    let mut s = session();
    put(&mut s, "A1", "a");
    put(&mut s, "B1", "b");
    put(&mut s, "A2", "c");
    select(&mut s, "A1:B2");

    let outcome = run(&mut s, "home.mergeCells", &[]);

    assert_eq!(
        first_sheet(&s).merges.containing(addr("B2")),
        Some(range("A1:B2"))
    );
    assert_eq!(value(&s, "A1"), text("a"));
    let warnings = assert_warns_lost(&outcome, &["B1", "A2"]);
    for kept in ["A1", "B2"] {
        assert!(
            !names(&warnings, kept),
            "the warning must not name {kept}, which lost nothing: {warnings:?}"
        );
    }

    run_ok(&mut s, "history.undo", &[]);
    assert_eq!(value(&s, "B1"), text("b"));
    assert_eq!(value(&s, "A2"), text("c"));
    assert_eq!(value(&s, "A1"), text("a"));
    assert!(first_sheet(&s).merges.is_empty(), "undo removes the merge");
}

/// Scenario: Gộp theo hàng và gộp căn giữa cũng báo ô bị xoá giá trị
#[test]
fn scenario_gop_theo_hang_va_gop_can_giua_cung_bao_o_bi_xoa_gia_tri() {
    for command in ["home.mergeAcross", "home.mergeCenter"] {
        let mut s = session();
        put(&mut s, "A1", "x");
        put(&mut s, "B1", "y");
        select(&mut s, "A1:B1");

        let outcome = run(&mut s, command, &[]);
        assert_eq!(
            first_sheet(&s).merges.containing(addr("B1")),
            Some(range("A1:B1")),
            "{command} must merge A1:B1"
        );
        let _ = assert_warns_lost(&outcome, &["B1"]);
    }
}

/// Scenario: Gộp ô không mất dữ liệu thì không cảnh báo mất dữ liệu
///
/// Expected to pass before the fix as well: it guards that the new warning is not raised when
/// nothing is lost.
#[test]
fn scenario_gop_o_khong_mat_du_lieu_thi_khong_canh_bao_mat_du_lieu() {
    let mut s = session();
    put(&mut s, "A1", "Tiêu đề");
    select(&mut s, "B1");
    run_ok(&mut s, "home.fillColor", &[("colour", "FFFF00")]);
    select(&mut s, "A1:B1");

    let outcome = run_ok(&mut s, "home.mergeCells", &[]);
    assert_eq!(
        first_sheet(&s).merges.containing(addr("B1")),
        Some(range("A1:B1"))
    );
    let formatted = outcome.format(&vietnamese());
    assert_eq!(
        formatted.status, "done",
        "nothing was lost, so no warning about removed values: {formatted:?}"
    );
    assert!(!names(&warning_text(&formatted), "B1"), "{formatted:?}");
}
