#![cfg(test)]
use vietcell_core::{
    coerce::NumericConventions,
    serial::{self, DateSystem},
    typed_input::{DateOrder, EntryConventions},
    value::Value,
};
use vietcell_io::{
    Error,
    text::{self, ColumnType, TextOptions},
};
fn at(read: &vietcell_io::ReadResult, address: &str) -> Value {
    read.workbook
        .sheets
        .first()
        .unwrap()
        .cells
        .iter()
        .find(|c| c.address == address.parse().unwrap())
        .unwrap()
        .value
        .clone()
}
fn date(value: Value) -> String {
    let Value::Number(n) = value else {
        panic!("expected a date serial");
    };
    serial::split(n, DateSystem::Y1900)
        .unwrap()
        .0
        .date()
        .unwrap()
        .to_string()
}
fn english() -> EntryConventions {
    EntryConventions {
        numeric: NumericConventions::DOT_DECIMAL,
        date_order: DateOrder::MonthDayYear,
        date_system: DateSystem::Y1900,
    }
}
#[test]
fn vietnamese_defaults_and_text_choices_preserve_identifiers_and_date_order() {
    let options = TextOptions {
        delimiter: Some(b';'),
        column_types: [(1, ColumnType::Text), (2, ColumnType::Text)].into(),
        ..Default::default()
    };
    let read = text::read(b"0912345678;1234567890123456789;8,75;03/04/2026", &options)
        .unwrap()
        .0;
    assert_eq!(at(&read, "A1"), Value::text("0912345678"));
    assert_eq!(at(&read, "B1"), Value::text("1234567890123456789"));
    assert_eq!(at(&read, "C1"), Value::Number(8.75));
    assert_eq!(date(at(&read, "D1")), "2026-04-03");
}
#[test]
fn explicit_date_order_overrides_english_without_changing_numeric_conventions() {
    let options = TextOptions {
        delimiter: Some(b';'),
        conventions: english(),
        column_types: [
            (1, ColumnType::Date(DateOrder::DayMonthYear)),
            (3, ColumnType::Date(DateOrder::YearMonthDay)),
        ]
        .into(),
        ..Default::default()
    };
    let read = text::read(b"03/04/2026;8.75;2026/12/31;03/04/2026", &options)
        .unwrap()
        .0;
    assert_eq!(date(at(&read, "A1")), "2026-04-03");
    assert_eq!(at(&read, "B1"), Value::Number(8.75));
    assert_eq!(date(at(&read, "C1")), "2026-12-31");
    assert_eq!(date(at(&read, "D1")), "2026-03-04");
    let sheet = read.workbook.sheets.first().unwrap();
    let style = sheet
        .cells
        .iter()
        .find(|c| c.address == "A1".parse().unwrap())
        .unwrap()
        .style;
    assert_eq!(
        read.workbook.styles.get(style).num_fmt.as_str(),
        "dd/mm/yyyy"
    );
}
#[test]
fn skipped_columns_keep_source_extent_and_mismatches_keep_exact_text_with_locations() {
    let options = TextOptions {
        delimiter: Some(b';'),
        column_types: [
            (1, ColumnType::Number),
            (2, ColumnType::Skip),
            (3, ColumnType::Date(DateOrder::DayMonthYear)),
            (4, ColumnType::Skip),
        ]
        .into(),
        ..Default::default()
    };
    let result = text::read_with_details(
        b"1234567890123456789;hidden;31/02/2026;tail\n7;hidden;03/04/2026;tail",
        &options,
    )
    .unwrap();
    assert_eq!((result.source_rows, result.source_columns), (2, 4));
    assert_eq!(at(&result.read, "A1"), Value::text("1234567890123456789"));
    assert_eq!(at(&result.read, "C1"), Value::text("31/02/2026"));
    assert_eq!(at(&result.read, "A2"), Value::Number(7.0));
    assert!(
        result
            .read
            .workbook
            .sheets
            .first()
            .unwrap()
            .cells
            .iter()
            .all(|c| ![2, 4].contains(&c.address.column()))
    );
    let locations: Vec<_> = result
        .read
        .warnings
        .iter()
        .filter(|w| w.detail_key.starts_with("Value does not match"))
        .map(|w| w.location.as_str())
        .collect();
    assert_eq!(locations, ["Trang 1!A1", "Trang 1!C1"]);
    let options = TextOptions {
        column_types: [(1, ColumnType::Skip)].into(),
        ..Default::default()
    };
    let result = text::read_with_details(b"a\nb\n", &options).unwrap();
    assert_eq!((result.source_rows, result.source_columns), (2, 1));
    assert!(
        result
            .read
            .workbook
            .sheets
            .first()
            .unwrap()
            .cells
            .is_empty()
    );
}
#[test]
fn forced_text_stays_exact_and_warning_allocation_is_bounded() {
    let options = TextOptions {
        column_types: [(1, ColumnType::Number)].into(),
        text_columns: vec![1],
        ..Default::default()
    };
    let read = text::read(b"0007", &options).unwrap().0;
    assert_eq!(at(&read, "A1"), Value::text("0007"));
    let options = TextOptions {
        column_types: [(1, ColumnType::Number)].into(),
        ..Default::default()
    };
    assert!(matches!(
        text::read(
            "bad\n".repeat(text::MAX_TYPING_WARNINGS + 1).as_bytes(),
            &options
        ),
        Err(Error::Limit("10000 column typing warnings"))
    ));
}

#[test]
fn formula_candidates_are_borrowed_only_from_unforced_automatic_text() {
    let value = Value::text("=SUM(1;2)");
    assert_eq!(
        text::formula_candidate(&value, ColumnType::Auto, false),
        Some("SUM(1;2)")
    );
    for kind in [
        ColumnType::Text,
        ColumnType::Number,
        ColumnType::Date(DateOrder::DayMonthYear),
        ColumnType::Skip,
    ] {
        assert!(text::formula_candidate(&value, kind, false).is_none());
    }
    assert!(text::formula_candidate(&value, ColumnType::Auto, true).is_none());
    assert!(text::formula_candidate(&Value::Number(3.0), ColumnType::Auto, false).is_none());
    assert!(
        text::formula_candidate(
            &Value::text("https://example.invalid"),
            ColumnType::Auto,
            false
        )
        .is_none()
    );
}
