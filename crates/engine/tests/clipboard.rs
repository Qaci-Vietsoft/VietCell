#![cfg(test)]
use vietcell_core::value::Value;
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::Workbook;
fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    s.execute("file.new", ParamValues::new());
    s
}
fn select(s: &mut Session, range: &str) {
    assert!(
        s.execute(
            "selection.set",
            ParamValues::new()
                .with(
                    "cell",
                    ParamValue::Cell(range.split(':').next().unwrap().parse().unwrap())
                )
                .with("range", ParamValue::Text(range.into()))
        )
        .outcome
        .is_complete()
    );
}
fn paste(s: &mut Session, text: &str) {
    let outcome = s.execute(
        "edit.paste",
        ParamValues::new().with("text", ParamValue::Text(text.into())),
    );
    assert!(outcome.outcome.is_complete(), "{outcome:?}");
}
fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}
fn value(s: &Session, addr: &str) -> Value {
    book(s).sheets()[0]
        .cells
        .get(addr.parse().unwrap())
        .cached_value()
        .clone()
}
#[test]
fn external_tsv_preserves_identifiers_blank_fields_and_inert_formulas_in_one_undo_step() {
    let mut s = session();
    paste(
        &mut s,
        "00123\t8,75\t=1+2\r\nTRUE\t\t\"Họ\tTên\nLớp 12\"\r\n",
    );
    assert_eq!(value(&s, "A1"), Value::text("00123"));
    assert_eq!(value(&s, "B1"), Value::Number(8.75));
    assert_eq!(value(&s, "C1"), Value::text("=1+2"));
    assert_eq!(value(&s, "A2"), Value::Logical(true));
    assert_eq!(value(&s, "B2"), Value::Blank);
    assert_eq!(value(&s, "C2"), Value::text("Họ\tTên\nLớp 12"));
    s.execute("history.undo", ParamValues::new());
    assert_eq!(book(&s).sheets()[0].cells.iter().count(), 0);
    s.execute("history.redo", ParamValues::new());
    assert_eq!(value(&s, "B1"), Value::Number(8.75));
}
#[test]
fn overlapping_internal_copy_keeps_snapshot_styles_and_rebases_hyperlinks() {
    let mut s = session();
    paste(&mut s, "1\t2\t3");
    select(&mut s, "A1");
    s.execute("home.bold", ParamValues::new());
    s.execute(
        "insert.hyperlink",
        ParamValues::new().with("url", ParamValue::Text("https://vietcell.example".into())),
    );
    select(&mut s, "A1:C1");
    let undo = s.active_document().unwrap().history().undo_len();
    assert!(
        s.execute("edit.copy", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(s.active_document().unwrap().history().undo_len(), undo);
    select(&mut s, "B1");
    assert!(
        s.execute("edit.paste", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s, "B1"), Value::Number(1.0));
    assert_eq!(value(&s, "C1"), Value::Number(2.0));
    assert_eq!(value(&s, "D1"), Value::Number(3.0));
    let b = book(&s);
    let cell = b.sheets()[0].cells.get("B1".parse().unwrap());
    assert!(b.styles.get(cell.style).font.bold);
    assert_eq!(
        cell.attributes.as_ref().unwrap().hyperlink,
        Some((1 << 16) | 2)
    );
    assert_eq!(
        b.sheets()[0]
            .hyperlinks
            .get(&"B1".parse().unwrap())
            .unwrap(),
        "https://vietcell.example"
    );
    let read = vietcell_io::spreadsheet::read(
        &vietcell_io::spreadsheet::write(&cmd::file::export_book(b, Default::default())).unwrap(),
    )
    .unwrap();
    assert_eq!(
        read.workbook.sheets[0]
            .cells
            .iter()
            .find(|c| c.address == "B1".parse().unwrap())
            .unwrap()
            .hyperlink
            .as_deref(),
        Some("https://vietcell.example")
    );
}
#[test]
fn cut_leaves_the_source_until_paste_moves_it_and_undo_restores_it() {
    let mut s = session();
    paste(&mut s, "Tiếng Việt\t0123456789");
    select(&mut s, "A1:B1");
    assert!(
        s.execute("edit.cut", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s, "A1"), Value::text("Tiếng Việt"));
    assert!(s.clipboard().unwrap().text().contains("Tiếng Việt"));
    select(&mut s, "D1");
    assert!(
        s.execute("edit.paste", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s, "D1"), Value::text("Tiếng Việt"));
    assert_eq!(value(&s, "E1"), Value::text("0123456789"));
    assert_eq!(value(&s, "A1"), Value::Blank);
    s.execute("history.undo", ParamValues::new());
    assert_eq!(value(&s, "A1"), Value::text("Tiếng Việt"));
    assert_eq!(value(&s, "D1"), Value::Blank);
}
#[test]
fn refused_clipboard_operations_preserve_workbook_history_and_the_previous_copy() {
    let mut s = session();
    paste(&mut s, "1\t2");
    select(&mut s, "A1:B1");
    s.execute("edit.copy", ParamValues::new());
    let copied = s.clipboard().unwrap().text().to_owned();
    let before = book(&s).clone();
    let undo = s.active_document().unwrap().history().undo_len();
    select(&mut s, "XFD1048576");
    assert!(
        !s.execute("edit.paste", ParamValues::new())
            .outcome
            .is_complete()
    );
    select(&mut s, "A1:XFD1048576");
    assert!(
        !s.execute("edit.cut", ParamValues::new())
            .outcome
            .is_complete()
    );
    select(&mut s, "A1");
    assert!(
        !s.execute(
            "edit.paste",
            ParamValues::new().with("text", ParamValue::Text("\"unclosed".into()))
        )
        .outcome
        .is_complete()
    );
    assert_eq!(book(&s), &before);
    assert_eq!(s.active_document().unwrap().history().undo_len(), undo);
    assert_eq!(s.clipboard().unwrap().text(), copied);
}
#[test]
fn copying_between_workbooks_remaps_styles_and_text_columns_override_inference() {
    let mut s = session();
    paste(&mut s, "8,75");
    s.execute("home.bold", ParamValues::new());
    s.execute("edit.copy", ParamValues::new());
    s.execute("file.new", ParamValues::new());
    assert!(
        s.execute("edit.paste", ParamValues::new())
            .outcome
            .is_complete()
    );
    let b = book(&s);
    assert!(
        b.styles
            .get(b.sheets()[0].cells.get("A1".parse().unwrap()).style)
            .font
            .bold
    );
    s.execute(
        "home.numberFormat",
        ParamValues::new().with("code", ParamValue::Text("@".into())),
    );
    paste(&mut s, "10/12/2026");
    assert_eq!(value(&s, "A1"), Value::text("10/12/2026"));
}
#[test]
fn formula_copy_preserves_formula_and_cut_preserves_the_source() {
    let mut s = session();
    paste(&mut s, "2");
    let mut file = cmd::file::export_book(book(&s), Default::default());
    file.sheets[0].cells[0].formula = Some("1+1".into());
    let bytes = vietcell_io::spreadsheet::write(&file).unwrap();
    let path = std::env::temp_dir().join(format!(
        "vietcell-clipboard-{}-{}.xlsx",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::write(&path, bytes).unwrap();
    let opened = s.execute(
        "file.open",
        ParamValues::new().with("path", ParamValue::Text(path.display().to_string())),
    );
    std::fs::remove_file(path).unwrap();
    assert!(opened.outcome.is_complete());
    let copied = s.execute("edit.copy", ParamValues::new()).outcome;
    assert!(copied.is_complete());
    let before = book(&s).clone();
    assert!(
        s.execute("edit.cut", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(book(&s), &before);
    s.execute("edit.copy", ParamValues::new());
    select(&mut s, "B1");
    assert!(
        s.execute("edit.paste", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s, "B1"), Value::Number(2.0));
    assert!(matches!(
        book(&s).sheets()[0]
            .cells
            .get("B1".parse().unwrap())
            .content,
        vietcell_model::cells::CellContent::Formula { .. }
    ));
}
