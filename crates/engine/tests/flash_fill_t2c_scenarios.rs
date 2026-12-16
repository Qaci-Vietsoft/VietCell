#![cfg(test)]
//! Independent QA scenario tests for `add-flash-fill-and-text-to-columns`.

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

/// Scenario: Split full name by comma
#[test]
fn scenario_split_full_name_by_comma() {
    let mut s = session();
    put(&mut s, "A1", "Nguyễn, Văn An");
    put(&mut s, "A2", "Trần, Thị Bình");
    select_range(&mut s, "A1:A2");
    let undo_before = undo_len(&s);

    let res = exec_with_candidates(
        &mut s,
        "data.textToColumns",
        &[
            (&["range", "source"], "A1:A2"),
            (&["mode", "kind"], "delimited"),
            (&["delimiter", "delim"], ","),
            (&["destination", "dest", "target"], "B1"),
            (&["overwrite"], "true"),
        ],
    );
    assert!(
        res.outcome.is_complete(),
        "textToColumns must succeed: {res:?}"
    );
    assert_eq!(
        undo_len(&s),
        undo_before + 1,
        "undo must increase by 1 step"
    );

    assert_eq!(value_at(&s, "B1"), Value::text("Nguyễn"));
    assert_eq!(value_at(&s, "C1"), Value::text(" Văn An"));
    assert_eq!(value_at(&s, "B2"), Value::text("Trần"));
    assert_eq!(value_at(&s, "C2"), Value::text(" Thị Bình"));

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(value_at(&s, "B1"), Value::Blank);
    assert_eq!(value_at(&s, "C2"), Value::Blank);
    assert_eq!(value_at(&s, "A1"), Value::text("Nguyễn, Văn An"));
}

/// Scenario: Quoted delimiter is kept
#[test]
fn scenario_quoted_delimiter_is_kept() {
    let mut s = session();
    put(&mut s, "A1", "\"Hà Nội\",\"Việt Nam, VN\"");
    select_range(&mut s, "A1:A1");

    let res = exec_with_candidates(
        &mut s,
        "data.textToColumns",
        &[
            (&["range", "source"], "A1"),
            (&["mode", "kind"], "delimited"),
            (&["delimiter", "delim"], ","),
            (&["qualifier", "textQualifier", "quote"], "\""),
            (&["destination", "dest", "target"], "B1"),
            (&["overwrite"], "true"),
        ],
    );
    assert!(
        res.outcome.is_complete(),
        "textToColumns must succeed: {res:?}"
    );
    assert_eq!(value_at(&s, "B1"), Value::text("Hà Nội"));
    assert_eq!(value_at(&s, "C1"), Value::text("Việt Nam, VN"));
}

/// Scenario: Destination overwrite is rejected
#[test]
fn scenario_destination_overwrite_is_rejected() {
    let mut s = session();
    put(&mut s, "A1", "Nguyễn, Văn An");
    put(&mut s, "B1", "Dữ liệu sẵn");
    let before = book(&s).clone();
    select_range(&mut s, "A1:A1");

    let res = exec_with_candidates(
        &mut s,
        "data.textToColumns",
        &[
            (&["range", "source"], "A1"),
            (&["mode", "kind"], "delimited"),
            (&["delimiter", "delim"], ","),
            (&["destination", "dest", "target"], "B1"),
            (&["overwrite"], "false"),
        ],
    );
    assert!(
        !res.outcome.is_complete(),
        "destination overwrite without flag must fail"
    );
    assert_eq!(book(&s), &before, "data must stay unchanged");

    let vi = vi_catalogue();
    let msg = res.format(&vi).text;
    assert!(
        msg.contains("Vùng đích đã có dữ liệu."),
        "expected overwrite rejection Vietnamese message, got `{msg}`"
    );
}

/// Scenario: Fixed width split on Vietnamese text
#[test]
fn scenario_fixed_width_split_on_vietnamese_text() {
    let mut s = session();
    put(&mut s, "A1", "HN2024Hà Nội");
    select_range(&mut s, "A1:A1");

    let res = exec_with_candidates(
        &mut s,
        "data.textToColumns",
        &[
            (&["range", "source"], "A1"),
            (&["mode", "kind"], "fixedWidth"),
            (
                &["breaks", "positions", "fixedWidths", "cutPositions"],
                "2,6",
            ),
            (&["destination", "dest", "target"], "B1"),
            (&["overwrite"], "true"),
        ],
    );
    assert!(
        res.outcome.is_complete(),
        "fixed-width textToColumns must succeed: {res:?}"
    );
    assert_eq!(value_at(&s, "B1"), Value::text("HN"));
    assert!(
        value_at(&s, "C1") == Value::text("2024") || value_at(&s, "C1") == Value::Number(2024.0),
        "expected `2024` in C1, got {:?}",
        value_at(&s, "C1")
    );
    assert_eq!(value_at(&s, "D1"), Value::text("Hà Nội"));
}

/// Scenario: Invalid break positions
#[test]
fn scenario_invalid_break_positions() {
    let mut s = session();
    put(&mut s, "A1", "HN2024Hà Nội");
    select_range(&mut s, "A1:A1");

    let res = exec_with_candidates(
        &mut s,
        "data.textToColumns",
        &[
            (&["range", "source"], "A1"),
            (&["mode", "kind"], "fixedWidth"),
            (
                &["breaks", "positions", "fixedWidths", "cutPositions"],
                "6,2",
            ),
            (&["destination", "dest", "target"], "B1"),
            (&["overwrite"], "true"),
        ],
    );
    assert!(
        !res.outcome.is_complete(),
        "non-increasing break positions must be rejected"
    );
    let vi = vi_catalogue();
    let msg = res.format(&vi).text;
    assert!(
        msg.contains("Vị trí cắt phải tăng dần."),
        "expected invalid break positions Vietnamese message, got `{msg}`"
    );
}

/// Scenario: Numbers detected under vi-VN
#[test]
fn scenario_numbers_detected_under_vi_vn() {
    let mut s = session();
    run_ok(
        &mut s,
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text("vi-VN".into())),
    );
    put(&mut s, "A1", "10;2,5");
    select_range(&mut s, "A1:A1");

    let res = exec_with_candidates(
        &mut s,
        "data.textToColumns",
        &[
            (&["range", "source"], "A1"),
            (&["mode", "kind"], "delimited"),
            (&["delimiter", "delim"], ";"),
            (&["destination", "dest", "target"], "B1"),
            (&["overwrite"], "true"),
        ],
    );
    assert!(
        res.outcome.is_complete(),
        "textToColumns must succeed: {res:?}"
    );
    assert_eq!(value_at(&s, "B1"), Value::Number(10.0));
    assert_eq!(value_at(&s, "C1"), Value::Number(2.5));
}

/// Scenario: Keep as text
#[test]
fn scenario_keep_as_text() {
    let mut s = session();
    put(&mut s, "A1", "007;2");
    select_range(&mut s, "A1:A1");

    let res = exec_with_candidates(
        &mut s,
        "data.textToColumns",
        &[
            (&["range", "source"], "A1"),
            (&["mode", "kind"], "delimited"),
            (&["delimiter", "delim"], ";"),
            (&["keepText", "allText", "asText"], "true"),
            (&["columnTypes"], "1:text"),
            (&["destination", "dest", "target"], "B1"),
            (&["overwrite"], "true"),
        ],
    );
    assert!(
        res.outcome.is_complete(),
        "textToColumns keep-as-text must succeed: {res:?}"
    );
    assert_eq!(value_at(&s, "B1"), Value::text("007"));
}

/// Scenario: Extract given name (Flash Fill)
#[test]
fn scenario_flash_fill_extract_given_name() {
    let mut s = session();
    put(&mut s, "A2", "Nguyễn Văn An");
    put(&mut s, "A3", "Trần Thị Bình");
    put(&mut s, "A4", "Lê Hoàng Cường");
    put(&mut s, "B2", "An");
    select_range(&mut s, "B2:B4");
    let undo_before = undo_len(&s);

    let res = exec_with_candidates(&mut s, "data.flashFill", &[(&["range", "target"], "B2:B4")]);
    assert!(
        res.outcome.is_complete(),
        "data.flashFill must succeed: {res:?}"
    );
    assert_eq!(
        undo_len(&s),
        undo_before + 1,
        "undo must increase by 1 step"
    );
    assert_eq!(value_at(&s, "B3"), Value::text("Bình"));
    assert_eq!(value_at(&s, "B4"), Value::text("Cường"));

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(value_at(&s, "B3"), Value::Blank);
    assert_eq!(value_at(&s, "B4"), Value::Blank);
    assert_eq!(value_at(&s, "B2"), Value::text("An"));
}

/// Scenario: Inconsistent examples refuse to fill
#[test]
fn scenario_flash_fill_inconsistent_examples_refuse_to_fill() {
    let mut s = session();
    put(&mut s, "A2", "Nguyễn Văn An");
    put(&mut s, "B2", "An");
    put(&mut s, "A3", "Trần Thị Bình");
    put(&mut s, "B3", "Trần");
    put(&mut s, "A4", "Lê Hoàng Cường");
    select_range(&mut s, "B2:B4");
    let before = book(&s).clone();

    let res = exec_with_candidates(&mut s, "data.flashFill", &[(&["range", "target"], "B2:B4")]);
    assert!(
        !res.outcome.is_complete(),
        "inconsistent examples must fail"
    );
    assert_eq!(book(&s), &before, "no cell may be written on refusal");

    let vi = vi_catalogue();
    let msg = res.format(&vi).text;
    assert!(
        msg.contains("Không tìm thấy mẫu nhất quán để điền."),
        "expected inconsistent pattern Vietnamese message, got `{msg}`"
    );
}

/// Scenario: No examples
#[test]
fn scenario_flash_fill_no_examples() {
    let mut s = session();
    put(&mut s, "A2", "Nguyễn Văn An");
    put(&mut s, "A3", "Trần Thị Bình");
    select_range(&mut s, "B2:B3");

    let res = exec_with_candidates(&mut s, "data.flashFill", &[(&["range", "target"], "B2:B3")]);
    assert!(!res.outcome.is_complete(), "no examples must be rejected");
    let vi = vi_catalogue();
    let msg = res.format(&vi).text;
    assert!(
        msg.contains("Cần nhập ít nhất một ví dụ."),
        "expected missing example Vietnamese message, got `{msg}`"
    );
}

/// Scenario: Case transform keeps diacritics
#[test]
fn scenario_flash_fill_case_transform_keeps_diacritics() {
    let mut s = session();
    put(&mut s, "A2", "nguyễn văn an");
    put(&mut s, "B2", "NGUYỄN VĂN AN");
    put(&mut s, "A3", "trần thị bình");
    select_range(&mut s, "B2:B3");

    let res = exec_with_candidates(&mut s, "data.flashFill", &[(&["range", "target"], "B2:B3")]);
    assert!(
        res.outcome.is_complete(),
        "case transform flashFill must succeed: {res:?}"
    );
    assert_eq!(value_at(&s, "B3"), Value::text("TRẦN THỊ BÌNH"));
}

/// Verify `edit.flashFill` alias and `data.textToColumns` / `data.flashFill` registration
#[test]
fn scenario_edit_flash_fill_alias_registered() {
    let s = session();
    require_command(&s, "data.textToColumns");
    require_command(&s, "data.flashFill");
    require_command(&s, "edit.flashFill");
}

/// Scenario: Column stats reports counts and numeric aggregates for a mixed range
#[test]
fn scenario_column_stats_reports_counts_and_numeric_aggregates() {
    let mut s = session();
    put(&mut s, "A1", "10");
    put(&mut s, "A2", "20");
    put(&mut s, "A3", "Ba mươi");
    put(&mut s, "A4", "");
    select_range(&mut s, "A1:A4");

    let out = s.execute(
        "data.columnStats",
        ParamValues::new().with("range", ParamValue::Text("A1:A4".into())),
    );
    assert!(
        out.outcome.is_complete(),
        "data.columnStats must succeed: {out:?}"
    );
    let cmd::Outcome::DoneWithText { text, .. } = out.outcome else {
        unreachable!("data.columnStats must report its summary as text: {out:?}");
    };
    let summary: serde_json::Value = serde_json::from_str(&text).expect("summary must be JSON");
    assert_eq!(summary["total"], 4);
    assert_eq!(summary["nonEmpty"], 3);
    assert_eq!(summary["numeric"], 2);
    assert_eq!(summary["unique"], 3);
    assert_eq!(summary["min"], 10.0);
    assert_eq!(summary["max"], 20.0);
    assert_eq!(summary["mean"], 15.0);
}

/// Scenario: Column stats on an entirely blank range reports zeroed aggregates, not an error
#[test]
fn scenario_column_stats_on_a_blank_range_reports_zero_not_an_error() {
    let mut s = session();
    select_range(&mut s, "C1:C3");

    let out = s.execute(
        "data.columnStats",
        ParamValues::new().with("range", ParamValue::Text("C1:C3".into())),
    );
    assert!(
        out.outcome.is_complete(),
        "data.columnStats must succeed: {out:?}"
    );
    let cmd::Outcome::DoneWithText { text, .. } = out.outcome else {
        unreachable!("data.columnStats must report its summary as text: {out:?}");
    };
    let summary: serde_json::Value = serde_json::from_str(&text).expect("summary must be JSON");
    assert_eq!(summary["total"], 3);
    assert_eq!(summary["nonEmpty"], 0);
    assert_eq!(summary["numeric"], 0);
    assert_eq!(summary["min"], serde_json::Value::Null);
    assert_eq!(summary["max"], serde_json::Value::Null);
}
