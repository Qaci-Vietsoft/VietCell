#![cfg(test)]
//! Original export cases: Unicode, legacy encodings and bounded failures.
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW},
    value::Value,
};
use vietcell_io::{
    Error,
    text::{self, Encoding, ExportIssueKind, TextOptions, WriteError, WriteOptions},
};

fn values(bytes: &[u8], encoding: Encoding, delimiter: u8) -> vietcell_io::text::TextImport {
    text::read_with_details(
        bytes,
        &TextOptions {
            encoding,
            delimiter: Some(delimiter),
            all_text: true,
            ..Default::default()
        },
    )
    .unwrap()
}
fn cell(import: &text::TextImport, addr: &str) -> Value {
    import
        .read
        .workbook
        .sheets
        .first()
        .unwrap()
        .cells
        .iter()
        .find(|c| c.address == addr.parse().unwrap())
        .unwrap()
        .value
        .clone()
}
#[test]
fn vietnamese_quotes_line_breaks_and_identifiers_survive_all_six_encodings() {
    let source = [
        "Nguyễn Thị Ánh",
        "TIẾNG VIỆT: Trường học, số 19",
        "một;hai,\"ba\"\r\nbốn",
        "001234567890123456789",
    ];
    for encoding in [
        Encoding::Utf8,
        Encoding::Utf16Le,
        Encoding::Utf16Be,
        Encoding::Windows1258,
        Encoding::Tcvn3,
        Encoding::Vni,
    ] {
        for bom in [false, true] {
            if bom
                && matches!(
                    encoding,
                    Encoding::Windows1258 | Encoding::Tcvn3 | Encoding::Vni
                )
            {
                continue;
            }
            let options = WriteOptions {
                encoding,
                bom,
                ..Default::default()
            };
            let output = text::write_with((4, 1), &options, |c| {
                source.get(c.row() as usize - 1).unwrap().to_string()
            })
            .unwrap();
            let read = values(&output.bytes, encoding, b';');
            assert_eq!(
                (read.source_rows, read.source_columns),
                (4, 1),
                "{encoding:?}"
            );
            for (index, expected) in source.iter().enumerate() {
                assert_eq!(
                    cell(&read, &format!("A{}", index + 1)),
                    Value::text(*expected),
                    "{encoding:?}"
                );
            }
            assert!(output.normalized_cells.is_empty());
        }
    }
}
#[test]
fn unicode_exports_preserve_a_literal_bom_and_blank_rows() {
    for encoding in [Encoding::Utf8, Encoding::Utf16Le, Encoding::Utf16Be] {
        for bom in [false, true] {
            let source = ["\u{feff}literal", "", "tail \u{1f600}"];
            let output = text::write_with(
                (3, 1),
                &WriteOptions {
                    encoding,
                    bom,
                    ..Default::default()
                },
                |c| source.get(c.row() as usize - 1).unwrap().to_string(),
            )
            .unwrap();
            let read = values(&output.bytes, encoding, b';');
            assert_eq!(read.source_rows, 3);
            assert_eq!(cell(&read, "A1"), Value::text(*source.first().unwrap()));
            assert_eq!(cell(&read, "A3"), Value::text(*source.get(2).unwrap()));
        }
    }
    let output = text::write_with((1, 2), &WriteOptions::default(), |c| {
        if c.column() == 1 {
            "one,two,three"
        } else {
            "tail"
        }
        .into()
    })
    .unwrap();
    assert!(output.bytes.starts_with(b"\""));
    let read = text::read(
        &output.bytes,
        &TextOptions {
            all_text: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(read.2, b';', "quoted data must not beat the real delimiter");
}
#[test]
fn unmarked_utf16_detection_handles_cjk_and_a_prefix_ending_inside_a_surrogate_pair() {
    for encoding in [Encoding::Utf16Le, Encoding::Utf16Be] {
        for source in [
            "漢字".repeat(1000),
            format!("{}\u{1f600}", "a".repeat(32766)),
        ] {
            let output = text::write_with(
                (1, 1),
                &WriteOptions {
                    encoding,
                    ..Default::default()
                },
                |_| source.clone(),
            )
            .unwrap();
            assert_eq!(
                text::detect_encoding(&output.bytes).unwrap().encoding,
                encoding
            );
            assert_eq!(
                vietcell_io::sniff::detect(&output.bytes, None)
                    .unwrap()
                    .format,
                vietcell_io::sniff::Format::Delimited
            );
            assert_eq!(
                cell(&values(&output.bytes, Encoding::Auto, b';'), "A1"),
                Value::text(&source)
            );
        }
    }
    assert!(vietcell_io::sniff::detect(b"\x89PNG\r\n\x1a\n\0", None).is_err());
}
#[test]
fn unrepresentable_nul_and_ambiguous_legacy_fields_return_locations_without_bytes() {
    let options = WriteOptions {
        encoding: Encoding::Windows1258,
        ..Default::default()
    };
    let result = text::write_with((1, 3), &options, |c| {
        match c.column() {
            1 => "\u{1f600}",
            2 => "bad\0value",
            _ => "fine",
        }
        .into()
    });
    let WriteError::Cells(issues) = result.err().unwrap() else {
        panic!("expected cell issues");
    };
    assert_eq!(
        issues
            .iter()
            .map(|i| (i.cell.to_string(), i.kind))
            .collect::<Vec<_>>(),
        [
            ("A1".into(), ExportIssueKind::Unrepresentable),
            ("B1".into(), ExportIssueKind::Nul)
        ]
    );
    // TCVN3's A + lower-case grave bytes collide with its upper-case grave sequence.
    let result = text::write_with(
        (1, 1),
        &WriteOptions {
            encoding: Encoding::Tcvn3,
            ..Default::default()
        },
        |_| "Aà".into(),
    );
    let WriteError::Cells(issues) = result.err().unwrap() else {
        panic!("ambiguous bytes must be refused");
    };
    assert_eq!(
        issues.first().unwrap().cell,
        "A1".parse::<CellAddr>().unwrap()
    );
}
#[test]
fn legacy_normalization_is_located_and_happens_before_quoting() {
    let output = text::write_with(
        (1, 2),
        &WriteOptions {
            encoding: Encoding::Windows1258,
            ..Default::default()
        },
        |c| {
            if c.column() == 1 {
                "a\u{301}"
            } else {
                "\u{37e}"
            }
            .into()
        },
    )
    .unwrap();
    assert_eq!(
        output
            .normalized_cells
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["A1", "B1"]
    );
    let read = values(&output.bytes, Encoding::Windows1258, b';');
    assert_eq!(read.source_columns, 2);
    assert_eq!(cell(&read, "A1"), Value::text("á"));
    assert_eq!(cell(&read, "B1"), Value::text(";"));
}
#[test]
fn output_field_line_rectangle_and_issue_budgets_fail_with_named_limits() {
    let options = WriteOptions::default();
    let mut calls = 0;
    let error = text::write_with((MAX_ROW, MAX_COLUMN), &options, |_| {
        calls += 1;
        String::new()
    })
    .err()
    .unwrap();
    assert_eq!(calls, 0);
    assert_eq!(
        error,
        WriteError::Format(Error::Limit("2000000 exported delimited fields"))
    );
    assert_eq!(
        text::write_with((1, 1), &options, |_| "x".repeat(32768))
            .err()
            .unwrap(),
        WriteError::Format(Error::Limit("32767 exported field characters"))
    );
    assert_eq!(
        text::write_with((1, 150), &options, |_| "x".repeat(32767))
            .err()
            .unwrap(),
        WriteError::Format(Error::Limit("4 MiB delimited line"))
    );
    let mut calls = 0;
    assert_eq!(
        text::write_with((5000, 1), &options, |_| {
            calls += 1;
            "x".repeat(32767)
        })
        .err()
        .unwrap(),
        WriteError::Format(Error::Limit("128 MiB text export"))
    );
    assert!(calls < 5000);
    let options = WriteOptions {
        encoding: Encoding::Windows1258,
        ..Default::default()
    };
    assert_eq!(
        text::write_with((text::MAX_EXPORT_ISSUES as u32 + 1, 1), &options, |_| {
            "\u{1f600}".into()
        })
        .err()
        .unwrap(),
        WriteError::Format(Error::Limit("10000 text export issues"))
    );
}
