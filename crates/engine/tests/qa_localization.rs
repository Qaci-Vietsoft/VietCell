#![cfg(test)]
//! QA-L10N: Vietnamese localization -- encodings, accent-insensitive search, Vietnamese
//! collation, vi-VN number/date entry and display, the `;` argument separator, and the
//! Vietnamese extension functions.

mod qa_common;
use qa_common::*;
use vietcell_core::{serial::DateSystem, value::Value};
use vietcell_engine::cmd::{ParamValue, ParamValues};
use vietcell_io::text::{self, Encoding, TextOptions, WriteOptions};

fn sheet_of(rows: &[&[&str]]) -> vietcell_io::FileSheet {
    let mut s = session("vi-VN");
    for (r, row) in rows.iter().enumerate() {
        for (c, value) in row.iter().enumerate() {
            let address = format!("{}{}", (b'A' + c as u8) as char, r + 1);
            put(&mut s, &address, value);
        }
    }
    let file = vietcell_engine::cmd::file::export_book(book(&s), DateSystem::default());
    file.sheets.into_iter().next().expect("one sheet")
}

/// QA-L10N-001..005: Vietnamese text written in each supported encoding reads back unchanged
/// when read with that encoding.
#[test]
fn qa_l10n_every_supported_encoding_round_trips_vietnamese_text() {
    let rows: &[&[&str]] = &[
        &["Họ và tên", "Địa chỉ"],
        &["Nguyễn Văn Ánh", "Hà Nội"],
        &["Trần Thị Ượt", "Đà Nẵng"],
        &["Lê Ỷ Lan", "Thừa Thiên Huế"],
    ];
    let sheet = sheet_of(rows);
    let mut failures = Vec::new();
    for encoding in [
        Encoding::Utf8,
        Encoding::Utf16Le,
        Encoding::Utf16Be,
        Encoding::Windows1258,
        Encoding::Tcvn3,
        Encoding::Vni,
    ] {
        let written = text::write_values(
            &sheet,
            &WriteOptions {
                encoding,
                ..WriteOptions::default()
            },
        );
        let bytes = match written {
            Ok(export) => export.bytes,
            Err(e) => {
                failures.push(format!("{encoding:?}: write failed: {e:?}"));
                continue;
            }
        };
        let options = TextOptions {
            encoding,
            delimiter: Some(b';'),
            ..TextOptions::default()
        };
        match text::read_with_details(&bytes, &options) {
            Ok(import) => {
                let book = import.read.workbook;
                let read = &book.sheets[0];
                for (r, row) in rows.iter().enumerate() {
                    for (c, want) in row.iter().enumerate() {
                        let got = read
                            .cells
                            .iter()
                            .find(|cell| {
                                cell.address.row() == r as u32 + 1
                                    && cell.address.column() == c as u32 + 1
                            })
                            .map(|cell| format!("{:?}", cell.value));
                        let ok = got.as_deref().is_some_and(|g| g.contains(want));
                        if !ok {
                            failures
                                .push(format!("{encoding:?} r{r}c{c}: want {want}, got {got:?}"));
                        }
                    }
                }
                println!("PASS-candidate {encoding:?}: {} bytes", bytes.len());
            }
            Err(e) => failures.push(format!("{encoding:?}: read failed: {e:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// QA-L10N-006: UTF-8 with a byte-order mark and UTF-16LE with a BOM are detected without the
/// caller naming the encoding.
#[test]
fn qa_l10n_byte_order_marks_are_detected() {
    let mut utf8 = vec![0xEF, 0xBB, 0xBF];
    utf8.extend_from_slice("Nguyễn;Hà Nội\n".as_bytes());
    let detected = text::detect_encoding(&utf8).expect("detect utf-8");
    assert_eq!(detected.encoding, Encoding::Utf8);

    let mut utf16 = vec![0xFF, 0xFE];
    for unit in "Nguyễn;Hà Nội\n".encode_utf16() {
        utf16.extend_from_slice(&unit.to_le_bytes());
    }
    let detected = text::detect_encoding(&utf16).expect("detect utf-16");
    assert_eq!(detected.encoding, Encoding::Utf16Le);
}

/// QA-L10N-007: bytes that are not valid in the named encoding are reported, never silently
/// turned into different letters without a warning, and never panic.
#[test]
fn qa_l10n_invalid_utf8_is_reported_not_silently_accepted() {
    let bytes = b"Ten;Gia\nNguy\xff\xfen;10\n";
    // Refusing the bytes outright is also acceptable; accepting them silently is not.
    if let Ok(decoded) = text::decode_with_warnings(bytes, Encoding::Utf8) {
        assert!(
            !decoded.replacement_offsets.is_empty(),
            "invalid UTF-8 must be recorded as replaced bytes: {:?}",
            decoded.text
        );
    }
}

/// QA-L10N-010: accent-insensitive find locates Vietnamese text typed without diacritics,
/// including the letter đ typed as d.
#[test]
fn qa_l10n_find_ignores_accents_including_d_with_stroke() {
    let mut s = session("vi-VN");
    put(&mut s, "A1", "Trần Thị Bích");
    put(&mut s, "A2", "Nguyễn Văn Ánh");
    put(&mut s, "A3", "Đặng Quốc Đạt");
    let mut failures = Vec::new();
    for (query, want) in [
        ("nguyen van anh", "A2"),
        ("dang quoc", "A3"),
        ("BICH", "A1"),
    ] {
        put(&mut s, "C9", "");
        select(&mut s, "C9", "C9");
        let outcome = s.execute(
            "edit.find",
            ParamValues::new()
                .with("query", ParamValue::Text(query.to_owned()))
                .with("ignoreAccents", ParamValue::Logical(true)),
        );
        let at = s.active_document().unwrap().selection().active_cell;
        if at != cell(want) {
            failures.push(format!(
                "find {query:?}: landed on {at}, want {want} ({outcome:?})"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// QA-L10N-011: sorting Vietnamese names follows the Vietnamese alphabet (a < ă < â, d < đ),
/// with tone marks ordering after the bare letter.
#[test]
fn qa_l10n_sort_follows_the_vietnamese_alphabet() {
    let mut s = session("vi-VN");
    let input = ["Đức", "Dũng", "Ân", "Ăn", "Ánh", "Anh", "Bình", "Ê", "Em"];
    for (i, name) in input.iter().enumerate() {
        put(&mut s, &format!("A{}", i + 1), name);
    }
    select(&mut s, "A1", "A1:A9");
    ok(
        &mut s,
        "data.sort",
        ParamValues::new()
            .with("keys", ParamValue::Text("A:asc".to_owned()))
            .with("range", ParamValue::Text("A1:A9".to_owned()))
            .with("expand", ParamValue::Choice("no".to_owned())),
    );
    let got: Vec<String> = (1..=9)
        .map(|r| match value(&s, &format!("A{r}")) {
            Value::Text(t) => t,
            other => show(&other),
        })
        .collect();
    assert_eq!(
        got,
        ["Anh", "Ánh", "Ăn", "Ân", "Bình", "Dũng", "Đức", "Em", "Ê"],
        "Vietnamese alphabetical order"
    );
}

/// QA-L10N-020..023: vi-VN entry reads `1.234,5` as a number and `29/02/2024` as a date, and the
/// display formats render them back the Vietnamese way.
#[test]
fn qa_l10n_vi_vn_number_and_date_entry_and_display() {
    let mut s = session("vi-VN");
    put(&mut s, "A1", "1.234,5");
    assert_eq!(
        value(&s, "A1"),
        Value::Number(1234.5),
        "1.234,5 is a number"
    );
    put(&mut s, "A2", "29/02/2024");
    assert_eq!(
        value(&s, "A2"),
        Value::Number(45351.0),
        "dd/mm/yyyy is a date"
    );
    put(&mut s, "A3", "-0,75");
    assert_eq!(
        value(&s, "A3"),
        Value::Number(-0.75),
        "negative decimal with comma"
    );

    let selection = s.locale().expect("a locale").locale.clone();
    let borrowed = vietcell_model::display::Borrowed::new(&selection);
    let conventions = borrowed.conventions();
    let shown = vietcell_model::display::value(
        &Value::Number(1234.5),
        "#,##0.0",
        DateSystem::default(),
        &conventions,
    );
    assert_eq!(shown, "1.234,5");
    let shown_date = vietcell_model::display::value(
        &Value::Number(45351.0),
        "dd/mm/yyyy",
        DateSystem::default(),
        &conventions,
    );
    assert_eq!(shown_date, "29/02/2024");
}

/// QA-L10N-024: under vi-VN a formula is typed with `;` between arguments and `,` as the decimal
/// mark, and evaluates the same as its en-US form.
#[test]
fn qa_l10n_semicolon_argument_separator_and_decimal_comma() {
    let mut s = session("vi-VN");
    put(&mut s, "A1", "=ROUND(2,5;0)");
    assert_eq!(value(&s, "A1"), Value::Number(3.0));
    put(&mut s, "A2", "=SUM(1,5;2,5;3)");
    assert_eq!(value(&s, "A2"), Value::Number(7.0));
    put(&mut s, "A3", "=IF(A1>2;\"đúng\";\"sai\")");
    assert_eq!(value(&s, "A3"), Value::Text("đúng".into()));
    let source = formula(&s, "A1").expect("a formula");
    assert_eq!(
        vietcell_engine::calculation::display_formula(&source, true),
        "=ROUND(2,5;0)",
        "the formula is shown back in the Vietnamese form"
    );
}

/// QA-L10N-030: the Vietnamese extension functions are declared in the function registry
/// (spec: calc/vietnamese-functions, "Vietnamese functions live in a declared namespace").
#[test]
fn qa_l10n_vietnamese_functions_are_in_the_function_registry() {
    let names: Vec<&str> = vietcell_engine::calculation::functions()
        .iter()
        .map(|f| f.name)
        .collect();
    let missing: Vec<&&str> = ["VN.WORDS", "VN.NAME", "VN.LUNAR"]
        .iter()
        .filter(|name| !names.contains(name))
        .collect();
    assert!(
        missing.is_empty(),
        "Vietnamese functions missing from the registry: {missing:?}"
    );
}

/// QA-L10N-031: number to words in a cell (spec: "Irregular unit forms are produced").
#[test]
fn qa_l10n_vn_words_in_a_cell() {
    let mut s = session("vi-VN");
    let mut failures = Vec::new();
    for (row, (input, want)) in [
        ("21", "hai mươi mốt"),
        ("15", "mười lăm"),
        ("105", "một trăm lẻ năm"),
        ("1005", "một nghìn không trăm lẻ năm"),
    ]
    .iter()
    .enumerate()
    {
        let address = format!("A{}", row + 1);
        let entered = try_put(&mut s, &address, &format!("=VN.WORDS({input})"));
        let got = value(&s, &address);
        let ok = matches!(&got, Value::Text(t) if t.to_lowercase().contains(want));
        if !ok {
            failures.push(format!(
                "VN.WORDS({input}) -> {} (want contains {want:?}; entry {:?})",
                show(&got),
                entered.outcome
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// QA-L10N-032: name parsing in a cell (spec: "A three-part name splits conventionally").
#[test]
fn qa_l10n_vn_name_in_a_cell() {
    let mut s = session("vi-VN");
    let entered = try_put(&mut s, "A1", "=VN.NAME(\"Nguyễn Văn Ánh\";\"given\")");
    let got = value(&s, "A1");
    assert!(
        matches!(&got, Value::Text(t) if t == "Ánh"),
        "VN.NAME given name -> {} ({:?})",
        show(&got),
        entered.outcome
    );
}

/// QA-L10N-033: lunar conversion (spec: "A known date converts both ways"). Tết Giáp Thìn,
/// lunar 1/1, fell on 10 February 2024 (serial 45332).
#[test]
fn qa_l10n_vn_lunar_in_a_cell() {
    let mut s = session("vi-VN");
    let entered = try_put(&mut s, "A1", "=VN.LUNAR(DATE(2024;2;10))");
    let got = value(&s, "A1");
    assert!(
        matches!(&got, Value::Text(t) if t.contains("1/1") || t.contains("01/01")),
        "VN.LUNAR(10/02/2024) -> {} ({:?})",
        show(&got),
        entered.outcome
    );
}

/// QA-L10N-034: a cell that depends on a Vietnamese function sees its result, edits flow
/// through, and the function lifts over a range (spec: "Array lifting works").
#[test]
fn qa_l10n_vn_functions_feed_dependents_and_lift_over_ranges() {
    let mut s = session("vi-VN");
    put(&mut s, "A1", "21");
    put(&mut s, "B1", "=VN.WORDS(A1)");
    put(&mut s, "C1", "=LEN(B1)");
    put(&mut s, "D1", "=VN.WORDS(LEN(B1))");
    assert!(matches!(value(&s, "B1"), Value::Text(t) if t.to_lowercase() == "hai mươi mốt"));
    assert_eq!(value(&s, "C1"), Value::Number(12.0));
    assert!(matches!(value(&s, "D1"), Value::Text(t) if t.to_lowercase() == "mười hai"));
    put(&mut s, "A1", "15");
    assert!(matches!(value(&s, "B1"), Value::Text(t) if t.to_lowercase() == "mười lăm"));
    assert_eq!(value(&s, "C1"), Value::Number(8.0));

    put(&mut s, "A3", "1");
    put(&mut s, "A4", "2");
    put(&mut s, "B3", "=VN.WORDS(A3:A4)");
    assert!(matches!(value(&s, "B3"), Value::Text(t) if t.to_lowercase() == "một"));
    assert!(matches!(value(&s, "B4"), Value::Text(t) if t.to_lowercase() == "hai"));
}

/// QA-L10N-035: options, refusals and the other functions' argument forms.
#[test]
fn qa_l10n_vn_function_options_and_refusals() {
    let mut s = session("vi-VN");
    put(&mut s, "A1", "=VN.WORDS(1500000;\"đồng\";TRUE)");
    assert_eq!(
        value(&s, "A1"),
        Value::Text("Một triệu năm trăm nghìn đồng chẵn".into())
    );
    put(&mut s, "A2", "=VN.WORDS(-5)");
    assert!(
        matches!(value(&s, "A2"), Value::Error(_)),
        "negative refused"
    );
    put(&mut s, "A3", "=VN.WORDS(1E+300)");
    assert!(
        matches!(value(&s, "A3"), Value::Error(_)),
        "beyond the limit refused"
    );
    put(&mut s, "A4", "=VN.NAME(\"Nguyễn Thị Minh Khai\";\"họ\")");
    assert_eq!(value(&s, "A4"), Value::Text("Nguyễn".into()));
    put(&mut s, "A5", "=VN.NAME(\"Nguyễn Thị Minh Khai\";2)");
    assert_eq!(value(&s, "A5"), Value::Text("Thị Minh".into()));
    put(&mut s, "A6", "=VN.LUNAR(DATE(2020;5;23))");
    assert_eq!(value(&s, "A6"), Value::Text("1/4 nhuận/2020".into()));
    put(&mut s, "A7", "=VN.LUNAR(DATE(2020;5;23);\"nhuận\")");
    assert_eq!(value(&s, "A7"), Value::Logical(true));
    put(&mut s, "A8", "=VN.SOLAR(1;1;2025)");
    assert_eq!(
        value(&s, "A8"),
        Value::Number(45686.0),
        "Tết Ất Tỵ is 29/01/2025"
    );
    put(&mut s, "A9", "=VN.LUNAR(DATE(1850;1;1))");
    assert!(
        matches!(value(&s, "A9"), Value::Error(_)),
        "outside the range refused"
    );
    put(&mut s, "A10", "=VN.SOLAR(1;3;2024;TRUE)");
    assert!(
        matches!(value(&s, "A10"), Value::Error(_)),
        "no leap month in 2024"
    );
}

/// QA-L10N-036: a workbook using the functions saves the formula text and the computed value,
/// and recalculates on reopening (spec: "The cached value survives", "Reopening in VietCell
/// recalculates").
#[test]
fn qa_l10n_vn_functions_survive_save_and_reopen() {
    let mut s = session("vi-VN");
    put(&mut s, "A1", "105");
    put(&mut s, "B1", "=VN.WORDS(A1)");
    let bytes = vietcell_io::spreadsheet::write(&vietcell_engine::cmd::file::export_book(
        book(&s),
        Default::default(),
    ))
    .expect("write");
    let read = vietcell_io::spreadsheet::read(&bytes)
        .expect("read")
        .workbook;
    let b1 = read.sheets[0]
        .cells
        .iter()
        .find(|c| c.address == cell("B1"))
        .expect("B1");
    assert!(
        b1.formula
            .as_deref()
            .is_some_and(|f| f.contains("VN.WORDS")),
        "{:?}",
        b1.formula
    );
    assert!(
        matches!(&b1.value, Value::Text(t) if t.to_lowercase() == "một trăm lẻ năm"),
        "cached value: {:?}",
        b1.value
    );
    let dir = TempDir::new("vnsave");
    let file = dir.file("vn.xlsx");
    ok(&mut s, "file.saveAs", path_param(&file));
    let mut fresh = session("vi-VN");
    ok(&mut fresh, "file.open", path_param(&file));
    put(&mut fresh, "A1", "1005");
    assert!(
        matches!(value(&fresh, "B1"), Value::Text(t) if t.to_lowercase() == "một nghìn không trăm lẻ năm")
    );
}
