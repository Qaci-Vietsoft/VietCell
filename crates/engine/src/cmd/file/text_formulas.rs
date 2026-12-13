use vietcell_core::value::Value;
use vietcell_i18n::t;
use vietcell_io::{
    Error, ReadResult, Warning, WarningKind,
    text::{self, TextOptions},
};

/// Parsing is deliberately separate from the calculation adapter's evaluator.
pub(super) fn interpret(read: &mut ReadResult, options: &TextOptions) -> Result<(), Error> {
    let mut count = 0usize;
    let mut warnings = Vec::new();
    for sheet in &mut read.workbook.sheets {
        for cell in &mut sheet.cells {
            let column = cell.address.column() as usize;
            let kind = options
                .column_types
                .get(&column)
                .copied()
                .unwrap_or_default();
            let forced = options.all_text || options.text_columns.contains(&column);
            let Some(source) = text::formula_candidate(&cell.value, kind, forced) else {
                continue;
            };
            count = count.saturating_add(1);
            if count > crate::calculation::MAX_FORMULAS {
                return Err(Error::Limit("10000 interpreted formula candidates"));
            }
            match crate::calculation::parse_entry(
                source,
                options.conventions.numeric.decimal == ',',
            ) {
                Ok(parsed) => {
                    cell.formula = Some(parsed);
                    cell.value = Value::Blank;
                }
                Err(_) => warnings.push(Warning {
                    kind: WarningKind::Unreadable,
                    location: format!("{}!{}", sheet.name, cell.address),
                    detail_key: t!("Imported formula could not be parsed; kept as text"),
                }),
            }
        }
    }
    read.warnings.push(Warning {
        kind: WarningKind::Notice,
        location: String::new(),
        detail_key: t!("Formula interpretation was enabled; imported content was not evaluated"),
    });
    read.warnings.extend(warnings);
    Ok(())
}
