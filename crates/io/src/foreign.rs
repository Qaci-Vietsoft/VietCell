//! Byte-oriented binary workbook adapters. The same pinned craft readers serve GridCraft.
//! Workbook ownership, commands, limits and warning presentation remain VietCell's.
use crate::{
    Error, FileCell, FileDefinedName, FileNote, FileNoteBox, FileSheet, FileWorkbook, MAX_CELLS,
    MAX_FILE_BYTES, ReadResult, SheetState, Warning,
};
use std::collections::BTreeMap;
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    serial::DateSystem,
    style::{StyleId, StyleTable, Theme},
    value::{CellError, Value},
};

fn input_limit(bytes: &[u8]) -> Result<(), Error> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(Error::Limit("128 MiB input"));
    }
    Ok(())
}
fn address(row: u32, col: u32) -> Result<CellAddr, Error> {
    CellAddr::new(
        row.checked_add(1).ok_or(Error::Limit("worksheet rows"))?,
        col.checked_add(1)
            .ok_or(Error::Limit("worksheet columns"))?,
    )
    .map_err(|e| Error::Corrupt(e.to_string()))
}
fn range(r: craft_xls::Range) -> Result<RangeAddr, Error> {
    Ok(RangeAddr::new(
        address(r.first.row, r.first.col)?,
        address(r.last.row, r.last.col)?,
    ))
}
fn value(v: &craft_xls::Value) -> Value {
    match v {
        craft_xls::Value::Empty => Value::Blank,
        craft_xls::Value::Text(s) => Value::text(s.as_ref()),
        craft_xls::Value::Number(n) => Value::number(*n),
        craft_xls::Value::Bool(b) => Value::Logical(*b),
        craft_xls::Value::Error(e) => {
            Value::Error(CellError::read_interchange_text(&e.to_string()).error())
        }
    }
}
fn visibility(v: craft_xls::Visibility) -> SheetState {
    match v {
        craft_xls::Visibility::Hidden => SheetState::Hidden,
        craft_xls::Visibility::VeryHidden => SheetState::VeryHidden,
        _ => SheetState::Visible,
    }
}
fn warning(location: String, detail_key: &'static str) -> Warning {
    Warning {
        kind: crate::WarningKind::Loss,
        location,
        detail_key,
    }
}

/// Reads BIFF8 without trying passwords or executing macro content.
pub fn read_xls(bytes: &[u8]) -> Result<ReadResult, Error> {
    input_limit(bytes)?;
    if craft_xls::is_encrypted(bytes) {
        return Err(Error::Encrypted);
    }
    let result = craft_xls::read_with(
        bytes,
        craft_xls::Limits {
            max_records: 8_000_000,
            max_cells: MAX_CELLS,
            max_text: 64 * 1024 * 1024,
        },
    )
    .map_err(|e| match e {
        craft_xls::Error::Encrypted | craft_xls::Error::UnsupportedEncryption(_) => {
            Error::Encrypted
        }
        craft_xls::Error::TooLarge(_) => {
            Error::Limit("XLS: 8000000 records, 2000000 cells, 64 MiB text")
        }
        craft_xls::Error::Biff5 => Error::Unsupported("BIFF5".into()),
        e => Error::Corrupt(e.to_string()),
    })?;
    let input = result.workbook;
    if input.sheets.is_empty() {
        return Err(Error::Corrupt("XLS has no readable worksheets".into()));
    }
    let mut styles = StyleTable::default();
    let ids: Vec<_> = input
        .formats
        .iter()
        .map(|f| styles.intern(crate::legacy_styles::style_of(f)))
        .collect();
    let mut sheets = Vec::new();
    let mut warnings = Vec::new();
    for s in input.sheets {
        let mut cells = Vec::new();
        for (at, c) in s.cells {
            cells.push(FileCell {
                address: address(at.row, at.col)?,
                value: value(&c.value),
                formula: c.formula.as_ref().map(|f| f.text.clone()),
                array_range: c
                    .formula
                    .as_ref()
                    .and_then(|f| f.array)
                    .map(range)
                    .transpose()?,
                style: c
                    .format
                    .and_then(|id| ids.get(usize::from(id)))
                    .copied()
                    .unwrap_or(StyleId::DEFAULT),
                hyperlink: None,
            });
        }
        let mut notes = BTreeMap::new();
        for note in s.notes {
            notes.insert(
                address(note.cell.row, note.cell.col)?,
                FileNote {
                    author: note.author,
                    text: note.text,
                    visible: note.visible,
                    box_geometry: FileNoteBox::default(),
                },
            );
        }
        // These properties are available from the reader, but not yet in the file model.
        if !s.merges.is_empty()
            || !s.rows.is_empty()
            || !s.columns.is_empty()
            || !s.validations.is_empty()
            || !s.conditional_formats.is_empty()
            || !s.pictures.is_empty()
            || s.autofilter.is_some()
            || s.print_area.is_some()
            || s.print_titles.is_some()
        {
            warnings.push(warning(s.name.clone(), "Imported sheet layout, rules, drawings and print settings are not yet carried into VietCell."));
        }
        sheets.push(FileSheet {
            layout: Default::default(),
            name: s.name,
            cells,
            notes,
            state: visibility(s.visibility),
            tab_colour: None,
        });
    }
    if !result.warnings.is_empty() {
        warnings.push(warning(
            String::new(),
            "Some legacy workbook records were unreadable or unsupported; keep the original file.",
        ));
    }
    warnings.push(warning(String::new(), "XLS import keeps values, formulas, basic cell formatting and notes. Save as XLSX; XLS writing is not supported."));
    Ok(ReadResult {
        format: "xls",
        form: None,
        warnings,
        workbook: FileWorkbook {
            names: input
                .names
                .into_iter()
                .map(|n| FileDefinedName {
                    name: n.name,
                    scope: n.scope,
                    formula: n.formula,
                    comment: String::new(),
                    hidden: n.hidden,
                })
                .collect(),
            manual_calculation: input.calc.mode == Some(craft_xls::CalcMode::Manual),
            sheets,
            date_system: if input.date_1904 {
                DateSystem::Y1904
            } else {
                DateSystem::Y1900
            },
            styles,
            theme: Theme::default(),
        },
    })
}

/// Streams binary cells and formulas rather than allocating the sheet's declared dimensions.
pub fn read_xlsb(bytes: &[u8]) -> Result<ReadResult, Error> {
    input_limit(bytes)?;
    crate::package::inspect(bytes)?;
    let limits = craft_xlsx::Limits {
        binary_records: 8_000_000,
        binary_cells: MAX_CELLS,
        binary_text: 64 * 1024 * 1024,
        binary_formula_text: 16 * 1024 * 1024,
        ..craft_xlsx::Limits::default()
    };
    let map = |e: craft_xlsx::Error| match e {
        craft_xlsx::Error::TooLarge(_) => Error::Limit("XLSB record, cell or text budget"),
        e => Error::Corrupt(e.to_string()),
    };
    let mut package = craft_xlsx::Package::open(bytes, &limits).map_err(map)?;
    if !package.is_binary() {
        return Err(Error::Unsupported("not an XLSB workbook".into()));
    }
    let input = package.workbook().map_err(map)?;
    let strings = package.shared_strings().map_err(map)?;
    let mut sheets = Vec::new();
    let mut source_indices = Vec::new();
    let mut count = 0usize;
    let mut warnings = Vec::new();
    for (source_index, entry) in input.sheets.iter().enumerate() {
        if entry.kind != craft_xlsx::SheetKind::Worksheet {
            warnings.push(warning(
                entry.name.clone(),
                "This sheet is not a worksheet and was not imported.",
            ));
            continue;
        }
        let mut cells = Vec::new();
        package
            .sheet(entry, |row| {
                for c in row.cells {
                    count = count.saturating_add(1);
                    if count > MAX_CELLS {
                        return Err(craft_xlsx::Error::TooLarge("2000000 cells".into()));
                    }
                    let at = address(c.at.row, c.at.col)
                        .map_err(|e| craft_xlsx::Error::Invalid(e.to_string()))?;
                    let array_range = c
                        .formula
                        .as_ref()
                        .filter(|f| f.kind == craft_xlsx::FormulaKind::Array)
                        .and_then(|f| f.range)
                        .map(range)
                        .transpose()
                        .map_err(|e| craft_xlsx::Error::Invalid(e.to_string()))?;
                    let formula = c
                        .formula
                        .filter(|f| f.kind != craft_xlsx::FormulaKind::DataTable)
                        .map(|f| f.text)
                        .filter(|f| !f.is_empty());
                    cells.push(FileCell {
                        address: at,
                        value: value(&c.value.resolve(&strings, input.date_1904)),
                        formula,
                        array_range,
                        style: StyleId::DEFAULT,
                        hyperlink: None,
                    });
                }
                Ok(())
            })
            .map_err(map)?;
        source_indices.push(source_index);
        warnings.push(warning(entry.name.clone(), "XLSB import keeps values and formulas. Formatting, layout, charts, notes and other objects are omitted; save as XLSX."));
        sheets.push(FileSheet {
            layout: Default::default(),
            name: entry.name.clone(),
            cells,
            notes: BTreeMap::new(),
            state: visibility(entry.visibility),
            tab_colour: None,
        });
    }
    if sheets.is_empty() {
        return Err(Error::Corrupt("XLSB has no readable worksheets".into()));
    }
    if !package.warnings().is_empty() {
        warnings.push(warning(
            String::new(),
            "Some binary workbook records were unreadable or unsupported; keep the original file.",
        ));
    }
    let names = input
        .defined_names
        .into_iter()
        .filter_map(|n| {
            let scope = match n.local_sheet_id {
                None => None,
                Some(index) => Some(source_indices.iter().position(|i| *i == index as usize)?),
            };
            Some(FileDefinedName {
                name: n.name,
                scope,
                formula: n.formula,
                comment: n.comment,
                hidden: n.hidden,
            })
        })
        .collect();
    Ok(ReadResult {
        format: "xlsb",
        form: None,
        warnings,
        workbook: FileWorkbook {
            sheets,
            names,
            date_system: if input.date_1904 {
                DateSystem::Y1904
            } else {
                DateSystem::Y1900
            },
            manual_calculation: false,
            styles: StyleTable::default(),
            theme: Theme::default(),
        },
    })
}
