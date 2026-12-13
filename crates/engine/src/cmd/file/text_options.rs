use crate::cmd::ValidatedParams;
use std::collections::BTreeMap;
use vietcell_core::{
    coerce::NumericConventions,
    serial::DateSystem,
    typed_input::{DateOrder, EntryConventions},
};
use vietcell_i18n::{Locale, t};
use vietcell_io::text::{ColumnType, Encoding, TextOptions};

fn columns(input: &str) -> Result<BTreeMap<usize, ColumnType>, String> {
    if input.len() > 512 * 1024 {
        return Err(t!("Column type choices exceed 524288 bytes").to_owned());
    }
    let invalid = || {
        t!("Column types require unique columns and auto, text, number, date-dmy, date-mdy, date-ymd or skip").to_owned()
    };
    let mut result = BTreeMap::new();
    if input.trim().is_empty() {
        return Ok(result);
    }
    for item in input.split(',') {
        let (column, kind) = item.split_once(':').ok_or_else(invalid)?;
        let column = column.trim().parse::<usize>().map_err(|_| invalid())?;
        if !(1..=16_384).contains(&column) {
            return Err(invalid());
        }
        let kind = match kind.trim() {
            "auto" => ColumnType::Auto,
            "text" => ColumnType::Text,
            "number" => ColumnType::Number,
            "skip" => ColumnType::Skip,
            "date-dmy" => ColumnType::Date(DateOrder::DayMonthYear),
            "date-mdy" => ColumnType::Date(DateOrder::MonthDayYear),
            "date-ymd" => ColumnType::Date(DateOrder::YearMonthDay),
            _ => return Err(invalid()),
        };
        if result.insert(column, kind).is_some() {
            return Err(invalid());
        }
    }
    Ok(result)
}
pub(super) fn options(p: &ValidatedParams, locale: Option<&Locale>) -> Result<TextOptions, String> {
    let fallback;
    let locale = match locale {
        Some(locale) => locale,
        None => {
            fallback = crate::locale::select(None, None).map_err(|e| e.to_string())?;
            &fallback.locale
        }
    };
    let encoding = match p.choice("encoding").map_err(|e| e.to_string())?.value() {
        "utf16le" => Encoding::Utf16Le,
        "utf16be" => Encoding::Utf16Be,
        "windows1258" => Encoding::Windows1258,
        "tcvn3" => Encoding::Tcvn3,
        "vni" => Encoding::Vni,
        "utf8" => Encoding::Utf8,
        _ => Encoding::Auto,
    };
    let delimiter = match p.choice("delimiter").map_err(|e| e.to_string())?.value() {
        "comma" => Some(b','),
        "semicolon" => Some(b';'),
        "tab" => Some(b'\t'),
        _ => None,
    };
    Ok(TextOptions {
        encoding,
        delimiter,
        all_text: p.logical("allText").map_err(|e| e.to_string())?.value(),
        text_columns: super::parse_columns(
            p.text("textColumns").map_err(|e| e.to_string())?.value(),
        )
        .map_err(str::to_owned)?,
        column_types: columns(p.text("columnTypes").map_err(|e| e.to_string())?.value())?,
        conventions: EntryConventions {
            numeric: NumericConventions {
                decimal: locale.decimal_separator,
                group: locale.grouping_separator,
            },
            date_order: match locale.date_order {
                vietcell_i18n::DateOrder::DayMonthYear => DateOrder::DayMonthYear,
                vietcell_i18n::DateOrder::MonthDayYear => DateOrder::MonthDayYear,
                vietcell_i18n::DateOrder::YearMonthDay => DateOrder::YearMonthDay,
            },
            date_system: DateSystem::Y1900,
        },
    })
}
