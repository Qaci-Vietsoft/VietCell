//! Bounded delimited-text exchange. Imported fields are values or inert text, never formulas.
use crate::{
    Error, FileCell, FileSheet, FileWorkbook, MAX_CELLS, MAX_FILE_BYTES, ReadResult, SheetState,
};
use std::collections::BTreeMap;
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW},
    serial::DateSystem,
    style::{Style, StyleTable, Theme},
    typed_input::{self, EntryConventions, FormatHint, TypedEntry},
    value::Value,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Auto,
    Utf8,
    Utf16Le,
    Utf16Be,
    Windows1258,
}
impl Encoding {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Utf8 => "UTF-8",
            Self::Utf16Le => "UTF-16LE",
            Self::Utf16Be => "UTF-16BE",
            Self::Windows1258 => "Windows-1258",
        }
    }
}
pub struct TextOptions {
    pub encoding: Encoding,
    pub delimiter: Option<u8>,
    pub all_text: bool,
    pub text_columns: Vec<usize>,
}

/// Tab-separated clipboard cells. Quoted tabs, line breaks and trailing blank fields survive.
pub fn clipboard_rows(input: &str) -> Result<Vec<Vec<String>>, Error> {
    if input.len() > 16 * 1024 * 1024 {
        return Err(Error::Limit("16 MiB clipboard"));
    }
    if input.contains('\0') {
        return Err(Error::Corrupt("NUL in clipboard text".into()));
    }
    check_text(input, b'\t')?;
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
        }
    }
}
pub fn decode(bytes: &[u8], encoding: Encoding) -> Result<(String, Encoding), Error> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(Error::Limit("128 MiB input"));
    }
    let selected = if encoding != Encoding::Auto {
        encoding
    } else if bytes.starts_with(&[0xff, 0xfe]) {
        Encoding::Utf16Le
    } else if bytes.starts_with(&[0xfe, 0xff]) {
        Encoding::Utf16Be
    } else if std::str::from_utf8(bytes).is_ok() {
        Encoding::Utf8
    } else {
        Encoding::Windows1258
    };
    let decoder = match selected {
        Encoding::Utf16Le => encoding_rs::UTF_16LE,
        Encoding::Utf16Be => encoding_rs::UTF_16BE,
        Encoding::Windows1258 => encoding_rs::WINDOWS_1258,
        _ => encoding_rs::UTF_8,
    };
    let (text, _, errors) = decoder.decode(bytes);
    if errors {
        return Err(Error::InvalidEncoding);
    }
    let text = text.trim_start_matches('\u{feff}').to_owned();
    if text.contains('\0') {
        return Err(Error::Corrupt("NUL in delimited text".to_owned()));
    }
    Ok((text, selected))
}
pub fn delimiter(text: &str) -> u8 {
    let mut counts = [0usize; 3];
    let mut quoted = false;
    for c in text.chars().take(64_000) {
        if c == '"' {
            quoted = !quoted;
        } else if !quoted {
            match c {
                ',' => {
                    if let Some(n) = counts.get_mut(0) {
                        *n += 1;
                    }
                }
                ';' => {
                    if let Some(n) = counts.get_mut(1) {
                        *n += 1;
                    }
                }
                '\t' => {
                    if let Some(n) = counts.get_mut(2) {
                        *n += 1;
                    }
                }
                '\n' | '\r' => break,
                _ => {}
            }
        }
    }
    (*b",;\t")
        .into_iter()
        .zip(counts)
        .max_by_key(|(_, count)| *count)
        .map_or(b',', |(d, _)| d)
}
fn check_text(text: &str, separator: u8) -> Result<(), Error> {
    let mut quoted = false;
    let mut field_len = 0usize;
    let mut line_len = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            if quoted && chars.peek() == Some(&'"') {
                chars.next();
            } else {
                quoted = !quoted;
            }
        }
        field_len = if !quoted && (c == char::from(separator) || matches!(c, '\n' | '\r')) {
            0
        } else {
            field_len + 1
        };
        line_len = if c == '\n' {
            0
        } else {
            line_len + c.len_utf8()
        };
        if field_len > 32767 {
            return Err(Error::Limit("32767 characters per field"));
        }
        if line_len > 4 * 1024 * 1024 {
            return Err(Error::Limit("4 MiB delimited line"));
        }
    }
    if quoted {
        return Err(Error::Corrupt("unclosed quoted field".to_owned()));
    }
    Ok(())
}
pub fn read(bytes: &[u8], options: &TextOptions) -> Result<(ReadResult, Encoding, u8), Error> {
    let (text, encoding) = decode(bytes, options.encoding)?;
    let separator = options.delimiter.unwrap_or_else(|| delimiter(&text));
    check_text(&text, separator)?;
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
    for (row, record) in reader.records().enumerate() {
        if row >= MAX_ROW as usize {
            return Err(Error::Limit("worksheet rows"));
        }
        let record = record.map_err(|e| Error::Corrupt(e.to_string()))?;
        if record.len() > MAX_COLUMN as usize {
            return Err(Error::Limit("worksheet columns"));
        }
        for (col, field) in record.iter().enumerate() {
            if field.chars().count() > 32767 {
                return Err(Error::Limit("32767 characters per field"));
            }
            if field.is_empty() {
                continue;
            }
            if cells.len() >= MAX_CELLS {
                return Err(Error::Limit("2000000 imported cells"));
            }
            let identifier = field.bytes().all(|b| b.is_ascii_digit())
                && (field.len() > 15 || (field.len() > 1 && field.starts_with('0')));
            let (entry, hint) = if options.all_text
                || options.text_columns.contains(&(col + 1))
                || identifier
                || field.starts_with('=')
                || field.starts_with('@')
            {
                (Value::text(field), FormatHint::General)
            } else {
                match typed_input::resolve(field, EntryConventions::VIETNAMESE) {
                    TypedEntry::Value { value, hint } => (value, hint),
                    TypedEntry::Formula { .. } => (Value::text(field), FormatHint::General),
                }
            };
            let mut style = Style::default();
            style.num_fmt = match hint {
                FormatHint::Date(_) => vietcell_core::style::NumFmt::new("dd/mm/yyyy"),
                FormatHint::Time => vietcell_core::style::NumFmt::new("hh:mm:ss"),
                FormatHint::DateTime(_) => vietcell_core::style::NumFmt::new("dd/mm/yyyy hh:mm:ss"),
                FormatHint::Percent => vietcell_core::style::NumFmt::new("0.00%"),
                _ => Default::default(),
            };
            cells.push(FileCell {
                address: CellAddr::new(row as u32 + 1, col as u32 + 1)
                    .map_err(|e| Error::Corrupt(e.to_string()))?,
                value: entry,
                formula: None,
                array_range: None,
                style: styles.intern(style),
                hyperlink: None,
            });
        }
    }
    Ok((
        ReadResult {
            workbook: FileWorkbook {
                names: Vec::new(),
                manual_calculation: false,
                sheets: vec![FileSheet {
                    name: "Trang 1".to_owned(),
                    cells,
                    state: SheetState::Visible,
                    tab_colour: None,
                }],
                date_system: DateSystem::Y1900,
                theme: Theme::default(),
                styles,
            },
            warnings: Vec::new(),
            format: "csv",
        },
        encoding,
        separator,
    ))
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
