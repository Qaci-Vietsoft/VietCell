#![cfg(test)]
use vietcell_core::value::Value;
use vietcell_engine::cmd::axis_format::MAX_COLUMN_SIZE;
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::{
    Workbook,
    lines::{Hidden, MAX_ROW_HEIGHT},
};
fn run(s: &mut Session, id: &str, p: ParamValues) {
    let o = s.execute(id, p);
    assert!(o.outcome.is_complete(), "{o:?}");
}
fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    run(&mut s, "file.new", ParamValues::new());
    run(
        &mut s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("text", ParamValue::Text("8,75".into())),
    );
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
fn parameters(range: &str, size: &str) -> ParamValues {
    ParamValues::new()
        .with("range", ParamValue::Text(range.into()))
        .with("size", ParamValue::Text(size.into()))
}

#[test]
fn overlapping_row_ranges_use_locale_sizes_and_undo_together_without_changing_cells() {
    let mut s = session();
    let before = s.active_document().unwrap().content_snapshot();
    run(&mut s, "row.format", parameters("2:4,3:5,9:9", "31,5"));
    let sheet = book(&s).sheets().first().unwrap();
    for row in [2, 3, 4, 5, 9] {
        assert_eq!(sheet.lines.rows.get(row).size, Some(31.5));
    }
    assert_eq!(sheet.lines.rows.get(6).size, None);
    assert_eq!(
        sheet.cells.get("A1".parse().unwrap()).cached_value(),
        &Value::Number(8.75)
    );
    run(&mut s, "history.undo", ParamValues::new());
    assert!(before.same_content(s.active_document().unwrap().content()));
}

#[test]
fn zero_hides_without_losing_column_width_and_explicit_show_and_reset_are_undoable() {
    let mut s = session();
    run(&mut s, "column.format", parameters("B:D", "120,5"));
    run(&mut s, "column.format", parameters("C:C", "0"));
    assert_eq!(
        book(&s).sheets()[0].lines.cols.get(3).hidden,
        Hidden::ByHand
    );
    assert_eq!(book(&s).sheets()[0].lines.cols.get(3).size, Some(121.0));
    run(
        &mut s,
        "column.format",
        parameters("C:C", "").with("visibility", ParamValue::Choice("visible".into())),
    );
    assert!(!book(&s).sheets()[0].lines.cols.is_hidden(3));
    assert_eq!(book(&s).sheets()[0].lines.col_width(3), 121.0);
    run(
        &mut s,
        "column.format",
        parameters("B:D", "").with("resetSize", ParamValue::Logical(true)),
    );
    assert_eq!(book(&s).sheets()[0].lines.cols.get(3).size, None);
    run(&mut s, "history.undo", ParamValues::new());
    assert_eq!(book(&s).sheets()[0].lines.cols.get(3).size, Some(121.0));
}

#[test]
fn invalid_conflicting_and_oversized_requests_leave_all_metadata_and_values_untouched() {
    let mut s = session();
    let before = s.active_document().unwrap().content_snapshot();
    let mut requests = vec![
        parameters("2:5", "1.2.3"),
        parameters("2:5", "-1"),
        parameters("2:5", "0,5"),
        parameters("2:5", "NaN"),
        parameters("2:5", "547"),
        parameters("A:A", "12"),
        parameters("XFE1", "12"),
        parameters("", ""),
    ];
    requests.push(parameters("2:5", "12").with("resetSize", ParamValue::Logical(true)));
    requests.push(parameters("2:5", "0").with("visibility", ParamValue::Choice("visible".into())));
    requests.push(parameters(&vec!["1:1"; 1025].join(","), "12"));
    for p in requests {
        let o = s.execute("row.format", p);
        assert!(!o.outcome.is_complete(), "{o:?}");
        assert!(before.same_content(s.active_document().unwrap().content()));
    }
}

#[test]
fn english_locale_and_the_last_grid_column_use_the_same_validation_contract() {
    let mut s = session();
    run(
        &mut s,
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text("en-US".into())),
    );
    run(&mut s, "column.format", parameters("XFD:XFD", "120.5"));
    assert_eq!(book(&s).sheets()[0].lines.cols.get(16384).size, Some(121.0));
    assert!(
        !s.execute("column.format", parameters("XFD:XFD", "1786"))
            .outcome
            .is_complete()
    );
}

#[test]
fn omitted_ranges_follow_the_selected_rows_and_preserve_the_selection() {
    let mut s = session();
    run(
        &mut s,
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A3".parse().unwrap()))
            .with("range", ParamValue::Text("A2:D4".into())),
    );
    let selected = s.active_document().unwrap().selection().clone();
    run(&mut s, "row.format", parameters("", "42"));
    assert_eq!(s.active_document().unwrap().selection(), &selected);
    for row in 2..=4 {
        assert_eq!(book(&s).sheets()[0].lines.rows.get(row).size, Some(42.0));
    }
    assert_eq!(book(&s).sheets()[0].lines.rows.get(1).size, None);
}

#[test]
fn axis_formatting_limits_match_the_documented_contract() {
    let docs = include_str!("../../../docs/axis-formatting.md");
    for (name, value) in [
        (
            "MAX_FORMATTED_LINES",
            cmd::axis_format::MAX_FORMATTED_LINES.to_string(),
        ),
        ("MIN_LINE_SIZE", cmd::axis_format::MIN_LINE_SIZE.to_string()),
        ("MAX_ROW_HEIGHT", MAX_ROW_HEIGHT.to_string()),
        ("MAX_COLUMN_SIZE", MAX_COLUMN_SIZE.to_string()),
    ] {
        assert!(docs.contains(&format!("{name} = {value}")), "{name}");
    }
}
