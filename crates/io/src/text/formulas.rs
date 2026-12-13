//! CSV decoding never evaluates formulas. An engine may explicitly parse eligible text later.
use super::ColumnType;
use vietcell_core::value::Value;

pub(super) fn literal_input(source: &str) -> bool {
    // A leading apostrophe is CSV data, not the cell editor's force-text notation.
    // Keeping it prevents opt-in parsing from seeing an equals sign that was not first.
    source.starts_with(['=', '@', '\''])
}
/// Only automatic, unforced text columns can opt into formula interpretation.
/// This returns borrowed text, without parsing, calculation, link resolution or side effects.
pub fn candidate(value: &Value, kind: ColumnType, force_text: bool) -> Option<&str> {
    if force_text || kind != ColumnType::Auto {
        return None;
    }
    match value {
        Value::Text(text) => text.strip_prefix('='),
        _ => None,
    }
}
