#![cfg(test)]
//! Independent QA scenario tests for `add-merge-alignment-and-borders`.

use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    style::{BorderStyle, HAlign, Style, Underline, VAlign},
    value::Value,
};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, CommandSpec, ParamValue, ParamValues},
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
        Ok(cat) => cat,
        Err(e) => unreachable!("Vietnamese catalogue must load: {e}"),
    }
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn range(text: &str) -> RangeAddr {
    match text.parse() {
        Ok(r) => r,
        Err(e) => unreachable!("`{text}` must parse as RangeAddr: {e}"),
    }
}

fn command_spec<'a>(s: &'a Session, id: &str) -> &'a CommandSpec {
    match s.registry().find(id) {
        Some(spec) => spec,
        None => unreachable!("command `{id}` must be registered"),
    }
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) -> CommandOutcome {
    let _ = command_spec(s, id);
    let outcome = s.execute(id, params);
    assert!(
        outcome.outcome.is_complete(),
        "{id} must succeed: {outcome:?}"
    );
    outcome
}

fn select(s: &mut Session, range_text: &str) {
    let start = match range_text.split(':').next() {
        Some(first) => first,
        None => unreachable!("range text `{range_text}` must have a start cell"),
    };
    let mut params = ParamValues::new().with("cell", ParamValue::Cell(cell(start)));
    if range_text.contains(':') {
        params = params.with("range", ParamValue::Text(range_text.to_owned()));
    }
    run_ok(s, "selection.set", params);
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

fn first_sheet(s: &Session) -> &Sheet {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    let book: &Workbook = match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be Workbook"),
    };
    match book.sheets().first() {
        Some(sheet) => sheet,
        None => unreachable!("workbook must have at least one sheet"),
    }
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

fn value_at(s: &Session, address: &str) -> Value {
    first_sheet(s)
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

fn style_at(s: &Session, address: &str) -> Style {
    let b = book(s);
    let sheet = match b.sheets().first() {
        Some(sheet) => sheet,
        None => unreachable!("workbook must have at least one sheet"),
    };
    let id = sheet.cells.get(cell(address)).style;
    b.styles.get(id).clone()
}

fn undo_len(s: &Session) -> usize {
    match s.active_document() {
        Some(doc) => doc.history().undo_len(),
        None => unreachable!("active document must exist"),
    }
}

fn param_key(spec: &CommandSpec, candidates: &[&str]) -> &'static str {
    for candidate in candidates {
        if let Some(p) = spec.params.iter().find(|p| p.name == *candidate) {
            return p.name;
        }
    }
    match spec.params.first() {
        Some(p) => p.name,
        None => unreachable!("command `{}` must declare parameters", spec.id.as_str()),
    }
}

fn params_from_pairs(spec: &CommandSpec, pairs: Vec<(&str, &str)>) -> ParamValues {
    match ParamValues::from_text(spec.params, pairs) {
        Ok(values) => values,
        Err(e) => unreachable!("valid text parameters for `{}`: {e}", spec.id.as_str()),
    }
}

/// Scenario: Merge cells keeps only the top-left value
#[test]
fn scenario_merge_cells_keeps_only_the_top_left_value() {
    let mut s = session();
    put(&mut s, "A1", "Báo cáo");
    put(&mut s, "B1", "Quý 1");

    select(&mut s, "A1:C1");
    run_ok(&mut s, "home.mergeCells", ParamValues::new());

    let sheet = first_sheet(&s);
    assert_eq!(sheet.merges.containing(cell("A1")), Some(range("A1:C1")));
    assert_eq!(sheet.merges.containing(cell("B1")), Some(range("A1:C1")));
    assert_eq!(sheet.merges.containing(cell("C1")), Some(range("A1:C1")));
    assert_eq!(value_at(&s, "A1"), Value::Text("Báo cáo".to_owned()));
    assert_eq!(value_at(&s, "B1"), Value::Blank);
    assert_eq!(value_at(&s, "C1"), Value::Blank);

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert!(first_sheet(&s).merges.is_empty());
    assert_eq!(value_at(&s, "A1"), Value::Text("Báo cáo".to_owned()));
    assert_eq!(value_at(&s, "B1"), Value::Text("Quý 1".to_owned()));
    assert_eq!(value_at(&s, "C1"), Value::Blank);
}

/// Scenario: Merge across creates one merged range per row
#[test]
fn scenario_merge_across_creates_one_merged_range_per_row() {
    let mut s = session();
    for (addr, text) in [
        ("A1", "Hàng 1"),
        ("B1", "X1"),
        ("C1", "Y1"),
        ("A2", "Hàng 2"),
        ("B2", "X2"),
        ("C2", "Y2"),
    ] {
        put(&mut s, addr, text);
    }

    select(&mut s, "A1:C2");
    run_ok(&mut s, "home.mergeAcross", ParamValues::new());

    let sheet = first_sheet(&s);
    assert_eq!(sheet.merges.len(), 2);
    assert_eq!(sheet.merges.containing(cell("A1")), Some(range("A1:C1")));
    assert_eq!(sheet.merges.containing(cell("A2")), Some(range("A2:C2")));
    assert_eq!(value_at(&s, "A1"), Value::Text("Hàng 1".to_owned()));
    assert_eq!(value_at(&s, "A2"), Value::Text("Hàng 2".to_owned()));
    assert_eq!(value_at(&s, "B1"), Value::Blank);
    assert_eq!(value_at(&s, "C1"), Value::Blank);
    assert_eq!(value_at(&s, "B2"), Value::Blank);
    assert_eq!(value_at(&s, "C2"), Value::Blank);
}

/// Scenario: Full containment absorbs existing merge
#[test]
fn scenario_full_containment_absorbs_existing_merge() {
    let mut s = session();
    select(&mut s, "B2:C3");
    run_ok(&mut s, "home.mergeCells", ParamValues::new());

    select(&mut s, "A1:D4");
    let outcome = run_ok(&mut s, "home.mergeCells", ParamValues::new());

    let sheet = first_sheet(&s);
    assert_eq!(sheet.merges.len(), 1);
    assert_eq!(sheet.merges.containing(cell("B2")), Some(range("A1:D4")));

    let formatted = outcome.format(&vi_catalogue());
    let combined = format!("{} {}", formatted.text, formatted.warnings.join(" "));
    assert!(
        !combined.trim().is_empty(),
        "absorption outcome should report absorption in Vietnamese: {formatted:?}"
    );
}

/// Scenario: Partial overlap with existing merge is rejected in Vietnamese
#[test]
fn scenario_partial_overlap_with_existing_merge_is_rejected_in_vietnamese() {
    let mut s = session();
    select(&mut s, "A1:B2");
    run_ok(&mut s, "home.mergeCells", ParamValues::new());

    select(&mut s, "B2:C3");
    let _ = command_spec(&s, "home.mergeCells");
    let outcome = s.execute("home.mergeCells", ParamValues::new());
    assert!(
        outcome.diagnostic.is_none(),
        "partial overlap must be a domain rejection, not diagnostic: {outcome:?}"
    );
    assert!(
        !outcome.outcome.is_complete(),
        "partial overlap merge must be rejected"
    );

    let formatted = outcome.format(&vi_catalogue());
    assert!(
        formatted.text.contains("A1:B2"),
        "Vietnamese rejection message must name A1:B2, got `{}`",
        formatted.text
    );
    assert_eq!(first_sheet(&s).merges.len(), 1);
    assert_eq!(
        first_sheet(&s).merges.containing(cell("A1")),
        Some(range("A1:B2"))
    );
}

/// Scenario: Single cell merge or unmerge is refused or no-op safely
#[test]
fn scenario_single_cell_merge_or_unmerge_is_refused_or_noop_safely() {
    let mut s = session();
    select(&mut s, "A1");
    let _ = command_spec(&s, "home.mergeCells");
    let _ = command_spec(&s, "home.unmergeCells");
    let depth_before = undo_len(&s);

    let m = s.execute("home.mergeCells", ParamValues::new());
    assert!(m.diagnostic.is_none());
    let u = s.execute("home.unmergeCells", ParamValues::new());
    assert!(u.diagnostic.is_none());

    assert!(first_sheet(&s).merges.is_empty());
    assert_eq!(
        undo_len(&s),
        depth_before,
        "single-cell merge/unmerge must not push bogus undo steps"
    );

    // Also verify unmerging an actual merged range removes it and undoes cleanly.
    select(&mut s, "A1:C1");
    run_ok(&mut s, "home.mergeCells", ParamValues::new());
    assert_eq!(first_sheet(&s).merges.len(), 1);
    run_ok(&mut s, "home.unmergeCells", ParamValues::new());
    assert!(first_sheet(&s).merges.is_empty());
    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(
        first_sheet(&s).merges.containing(cell("A1")),
        Some(range("A1:C1"))
    );
}

/// Scenario: Merge and center a title row
#[test]
fn scenario_merge_and_center_a_title_row() {
    let mut s = session();
    put(&mut s, "A1", "Bảng lương");
    select(&mut s, "A1:D1");

    run_ok(&mut s, "home.mergeCenter", ParamValues::new());
    assert_eq!(
        first_sheet(&s).merges.containing(cell("A1")),
        Some(range("A1:D1"))
    );
    assert_eq!(style_at(&s, "A1").align.h, HAlign::Center);
    assert_eq!(value_at(&s, "A1"), Value::Text("Bảng lương".to_owned()));

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert!(first_sheet(&s).merges.is_empty());
    assert_eq!(style_at(&s, "A1").align.h, HAlign::General);
    assert_eq!(value_at(&s, "A1"), Value::Text("Bảng lương".to_owned()));
}

/// Scenario: Merge and center unmerges when already merged
#[test]
fn scenario_merge_and_center_unmerges_when_already_merged() {
    let mut s = session();
    put(&mut s, "A1", "Bảng lương");
    select(&mut s, "A1:D1");
    run_ok(&mut s, "home.mergeCenter", ParamValues::new());
    assert_eq!(first_sheet(&s).merges.len(), 1);

    select(&mut s, "A1:D1");
    run_ok(&mut s, "home.mergeCenter", ParamValues::new());
    assert!(first_sheet(&s).merges.is_empty());
    assert_eq!(value_at(&s, "A1"), Value::Text("Bảng lương".to_owned()));
}

/// Scenario: Set vertical alignment and indent
#[test]
fn scenario_set_vertical_alignment_and_indent() {
    let mut s = session();
    put(&mut s, "B2", "Tổng hợp");
    select(&mut s, "B2");

    run_ok(&mut s, "home.alignMiddle", ParamValues::new());
    run_ok(&mut s, "home.increaseIndent", ParamValues::new());
    run_ok(&mut s, "home.increaseIndent", ParamValues::new());

    let st = style_at(&s, "B2");
    assert_eq!(st.align.v, VAlign::Center);
    assert_eq!(st.align.indent, 2);
    assert_eq!(st.align.h, HAlign::Left);

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(style_at(&s, "B2").align.indent, 1);
    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(style_at(&s, "B2").align.indent, 0);
    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(style_at(&s, "B2").align.v, VAlign::Bottom);

    run_ok(&mut s, "home.alignTop", ParamValues::new());
    assert_eq!(style_at(&s, "B2").align.v, VAlign::Top);
    run_ok(&mut s, "home.alignBottom", ParamValues::new());
    assert_eq!(style_at(&s, "B2").align.v, VAlign::Bottom);
    run_ok(&mut s, "home.shrinkToFit", ParamValues::new());
    assert!(style_at(&s, "B2").align.shrink);
}

/// Scenario: Indent is bounded between 0 and 250
#[test]
fn scenario_indent_is_bounded_between_0_and_250() {
    let mut s = session();
    select(&mut s, "B2");
    let _ = command_spec(&s, "home.decreaseIndent");
    let _ = command_spec(&s, "home.increaseIndent");

    let dec = s.execute("home.decreaseIndent", ParamValues::new());
    assert!(dec.diagnostic.is_none());
    assert_eq!(style_at(&s, "B2").align.indent, 0);

    for _ in 0..255 {
        let inc = s.execute("home.increaseIndent", ParamValues::new());
        assert!(inc.diagnostic.is_none());
    }
    assert!(
        style_at(&s, "B2").align.indent <= 250,
        "indent must never exceed 250, got {}",
        style_at(&s, "B2").align.indent
    );
    assert_eq!(style_at(&s, "B2").align.indent, 250);
}

/// Scenario: Orientation accepts preset directions and numeric degrees
#[test]
fn scenario_orientation_accepts_preset_directions_and_numeric_degrees() {
    let mut s = session();
    put(&mut s, "B2", "Tháng 12");
    select(&mut s, "B2");

    let spec = command_spec(&s, "home.orientation").clone();
    let key = param_key(&spec, &["orientation", "angle", "direction", "value"]);

    run_ok(
        &mut s,
        "home.orientation",
        params_from_pairs(&spec, vec![(key, "45")]),
    );
    assert_eq!(style_at(&s, "B2").align.rotation, 45);

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(style_at(&s, "B2").align.rotation, 0);

    run_ok(
        &mut s,
        "home.orientation",
        params_from_pairs(&spec, vec![(key, "vertical")]),
    );
    assert_eq!(style_at(&s, "B2").align.rotation, 255);
}

/// Scenario: Invalid orientation value is rejected in Vietnamese
#[test]
fn scenario_invalid_orientation_value_is_rejected_in_vietnamese() {
    let mut s = session();
    select(&mut s, "B2");
    let before = style_at(&s, "B2");

    let spec = command_spec(&s, "home.orientation").clone();
    let key = param_key(&spec, &["orientation", "angle", "direction", "value"]);
    let outcome = match ParamValues::from_text(spec.params, [(key, "chéo")]) {
        Ok(params) => s.execute("home.orientation", params),
        Err(_) => {
            // Even if rejected at ParamValues::from_text (e.g. Choice), try ParamValue::Text.
            s.execute(
                "home.orientation",
                ParamValues::new().with(key, ParamValue::Text("chéo".to_owned())),
            )
        }
    };

    assert!(!outcome.outcome.is_complete());
    let formatted = outcome.format(&vi_catalogue());
    assert!(
        !formatted.text.trim().is_empty() && !formatted.text.contains("Unknown command"),
        "invalid orientation must produce Vietnamese error, got `{}`",
        formatted.text
    );
    assert_eq!(style_at(&s, "B2"), before);
}

/// Scenario: Double underline replaces single underline
#[test]
fn scenario_double_underline_replaces_single_underline() {
    let mut s = session();
    put(&mut s, "B2", "Đã duyệt");
    select(&mut s, "B2");
    run_ok(&mut s, "home.underline", ParamValues::new());
    assert_eq!(style_at(&s, "B2").font.underline, Underline::Single);

    run_ok(&mut s, "home.doubleUnderline", ParamValues::new());
    assert_eq!(style_at(&s, "B2").font.underline, Underline::Double);

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(style_at(&s, "B2").font.underline, Underline::Single);
}

/// Scenario: Strikethrough toggles on Vietnamese text
#[test]
fn scenario_strikethrough_toggles_on_vietnamese_text() {
    let mut s = session();
    put(&mut s, "B2", "Đã hủy");
    select(&mut s, "B2");

    run_ok(&mut s, "home.strikethrough", ParamValues::new());
    assert!(style_at(&s, "B2").font.strike);
    assert_eq!(value_at(&s, "B2"), Value::Text("Đã hủy".to_owned()));

    run_ok(&mut s, "home.strikethrough", ParamValues::new());
    assert!(!style_at(&s, "B2").font.strike);
    assert_eq!(value_at(&s, "B2"), Value::Text("Đã hủy".to_owned()));
}

/// Scenario: Outside preset formats only outer edges
#[test]
fn scenario_outside_preset_formats_only_outer_edges() {
    let mut s = session();
    select(&mut s, "B2:D4");

    let spec = command_spec(&s, "home.borders").clone();
    assert!(
        !spec.params.is_empty(),
        "home.borders must declare preset/style/colour parameters"
    );
    let preset_key = param_key(&spec, &["preset", "mode", "kind", "borders"]);
    let mut pairs = vec![(preset_key, "outside")];
    if let Some(style_param) = spec
        .params
        .iter()
        .find(|p| p.name == "style" || p.name == "lineStyle")
    {
        pairs.push((style_param.name, "medium"));
    }

    run_ok(&mut s, "home.borders", params_from_pairs(&spec, pairs));

    let b2 = style_at(&s, "B2").borders;
    assert_eq!(b2.top.style, BorderStyle::Medium);
    assert_eq!(b2.left.style, BorderStyle::Medium);
    assert_eq!(b2.right.style, BorderStyle::None);
    assert_eq!(b2.bottom.style, BorderStyle::None);

    let c3 = style_at(&s, "C3").borders;
    assert_eq!(c3.top.style, BorderStyle::None);
    assert_eq!(c3.bottom.style, BorderStyle::None);
    assert_eq!(c3.left.style, BorderStyle::None);
    assert_eq!(c3.right.style, BorderStyle::None);

    let d4 = style_at(&s, "D4").borders;
    assert_eq!(d4.bottom.style, BorderStyle::Medium);
    assert_eq!(d4.right.style, BorderStyle::Medium);
    assert_eq!(d4.top.style, BorderStyle::None);
    assert_eq!(d4.left.style, BorderStyle::None);
}

/// Scenario: None preset clears borders including shared neighbor edges
#[test]
fn scenario_none_preset_clears_borders_including_shared_neighbor_edges() {
    let mut s = session();
    let spec = command_spec(&s, "home.borders").clone();
    assert!(
        !spec.params.is_empty(),
        "home.borders must declare preset/style/colour parameters"
    );
    let preset_key = param_key(&spec, &["preset", "mode", "kind", "borders"]);

    select(&mut s, "C1");
    run_ok(
        &mut s,
        "home.borders",
        params_from_pairs(&spec, vec![(preset_key, "bottom")]),
    );
    assert_eq!(style_at(&s, "C1").borders.bottom.style, BorderStyle::Thin);

    select(&mut s, "B2:D4");
    run_ok(
        &mut s,
        "home.borders",
        params_from_pairs(&spec, vec![(preset_key, "all")]),
    );
    assert_eq!(style_at(&s, "C2").borders.top.style, BorderStyle::Thin);

    run_ok(
        &mut s,
        "home.borders",
        params_from_pairs(&spec, vec![(preset_key, "none")]),
    );

    assert_eq!(style_at(&s, "C2").borders.top.style, BorderStyle::None);
    assert_eq!(style_at(&s, "C3").borders.bottom.style, BorderStyle::None);
    assert_eq!(
        style_at(&s, "C1").borders.bottom.style,
        BorderStyle::None,
        "shared neighbor edge C1 bottom must also be cleared"
    );

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(style_at(&s, "C1").borders.bottom.style, BorderStyle::Thin);
    assert_eq!(style_at(&s, "C2").borders.top.style, BorderStyle::Thin);
}

/// Scenario: Unknown border preset is rejected in Vietnamese
#[test]
fn scenario_unknown_border_preset_is_rejected_in_vietnamese() {
    let mut s = session();
    select(&mut s, "B2:D4");
    let before = style_at(&s, "B2");

    let spec = command_spec(&s, "home.borders").clone();
    assert!(
        !spec.params.is_empty(),
        "home.borders must declare preset parameter"
    );
    let preset_key = param_key(&spec, &["preset", "mode", "kind", "borders"]);

    let outcome = match ParamValues::from_text(spec.params, [(preset_key, "zigZag")]) {
        Ok(params) => s.execute("home.borders", params),
        Err(_) => s.execute(
            "home.borders",
            ParamValues::new().with(preset_key, ParamValue::Text("zigZag".to_owned())),
        ),
    };

    assert!(!outcome.outcome.is_complete());
    let formatted = outcome.format(&vi_catalogue());
    assert!(
        !formatted.text.trim().is_empty() && !formatted.text.contains("Unknown command"),
        "unknown border preset must produce Vietnamese error, got `{}`",
        formatted.text
    );
    assert_eq!(style_at(&s, "B2"), before);
}
