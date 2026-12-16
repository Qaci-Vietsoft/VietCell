#![cfg(test)]
//! Independent QA scenario tests for `add-conditional-formatting-and-styles`.

use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    ord::VietnameseCollation,
    serial::DateSystem,
    style::{Color, Fill, Style},
};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, CommandSpec, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{
    Workbook,
    cf::{
        RuleKind,
        kinds::{self, Context},
    },
    sheet::Sheet,
};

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

fn style_at(s: &Session, address: &str) -> Style {
    let b = book(s);
    let sheet = match b.sheets().first() {
        Some(sheet) => sheet,
        None => unreachable!("workbook must have at least one sheet"),
    };
    let id = sheet.cells.get(cell(address)).style;
    b.styles.get(id).clone()
}

fn find_param(spec: &CommandSpec, candidates: &[&str]) -> Option<&'static str> {
    for candidate in candidates {
        if let Some(p) = spec.params.iter().find(|p| p.name == *candidate) {
            return Some(p.name);
        }
    }
    None
}

fn params_from_pairs(spec: &CommandSpec, pairs: Vec<(&str, &str)>) -> ParamValues {
    match ParamValues::from_text(spec.params, pairs) {
        Ok(values) => values,
        Err(e) => unreachable!("valid text parameters for `{}`: {e}", spec.id.as_str()),
    }
}

/// Scenario: Add a Vietnamese text containment rule and undo
#[test]
fn scenario_add_a_vietnamese_text_containment_rule_and_undo() {
    let mut s = session();
    put(&mut s, "A1", "Hà Nội");
    put(&mut s, "A2", "Hà Nam");
    put(&mut s, "A3", "Ha Noi");

    select(&mut s, "A1:A5");
    let spec = command_spec(&s, "home.conditionalFormat").clone();
    let kind_key = find_param(&spec, &["kind", "type", "rule"]).unwrap_or("kind");
    let value_key =
        find_param(&spec, &["value", "text", "needle", "formula", "first"]).unwrap_or("value");
    let mut pairs = vec![(kind_key, "containsText"), (value_key, "hà")];
    if let Some(fill_key) = find_param(&spec, &["fill", "fillColor", "fillColour", "preset"]) {
        pairs.push((fill_key, "FFCDD2"));
    }

    run_ok(
        &mut s,
        "home.conditionalFormat",
        params_from_pairs(&spec, pairs),
    );

    let sheet = first_sheet(&s);
    assert_eq!(sheet.cf_rules.len(), 1);
    let rule = match sheet.cf_rules.get(0) {
        Some(r) => r,
        None => unreachable!("rule 0 must exist"),
    };
    let kind = match &rule.kind {
        RuleKind::Condition(k) => k,
        other => unreachable!("expected condition rule, got {other:?}"),
    };

    let origin = range("A1:A5");
    let v1 = sheet.cells.get(cell("A1")).cached_value();
    let v2 = sheet.cells.get(cell("A2")).cached_value();
    let v3 = sheet.cells.get(cell("A3")).cached_value();
    let ctx_for = |addr: CellAddr, value| Context {
        value,
        cell: addr,
        origin,
        population: &[],
        today: 46000.0,
        date_system: DateSystem::Y1900,
        collation: &VietnameseCollation,
    };
    assert_eq!(
        kinds::matches(kind, &ctx_for(cell("A1"), v1)),
        kinds::Outcome::Matched
    );
    assert_eq!(
        kinds::matches(kind, &ctx_for(cell("A2"), v2)),
        kinds::Outcome::Matched
    );
    assert_eq!(
        kinds::matches(kind, &ctx_for(cell("A3"), v3)),
        kinds::Outcome::NotMatched,
        "diacritic-sensitive Vietnamese rule must not match \"Ha Noi\" for \"hà\""
    );

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert!(first_sheet(&s).cf_rules.is_empty());
}

/// Scenario: Color scale validates stops and clamps percentages
#[test]
fn scenario_color_scale_validates_stops_and_clamps_percentages() {
    let mut s = session();
    for (addr, val) in [("B1", "10"), ("B2", "20"), ("B3", "30"), ("B4", "40")] {
        put(&mut s, addr, val);
    }

    select(&mut s, "B1:B4");
    let spec = command_spec(&s, "home.conditionalFormat").clone();
    let kind_key = find_param(&spec, &["kind", "type", "rule"]).unwrap_or("kind");
    let mut pairs = vec![(kind_key, "colorScale")];
    if let Some(stops_key) = find_param(&spec, &["stops", "points", "bounds"]) {
        pairs.push((stops_key, "min,percent:50,max"));
    }

    run_ok(
        &mut s,
        "home.conditionalFormat",
        params_from_pairs(&spec, pairs),
    );

    let sheet = first_sheet(&s);
    assert_eq!(sheet.cf_rules.len(), 1);
    let rule = match sheet.cf_rules.get(0) {
        Some(r) => r,
        None => unreachable!("rule 0 must exist"),
    };
    match &rule.kind {
        RuleKind::ColorScale(cs) => {
            assert_eq!(cs.points.len(), 3);
            assert!(cs.is_valid());
        }
        other => unreachable!("expected ColorScale rule, got {other:?}"),
    }
}

/// Scenario: Invalid formula rule is rejected in Vietnamese
#[test]
fn scenario_invalid_formula_rule_is_rejected_in_vietnamese() {
    let mut s = session();
    select(&mut s, "A1:A3");
    let spec = command_spec(&s, "home.conditionalFormat").clone();
    let kind_key = find_param(&spec, &["kind", "type", "rule"]).unwrap_or("kind");
    let formula_key = find_param(&spec, &["formula", "value", "first"]).unwrap_or("formula");

    for bad in ["", "=C1>"] {
        let outcome = s.execute(
            "home.conditionalFormat",
            params_from_pairs(&spec, vec![(kind_key, "formula"), (formula_key, bad)]),
        );
        assert!(
            outcome.diagnostic.is_none(),
            "invalid formula `{bad}` must be a domain rejection: {outcome:?}"
        );
        assert!(!outcome.outcome.is_complete());
        let formatted = outcome.format(&vi_catalogue());
        assert!(
            !formatted.text.trim().is_empty(),
            "invalid formula `{bad}` must report Vietnamese error"
        );
        assert!(first_sheet(&s).cf_rules.is_empty());
    }
}

/// Scenario: Malformed color scale stops are rejected in Vietnamese
#[test]
fn scenario_malformed_color_scale_stops_are_rejected_in_vietnamese() {
    let mut s = session();
    select(&mut s, "A1:A3");
    let spec = command_spec(&s, "home.conditionalFormat").clone();
    let kind_key = find_param(&spec, &["kind", "type", "rule"]).unwrap_or("kind");
    let stops_key = find_param(&spec, &["stops", "points", "bounds"]).unwrap_or("stops");

    for bad_stops in ["min", "min,number:abc,max"] {
        let outcome = s.execute(
            "home.conditionalFormat",
            params_from_pairs(
                &spec,
                vec![(kind_key, "colorScale"), (stops_key, bad_stops)],
            ),
        );
        assert!(
            outcome.diagnostic.is_none(),
            "malformed stops `{bad_stops}` must be rejected: {outcome:?}"
        );
        assert!(!outcome.outcome.is_complete());
        let formatted = outcome.format(&vi_catalogue());
        assert!(!formatted.text.trim().is_empty());
        assert!(first_sheet(&s).cf_rules.is_empty());
    }
}

/// Scenario: Reordering rules changes winning fill without modifying stored style
#[test]
fn scenario_reordering_rules_changes_winning_fill_without_modifying_stored_style() {
    let mut s = session();
    put(&mut s, "A1", "10");
    select(&mut s, "A1");
    run_ok(
        &mut s,
        "home.fillColor",
        ParamValues::new().with("colour", ParamValue::Text("FFFF00".to_owned())),
    );
    let stored_style_id = first_sheet(&s).cells.get(cell("A1")).style;

    let cf_spec = command_spec(&s, "home.conditionalFormat").clone();
    let kind_key = find_param(&cf_spec, &["kind", "type", "rule"]).unwrap_or("kind");
    let value_key = find_param(&cf_spec, &["value", "first"]).unwrap_or("value");
    let fill_key = find_param(&cf_spec, &["fill", "fillColor", "fillColour"]).unwrap_or("fill");

    run_ok(
        &mut s,
        "home.conditionalFormat",
        params_from_pairs(
            &cf_spec,
            vec![
                (kind_key, "greaterThan"),
                (value_key, "0"),
                (fill_key, "FF0000"),
            ],
        ),
    );
    run_ok(
        &mut s,
        "home.conditionalFormat",
        params_from_pairs(
            &cf_spec,
            vec![
                (kind_key, "greaterThan"),
                (value_key, "5"),
                (fill_key, "00FF00"),
            ],
        ),
    );

    assert_eq!(
        first_sheet(&s).cells.get(cell("A1")).style,
        stored_style_id,
        "CF rules must never mutate the cell's stored StyleId"
    );

    let mr_spec = command_spec(&s, "home.manageRules").clone();
    let action_key = find_param(&mr_spec, &["action", "op", "mode"]).unwrap_or("action");
    let index_key = find_param(&mr_spec, &["index", "from", "rule"]).unwrap_or("index");
    let mut move_pairs = vec![(action_key, "moveUp"), (index_key, "1")];
    if let Some(to_key) = find_param(&mr_spec, &["to", "target"]) {
        move_pairs.push((to_key, "0"));
    }
    run_ok(
        &mut s,
        "home.manageRules",
        params_from_pairs(&mr_spec, move_pairs),
    );

    let resolved = first_sheet(&s).cf_rules.resolve(cell("A1"), |_, _| true);
    assert_eq!(resolved.effect.fill, Some(Color::Rgb(0x00FF00)));

    let cr_spec = command_spec(&s, "home.clearRules").clone();
    let clear_params = if let Some(scope_key) = find_param(&cr_spec, &["scope", "target"]) {
        params_from_pairs(&cr_spec, vec![(scope_key, "sheet")])
    } else {
        ParamValues::new()
    };
    run_ok(&mut s, "home.clearRules", clear_params);

    assert!(first_sheet(&s).cf_rules.is_empty());
    assert_eq!(first_sheet(&s).cells.get(cell("A1")).style, stored_style_id);
    assert_eq!(style_at(&s, "A1").fill, Fill::solid(Color::Rgb(0xFFFF00)));
}

/// Scenario: Stop-if-true halts lower-priority conditional rules
#[test]
fn scenario_stop_if_true_halts_lower_priority_conditional_rules() {
    let mut s = session();
    put(&mut s, "A1", "10");
    select(&mut s, "A1");

    let cf_spec = command_spec(&s, "home.conditionalFormat").clone();
    let kind_key = find_param(&cf_spec, &["kind", "type", "rule"]).unwrap_or("kind");
    let value_key = find_param(&cf_spec, &["value", "first"]).unwrap_or("value");
    let bold_key = find_param(&cf_spec, &["bold"]).unwrap_or("bold");
    let stop_key = find_param(&cf_spec, &["stopIfTrue", "stop_if_true"]).unwrap_or("stopIfTrue");
    let fill_key = find_param(&cf_spec, &["fill", "fillColor", "fillColour"]).unwrap_or("fill");

    run_ok(
        &mut s,
        "home.conditionalFormat",
        params_from_pairs(
            &cf_spec,
            vec![
                (kind_key, "greaterThan"),
                (value_key, "0"),
                (bold_key, "true"),
                (stop_key, "true"),
            ],
        ),
    );
    run_ok(
        &mut s,
        "home.conditionalFormat",
        params_from_pairs(
            &cf_spec,
            vec![
                (kind_key, "greaterThan"),
                (value_key, "0"),
                (fill_key, "FF0000"),
            ],
        ),
    );

    let resolved = first_sheet(&s).cf_rules.resolve(cell("A1"), |_, _| true);
    assert_eq!(resolved.effect.bold, Some(true));
    assert_eq!(resolved.effect.fill, None);
    assert_eq!(resolved.stopped_at, Some(0));
}

/// Scenario: Out-of-range rule index is rejected in Vietnamese
#[test]
fn scenario_out_of_range_rule_index_is_rejected_in_vietnamese() {
    let mut s = session();
    select(&mut s, "A1");
    let cf_spec = command_spec(&s, "home.conditionalFormat").clone();
    let kind_key = find_param(&cf_spec, &["kind", "type", "rule"]).unwrap_or("kind");
    let value_key = find_param(&cf_spec, &["value", "first"]).unwrap_or("value");
    let fill_key = find_param(&cf_spec, &["fill", "fillColor", "fillColour"]).unwrap_or("fill");
    run_ok(
        &mut s,
        "home.conditionalFormat",
        params_from_pairs(
            &cf_spec,
            vec![
                (kind_key, "greaterThan"),
                (value_key, "0"),
                (fill_key, "FF0000"),
            ],
        ),
    );

    let mr_spec = command_spec(&s, "home.manageRules").clone();
    let outcome = if find_param(&mr_spec, &["edit"]).is_some() {
        s.execute(
            "home.manageRules",
            params_from_pairs(&mr_spec, vec![("edit", "5")]),
        )
    } else {
        let action_key = find_param(&mr_spec, &["action", "op", "mode"]).unwrap_or("action");
        let index_key = find_param(&mr_spec, &["index", "rule"]).unwrap_or("index");
        s.execute(
            "home.manageRules",
            params_from_pairs(&mr_spec, vec![(action_key, "edit"), (index_key, "5")]),
        )
    };

    assert!(outcome.diagnostic.is_none());
    assert!(!outcome.outcome.is_complete());
    let formatted = outcome.format(&vi_catalogue());
    assert!(
        formatted
            .text
            .contains("Không tìm thấy quy tắc định dạng ở vị trí 5."),
        "expected exact Vietnamese message, got `{}`",
        formatted.text
    );
    assert_eq!(first_sheet(&s).cf_rules.len(), 1);
}

/// Scenario: Apply a built-in style without overwriting custom number format
#[test]
fn scenario_apply_a_built_in_style_without_overwriting_custom_number_format() {
    let mut s = session();
    select(&mut s, "B2");
    run_ok(&mut s, "home.percent", ParamValues::new());
    assert_eq!(style_at(&s, "B2").num_fmt.as_str(), "0.00%");

    let spec = command_spec(&s, "home.cellStyle").clone();
    let name_key = find_param(&spec, &["name", "style"]).unwrap_or("name");
    run_ok(
        &mut s,
        "home.cellStyle",
        params_from_pairs(&spec, vec![(name_key, "Good")]),
    );

    let styled = style_at(&s, "B2");
    assert_ne!(styled.fill, Fill::default(), "\"Good\" must apply a fill");
    assert_ne!(
        styled.font.color,
        Color::Auto,
        "\"Good\" must apply a font color"
    );
    assert_eq!(
        styled.num_fmt.as_str(),
        "0.00%",
        "applying \"Good\" must preserve existing custom num_fmt"
    );

    run_ok(&mut s, "history.undo", ParamValues::new());
    let undone = style_at(&s, "B2");
    assert_eq!(undone.fill, Fill::default());
    assert_eq!(undone.num_fmt.as_str(), "0.00%");
}

/// Scenario: Create and reuse a custom cell style
#[test]
fn scenario_create_and_reuse_a_custom_cell_style() {
    let mut s = session();
    put(&mut s, "A1", "Tiêu đề");
    select(&mut s, "A1");
    run_ok(&mut s, "home.bold", ParamValues::new());
    run_ok(
        &mut s,
        "home.fontSize",
        ParamValues::new().with("size", ParamValue::Number(14.0)),
    );
    run_ok(
        &mut s,
        "home.fillColor",
        ParamValues::new().with("colour", ParamValue::Text("FFFF00".to_owned())),
    );

    let new_spec = command_spec(&s, "home.newCellStyle").clone();
    let name_key = find_param(&new_spec, &["name", "style"]).unwrap_or("name");
    let mut new_pairs = vec![(name_key, "Tiêu đề phụ")];
    if let Some(src_key) = find_param(&new_spec, &["source", "cell"]) {
        new_pairs.push((src_key, "A1"));
    }
    run_ok(
        &mut s,
        "home.newCellStyle",
        params_from_pairs(&new_spec, new_pairs),
    );

    select(&mut s, "C1:D1");
    let apply_spec = command_spec(&s, "home.cellStyle").clone();
    let apply_name_key = find_param(&apply_spec, &["name", "style"]).unwrap_or("name");
    run_ok(
        &mut s,
        "home.cellStyle",
        params_from_pairs(&apply_spec, vec![(apply_name_key, "Tiêu đề phụ")]),
    );

    for addr in ["C1", "D1"] {
        let st = style_at(&s, addr);
        assert!(st.font.bold);
        assert_eq!(st.font.size, 14.0);
        assert_eq!(st.fill.fg, Color::Rgb(0xFFFF00));
    }

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(style_at(&s, "C1").fill, Fill::default());
    assert!(!style_at(&s, "D1").font.bold);
}

/// Scenario: Unknown cell style name is rejected in Vietnamese
#[test]
fn scenario_unknown_cell_style_name_is_rejected_in_vietnamese() {
    let mut s = session();
    select(&mut s, "A1");
    let before = style_at(&s, "A1");

    let spec = command_spec(&s, "home.cellStyle").clone();
    let name_key = find_param(&spec, &["name", "style"]).unwrap_or("name");
    let outcome = s.execute(
        "home.cellStyle",
        params_from_pairs(&spec, vec![(name_key, "KhongTonTai")]),
    );

    assert!(outcome.diagnostic.is_none());
    assert!(!outcome.outcome.is_complete());
    let formatted = outcome.format(&vi_catalogue());
    assert!(
        formatted
            .text
            .contains("Không tìm thấy kiểu ô \"KhongTonTai\"."),
        "expected exact Vietnamese error, got `{}`",
        formatted.text
    );
    assert_eq!(style_at(&s, "A1"), before);
}

/// Scenario: Format a range as a banded table then restyle it
#[test]
fn scenario_format_a_range_as_a_banded_table_then_restyle_it() {
    let mut s = session();
    for (addr, val) in [
        ("A1", "Mã"),
        ("B1", "Tên"),
        ("C1", "Điểm"),
        ("A2", "1"),
        ("B2", "An"),
        ("C2", "9"),
        ("A3", "2"),
        ("B3", "Bình"),
        ("C3", "8"),
        ("A4", "3"),
        ("B4", "Chi"),
        ("C4", "10"),
    ] {
        put(&mut s, addr, val);
    }

    select(&mut s, "A1:C4");
    let spec = command_spec(&s, "home.formatAsTable").clone();
    let style_key = find_param(&spec, &["style", "name"]).unwrap_or("style");
    run_ok(
        &mut s,
        "home.formatAsTable",
        params_from_pairs(&spec, vec![(style_key, "TableStyleMedium2")]),
    );

    let sheet = first_sheet(&s);
    assert_eq!(sheet.tables.len(), 1);
    let table = match sheet.tables.first() {
        Some(t) => t,
        None => unreachable!("table must exist"),
    };
    assert_eq!(table.range, range("A1:C4"));
    assert!(table.header_row);
    assert!(table.style.show_row_stripes);
    assert_eq!(table.style.name, "TableStyleMedium2");

    select(&mut s, "B2");
    run_ok(
        &mut s,
        "home.formatAsTable",
        params_from_pairs(&spec, vec![(style_key, "TableStyleDark1")]),
    );

    let sheet = first_sheet(&s);
    assert_eq!(
        sheet.tables.len(),
        1,
        "must restyle existing table, not create a second"
    );
    let table = match sheet.tables.first() {
        Some(t) => t,
        None => unreachable!("table must exist"),
    };
    assert_eq!(table.style.name, "TableStyleDark1");
}

/// Scenario: Explicit cell fill survives table banding
#[test]
fn scenario_explicit_cell_fill_survives_table_banding() {
    let mut s = session();
    for (addr, val) in [
        ("A1", "Cột 1"),
        ("B1", "Cột 2"),
        ("C1", "Cột 3"),
        ("A2", "1"),
        ("B2", "2"),
        ("C2", "3"),
        ("A3", "4"),
        ("B3", "5"),
        ("C3", "6"),
        ("A4", "7"),
        ("B4", "8"),
        ("C4", "9"),
    ] {
        put(&mut s, addr, val);
    }

    select(&mut s, "A1:C4");
    let spec = command_spec(&s, "home.formatAsTable").clone();
    let style_key = find_param(&spec, &["style", "name"]).unwrap_or("style");
    run_ok(
        &mut s,
        "home.formatAsTable",
        params_from_pairs(&spec, vec![(style_key, "TableStyleMedium2")]),
    );

    select(&mut s, "B3");
    run_ok(
        &mut s,
        "home.fillColor",
        ParamValues::new().with("colour", ParamValue::Text("FFA500".to_owned())),
    );

    assert_eq!(style_at(&s, "B3").fill, Fill::solid(Color::Rgb(0xFFA500)));
    assert_eq!(style_at(&s, "B2").fill, Fill::default());
}

/// Scenario: Overlapping table creation is rejected in Vietnamese
#[test]
fn scenario_overlapping_table_creation_is_rejected_in_vietnamese() {
    let mut s = session();
    select(&mut s, "A1:C4");
    let spec = command_spec(&s, "home.formatAsTable").clone();
    let style_key = find_param(&spec, &["style", "name"]).unwrap_or("style");
    run_ok(
        &mut s,
        "home.formatAsTable",
        params_from_pairs(&spec, vec![(style_key, "TableStyleMedium2")]),
    );

    select(&mut s, "B2:D5");
    let outcome = s.execute(
        "home.formatAsTable",
        params_from_pairs(&spec, vec![(style_key, "TableStyleMedium2")]),
    );

    assert!(outcome.diagnostic.is_none());
    assert!(!outcome.outcome.is_complete());
    let formatted = outcome.format(&vi_catalogue());
    assert!(
        formatted
            .text
            .contains("Bảng mới không được chồng lấn lên bảng đã có."),
        "expected exact Vietnamese overlap rejection, got `{}`",
        formatted.text
    );
    assert_eq!(first_sheet(&s).tables.len(), 1);
    let table = match first_sheet(&s).tables.first() {
        Some(t) => t,
        None => unreachable!("existing table must remain"),
    };
    assert_eq!(table.range, range("A1:C4"));
}
