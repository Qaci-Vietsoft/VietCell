//! Lazy bounded export adapted from GridCraft's MIT CSV writer and craft-csv quoting.
//! Copyright (c) 2026 ArtCraft Team and the GridCraft/craft-libs contributors.
//! Required notices and pinned source hashes are recorded in ATTRIBUTION.md and third_party.
use super::{Encoding, write_encoding as codec};
use crate::{Error, FileSheet, MAX_CELLS};
use std::{borrow::Cow, collections::BTreeMap};
use unicode_normalization::UnicodeNormalization;
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW},
    value::Value,
};

pub const MAX_EXPORT_BYTES: usize = crate::MAX_FILE_BYTES;
pub const MAX_EXPORT_ISSUES: usize = 10_000;
#[derive(Clone, Copy, Debug)]
pub struct WriteOptions {
    pub encoding: Encoding,
    pub delimiter: u8,
    pub bom: bool,
    pub decimal_separator: char,
}
impl Default for WriteOptions {
    fn default() -> Self {
        Self {
            encoding: Encoding::Utf8,
            delimiter: b';',
            bom: false,
            decimal_separator: ',',
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportIssueKind {
    Unrepresentable,
    Nul,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportIssue {
    pub cell: CellAddr,
    pub kind: ExportIssueKind,
}
#[derive(Debug, PartialEq, Eq)]
pub enum WriteError {
    Format(Error),
    Cells(Vec<ExportIssue>),
}
impl From<Error> for WriteError {
    fn from(error: Error) -> Self {
        Self::Format(error)
    }
}
impl std::fmt::Display for WriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Format(error) => error.fmt(f),
            Self::Cells(cells) => write!(
                f,
                "{} cells cannot be exported with these text settings",
                cells.len()
            ),
        }
    }
}
impl std::error::Error for WriteError {}
pub struct TextExport {
    pub bytes: Vec<u8>,
    pub normalized_cells: Vec<CellAddr>,
}
fn limit() -> Error {
    Error::Limit("128 MiB text export")
}
fn append(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), Error> {
    let needed = out.len().checked_add(bytes.len()).ok_or_else(limit)?;
    if needed > MAX_EXPORT_BYTES {
        return Err(limit());
    }
    if out.capacity() < needed {
        let capacity = out
            .capacity()
            .max(8192)
            .saturating_mul(2)
            .min(MAX_EXPORT_BYTES)
            .max(needed);
        out.try_reserve_exact(capacity - out.len())
            .map_err(|_| Error::Limit("text export allocation"))?;
    }
    out.extend_from_slice(bytes);
    Ok(())
}
fn check_line(line: &mut usize, text: &str) -> Result<(), Error> {
    for part in text.split_inclusive(['\r', '\n']) {
        let ended = part.ends_with(['\r', '\n']);
        let size = part.len() - usize::from(ended);
        if size > (4 * 1024 * 1024usize).saturating_sub(*line) {
            return Err(Error::Limit("4 MiB delimited line"));
        }
        *line += size;
        if ended {
            *line = 0;
        }
    }
    Ok(())
}
fn quoted(text: &str) -> Result<String, Error> {
    let size = text
        .len()
        .checked_add(text.bytes().filter(|&b| b == b'"').count())
        .and_then(|n| n.checked_add(2))
        .ok_or_else(limit)?;
    let mut result = String::new();
    result
        .try_reserve_exact(size)
        .map_err(|_| Error::Limit("text export allocation"))?;
    result.push('"');
    for c in text.chars() {
        if c == '"' {
            result.push('"');
        }
        result.push(c);
    }
    result.push('"');
    Ok(result)
}
fn encoded_piece(out: &mut Vec<u8>, text: &str, encoding: Encoding) -> Result<(), Error> {
    let bytes = codec::encode(text, encoding)?.ok_or(Error::InvalidEncoding)?;
    append(out, &bytes)
}
/// The formatter is called one cell at a time, after extent checks and before output budgets.
/// New exports quote every field so delimiter-like text cannot defeat automatic detection.
pub fn write_with(
    extent: (u32, u32),
    options: &WriteOptions,
    format: impl FnMut(CellAddr) -> String,
) -> Result<TextExport, WriteError> {
    write_mode(extent, options, format, true)
}
fn write_mode(
    extent: (u32, u32),
    options: &WriteOptions,
    mut format: impl FnMut(CellAddr) -> String,
    always_quote: bool,
) -> Result<TextExport, WriteError> {
    let (rows, columns) = extent;
    if rows > MAX_ROW || columns > MAX_COLUMN {
        return Err(Error::Limit("worksheet dimensions").into());
    }
    if u64::from(rows) * u64::from(columns) > MAX_CELLS as u64 {
        return Err(Error::Limit("2000000 exported delimited fields").into());
    }
    if (rows == 0) != (columns == 0) {
        return Err(Error::Corrupt("incomplete text export dimensions".into()).into());
    }
    if !matches!(options.delimiter, b',' | b';' | b'\t' | b'|') {
        return Err(Error::Unsupported("delimiter".into()).into());
    }
    if options.encoding == Encoding::Auto {
        return Err(Error::Unsupported("automatic text export encoding".into()).into());
    }
    if options.bom && codec::legacy_encoding(options.encoding) {
        return Err(Error::Unsupported("byte-order mark for legacy encoding".into()).into());
    }
    let mut bytes = Vec::new();
    if options.bom {
        let mark: &[u8] = match options.encoding {
            Encoding::Utf8 => &[0xef, 0xbb, 0xbf],
            Encoding::Utf16Le => &[0xff, 0xfe],
            Encoding::Utf16Be => &[0xfe, 0xff],
            _ => &[],
        };
        append(&mut bytes, mark)?;
    }
    let (mut line, mut normalized_cells, mut issues) = (0usize, Vec::new(), Vec::new());
    let separator = char::from(options.delimiter).to_string();
    for row in 1..=rows {
        for column in 1..=columns {
            if column > 1 {
                check_line(&mut line, &separator)?;
                encoded_piece(&mut bytes, &separator, options.encoding)?;
            }
            let cell = CellAddr::new(row, column).map_err(|e| Error::Corrupt(e.to_string()))?;
            let source = format(cell);
            if source.chars().take(32768).count() > 32767 {
                return Err(Error::Limit("32767 exported field characters").into());
            }
            let value = if codec::legacy_encoding(options.encoding) {
                Cow::Owned(source.nfc().collect::<String>())
            } else {
                Cow::Borrowed(source.as_str())
            };
            if value.chars().take(32768).count() > 32767 {
                return Err(Error::Limit("32767 exported field characters").into());
            }
            let invalid = if value.contains('\0') {
                Some(ExportIssueKind::Nul)
            } else if codec::legacy_encoding(options.encoding) {
                match codec::encode(&value, options.encoding)? {
                    Some(encoded) if codec::roundtrips(&value, &encoded, options.encoding) => None,
                    _ => Some(ExportIssueKind::Unrepresentable),
                }
            } else {
                None
            };
            if invalid.is_some() || value.as_ref() != source {
                if issues.len() + normalized_cells.len() >= MAX_EXPORT_ISSUES {
                    return Err(Error::Limit("10000 text export issues").into());
                }
                if let Some(kind) = invalid {
                    issues.push(ExportIssue { cell, kind });
                } else {
                    normalized_cells.push(cell);
                }
            }
            let field = if always_quote
                || (row == 1 && column == 1 && value.starts_with('\u{feff}'))
                || (columns == 1 && value.is_empty())
            {
                quoted(&value)?
            } else {
                let mut field = String::new();
                craft_csv::push_field(&mut field, &value, char::from(options.delimiter));
                field
            };
            check_line(&mut line, &field)?;
            // Invalid cells only get an internal placeholder. The entire buffer is discarded
            // on error, and no replacement bytes can become a published export.
            encoded_piece(
                &mut bytes,
                if invalid.is_some() { "\"\"" } else { &field },
                options.encoding,
            )?;
        }
        check_line(&mut line, "\r\n")?;
        encoded_piece(&mut bytes, "\r\n", options.encoding)?;
    }
    if !issues.is_empty() {
        return Err(WriteError::Cells(issues));
    }
    Ok(TextExport {
        bytes,
        normalized_cells,
    })
}
pub fn write_values(sheet: &FileSheet, options: &WriteOptions) -> Result<TextExport, WriteError> {
    write_values_mode(sheet, options, true)
}
pub(super) fn write_values_mode(
    sheet: &FileSheet,
    options: &WriteOptions,
    always_quote: bool,
) -> Result<TextExport, WriteError> {
    let rows = sheet
        .cells
        .iter()
        .map(|c| c.address.row())
        .max()
        .unwrap_or(0);
    let columns = sheet
        .cells
        .iter()
        .map(|c| c.address.column())
        .max()
        .unwrap_or(0);
    let cells: BTreeMap<_, _> = sheet.cells.iter().map(|c| (c.address, &c.value)).collect();
    write_mode(
        (rows, columns),
        options,
        |cell| match cells.get(&cell).copied().unwrap_or(&Value::Blank) {
            Value::Blank => String::new(),
            Value::Text(text) => text.clone(),
            Value::Number(n) => n
                .to_string()
                .replace('.', &options.decimal_separator.to_string()),
            Value::Logical(b) => if *b { "TRUE" } else { "FALSE" }.into(),
            Value::Error(e) => e.interchange_text().into(),
        },
        always_quote,
    )
}
