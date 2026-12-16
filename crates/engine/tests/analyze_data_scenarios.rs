#![cfg(test)]
//! `home.analyzeData`: a fixed-rule heuristic over a data range's column shapes -- numeric
//! summary, a chart suggestion and a PivotTable suggestion -- with no AI provider involved.

use vietcell_core::addr::CellAddr;
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;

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

fn put(s: &mut Session, address: &str, text: &str) {
    let o = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(
        o.outcome.is_complete(),
        "cell.set {address} must succeed: {o:?}"
    );
}

fn analyze(s: &mut Session, source: &str) -> CommandOutcome {
    s.execute(
        "home.analyzeData",
        ParamValues::new().with("source", ParamValue::Text(source.into())),
    )
}

fn seed_sales(s: &mut Session) {
    put(s, "A1", "Khu vực");
    put(s, "B1", "Doanh thu");
    let rows = [("Bắc", "100"), ("Trung", "150"), ("Nam", "420")];
    for (idx, (region, amount)) in rows.iter().enumerate() {
        let r = idx + 2;
        put(s, &format!("A{r}"), region);
        put(s, &format!("B{r}"), amount);
    }
}

/// Scenario: a text column plus a numeric column summarizes the numbers and suggests a bar
/// chart and a one-field PivotTable
#[test]
fn scenario_text_and_numeric_columns_summarize_and_suggest_a_bar_chart() {
    let mut s = session();
    seed_sales(&mut s);
    let out = analyze(&mut s, "A1:B4");
    assert!(out.outcome.is_complete(), "{:?}", out.outcome);
    let text = out.format(&vi_catalogue()).text;
    assert!(text.contains("Doanh thu"), "unexpected text: {text}");
    assert!(text.contains("Tổng 670"), "unexpected text: {text}");
    assert!(text.contains("Biểu đồ cột"), "unexpected text: {text}");
    assert!(
        text.contains("Hàng = Khu vực, Giá trị = Doanh thu:sum"),
        "unexpected text: {text}"
    );
}

/// Scenario: two numeric columns suggest comparing them with a line chart instead of a bar
/// chart against a category
#[test]
fn scenario_two_numeric_columns_suggest_a_line_chart() {
    let mut s = session();
    put(&mut s, "A1", "Doanh thu");
    put(&mut s, "B1", "Chi phí");
    for (i, (rev, cost)) in [("100", "60"), ("200", "90"), ("300", "150")]
        .iter()
        .enumerate()
    {
        let r = i + 2;
        put(&mut s, &format!("A{r}"), rev);
        put(&mut s, &format!("B{r}"), cost);
    }
    let out = analyze(&mut s, "A1:B4");
    assert!(out.outcome.is_complete(), "{:?}", out.outcome);
    let text = out.format(&vi_catalogue()).text;
    assert!(text.contains("Biểu đồ đường"), "unexpected text: {text}");
    assert!(
        text.contains("Doanh thu, Chi phí"),
        "unexpected text: {text}"
    );
}

/// Scenario: a range with no numeric column at all is reported as a warning, not a crash
#[test]
fn scenario_no_numeric_column_is_reported_as_a_warning() {
    let mut s = session();
    put(&mut s, "A1", "Tên");
    put(&mut s, "A2", "An");
    put(&mut s, "A3", "Bình");
    let out = analyze(&mut s, "A1:A3");
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted
            .warnings
            .iter()
            .any(|w| w.contains("Không có cột số")),
        "unexpected warnings: {:?}",
        formatted.warnings
    );
}

/// Scenario: a range with only a header row and no data is rejected before scanning columns
#[test]
fn scenario_header_only_range_is_rejected() {
    let mut s = session();
    put(&mut s, "A1", "Doanh thu");
    let out = analyze(&mut s, "A1:A1");
    let formatted = out.format(&vi_catalogue());
    assert!(
        formatted
            .warnings
            .iter()
            .any(|w| w.contains("ít nhất một hàng tiêu đề và một hàng dữ liệu")),
        "unexpected warnings: {:?}",
        formatted.warnings
    );
}

/// Scenario: the command makes no edit -- it is read-only, like pivot.recommend
#[test]
fn scenario_analyze_data_makes_no_edit() {
    let mut s = session();
    seed_sales(&mut s);
    let before = match s.active_document() {
        Some(doc) => doc.content_snapshot(),
        None => unreachable!("active document must exist"),
    };
    analyze(&mut s, "A1:B4");
    let after = match s.active_document() {
        Some(doc) => doc.content(),
        None => unreachable!("active document must exist"),
    };
    assert!(before.same_content(after));
}
