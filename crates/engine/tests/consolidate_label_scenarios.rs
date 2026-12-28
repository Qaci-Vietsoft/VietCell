#![cfg(test)]
//! Scenario tests for `analysis/data-tools`, requirement "Consolidation combines several ranges
//! by position or by label", written from the proposal and delta spec of
//! `fix-consolidate-label-options` (defect RT-ANA-04) before the fix exists.
//!
//! Every scenario of the delta requirement has a test here:
//!
//! - "Consolidation by label aligns different orders"
//! - "A label missing from one source is reported"
//! - "Linked consolidation updates"
//! - "Non-numeric cells are reported, not coerced"
//! - "Consolidation by left-column labels only" (the new scenario, RT-ANA-04)
//!
//! and the proposal's claims about the label options:
//!
//! - explicit `topRow`/`leftColumn` decide which edges are labels even with `byLabels=true`, so
//!   `topRow=true leftColumn=false` uses only the top row;
//! - `byLabels=true` with neither `topRow` nor `leftColumn` given still uses both;
//! - the consolidation is one undo step.
//!
//! Commands run through `Session::execute` on a new workbook. Results are read from the sheet in
//! a window right of the sources (G1:L12; the destination is always G1), without assuming the
//! order in which labels are listed.
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, Outcome, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, sheet::Sheet};

/// First and last row of the result window.
const ROWS: (u32, u32) = (1, 12);
/// First and last column of the result window: G..L.
const COLS: (u32, u32) = (7, 12);

fn vi_catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(c) => c,
        Err(e) => unreachable!("vietnamese catalogue must load: {e}"),
    }
}

/// A new, empty workbook.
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
        Err(e) => unreachable!("`{text}` must parse as a cell address: {e}"),
    }
}

fn at(row: u32, col: u32) -> CellAddr {
    match CellAddr::new(row, col) {
        Ok(addr) => addr,
        Err(e) => unreachable!("row {row}, column {col} must be a cell: {e:?}"),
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

/// Fills cells from `(address, typed text)` pairs.
fn fill(s: &mut Session, cells: &[(&str, &str)]) {
    for (address, text) in cells {
        put(s, address, text);
    }
}

fn first_sheet(s: &Session) -> &Sheet {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    let book: &Workbook = match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be a Workbook"),
    };
    match book.sheets().first() {
        Some(sheet) => sheet,
        None => unreachable!("workbook must have a sheet"),
    }
}

fn value(s: &Session, addr: CellAddr) -> Value {
    first_sheet(s).cells.get(addr).cached_value().clone()
}

/// Runs `data.consolidate` into G1 with sum unless `function` says otherwise. Each option is
/// passed only when given, so "not given" stays distinguishable from `false`.
struct Consolidate<'a> {
    sources: &'a str,
    function: &'a str,
    by_labels: Option<bool>,
    top_row: Option<bool>,
    left_column: Option<bool>,
    create_links: Option<bool>,
}

impl<'a> Consolidate<'a> {
    fn new(sources: &'a str) -> Self {
        Self {
            sources,
            function: "sum",
            by_labels: None,
            top_row: None,
            left_column: None,
            create_links: None,
        }
    }

    fn params(&self) -> ParamValues {
        let mut p = ParamValues::new()
            .with("sources", ParamValue::Text(self.sources.into()))
            .with("destination", ParamValue::Cell(cell("G1")))
            .with("function", ParamValue::Text(self.function.into()));
        for (name, option) in [
            ("byLabels", self.by_labels),
            ("topRow", self.top_row),
            ("leftColumn", self.left_column),
            ("createLinks", self.create_links),
        ] {
            if let Some(flag) = option {
                p = p.with(name, ParamValue::Logical(flag));
            }
        }
        p
    }

    fn run(&self, s: &mut Session) -> CommandOutcome {
        s.execute("data.consolidate", self.params())
    }
}

/// Everything the user is told about an outcome: the text, the warnings, and what each warning
/// is about.
fn report(o: &CommandOutcome) -> String {
    let formatted = o.format(&vi_catalogue());
    let mut parts = vec![formatted.text];
    parts.extend(formatted.warnings);
    parts.extend(o.outcome.warnings().iter().filter_map(|w| w.about.clone()));
    parts.join("\n")
}

/// Only the warnings of an outcome and what each is about, without its main text.
fn warned(o: &CommandOutcome) -> String {
    let mut parts = o.format(&vi_catalogue()).warnings;
    parts.extend(o.outcome.warnings().iter().filter_map(|w| w.about.clone()));
    parts.join("\n")
}

/// The consolidation ran: any success, or a partial outcome. Failed and unsupported are not
/// accepted; the kind of success is not pinned.
fn assert_wrote(o: &CommandOutcome, what: &str) {
    assert!(
        o.outcome.is_complete() || matches!(o.outcome, Outcome::Partial { .. }),
        "{what}: data.consolidate must write its result, got {} ({:?})",
        o.format(&vi_catalogue()).text,
        o.outcome
    );
}

/// Every non-blank cell of the result window.
fn window(s: &Session) -> Vec<(CellAddr, Value)> {
    let mut out = Vec::new();
    for row in ROWS.0..=ROWS.1 {
        for col in COLS.0..=COLS.1 {
            let addr = at(row, col);
            let v = value(s, addr);
            if v != Value::Blank {
                out.push((addr, v));
            }
        }
    }
    out
}

fn numbers_in_window(s: &Session) -> Vec<(CellAddr, f64)> {
    window(s)
        .into_iter()
        .filter_map(|(addr, v)| match v {
            Value::Number(n) => Some((addr, n)),
            _ => None,
        })
        .collect()
}

fn texts_in_window(s: &Session) -> Vec<(CellAddr, String)> {
    window(s)
        .into_iter()
        .filter_map(|(addr, v)| match v {
            Value::Text(t) => Some((addr, t.to_string())),
            _ => None,
        })
        .collect()
}

/// The single cell of the result window holding `text`.
fn find_text(s: &Session, text: &str) -> CellAddr {
    let hits: Vec<CellAddr> = texts_in_window(s)
        .into_iter()
        .filter(|(_, t)| t == text)
        .map(|(addr, _)| addr)
        .collect();
    match hits.as_slice() {
        [one] => *one,
        _ => unreachable!(
            "`{text}` must appear exactly once in the result G1:L12, found at {hits:?}; window: {:?}",
            window(s)
        ),
    }
}

fn number(s: &Session, addr: CellAddr) -> f64 {
    match value(s, addr) {
        Value::Number(n) => n,
        other => unreachable!(
            "{addr} must hold a number, got {other:?}; window: {:?}",
            window(s)
        ),
    }
}

/// The value in the row of `label` (left-column label) and the column of `header` (top-row
/// label) of the result.
fn cross(s: &Session, label: &str, header: &str) -> f64 {
    let row = find_text(s, label).row();
    let col = find_text(s, header).column();
    number(s, at(row, col))
}

fn assert_near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{what}: expected {expected}, got {actual}"
    );
}

/// Range 1 `Hà Nội 100`, `Huế 50` in A1:B2; range 2 `Cần Thơ 9`, `Huế 1` in D1:E2 (RT-ANA-04).
fn seed_left_column_only(s: &mut Session) {
    fill(
        s,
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
}

fn left_column_only() -> Consolidate<'static> {
    Consolidate {
        by_labels: Some(true),
        top_row: Some(false),
        left_column: Some(true),
        ..Consolidate::new("A1:B2;D1:E2")
    }
}

/// Scenario: Consolidation by left-column labels only.
///
/// WHEN range 1 holds `Hà Nội 100` and `Huế 50`, range 2 holds `Cần Thơ 9` and `Huế 1`, and
/// they are consolidated with sum by labels using the left column as labels and the top row not
/// as labels, THEN the result lists Hà Nội 100, Huế 51 and Cần Thơ 9 (every row is data, none
/// is taken as a header), and it reports that Hà Nội and Cần Thơ appear in only one source.
#[test]
fn scenario_consolidation_by_left_column_labels_only() {
    let mut s = session();
    seed_left_column_only(&mut s);

    let o = left_column_only().run(&mut s);
    assert_wrote(&o, "left-column labels only");

    // Each label is listed once with its combined value to its right.
    let mut pairs: Vec<(String, f64)> = texts_in_window(&s)
        .into_iter()
        .map(|(addr, label)| {
            let right = value(&s, at(addr.row(), addr.column() + 1));
            match right {
                Value::Number(n) => (label, n),
                other => unreachable!(
                    "label `{label}` at {addr} must have its value to its right, got {other:?}; \
                     window: {:?}",
                    window(&s)
                ),
            }
        })
        .collect();
    pairs.sort_by(|a, b| a.0.cmp(&b.0));
    let mut expected = vec![
        ("Hà Nội".to_string(), 100.0),
        ("Huế".to_string(), 51.0),
        ("Cần Thơ".to_string(), 9.0),
    ];
    expected.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        pairs,
        expected,
        "the result must list exactly Hà Nội 100, Huế 51 and Cần Thơ 9, no row taken as a \
         header; window: {:?}",
        window(&s)
    );

    // No header row and no extra column: the only numbers are the three combined values, so no
    // value is left without its label.
    let numbers = numbers_in_window(&s);
    assert_eq!(
        numbers.len(),
        3,
        "only the three combined values may be written, got {numbers:?}"
    );

    let told = report(&o);
    for label in ["Hà Nội", "Cần Thơ"] {
        assert!(
            told.contains(label),
            "the result must report that `{label}` appears in only one source; report: {told}"
        );
    }
    // Huế is in both sources, so no warning may present it as partial coverage.
    let warnings = warned(&o);
    assert!(
        !warnings.contains("Huế"),
        "Huế appears in both sources and must not be warned about; warnings: {warnings}"
    );
}

/// Scenario: Consolidation by label aligns different orders.
///
/// WHEN two ranges have the same Vietnamese row labels in different orders and are consolidated
/// by label, THEN each label's values are combined correctly regardless of order.
#[test]
fn scenario_consolidation_by_label_aligns_different_orders() {
    let mut s = session();
    fill(
        &mut s,
        &[
            ("A1", "Tỉnh"),
            ("B1", "Doanh thu"),
            ("A2", "Hà Nội"),
            ("B2", "10"),
            ("A3", "Đà Nẵng"),
            ("B3", "20"),
            ("A4", "Cần Thơ"),
            ("B4", "30"),
            ("D1", "Tỉnh"),
            ("E1", "Doanh thu"),
            ("D2", "Cần Thơ"),
            ("E2", "3"),
            ("D3", "Hà Nội"),
            ("E3", "1"),
            ("D4", "Đà Nẵng"),
            ("E4", "2"),
        ],
    );

    let o = Consolidate {
        by_labels: Some(true),
        ..Consolidate::new("A1:B4;D1:E4")
    }
    .run(&mut s);
    assert_wrote(&o, "by label, different orders");

    for (label, expected) in [("Hà Nội", 11.0), ("Đà Nẵng", 22.0), ("Cần Thơ", 33.0)] {
        assert_near(
            cross(&s, label, "Doanh thu"),
            expected,
            &format!("{label} combined across both orders"),
        );
    }
}

/// Proposal: `byLabels=true` with neither `topRow` nor `leftColumn` given still uses both the
/// top row and the left column as labels.
///
/// The column headers are in different orders (Q1, Q2 versus Q2, Q1) and so are the row labels;
/// only matching by both edges gives Hà Nội Q1 = 1 + 10, Q2 = 2 + 20 and Huế Q1 = 3 + 30,
/// Q2 = 4 + 40.
#[test]
fn proposal_by_labels_alone_uses_top_row_and_left_column() {
    let mut s = session();
    fill(
        &mut s,
        &[
            ("A1", "Tỉnh"),
            ("B1", "Q1"),
            ("C1", "Q2"),
            ("A2", "Hà Nội"),
            ("B2", "1"),
            ("C2", "2"),
            ("A3", "Huế"),
            ("B3", "3"),
            ("C3", "4"),
            ("D5", "Tỉnh"),
            ("E5", "Q2"),
            ("F5", "Q1"),
            ("D6", "Huế"),
            ("E6", "40"),
            ("F6", "30"),
            ("D7", "Hà Nội"),
            ("E7", "20"),
            ("F7", "10"),
        ],
    );

    let o = Consolidate {
        by_labels: Some(true),
        ..Consolidate::new("A1:C3;D5:F7")
    }
    .run(&mut s);
    assert_wrote(&o, "byLabels alone");

    for (label, header, expected) in [
        ("Hà Nội", "Q1", 11.0),
        ("Hà Nội", "Q2", 22.0),
        ("Huế", "Q1", 33.0),
        ("Huế", "Q2", 44.0),
    ] {
        assert_near(
            cross(&s, label, header),
            expected,
            &format!("{label} under {header} matched by both labels"),
        );
    }
}

/// Proposal: explicit `topRow=true leftColumn=false` with `byLabels=true` uses only the top row.
///
/// The headers are in different orders (Q1, Q2 versus Q2, Q1) and every other cell is a number.
/// Columns are matched by header and rows by position: Q1 = 1 + 20, 3 + 40 and Q2 = 2 + 10,
/// 4 + 30. The left column is data, so no number is turned into a row label.
#[test]
fn proposal_top_row_only_ignores_left_column() {
    let mut s = session();
    fill(
        &mut s,
        &[
            ("A1", "Q1"),
            ("B1", "Q2"),
            ("A2", "1"),
            ("B2", "2"),
            ("A3", "3"),
            ("B3", "4"),
            ("D1", "Q2"),
            ("E1", "Q1"),
            ("D2", "10"),
            ("E2", "20"),
            ("D3", "30"),
            ("E3", "40"),
        ],
    );

    let o = Consolidate {
        by_labels: Some(true),
        top_row: Some(true),
        left_column: Some(false),
        ..Consolidate::new("A1:B3;D1:E3")
    }
    .run(&mut s);
    assert_wrote(&o, "top row only");

    let q1 = find_text(&s, "Q1");
    let q2 = find_text(&s, "Q2");
    assert_eq!(
        q1.row(),
        q2.row(),
        "Q1 and Q2 must head the same row; window: {:?}",
        window(&s)
    );
    let header = q1.row();
    for (head, expected) in [(q1, [21.0, 43.0]), (q2, [12.0, 34.0])] {
        for (offset, want) in (1u32..).zip(expected) {
            assert_near(
                number(&s, at(header + offset, head.column())),
                want,
                &format!("data row {offset} under the header at {head}"),
            );
        }
    }
    let numbers = numbers_in_window(&s);
    assert_eq!(
        numbers.len(),
        4,
        "only the four combined values may be written (no left-column labels), got {numbers:?}"
    );
}

/// Scenario: A label missing from one source is reported.
///
/// WHEN a label appears in only one of three sources, THEN its row shows the contribution of
/// that source and the result reports the partial coverage.
#[test]
fn scenario_label_missing_from_one_source_is_reported() {
    let mut s = session();
    fill(
        &mut s,
        &[
            ("A1", "Tỉnh"),
            ("B1", "Số lượng"),
            ("A2", "Huế"),
            ("B2", "1"),
            ("D1", "Tỉnh"),
            ("E1", "Số lượng"),
            ("D2", "Huế"),
            ("E2", "2"),
            ("D3", "Cần Thơ"),
            ("E3", "9"),
            ("A5", "Tỉnh"),
            ("B5", "Số lượng"),
            ("A6", "Huế"),
            ("B6", "4"),
        ],
    );

    let o = Consolidate {
        by_labels: Some(true),
        ..Consolidate::new("A1:B2;D1:E3;A5:B6")
    }
    .run(&mut s);
    assert_wrote(&o, "label missing from two of three sources");

    assert_near(
        cross(&s, "Cần Thơ", "Số lượng"),
        9.0,
        "Cần Thơ shows only its one source",
    );
    assert_near(
        cross(&s, "Huế", "Số lượng"),
        7.0,
        "Huế combines all three sources",
    );
    let told = report(&o);
    assert!(
        told.contains("Cần Thơ"),
        "the result must report that Cần Thơ appears in only some sources; report: {told}"
    );
    // Huế is in all three sources, so no warning may present it as partial coverage.
    let warnings = warned(&o);
    assert!(
        !warnings.contains("Huế"),
        "Huế appears in every source and must not be warned about; warnings: {warnings}"
    );
}

/// Scenario: Linked consolidation updates.
///
/// WHEN consolidation is created with links and a source value changes, THEN the consolidated
/// result updates on recalculation.
#[test]
fn scenario_linked_consolidation_updates() {
    let mut s = session();
    fill(
        &mut s,
        &[
            ("A1", "Tỉnh"),
            ("B1", "Doanh thu"),
            ("A2", "Hà Nội"),
            ("B2", "10"),
            ("D1", "Tỉnh"),
            ("E1", "Doanh thu"),
            ("D2", "Hà Nội"),
            ("E2", "20"),
        ],
    );

    let o = Consolidate {
        by_labels: Some(true),
        create_links: Some(true),
        ..Consolidate::new("A1:B2;D1:E2")
    }
    .run(&mut s);
    assert_wrote(&o, "linked consolidation");
    assert_near(
        cross(&s, "Hà Nội", "Doanh thu"),
        30.0,
        "linked total before the change",
    );

    put(&mut s, "B2", "15");
    assert_near(
        cross(&s, "Hà Nội", "Doanh thu"),
        35.0,
        "linked total after the source changes from 10 to 15",
    );
}

/// Scenario: Non-numeric cells are reported, not coerced.
///
/// WHEN a source range contains text where a number is expected, THEN those cells are excluded
/// and reported with their locations.
///
/// The average shows exclusion: Huế averages only its number (2), where counting the text as 0
/// would give 1.
#[test]
fn scenario_non_numeric_cells_are_reported_not_coerced() {
    let mut s = session();
    fill(
        &mut s,
        &[
            ("A1", "Tỉnh"),
            ("B1", "Số lượng"),
            ("A2", "Huế"),
            ("B2", "abc"),
            ("A3", "Hà Nội"),
            ("B3", "3"),
            ("D1", "Tỉnh"),
            ("E1", "Số lượng"),
            ("D2", "Huế"),
            ("E2", "2"),
            ("D3", "Hà Nội"),
            ("E3", "4"),
        ],
    );

    let o = Consolidate {
        function: "average",
        by_labels: Some(true),
        ..Consolidate::new("A1:B3;D1:E3")
    }
    .run(&mut s);
    assert_wrote(&o, "source with text where a number is expected");

    assert_near(
        cross(&s, "Huế", "Số lượng"),
        2.0,
        "the text cell is excluded, not counted as 0",
    );
    assert_near(
        cross(&s, "Hà Nội", "Số lượng"),
        3.5,
        "Hà Nội averages both sources",
    );
    let told = report(&o);
    assert!(
        told.contains("B2"),
        "the result must report the non-numeric cell with its location B2; report: {told}"
    );
}

/// Proposal: the consolidation is one undo step. A single undo after the left-column-only
/// consolidation of RT-ANA-04 restores the sheet as it was before.
#[test]
fn proposal_one_undo_restores_left_column_consolidation() {
    let mut s = session();
    seed_left_column_only(&mut s);
    let before = match s.active_document() {
        Some(doc) => doc.content_snapshot(),
        None => unreachable!("active document must exist"),
    };

    let o = left_column_only().run(&mut s);
    assert_wrote(&o, "left-column labels only, before undo");
    assert!(
        !window(&s).is_empty(),
        "the consolidation must write something to undo"
    );

    run_ok(&mut s, "history.undo", ParamValues::new());
    let after = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(
        before.same_content(after),
        "one undo must restore the sheet; window after undo: {:?}",
        window(&s)
    );
}
