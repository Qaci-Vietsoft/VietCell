#![cfg(test)]
//! Original Vietnamese/hostile cases, MIT OR Apache-2.0. No external CSV corpus is copied.
use vietcell_core::value::Value;
use vietcell_io::{
    Error, WarningKind,
    text::{self, Encoding, TextOptions},
};

fn options() -> TextOptions {
    TextOptions {
        encoding: Encoding::Utf8,
        delimiter: Some(b';'),
        ..Default::default()
    }
}
fn cell(read: &vietcell_io::ReadResult, at: &str) -> Value {
    read.workbook
        .sheets
        .first()
        .unwrap()
        .cells
        .iter()
        .find(|c| c.address == at.parse().unwrap())
        .unwrap()
        .value
        .clone()
}
#[test]
fn quote_aware_inference_and_chosen_separator_keep_multiline_vietnamese_fields() {
    for (text, expected) in [
        ("", b','),
        ("Nguyễn Du;8,75\r\n", b';'),
        ("Tên;Điểm\r\nNguyễn Du;8,75\r\nTrần An;9,25", b';'),
        ("Tên\tĐiểm\nNguyễn Du\t8,75\nTrần An\t9,25", b'\t'),
        ("name,\"one;two;three\"\nNguyễn,\"four;five;six\"", b','),
        ("a;\"b,c,d\"\nNguyễn;\"e,f,g\"", b';'),
    ] {
        assert_eq!(text::delimiter(text), expected, "{text}");
    }
    let source = "a;\"b;c\";\"nói \"\"xin chào\"\"\"\r\n\"dòng\nthứ hai\";;3";
    let read = text::read(source.as_bytes(), &options()).unwrap().0;
    assert_eq!(cell(&read, "B1"), Value::text("b;c"));
    assert_eq!(cell(&read, "C1"), Value::text("nói \"xin chào\""));
    assert_eq!(cell(&read, "A2"), Value::text("dòng\nthứ hai"));
    assert_eq!(cell(&read, "C2"), Value::Number(3.0));
    assert!(
        !read
            .warnings
            .iter()
            .any(|w| w.detail_key.starts_with("Mixed line"))
    );
    let utf8_boundary = "ấ".repeat(65_536) + ";tail";
    assert!(std::panic::catch_unwind(|| text::delimiter(&utf8_boundary)).is_ok());
}
#[test]
fn hostile_delimited_controls_refuse_or_open_with_located_warnings() {
    let million_columns = "a;".repeat(1_000_000);
    assert!(matches!(
        text::read(b"a;\"unfinished", &TextOptions::default()),
        Err(Error::Corrupt(_))
    ));
    for (name, source) in [
        ("unterminated quote", b"a;\"unfinished".as_slice()),
        ("text after quote", b"a;\"closed\"tail".as_slice()),
        ("embedded NUL", b"a;\0value".as_slice()),
        ("million columns", million_columns.as_bytes()),
    ] {
        let result = std::panic::catch_unwind(|| text::read(source, &options()));
        assert!(result.is_ok(), "{name} panicked");
        let error = result.unwrap().err().unwrap();
        if name == "million columns" {
            assert!(matches!(error, Error::Limit("worksheet columns")));
        } else {
            assert!(matches!(error, Error::Corrupt(_)), "{name}: {error}");
        }
    }
    let read = text::read(b"a;1\r\nb;2\nc;3\rd;4", &options()).unwrap().0;
    assert_eq!(cell(&read, "A4"), Value::text("d"));
    let warning = read
        .warnings
        .iter()
        .find(|w| w.detail_key.starts_with("Mixed line"))
        .unwrap();
    assert_eq!(warning.kind, WarningKind::Notice);
    assert_eq!(warning.location, "Trang 1!B2");
    let read = text::read(b"a;1\r\nb;\xff\r\n", &options()).unwrap().0;
    assert_eq!(cell(&read, "B2"), Value::text("\u{fffd}"));
    assert!(
        read.warnings
            .iter()
            .any(|w| w.kind == WarningKind::Unreadable && w.location == "Trang 1!B2")
    );
}
#[test]
fn bounded_delimited_mutations_do_not_panic() {
    let controls: &[&[u8]] = &[
        "Tên;Điểm\r\nNguyễn Du;8,75".as_bytes(),
        b"\"a;b\";\"line\nnext\";\"say \"\"hi\"\"\"",
        b"unfinished;\"quote",
        b"mixed;1\r\nline;2\n",
        b"nul;\0",
        b"bad;\xff",
    ];
    for control in controls {
        for offset in 0..control.len() {
            let mut bytes = control.to_vec();
            *bytes.get_mut(offset).unwrap() ^= 0xff;
            assert!(std::panic::catch_unwind(|| text::read(&bytes, &options())).is_ok());
            assert!(
                std::panic::catch_unwind(|| text::read(control.get(..offset).unwrap(), &options()))
                    .is_ok()
            );
        }
    }
}
