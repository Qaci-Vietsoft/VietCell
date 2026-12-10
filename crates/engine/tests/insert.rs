#![cfg(test)]
use vietcell_core::value::Value;
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::Workbook;
fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}
#[test]
fn hyperlinks_survive_undo_sheet_copy_xlsx_exchange_and_removal() {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    s.execute("file.new", ParamValues::new());
    assert!(
        s.execute(
            "insert.hyperlink",
            ParamValues::new()
                .with(
                    "url",
                    ParamValue::Text("https://vietcell.example/bang-diem".to_owned())
                )
                .with("label", ParamValue::Text("Bảng điểm".to_owned()))
        )
        .outcome
        .is_complete()
    );
    let sheet = book(&s).sheets().first().unwrap();
    assert_eq!(sheet.hyperlinks.len(), 1);
    assert_eq!(
        sheet.cells.get("A1".parse().unwrap()).cached_value(),
        &Value::text("Bảng điểm")
    );
    let bytes =
        vietcell_io::spreadsheet::write(&cmd::file::export_book(book(&s), Default::default()))
            .unwrap();
    let imported = vietcell_io::spreadsheet::read(&bytes).unwrap();
    assert_eq!(
        imported
            .workbook
            .sheets
            .first()
            .unwrap()
            .cells
            .first()
            .unwrap()
            .hyperlink
            .as_deref(),
        Some("https://vietcell.example/bang-diem")
    );
    s.execute("history.undo", ParamValues::new());
    assert!(book(&s).sheets().first().unwrap().hyperlinks.is_empty());
    s.execute("history.redo", ParamValues::new());
    assert!(
        s.execute(
            "sheet.copy",
            ParamValues::new()
                .with("sheet", ParamValue::Text("Trang 1".to_owned()))
                .with("name", ParamValue::Text("Bản sao".to_owned()))
        )
        .outcome
        .is_complete()
    );
    assert_eq!(book(&s).sheets().last().unwrap().hyperlinks.len(), 1);
    s.execute("insert.removeHyperlink", ParamValues::new());
    assert!(book(&s).sheets().last().unwrap().hyperlinks.is_empty());
    assert_eq!(book(&s).sheets().first().unwrap().hyperlinks.len(), 1);
}

#[test]
fn attaching_a_link_without_a_caption_keeps_numeric_cell_type() {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    s.execute("file.new", ParamValues::new());
    s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("text", ParamValue::Text("8,75".to_owned())),
    );
    assert!(
        s.execute(
            "insert.hyperlink",
            ParamValues::new().with(
                "url",
                ParamValue::Text("https://vietcell.example".to_owned())
            )
        )
        .outcome
        .is_complete()
    );
    assert_eq!(
        book(&s)
            .sheets()
            .first()
            .unwrap()
            .cells
            .get("A1".parse().unwrap())
            .cached_value(),
        &Value::Number(8.75)
    );
}
