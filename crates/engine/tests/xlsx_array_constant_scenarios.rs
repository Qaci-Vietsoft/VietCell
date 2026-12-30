#![cfg(test)]
//! Scenario tests for `io/spreadsheet-package`, requirement "Everything the model carries
//! round-trips", scenario "A formula that starts or ends with an array constant round-trips",
//! written from the approved proposal and delta spec of `fix-xlsx-array-constant-formulas`
//! (defect QA-A-01) before the fix exists.
//!
//! WHEN cells hold `={1,2,3}` (spilling), `={1,2,3}*{4;5}` and `=SUM({1,2})+{3}`, and the
//! workbook is saved and reopened, THEN each cell holds the same formula and the same results,
//! and the saved sheet stores each formula text with its braces intact.
//!
//! Every formula is typed through `cell.set` under en-US, so the text typed is the text the
//! spec writes. The file is written with `file.saveAs` and reopened with `file.open` in a fresh
//! session, followed by `formula.recalculate` so that a result can only match when the reopened
//! formula is the same formula (a cached value in the file is not enough).
//!
//! Limitation: the engine's tests have no `zip` dependency and the testing agent may not add
//! one, so "the saved sheet stores each formula text" is checked through the package reader
//! (`vietcell_io::spreadsheet::read`) on the saved bytes, which reports the stored formula text
//! of each cell. A reviewer who wants byte-level proof can save the same workbook manually and
//! unzip `xl/worksheets/sheet1.xml`.
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use vietcell_core::value::Value;
use vietcell_engine::{
    Session,
    cmd::{self, Outcome, ParamValue, ParamValues},
};
use vietcell_io::FileCell;
use vietcell_model::{Workbook, cells::CellContent};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A unique scratch directory under the system temp directory, removed when dropped.
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "vietcell-xlsx-array-constant-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What a cell holds, in a form two sessions can compare.
#[derive(Clone, Debug, PartialEq)]
enum Held {
    Value(Value),
    Spill { anchor: String, value: Value },
    Formula { source: String, value: Value },
}

fn run(s: &mut Session, id: &str, params: ParamValues) {
    let r = s.execute(id, params);
    assert!(r.outcome.is_complete(), "{id}: {r:?}");
}

fn path(p: &Path) -> ParamValues {
    ParamValues::new().with("path", ParamValue::Text(p.display().to_string()))
}

/// A new workbook with the given locale.
fn session(locale: &str) -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    run(&mut s, "file.new", ParamValues::new());
    let params = ParamValues::new().with("locale", ParamValue::Text(locale.into()));
    assert_eq!(s.execute("data.setLocale", params).outcome, Outcome::Done);
    s
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}

fn set(s: &mut Session, at: &str, text: &str) {
    run(
        s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(at.parse().unwrap()))
            .with("text", ParamValue::Text(text.into())),
    );
}

fn held(s: &Session, at: &str) -> Held {
    match &book(s).sheets()[0].cells.get(at.parse().unwrap()).content {
        CellContent::Value(value) => Held::Value(value.clone()),
        CellContent::Spill { anchor, value } => Held::Spill {
            anchor: anchor.to_string(),
            value: value.clone(),
        },
        CellContent::Formula { source, cached, .. } => Held::Formula {
            source: source.clone(),
            value: cached.clone(),
        },
    }
}

fn value(s: &Session, at: &str) -> Value {
    book(s).sheets()[0]
        .cells
        .get(at.parse().unwrap())
        .cached_value()
        .clone()
}

/// Every cell of the block A1:D7, which contains all anchors and spill areas used here.
fn cells() -> Vec<String> {
    let mut all = Vec::new();
    for row in 1..=7 {
        for column in ["A", "B", "C", "D"] {
            all.push(format!("{column}{row}"));
        }
    }
    all
}

fn snapshot(s: &Session) -> Vec<(String, Held)> {
    cells()
        .into_iter()
        .map(|a| (a.clone(), held(s, &a)))
        .collect()
}

/// The result of saving a workbook and reopening it in a fresh session.
struct RoundTrip {
    before: Vec<(String, Held)>,
    stored: Vec<FileCell>,
    reopened: Session,
}

fn save_and_reopen(s: &mut Session) -> RoundTrip {
    let before = snapshot(s);
    let dir = Directory::new();
    let target = dir.0.join("Hằng mảng.xlsx");
    run(s, "file.saveAs", path(&target));
    let bytes = std::fs::read(&target).unwrap();
    let stored = vietcell_io::spreadsheet::read(&bytes)
        .unwrap()
        .workbook
        .sheets
        .into_iter()
        .next()
        .unwrap()
        .cells;
    let mut reopened = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    run(&mut reopened, "file.open", path(&target));
    run(&mut reopened, "formula.recalculate", ParamValues::new());
    RoundTrip {
        before,
        stored,
        reopened,
    }
}

impl RoundTrip {
    /// The saved sheet stores the formula text of `at` exactly as `expected`, braces included.
    fn assert_stored(&self, at: &str, expected: &str, array_range: Option<&str>) {
        let cell = self
            .stored
            .iter()
            .find(|c| c.address == at.parse().unwrap())
            .unwrap_or_else(|| panic!("the saved sheet has no cell {at}"));
        let text = cell
            .formula
            .as_deref()
            .map(|f| f.strip_prefix('=').unwrap_or(f));
        assert_eq!(
            text,
            Some(expected),
            "the saved sheet must store the formula of {at} with its braces intact; stored \
             formula {:?}, array range {:?}",
            cell.formula,
            cell.array_range.map(|r| r.to_string()),
        );
        if let Some(range) = array_range {
            assert_eq!(
                cell.array_range.map(|r| r.to_string()).as_deref(),
                Some(range),
                "{at} spills, so the saved sheet must keep its array range",
            );
        }
    }

    /// After reopening, `at` holds the same formula it held before the save.
    fn assert_same_formula(&self, at: &str, source: &str) {
        let reopened = held(&self.reopened, at);
        assert!(
            matches!(&reopened, Held::Formula { source: held_source, .. } if held_source == source),
            "after reopening, {at} must hold the formula `{source}`; it holds {reopened:?}",
        );
    }

    /// After reopening and recalculating, every cell of A1:D7 holds what it held before.
    fn assert_same_results(&self) {
        let after = snapshot(&self.reopened);
        for ((at, was), (_, now)) in self.before.iter().zip(&after) {
            assert_eq!(
                now, was,
                "after save, reopen and recalculation, {at} must hold what it held before",
            );
        }
    }
}

/// Before saving: the typed formula is stored as `source` and its results are `results`, so a
/// later failure can only come from the save and reopen.
fn assert_entered(s: &Session, at: &str, source: &str, results: &[(&str, f64)]) {
    let entered = held(s, at);
    assert!(
        matches!(&entered, Held::Formula { source: held_source, .. } if held_source == source),
        "precondition: {at} must hold the formula `{source}` before saving; it holds {entered:?}",
    );
    for (cell, number) in results {
        assert_eq!(
            value(s, cell),
            Value::Number(*number),
            "precondition: {cell} before saving",
        );
    }
}

/// Scenario "A formula that starts or ends with an array constant round-trips": `={1,2,3}` is a
/// formula that both starts and ends with an array constant and spills across A1:C1.
#[test]
fn a_spilling_array_constant_round_trips_with_its_braces() {
    let mut s = session("en-US");
    set(&mut s, "A1", "={1,2,3}");
    assert_entered(
        &s,
        "A1",
        "{1,2,3}",
        &[("A1", 1.0), ("B1", 2.0), ("C1", 3.0)],
    );

    let trip = save_and_reopen(&mut s);
    trip.assert_stored("A1", "{1,2,3}", Some("A1:C1"));
    trip.assert_same_formula("A1", "{1,2,3}");
    trip.assert_same_results();
}

/// Scenario "A formula that starts or ends with an array constant round-trips":
/// `={1,2,3}*{4;5}` starts with one array constant and ends with another; it spills across A3:C4.
#[test]
fn a_formula_starting_and_ending_with_array_constants_round_trips() {
    let mut s = session("en-US");
    set(&mut s, "A3", "={1,2,3}*{4;5}");
    assert_entered(
        &s,
        "A3",
        "{1,2,3}*{4;5}",
        &[
            ("A3", 4.0),
            ("B3", 8.0),
            ("C3", 12.0),
            ("A4", 5.0),
            ("B4", 10.0),
            ("C4", 15.0),
        ],
    );

    let trip = save_and_reopen(&mut s);
    trip.assert_stored("A3", "{1,2,3}*{4;5}", Some("A3:C4"));
    trip.assert_same_formula("A3", "{1,2,3}*{4;5}");
    trip.assert_same_results();
}

/// Scenario "A formula that starts or ends with an array constant round-trips":
/// `=SUM({1,2})+{3}` only ends with an array constant; its result is 6.
#[test]
fn a_formula_ending_with_an_array_constant_round_trips() {
    let mut s = session("en-US");
    set(&mut s, "A6", "=SUM({1,2})+{3}");
    assert_entered(&s, "A6", "SUM({1,2})+{3}", &[("A6", 6.0)]);

    let trip = save_and_reopen(&mut s);
    trip.assert_stored("A6", "SUM({1,2})+{3}", None);
    trip.assert_same_formula("A6", "SUM({1,2})+{3}");
    trip.assert_same_results();
}

/// Scenario "A formula that starts or ends with an array constant round-trips", as written: the
/// three cells are in one workbook, which is saved and reopened once.
#[test]
fn all_three_array_constant_formulas_round_trip_in_one_workbook() {
    let mut s = session("en-US");
    set(&mut s, "A1", "={1,2,3}");
    set(&mut s, "A3", "={1,2,3}*{4;5}");
    set(&mut s, "A6", "=SUM({1,2})+{3}");
    assert_entered(
        &s,
        "A1",
        "{1,2,3}",
        &[("A1", 1.0), ("B1", 2.0), ("C1", 3.0)],
    );
    assert_entered(&s, "A3", "{1,2,3}*{4;5}", &[("A3", 4.0), ("C4", 15.0)]);
    assert_entered(&s, "A6", "SUM({1,2})+{3}", &[("A6", 6.0)]);

    let trip = save_and_reopen(&mut s);
    trip.assert_stored("A1", "{1,2,3}", Some("A1:C1"));
    trip.assert_stored("A3", "{1,2,3}*{4;5}", Some("A3:C4"));
    trip.assert_stored("A6", "SUM({1,2})+{3}", None);
    trip.assert_same_formula("A1", "{1,2,3}");
    trip.assert_same_formula("A3", "{1,2,3}*{4;5}");
    trip.assert_same_formula("A6", "SUM({1,2})+{3}");
    trip.assert_same_results();
}

/// Same scenario, entered the way QA-A-01 reproduced it: `={1\2\3}*{4;5}` typed under vi-VN,
/// where `\` separates array columns and `;` array rows. The model stores the interchange form,
/// which must survive the save and reopen.
#[test]
fn an_array_constant_formula_typed_under_vi_vn_round_trips() {
    let mut s = session("vi-VN");
    set(&mut s, "A3", "={1\\2\\3}*{4;5}");
    assert_entered(&s, "A3", "{1,2,3}*{4;5}", &[("A3", 4.0), ("C4", 15.0)]);

    let trip = save_and_reopen(&mut s);
    trip.assert_stored("A3", "{1,2,3}*{4;5}", Some("A3:C4"));
    trip.assert_same_formula("A3", "{1,2,3}*{4;5}");
    trip.assert_same_results();
}

/// Control for the same requirement: an ordinary formula that neither starts nor ends with a
/// brace is stored and reopened unchanged.
#[test]
fn an_ordinary_formula_round_trips_unchanged() {
    let mut s = session("en-US");
    set(&mut s, "A1", "2");
    set(&mut s, "A2", "3");
    set(&mut s, "A3", "=SUM(A1:A2)");
    assert_entered(&s, "A3", "SUM(A1:A2)", &[("A3", 5.0)]);

    let trip = save_and_reopen(&mut s);
    trip.assert_stored("A3", "SUM(A1:A2)", None);
    trip.assert_same_formula("A3", "SUM(A1:A2)");
    trip.assert_same_results();
}
