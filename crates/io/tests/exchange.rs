#![cfg(test)]
use calamine::Reader;
use std::io::{Cursor, Write};
use vietcell_core::{
    addr::CellAddr,
    serial::DateSystem,
    style::*,
    value::{CellError, Value},
};
use vietcell_io::{Error, FileCell, FileSheet, FileWorkbook, SheetState, spreadsheet, text};

fn sample(system: DateSystem) -> FileWorkbook {
    let mut styles = StyleTable::default();
    let mut style = Style::default();
    style.font.bold = true;
    style.font.italic = true;
    style.fill = Fill::solid(Color::Rgb(0xffdd55));
    style.align.h = HAlign::Center;
    style.align.wrap = true;
    style.num_fmt = NumFmt::new("#,##0.00\" ₫\"");
    style.borders.bottom = BorderLine::thin();
    let id = styles.intern(style);
    let cells = [
        ("A1", Value::text("Tiếng Việt: Trường Nguyễn Du"), None),
        ("B2", Value::Number(12500.5), None),
        ("C3", Value::Error(CellError::DivisionByZero), None),
        ("D4", Value::Number(25001.0), Some("B2*2".to_owned())),
        ("E5", Value::Number(45000.25), None),
    ]
    .into_iter()
    .map(|(a, v, f)| FileCell {
        address: a.parse::<CellAddr>().unwrap(),
        value: v,
        formula: f,
        style: id,
        hyperlink: None,
    })
    .collect();
    FileWorkbook {
        sheets: vec![FileSheet {
            name: "Báo cáo".to_owned(),
            cells,
            state: SheetState::Visible,
            tab_colour: Some([22, 163, 74]),
        }],
        date_system: system,
        theme: Theme::default(),
        styles,
    }
}
#[test]
fn xlsx_is_deterministic_and_independent_reader_sees_values_formulas_styles_and_errors() {
    for system in [DateSystem::Y1900, DateSystem::Y1904] {
        let book = sample(system);
        let bytes = spreadsheet::write(&book).unwrap();
        assert_eq!(bytes, spreadsheet::write(&book).unwrap());
        let mut independent: calamine::Xlsx<_> = calamine::Xlsx::new(Cursor::new(&bytes)).unwrap();
        let values = independent.worksheet_range("Báo cáo").unwrap();
        assert_eq!(
            values.get_value((0, 0)),
            Some(&calamine::Data::String(
                "Tiếng Việt: Trường Nguyễn Du".to_owned()
            ))
        );
        assert_eq!(
            values.get_value((2, 2)),
            Some(&calamine::Data::Error(calamine::CellErrorType::Div0))
        );
        assert_eq!(
            independent
                .worksheet_formula("Báo cáo")
                .unwrap()
                .get_value((3, 3))
                .map(String::as_str),
            Some("B2*2")
        );
        let input = spreadsheet::read(&bytes).unwrap();
        assert_eq!(input.workbook.date_system, system);
        let sheet = input.workbook.sheets.first().unwrap();
        for cell in &book.sheets.first().unwrap().cells {
            let read = sheet
                .cells
                .iter()
                .find(|c| c.address == cell.address)
                .unwrap();
            assert_eq!(read.value, cell.value);
            assert_eq!(read.formula, cell.formula);
            let style = input.workbook.styles.get(read.style);
            assert!(style.font.bold);
            assert!(style.font.italic);
            assert!(style.align.wrap);
            assert_eq!(style.fill.fg, Color::Rgb(0xffdd55));
            assert_eq!(style.num_fmt.as_str(), "#,##0.00\" ₫\"");
        }
    }
}
#[test]
fn csv_preserves_vietnamese_quotes_newlines_numbers_and_inert_formula_text() {
    let input = "Tên;Ghi chú;Điểm\r\nNguyễn Vũ Huy;\"Dòng 1\nDòng \"\"hai\"\"\";8,75\r\n=SUM(A1:A3);@abc;12%";
    let (read, encoding, separator) =
        text::read(input.as_bytes(), &text::TextOptions::default()).unwrap();
    assert_eq!(encoding, text::Encoding::Utf8);
    assert_eq!(separator, b';');
    let sheet = read.workbook.sheets.first().unwrap();
    assert_eq!(
        sheet
            .cells
            .iter()
            .find(|c| c.address.to_string() == "C2")
            .unwrap()
            .value,
        Value::Number(8.75)
    );
    assert_eq!(
        sheet
            .cells
            .iter()
            .find(|c| c.address.to_string() == "A3")
            .unwrap()
            .value,
        Value::text("=SUM(A1:A3)")
    );
    assert!(sheet.cells.iter().all(|c| c.formula.is_none()));
    let encoded = text::write(sheet, b';', true).unwrap();
    let (back, _, _) = text::read(&encoded, &text::TextOptions::default()).unwrap();
    assert_eq!(
        back.workbook
            .sheets
            .first()
            .unwrap()
            .cells
            .iter()
            .map(|c| (&c.address, &c.value))
            .collect::<Vec<_>>(),
        sheet
            .cells
            .iter()
            .map(|c| (&c.address, &c.value))
            .collect::<Vec<_>>()
    );
    let utf16: Vec<u8> = [0xff, 0xfe]
        .into_iter()
        .chain(input.encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    assert_eq!(
        text::decode(&utf16, text::Encoding::Auto).unwrap(),
        (input.to_owned(), text::Encoding::Utf16Le)
    );
    assert!(text::read(b"\"unterminated", &Default::default()).is_err());
}
fn package(xml: &str) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    writer
        .start_file(
            "xl/worksheets/sheet1.xml",
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
    writer.write_all(xml.as_bytes()).unwrap();
    writer.finish().unwrap().into_inner()
}
#[test]
fn package_rejects_entities_deep_xml_and_sparse_rectangles_before_reader_allocation() {
    assert!(matches!(
        vietcell_io::package::inspect(&package(
            "<!DOCTYPE worksheet [<!ENTITY x 'bad'>]><worksheet/>"
        )),
        Err(Error::Unsupported(_))
    ));
    let deep = format!("{}{}", "<x>".repeat(129), "</x>".repeat(129));
    assert!(matches!(
        vietcell_io::package::inspect(&package(&deep)),
        Err(Error::Limit(_))
    ));
    assert!(matches!(
        vietcell_io::package::inspect(&package(
            "<worksheet><c r=\"A1\"/><c r=\"XFD1048576\"/></worksheet>"
        )),
        Err(Error::Limit(_))
    ));
    assert!(matches!(
        vietcell_io::package::inspect(b"broken"),
        Err(Error::Corrupt(_))
    ));
    assert!(matches!(
        vietcell_io::package::inspect(&package("<worksheet>")),
        Err(Error::Corrupt(_))
    ));
}

#[test]
fn delimited_line_limit_counts_utf8_bytes_before_creating_cells() {
    let content = std::iter::repeat_n("ế".repeat(1000), 1500)
        .collect::<Vec<_>>()
        .join(";");
    assert!(matches!(
        text::read(content.as_bytes(), &Default::default()),
        Err(Error::Limit("4 MiB delimited line"))
    ));
}

#[test]
fn hyperlinks_do_not_convert_numeric_boolean_error_or_formula_cells_to_text() {
    let mut book = sample(DateSystem::Y1900);
    book.sheets
        .first_mut()
        .unwrap()
        .cells
        .last_mut()
        .unwrap()
        .value = Value::Logical(true);
    for sheet in &mut book.sheets {
        for cell in &mut sheet.cells {
            cell.hyperlink = Some("https://vietcell.example".to_owned());
        }
    }
    let bytes = spreadsheet::write(&book).unwrap();
    let read = spreadsheet::read(&bytes).unwrap();
    for original in book.sheets.first().unwrap().cells.iter() {
        let back = read
            .workbook
            .sheets
            .first()
            .unwrap()
            .cells
            .iter()
            .find(|c| c.address == original.address)
            .unwrap();
        assert_eq!(original.value, back.value);
        assert_eq!(original.formula, back.formula);
        assert_eq!(original.hyperlink, back.hyperlink);
    }
}
