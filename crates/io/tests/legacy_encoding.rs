#![cfg(test)]
use vietcell_core::value::Value;
use vietcell_io::{
    Error,
    text::{self, Encoding, TextOptions},
};

#[test]
fn legacy_fixtures_decode_tone_marks_names_and_longest_uppercase_sequences() {
    for (bytes, encoding, expected) in [
        (
            b"Ti\xd5ng Vi\xd6t".as_slice(),
            Encoding::Tcvn3,
            "Tiếng Việt",
        ),
        (
            b"Nguy\xd4n V\xf2 Huy".as_slice(),
            Encoding::Tcvn3,
            "Nguyễn Vũ Huy",
        ),
        (
            b"Tie\xe1ng Vie\xe4t".as_slice(),
            Encoding::Vni,
            "Tiếng Việt",
        ),
        (
            b"Nguye\xe3n Vu\xf5 Huy".as_slice(),
            Encoding::Vni,
            "Nguyễn Vũ Huy",
        ),
        (b"\xa2\xca".as_slice(), Encoding::Tcvn3, "Ấ"),
        (b"\xd4\xd9".as_slice(), Encoding::Vni, "Ớ"),
        (b"Vi\xea\xf2t".as_slice(), Encoding::Windows1258, "Việt"),
    ] {
        assert_eq!(
            text::decode(bytes, encoding).unwrap(),
            (expected.into(), encoding)
        );
    }
}
#[test]
fn detection_reports_a_candidate_estimate_and_manual_override_remains_possible() {
    for (bytes, encoding) in [
        (
            b"Nguy\xd4n V\xf2 Huy;Ti\xd5ng Vi\xd6t".as_slice(),
            Encoding::Tcvn3,
        ),
        (
            b"Nguye\xe3n Vu\xf5 Huy;Tie\xe1ng Vie\xe4t".as_slice(),
            Encoding::Vni,
        ),
        (b"Vi\xea\xf2t Nam".as_slice(), Encoding::Windows1258),
    ] {
        let detected = text::detect_encoding(bytes).unwrap();
        assert_eq!(detected.encoding, encoding, "{detected:?}");
        assert!((1..100).contains(&detected.confidence));
        assert_eq!(text::decode(bytes, Encoding::Auto).unwrap().1, encoding);
        assert_eq!(
            text::decode(bytes, Encoding::Utf8).err(),
            Some(Error::InvalidEncoding)
        );
    }
    let ascii = text::detect_encoding(b"0123;8.75").unwrap();
    assert_eq!(ascii.encoding, Encoding::Utf8);
    assert!(
        ascii.confidence < 95,
        "ASCII is compatible with every supported encoding"
    );
}
#[test]
fn unicode_marks_are_consumed_once_and_both_utf16_orders_are_reported() {
    let input = "Tiếng Việt";
    for (encoding, bytes) in [
        (
            Encoding::Utf8,
            [b"\xef\xbb\xbf".as_slice(), input.as_bytes()].concat(),
        ),
        (
            Encoding::Utf16Le,
            [
                vec![0xff, 0xfe],
                input.encode_utf16().flat_map(u16::to_le_bytes).collect(),
            ]
            .concat(),
        ),
        (
            Encoding::Utf16Be,
            [
                vec![0xfe, 0xff],
                input.encode_utf16().flat_map(u16::to_be_bytes).collect(),
            ]
            .concat(),
        ),
    ] {
        assert_eq!(text::detect_encoding(&bytes).unwrap().confidence, 100);
        assert_eq!(
            text::decode(&bytes, Encoding::Auto).unwrap(),
            (input.to_owned(), encoding)
        );
    }
    assert_eq!(
        text::decode(b"\xef\xbb\xbf\xef\xbb\xbfA", Encoding::Auto)
            .unwrap()
            .0,
        "\u{feff}A"
    );
}
#[test]
fn legacy_csv_import_keeps_identifiers_inert_formulas_and_selected_encoding_report() {
    let input = b"Nguye\xe3n Va\xean Minh;0012345678;8,75;=SUM(A1:A2)\r\n";
    let (read, encoding, delimiter) = text::read(
        input,
        &TextOptions {
            encoding: Encoding::Vni,
            ..TextOptions::default()
        },
    )
    .unwrap();
    assert_eq!(encoding, Encoding::Vni);
    assert_eq!(delimiter, b';');
    let cells = &read.workbook.sheets.first().unwrap().cells;
    assert_eq!(cells.first().unwrap().value, Value::text("Nguyễn Văn Minh"));
    assert_eq!(cells.get(1).unwrap().value, Value::text("0012345678"));
    assert_eq!(cells.get(2).unwrap().value, Value::Number(8.75));
    assert_eq!(cells.get(3).unwrap().value, Value::text("=SUM(A1:A2)"));
    assert!(cells.iter().all(|c| c.formula.is_none()));
    assert!(read.warnings.iter().any(|w| w.location == "VNI Windows"));
}

#[test]
fn replacements_are_located_by_csv_cell_with_quotes_newlines_and_literal_replacement_characters() {
    let bytes = [
        b"\xef\xbb\xbf".as_slice(),
        "literal �;\"line one\nbad".as_bytes(),
        b"\xff\";ok\r\n\r\nlast;bad\xfe;ok\r\n".as_slice(),
    ]
    .concat();
    let (read, _, _) = text::read(&bytes, &TextOptions::default()).unwrap();
    let locations: Vec<_> = read
        .warnings
        .iter()
        .filter(|w| w.kind == vietcell_io::WarningKind::Unreadable)
        .map(|w| w.location.as_str())
        .collect();
    assert_eq!(locations, vec!["Trang 1!B1", "Trang 1!B2"]);
    let cells = &read.workbook.sheets.first().unwrap().cells;
    assert_eq!(cells.first().unwrap().value, Value::text("literal �"));
    assert_eq!(cells.get(1).unwrap().value, Value::text("line one\nbad�"));
    assert!(read.warnings.iter().all(|w| w.location != "Trang 1!A1"));
}
#[test]
fn decoded_field_and_column_limits_apply_before_csv_record_allocation() {
    let field = "a".repeat(32767);
    let input = format!("\"{field}\";\"a\"\"b\"");
    let (read, _, _) = text::read(input.as_bytes(), &TextOptions::default()).unwrap();
    assert_eq!(
        read.workbook
            .sheets
            .first()
            .unwrap()
            .cells
            .first()
            .unwrap()
            .value,
        Value::text(&field)
    );
    assert!(matches!(
        text::read("a;".repeat(1_000_000).as_bytes(), &TextOptions::default()),
        Err(Error::Limit("worksheet columns"))
    ));
    assert!(matches!(
        text::read(b"\"a;b\nx", &TextOptions::default()),
        Err(Error::Corrupt(_))
    ));
    let broken = [
        b"\xef\xbb\xbf".as_slice(),
        vec![0xff; text::MAX_DECODING_ERRORS + 1].as_slice(),
    ]
    .concat();
    assert!(matches!(
        text::read(&broken, &TextOptions::default()),
        Err(Error::Limit("10000 undecodable sequences"))
    ));
}
