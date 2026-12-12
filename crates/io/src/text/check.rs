//! Preflight before the CSV library can allocate an enormous field/column record.
use crate::Error;
use std::collections::BTreeSet;
use vietcell_core::addr::{MAX_COLUMN, MAX_ROW};
pub(super) struct Report {
    pub replacement_cells: BTreeSet<(u32, u32)>,
    pub mixed_line_endings: Option<(u32, u32)>,
}
pub(super) fn check(text: &str, separator: u8, replacements: &[usize]) -> Result<Report, Error> {
    if text
        .split(['\r', '\n'])
        .any(|line| line.len() > 4 * 1024 * 1024)
    {
        return Err(Error::Limit("4 MiB delimited line"));
    }
    let (mut row, mut column) = (1u32, 1u32);
    let (mut quoted, mut field_start, mut record_started) = (false, true, false);
    let mut field_len = 0usize;
    let mut chars = text.char_indices().peekable();
    let mut replacements = replacements.iter().peekable();
    let mut bad = BTreeSet::new();
    let mut after_quote = false;
    let mut first_ending = None;
    let mut mixed_line_endings = None;
    while let Some((offset, c)) = chars.next() {
        if replacements.peek().is_some_and(|&&at| at == offset) {
            bad.insert((row, column));
            replacements.next();
        }
        if quoted && c == '"' {
            if chars.peek().is_some_and(|(_, next)| *next == '"') {
                chars.next();
                field_len += 1;
            } else {
                quoted = false;
                after_quote = true;
            }
        } else if field_start && c == '"' {
            quoted = true;
            field_start = false;
            record_started = true;
        } else if !quoted && c == char::from(separator) {
            column += 1;
            if column > MAX_COLUMN {
                return Err(Error::Limit("worksheet columns"));
            }
            field_len = 0;
            field_start = true;
            after_quote = false;
            record_started = true;
        } else if !quoted && matches!(c, '\r' | '\n') {
            let crlf = c == '\r' && chars.peek().is_some_and(|(_, next)| *next == '\n');
            let ending = if crlf {
                2
            } else if c == '\r' {
                1
            } else {
                0
            };
            if first_ending.is_some_and(|first| first != ending) && mixed_line_endings.is_none() {
                mixed_line_endings = Some((row, column));
            }
            first_ending.get_or_insert(ending);
            if crlf {
                chars.next();
            }
            if record_started {
                row += 1;
            }
            column = 1;
            field_len = 0;
            field_start = true;
            after_quote = false;
            record_started = false;
        } else {
            if after_quote {
                return Err(Error::Corrupt(format!(
                    "unexpected text after closing quote at row {row}, column {column}"
                )));
            }
            field_len += 1;
            field_start = false;
            record_started = true;
        }
        if record_started && row > MAX_ROW {
            return Err(Error::Limit("worksheet rows"));
        }
        if field_len > 32767 {
            return Err(Error::Limit("32767 characters per field"));
        }
    }
    if quoted {
        return Err(Error::Corrupt("unclosed quoted field".into()));
    }
    Ok(Report {
        replacement_cells: bad,
        mixed_line_endings,
    })
}
