#![cfg(test)]
//! Data validation, the sheet view and outlines at the file-model level: what the XLSX writer
//! emits, that the reader gets the same file model back, and that two saves match byte for
//! byte. The command-level scenarios live in the engine's scenario tests.
use std::io::{Cursor, Read};
use vietcell_core::{addr::CellAddr, style::*, value::Value};
use vietcell_io::{
    FileCell, FileErrorStyle, FileLayout, FileLine, FileOutline, FileOutlineLine, FileSheet,
    FileSheetView, FileValidation, FileValidationRule, FileWorkbook, SheetState, WarningKind,
    spreadsheet,
};

fn rule(range: &str, rule: FileValidationRule) -> FileValidation {
    FileValidation {
        ranges: range.split(' ').map(|r| r.parse().unwrap()).collect(),
        rule,
        error_style: FileErrorStyle::Stop,
        error_title: String::new(),
        error_message: String::new(),
        show_input: false,
        input_title: String::new(),
        input_message: String::new(),
        show_dropdown: true,
    }
}

fn line(index: u32, level: u8, collapsed: bool) -> FileOutlineLine {
    FileOutlineLine {
        index,
        level,
        collapsed,
    }
}

fn book(layout: FileLayout) -> FileWorkbook {
    FileWorkbook {
        names: Vec::new(),
        manual_calculation: false,
        sheets: vec![
            FileSheet {
                layout,
                notes: Default::default(),
                name: "Dữ liệu".to_owned(),
                cells: vec![FileCell {
                    address: "A1".parse::<CellAddr>().unwrap(),
                    value: Value::text("Tiêu đề"),
                    formula: None,
                    array_range: None,
                    style: StyleId::DEFAULT,
                    hyperlink: None,
                }],
                state: SheetState::Visible,
                tab_colour: None,
            },
            FileSheet {
                layout: FileLayout::default(),
                notes: Default::default(),
                name: "Phụ".to_owned(),
                cells: Vec::new(),
                state: SheetState::Visible,
                tab_colour: None,
            },
        ],
        date_system: Default::default(),
        theme: Theme::default(),
        styles: StyleTable::default(),
    }
}

fn settings_layout() -> FileLayout {
    let mut list = rule(
        "B2:B10 D2",
        FileValidationRule::List(vec!["Có".into(), "Không \"hẳn\"".into()]),
    );
    list.error_title = "Sai".into();
    list.error_message = "Chọn trong danh sách".into();
    list.show_input = true;
    list.input_title = "Gợi ý".into();
    list.input_message = "Có hoặc Không".into();
    list.show_dropdown = false;
    let mut date = rule(
        "C2:C10",
        FileValidationRule::Date {
            min: Some(46023.0),
            max: Some(46387.0),
        },
    );
    date.error_style = FileErrorStyle::Warning;
    let mut custom = rule("F2:F10", FileValidationRule::Custom("A2>0".into()));
    custom.error_style = FileErrorStyle::Information;
    FileLayout {
        // Column F has a stored width; C:D carry the column group around it.
        columns: vec![FileLine {
            index: 6,
            size: Some(120.0),
            hidden: false,
        }],
        rows: (4..=6)
            .map(|index| FileLine {
                index,
                size: None,
                hidden: true,
            })
            .collect(),
        validations: vec![
            list,
            date,
            rule(
                "E2:E10",
                FileValidationRule::TextLength {
                    min: Some(2),
                    max: None,
                },
            ),
            rule(
                "G2:G10",
                FileValidationRule::Range("H1:H3".parse().unwrap()),
            ),
            rule(
                "I2",
                FileValidationRule::Decimal {
                    min: None,
                    max: None,
                },
            ),
            custom,
        ],
        view: FileSheetView {
            frozen_rows: 2,
            frozen_cols: 1,
            zoom: 85,
            gridlines: false,
            headings: false,
        },
        outline: FileOutline {
            // Rows 3..8 at level 1 with 4..6 nested and collapsed; summaries above.
            rows: vec![
                line(3, 1, true),
                line(4, 2, false),
                line(5, 2, false),
                line(6, 2, false),
                line(7, 1, false),
                line(8, 1, false),
            ],
            columns: vec![line(3, 1, false), line(4, 2, false), line(5, 0, true)],
            summary_below: false,
            summary_right: true,
        },
        ..FileLayout::default()
    }
}

fn sheet_xml(bytes: &[u8], part: &str) -> String {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut text = String::new();
    zip.by_name(part)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    text
}

#[test]
fn settings_are_written_in_the_standard_form_and_read_back() {
    let book = book(settings_layout());
    let (bytes, losses) = spreadsheet::write_reporting(&book).unwrap();
    assert!(losses.is_empty(), "{losses:?}");
    assert_eq!(bytes, spreadsheet::write(&book).unwrap(), "two saves match");

    let xml = sheet_xml(&bytes, "xl/worksheets/sheet1.xml");
    for expected in [
        r#"showRowColHeaders="0""#,
        r#"showGridLines="0""#,
        r#"zoomScale="85""#,
        r#"xSplit="1" ySplit="2""#,
        r#"state="frozen""#,
        r#"<outlinePr summaryBelow="0"/>"#,
        r#"outlineLevelRow="2""#,
        r#"outlineLevelCol="2""#,
        r#"<dataValidations count="6">"#,
        r#"showDropDown="1""#,
        r#"<formula1>&quot;Có,Không &quot;&quot;hẳn&quot;&quot;&quot;</formula1>"#,
        r#"<formula1>46023</formula1><formula2>46387</formula2>"#,
        r#"<formula1>$H$1:$H$3</formula1>"#,
        r#"<formula1>A2&gt;0</formula1>"#,
    ] {
        assert!(xml.contains(expected), "missing {expected} in {xml}");
    }
    // The schema orders validation after conditional formatting and before the page margins.
    let validations = xml.find("<dataValidations").unwrap();
    assert!(validations < xml.find("<pageMargins").unwrap());
    assert!(validations > xml.find("</sheetData>").unwrap());
    let other = sheet_xml(&bytes, "xl/worksheets/sheet2.xml");
    for absent in [
        "dataValidations",
        "showRowColHeaders",
        "<pane",
        "outlineLevel",
    ] {
        assert!(
            !other.contains(absent),
            "{absent} leaked into sheet 2: {other}"
        );
    }

    let read = spreadsheet::read(&bytes).unwrap();
    assert!(
        !read
            .warnings
            .iter()
            .any(|w| w.kind == WarningKind::Unreadable),
        "{:?}",
        read.warnings
    );
    let back = &read.workbook.sheets[0].layout;
    let expected = settings_layout();
    assert_eq!(back.validations, expected.validations);
    assert_eq!(back.view, expected.view);
    assert_eq!(back.outline, expected.outline);
    assert_eq!(
        back.columns
            .iter()
            .filter(|c| c.size.is_some())
            .map(|c| c.index)
            .collect::<Vec<_>>(),
        vec![6],
        "the column group adds no stored widths"
    );
    let second = &read.workbook.sheets[1].layout;
    assert_eq!(second.view, FileSheetView::default());
    assert!(second.validations.is_empty() && second.outline == FileOutline::default());
}

#[test]
fn a_rule_the_format_cannot_hold_is_reported_on_save() {
    let layout = FileLayout {
        validations: vec![rule(
            "A1:A3",
            FileValidationRule::List(vec!["1,5".into(), "2".into()]),
        )],
        ..FileLayout::default()
    };
    let (bytes, losses) = spreadsheet::write_reporting(&book(layout)).unwrap();
    assert_eq!(losses.len(), 1, "{losses:?}");
    assert_eq!(losses[0].kind, WarningKind::Loss);
    assert_eq!(losses[0].location, "Dữ liệu!A1:A3");
    assert!(!sheet_xml(&bytes, "xl/worksheets/sheet1.xml").contains("dataValidation"));
}

#[test]
fn rule_ranges_are_written_without_anchors() {
    let layout = FileLayout {
        validations: vec![rule(
            "$B$2:$B$10",
            FileValidationRule::Whole {
                min: Some(1.0),
                max: Some(10.0),
            },
        )],
        ..FileLayout::default()
    };
    let bytes = spreadsheet::write(&book(layout)).unwrap();
    assert!(sheet_xml(&bytes, "xl/worksheets/sheet1.xml").contains(r#"sqref="B2:B10""#));
    let read = spreadsheet::read(&bytes).unwrap();
    assert_eq!(
        read.workbook.sheets[0].layout.validations[0].ranges,
        vec!["B2:B10".parse().unwrap()]
    );
}
