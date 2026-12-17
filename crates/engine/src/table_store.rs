//! Tables carried through a saved file.
//!
//! Like comment threads (`thread_store`), each sheet's tables are written as JSON into a hidden
//! workbook name, `_vc_tables`, and read back when the file is opened, so a table keeps its
//! name, range, header and totals rows, columns and style, and formulas such as
//! `Bang1[Điểm]` still find it after a save.

use serde_json::{Value as Json, json};
use vietcell_core::addr::RangeAddr;
use vietcell_model::{
    Workbook,
    table::{Table, TableColumn, TableStyle},
};

/// The hidden name the tables travel in.
pub const NAME: &str = "_vc_tables";

/// Every sheet's tables as one JSON array, or `None` when there are none.
pub fn encode(book: &Workbook) -> Option<String> {
    let mut all = Vec::new();
    for sheet in book.sheets() {
        for t in &sheet.tables {
            all.push(json!({
                "sheet": sheet.name(),
                "id": t.id,
                "name": t.name,
                "range": t.range.to_a1(),
                "header": t.header_row,
                "totals": t.totals_row,
                "columns": t.columns.iter().map(|c| json!({
                    "id": c.id,
                    "name": c.name,
                    "totalsFormula": c.totals_formula,
                    "totalsLabel": c.totals_label,
                })).collect::<Vec<_>>(),
                "style": {
                    "name": t.style.name,
                    "firstColumn": t.style.show_first_column,
                    "lastColumn": t.style.show_last_column,
                    "rowStripes": t.style.show_row_stripes,
                    "columnStripes": t.style.show_column_stripes,
                },
            }));
        }
    }
    (!all.is_empty()).then(|| Json::Array(all).to_string())
}

/// Put the tables in `text` back on their sheets. A table for a missing sheet, with a bad
/// range, or whose name is already taken is skipped rather than failing the open.
pub fn decode(book: &mut Workbook, text: &str) {
    let Ok(Json::Array(all)) = serde_json::from_str::<Json>(text) else {
        return;
    };
    for item in all {
        let text_of = |k: &str| item.get(k).and_then(Json::as_str);
        let flag = |v: Option<&Json>, default: bool| v.and_then(Json::as_bool).unwrap_or(default);
        let (Some(sheet), Some(name), Some(range)) = (
            text_of("sheet"),
            text_of("name"),
            text_of("range").and_then(|r| r.parse::<RangeAddr>().ok()),
        ) else {
            continue;
        };
        if name.is_empty()
            || book
                .sheets()
                .iter()
                .flat_map(|s| s.tables.iter())
                .any(|t| t.name.eq_ignore_ascii_case(name))
        {
            continue;
        }
        let Some(id) = book.sheet_named(sheet).map(|s| s.id()) else {
            continue;
        };
        let columns = item
            .get("columns")
            .and_then(Json::as_array)
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(k, c)| {
                let optional = |key: &str| c.get(key).and_then(Json::as_str).map(str::to_owned);
                TableColumn {
                    id: c
                        .get("id")
                        .and_then(Json::as_u64)
                        .and_then(|v| u32::try_from(v).ok())
                        .unwrap_or(k as u32 + 1),
                    name: optional("name").unwrap_or_default(),
                    totals_formula: optional("totalsFormula"),
                    totals_label: optional("totalsLabel"),
                }
            })
            .collect::<Vec<_>>();
        if columns.len() != (range.right_column() - range.left_column() + 1) as usize {
            continue;
        }
        let style = item.get("style");
        let defaults = TableStyle::default();
        let style = TableStyle {
            name: style
                .and_then(|s| s.get("name"))
                .and_then(Json::as_str)
                .map_or(defaults.name, str::to_owned),
            show_first_column: flag(style.and_then(|s| s.get("firstColumn")), false),
            show_last_column: flag(style.and_then(|s| s.get("lastColumn")), false),
            show_row_stripes: flag(style.and_then(|s| s.get("rowStripes")), true),
            show_column_stripes: flag(style.and_then(|s| s.get("columnStripes")), false),
        };
        let table = Table {
            id: item
                .get("id")
                .and_then(Json::as_u64)
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(1),
            name: name.to_owned(),
            range,
            header_row: flag(item.get("header"), true),
            totals_row: flag(item.get("totals"), false),
            columns,
            style,
        };
        if let Some(out) = book.sheet_mut(id) {
            out.tables.push(table);
        }
    }
}
