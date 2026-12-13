#![cfg(test)]
use calamine::Reader;
use std::io::{Cursor, Read, Write};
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
        array_range: None,
        style: id,
        hyperlink: None,
    })
    .collect();
    FileWorkbook {
        names: Vec::new(),
        manual_calculation: false,
        sheets: vec![FileSheet {
            layout: Default::default(),
            notes: Default::default(),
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
fn names_preserve_scope_hidden_comments_and_xml_escaping() {
    let mut book = sample(DateSystem::Y1900);
    book.names = vec![
        vietcell_io::FileDefinedName {
            name: "Scores".into(),
            scope: None,
            formula: "'Báo cáo'!$B$2".into(),
            comment: "Điểm < 10 & tên có dấu".into(),
            hidden: false,
        },
        vietcell_io::FileDefinedName {
            name: "Caption".into(),
            scope: Some(0),
            formula: "\"A&B < C\"".into(),
            comment: String::new(),
            hidden: true,
        },
    ];
    let bytes = spreadsheet::write(&book).unwrap();
    let independent: calamine::Xlsx<_> = calamine::Xlsx::new(Cursor::new(&bytes)).unwrap();
    assert_eq!(independent.defined_names().len(), 2);
    let read = spreadsheet::read(&bytes).unwrap();
    assert_eq!(read.workbook.names, book.names);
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
        Err(Error::Limit("XML entity expansion 0"))
    ));
    let deep = format!("{}{}", "<x>".repeat(129), "</x>".repeat(129));
    assert!(matches!(
        vietcell_io::package::inspect(&package(&deep)),
        Err(Error::Limit(_))
    ));
    assert!(matches!(
        vietcell_io::package::inspect(&package(
            "<worksheet><sheetData><row><c r=\"A1\"/></row><row r=\"1048576\"><c r=\"XFD1048576\"/></row></sheetData></worksheet>"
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
fn clipboard_tsv_round_trips_quoted_cells_and_refuses_oversized_rectangles() {
    let rows = vec![
        vec!["00123".into(), "Họ\tTên\nLớp 12".into(), String::new()],
        vec!["\"VietCell\"".into(), String::new(), String::new()],
    ];
    let encoded = text::clipboard_text(&rows).unwrap();
    assert_eq!(text::clipboard_rows(&encoded).unwrap(), rows);
    assert!(text::clipboard_rows(&"x\t".repeat(100001)).is_err());
    assert!(text::clipboard_rows("x\0y").is_err());
    assert_eq!(
        text::clipboard_rows("A\r\n\r\nB\r\n").unwrap(),
        vec![vec!["A"], vec![""], vec!["B"]]
    );
    assert_eq!(
        text::clipboard_rows("\n\n").unwrap(),
        vec![vec![""], vec![""]]
    );
    assert_eq!(
        text::clipboard_rows("\"A\n\nB\"\n").unwrap(),
        vec![vec!["A\n\nB"]]
    );
}
#[test]
fn ods_import_reads_external_dates_repeats_and_formula_caches() {
    let bytes = craft_ods::testing::spreadsheet(r#"<table:table table:name="Điểm"><table:table-row><table:table-cell office:value-type="string"><text:p>0019</text:p></table:table-cell><table:table-cell office:value-type="date" office:date-value="2026-12-18"/><table:table-cell table:formula="of:=1+2" office:value-type="float" office:value="3" table:number-columns-repeated="2"/><table:table-cell table:formula="of:=1+2"/></table:table-row></table:table><table:table table:name="Lớp"><table:table-row><table:table-cell office:value-type="boolean" office:boolean-value="true"/></table:table-row></table:table>"#).unwrap();
    let read = vietcell_io::read_package(&bytes).unwrap();
    assert_eq!(read.format, "ods");
    assert_eq!(read.workbook.sheets.len(), 2);
    let [id, date, first, second, missing] = read.workbook.sheets[0].cells.as_slice() else {
        panic!("five imported cells expected");
    };
    assert_eq!(id.value, Value::text("0019"));
    assert_eq!(date.value, Value::Number(46374.0));
    assert_eq!(
        read.workbook.styles.get(date.style).num_fmt.as_str(),
        "dd/mm/yyyy"
    );
    assert_eq!(first.value, Value::Number(3.0));
    assert_eq!(second.value, Value::Number(3.0));
    assert!(second.formula.is_none());
    assert_eq!(missing.value, Value::Error(CellError::NotAvailable));
    assert_eq!(read.workbook.sheets[1].cells[0].value, Value::Logical(true));
    assert!(read.warnings.iter().any(|w| w.location == "Điểm"));
}
#[test]
fn ods_export_is_sparse_and_an_independent_reader_sees_typed_values() {
    let mut sheet = sample(DateSystem::Y1900).sheets.remove(0);
    let text = "  Họ & tên <Lớp>\t12\n =A1  ";
    sheet.cells[0].value = Value::text(text);
    sheet.cells[4].value = Value::Logical(true);
    let bytes = vietcell_io::ods::write_values(&sheet).unwrap();
    assert_eq!(bytes, vietcell_io::ods::write_values(&sheet).unwrap());
    let mut odb = calamine::Ods::new(Cursor::new(&bytes)).unwrap();
    let values = odb.worksheet_range("Báo cáo").unwrap();
    assert_eq!(
        values.get_value((0, 0)),
        Some(&calamine::Data::String(text.into()))
    );
    assert_eq!(
        values.get_value((1, 1)),
        Some(&calamine::Data::Float(12500.5))
    );
    assert_eq!(
        values.get_value((2, 2)),
        Some(&calamine::Data::String("#DIV/0!".into()))
    );
    assert_eq!(
        values.get_value((3, 3)),
        Some(&calamine::Data::Float(25001.0))
    );
    assert_eq!(values.get_value((4, 4)), Some(&calamine::Data::Bool(true)));
    sheet.cells.truncate(1);
    sheet.cells[0].address = "XFD1048576".parse().unwrap();
    let bytes = vietcell_io::ods::write_values(&sheet).unwrap();
    assert!(bytes.len() < 4000);
    let back = vietcell_io::read_package(&bytes).unwrap();
    assert_eq!(
        back.workbook.sheets[0].cells[0].address,
        sheet.cells[0].address
    );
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
#[test]
fn page_settings_print_names_axes_and_vietnamese_headers_survive_standard_xlsx() {
    use vietcell_core::{addr::RangeAddr, print::*};
    let mut book = sample(DateSystem::Y1900);
    let sh = book.sheets.first_mut().unwrap();
    let l = &mut sh.layout;
    l.default_row_height = 24.0;
    l.default_column_width = 110.0;
    l.rows = vec![
        vietcell_io::FileLine {
            index: 2,
            size: Some(40.0),
            hidden: false,
        },
        vietcell_io::FileLine {
            index: 4,
            size: None,
            hidden: true,
        },
    ];
    l.columns = vec![
        vietcell_io::FileLine {
            index: 2,
            size: Some(128.0),
            hidden: false,
        },
        vietcell_io::FileLine {
            index: 4,
            size: None,
            hidden: true,
        },
    ];
    let p = &mut l.print;
    p.orientation = Orientation::Landscape;
    p.paper = "A3".to_owned();
    p.scale_percent = 75;
    p.margins = [0.5, 0.6, 0.7, 0.8, 0.2, 0.3];
    p.areas = vec![
        "A1:B3".parse::<RangeAddr>().unwrap(),
        "C1:D2".parse().unwrap(),
    ];
    p.title_rows = Some((1, 2));
    p.title_columns = Some((1, 1));
    p.row_breaks = vec![3, 6];
    p.column_breaks = vec![3];
    p.header = [
        "Trường Nguyễn Du".to_owned(),
        "&A".to_owned(),
        "Lớp && Khối".to_owned(),
    ];
    p.footer = [String::new(), "&P / &N".to_owned(), "&D".to_owned()];
    p.gridlines = true;
    p.headings = true;
    p.black_and_white = true;
    p.draft = true;
    p.center_h = true;
    p.center_v = true;
    p.page_order = PageOrder::OverThenDown;
    p.first_page_number = 5;
    p.quality_dpi = 300;
    p.comments = PrintComments::End;
    p.errors = PrintErrors::Blank;
    let expected = l.clone();
    let bytes = spreadsheet::write(&book).unwrap();
    assert_eq!(bytes, spreadsheet::write(&book).unwrap());
    let read = spreadsheet::read(&bytes).unwrap();
    assert_eq!(read.workbook.sheets[0].layout, expected);
    assert_eq!(
        read.workbook.names, book.names,
        "print-only names must not leak into the user's name manager"
    );
    let mut broken = book.clone();
    broken.sheets[0].layout.rows[0].index = 0;
    assert!(spreadsheet::write(&broken).is_err());
}

#[test]
fn every_named_paper_including_the_complete_iso_a_series_survives_xlsx() {
    let mut book = sample(DateSystem::Y1900);
    for (name, _, _) in vietcell_core::paper::PAPERS {
        book.sheets[0].layout.print.paper = name.to_owned();
        let bytes = spreadsheet::write(&book).unwrap();
        let read = spreadsheet::read(&bytes).unwrap();
        assert_eq!(read.workbook.sheets[0].layout.print.paper, name, "{name}");
    }
    for index in 0..=10 {
        assert!(vietcell_core::paper::size_pt(&format!("A{index}")).is_some());
    }
}

fn strict_fixture(bytes: &[u8], prefix: bool) -> Vec<u8> {
    let mut input = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..input.len() {
        let mut entry = input.by_index(index).unwrap();
        let name = entry.name().unwrap().into_owned();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        if name.ends_with(".xml") || name.ends_with(".rels") {
            let mut xml = String::from_utf8(bytes)
                .unwrap()
                .replace(
                    "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
                    "http://purl.oclc.org/ooxml/spreadsheetml/main",
                )
                .replace(
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                    "http://purl.oclc.org/ooxml/officeDocument/relationships",
                )
                .replace(
                    "http://schemas.openxmlformats.org/drawingml/2006/main",
                    "http://purl.oclc.org/ooxml/drawingml/main",
                );
            if prefix && xml.contains("http://purl.oclc.org/ooxml/spreadsheetml/main") {
                let mut reader = quick_xml::Reader::from_str(&xml);
                let mut names = std::collections::BTreeSet::new();
                loop {
                    match reader.read_event().unwrap() {
                        quick_xml::events::Event::Start(tag)
                        | quick_xml::events::Event::Empty(tag) => {
                            if !tag.name().as_ref().contains(':') {
                                names.insert(tag.name().as_ref().to_owned());
                            }
                        }
                        quick_xml::events::Event::Eof => break,
                        _ => {}
                    }
                }
                for name in names {
                    xml = xml
                        .replace(&format!("<{name}"), &format!("<s:{name}"))
                        .replace(&format!("</{name}"), &format!("</s:{name}"));
                }
                xml = xml.replace(
                    "xmlns=\"http://purl.oclc.org/ooxml/spreadsheetml/main\"",
                    "xmlns:s=\"http://purl.oclc.org/ooxml/spreadsheetml/main\"",
                );
            }
            bytes = xml.into_bytes();
        }
        out.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        out.write_all(&bytes).unwrap();
    }
    out.finish().unwrap().into_inner()
}
#[test]
fn strict_and_transitional_forms_keep_vietnamese_cells_formulas_and_styles() {
    use vietcell_io::SpreadsheetForm;
    let mut book = sample(DateSystem::Y1904);
    book.names.push(vietcell_io::FileDefinedName {
        name: "Điểm".to_owned(),
        scope: None,
        formula: "'Báo cáo'!$B$2".to_owned(),
        comment: "Tên tiếng Việt".to_owned(),
        hidden: false,
    });
    let transitional = spreadsheet::write(&book).unwrap();
    let expected = spreadsheet::read(&transitional).unwrap();
    assert_eq!(expected.form, Some(SpreadsheetForm::Transitional));
    for prefix in [false, true] {
        let bytes = strict_fixture(&transitional, prefix);
        let read = spreadsheet::read(&bytes).unwrap();
        assert_eq!(read.form, Some(SpreadsheetForm::Strict));
        assert_eq!(read.workbook, expected.workbook);
        assert!(
            read.warnings
                .iter()
                .any(|w| w.detail_key == SpreadsheetForm::Strict.notice())
        );
        if prefix && let Ok(folder) = std::env::var("VIETCELL_CONFORMANCE_FIXTURES") {
            let folder = std::path::Path::new(&folder);
            std::fs::create_dir_all(folder).unwrap();
            std::fs::write(folder.join("strict.xlsx"), &bytes).unwrap();
            std::fs::write(folder.join("transitional.xlsx"), &transitional).unwrap();
        }
    }
}

#[test]
fn solid_and_patterned_fill_colors_keep_their_roles_across_repeated_saves() {
    for pattern in [PatternType::Solid, PatternType::DarkGrid] {
        let mut book = sample(DateSystem::Y1900);
        let style = Style {
            fill: Fill {
                pattern,
                fg: Color::Rgb(0xddcc55),
                bg: Color::Rgb(0x102030),
            },
            ..Default::default()
        };
        let id = book.styles.intern(style);
        book.sheets[0].cells[0].style = id;
        for _ in 0..3 {
            let read = spreadsheet::read(&spreadsheet::write(&book).unwrap()).unwrap();
            let cell = read.workbook.sheets[0]
                .cells
                .iter()
                .find(|c| c.address == "A1".parse().unwrap())
                .unwrap();
            assert_eq!(
                read.workbook.styles.get(cell.style).fill,
                Fill {
                    pattern,
                    fg: Color::Rgb(0xddcc55),
                    bg: Color::Rgb(0x102030)
                }
            );
            book = read.workbook;
        }
    }
}
