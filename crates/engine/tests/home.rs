#![cfg(test)]
use vietcell_core::{style::*, value::Value};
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
    let start = range.split(':').next().unwrap();
    assert!(
        s.execute(
            "selection.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell(start.parse().unwrap()))
                .with("range", ParamValue::Text(range.to_owned()))
        )
        .outcome
        .is_complete()
    );
}
fn book(s: &Session) -> &Workbook {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
}
#[test]
fn formats_apply_to_whole_range_undo_atomically_and_survive_xlsx_exchange() {
    let mut s = session();
    select(&mut s, "A1:C3");
    for command in [
        "home.bold",
        "home.italic",
        "home.underline",
        "home.alignCenter",
        "home.wrapText",
        "home.borders",
        "home.currency",
    ] {
        assert!(s.execute(command, ParamValues::new()).outcome.is_complete());
    }
    assert!(
        s.execute(
            "home.fillColor",
            ParamValues::new().with("colour", ParamValue::Text("FFDD55".to_owned()))
        )
        .outcome
        .is_complete()
    );
    let b = book(&s);
    assert_eq!(b.sheets().first().unwrap().cells.len(), 9);
    for (_, cell) in b.sheets().first().unwrap().cells.iter() {
        let style = b.styles.get(cell.style);
        assert!(style.font.bold && style.font.italic && style.align.wrap);
        assert_eq!(style.align.h, HAlign::Center);
        assert_eq!(style.fill.fg, Color::Rgb(0xffdd55));
        assert_eq!(style.num_fmt.as_str(), "#,##0\" ₫\"");
    }
    assert!(
        s.execute("history.undo", ParamValues::new())
            .outcome
            .is_complete()
    );
    let b = book(&s);
    assert!(
        b.sheets()
            .first()
            .unwrap()
            .cells
            .iter()
            .all(|(_, c)| b.styles.get(c.style).fill == Fill::default())
    );
    assert!(
        s.execute("history.redo", ParamValues::new())
            .outcome
            .is_complete()
    );
    let data = cmd::file::export_book(book(&s), Default::default());
    let bytes = vietcell_io::spreadsheet::write(&data).unwrap();
    let back = vietcell_io::spreadsheet::read(&bytes).unwrap();
    assert!(
        back.workbook
            .sheets
            .first()
            .unwrap()
            .cells
            .iter()
            .all(|c| back.workbook.styles.get(c.style).font.bold)
    );
}
#[test]
fn fill_down_copies_values_and_styles_and_clear_keeps_formatting() {
    let mut s = session();
    s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell("A1".parse().unwrap()))
            .with("text", ParamValue::Text("8,75".to_owned())),
    );
    s.execute("home.percent", ParamValues::new());
    select(&mut s, "A1:A4");
    assert!(
        s.execute("home.fillDown", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert!(
        book(&s)
            .sheets()
            .first()
            .unwrap()
            .cells
            .iter()
            .all(|(_, c)| c.cached_value() == &Value::Number(8.75))
    );
    assert!(
        s.execute("home.clear", ParamValues::new())
            .outcome
            .is_complete()
    );
    let b = book(&s);
    assert!(
        b.sheets()
            .first()
            .unwrap()
            .cells
            .iter()
            .all(|(_, c)| c.cached_value() == &Value::Blank
                && b.styles.get(c.style).num_fmt.as_str() == "0.00%")
    );
}
#[test]
fn excessive_range_and_invalid_font_size_are_atomic_failures() {
    let mut s = session();
    select(&mut s, "A1:XFD1048576");
    let before = book(&s).clone();
    assert!(
        !s.execute("home.bold", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(book(&s), &before);
    select(&mut s, "A1");
    assert!(
        !s.execute(
            "home.fontSize",
            ParamValues::new().with("size", ParamValue::Number(0.0))
        )
        .outcome
        .is_complete()
    );
    assert_eq!(book(&s), &before);
}

#[test]
fn vietnamese_date_time_and_percent_entry_apply_display_formats_without_losing_font() {
    let mut s = session();
    s.execute("home.bold", ParamValues::new());
    for (text, code) in [
        ("10/12/2026", "dd/mm/yyyy"),
        ("12:30", "hh:mm:ss"),
        ("12%", "0.00%"),
    ] {
        assert!(
            s.execute(
                "cell.set",
                ParamValues::new()
                    .with("cell", ParamValue::Cell("A1".parse().unwrap()))
                    .with("text", ParamValue::Text(text.to_owned()))
            )
            .outcome
            .is_complete()
        );
        let b = book(&s);
        let style = b.styles.get(
            b.sheets()
                .first()
                .unwrap()
                .cells
                .get("A1".parse().unwrap())
                .style,
        );
        assert_eq!(style.num_fmt.as_str(), code);
        assert!(style.font.bold);
    }
}
#[test]
fn invalid_number_format_does_not_change_style_or_history() {
    let mut s = session();
    select(&mut s, "A1:B2");
    let before = book(&s).clone();
    let undo = s.active_document().unwrap().history().undo_len();
    for code in ["[Mauve]0.0", "0;0;0;@;0", &"0".repeat(256)] {
        let params = ParamValues::new().with("code", ParamValue::Text(code.to_owned()));
        assert!(!s.execute("home.numberFormat", params).outcome.is_complete());
    }
    assert_eq!(book(&s), &before);
    assert_eq!(s.active_document().unwrap().history().undo_len(), undo);
}
#[test]
fn text_formatted_cells_preserve_identifiers_dates_and_formula_like_input() {
    let mut s = session();
    s.execute(
        "file.fromTemplate",
        ParamValues::new().with("template", ParamValue::Choice("classList".into())),
    );
    for input in [
        "00123",
        "0123456789",
        "10/12/2026",
        "=1+2",
        "TRUE",
        "'00123",
        "",
    ] {
        assert!(
            s.execute(
                "cell.set",
                ParamValues::new()
                    .with("cell", ParamValue::Cell("B2".parse().unwrap()))
                    .with("text", ParamValue::Text(input.into()))
            )
            .outcome
            .is_complete()
        );
        let value = book(&s).sheets()[0]
            .cells
            .get("B2".parse().unwrap())
            .cached_value();
        let expected = if input.is_empty() {
            Value::Blank
        } else {
            Value::text(input.strip_prefix('\'').unwrap_or(input))
        };
        assert_eq!(value, &expected);
        let file = cmd::file::export_book(book(&s), Default::default());
        let read = vietcell_io::spreadsheet::read(&vietcell_io::spreadsheet::write(&file).unwrap())
            .unwrap();
        let back = read.workbook.sheets[0]
            .cells
            .iter()
            .find(|c| c.address == "B2".parse().unwrap())
            .unwrap();
        assert_eq!(back.value, expected);
        assert!(back.formula.is_none());
    }
    s.execute("history.undo", ParamValues::new());
    assert_eq!(
        book(&s).sheets()[0]
            .cells
            .get("B2".parse().unwrap())
            .cached_value(),
        &Value::text("00123")
    );
}
