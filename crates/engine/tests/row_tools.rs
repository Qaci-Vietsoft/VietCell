#![cfg(test)]
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::{Workbook, cells::CellContent, sheet::Sheet};
fn run(s: &mut Session, id: &str, params: ParamValues) {
    let out = s.execute(id, params);
    assert!(out.outcome.is_complete(), "{out:?}");
}
fn cell(a: &str) -> CellAddr {
    a.parse().unwrap()
}
fn sheet(s: &Session) -> &Sheet {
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
fn session(cells: &[(&str, &str)]) -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    run(&mut s, "file.new", ParamValues::new());
    for (a, text) in cells {
        run(
            &mut s,
            "cell.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell(cell(a)))
                .with("text", ParamValue::Text((*text).into())),
        );
    }
    s
}
fn select(s: &mut Session, a: &str) {
    run(
        s,
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell(a))),
    );
}
fn note(s: &mut Session, a: &str, text: &str) {
    select(s, a);
    run(
        s,
        "insert.note",
        ParamValues::new().with("text", ParamValue::Text(text.into())),
    );
}
fn link(s: &mut Session, a: &str, url: &str, text: &str) {
    select(s, a);
    run(
        s,
        "insert.hyperlink",
        ParamValues::new()
            .with("url", ParamValue::Text(url.into()))
            .with("label", ParamValue::Text(text.into())),
    );
}

#[test]
fn sorting_keeps_notes_links_and_relative_formulas_with_their_rows_and_undo_restores_them() {
    let mut s = session(&[
        ("A1", "Zebra"),
        ("A2", "An"),
        ("B1", "=LEN(A1)"),
        ("B2", "=LEN(A2)"),
    ]);
    note(&mut s, "A1", "Zebra note");
    note(&mut s, "D1", "outside block");
    link(&mut s, "C1", "https://one.example", "one");
    link(&mut s, "C2", "https://two.example", "two");
    let before = s.active_document().unwrap().content_snapshot();
    run(
        &mut s,
        "data.sort",
        ParamValues::new()
            .with("keys", ParamValue::Text("A:asc".into()))
            .with("range", ParamValue::Text("A1:C2".into())),
    );
    let sh = sheet(&s);
    assert_eq!(sh.notes.get(&cell("A2")).unwrap().text, "Zebra note");
    assert!(!sh.notes.contains_key(&cell("A1")));
    assert_eq!(sh.notes.get(&cell("D1")).unwrap().text, "outside block");
    assert_eq!(
        sh.hyperlinks.get(&cell("C1")).unwrap(),
        "https://two.example"
    );
    assert_eq!(
        sh.hyperlinks.get(&cell("C2")).unwrap(),
        "https://one.example"
    );
    assert!(
        matches!(&sh.cells.get(cell("B1")).content, CellContent::Formula { source, .. } if source=="LEN(A1)")
    );
    assert_eq!(sh.cells.get(cell("B1")).cached_value(), &Value::Number(2.0));
    assert_eq!(sh.cells.get(cell("B2")).cached_value(), &Value::Number(5.0));
    run(&mut s, "history.undo", ParamValues::new());
    assert!(before.same_content(s.active_document().unwrap().content()));
}

#[test]
fn deduplication_moves_survivor_annotations_and_removes_only_discarded_row_metadata() {
    let mut s = session(&[
        ("A1", "hoa"),
        ("A2", "HOA"),
        ("A3", "hoà"),
        ("B1", "=LEN(A1)"),
        ("B2", "=LEN(A2)"),
        ("B3", "=LEN(A3)"),
    ]);
    note(&mut s, "A1", "first");
    note(&mut s, "A2", "duplicate");
    note(&mut s, "A3", "survivor");
    note(&mut s, "C3", "outside");
    link(&mut s, "A3", "https://survivor.example", "hoà");
    let before = s.active_document().unwrap().content_snapshot();
    run(
        &mut s,
        "data.removeDuplicates",
        ParamValues::new()
            .with("range", ParamValue::Text("A1:B3".into()))
            .with("columns", ParamValue::Text("A".into())),
    );
    let sh = sheet(&s);
    assert_eq!(sh.notes.get(&cell("A1")).unwrap().text, "first");
    assert_eq!(sh.notes.get(&cell("A2")).unwrap().text, "survivor");
    assert!(!sh.notes.contains_key(&cell("A3")));
    assert_eq!(sh.notes.get(&cell("C3")).unwrap().text, "outside");
    assert_eq!(
        sh.hyperlinks.get(&cell("A2")).unwrap(),
        "https://survivor.example"
    );
    assert!(!sh.hyperlinks.contains_key(&cell("A3")));
    assert!(
        matches!(&sh.cells.get(cell("B2")).content, CellContent::Formula { source, .. } if source=="LEN(A2)")
    );
    run(&mut s, "history.undo", ParamValues::new());
    assert!(before.same_content(s.active_document().unwrap().content()));
}

#[test]
fn row_reordering_refuses_intersecting_array_results_without_changing_content() {
    let mut s = session(&[("A1", "=SEQUENCE(3)")]);
    let before = s.active_document().unwrap().content_snapshot();
    for id in ["data.sort", "data.removeDuplicates"] {
        let mut params = ParamValues::new().with("range", ParamValue::Text("A1:A3".into()));
        if id == "data.sort" {
            params = params.with("keys", ParamValue::Text("A:desc".into()));
        }
        let out = s.execute(id, params);
        assert!(matches!(out.outcome, cmd::Outcome::Unsupported { .. }));
        assert!(before.same_content(s.active_document().unwrap().content()));
    }
}
