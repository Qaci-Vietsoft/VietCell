//! Data cleanup, Text to Columns, and Flash Fill commands:
//! - `data.textToColumns`
//! - `data.flashFill`, `edit.flashFill`
//! - `data.trimWhitespace`
//! - `data.cleanupSuggestions`
//! - `data.columnStats`

use super::*;
use std::collections::HashSet;
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    coerce::NumericConventions,
    ord::search_key,
    typed_input::{self, DateOrder, EntryConventions, TypedEntry},
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{Workbook, cells::CellContent};

const MAX_CLEANUP_CELLS: u64 = 200_000;

const T2C_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional(
        "range",
        ParamKind::Text,
        t!("Source range; empty uses selection"),
        "",
    ),
    ParamSpec::choice(
        "mode",
        t!("Split mode"),
        &["delimited", "fixedWidth"],
        Some("delimited"),
    ),
    ParamSpec::optional("delimiter", ParamKind::Text, t!("Delimiter character"), ","),
    ParamSpec::optional(
        "consecutive",
        ParamKind::Logical,
        t!("Treat consecutive delimiters as one"),
        "false",
    ),
    ParamSpec::optional("qualifier", ParamKind::Text, t!("Text qualifier"), "\""),
    ParamSpec::optional(
        "breaks",
        ParamKind::Text,
        t!("Comma-separated fixed-width break positions"),
        "",
    ),
    ParamSpec::optional(
        "destination",
        ParamKind::Text,
        t!("Destination top-left cell"),
        "",
    ),
    ParamSpec::optional(
        "overwrite",
        ParamKind::Logical,
        t!("Overwrite existing destination cells"),
        "false",
    ),
    ParamSpec::optional(
        "keepText",
        ParamKind::Logical,
        t!("Keep all split columns as text"),
        "false",
    ),
    ParamSpec::optional(
        "columnTypes",
        ParamKind::Text,
        t!("Per-column types, e.g. 1:text,2:general"),
        "",
    ),
];

const FLASH_FILL_PARAMS: &[ParamSpec] = &[ParamSpec::optional(
    "range",
    ParamKind::Text,
    t!("Target column range; empty uses selection"),
    "",
)];

const RANGE_ONLY_PARAMS: &[ParamSpec] = &[ParamSpec::optional(
    "range",
    ParamKind::Text,
    t!("Target range; empty uses selection"),
    "",
)];

fn resolve_range(w: &dyn Workspace, p: &ValidatedParams) -> Result<RangeAddr, Outcome> {
    let requested = p
        .text("range")
        .map_or(String::new(), |v| v.value().trim().to_owned());
    if !requested.is_empty() {
        return requested
            .parse::<RangeAddr>()
            .map_err(|e| Outcome::failed(e.to_string()));
    }
    let Some(selection) = w.selection() else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    if let Some(area) = selection.areas.first() {
        Ok(*area)
    } else {
        Ok(RangeAddr::new(selection.active_cell, selection.active_cell))
    }
}

fn check_cell_limit(range: RangeAddr) -> Result<(), Outcome> {
    let count = u64::from(range.row_count()).saturating_mul(u64::from(range.column_count()));
    if count > MAX_CLEANUP_CELLS {
        return Err(Outcome::failed_with(
            t!("A data operation reads at most {limit} cells; this block has {count}"),
            [
                ("limit", MAX_CLEANUP_CELLS.to_string()),
                ("count", count.to_string()),
            ],
        ));
    }
    Ok(())
}

/// How typed or pasted text is read: the active data locale's decimal mark and date order.
pub(crate) fn entry_conventions(w: &dyn Workspace) -> EntryConventions {
    let vietnamese = w.locale().is_none_or(|l| l.tag() == "vi-VN");
    let date_system = w.date_system().unwrap_or_default();
    if vietnamese {
        EntryConventions {
            date_system,
            ..EntryConventions::VIETNAMESE
        }
    } else {
        EntryConventions {
            numeric: NumericConventions::DOT_DECIMAL,
            date_order: DateOrder::MonthDayYear,
            date_system,
        }
    }
}

/// The number format given to a date (or date-time) typed under `conventions`.
pub(crate) fn entry_date_format(conventions: EntryConventions, with_time: bool) -> &'static str {
    match (conventions.date_order, with_time) {
        (DateOrder::MonthDayYear, false) => "m/d/yyyy",
        (DateOrder::MonthDayYear, true) => "m/d/yyyy h:mm:ss",
        (_, false) => "dd/mm/yyyy",
        (_, true) => "dd/mm/yyyy hh:mm:ss",
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ColType {
    General,
    Text,
    Skip,
}

fn parse_column_types(spec: &str) -> Result<Vec<(usize, ColType)>, Outcome> {
    let mut out = Vec::new();
    for part in spec.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((idx_str, kind_str)) = trimmed.split_once(':') else {
            return Err(Outcome::failed(t!("Invalid column type specification")));
        };
        let idx = idx_str
            .trim()
            .parse::<usize>()
            .map_err(|_| Outcome::failed(t!("Invalid column type specification")))?;
        if idx == 0 {
            return Err(Outcome::failed(t!("Invalid column type specification")));
        }
        let kind = match kind_str.trim().to_ascii_lowercase().as_str() {
            "text" | "@" => ColType::Text,
            "skip" | "ignore" => ColType::Skip,
            "general" | "" => ColType::General,
            _ => return Err(Outcome::failed(t!("Invalid column type specification"))),
        };
        out.push((idx - 1, kind));
    }
    Ok(out)
}

fn parse_breaks(spec: &str) -> Result<Vec<usize>, Outcome> {
    let mut breaks = Vec::new();
    let mut prev = 0usize;
    for part in spec.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let pos = trimmed
            .parse::<usize>()
            .map_err(|_| Outcome::failed(t!("Break positions must be strictly increasing.")))?;
        if pos == 0 || pos <= prev {
            return Err(Outcome::failed(t!(
                "Break positions must be strictly increasing."
            )));
        }
        prev = pos;
        breaks.push(pos);
    }
    if breaks.is_empty() {
        return Err(Outcome::failed(t!(
            "Break positions must be strictly increasing."
        )));
    }
    Ok(breaks)
}

fn split_delimited(
    text: &str,
    delims: &[char],
    consecutive: bool,
    quote: Option<char>,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    let mut last_delim = false;
    let mut at_start = true;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(q) = quote
            && c == q
            && (in_q || at_start)
        {
            at_start = false;
            last_delim = false;
            if in_q && chars.peek() == Some(&q) {
                cur.push(q);
                chars.next();
            } else {
                in_q = !in_q;
            }
            continue;
        }
        if !in_q && delims.contains(&c) {
            if consecutive && last_delim {
                continue;
            }
            out.push(std::mem::take(&mut cur));
            last_delim = true;
            at_start = true;
            continue;
        }
        last_delim = false;
        at_start = false;
        cur.push(c);
    }
    out.push(cur);
    out
}

fn split_fixed_width(text: &str, breaks: &[usize]) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut cuts = Vec::with_capacity(breaks.len() + 2);
    cuts.push(0);
    for &b in breaks {
        if b < chars.len() {
            cuts.push(b);
        }
    }
    cuts.push(chars.len());
    cuts.windows(2)
        .map(|w| match (w.first(), w.get(1)) {
            (Some(&start), Some(&end)) => chars
                .get(start..end)
                .map(|s| s.iter().collect())
                .unwrap_or_default(),
            _ => String::new(),
        })
        .collect()
}

fn decode_delimiter(raw: &str) -> Vec<char> {
    if raw.is_empty() {
        return vec![','];
    }
    if raw == "\\t" {
        return vec!['\t'];
    }
    raw.chars().collect()
}

fn text_to_columns(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let source = match resolve_range(w, p) {
        Ok(r) => r,
        Err(o) => return o,
    };
    if let Err(o) = check_cell_limit(source) {
        return o;
    }
    let mode = p.choice("mode").map_or("delimited", |c| c.value());
    let delims = decode_delimiter(p.text("delimiter").map_or(",", |t| t.value()));
    let consecutive = p.logical("consecutive").is_ok_and(|b| b.value());
    let quote_raw = p.text("qualifier").map_or("\"", |t| t.value());
    let quote = if quote_raw.is_empty() || quote_raw.eq_ignore_ascii_case("none") {
        None
    } else {
        quote_raw.chars().next()
    };
    let breaks = if mode == "fixedWidth" {
        let raw = p.text("breaks").map_or("", |t| t.value());
        match parse_breaks(raw) {
            Ok(b) => Some(b),
            Err(o) => return o,
        }
    } else {
        None
    };
    let dest = {
        let raw = p.text("destination").map_or("", |t| t.value().trim());
        if raw.is_empty() {
            match CellAddr::new(source.top_row(), source.left_column()) {
                Ok(a) => a,
                Err(e) => return Outcome::failed(e.to_string()),
            }
        } else if let Ok(addr) = raw.parse::<CellAddr>() {
            addr
        } else if let Ok(r) = raw.parse::<RangeAddr>() {
            match CellAddr::new(r.top_row(), r.left_column()) {
                Ok(a) => a,
                Err(e) => return Outcome::failed(e.to_string()),
            }
        } else {
            return Outcome::failed(t!("Invalid destination cell"));
        }
    };
    let overwrite = p.logical("overwrite").is_ok_and(|b| b.value());
    let keep_text = p.logical("keepText").is_ok_and(|b| b.value());
    let col_types = match parse_column_types(p.text("columnTypes").map_or("", |t| t.value())) {
        Ok(ct) => ct,
        Err(o) => return o,
    };

    let conventions = entry_conventions(w);
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    let mut writes: Vec<(CellAddr, Option<Value>)> = Vec::new();
    {
        let Some(sheet) = book.sheet(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        let src_col = source.left_column();
        for (row_off, row) in (source.top_row()..=source.bottom_row()).enumerate() {
            let Ok(src_addr) = CellAddr::new(row, src_col) else {
                return Outcome::failed(t!("The block leaves the grid"));
            };
            let cell_val = sheet.cells.get(src_addr).cached_value();
            let text = if matches!(cell_val, Value::Blank) {
                String::new()
            } else {
                vietcell_model::display::plain(cell_val)
            };
            let parts = match &breaks {
                Some(b) => split_fixed_width(&text, b),
                None => split_delimited(&text, &delims, consecutive, quote),
            };
            for (col_off, part) in parts.into_iter().enumerate() {
                let Some(dest_row) = dest.row().checked_add(row_off as u32) else {
                    return Outcome::failed(t!("The block leaves the grid"));
                };
                let Some(dest_col) = dest.column().checked_add(col_off as u32) else {
                    return Outcome::failed(t!("The block leaves the grid"));
                };
                let Ok(dest_addr) = CellAddr::new(dest_row, dest_col) else {
                    return Outcome::failed(t!("The block leaves the grid"));
                };
                let col_type = col_types
                    .iter()
                    .find(|(idx, _)| *idx == col_off)
                    .map(|(_, kind)| *kind)
                    .unwrap_or(ColType::General);
                if col_type == ColType::Skip {
                    continue;
                }
                if !overwrite {
                    let is_same_source = dest.row() == source.top_row()
                        && dest.column() == source.left_column()
                        && col_off == 0;
                    if !is_same_source
                        && !matches!(sheet.cells.get(dest_addr).cached_value(), Value::Blank)
                    {
                        return Outcome::failed(t!("Destination range already contains data."));
                    }
                }
                let value = if part.is_empty() {
                    None
                } else if keep_text || col_type == ColType::Text {
                    Some(Value::text(part))
                } else {
                    match typed_input::resolve(&part, conventions) {
                        TypedEntry::Value { value, .. } => Some(value),
                        TypedEntry::Formula { .. } => Some(Value::text(part)),
                    }
                };
                writes.push((dest_addr, value));
            }
        }
    }

    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    for (addr, value) in writes {
        let mut cell = match sheet.cells.get(addr).try_clone() {
            Ok(c) => c,
            Err(e) => return Outcome::failed(e.to_string()),
        };
        cell.content = CellContent::Value(value.unwrap_or(Value::Blank));
        if let Err(e) = sheet.cells.set(addr, cell) {
            return Outcome::failed(e.to_string());
        }
    }
    Outcome::Done
}

// ---------------------------------------------------------------- Flash Fill

#[derive(Clone, Debug, PartialEq)]
enum Piece {
    Lit(String),
    Tok(i32, Case),
    Initial(i32, Case),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Case {
    Same,
    Upper,
    Lower,
    Proper,
}

#[derive(Clone, Debug)]
enum Program {
    WholeCase(Case),
    Pieces(Vec<Piece>),
}

fn tokens(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect()
}

fn apply_case(s: &str, c: Case) -> String {
    match c {
        Case::Same => s.to_owned(),
        Case::Upper => s.to_uppercase(),
        Case::Lower => s.to_lowercase(),
        Case::Proper => {
            let mut out = String::new();
            for (i, ch) in s.chars().enumerate() {
                if i == 0 {
                    out.extend(ch.to_uppercase());
                } else {
                    out.extend(ch.to_lowercase());
                }
            }
            out
        }
    }
}

impl Program {
    fn apply(&self, src: &str) -> Option<String> {
        match self {
            Self::WholeCase(c) => Some(apply_case(src, *c)),
            Self::Pieces(pieces) => {
                let toks = tokens(src);
                let get = |i: i32| -> Option<&String> {
                    if i >= 0 {
                        toks.get(i as usize)
                    } else {
                        toks.len()
                            .checked_sub(i.unsigned_abs() as usize)
                            .and_then(|j| toks.get(j))
                    }
                };
                let mut out = String::new();
                for p in pieces {
                    match p {
                        Piece::Lit(l) => out.push_str(l),
                        Piece::Tok(i, c) => out.push_str(&apply_case(get(*i)?, *c)),
                        Piece::Initial(i, c) => {
                            let ch = get(*i)?.chars().next()?.to_string();
                            out.push_str(&apply_case(&ch, *c));
                        }
                    }
                }
                Some(out)
            }
        }
    }
}

fn synthesize(src: &str, dst: &str) -> Vec<Program> {
    let mut out = Vec::new();
    for c in [Case::Upper, Case::Lower, Case::Proper, Case::Same] {
        if apply_case(src, c) == dst {
            out.push(Program::WholeCase(c));
        }
    }
    let toks = tokens(src);
    let n = toks.len() as i32;
    for prefer_neg in [false, true] {
        let mut pieces = Vec::new();
        let mut rest = dst;
        let mut guard = 0usize;
        while !rest.is_empty() && guard < 64 {
            guard += 1;
            let mut best: Option<(usize, Piece)> = None;
            for (i, t) in toks.iter().enumerate() {
                let idx = if prefer_neg { i as i32 - n } else { i as i32 };
                for c in [Case::Same, Case::Upper, Case::Lower, Case::Proper] {
                    let cand = apply_case(t, c);
                    if !cand.is_empty()
                        && rest.starts_with(&cand)
                        && best.as_ref().is_none_or(|(l, _)| cand.len() > *l)
                    {
                        best = Some((cand.len(), Piece::Tok(idx, c)));
                    }
                }
            }
            if best.as_ref().is_none_or(|(l, _)| *l <= 1) {
                for (i, t) in toks.iter().enumerate() {
                    let idx = if prefer_neg { i as i32 - n } else { i as i32 };
                    if let Some(ch) = t.chars().next() {
                        for c in [Case::Same, Case::Upper, Case::Lower] {
                            let cand = apply_case(&ch.to_string(), c);
                            if rest.starts_with(&cand) && best.is_none() {
                                best = Some((cand.len(), Piece::Initial(idx, c)));
                            }
                        }
                    }
                }
            }
            match best {
                Some((len, piece)) => {
                    pieces.push(piece);
                    rest = rest.get(len..).unwrap_or("");
                }
                None => {
                    let ch = rest.chars().next().unwrap_or(' ');
                    match pieces.last_mut() {
                        Some(Piece::Lit(l)) => l.push(ch),
                        _ => pieces.push(Piece::Lit(ch.to_string())),
                    }
                    rest = rest.get(ch.len_utf8()..).unwrap_or("");
                }
            }
        }
        out.push(Program::Pieces(pieces));
    }
    out
}

fn learn(examples: &[(String, String)]) -> Option<Program> {
    let (src, dst) = examples.first()?;
    synthesize(src, dst).into_iter().find(|p| {
        examples
            .iter()
            .all(|(s, d)| p.apply(s).as_deref() == Some(d.as_str()))
    })
}

fn flash_fill(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let range = match resolve_range(w, p) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let target_col = range.left_column();
    let Some(src_col) = target_col.checked_sub(1).filter(|&c| c >= 1) else {
        return Outcome::failed(t!("Flash Fill requires a source column to the left."));
    };

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    let mut writes: Vec<(CellAddr, String)> = Vec::new();
    {
        let Some(sheet) = book.sheet(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        let (top, bottom) = if range.row_count() > 1 {
            (range.top_row(), range.bottom_row())
        } else {
            let mut t = range.top_row();
            while t > 1 {
                let Ok(prev) = CellAddr::new(t - 1, src_col) else {
                    break;
                };
                if matches!(sheet.cells.get(prev).cached_value(), Value::Blank) {
                    break;
                }
                t -= 1;
            }
            let mut b = range.bottom_row();
            while b < vietcell_core::addr::MAX_ROW && b.saturating_sub(t) < 100_000 {
                let Ok(next) = CellAddr::new(b + 1, src_col) else {
                    break;
                };
                if matches!(sheet.cells.get(next).cached_value(), Value::Blank) {
                    break;
                }
                b += 1;
            }
            (t, b)
        };

        let mut examples = Vec::new();
        let mut todo = Vec::new();
        for row in top..=bottom {
            let (Ok(src_addr), Ok(dst_addr)) =
                (CellAddr::new(row, src_col), CellAddr::new(row, target_col))
            else {
                return Outcome::failed(t!("The block leaves the grid"));
            };
            let src_val = sheet.cells.get(src_addr).cached_value();
            let dst_val = sheet.cells.get(dst_addr).cached_value();
            if matches!(src_val, Value::Blank) && matches!(dst_val, Value::Blank) {
                continue;
            }
            let src_text = vietcell_model::display::plain(src_val);
            if matches!(dst_val, Value::Blank) {
                todo.push((dst_addr, src_text));
            } else {
                examples.push((src_text, vietcell_model::display::plain(dst_val)));
            }
        }

        if examples.is_empty() {
            return Outcome::failed(t!("Enter at least one example."));
        }
        let Some(program) = learn(&examples) else {
            return Outcome::failed(t!("No consistent pattern found to fill."));
        };
        for (addr, src_text) in todo {
            if let Some(out) = program.apply(&src_text) {
                writes.push((addr, out));
            }
        }
    }

    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    for (addr, text) in writes {
        let mut cell = match sheet.cells.get(addr).try_clone() {
            Ok(c) => c,
            Err(e) => return Outcome::failed(e.to_string()),
        };
        cell.content = CellContent::Value(Value::text(text));
        if let Err(e) = sheet.cells.set(addr, cell) {
            return Outcome::failed(e.to_string());
        }
    }
    Outcome::Done
}

// ---------------------------------------------------------------- Data Cleanup

fn trim_whitespace(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let range = match resolve_range(w, p) {
        Ok(r) => r,
        Err(o) => return o,
    };
    if let Err(o) = check_cell_limit(range) {
        return o;
    }
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    let mut updates: Vec<(CellAddr, String)> = Vec::new();
    {
        let Some(sheet) = book.sheet(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        for row in range.top_row()..=range.bottom_row() {
            for col in range.left_column()..=range.right_column() {
                let Ok(addr) = CellAddr::new(row, col) else {
                    continue;
                };
                if let CellContent::Value(Value::Text(s)) = &sheet.cells.get(addr).content {
                    let cleaned: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
                    if cleaned != s.as_str() {
                        updates.push((addr, cleaned));
                    }
                }
            }
        }
    }

    let count = updates.len();
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    for (addr, cleaned) in updates {
        let mut cell = match sheet.cells.get(addr).try_clone() {
            Ok(c) => c,
            Err(e) => return Outcome::failed(e.to_string()),
        };
        cell.content = CellContent::Value(Value::text(cleaned));
        if let Err(e) = sheet.cells.set(addr, cell) {
            return Outcome::failed(e.to_string());
        }
    }
    Outcome::DoneWithText {
        text: count.to_string(),
        warnings: Vec::new(),
    }
}

fn cleanup_suggestions(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let range = match resolve_range(w, p) {
        Ok(r) => r,
        Err(o) => return o,
    };
    if let Err(o) = check_cell_limit(range) {
        return o;
    }
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    let mut whitespace_cells = 0usize;
    let mut duplicate_rows = 0usize;
    let mut seen_rows: HashSet<Vec<String>> = HashSet::new();
    for row in range.top_row()..=range.bottom_row() {
        let mut row_key = Vec::with_capacity(range.column_count() as usize);
        let mut any_non_blank = false;
        for col in range.left_column()..=range.right_column() {
            let Ok(addr) = CellAddr::new(row, col) else {
                continue;
            };
            let val = sheet.cells.get(addr).cached_value();
            if !matches!(val, Value::Blank) {
                any_non_blank = true;
            }
            if let Value::Text(s) = val {
                let cleaned: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
                if cleaned != s.as_str() {
                    whitespace_cells += 1;
                }
                row_key.push(search_key(&cleaned, false));
            } else {
                row_key.push(vietcell_model::display::plain(val));
            }
        }
        if any_non_blank && !seen_rows.insert(row_key) {
            duplicate_rows += 1;
        }
    }
    Outcome::DoneWithText {
        text: format!(
            "Gợi ý làm sạch: {whitespace_cells} ô có khoảng trắng thừa, {duplicate_rows} hàng trùng lặp"
        ),
        warnings: Vec::new(),
    }
}

fn column_stats(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let range = match resolve_range(w, p) {
        Ok(r) => r,
        Err(o) => return o,
    };
    if let Err(o) = check_cell_limit(range) {
        return o;
    }
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    let mut total = 0usize;
    let mut non_empty = 0usize;
    let mut numeric = 0usize;
    let mut sum = 0.0f64;
    let mut min_val: Option<f64> = None;
    let mut max_val: Option<f64> = None;
    let mut unique: HashSet<String> = HashSet::new();

    for row in range.top_row()..=range.bottom_row() {
        for col in range.left_column()..=range.right_column() {
            total += 1;
            let Ok(addr) = CellAddr::new(row, col) else {
                continue;
            };
            let val = sheet.cells.get(addr).cached_value();
            if matches!(val, Value::Blank) {
                continue;
            }
            non_empty += 1;
            unique.insert(vietcell_model::display::plain(val));
            if let Value::Number(n) = val
                && n.is_finite()
            {
                numeric += 1;
                sum += *n;
                min_val = Some(min_val.map_or(*n, |m| m.min(*n)));
                max_val = Some(max_val.map_or(*n, |m| m.max(*n)));
            }
        }
    }
    let mean = if numeric > 0 {
        sum / (numeric as f64)
    } else {
        0.0
    };
    let summary = serde_json::json!({
        "total": total,
        "nonEmpty": non_empty,
        "numeric": numeric,
        "unique": unique.len(),
        "sum": sum,
        "mean": mean,
        "min": min_val,
        "max": max_val,
    });
    Outcome::DoneWithText {
        text: summary.to_string(),
        warnings: Vec::new(),
    }
}

/// A one-object JSON summary (Column Stats and similar) as a line a person reads, with
/// Vietnamese labels and numbers in vi-VN form, or `None` when `text` is not such an object.
pub fn readable_summary(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if !trimmed.starts_with('{') {
        return None;
    }
    let serde_json::Value::Object(map) = serde_json::from_str::<serde_json::Value>(trimmed).ok()?
    else {
        return None;
    };
    let label = |key: &str| match key {
        "total" => "Tổng số ô",
        "nonEmpty" => "Ô có dữ liệu",
        "numeric" => "Ô số",
        "unique" => "Giá trị khác nhau",
        "sum" => "Tổng",
        "mean" => "Trung bình",
        "min" => "Nhỏ nhất",
        "max" => "Lớn nhất",
        "count" => "Số lượng",
        "blank" | "blanks" => "Ô trống",
        "median" => "Trung vị",
        _ => "",
    };
    let number = |n: f64| {
        let n = format!("{n:.9e}").parse::<f64>().unwrap_or(n);
        let text = format!("{n}");
        let (int, frac) = text.split_once('.').unwrap_or((&text, ""));
        let (sign, digits) = int.strip_prefix('-').map_or(("", int), |d| ("-", d));
        let mut grouped = String::new();
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                grouped.push('.');
            }
            grouped.push(c);
        }
        if frac.is_empty() {
            format!("{sign}{grouped}")
        } else {
            format!("{sign}{grouped},{frac}")
        }
    };
    let parts: Vec<String> = map
        .iter()
        .map(|(key, value)| {
            let name = match label(key) {
                "" => key.as_str(),
                known => known,
            };
            let shown = match value {
                serde_json::Value::Number(n) => n.as_f64().map_or_else(|| n.to_string(), number),
                serde_json::Value::Null => "–".to_owned(),
                serde_json::Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            format!("{name}: {shown}")
        })
        .collect();
    Some(parts.join(" · "))
}

/// Register Text to Columns, Flash Fill, and Data Cleanup commands.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::EnablementFn,
        Undo,
        spec::RunFn,
    );
    let entries: [Entry; 6] = [
        (
            "data.textToColumns",
            t!("Text to columns"),
            T2C_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            text_to_columns,
        ),
        (
            "data.flashFill",
            t!("Flash fill"),
            FLASH_FILL_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            flash_fill,
        ),
        (
            "edit.flashFill",
            t!("Flash fill"),
            FLASH_FILL_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            flash_fill,
        ),
        (
            "data.trimWhitespace",
            t!("Trim whitespace"),
            RANGE_ONLY_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            trim_whitespace,
        ),
        (
            "data.cleanupSuggestions",
            t!("Cleanup suggestions"),
            RANGE_ONLY_PARAMS,
            spec::needs_document,
            Undo::ViewOnly,
            cleanup_suggestions,
        ),
        (
            "data.columnStats",
            t!("Column statistics"),
            RANGE_ONLY_PARAMS,
            spec::needs_document,
            Undo::ViewOnly,
            column_stats,
        ),
    ];
    for (id, label, params, enabled, undo, run) in entries {
        registry.register(CommandSpec {
            id: CommandId::new(id).map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label,
            description: label,
            menu: None,
            shortcut: None,
            params,
            enabled,
            undo,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
