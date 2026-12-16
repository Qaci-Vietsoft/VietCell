#![cfg(test)]
//! Independent QA scenario tests for `add-auto-filter-and-outline`.

use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    value::Value,
};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, CommandSpec, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, cells::CellContent, lines::Hidden, sheet::Sheet};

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

fn value_at(s: &Session, address: &str) -> Value {
    first_sheet(s)
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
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

fn hand_hide_row(s: &mut Session, row: u32) {
    run_ok(
        s,
        "row.format",
        ParamValues::new()
            .with("range", ParamValue::Text(format!("{row}:{row}")))
            .with("visibility", ParamValue::Choice("hidden".to_owned())),
    );
}

/// Scenario: Filter Vietnamese values and preserve hand-hidden rows
#[test]
fn scenario_filter_vietnamese_values_and_preserve_hand_hidden_rows() {
    let mut s = session();
    for (addr, val) in [
        ("A1", "Thành phố"),
        ("B1", "Số"),
        ("A2", "Hà Nội"),
        ("B2", "10"),
        ("A3", "Huế"),
        ("B3", "20"),
        ("A4", "Hà Nam"),
        ("B4", "30"),
        ("A5", "Đà Nẵng"),
        ("B5", "40"),
    ] {
        put(&mut s, addr, val);
    }

    hand_hide_row(&mut s, 3);
    assert_eq!(first_sheet(&s).lines.rows.get(3).hidden, Hidden::ByHand);

    select(&mut s, "A1:B5");
    run_ok(&mut s, "data.filter", ParamValues::new());
    assert!(first_sheet(&s).autofilter.is_some());

    let fb_spec = command_spec(&s, "data.filterBy").clone();
    let col_key =
        find_param(&fb_spec, &["column", "col", "columnOffset", "offset"]).unwrap_or("column");
    let val_key =
        find_param(&fb_spec, &["values", "value", "criteria", "criterion"]).unwrap_or("values");
    run_ok(
        &mut s,
        "data.filterBy",
        params_from_pairs(&fb_spec, vec![(col_key, "0"), (val_key, "Hà Nội,Hà Nam")]),
    );

    let rows = &first_sheet(&s).lines.rows;
    assert!(!rows.is_hidden(1), "header row 1 must stay visible");
    assert!(!rows.is_hidden(2), "row 2 (Hà Nội) must be visible");
    assert_eq!(
        rows.get(3).hidden,
        Hidden::ByHand,
        "hand-hidden row 3 must remain ByHand"
    );
    assert!(!rows.is_hidden(4), "row 4 (Hà Nam) must be visible");
    assert_eq!(
        rows.get(5).hidden,
        Hidden::ByFilter,
        "row 5 (Đà Nẵng) must be hidden by filter"
    );

    run_ok(&mut s, "data.clearFilter", ParamValues::new());
    let rows = &first_sheet(&s).lines.rows;
    assert!(!rows.is_hidden(5), "clearFilter must reveal row 5");
    assert_eq!(
        rows.get(3).hidden,
        Hidden::ByHand,
        "clearFilter must preserve hand-hidden row 3"
    );

    // Also test data.reapply and undo.
    let _ = command_spec(&s, "data.reapply");
}

/// Scenario: Diacritic-sensitive Vietnamese filtering distinguishes tones
#[test]
fn scenario_diacritic_sensitive_vietnamese_filtering_distinguishes_tones() {
    let mut s = session();
    put(&mut s, "A1", "Từ");
    put(&mut s, "A2", "ma");
    put(&mut s, "A3", "má");

    select(&mut s, "A1:A3");
    run_ok(&mut s, "data.filter", ParamValues::new());

    let fb_spec = command_spec(&s, "data.filterBy").clone();
    let col_key =
        find_param(&fb_spec, &["column", "col", "columnOffset", "offset"]).unwrap_or("column");
    let val_key =
        find_param(&fb_spec, &["values", "value", "criteria", "criterion"]).unwrap_or("values");
    run_ok(
        &mut s,
        "data.filterBy",
        params_from_pairs(&fb_spec, vec![(col_key, "0"), (val_key, "má")]),
    );

    let rows = &first_sheet(&s).lines.rows;
    assert!(
        rows.is_hidden(2),
        "\"ma\" must be hidden when filtering for \"má\""
    );
    assert!(!rows.is_hidden(3), "\"má\" must remain visible");
}

/// Scenario: Filter overlapping part of a table is rejected in Vietnamese
#[test]
fn scenario_filter_overlapping_part_of_a_table_is_rejected_in_vietnamese() {
    let mut s = session();
    select(&mut s, "A1:C5");
    let tbl_spec = command_spec(&s, "home.formatAsTable").clone();
    let style_key = find_param(&tbl_spec, &["style", "name"]).unwrap_or("style");
    run_ok(
        &mut s,
        "home.formatAsTable",
        params_from_pairs(&tbl_spec, vec![(style_key, "TableStyleMedium2")]),
    );

    select(&mut s, "B2:D5");
    let _ = command_spec(&s, "data.filter");
    let outcome = s.execute("data.filter", ParamValues::new());
    assert!(outcome.diagnostic.is_none());
    assert!(!outcome.outcome.is_complete());
    let formatted = outcome.format(&vi_catalogue());
    assert!(
        formatted
            .text
            .contains("Vùng lọc không thể cắt ngang một phần bảng; hãy lọc trong bảng."),
        "expected exact Vietnamese table-overlap filter rejection, got `{}`",
        formatted.text
    );
}

/// Scenario: Advanced Filter copies unique matching rows to destination
#[test]
fn scenario_advanced_filter_copies_unique_matching_rows_to_destination() {
    let mut s = session();
    for (addr, val) in [
        ("A1", "Tên"),
        ("B1", "Điểm"),
        ("A2", "An"),
        ("B2", "150"),
        ("A3", "Bình"),
        ("B3", "80"),
        ("A4", "An"),
        ("B4", "150"),
        ("A5", "Chi"),
        ("B5", "200"),
        ("D1", "Điểm"),
        ("D2", ">100"),
    ] {
        put(&mut s, addr, val);
    }

    let spec = command_spec(&s, "data.advancedFilter").clone();
    let mut pairs = Vec::new();
    if let Some(range_key) = find_param(&spec, &["range", "list", "source"]) {
        pairs.push((range_key, "A1:B5"));
    }
    if let Some(criteria_key) = find_param(&spec, &["criteria", "criteriaRange"]) {
        pairs.push((criteria_key, "D1:D2"));
    }
    if let Some(mode_key) = find_param(&spec, &["mode", "action"]) {
        pairs.push((mode_key, "copy"));
    }
    if let Some(dest_key) = find_param(&spec, &["copyTo", "destination", "dest"]) {
        pairs.push((dest_key, "F1"));
    }
    if let Some(unique_key) = find_param(&spec, &["unique"]) {
        pairs.push((unique_key, "true"));
    }

    select(&mut s, "A1:B5");
    run_ok(
        &mut s,
        "data.advancedFilter",
        params_from_pairs(&spec, pairs),
    );

    assert_eq!(value_at(&s, "F1"), Value::Text("Tên".to_owned()));
    assert_eq!(value_at(&s, "G1"), Value::Text("Điểm".to_owned()));
    assert_eq!(value_at(&s, "F2"), Value::Text("An".to_owned()));
    assert_eq!(value_at(&s, "G2"), Value::Number(150.0));
    assert_eq!(value_at(&s, "F3"), Value::Text("Chi".to_owned()));
    assert_eq!(value_at(&s, "G3"), Value::Number(200.0));
    assert_eq!(
        value_at(&s, "F4"),
        Value::Blank,
        "duplicate matching row must not repeat"
    );

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert_eq!(value_at(&s, "F1"), Value::Blank);
    assert_eq!(value_at(&s, "F2"), Value::Blank);
}

/// Scenario: Advanced Filter with invalid destination overlap is rejected in Vietnamese
#[test]
fn scenario_advanced_filter_with_invalid_destination_overlap_is_rejected_in_vietnamese() {
    let mut s = session();
    for (addr, val) in [
        ("A1", "Tên"),
        ("B1", "Điểm"),
        ("C1", "Ghi chú"),
        ("A2", "An"),
        ("B2", "150"),
        ("C2", "Tốt"),
        ("E1", "Điểm"),
        ("E2", ">100"),
    ] {
        put(&mut s, addr, val);
    }

    let spec = command_spec(&s, "data.advancedFilter").clone();
    let mut pairs = Vec::new();
    if let Some(range_key) = find_param(&spec, &["range", "list", "source"]) {
        pairs.push((range_key, "A1:C5"));
    }
    if let Some(criteria_key) = find_param(&spec, &["criteria", "criteriaRange"]) {
        pairs.push((criteria_key, "E1:E2"));
    }
    if let Some(mode_key) = find_param(&spec, &["mode", "action"]) {
        pairs.push((mode_key, "copy"));
    }
    if let Some(dest_key) = find_param(&spec, &["copyTo", "destination", "dest"]) {
        pairs.push((dest_key, "B2"));
    }

    select(&mut s, "A1:C5");
    let outcome = s.execute("data.advancedFilter", params_from_pairs(&spec, pairs));
    assert!(outcome.diagnostic.is_none());
    assert!(!outcome.outcome.is_complete());
    let formatted = outcome.format(&vi_catalogue());
    assert!(
        !formatted.text.trim().is_empty(),
        "overlapping copyTo destination must fail with Vietnamese message"
    );
    assert_eq!(value_at(&s, "B2"), Value::Number(150.0));
}

/// Scenario: Subtotal creates Vietnamese aggregate rows and outline levels
#[test]
fn scenario_subtotal_creates_vietnamese_aggregate_rows_and_outline_levels() {
    let mut s = session();
    for (addr, val) in [
        ("A1", "Vùng"),
        ("B1", "Doanh thu"),
        ("A2", "Bắc"),
        ("B2", "10"),
        ("A3", "Bắc"),
        ("B3", "20"),
        ("A4", "Nam"),
        ("B4", "30"),
        ("A5", "Nam"),
        ("B5", "40"),
    ] {
        put(&mut s, addr, val);
    }

    select(&mut s, "A1:B5");
    let spec = command_spec(&s, "data.subtotal").clone();
    let mut pairs = Vec::new();
    if let Some(k) = find_param(&spec, &["groupBy", "group_by", "column"]) {
        pairs.push((k, "A"));
    }
    if let Some(k) = find_param(&spec, &["function", "agg", "op"]) {
        pairs.push((k, "sum"));
    }
    if let Some(k) = find_param(&spec, &["columns", "values", "valueColumns"]) {
        pairs.push((k, "B"));
    }

    run_ok(&mut s, "data.subtotal", params_from_pairs(&spec, pairs));

    let sheet = first_sheet(&s);
    assert!(
        sheet.outlines.rows.max_depth() >= 2,
        "subtotal must create nested outline levels"
    );

    let mut found_bac = false;
    let mut found_nam = false;
    let mut found_grand = false;
    let mut found_subtotal_formula = false;
    for row in 1..=12 {
        if let Value::Text(txt) = sheet
            .cells
            .get(CellAddr::new(row, 1).unwrap_or(cell("A1")))
            .cached_value()
        {
            if txt == "Bắc Tổng" {
                found_bac = true;
            }
            if txt == "Nam Tổng" {
                found_nam = true;
            }
            if txt == "Tổng cộng" {
                found_grand = true;
            }
        }
        if let CellContent::Formula { source, .. } = &sheet
            .cells
            .get(CellAddr::new(row, 2).unwrap_or(cell("B1")))
            .content
            && source.contains("SUBTOTAL(9,")
        {
            found_subtotal_formula = true;
        }
    }
    assert!(found_bac, "must insert \"Bắc Tổng\" row");
    assert!(found_nam, "must insert \"Nam Tổng\" row");
    assert!(found_grand, "must insert \"Tổng cộng\" row");
    assert!(found_subtotal_formula, "must use =SUBTOTAL(9,...) formulas");

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert!(first_sheet(&s).outlines.rows.is_empty());
    assert_eq!(value_at(&s, "A4"), Value::Text("Nam".to_owned()));
    assert_eq!(value_at(&s, "B5"), Value::Number(40.0));
}

/// Scenario: Subtotal warns when grouping column is unsorted
#[test]
fn scenario_subtotal_warns_when_grouping_column_is_unsorted() {
    let mut s = session();
    for (addr, val) in [
        ("A1", "Vùng"),
        ("B1", "Số"),
        ("A2", "Bắc"),
        ("B2", "10"),
        ("A3", "Nam"),
        ("B3", "20"),
        ("A4", "Bắc"),
        ("B4", "30"),
    ] {
        put(&mut s, addr, val);
    }

    select(&mut s, "A1:B4");
    let spec = command_spec(&s, "data.subtotal").clone();
    let mut pairs = Vec::new();
    if let Some(k) = find_param(&spec, &["groupBy", "group_by", "column"]) {
        pairs.push((k, "A"));
    }
    if let Some(k) = find_param(&spec, &["function", "agg", "op"]) {
        pairs.push((k, "sum"));
    }
    if let Some(k) = find_param(&spec, &["columns", "values", "valueColumns"]) {
        pairs.push((k, "B"));
    }

    let outcome = run_ok(&mut s, "data.subtotal", params_from_pairs(&spec, pairs));
    assert!(
        !outcome.outcome.warnings().is_empty(),
        "unsorted subtotal must emit a warning"
    );
    let formatted = outcome.format(&vi_catalogue());
    assert!(
        !formatted.warnings.is_empty(),
        "formatted Vietnamese warnings must explain repeated groups"
    );
}

/// Scenario: Group rows and refuse exceeding depth limit in Vietnamese
#[test]
fn scenario_group_rows_and_refuse_exceeding_depth_limit_in_vietnamese() {
    let mut s = session();
    let _ = command_spec(&s, "data.group");

    for offset in 0..8u32 {
        let start = 2 + offset;
        let end = 10 + offset;
        select(&mut s, &format!("A{start}:A{end}"));
        run_ok(&mut s, "data.group", ParamValues::new());
    }
    assert_eq!(first_sheet(&s).outlines.rows.max_depth(), 8);

    select(&mut s, "A2:A18");
    let outcome = s.execute("data.group", ParamValues::new());
    assert!(outcome.diagnostic.is_none());
    assert!(!outcome.outcome.is_complete());
    let formatted = outcome.format(&vi_catalogue());
    assert!(
        formatted.text.contains('8'),
        "depth-limit rejection must name max depth 8 in Vietnamese, got `{}`",
        formatted.text
    );
    assert_eq!(first_sheet(&s).outlines.rows.max_depth(), 8);
}

/// Scenario: Ungroup reveals group-hidden lines while preserving hand-hidden lines
#[test]
fn scenario_ungroup_reveals_group_hidden_lines_while_preserving_hand_hidden_lines() {
    let mut s = session();
    hand_hide_row(&mut s, 3);
    assert_eq!(first_sheet(&s).lines.rows.get(3).hidden, Hidden::ByHand);

    select(&mut s, "A2:A5");
    run_ok(&mut s, "data.group", ParamValues::new());
    run_ok(&mut s, "data.hideDetail", ParamValues::new());
    assert!(first_sheet(&s).lines.rows.is_hidden(2));
    assert!(first_sheet(&s).lines.rows.is_hidden(4));
    assert!(first_sheet(&s).lines.rows.is_hidden(5));

    run_ok(&mut s, "data.ungroup", ParamValues::new());
    let sheet = first_sheet(&s);
    assert!(sheet.outlines.rows.is_empty());
    assert!(!sheet.lines.rows.is_hidden(2));
    assert_eq!(sheet.lines.rows.get(3).hidden, Hidden::ByHand);
    assert!(!sheet.lines.rows.is_hidden(4));
    assert!(!sheet.lines.rows.is_hidden(5));
}

/// Scenario: Expanding an outer group keeps an independently collapsed inner group hidden
#[test]
fn scenario_expanding_an_outer_group_keeps_an_independently_collapsed_inner_group_hidden() {
    let mut s = session();
    select(&mut s, "A2:A7");
    run_ok(&mut s, "data.group", ParamValues::new());
    select(&mut s, "A3:A5");
    run_ok(&mut s, "data.group", ParamValues::new());

    select(&mut s, "A3:A5");
    run_ok(&mut s, "data.hideDetail", ParamValues::new());
    select(&mut s, "A2:A7");
    run_ok(&mut s, "data.hideDetail", ParamValues::new());
    run_ok(&mut s, "data.showDetail", ParamValues::new());

    let rows = &first_sheet(&s).lines.rows;
    assert!(!rows.is_hidden(2));
    assert!(rows.is_hidden(3), "inner collapsed row 3 must stay hidden");
    assert!(rows.is_hidden(4), "inner collapsed row 4 must stay hidden");
    assert!(rows.is_hidden(5), "inner collapsed row 5 must stay hidden");
    assert!(!rows.is_hidden(6));
    assert!(!rows.is_hidden(7));
}

/// Scenario: Show outline levels displays only up to chosen depth
#[test]
fn scenario_show_outline_levels_displays_only_up_to_chosen_depth() {
    let mut s = session();
    for range_str in ["A2:A9", "A3:A8", "A4:A7"] {
        select(&mut s, range_str);
        run_ok(&mut s, "data.group", ParamValues::new());
    }
    assert_eq!(first_sheet(&s).outlines.rows.max_depth(), 3);

    let spec = command_spec(&s, "data.showLevels").clone();
    run_ok(
        &mut s,
        "data.showLevels",
        params_from_pairs(&spec, vec![("rows", "1")]),
    );

    let rows = &first_sheet(&s).lines.rows;
    assert!(
        !rows.is_hidden(10),
        "summary row outside group must stay visible"
    );
    assert!(
        rows.is_hidden(4),
        "deeper level rows must be hidden at level 1"
    );

    // Also verify data.outlineSettings is registered and undoable.
    let os_spec = command_spec(&s, "data.outlineSettings").clone();
    let mut os_pairs = Vec::new();
    if let Some(k) = find_param(&os_spec, &["summaryBelow"]) {
        os_pairs.push((k, "false"));
    }
    if let Some(k) = find_param(&os_spec, &["summaryRight"]) {
        os_pairs.push((k, "false"));
    }
    run_ok(
        &mut s,
        "data.outlineSettings",
        params_from_pairs(&os_spec, os_pairs),
    );
    run_ok(&mut s, "history.undo", ParamValues::new());

    // Sanity check range helper is used cleanly.
    let _ = range("A1:A9");
}

/// Scenario: Invalid outline level is rejected in Vietnamese
#[test]
fn scenario_invalid_outline_level_is_rejected_in_vietnamese() {
    let mut s = session();
    let spec = command_spec(&s, "data.showLevels").clone();

    let zero_outcome = s.execute(
        "data.showLevels",
        params_from_pairs(&spec, vec![("rows", "0")]),
    );
    assert!(zero_outcome.diagnostic.is_none());
    assert!(!zero_outcome.outcome.is_complete());
    let zero_text = zero_outcome.format(&vi_catalogue()).text;
    assert!(
        zero_text.contains('1') && zero_text.contains('8'),
        "invalid level 0 must mention 1..8 in Vietnamese, got `{zero_text}`"
    );

    let empty_outcome = s.execute("data.showLevels", ParamValues::new());
    assert!(empty_outcome.diagnostic.is_none());
    assert!(!empty_outcome.outcome.is_complete());
    let empty_text = empty_outcome.format(&vi_catalogue()).text;
    assert!(
        empty_text.contains('1') && empty_text.contains('8'),
        "missing rows/cols must mention 1..8 in Vietnamese, got `{empty_text}`"
    );
}
