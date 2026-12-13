//! Column choices use caller-supplied conventions; CSV fields never execute formulas.
use vietcell_core::{
    typed_input::{self, DateOrder, EntryConventions, FormatHint, TypedEntry},
    value::Value,
};

pub const MAX_TYPING_WARNINGS: usize = 10_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColumnType {
    #[default]
    Auto,
    Text,
    Number,
    Date(DateOrder),
    /// Keep source column positions, leaving this destination column blank.
    Skip,
}
pub(super) struct Field {
    pub value: Value,
    pub hint: FormatHint,
    pub mismatch: bool,
}
fn text(field: &str, mismatch: bool) -> Field {
    Field {
        value: Value::text(field),
        hint: FormatHint::General,
        mismatch,
    }
}
pub(super) fn field(
    source: &str,
    kind: ColumnType,
    conventions: EntryConventions,
    force_text: bool,
) -> Option<Field> {
    if kind == ColumnType::Skip {
        return None;
    }
    if force_text || kind == ColumnType::Text {
        return Some(text(source, false));
    }
    let digits = source.bytes().all(|b| b.is_ascii_digit());
    // Even an explicit numeric choice must not silently round an identifier.
    if (digits && source.len() > 15) || super::formulas::literal_input(source) {
        return Some(text(source, kind != ColumnType::Auto));
    }
    if kind == ColumnType::Auto && digits && source.len() > 1 && source.starts_with('0') {
        return Some(text(source, false));
    }
    let conventions = match kind {
        ColumnType::Date(order) => EntryConventions {
            date_order: order,
            ..conventions
        },
        _ => conventions,
    };
    match typed_input::resolve(source, conventions) {
        TypedEntry::Value { value, hint } => {
            let matches = match kind {
                ColumnType::Number => {
                    matches!(value, Value::Number(_))
                        && matches!(hint, FormatHint::General | FormatHint::Percent)
                }
                ColumnType::Date(_) => {
                    matches!(hint, FormatHint::Date(_) | FormatHint::DateTime(_))
                }
                _ => true,
            };
            Some(if matches {
                Field {
                    value,
                    hint,
                    mismatch: false,
                }
            } else {
                text(source, true)
            })
        }
        TypedEntry::Formula { .. } => Some(text(source, kind != ColumnType::Auto)),
    }
}
pub(super) fn format_code(hint: FormatHint) -> &'static str {
    use DateOrder::*;
    match hint {
        FormatHint::Date(DayMonthYear) => "dd/mm/yyyy",
        FormatHint::Date(MonthDayYear) => "mm/dd/yyyy",
        FormatHint::Date(YearMonthDay) => "yyyy/mm/dd",
        FormatHint::DateTime(DayMonthYear) => "dd/mm/yyyy hh:mm:ss",
        FormatHint::DateTime(MonthDayYear) => "mm/dd/yyyy hh:mm:ss",
        FormatHint::DateTime(YearMonthDay) => "yyyy/mm/dd hh:mm:ss",
        FormatHint::Time => "hh:mm:ss",
        FormatHint::Percent => "0.00%",
        FormatHint::General => "General",
    }
}
