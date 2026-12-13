#![cfg(test)]
//! Binary fixtures adapted from GridCraft's original xlsb_tests.rs, MIT.
//! Copyright (c) 2026 ArtCraft Team and the GridCraft contributors.
//! No Office installation or third-party workbook is used.
use std::io::{Cursor, Write};
use vietcell_core::{serial::DateSystem, value::Value};
use vietcell_io::{Error, SheetState, foreign, read_package, spreadsheet};

fn record(id: u16, bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    if id < 128 {
        out.push(id as u8);
    } else {
        out.extend([(id as u8 & 0x7f) | 0x80, (id >> 7) as u8]);
    }
    let mut len = bytes.len();
    loop {
        let byte = (len & 0x7f) as u8;
        len >>= 7;
        out.push(if len == 0 { byte } else { byte | 0x80 });
        if len == 0 {
            break;
        }
    }
    out.extend(bytes);
    out
}
fn wide(text: &str) -> Vec<u8> {
    let units: Vec<_> = text.encode_utf16().collect();
    let mut out = (units.len() as u32).to_le_bytes().to_vec();
    for unit in units {
        out.extend(unit.to_le_bytes());
    }
    out
}
fn cell(id: u16, col: u32, value: &[u8]) -> Vec<u8> {
    let mut data = col.to_le_bytes().to_vec();
    data.extend([0; 4]);
    data.extend(value);
    if id == 9 {
        data.extend([0; 2]);
        data.extend(3u32.to_le_bytes());
        data.extend([0x1e, 1, 0]);
        data.extend(0u32.to_le_bytes());
    }
    record(id, &data)
}
fn binary_fixture(truncate_sheet: bool) -> Vec<u8> {
    let mut book = record(131, &[]);
    let mut props = 1u32.to_le_bytes().to_vec();
    props.extend([0; 4]);
    props.extend(wide(""));
    book.extend(record(153, &props));
    book.extend(record(143, &[]));
    for (id, rel, name, state) in [(1u32, "one", "Bảng điểm", 0u32), (2, "two", "Ẩn", 1)] {
        let mut data = state.to_le_bytes().to_vec();
        data.extend(id.to_le_bytes());
        data.extend(wide(rel));
        data.extend(wide(name));
        book.extend(record(156, &data));
    }
    book.extend(record(144, &[]));
    book.extend(record(132, &[]));
    let mut sheet = record(129, &[]);
    // Deliberately absurd dimensions must not cause a dense allocation.
    sheet.extend(record(148, &[0xff; 16]));
    sheet.extend(record(145, &[]));
    let mut row = 0u32.to_le_bytes().to_vec();
    row.extend([0; 13]);
    sheet.extend(record(0, &row));
    sheet.extend(cell(6, 0, &wide("Nguyễn Thị Ánh")));
    sheet.extend(cell(5, 1, &8.75f64.to_le_bytes()));
    sheet.extend(cell(9, 2, &1f64.to_le_bytes()));
    sheet.extend(record(146, &[]));
    sheet.extend(record(130, &[]));
    if truncate_sheet {
        sheet.truncate(sheet.len() - 7);
    }
    let mut hidden = record(129, &[]);
    hidden.extend(record(145, &[]));
    hidden.extend(record(146, &[]));
    hidden.extend(record(130, &[]));
    let types = br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Override PartName="/records/book.bin" ContentType="application/vnd.ms-excel.sheet.binary.macroEnabled.main"/><Override PartName="/data/one.bin" ContentType="application/vnd.ms-excel.worksheet"/><Override PartName="/data/two.bin" ContentType="application/vnd.ms-excel.worksheet"/></Types>"#;
    let root = br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="book" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="records/book.bin"/></Relationships>"#;
    let rels = br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="one" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="../data/one.bin"/><Relationship Id="two" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="../data/two.bin"/></Relationships>"#;
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in [
        ("[Content_Types].xml", types.as_slice()),
        ("_rels/.rels", root.as_slice()),
        ("records/book.bin", &book),
        ("records/_rels/book.bin.rels", rels.as_slice()),
        ("data/one.bin", &sheet),
        ("data/two.bin", &hidden),
    ] {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn xls_import_preserves_vietnamese_values_and_can_convert_to_xlsx() {
    let bytes = craft_xls::testing::workbook(&[(
        "Bảng điểm",
        vec![vec!["Nguyễn Thị Ánh".into(), "8.75".into()]],
    )])
    .unwrap();
    let read = foreign::read_xls(&bytes).unwrap();
    assert_eq!(read.format, "xls");
    assert!(!read.warnings.is_empty());
    let sheet = read.workbook.sheets.first().unwrap();
    assert_eq!(sheet.name, "Bảng điểm");
    assert_eq!(
        sheet.cells.first().unwrap().value,
        Value::text("Nguyễn Thị Ánh")
    );
    assert_eq!(sheet.cells.get(1).unwrap().value, Value::Number(8.75));
    let converted = spreadsheet::read(&spreadsheet::write(&read.workbook).unwrap()).unwrap();
    assert_eq!(
        converted.workbook.sheets.first().unwrap().cells,
        sheet.cells
    );
}

#[test]
fn xlsb_streams_sparse_cells_formulas_epoch_and_sheet_visibility() {
    let read = read_package(&binary_fixture(false)).unwrap();
    assert_eq!(read.format, "xlsb");
    assert_eq!(read.workbook.date_system, DateSystem::Y1904);
    assert_eq!(read.workbook.sheets.len(), 2);
    let sheet = read.workbook.sheets.first().unwrap();
    assert_eq!(sheet.cells.len(), 3);
    assert_eq!(
        sheet.cells.first().unwrap().value,
        Value::text("Nguyễn Thị Ánh")
    );
    let formula = sheet.cells.get(2).unwrap();
    assert_eq!(formula.formula.as_deref(), Some("1"));
    assert_eq!(formula.value, Value::Number(1.0));
    assert_eq!(
        read.workbook.sheets.get(1).unwrap().state,
        SheetState::Hidden
    );
    assert!(read.warnings.iter().any(|w| w.location == "Bảng điểm"));
    let back = spreadsheet::read(&spreadsheet::write(&read.workbook).unwrap()).unwrap();
    let back_cells = &back.workbook.sheets.first().unwrap().cells;
    assert_eq!(back_cells.len(), sheet.cells.len());
    for (expected, actual) in sheet.cells.iter().zip(back_cells) {
        assert_eq!(actual.address, expected.address);
        assert_eq!(actual.value, expected.value);
        assert_eq!(actual.formula, expected.formula);
        assert_eq!(actual.array_range, expected.array_range);
    }
    assert_eq!(back.workbook.date_system, DateSystem::Y1904);
}

#[test]
fn binary_import_refuses_damaged_streams_without_panicking() {
    assert!(matches!(
        read_package(&binary_fixture(true)),
        Err(Error::Corrupt(_))
    ));
    for data in [b"".as_slice(), b"not a workbook", &[0xd0, 0xcf, 0x11, 0xe0]] {
        assert!(foreign::read_xls(data).is_err());
    }
}

#[test]
fn xls_encryption_is_identified_before_the_reader_tries_any_password() {
    fn biff_record(id: u16, data: &[u8], out: &mut Vec<u8>) {
        out.extend(id.to_le_bytes());
        out.extend((data.len() as u16).to_le_bytes());
        out.extend(data);
    }
    let mut stream = Vec::new();
    biff_record(
        0x0809,
        &[0, 6, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        &mut stream,
    );
    biff_record(0x002f, &[0, 0, 0, 0, 0, 0], &mut stream);
    biff_record(0x000a, &[], &mut stream);
    let bytes = craft_xls::testing::compound("Workbook", &stream).unwrap();
    assert_eq!(foreign::read_xls(&bytes).err(), Some(Error::Encrypted));
}
