//! ODS data import adapted from the MIT-licensed GridCraft ODS adapter.
//! See third_party/gridcraft/LICENSE-MIT.
use crate::{Error, FileCell, FileSheet, FileWorkbook, ReadResult, SheetState, Warning};
use std::io::{Cursor, Read, Write};
use vietcell_core::{
    addr::CellAddr,
    serial::DateSystem,
    style::{NumFmt, StyleId, StyleTable},
    value::{CellError, Value},
};

const MIME: &[u8] = b"application/vnd.oasis.opendocument.spreadsheet";

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8"?><manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3"><manifest:file-entry manifest:full-path="/" manifest:version="1.3" manifest:media-type="application/vnd.oasis.opendocument.spreadsheet"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/></manifest:manifest>"#;
const HEADER: &str = r#"<?xml version="1.0" encoding="UTF-8"?><office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3"><office:body><office:spreadsheet>"#;

fn xml_text(input: &str) -> Result<String, Error> {
    if input.chars().any(|c| {
        !matches!(c, '\t' | '\n' | '\r') && (c < ' ' || c == '\u{fffe}' || c == '\u{ffff}')
    }) {
        return Err(Error::Unsupported("characters outside XML 1.0".into()));
    }
    Ok(quick_xml::escape::escape(input).to_string())
}

fn string_cell(text: &str) -> Result<String, Error> {
    if text.chars().count() > 32767 {
        return Err(Error::Limit("32767 characters per cell"));
    }
    // Character references keep tabs and newlines intact through XML attribute normalisation.
    let escaped = xml_text(text)?;
    let attribute = escaped
        .replace('\r', "&#13;")
        .replace('\n', "&#10;")
        .replace('\t', "&#9;");
    let paragraph = escaped
        .replace(' ', "<text:s/>")
        .replace('\t', "<text:tab/>")
        .replace("\r\n", "\n")
        .replace(['\r', '\n'], "<text:line-break/>");
    Ok(format!(
        r#"<table:table-cell office:value-type="string" office:string-value="{attribute}"><text:p>{paragraph}</text:p></table:table-cell>"#
    ))
}

/// Write one sheet's stored values in ODF 1.3. Sparse gaps stay compact repeated elements.
pub fn write_values(sheet: &FileSheet) -> Result<Vec<u8>, Error> {
    if sheet.cells.len() > crate::MAX_CELLS {
        return Err(Error::Limit("2000000 cells per sheet"));
    }
    let mut cells: Vec<_> = sheet
        .cells
        .iter()
        .filter(|c| c.value != Value::Blank)
        .collect();
    cells.sort_unstable_by_key(|c| (c.address.row(), c.address.column()));
    let mut content = String::from(HEADER);
    content.push_str(&format!(
        r#"<table:table table:name="{}">"#,
        xml_text(&sheet.name)?
    ));
    let columns = cells.iter().map(|c| c.address.column()).max().unwrap_or(1);
    content.push_str(&format!(
        r#"<table:table-column table:number-columns-repeated="{columns}"/>"#
    ));
    let mut row = 0;
    let mut column = 0;
    for cell in cells {
        let next_row = cell.address.row();
        let next_column = cell.address.column();
        if next_row != row {
            if row != 0 {
                content.push_str("</table:table-row>");
            }
            let empty = next_row - row - 1;
            if empty > 0 {
                content.push_str(&format!(r#"<table:table-row table:number-rows-repeated="{empty}"><table:table-cell/></table:table-row>"#));
            }
            content.push_str("<table:table-row>");
            row = next_row;
            column = 0;
        }
        if next_column <= column {
            return Err(Error::Corrupt("duplicate cell address".into()));
        }
        let empty = next_column - column - 1;
        if empty > 0 {
            content.push_str(&format!(
                r#"<table:table-cell table:number-columns-repeated="{empty}"/>"#
            ));
        }
        column = next_column;
        let encoded = match &cell.value {
            Value::Text(t) => string_cell(t)?,
            Value::Number(n) if n.is_finite() => format!(
                r#"<table:table-cell office:value-type="float" office:value="{n}"><text:p>{n}</text:p></table:table-cell>"#
            ),
            Value::Number(_) => return Err(Error::Unsupported("non-finite numbers".into())),
            Value::Logical(b) => format!(
                r#"<table:table-cell office:value-type="boolean" office:boolean-value="{b}"><text:p>{b}</text:p></table:table-cell>"#
            ),
            Value::Error(e) => string_cell(e.interchange_text())?,
            Value::Blank => continue,
        };
        content.push_str(&encoded);
        if content.len() > (64 << 20) - 256 {
            return Err(Error::Limit("64 MiB ODS content"));
        }
    }
    if row == 0 {
        content.push_str("<table:table-row><table:table-cell/>");
    }
    content.push_str("</table:table-row></table:table></office:spreadsheet></office:body></office:document-content>");
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, data) in [
        ("mimetype", MIME),
        ("META-INF/manifest.xml", MANIFEST.as_bytes()),
        ("content.xml", content.as_bytes()),
    ] {
        zip.start_file(name, stored)
            .map_err(|e| Error::Corrupt(e.to_string()))?;
        zip.write_all(data)
            .map_err(|e| Error::Corrupt(e.to_string()))?;
    }
    Ok(zip
        .finish()
        .map_err(|e| Error::Corrupt(e.to_string()))?
        .into_inner())
}

/// Check the exact, bounded mimetype part, including when compressed.
pub(crate) fn has_mimetype<R: std::io::Read + std::io::Seek>(
    archive: &mut zip::ZipArchive<R>,
) -> bool {
    let Ok(file) = archive.by_name("mimetype") else {
        return false;
    };
    if file.size() != MIME.len() as u64 {
        return false;
    }
    let mut value = Vec::new();
    file.take(MIME.len() as u64 + 1)
        .read_to_end(&mut value)
        .is_ok()
        && value == MIME
}

fn cell_value(cell: &craft_ods::Cell, missing: &mut bool) -> Value {
    use craft_ods::{Value as Input, ValueType};
    match cell.value() {
        Some(Input::Number(n)) => Value::Number(n),
        Some(Input::Bool(b)) => Value::Logical(b),
        Some(Input::Text(s)) => Value::text(s.as_ref()),
        Some(Input::Error(e)) => Value::Error(CellError::read_interchange_text(e.as_str()).error()),
        Some(Input::Empty) => Value::Blank,
        None if cell.value_type == Some(ValueType::Error) && cell.text.starts_with('#') => {
            Value::Error(CellError::read_interchange_text(&cell.text).error())
        }
        None => {
            *missing = true;
            if !cell.text.is_empty() {
                Value::text(&cell.text)
            } else if let Some(raw) = cell.raw.as_deref() {
                Value::text(raw)
            } else if cell.formula.is_some() {
                Value::Error(CellError::NotAvailable)
            } else {
                Value::Blank
            }
        }
    }
}

pub(crate) fn read(bytes: &[u8]) -> Result<ReadResult, Error> {
    let mut options = craft_ods::Options::default();
    options.package.max_entries = crate::package::MAX_ENTRIES as u64;
    options.package.max_entry = 64 << 20;
    options.package.max_total = crate::package::MAX_UNCOMPRESSED;
    let source = craft_ods::read(bytes, &options).map_err(|e| match e {
        craft_ods::Error::Encrypted => Error::Encrypted,
        craft_ods::Error::TooLarge(_) => Error::Limit("ODS package, expanded cells or text"),
        other => Error::Corrupt(other.to_string()),
    })?;
    if source.sheets.is_empty() {
        return Err(Error::Corrupt("ODS contains no worksheets".into()));
    }
    if source.sheets.len() > 1024 {
        return Err(Error::Limit("1024 ODS sheets"));
    }
    let mut styles = StyleTable::default();
    let mut sheets = Vec::new();
    let mut warnings = vec![Warning {
        kind: crate::WarningKind::Loss,
        location: String::new(),
        detail_key: "ODS import keeps values and saved formula results. Save as XLSX to keep your edits. Source formatting, visibility and objects are omitted.",
    }];
    for sheet in source.sheets {
        let mut cells = Vec::with_capacity(sheet.cells.len());
        let mut missing = false;
        for (coord, cell) in sheet.cells {
            use craft_ods::ValueType;
            let address = CellAddr::new(coord.row + 1, coord.col + 1)
                .map_err(|e| Error::Corrupt(e.to_string()))?;
            let value = cell_value(&cell, &mut missing);
            let code = match cell.value_type {
                Some(ValueType::Date)
                    if cell
                        .raw
                        .as_deref()
                        .and_then(craft_ods::date_serial)
                        .is_some_and(|(_, time)| time) =>
                {
                    Some("dd/mm/yyyy hh:mm:ss")
                }
                Some(ValueType::Date) => Some("dd/mm/yyyy"),
                Some(ValueType::Time) => Some("[h]:mm:ss"),
                Some(ValueType::Percentage) => Some("0.00%"),
                Some(ValueType::Currency) => Some("#,##0.00"),
                _ => None,
            };
            let style = code.map_or(StyleId::DEFAULT, |c| {
                styles.derive(StyleId::DEFAULT, |s| s.num_fmt = NumFmt::new(c))
            });
            cells.push(FileCell {
                address,
                value,
                style,
                formula: None,
                array_range: None,
                hyperlink: None,
            });
        }
        if missing {
            warnings.push(Warning { kind: crate::WarningKind::Unreadable, location: sheet.name.clone(), detail_key: "Some ODS cells have no readable value. Displayed text is kept when available." });
        }
        sheets.push(FileSheet {
            layout: Default::default(),
            notes: Default::default(),
            name: sheet.name,
            cells,
            state: SheetState::Visible,
            tab_colour: None,
        });
    }
    Ok(ReadResult {
        form: None,
        workbook: FileWorkbook {
            names: Vec::new(),
            manual_calculation: false,
            sheets,
            date_system: DateSystem::Y1900,
            styles,
            theme: Default::default(),
        },
        warnings,
        format: "ods",
    })
}
