//! Bounded delimited-text exchange. Imported fields are values or inert text, never formulas.
mod check;
mod decoding;
mod detect;
mod formulas;
mod legacy;
mod parse;
mod tables;
mod typing;
use crate::{Error, FileCell, FileSheet, FileWorkbook, MAX_CELLS, ReadResult, SheetState};
pub use decoding::{DecodedText, MAX_DECODING_ERRORS, decode_with_warnings};
pub use detect::{EncodingDetection, detect_encoding};
pub use formulas::candidate as formula_candidate;
use std::collections::BTreeMap;
pub use typing::{ColumnType, MAX_TYPING_WARNINGS};
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW},
    style::{Style, StyleTable, Theme},
    typed_input::EntryConventions,
    value::Value,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Auto,
    Utf8,
    Utf16Le,
    Utf16Be,
    Windows1258,
    Tcvn3,
    Vni,
}
impl Encoding {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Utf8 => "UTF-8",
            Self::Utf16Le => "UTF-16LE",
            Self::Utf16Be => "UTF-16BE",
            Self::Windows1258 => "Windows-1258",
            Self::Tcvn3 => "TCVN3 (ABC)",
            Self::Vni => "VNI Windows",
        }
    }
}
pub struct TextOptions {
    pub encoding: Encoding,
    pub delimiter: Option<u8>,
    pub all_text: bool,
    pub text_columns: Vec<usize>,
    pub column_types: BTreeMap<usize, ColumnType>,
    pub conventions: EntryConventions,
}
pub struct TextImport {
    pub read: ReadResult,
    pub encoding: Encoding,
    pub separator: u8,
    pub source_rows: usize,
    pub source_columns: usize,
}

/// Tab-separated clipboard cells. Quoted tabs, line breaks and trailing blank fields survive.
pub fn clipboard_rows(input: &str) -> Result<Vec<Vec<String>>, Error> {
    if input.len() > 16 * 1024 * 1024 {
        return Err(Error::Limit("16 MiB clipboard"));
    }
    if input.contains('\0') {
        return Err(Error::Corrupt("NUL in clipboard text".into()));
    }
    check::check(input, b'\t', &[])?;
    // CSV readers skip empty physical records. A blank spreadsheet row is meaningful,
    // so represent it as a quoted empty field before handing the text to the CSV reader.
    let mut normalized = String::with_capacity(input.len());
    let mut quoted = false;
    let mut empty = true;
    let mut records = 0;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            quoted = !quoted;
        }
        if !quoted && matches!(c, '\r' | '\n') {
            records += 1;
            if records > 100_000 {
                return Err(Error::Limit("100000 clipboard cells"));
            }
            if empty {
                normalized.push_str("\"\"");
            }
            normalized.push(c);
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
                normalized.push('\n');
            }
            empty = true;
        } else {
            normalized.push(c);
            empty = false;
        }
    }
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(b'\t')
        .from_reader(normalized.as_bytes());
    let mut rows = Vec::new();
    let mut width = 0;
    for record in reader.records() {
        let record = record.map_err(|e| Error::Corrupt(e.to_string()))?;
        width = width.max(record.len());
        if width.saturating_mul(rows.len() + 1) > 100_000 {
            return Err(Error::Limit("100000 clipboard cells"));
        }
        if record.iter().any(|s| s.chars().count() > 32767) {
            return Err(Error::Limit("32767 characters per cell"));
        }
        rows.push(record.iter().map(str::to_owned).collect());
    }
    if rows.is_empty() {
        rows.push(vec![String::new()]);
    }
    Ok(rows)
}

pub fn clipboard_text(rows: &[Vec<String>]) -> Result<String, Error> {
    let mut writer = csv::WriterBuilder::new()
        .delimiter(b'\t')
        .terminator(csv::Terminator::CRLF)
        .from_writer(Vec::new());
    for row in rows {
        writer
            .write_record(row)
            .map_err(|e| Error::Corrupt(e.to_string()))?;
    }
    let bytes = writer
        .into_inner()
        .map_err(|e| Error::Corrupt(e.to_string()))?;
    if bytes.len() > 16 * 1024 * 1024 {
        return Err(Error::Limit("16 MiB clipboard"));
    }
    String::from_utf8(bytes).map_err(|_| Error::InvalidEncoding)
}
impl Default for TextOptions {
    fn default() -> Self {
        Self {
            encoding: Encoding::Auto,
            delimiter: None,
            all_text: false,
            text_columns: Vec::new(),
            column_types: BTreeMap::new(),
            conventions: EntryConventions::VIETNAMESE,
        }
    }
}
pub fn decode(bytes: &[u8], encoding: Encoding) -> Result<(String, Encoding), Error> {
    let decoded = decode_with_warnings(bytes, encoding)?;
    if !decoded.replacement_offsets.is_empty() {
        return Err(Error::InvalidEncoding);
    }
    Ok((decoded.text, decoded.encoding))
}
pub fn delimiter(text: &str) -> u8 {
    parse::delimiter(text)
}
pub fn read(bytes: &[u8], options: &TextOptions) -> Result<(ReadResult, Encoding, u8), Error> {
    let result = read_with_details(bytes, options)?;
    Ok((result.read, result.encoding, result.separator))
}
pub fn read_with_details(bytes: &[u8], options: &TextOptions) -> Result<TextImport, Error> {
    let decoded = decode_with_warnings(bytes, options.encoding)?;
    let text = decoded.text;
    let encoding = decoded.encoding;
    let separator = options.delimiter.unwrap_or_else(|| delimiter(&text));
    let checked = check::check(&text, separator, &decoded.replacement_offsets)?;
    if !matches!(separator, b',' | b';' | b'\t' | b'|') {
        return Err(Error::Unsupported("delimiter".to_owned()));
    }
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(separator)
        .from_reader(text.as_bytes());
    let mut cells = Vec::new();
    let mut styles = StyleTable::default();
    let mut typing_warnings = Vec::new();
    let (mut source_rows, mut source_columns) = (0, 0);
    for (row, record) in reader.records().enumerate() {
        if row >= MAX_ROW as usize {
            return Err(Error::Limit("worksheet rows"));
        }
        let record = record.map_err(|e| Error::Corrupt(e.to_string()))?;
        if record.len() > MAX_COLUMN as usize {
            return Err(Error::Limit("worksheet columns"));
        }
        source_rows = row + 1;
        source_columns = source_columns.max(record.len());
        for (col, field) in record.iter().enumerate() {
            if field.chars().count() > 32767 {
                return Err(Error::Limit("32767 characters per field"));
            }
            if field.is_empty() {
                continue;
            }
            let kind = options
                .column_types
                .get(&(col + 1))
                .copied()
                .unwrap_or_default();
            let Some(typed) = typing::field(
                field,
                kind,
                options.conventions,
                options.all_text || options.text_columns.contains(&(col + 1)),
            ) else {
                continue;
            };
            if cells.len() >= MAX_CELLS {
                return Err(Error::Limit("2000000 imported cells"));
            }
            let address = CellAddr::new(row as u32 + 1, col as u32 + 1)
                .map_err(|e| Error::Corrupt(e.to_string()))?;
            if typed.mismatch {
                if typing_warnings.len() >= MAX_TYPING_WARNINGS {
                    return Err(Error::Limit("10000 column typing warnings"));
                }
                typing_warnings.push(crate::Warning {
                    kind: crate::WarningKind::Unreadable,
                    location: format!("Trang 1!{address}"),
                    detail_key: "Value does not match the chosen column type; kept as text",
                });
            }
            let style = Style {
                num_fmt: vietcell_core::style::NumFmt::new(typing::format_code(typed.hint)),
                ..Style::default()
            };
            cells.push(FileCell {
                address,
                value: typed.value,
                formula: None,
                array_range: None,
                style: styles.intern(style),
                hyperlink: None,
            });
        }
    }
    let mut warnings = vec![crate::Warning {
        kind: crate::WarningKind::Notice,
        location: if options.encoding == Encoding::Auto {
            format!(
                "{} ({}%)",
                encoding.label(),
                detect_encoding(bytes)?.confidence
            )
        } else {
            encoding.label().to_owned()
        },
        detail_key: if options.encoding == Encoding::Auto {
            "Text encoding used (detection confidence is an estimate)"
        } else {
            "Text encoding chosen"
        },
    }];
    warnings.extend(typing_warnings);
    if let Some((row, column)) = checked.mixed_line_endings {
        let at = CellAddr::new(row, column).map_err(|e| Error::Corrupt(e.to_string()))?;
        warnings.push(crate::Warning {
            kind: crate::WarningKind::Notice,
            location: format!("Trang 1!{at}"),
            detail_key: "Mixed line endings were accepted in this text file",
        });
    }
    for (row, col) in checked.replacement_cells {
        let at = CellAddr::new(row, col).map_err(|e| Error::Corrupt(e.to_string()))?;
        warnings.push(crate::Warning {
            kind: crate::WarningKind::Unreadable,
            location: format!("Trang 1!{at}"),
            detail_key: "Undecodable input was replaced in this cell",
        });
    }
    Ok(TextImport {
        read: ReadResult {
            form: None,
            workbook: FileWorkbook {
                names: Vec::new(),
                manual_calculation: false,
                sheets: vec![FileSheet {
                    layout: Default::default(),
                    notes: Default::default(),
                    name: "Trang 1".to_owned(),
                    cells,
                    state: SheetState::Visible,
                    tab_colour: None,
                }],
                date_system: options.conventions.date_system,
                theme: Theme::default(),
                styles,
            },
            warnings,
            format: "csv",
        },
        encoding,
        separator,
        source_rows,
        source_columns,
    })
}
pub fn write(sheet: &FileSheet, separator: u8, bom: bool) -> Result<Vec<u8>, Error> {
    let bottom = sheet
        .cells
        .iter()
        .map(|c| c.address.row())
        .max()
        .unwrap_or(0);
    let right = sheet
        .cells
        .iter()
        .map(|c| c.address.column())
        .max()
        .unwrap_or(0);
    if u64::from(bottom) * u64::from(right) > MAX_CELLS as u64 {
        return Err(Error::Limit("2000000 exported delimited fields"));
    }
    let map: BTreeMap<_, _> = sheet
        .cells
        .iter()
        .map(|c| ((c.address.row(), c.address.column()), &c.value))
        .collect();
    let mut writer = csv::WriterBuilder::new()
        .delimiter(separator)
        .terminator(csv::Terminator::CRLF)
        .from_writer(Vec::new());
    for row in 1..=bottom {
        let fields =
            (1..=right).map(
                |col| match map.get(&(row, col)).copied().unwrap_or(&Value::Blank) {
                    Value::Blank => String::new(),
                    Value::Number(n) => n.to_string().replace('.', ","),
                    Value::Text(s) => s.clone(),
                    Value::Logical(b) => if *b { "TRUE" } else { "FALSE" }.to_owned(),
                    Value::Error(e) => e.interchange_text().to_owned(),
                },
            );
        writer
            .write_record(fields)
            .map_err(|e| Error::Corrupt(e.to_string()))?;
    }
    let data = writer
        .into_inner()
        .map_err(|e| Error::Corrupt(e.to_string()))?;
    if bom {
        let mut bytes = Vec::with_capacity(data.len() + 3);
        bytes.extend_from_slice(&[0xef, 0xbb, 0xbf]);
        bytes.extend(data);
        Ok(bytes)
    } else {
        Ok(data)
    }
}
