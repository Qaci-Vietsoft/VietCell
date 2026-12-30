#![cfg(test)]
//! Scenario tests for `engine/command-registry`, requirement "Results report warnings and
//! unsupported outcomes", written by the independent testing agent from the delta of
//! `fix-translate-reports-untranslated` (RT-EDIT-28) before the fix exists.
//!
//! - "Dịch sang ngôn ngữ chưa hỗ trợ bị từ chối"
//! - "Văn bản không dịch được không được báo là thành công"
//! - "Vùng chỉ dịch được một phần báo phần còn lại"
//! - "Văn bản dịch được vẫn trả bản dịch"
//!
//! Statuses are read from `CommandOutcome::format`, the result the command line and the agent
//! interface report. Parameters are passed as text, as the command line passes them.
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, Outcome, ParamValues},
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

fn value(s: &Session, at: &str) -> Value {
    let cell: CellAddr = at.parse().unwrap();
    first_sheet(s).cells.get(cell).cached_value().clone()
}

fn undo_len(s: &Session) -> usize {
    s.active_document().unwrap().history().undo_len()
}

fn text(t: &str) -> Value {
    Value::Text(t.into())
}

fn vietnamese() -> Catalogue {
    Catalogue::vietnamese().unwrap()
}

/// The words of `text` split on anything that cannot be part of a cell reference.
fn names(text: &str, cell: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '$')
        .any(|t| t.replace('$', "").eq_ignore_ascii_case(cell))
}

/// Scenario: Dịch sang ngôn ngữ chưa hỗ trợ bị từ chối
#[test]
fn scenario_dich_sang_ngon_ngu_chua_ho_tro_bi_tu_choi() {
    let mut s = session();
    put(&mut s, "B1", "cũ");
    let depth = undo_len(&s);

    let outcome = run(
        &mut s,
        "review.translate",
        &[
            ("text", "Doanh thu"),
            ("from", "vi"),
            ("to", "xx"),
            ("destination", "B1"),
        ],
    );
    let formatted = outcome.format(&vietnamese());
    assert_eq!(
        formatted.status, "unsupported",
        "an unsupported target language is a refusal, not done/done-with-text: {formatted:?}"
    );
    assert!(matches!(outcome.outcome, Outcome::Unsupported { .. }));
    assert_eq!(value(&s, "B1"), text("cũ"), "B1 must not change");
    assert_eq!(undo_len(&s), depth, "no undo step is added");
}

/// Scenario: Văn bản không dịch được không được báo là thành công
#[test]
fn scenario_van_ban_khong_dich_duoc_khong_duoc_bao_la_thanh_cong() {
    let mut s = session();
    put(&mut s, "B1", "cũ");
    let depth = undo_len(&s);

    let outcome = run(
        &mut s,
        "review.translate",
        &[
            ("text", "Xin chào"),
            ("from", "vi"),
            ("to", "en"),
            ("destination", "B1"),
        ],
    );
    let formatted = outcome.format(&vietnamese());
    assert_eq!(
        formatted.status, "unsupported",
        "text with no translation must not be reported as success: {formatted:?}"
    );
    assert!(!formatted.is_success, "{formatted:?}");
    assert!(
        !matches!(outcome.outcome, Outcome::DoneWithText { .. }),
        "the source text must not come back as a translation: {outcome:?}"
    );
    assert_ne!(formatted.text.trim(), "Xin chào", "{formatted:?}");
    assert!(
        !formatted.text.trim().is_empty(),
        "the result says the text was not translated: {formatted:?}"
    );
    assert_eq!(value(&s, "B1"), text("cũ"), "B1 must not change");
    assert_eq!(undo_len(&s), depth, "no undo step is added");
}

/// Scenario: Vùng chỉ dịch được một phần báo phần còn lại
#[test]
fn scenario_vung_chi_dich_duoc_mot_phan_bao_phan_con_lai() {
    let mut s = session();
    put(&mut s, "A1", "Doanh thu");
    put(&mut s, "A2", "Xin chào");

    let outcome = run(
        &mut s,
        "review.translate",
        &[
            ("range", "A1:A2"),
            ("from", "vi"),
            ("to", "en"),
            ("destination", "C1"),
        ],
    );
    let formatted = outcome.format(&vietnamese());
    assert_eq!(formatted.status, "partial", "{formatted:?}");
    let reported = format!("{}\n{}", formatted.text, formatted.warnings.join("\n"));
    assert!(
        names(&reported, "A2"),
        "the result must name A2 as not translated: {reported:?}"
    );
    assert_eq!(value(&s, "C1"), text("Revenue"));
    assert_eq!(
        value(&s, "C2"),
        Value::Blank,
        "C2 stays empty, the source text is not copied"
    );

    run_ok(&mut s, "history.undo", &[]);
    assert_eq!(value(&s, "C1"), Value::Blank, "one undo empties C1");
}

/// Scenario: Văn bản dịch được vẫn trả bản dịch
///
/// Expected to pass before the fix as well: it guards that a full translation stays a success.
#[test]
fn scenario_van_ban_dich_duoc_van_tra_ban_dich() {
    let mut s = session();
    let outcome = run(
        &mut s,
        "review.translate",
        &[("text", "Doanh thu"), ("from", "vi"), ("to", "en")],
    );
    let formatted = outcome.format(&vietnamese());
    assert_eq!(formatted.status, "done-with-text", "{formatted:?}");
    assert_eq!(formatted.text, "Revenue");
}
