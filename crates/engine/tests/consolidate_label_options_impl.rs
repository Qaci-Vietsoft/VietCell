#![cfg(test)]
//! Implementation tests for `data.consolidate` label options and non-numeric reporting
//! (RT-ANA-04, RT-ANA-22), beside the independent scenario tests in
//! `consolidate_label_scenarios.rs`: the dialog path that submits every option, an edge left
//! unstated, COUNTA counting text, text-only cells staying empty, and the report length cap.
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(r) => r,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    assert!(
        s.execute("file.new", ParamValues::new())
            .outcome
            .is_complete()
    );
    s
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse: {e}"),
    }
}

fn fill(s: &mut Session, cells: &[(&str, &str)]) {
    for (address, text) in cells {
        let o = s.execute(
            "cell.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell(cell(address)))
                .with("text", ParamValue::Text((*text).into())),
        );
        assert!(o.outcome.is_complete(), "cell.set {address}");
    }
}

fn value(s: &Session, address: &str) -> Value {
    let Some(doc) = s.active_document() else {
        unreachable!("active document must exist")
    };
    let Some(book) = doc.content().as_any().downcast_ref::<Workbook>() else {
        unreachable!("active document must be a Workbook")
    };
    let Some(sheet) = book.sheets().first() else {
        unreachable!("workbook must have a sheet")
    };
    sheet.cells.get(cell(address)).cached_value().clone()
}

fn number(s: &Session, address: &str) -> f64 {
    match value(s, address) {
        Value::Number(n) => n,
        other => unreachable!("{address} must hold a number, got {other:?}"),
    }
}

fn text(s: &Session, address: &str) -> String {
    match value(s, address) {
        Value::Text(t) => t,
        other => unreachable!("{address} must hold text, got {other:?}"),
    }
}

fn consolidate(s: &mut Session, sources: &str, options: &[(&str, ParamValue)]) -> CommandOutcome {
    let mut p = ParamValues::new()
        .with("sources", ParamValue::Text(sources.into()))
        .with("destination", ParamValue::Cell(cell("G1")));
    for (name, v) in options {
        p = p.with(*name, v.clone());
    }
    let o = s.execute("data.consolidate", p);
    assert!(o.outcome.is_complete(), "data.consolidate must complete");
    o
}

fn report(o: &CommandOutcome) -> String {
    let cat = match Catalogue::vietnamese() {
        Ok(c) => c,
        Err(e) => unreachable!("vietnamese catalogue must load: {e}"),
    };
    let f = o.format(&cat);
    let mut parts = vec![f.text];
    parts.extend(f.warnings);
    parts.join("\n")
}

/// Two 3x3 blocks with a header row and a label column, both in different orders.
fn two_labelled_blocks(s: &mut Session) {
    fill(
        s,
        &[
            ("A1", "Tỉnh"),
            ("B1", "Q1"),
            ("C1", "Q2"),
            ("A2", "Huế"),
            ("B2", "1"),
            ("C2", "2"),
            ("A3", "Hà Nội"),
            ("B3", "3"),
            ("C3", "4"),
            ("D1", "Tỉnh"),
            ("E1", "Q2"),
            ("F1", "Q1"),
            ("D2", "Hà Nội"),
            ("E2", "40"),
            ("F2", "30"),
            ("D3", "Huế"),
            ("E3", "20"),
            ("F3", "10"),
        ],
    );
}

fn find_row(s: &Session, label: &str) -> u32 {
    for row in 1..=6u32 {
        if matches!(value(s, &format!("G{row}")), Value::Text(t) if t == label) {
            return row;
        }
    }
    unreachable!("label {label} must be listed in column G")
}

/// The dialog submits every option, so ticking only "Consolidate by labels" arrives as
/// `topRow=false leftColumn=false`; that must still use both edges as before.
#[test]
fn dialog_by_labels_with_both_edges_false_uses_both() {
    let mut s = session();
    two_labelled_blocks(&mut s);
    consolidate(
        &mut s,
        "A1:C3;D1:F3",
        &[
            ("function", ParamValue::Text("sum".into())),
            ("byLabels", ParamValue::Logical(true)),
            ("topRow", ParamValue::Logical(false)),
            ("leftColumn", ParamValue::Logical(false)),
            ("createLinks", ParamValue::Logical(false)),
        ],
    );
    assert_eq!(text(&s, "H1"), "Q1");
    assert_eq!(text(&s, "I1"), "Q2");
    let hue = find_row(&s, "Huế");
    let hn = find_row(&s, "Hà Nội");
    assert_eq!(number(&s, &format!("H{hue}")), 11.0);
    assert_eq!(number(&s, &format!("I{hue}")), 22.0);
    assert_eq!(number(&s, &format!("H{hn}")), 33.0);
    assert_eq!(number(&s, &format!("I{hn}")), 44.0);
}

/// `byLabels=true topRow=false` with `leftColumn` not given: the unstated edge follows byLabels.
#[test]
fn unstated_edge_follows_by_labels() {
    let mut s = session();
    fill(
        &mut s,
        &[
            ("A1", "Hà Nội"),
            ("B1", "100"),
            ("A2", "Huế"),
            ("B2", "50"),
            ("D1", "Cần Thơ"),
            ("E1", "9"),
            ("D2", "Huế"),
            ("E2", "1"),
        ],
    );
    consolidate(
        &mut s,
        "A1:B2;D1:E2",
        &[
            ("byLabels", ParamValue::Logical(true)),
            ("topRow", ParamValue::Logical(false)),
        ],
    );
    assert_eq!(number(&s, &format!("H{}", find_row(&s, "Hà Nội"))), 100.0);
    assert_eq!(number(&s, &format!("H{}", find_row(&s, "Huế"))), 51.0);
    assert_eq!(number(&s, &format!("H{}", find_row(&s, "Cần Thơ"))), 9.0);
}

/// By position, a column holding only labels is left empty, not summed to 0, and its cells are
/// reported (RT-ANA-22).
#[test]
fn text_only_cells_stay_empty_by_position() {
    let mut s = session();
    fill(
        &mut s,
        &[
            ("A1", "Hà Nội"),
            ("B1", "1"),
            ("A2", "Huế"),
            ("B2", "2"),
            ("D1", "Cần Thơ"),
            ("E1", "10"),
            ("D2", "Huế"),
            ("E2", "20"),
        ],
    );
    let o = consolidate(&mut s, "A1:B2;D1:E2", &[]);
    assert_eq!(value(&s, "G1"), Value::Blank);
    assert_eq!(value(&s, "G2"), Value::Blank);
    assert_eq!(number(&s, "H1"), 11.0);
    assert_eq!(number(&s, "H2"), 22.0);
    let r = report(&o);
    for at in ["A1", "A2", "D1", "D2"] {
        assert!(r.contains(at), "report must name {at}: {r}");
    }
}

/// COUNTA counts text, so text is neither left out nor reported.
#[test]
fn count_counts_text_without_reporting_it() {
    let mut s = session();
    fill(
        &mut s,
        &[("A1", "abc"), ("A2", "5"), ("C1", "x"), ("C2", "")],
    );
    let o = consolidate(
        &mut s,
        "A1:A2;C1:C2",
        &[("function", ParamValue::Text("count".into()))],
    );
    assert_eq!(number(&s, "G1"), 2.0);
    assert_eq!(number(&s, "G2"), 1.0);
    assert!(
        !report(&o).contains("A1"),
        "count must not report text cells"
    );
}

/// A long list of left-out cells is cut after twenty names and counts the rest.
#[test]
fn long_report_is_capped() {
    let mut s = session();
    let cells: Vec<(String, String)> = (1..=25)
        .map(|r| (format!("A{r}"), format!("chữ {r}")))
        .collect();
    let refs: Vec<(&str, &str)> = cells
        .iter()
        .map(|(a, t)| (a.as_str(), t.as_str()))
        .collect();
    fill(&mut s, &refs);
    let o = consolidate(&mut s, "A1:A25", &[]);
    assert!(o.outcome.warnings().len() <= 20);
    let r = report(&o);
    assert!(r.contains("A20"), "first twenty must be named: {r}");
    assert!(!r.contains("A21"), "the rest must not be named: {r}");
    assert!(r.contains("(+5)"), "the rest must be counted: {r}");
}
