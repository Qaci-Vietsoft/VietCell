//! AutoFilter, Advanced Filter, Filter Views, Outline (Group/Ungroup/Subtotal),
//! Sheet Views, Custom Views, Page Break Preview, and Page Layout Breaks.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::cmd::outcome::Warning;

use serde::{Deserialize, Serialize};
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr},
    ord::{CodePointCollation, Collation, VietnameseCollation},
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::{Cell, CellContent, SheetCells, shift_cells_down},
    filter::{AutoFilter, ColumnFilter, CustomOp, FilterCriterion, FilterOp},
    lines::Hidden,
    sheet::{
        Sheet,
        outline::{MAX_DEPTH, OutlineError, OutlineGroup},
        panes::FreezePoint,
    },
    workbook::DefinedName,
};

use super::*;

const VIEW_MODE_STASH: &str = "_vietcell.viewMode";
const CUSTOM_VIEWS_STASH: &str = "_vietcell.customViews";
const FILTER_VIEWS_STASH: &str = "_vietcell.filterViews";

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CustomViewRecord {
    sheet: String,
    active_cell: String,
    areas: Vec<String>,
    zoom: u16,
    show_gridlines: bool,
    show_headings: bool,
    freeze_rows: u32,
    freeze_cols: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct StoredColumnFilter {
    offset: u32,
    kind: String,
    values: Vec<String>,
    blanks: bool,
    op: String,
    value: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct FilterViewRecord {
    range: String,
    filters: Vec<StoredColumnFilter>,
}

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

fn ranges_intersect(a: RangeAddr, b: RangeAddr) -> bool {
    a.left_column() <= b.right_column()
        && b.left_column() <= a.right_column()
        && a.top_row() <= b.bottom_row()
        && b.top_row() <= a.bottom_row()
}

fn active_book_and_sheet(
    w: &dyn Workspace,
) -> Result<(crate::session::Selection, &Workbook, &Sheet), Outcome> {
    let Some(selection) = w.selection().cloned() else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    Ok((selection, book, sheet))
}

fn active_book_and_sheet_mut(
    w: &mut dyn Workspace,
) -> Result<
    (
        crate::session::Selection,
        &mut Workbook,
        vietcell_model::sheet::SheetId,
    ),
    Outcome,
> {
    let Some(selection) = w.selection().cloned() else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(Sheet::id) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    Ok((selection, book, sheet_id))
}

fn current_region(sheet: &Sheet, start: CellAddr) -> RangeAddr {
    let has_data = |row: u32, col: u32| -> bool {
        CellAddr::new(row, col)
            .is_ok_and(|addr| *sheet.cells.get(addr).cached_value() != Value::Blank)
    };
    if !has_data(start.row(), start.column()) {
        return RangeAddr::single(start);
    }
    let mut top = start.row();
    let mut bottom = start.row();
    let mut left = start.column();
    let mut right = start.column();

    loop {
        let mut expanded = false;
        if top > 1 && (left..=right).any(|c| has_data(top - 1, c)) {
            top -= 1;
            expanded = true;
        }
        if bottom < MAX_ROW && (left..=right).any(|c| has_data(bottom + 1, c)) {
            bottom += 1;
            expanded = true;
        }
        if left > 1 && (top..=bottom).any(|r| has_data(r, left - 1)) {
            left -= 1;
            expanded = true;
        }
        if right < MAX_COLUMN && (top..=bottom).any(|r| has_data(r, right + 1)) {
            right += 1;
            expanded = true;
        }
        if !expanded {
            break;
        }
    }

    match (CellAddr::new(top, left), CellAddr::new(bottom, right)) {
        (Ok(tl), Ok(br)) => RangeAddr::new(tl, br),
        _ => RangeAddr::single(start),
    }
}

fn resolve_target_range(
    sheet: &Sheet,
    selection: &crate::session::Selection,
    explicit: &str,
) -> Result<RangeAddr, Outcome> {
    let trimmed = explicit.trim();
    if !trimmed.is_empty() {
        return trimmed
            .parse::<RangeAddr>()
            .map_err(|e| Outcome::failed(e.to_string()));
    }
    // Inside a table, the filter covers the whole table, as Excel's table filter does: a
    // selection or current region cut through it would be refused as a partial overlap.
    let chosen = selection
        .areas
        .first()
        .copied()
        .unwrap_or(RangeAddr::new(selection.active_cell, selection.active_cell));
    if let Some(table) = sheet.tables.iter().find(|t| {
        t.range.contains(
            CellAddr::new(chosen.top_row(), chosen.left_column()).unwrap_or(selection.active_cell),
        ) && t.range.contains(
            CellAddr::new(chosen.bottom_row(), chosen.right_column())
                .unwrap_or(selection.active_cell),
        )
    }) {
        return Ok(table.range);
    }
    if let Some(area) = selection.areas.first().copied() {
        if area.is_single_cell()
            && let Ok(tl) = CellAddr::new(area.top_row(), area.left_column())
        {
            return Ok(current_region(sheet, tl));
        }
        return Ok(area);
    }
    Ok(current_region(sheet, selection.active_cell))
}

fn parse_col_letter(text: &str) -> Option<u32> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let probe = format!("{trimmed}1");
    probe.parse::<CellAddr>().ok().map(|c| c.column())
}

fn parse_line_span(text: &str, rows: bool) -> Option<(u32, u32)> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (a_str, b_str) = match trimmed.split_once(':') {
        Some((a, b)) => (a.trim(), b.trim()),
        None => (trimmed, trimmed),
    };
    if rows {
        let a = a_str.parse::<u32>().ok()?;
        let b = b_str.parse::<u32>().ok()?;
        if a == 0 || b == 0 || a > MAX_ROW || b > MAX_ROW {
            return None;
        }
        Some((a.min(b), a.max(b)))
    } else {
        let a = a_str
            .parse::<u32>()
            .ok()
            .or_else(|| parse_col_letter(a_str))?;
        let b = b_str
            .parse::<u32>()
            .ok()
            .or_else(|| parse_col_letter(b_str))?;
        if a == 0 || b == 0 || a > MAX_COLUMN || b > MAX_COLUMN {
            return None;
        }
        Some((a.min(b), a.max(b)))
    }
}

fn fold_lower(s: &str) -> String {
    s.chars().flat_map(char::to_lowercase).collect()
}

fn wildcard_match(text: &str, pattern: &str) -> bool {
    let t: Vec<char> = text.chars().collect();
    let p: Vec<char> = pattern.chars().collect();
    let (mut ti, mut pi) = (0usize, 0usize);
    let (mut star, mut match_ti) = (None::<usize>, 0usize);

    while ti < t.len() {
        let tc = t.get(ti).copied();
        let pc = p.get(pi).copied();
        match pc {
            Some('?') => {
                ti += 1;
                pi += 1;
            }
            Some('*') => {
                star = Some(pi);
                match_ti = ti;
                pi += 1;
            }
            Some(c) if Some(c) == tc => {
                ti += 1;
                pi += 1;
            }
            _ => {
                if let Some(s_idx) = star {
                    pi = s_idx + 1;
                    match_ti += 1;
                    ti = match_ti;
                } else {
                    return false;
                }
            }
        }
    }
    while p.get(pi).copied() == Some('*') {
        pi += 1;
    }
    pi == p.len()
}

fn read_stash<T: serde::de::DeserializeOwned>(
    book: &Workbook,
    name: &str,
    scope: Option<vietcell_model::sheet::SheetId>,
) -> Option<T> {
    let entry = book
        .names
        .iter()
        .find(|n| n.name == name && n.scope == scope)?;
    serde_json::from_str(&entry.formula).ok()
}

fn write_stash<T: Serialize>(
    book: &mut Workbook,
    name: &str,
    scope: Option<vietcell_model::sheet::SheetId>,
    value: &T,
) -> Result<(), Outcome> {
    let json = serde_json::to_string(value).map_err(|e| Outcome::failed(e.to_string()))?;
    book.names.retain(|n| !(n.name == name && n.scope == scope));
    book.names.push(DefinedName {
        name: name.to_owned(),
        scope,
        formula: json,
        comment: String::new(),
        hidden: true,
    });
    Ok(())
}

// ---------------------------------------------------------------------------
// AutoFilter
// ---------------------------------------------------------------------------

fn check_table_filter_overlap(sheet: &Sheet, range: RangeAddr) -> Result<(), Outcome> {
    let host = sheet.tables.iter().find(|t| {
        t.header_row
            && t.range.top_row() == range.top_row()
            && range.left_column() >= t.range.left_column()
            && range.right_column() <= t.range.right_column()
            && range.top_row() >= t.range.top_row()
            && range.bottom_row() <= t.range.bottom_row()
    });
    if let Some(t) = host {
        if t.body_range()
            .is_some_and(|b| range.bottom_row() < b.bottom_row())
        {
            return Err(Outcome::failed(
                "Vùng lọc không thể cắt ngang một phần bảng; hãy lọc trong bảng.",
            ));
        }
        return Ok(());
    }
    if sheet
        .tables
        .iter()
        .any(|t| ranges_intersect(t.range, range))
    {
        return Err(Outcome::failed(
            "Vùng lọc không thể cắt ngang một phần bảng; hãy lọc trong bảng.",
        ));
    }
    Ok(())
}

fn cell_plain_text(sheet: &Sheet, row: u32, col: u32) -> (Value, String) {
    match CellAddr::new(row, col) {
        Ok(addr) => {
            let v = sheet.cells.get(addr).cached_value().clone();
            let text = vietcell_model::display::plain(&v);
            (v, text)
        }
        Err(_) => (Value::Blank, String::new()),
    }
}

fn criterion_passes(
    sheet: &Sheet,
    af: &AutoFilter,
    row: u32,
    col_filter: &ColumnFilter,
    vietnamese: bool,
) -> bool {
    let col = af
        .range
        .left_column()
        .saturating_add(col_filter.column_offset);
    let (val, text) = cell_plain_text(sheet, row, col);
    let is_blank = matches!(val, Value::Blank) || text.trim().is_empty();
    let trimmed = text.trim();

    match &col_filter.criteria {
        FilterCriterion::ValueList(vals) => {
            let key = fold_lower(trimmed);
            vals.iter().any(|v| fold_lower(v.trim()) == key)
        }
        FilterCriterion::Values { values, blanks } => {
            if is_blank {
                return *blanks;
            }
            let key = fold_lower(trimmed);
            values.iter().any(|v| fold_lower(v.trim()) == key)
        }
        FilterCriterion::Blanks => is_blank,
        FilterCriterion::NonBlanks => !is_blank,
        FilterCriterion::Text { pattern, contains } => {
            let lhs = fold_lower(&text);
            let rhs = fold_lower(pattern);
            let matched = if rhs.contains('*') || rhs.contains('?') {
                wildcard_match(&lhs, &rhs)
            } else {
                lhs.contains(&rhs)
            };
            if *contains { matched } else { !matched }
        }
        FilterCriterion::Comparison { op, value } => {
            let cmp = compare_values(&val, value, vietnamese);
            match op {
                FilterOp::Equal => cmp == Some(std::cmp::Ordering::Equal),
                FilterOp::NotEqual => cmp != Some(std::cmp::Ordering::Equal),
                FilterOp::Greater => cmp == Some(std::cmp::Ordering::Greater),
                FilterOp::GreaterOrEqual => {
                    matches!(
                        cmp,
                        Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
                    )
                }
                FilterOp::Less => cmp == Some(std::cmp::Ordering::Less),
                FilterOp::LessOrEqual => {
                    matches!(
                        cmp,
                        Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
                    )
                }
            }
        }
        FilterCriterion::Custom { first, second, and } => {
            let ok1 = custom_op_matches(&val, &text, first.0, &first.1, vietnamese);
            match second {
                Some((op2, val2)) => {
                    let ok2 = custom_op_matches(&val, &text, *op2, val2, vietnamese);
                    if *and { ok1 && ok2 } else { ok1 || ok2 }
                }
                None => ok1,
            }
        }
        FilterCriterion::TopN { n, percent, top } => {
            let Value::Number(cur) = val else {
                return false;
            };
            let mut nums: Vec<f64> = ((af.range.top_row() + 1)..=af.range.bottom_row())
                .filter_map(|r| match cell_plain_text(sheet, r, col).0 {
                    Value::Number(x) if x.is_finite() => Some(x),
                    _ => None,
                })
                .collect();
            if nums.is_empty() {
                return false;
            }
            nums.sort_by(|a, b| a.total_cmp(b));
            if *top {
                nums.reverse();
            }
            let take = if *percent {
                ((nums.len() as f64) * (*n as f64) / 100.0).ceil().max(1.0) as usize
            } else {
                (*n as usize).max(1)
            };
            let idx = take.min(nums.len()).saturating_sub(1);
            let Some(&cutoff) = nums.get(idx) else {
                return false;
            };
            if *top { cur >= cutoff } else { cur <= cutoff }
        }
        FilterCriterion::AboveAverage { above } => {
            let Value::Number(cur) = val else {
                return false;
            };
            let nums: Vec<f64> = ((af.range.top_row() + 1)..=af.range.bottom_row())
                .filter_map(|r| match cell_plain_text(sheet, r, col).0 {
                    Value::Number(x) if x.is_finite() => Some(x),
                    _ => None,
                })
                .collect();
            if nums.is_empty() {
                return false;
            }
            let mean = nums.iter().sum::<f64>() / (nums.len() as f64);
            if *above { cur > mean } else { cur < mean }
        }
        _ => true,
    }
}

fn compare_values(lhs: &Value, rhs: &Value, vietnamese: bool) -> Option<std::cmp::Ordering> {
    match (lhs, rhs) {
        (Value::Number(a), Value::Number(b)) => a.partial_cmp(b),
        _ => {
            let collation: &dyn Collation = if vietnamese {
                &VietnameseCollation
            } else {
                &CodePointCollation
            };
            Some(vietcell_core::ord::compare(lhs, rhs, collation))
        }
    }
}

fn custom_op_matches(val: &Value, text: &str, op: CustomOp, crit: &str, vietnamese: bool) -> bool {
    let crit_num = crit.trim().parse::<f64>().ok();
    let cmp = match (val, crit_num) {
        (Value::Number(a), Some(b)) => a.partial_cmp(&b),
        (Value::Blank, Some(_))
            if matches!(
                op,
                CustomOp::Greater
                    | CustomOp::GreaterOrEqual
                    | CustomOp::Less
                    | CustomOp::LessOrEqual
            ) =>
        {
            None
        }
        _ => {
            let rhs = Value::text(crit.trim());
            let lhs = Value::text(text.trim());
            compare_values(&lhs, &rhs, vietnamese)
        }
    };
    let lhs_l = fold_lower(text.trim());
    let rhs_l = fold_lower(crit.trim());
    match op {
        CustomOp::Equal => {
            if crit.contains(['*', '?']) {
                wildcard_match(&lhs_l, &rhs_l)
            } else {
                cmp == Some(std::cmp::Ordering::Equal)
            }
        }
        CustomOp::NotEqual => {
            if crit.contains(['*', '?']) {
                !wildcard_match(&lhs_l, &rhs_l)
            } else {
                cmp != Some(std::cmp::Ordering::Equal)
            }
        }
        CustomOp::Greater => cmp == Some(std::cmp::Ordering::Greater),
        CustomOp::GreaterOrEqual => {
            matches!(
                cmp,
                Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
            )
        }
        CustomOp::Less => cmp == Some(std::cmp::Ordering::Less),
        CustomOp::LessOrEqual => {
            matches!(
                cmp,
                Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
            )
        }
        CustomOp::BeginsWith => lhs_l.starts_with(&rhs_l),
        CustomOp::EndsWith => lhs_l.ends_with(&rhs_l),
        CustomOp::Contains => lhs_l.contains(&rhs_l),
        CustomOp::NotContains => !lhs_l.contains(&rhs_l),
    }
}

fn apply_autofilter_rows(sheet: &mut Sheet, vietnamese: bool) {
    let Some(af) = sheet.autofilter.clone() else {
        return;
    };
    let data_start = af.range.top_row().saturating_add(1);
    let data_end = af.range.bottom_row();
    for row in data_start..=data_end {
        let passes = af
            .filters
            .iter()
            .all(|cf| criterion_passes(sheet, &af, row, cf, vietnamese));
        if passes {
            if sheet.lines.rows.get(row).hidden == Hidden::ByFilter
                && !sheet.outlines.rows.is_hidden_by_collapsed_group(row)
            {
                sheet.lines.rows.show(row);
            }
        } else {
            sheet.lines.rows.hide(row, Hidden::ByFilter);
        }
    }
}

fn reveal_filter_hidden_rows(sheet: &mut Sheet) {
    sheet.lines.rows.show_filtered();
    let collapsed_rows: Vec<(u32, u32)> = sheet
        .outlines
        .rows
        .iter()
        .filter(|g| g.collapsed)
        .map(|g| (g.start, g.end))
        .collect();
    for (s, e) in collapsed_rows {
        for r in s..=e {
            sheet.lines.rows.hide(r, Hidden::ByFilter);
        }
    }
}

fn cmd_filter(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let explicit = p.text("range").map_or("", |v| v.value()).trim().to_owned();
    let (selection, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    if explicit.is_empty() && sheet.autofilter.is_some() {
        sheet.autofilter = None;
        reveal_filter_hidden_rows(sheet);
        return Outcome::Done;
    }

    let range = match resolve_target_range(sheet, &selection, &explicit) {
        Ok(r) => r,
        Err(o) => return o,
    };
    if let Err(o) = check_table_filter_overlap(sheet, range) {
        return o;
    }
    sheet.autofilter = Some(AutoFilter::new(range));
    Outcome::Done
}

fn resolve_filter_column_offset(af: &AutoFilter, raw_col: &str) -> Result<u32, Outcome> {
    let trimmed = raw_col.trim();
    if trimmed.is_empty() {
        return Err(Outcome::failed("Vui lòng chỉ định cột cần lọc."));
    }
    let width = af
        .range
        .right_column()
        .saturating_sub(af.range.left_column())
        .saturating_add(1);
    if let Ok(offset) = trimmed.parse::<u32>() {
        if offset >= width {
            return Err(Outcome::failed("Cột lọc nằm ngoài phạm vi AutoFilter."));
        }
        return Ok(offset);
    }
    let Some(col) = parse_col_letter(trimmed) else {
        return Err(Outcome::failed("Cột lọc không hợp lệ."));
    };
    if col < af.range.left_column() || col > af.range.right_column() {
        return Err(Outcome::failed("Cột lọc nằm ngoài phạm vi AutoFilter."));
    }
    Ok(col - af.range.left_column())
}

fn parse_custom_op(op: &str) -> Option<CustomOp> {
    match op.trim() {
        "=" | "eq" => Some(CustomOp::Equal),
        "<>" | "!=" | "ne" => Some(CustomOp::NotEqual),
        ">" | "gt" => Some(CustomOp::Greater),
        ">=" | "ge" => Some(CustomOp::GreaterOrEqual),
        "<" | "lt" => Some(CustomOp::Less),
        "<=" | "le" => Some(CustomOp::LessOrEqual),
        "beginsWith" => Some(CustomOp::BeginsWith),
        "endsWith" => Some(CustomOp::EndsWith),
        "contains" => Some(CustomOp::Contains),
        "notContains" => Some(CustomOp::NotContains),
        _ => None,
    }
}

fn cmd_filter_by(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let vietnamese = w.locale().is_none_or(|l| l.tag().starts_with("vi"));
    let col_raw = p.text("column").map_or("", |v| v.value()).to_owned();
    let vals_raw = p.text("values").map_or("", |v| v.value()).to_owned();
    let clear = p.logical("clear").is_ok_and(|v| v.value());
    let blanks = p.logical("blanks").is_ok_and(|v| v.value());
    let op_raw = p.text("op").map_or("", |v| v.value()).to_owned();
    let val_raw = p.text("value").map_or("", |v| v.value()).to_owned();

    let (selection, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    if sheet.autofilter.is_none() {
        let range = match resolve_target_range(sheet, &selection, "") {
            Ok(r) => r,
            Err(o) => return o,
        };
        if let Err(o) = check_table_filter_overlap(sheet, range) {
            return o;
        }
        sheet.autofilter = Some(AutoFilter::new(range));
    }

    let Some(af) = sheet.autofilter.clone() else {
        return Outcome::failed("Không có vùng AutoFilter đang hoạt động.");
    };
    let offset = match resolve_filter_column_offset(&af, &col_raw) {
        Ok(o) => o,
        Err(o) => return o,
    };

    let criterion = if clear {
        None
    } else if !op_raw.trim().is_empty() {
        match op_raw.trim() {
            "blanks" => Some(FilterCriterion::Blanks),
            "nonBlanks" => Some(FilterCriterion::NonBlanks),
            "aboveAverage" => Some(FilterCriterion::AboveAverage { above: true }),
            "belowAverage" => Some(FilterCriterion::AboveAverage { above: false }),
            "top" => Some(FilterCriterion::TopN {
                n: val_raw.trim().parse::<u32>().unwrap_or(10),
                percent: false,
                top: true,
            }),
            "bottom" => Some(FilterCriterion::TopN {
                n: val_raw.trim().parse::<u32>().unwrap_or(10),
                percent: false,
                top: false,
            }),
            other => {
                let Some(custom_op) = parse_custom_op(other) else {
                    return Outcome::failed("Toán tử lọc không hợp lệ.");
                };
                Some(FilterCriterion::Custom {
                    first: (custom_op, val_raw),
                    second: None,
                    and: true,
                })
            }
        }
    } else {
        let mut values: Vec<String> = vals_raw
            .split(',')
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect();
        let has_empty = vals_raw.split(',').any(|s| s.trim().is_empty()) && !vals_raw.is_empty();
        if values.is_empty() && !blanks {
            None
        } else {
            values.dedup();
            Some(FilterCriterion::Values {
                values,
                blanks: blanks || has_empty,
            })
        }
    };

    if let Some(af_mut) = sheet.autofilter.as_mut() {
        af_mut.filters.retain(|f| f.column_offset != offset);
        if let Some(c) = criterion {
            af_mut.filters.push(ColumnFilter {
                column_offset: offset,
                criteria: c,
            });
        }
    }
    apply_autofilter_rows(sheet, vietnamese);
    Outcome::Done
}

fn cmd_clear_filter(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let (_, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Some(af) = sheet.autofilter.as_mut() {
        af.filters.clear();
    }
    reveal_filter_hidden_rows(sheet);
    Outcome::Done
}

fn cmd_reapply(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let vietnamese = w.locale().is_none_or(|l| l.tag().starts_with("vi"));
    let (_, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    apply_autofilter_rows(sheet, vietnamese);
    Outcome::Done
}

// ---------------------------------------------------------------------------
// Advanced Filter
// ---------------------------------------------------------------------------

fn split_adv_op(t: &str) -> (&str, &str) {
    for op in ["<>", ">=", "<=", "=", ">", "<"] {
        if let Some(rest) = t.strip_prefix(op) {
            return (op, rest);
        }
    }
    ("begins", t)
}

fn adv_criterion_matches(val: &Value, text: &str, crit: &Value, vietnamese: bool) -> bool {
    let crit_text = match crit {
        Value::Blank => return true,
        Value::Number(n) => {
            return matches!(val, Value::Number(x) if (x - n).abs() <= 1e-12 * n.abs().max(1.0));
        }
        Value::Logical(b) => return matches!(val, Value::Logical(x) if x == b),
        Value::Error(e) => return matches!(val, Value::Error(x) if x == e),
        Value::Text(t) => t.as_str().to_owned(),
    };

    let (op, operand) = split_adv_op(&crit_text);
    if operand.is_empty() {
        return match op {
            "=" => matches!(val, Value::Blank) || text.is_empty(),
            "<>" => !(matches!(val, Value::Blank) || text.is_empty()),
            _ => true,
        };
    }

    let num = operand.trim().parse::<f64>().ok();
    let lower_text = fold_lower(text);
    let lower_op = fold_lower(operand);
    let cmp = match (val, num) {
        (Value::Number(a), Some(b)) => a.partial_cmp(&b),
        (Value::Number(_), None) | (Value::Blank, _) => None,
        (_, Some(_)) if op != "begins" => None,
        _ => compare_values(&Value::text(text), &Value::text(operand), vietnamese),
    };

    match op {
        "=" => {
            if num.is_none() && operand.contains(['*', '?']) {
                wildcard_match(&lower_text, &lower_op)
            } else if num.is_none() {
                lower_text == lower_op
            } else {
                cmp == Some(std::cmp::Ordering::Equal)
            }
        }
        "<>" => {
            if num.is_none() && operand.contains(['*', '?']) {
                !wildcard_match(&lower_text, &lower_op)
            } else if num.is_none() {
                lower_text != lower_op
            } else {
                cmp != Some(std::cmp::Ordering::Equal)
            }
        }
        ">" => cmp == Some(std::cmp::Ordering::Greater),
        "<" => cmp == Some(std::cmp::Ordering::Less),
        ">=" => matches!(
            cmp,
            Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
        ),
        "<=" => matches!(
            cmp,
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        ),
        _ => match (val, num) {
            (Value::Number(a), Some(b)) => (a - b).abs() <= 1e-12 * b.abs().max(1.0),
            _ => {
                !matches!(val, Value::Blank) && wildcard_match(&lower_text, &format!("{lower_op}*"))
            }
        },
    }
}

fn cmd_advanced_filter(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let vietnamese = w.locale().is_none_or(|l| l.tag().starts_with("vi"));
    let range_raw = p.text("range").map_or("", |v| v.value()).to_owned();
    let criteria_raw = p.text("criteria").map_or("", |v| v.value()).to_owned();
    let mode = p.choice("mode").map_or("inPlace", |v| v.value()).to_owned();
    let copy_to_raw = p.text("copyTo").map_or("", |v| v.value()).to_owned();
    let unique = p.logical("unique").is_ok_and(|v| v.value());

    let (selection, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    let list = match resolve_target_range(sheet, &selection, &range_raw) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let criteria_range = if criteria_raw.trim().is_empty() {
        None
    } else {
        match criteria_raw.trim().parse::<RangeAddr>() {
            Ok(r) => Some(r),
            Err(e) => return Outcome::failed(e.to_string()),
        }
    };

    let headers: Vec<String> = (list.left_column()..=list.right_column())
        .map(|c| fold_lower(cell_plain_text(sheet, list.top_row(), c).1.trim()))
        .collect();

    let mut crit_rows: Vec<Vec<(u32, Value)>> = Vec::new();
    if let Some(crit) = criteria_range {
        for cr in (crit.top_row().saturating_add(1))..=crit.bottom_row() {
            let mut row_conds = Vec::new();
            for cc in crit.left_column()..=crit.right_column() {
                let (v, txt) = cell_plain_text(sheet, cr, cc);
                if matches!(v, Value::Blank) && txt.trim().is_empty() {
                    continue;
                }
                let head = fold_lower(cell_plain_text(sheet, crit.top_row(), cc).1.trim());
                let Some(pos) = headers.iter().position(|h| !head.is_empty() && *h == head) else {
                    return Outcome::failed(
                        "Tiêu đề vùng điều kiện không khớp với cột nào trong bảng dữ liệu.",
                    );
                };
                row_conds.push((pos as u32, v));
            }
            crit_rows.push(row_conds);
        }
    }

    let first_data = list.top_row().saturating_add(1);
    let mut seen: HashSet<Vec<String>> = HashSet::new();
    let mut keep: Vec<(u32, bool)> = Vec::new();
    for row in first_data..=list.bottom_row() {
        let mut ok = if crit_rows.is_empty() {
            true
        } else {
            crit_rows.iter().any(|conds| {
                conds.iter().all(|(off, crit_val)| {
                    let col = list.left_column().saturating_add(*off);
                    let (v, txt) = cell_plain_text(sheet, row, col);
                    adv_criterion_matches(&v, &txt, crit_val, vietnamese)
                })
            })
        };
        if ok && unique {
            let key: Vec<String> = (list.left_column()..=list.right_column())
                .map(|c| fold_lower(cell_plain_text(sheet, row, c).1.trim()))
                .collect();
            ok = seen.insert(key);
        }
        keep.push((row, ok));
    }

    let is_copy = mode == "copy" || !copy_to_raw.trim().is_empty();
    if is_copy {
        if copy_to_raw.trim().is_empty() {
            return Outcome::failed("Vui lòng chỉ định ô đích sao chép (copyTo).");
        }
        let dest = if let Ok(r) = copy_to_raw.trim().parse::<RangeAddr>() {
            match CellAddr::new(r.top_row(), r.left_column()) {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            }
        } else if let Ok(c) = copy_to_raw.trim().parse::<CellAddr>() {
            c
        } else {
            return Outcome::failed("Địa chỉ vùng đích sao chép không hợp lệ.");
        };

        let mut rows_out: Vec<u32> = vec![list.top_row()];
        rows_out.extend(keep.iter().filter(|(_, k)| *k).map(|(r, _)| *r));
        let width = list
            .right_column()
            .saturating_sub(list.left_column())
            .saturating_add(1);
        let Some(end_row) = dest
            .row()
            .checked_add((rows_out.len() as u32).saturating_sub(1))
        else {
            return Outcome::failed("Vùng kết quả vượt quá giới hạn trang tính.");
        };
        let Some(end_col) = dest.column().checked_add(width.saturating_sub(1)) else {
            return Outcome::failed("Vùng kết quả vượt quá giới hạn trang tính.");
        };
        let Ok(br) = CellAddr::new(end_row, end_col) else {
            return Outcome::failed("Vùng kết quả vượt quá giới hạn trang tính.");
        };
        let out_range = RangeAddr::new(dest, br);

        if ranges_intersect(out_range, list) {
            return Outcome::failed(
                "Vùng đích sao chép không thể chồng lấn với vùng dữ liệu nguồn.",
            );
        }
        if let Some(crit) = criteria_range
            && ranges_intersect(out_range, crit)
        {
            return Outcome::failed("Vùng đích sao chép không thể chồng lấn với vùng điều kiện.");
        }

        let mut writes: Vec<(CellAddr, Cell)> = Vec::new();
        for (i, &src_row) in rows_out.iter().enumerate() {
            for col_off in 0..width {
                let Ok(src_addr) = CellAddr::new(src_row, list.left_column() + col_off) else {
                    continue;
                };
                let Ok(dst_addr) = CellAddr::new(dest.row() + i as u32, dest.column() + col_off)
                else {
                    continue;
                };
                let src_cell = sheet.cells.get(src_addr);
                let dst_cell = Cell {
                    content: CellContent::Value(src_cell.cached_value().clone()),
                    style: src_cell.style,
                    ..Cell::default()
                };
                writes.push((dst_addr, dst_cell));
            }
        }
        for (addr, cell) in writes {
            if let Err(e) = sheet.cells.set(addr, cell) {
                return Outcome::failed(e.to_string());
            }
        }
        return Outcome::Done;
    }

    for (row, ok) in keep {
        if ok {
            if sheet.lines.rows.get(row).hidden == Hidden::ByFilter
                && !sheet.outlines.rows.is_hidden_by_collapsed_group(row)
            {
                sheet.lines.rows.show(row);
            }
        } else {
            sheet.lines.rows.hide(row, Hidden::ByFilter);
        }
    }
    Outcome::Done
}

// ---------------------------------------------------------------------------
// Filter Views
// ---------------------------------------------------------------------------

fn encode_filter_view(af: &AutoFilter) -> FilterViewRecord {
    let filters = af
        .filters
        .iter()
        .filter_map(|cf| {
            let mut rec = StoredColumnFilter {
                offset: cf.column_offset,
                kind: String::new(),
                values: Vec::new(),
                blanks: false,
                op: String::new(),
                value: String::new(),
            };
            match &cf.criteria {
                FilterCriterion::ValueList(vals) => {
                    rec.kind = "values".to_owned();
                    rec.values = vals.clone();
                }
                FilterCriterion::Values { values, blanks } => {
                    rec.kind = "values".to_owned();
                    rec.values = values.clone();
                    rec.blanks = *blanks;
                }
                FilterCriterion::Blanks => rec.kind = "blanks".to_owned(),
                FilterCriterion::NonBlanks => rec.kind = "nonBlanks".to_owned(),
                FilterCriterion::AboveAverage { above } => {
                    rec.kind = if *above {
                        "aboveAverage"
                    } else {
                        "belowAverage"
                    }
                    .to_owned();
                }
                _ => return None,
            }
            Some(rec)
        })
        .collect();
    FilterViewRecord {
        range: af.range.to_a1(),
        filters,
    }
}

fn decode_filter_view(rec: &FilterViewRecord) -> Option<AutoFilter> {
    let range = rec.range.parse::<RangeAddr>().ok()?;
    let mut af = AutoFilter::new(range);
    for f in &rec.filters {
        let criteria = match f.kind.as_str() {
            "values" => FilterCriterion::Values {
                values: f.values.clone(),
                blanks: f.blanks,
            },
            "blanks" => FilterCriterion::Blanks,
            "nonBlanks" => FilterCriterion::NonBlanks,
            "aboveAverage" => FilterCriterion::AboveAverage { above: true },
            "belowAverage" => FilterCriterion::AboveAverage { above: false },
            _ => continue,
        };
        af.filters.push(ColumnFilter {
            column_offset: f.offset,
            criteria,
        });
    }
    Some(af)
}

fn cmd_filter_view(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let vietnamese = w.locale().is_none_or(|l| l.tag().starts_with("vi"));
    let action = p.choice("action").map_or("list", |v| v.value()).to_owned();
    let name = p.text("name").map_or("", |v| v.value()).trim().to_owned();

    let (_, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let mut map: BTreeMap<String, FilterViewRecord> =
        read_stash(book, FILTER_VIEWS_STASH, Some(sheet_id)).unwrap_or_default();

    match action.as_str() {
        "list" => {
            let names: Vec<&str> = map.keys().map(String::as_str).collect();
            let text = if names.is_empty() {
                "Chưa có chế độ lọc đã lưu.".to_owned()
            } else {
                names.join(", ")
            };
            Outcome::DoneWithText {
                text,
                warnings: Vec::new(),
            }
        }
        "save" => {
            if name.is_empty() {
                return Outcome::failed("Vui lòng nhập tên chế độ lọc.");
            }
            let Some(sheet) = book.sheet(sheet_id) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            let Some(af) = sheet.autofilter.as_ref() else {
                return Outcome::failed("Chưa bật AutoFilter để lưu thành chế độ lọc.");
            };
            map.insert(name, encode_filter_view(af));
            if let Err(o) = write_stash(book, FILTER_VIEWS_STASH, Some(sheet_id), &map) {
                return o;
            }
            Outcome::Done
        }
        "apply" => {
            if name.is_empty() {
                return Outcome::failed("Vui lòng nhập tên chế độ lọc cần áp dụng.");
            }
            let Some(rec) = map.get(&name) else {
                return Outcome::failed("Không tìm thấy chế độ lọc đã lưu.");
            };
            let Some(af) = decode_filter_view(rec) else {
                return Outcome::failed("Dữ liệu chế độ lọc không hợp lệ.");
            };
            let Some(sheet) = book.sheet_mut(sheet_id) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            if let Err(o) = check_table_filter_overlap(sheet, af.range) {
                return o;
            }
            sheet.autofilter = Some(af);
            apply_autofilter_rows(sheet, vietnamese);
            Outcome::Done
        }
        "delete" => {
            if name.is_empty() {
                return Outcome::failed("Vui lòng nhập tên chế độ lọc cần xóa.");
            }
            if map.remove(&name).is_none() {
                return Outcome::failed("Không tìm thấy chế độ lọc đã lưu.");
            }
            if let Err(o) = write_stash(book, FILTER_VIEWS_STASH, Some(sheet_id), &map) {
                return o;
            }
            Outcome::Done
        }
        "exit" => {
            let Some(sheet) = book.sheet_mut(sheet_id) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            sheet.autofilter = None;
            reveal_filter_hidden_rows(sheet);
            Outcome::Done
        }
        _ => Outcome::failed("Thao tác chế độ lọc không hợp lệ."),
    }
}

// ---------------------------------------------------------------------------
// Outline: Group / Ungroup / Hide & Show Detail / Show Levels / Settings
// ---------------------------------------------------------------------------

fn resolve_outline_span(
    selection: &crate::session::Selection,
    p: &ValidatedParams,
) -> Result<(bool, u32, u32), Outcome> {
    let rows_raw = p.text("rows").map_or("", |v| v.value()).trim();
    if !rows_raw.is_empty() {
        let Some((a, b)) = parse_line_span(rows_raw, true) else {
            return Err(Outcome::failed("Phạm vi hàng phân cấp không hợp lệ."));
        };
        return Ok((true, a, b));
    }
    let cols_raw = p.text("cols").map_or("", |v| v.value()).trim();
    if !cols_raw.is_empty() {
        let Some((a, b)) = parse_line_span(cols_raw, false) else {
            return Err(Outcome::failed("Phạm vi cột phân cấp không hợp lệ."));
        };
        return Ok((false, a, b));
    }

    let by = p.choice("by").map_or("auto", |v| v.value());
    let area = selection
        .areas
        .first()
        .copied()
        .unwrap_or_else(|| RangeAddr::single(selection.active_cell));
    let is_full_cols = area.top_row() == 1 && area.bottom_row() == MAX_ROW;
    let is_full_rows = area.left_column() == 1 && area.right_column() == MAX_COLUMN;

    let use_rows = match by {
        "rows" => true,
        "cols" => false,
        _ => !(is_full_cols && !is_full_rows),
    };
    if use_rows {
        Ok((true, area.top_row(), area.bottom_row()))
    } else {
        Ok((false, area.left_column(), area.right_column()))
    }
}

fn cmd_group(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let (selection, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let (rows, start, end) = match resolve_outline_span(&selection, p) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let axis = if rows {
        &mut sheet.outlines.rows
    } else {
        &mut sheet.outlines.cols
    };
    match axis.add(start, end) {
        Ok(()) => Outcome::Done,
        Err(OutlineError::TooDeep) => {
            Outcome::failed("Không thể tạo nhóm phân cấp vượt quá 8 cấp lồng nhau.")
        }
        Err(OutlineError::InvalidRange) => {
            Outcome::failed("Điểm bắt đầu nhóm phải nhỏ hơn hoặc bằng điểm kết thúc.")
        }
        Err(e) => Outcome::failed(e.to_string()),
    }
}

fn cmd_ungroup(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let vietnamese = w.locale().is_none_or(|l| l.tag().starts_with("vi"));
    let (selection, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let (rows, start, end) = match resolve_outline_span(&selection, p) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    let removed_span = if rows {
        if sheet.outlines.rows.remove_range(start, end).is_ok() {
            Some((start, end))
        } else if let Some(g) = sheet
            .outlines
            .rows
            .iter()
            .filter(|g| g.start <= end && g.end >= start)
            .max_by_key(|g| sheet.outlines.rows.group_depth(g.start, g.end))
            .cloned()
        {
            let _ = sheet.outlines.rows.remove_range(g.start, g.end);
            Some((g.start, g.end))
        } else {
            None
        }
    } else if sheet.outlines.cols.remove_range(start, end).is_ok() {
        Some((start, end))
    } else if let Some(g) = sheet
        .outlines
        .cols
        .iter()
        .filter(|g| g.start <= end && g.end >= start)
        .max_by_key(|g| sheet.outlines.cols.group_depth(g.start, g.end))
        .cloned()
    {
        let _ = sheet.outlines.cols.remove_range(g.start, g.end);
        Some((g.start, g.end))
    } else {
        None
    };

    let Some((r_start, r_end)) = removed_span else {
        return Outcome::failed("Không tìm thấy nhóm phân cấp phù hợp để bỏ nhóm.");
    };

    if rows {
        for line in r_start..=r_end {
            if sheet.lines.rows.get(line).hidden == Hidden::ByFilter
                && !sheet.outlines.rows.is_hidden_by_collapsed_group(line)
            {
                sheet.lines.rows.show(line);
            }
        }
        apply_autofilter_rows(sheet, vietnamese);
    } else {
        for line in r_start..=r_end {
            if sheet.lines.cols.get(line).hidden == Hidden::ByFilter
                && !sheet.outlines.cols.is_hidden_by_collapsed_group(line)
            {
                sheet.lines.cols.show(line);
            }
        }
    }
    Outcome::Done
}

fn pick_detail_groups(
    groups: &[OutlineGroup],
    outline_axis: &vietcell_model::sheet::outline::OutlineAxis,
    summary_before: bool,
    start: u32,
    end: u32,
) -> Vec<OutlineGroup> {
    if let Some(exact) = groups.iter().find(|g| g.start == start && g.end == end) {
        return vec![exact.clone()];
    }
    let overlapping: Vec<OutlineGroup> = groups
        .iter()
        .filter(|g| g.start <= end && g.end >= start)
        .cloned()
        .collect();
    if !overlapping.is_empty() {
        let deepest = overlapping
            .iter()
            .map(|g| outline_axis.group_depth(g.start, g.end))
            .max()
            .unwrap_or(0);
        return overlapping
            .into_iter()
            .filter(|g| outline_axis.group_depth(g.start, g.end) == deepest)
            .collect();
    }
    let by_summary: Vec<OutlineGroup> = groups
        .iter()
        .filter(|g| {
            let sum_line = if summary_before {
                g.start.saturating_sub(1)
            } else {
                g.end.saturating_add(1)
            };
            sum_line >= start && sum_line <= end
        })
        .cloned()
        .collect();
    let deepest = by_summary
        .iter()
        .map(|g| outline_axis.group_depth(g.start, g.end))
        .max()
        .unwrap_or(0);
    by_summary
        .into_iter()
        .filter(|g| outline_axis.group_depth(g.start, g.end) == deepest)
        .collect()
}

fn cmd_detail(w: &mut dyn Workspace, p: &ValidatedParams, hide: bool) -> Outcome {
    let vietnamese = w.locale().is_none_or(|l| l.tag().starts_with("vi"));
    let (selection, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let (rows, start, end) = match resolve_outline_span(&selection, p) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    if rows {
        let all: Vec<OutlineGroup> = sheet.outlines.rows.iter().cloned().collect();
        let chosen = pick_detail_groups(
            &all,
            &sheet.outlines.rows,
            !sheet.outlines.summary_below,
            start,
            end,
        );
        for g in chosen {
            let res = if hide {
                sheet
                    .outlines
                    .rows
                    .collapse_range(g.start, g.end, &mut sheet.lines.rows)
            } else {
                sheet
                    .outlines
                    .rows
                    .expand_range(g.start, g.end, &mut sheet.lines.rows)
            };
            if let Err(e) = res {
                return Outcome::failed(e.to_string());
            }
        }
        if !hide {
            apply_autofilter_rows(sheet, vietnamese);
        }
    } else {
        let all: Vec<OutlineGroup> = sheet.outlines.cols.iter().cloned().collect();
        let chosen = pick_detail_groups(
            &all,
            &sheet.outlines.cols,
            !sheet.outlines.summary_right,
            start,
            end,
        );
        for g in chosen {
            let res = if hide {
                sheet
                    .outlines
                    .cols
                    .collapse_range(g.start, g.end, &mut sheet.lines.cols)
            } else {
                sheet
                    .outlines
                    .cols
                    .expand_range(g.start, g.end, &mut sheet.lines.cols)
            };
            if let Err(e) = res {
                return Outcome::failed(e.to_string());
            }
        }
    }
    Outcome::Done
}

fn parse_outline_level(raw: &str) -> Result<Option<u8>, Outcome> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let Ok(n) = trimmed.parse::<u8>() else {
        return Err(Outcome::failed(
            "Cấp phân cấp phải là số nguyên từ 1 đến 8.",
        ));
    };
    if !(1..=MAX_DEPTH).contains(&n) {
        return Err(Outcome::failed(
            "Cấp phân cấp phải nằm trong khoảng từ 1 đến 8.",
        ));
    }
    Ok(Some(n))
}

fn apply_level_to_axis(
    outlines: &mut vietcell_model::sheet::outline::OutlineAxis,
    lines: &mut vietcell_model::lines::Axis,
    level: u8,
) {
    let spans_and_depths: Vec<(u32, u32, u8)> = outlines
        .iter()
        .map(|g| (g.start, g.end, outlines.group_depth(g.start, g.end)))
        .collect();
    let mut touched_lines = BTreeSet::new();
    for (s, e, depth) in spans_and_depths {
        let _ = outlines.set_collapsed(s, e, depth >= level);
        for line in s..=e {
            touched_lines.insert(line);
        }
    }
    for line in touched_lines {
        if outlines.is_hidden_by_collapsed_group(line) {
            lines.hide(line, Hidden::ByFilter);
        } else if lines.get(line).hidden == Hidden::ByFilter {
            lines.show(line);
        }
    }
}

fn cmd_show_levels(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let vietnamese = w.locale().is_none_or(|l| l.tag().starts_with("vi"));
    let row_lvl = match parse_outline_level(p.text("rows").map_or("", |v| v.value())) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let col_lvl = match parse_outline_level(p.text("cols").map_or("", |v| v.value())) {
        Ok(v) => v,
        Err(o) => return o,
    };
    if row_lvl.is_none() && col_lvl.is_none() {
        return Outcome::failed("Vui lòng chỉ định cấp phân cấp cho hàng hoặc cột (từ 1 đến 8).");
    }

    let (_, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Some(lvl) = row_lvl {
        apply_level_to_axis(&mut sheet.outlines.rows, &mut sheet.lines.rows, lvl);
        apply_autofilter_rows(sheet, vietnamese);
    }
    if let Some(lvl) = col_lvl {
        apply_level_to_axis(&mut sheet.outlines.cols, &mut sheet.lines.cols, lvl);
    }
    Outcome::Done
}

fn cmd_outline_settings(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let (_, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Ok(b) = p.logical("summaryBelow") {
        sheet.outlines.summary_below = b.value();
    }
    if let Ok(b) = p.logical("summaryRight") {
        sheet.outlines.summary_right = b.value();
    }
    Outcome::Done
}

// ---------------------------------------------------------------------------
// Subtotal
// ---------------------------------------------------------------------------

fn subtotal_meta(func: &str) -> (u8, &'static str, &'static str) {
    match func {
        "count" => (3, "Đếm", "Tổng đếm"),
        "average" => (1, "Trung bình", "Trung bình chung"),
        "max" => (4, "Lớn nhất", "Lớn nhất chung"),
        "min" => (5, "Nhỏ nhất", "Nhỏ nhất chung"),
        "product" => (6, "Tích", "Tích chung"),
        "countNums" => (2, "Đếm số", "Tổng đếm số"),
        "stdDev" => (7, "Độ lệch chuẩn", "Độ lệch chuẩn chung"),
        "var" => (10, "Phương sai", "Phương sai chung"),
        _ => (9, "Tổng", "Tổng cộng"),
    }
}

fn write_cell_value(
    cells: &mut SheetCells,
    row: u32,
    col: u32,
    value: Value,
) -> Result<(), Outcome> {
    let Ok(addr) = CellAddr::new(row, col) else {
        return Err(Outcome::failed("Địa chỉ ô vượt quá giới hạn."));
    };
    let mut cell = cells
        .get(addr)
        .try_clone()
        .map_err(|e| Outcome::failed(e.to_string()))?;
    cell.content = CellContent::Value(value);
    cells
        .set(addr, cell)
        .map_err(|e| Outcome::failed(e.to_string()))?;
    Ok(())
}

fn write_cell_formula(
    cells: &mut SheetCells,
    row: u32,
    col: u32,
    source: String,
) -> Result<(), Outcome> {
    let Ok(addr) = CellAddr::new(row, col) else {
        return Err(Outcome::failed("Địa chỉ ô vượt quá giới hạn."));
    };
    let mut cell = cells
        .get(addr)
        .try_clone()
        .map_err(|e| Outcome::failed(e.to_string()))?;
    cell.content = CellContent::Formula {
        source,
        cached: Value::Blank,
        dirty: true,
    };
    cells
        .set(addr, cell)
        .map_err(|e| Outcome::failed(e.to_string()))?;
    Ok(())
}

fn cmd_subtotal(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let range_raw = p.text("range").map_or("", |v| v.value()).to_owned();
    let group_by_raw = p
        .text("groupBy")
        .map_or("", |v| v.value())
        .trim()
        .to_owned();
    let func = p.choice("function").map_or("sum", |v| v.value()).to_owned();
    let cols_raw = p.text("columns").map_or("", |v| v.value()).to_owned();
    let header = p.logical("header").is_ok_and(|v| v.value());
    let has_header = if p.logical("header").is_ok() {
        header
    } else {
        true
    };

    let (selection, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    let r = match resolve_target_range(sheet, &selection, &range_raw) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let group_col = if group_by_raw.is_empty() {
        r.left_column()
    } else if let Some(col) = parse_col_letter(&group_by_raw) {
        col
    } else if let Ok(off) = group_by_raw.parse::<u32>() {
        r.left_column().saturating_add(off)
    } else {
        return Outcome::failed("Cột phân nhóm không hợp lệ.");
    };
    if group_col < r.left_column() || group_col > r.right_column() {
        return Outcome::failed("Cột phân nhóm nằm ngoài vùng dữ liệu.");
    }

    let mut value_cols: Vec<u32> = cols_raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter_map(|s| {
            parse_col_letter(s).or_else(|| s.parse::<u32>().ok().map(|o| r.left_column() + o))
        })
        .filter(|c| *c >= r.left_column() && *c <= r.right_column())
        .collect();
    if value_cols.is_empty() {
        value_cols.push(r.right_column());
    }

    let first_data = r.top_row().saturating_add(u32::from(has_header));
    if first_data > r.bottom_row() {
        return Outcome::failed("Vùng dữ liệu không có dòng dữ liệu để tính tổng phụ.");
    }

    let mut groups: Vec<(u32, u32, String)> = Vec::new();
    let mut seen_keys: HashSet<String> = HashSet::new();
    let mut repeated_groups = false;

    let mut start = first_data;
    let mut prev_label = cell_plain_text(sheet, first_data, group_col).1;
    seen_keys.insert(fold_lower(prev_label.trim()));

    for row in (first_data + 1)..=(r.bottom_row() + 1) {
        let cur_label = if row <= r.bottom_row() {
            cell_plain_text(sheet, row, group_col).1
        } else {
            String::new()
        };
        if row > r.bottom_row() || cur_label != prev_label {
            groups.push((start, row - 1, prev_label.clone()));
            if row <= r.bottom_row() {
                let key = fold_lower(cur_label.trim());
                if !seen_keys.insert(key) {
                    repeated_groups = true;
                }
                start = row;
                prev_label = cur_label;
            }
        }
    }

    let inserted = groups.len() as u32;
    let Some(grand_row) = r
        .bottom_row()
        .checked_add(inserted)
        .and_then(|v| v.checked_add(1))
    else {
        return Outcome::failed("Bảng dữ liệu vượt quá số dòng tối đa.");
    };
    if grand_row > MAX_ROW {
        return Outcome::failed("Bảng dữ liệu vượt quá số dòng tối đa.");
    }

    // Every row from the first subtotal down shifts by up to `inserted + 1`; refuse rather than
    // drop content those shifts would push past the last row.
    if let Some(first_insert) = groups.first().map(|(_, g1, _)| g1 + 1) {
        let first_lost = MAX_ROW
            .saturating_sub(inserted + 1)
            .saturating_add(1)
            .max(first_insert);
        if let Some(cell) =
            super::row_col_ops::content_pushed_off(sheet, |at| at.row() >= first_lost)
        {
            return super::row_col_ops::pushed_off_refusal(cell);
        }
    }

    // Insert subtotal rows bottom-up so earlier indices remain valid.
    for (_, g1, _) in groups.iter().rev() {
        let insert_at = g1 + 1;
        if let Err(e) = shift_cells_down(&mut sheet.cells, insert_at, 1) {
            return Outcome::failed(e.to_string());
        }
        sheet.lines.rows.shift_insert(insert_at, 1);
    }
    // Insert grand total row after all group subtotal rows.
    if let Err(e) = shift_cells_down(&mut sheet.cells, grand_row, 1) {
        return Outcome::failed(e.to_string());
    }
    sheet.lines.rows.shift_insert(grand_row, 1);

    let (code, suffix, grand_label) = subtotal_meta(&func);
    sheet.outlines.summary_below = true;
    sheet.outlines.rows.clear();

    for (idx, (g0, g1, name)) in groups.iter().enumerate() {
        let shift = idx as u32;
        let f_start = g0 + shift;
        let f_end = g1 + shift;
        let sub_row = f_end + 1;
        let caption = if name.trim().is_empty() {
            suffix.to_owned()
        } else {
            format!("{name} {suffix}")
        };
        if let Err(o) = write_cell_value(&mut sheet.cells, sub_row, group_col, Value::text(caption))
        {
            return o;
        }
        for &c in &value_cols {
            let (Ok(tl), Ok(br)) = (CellAddr::new(f_start, c), CellAddr::new(f_end, c)) else {
                return Outcome::failed("Địa chỉ ô vượt quá giới hạn.");
            };
            let range_str = RangeAddr::new(tl, br).to_a1();
            let formula = format!("SUBTOTAL({code},{range_str})");
            if let Err(o) = write_cell_formula(&mut sheet.cells, sub_row, c, formula) {
                return o;
            }
        }
        if let Err(e) = sheet.outlines.rows.add(f_start, f_end) {
            return Outcome::failed(e.to_string());
        }
    }

    if let Err(o) = write_cell_value(
        &mut sheet.cells,
        grand_row,
        group_col,
        Value::text(grand_label),
    ) {
        return o;
    }
    for &c in &value_cols {
        let (Ok(tl), Ok(br)) = (
            CellAddr::new(first_data, c),
            CellAddr::new(grand_row - 1, c),
        ) else {
            return Outcome::failed("Địa chỉ ô vượt quá giới hạn.");
        };
        let range_str = RangeAddr::new(tl, br).to_a1();
        let formula = format!("SUBTOTAL({code},{range_str})");
        if let Err(o) = write_cell_formula(&mut sheet.cells, grand_row, c, formula) {
            return o;
        }
    }
    if let Err(e) = sheet.outlines.rows.add(first_data, grand_row - 1) {
        return Outcome::failed(e.to_string());
    }

    if repeated_groups {
        Outcome::DoneWithWarnings {
            warnings: vec![Warning::plain(
                "Cột phân nhóm chưa được sắp xếp; các nhóm trùng tên xuất hiện tách rời nhau.",
            )],
        }
    } else {
        Outcome::Done
    }
}

// ---------------------------------------------------------------------------
// Sheet View / Custom Views / Page Break Preview / Page Layout
// ---------------------------------------------------------------------------

fn set_sheet_view_mode(w: &mut dyn Workspace, mode: &str) -> Outcome {
    let (_, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let mut modes: BTreeMap<String, String> =
        read_stash(book, VIEW_MODE_STASH, Some(sheet_id)).unwrap_or_default();
    modes.insert("mode".to_owned(), mode.to_owned());
    if let Err(o) = write_stash(book, VIEW_MODE_STASH, Some(sheet_id), &modes) {
        return o;
    }
    Outcome::Done
}

fn cmd_sheet_view(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let mode = p.choice("mode").map_or("normal", |v| v.value()).to_owned();
    set_sheet_view_mode(w, &mode)
}

fn cmd_custom_views(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let action = p.choice("action").map_or("list", |v| v.value()).to_owned();
    let name = p.text("name").map_or("", |v| v.value()).trim().to_owned();

    match action.as_str() {
        "list" => {
            let (_, book, _) = match active_book_and_sheet(w) {
                Ok(v) => v,
                Err(o) => return o,
            };
            let map: BTreeMap<String, CustomViewRecord> =
                read_stash(book, CUSTOM_VIEWS_STASH, None).unwrap_or_default();
            let names: Vec<&str> = map.keys().map(String::as_str).collect();
            let text = if names.is_empty() {
                "Chưa có chế độ xem tùy chỉnh nào.".to_owned()
            } else {
                names.join(", ")
            };
            Outcome::DoneWithText {
                text,
                warnings: Vec::new(),
            }
        }
        "save" => {
            if name.is_empty() {
                return Outcome::failed("Vui lòng nhập tên chế độ xem tùy chỉnh.");
            }
            let (selection, book, sheet_id) = match active_book_and_sheet_mut(w) {
                Ok(v) => v,
                Err(o) => return o,
            };
            let Some(sheet) = book.sheet(sheet_id) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            let freeze = sheet.freeze.unwrap_or_default();
            let rec = CustomViewRecord {
                sheet: selection.sheet.clone(),
                active_cell: selection.active_cell.to_a1(),
                areas: selection.areas.iter().map(|a| a.to_a1()).collect(),
                zoom: sheet.view_zoom,
                show_gridlines: sheet.show_gridlines,
                show_headings: sheet.show_headings,
                freeze_rows: freeze.frozen_rows,
                freeze_cols: freeze.frozen_cols,
            };
            let mut map: BTreeMap<String, CustomViewRecord> =
                read_stash(book, CUSTOM_VIEWS_STASH, None).unwrap_or_default();
            map.insert(name, rec);
            if let Err(o) = write_stash(book, CUSTOM_VIEWS_STASH, None, &map) {
                return o;
            }
            Outcome::Done
        }
        "show" => {
            if name.is_empty() {
                return Outcome::failed("Vui lòng nhập tên chế độ xem cần mở.");
            }
            let (_, book, _) = match active_book_and_sheet_mut(w) {
                Ok(v) => v,
                Err(o) => return o,
            };
            let map: BTreeMap<String, CustomViewRecord> =
                read_stash(book, CUSTOM_VIEWS_STASH, None).unwrap_or_default();
            let Some(rec) = map.get(&name).cloned() else {
                return Outcome::failed("Không tìm thấy chế độ xem tùy chỉnh.");
            };
            let Some(target_id) = book.sheet_named(&rec.sheet).map(Sheet::id) else {
                return Outcome::failed("Trang tính của chế độ xem không còn tồn tại.");
            };
            if let Some(sheet) = book.sheet_mut(target_id) {
                sheet.view_zoom = rec.zoom.clamp(10, 400);
                sheet.show_gridlines = rec.show_gridlines;
                sheet.show_headings = rec.show_headings;
                sheet.freeze = if rec.freeze_rows == 0 && rec.freeze_cols == 0 {
                    None
                } else {
                    Some(FreezePoint {
                        frozen_rows: rec.freeze_rows,
                        frozen_cols: rec.freeze_cols,
                    })
                };
            }
            if let Ok(active_cell) = rec.active_cell.parse::<CellAddr>() {
                let mut sel = crate::session::Selection::new(rec.sheet, active_cell);
                sel.areas = rec
                    .areas
                    .iter()
                    .filter_map(|a| a.parse::<RangeAddr>().ok())
                    .collect();
                let _ = w.command_set_selection(sel);
            }
            Outcome::Done
        }
        "delete" => {
            if name.is_empty() {
                return Outcome::failed("Vui lòng nhập tên chế độ xem cần xóa.");
            }
            let (_, book, _) = match active_book_and_sheet_mut(w) {
                Ok(v) => v,
                Err(o) => return o,
            };
            let mut map: BTreeMap<String, CustomViewRecord> =
                read_stash(book, CUSTOM_VIEWS_STASH, None).unwrap_or_default();
            if map.remove(&name).is_none() {
                return Outcome::failed("Không tìm thấy chế độ xem tùy chỉnh.");
            }
            if let Err(o) = write_stash(book, CUSTOM_VIEWS_STASH, None, &map) {
                return o;
            }
            Outcome::Done
        }
        _ => Outcome::failed("Thao tác chế độ xem không hợp lệ."),
    }
}

fn cmd_page_breaks(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let action = p
        .choice("action")
        .map_or("insert", |v| v.value())
        .to_owned();
    let cell_raw = p.text("cell").map_or("", |v| v.value()).trim().to_owned();

    let (selection, book, sheet_id) = match active_book_and_sheet_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    if action == "reset" {
        sheet.print.row_breaks.clear();
        sheet.print.column_breaks.clear();
        return Outcome::Done;
    }

    let at = if cell_raw.is_empty() {
        selection.active_cell
    } else {
        match cell_raw.parse::<CellAddr>() {
            Ok(c) => c,
            Err(e) => return Outcome::failed(e.to_string()),
        }
    };

    match action.as_str() {
        "insert" => {
            if at.row() > 1 && !sheet.print.row_breaks.contains(&at.row()) {
                sheet.print.row_breaks.push(at.row());
                sheet.print.row_breaks.sort_unstable();
            }
            if at.column() > 1 && !sheet.print.column_breaks.contains(&at.column()) {
                sheet.print.column_breaks.push(at.column());
                sheet.print.column_breaks.sort_unstable();
            }
            Outcome::Done
        }
        "remove" => {
            sheet.print.row_breaks.retain(|&r| r != at.row());
            sheet.print.column_breaks.retain(|&c| c != at.column());
            Outcome::Done
        }
        _ => Outcome::failed("Thao tác ngắt trang không hợp lệ."),
    }
}

// ---------------------------------------------------------------------------
// Parameter schemas & registration
// ---------------------------------------------------------------------------

const FILTER_PARAMS: &[ParamSpec] = &[ParamSpec::optional(
    "range",
    ParamKind::Text,
    "Vùng dữ liệu cần lọc",
    "",
)];

const FILTER_BY_PARAMS: &[ParamSpec] = &[
    ParamSpec::required(
        "column",
        ParamKind::Text,
        "Cột cần lọc (chỉ số từ 0 hoặc chữ cái cột)",
    ),
    ParamSpec::optional(
        "values",
        ParamKind::Text,
        "Danh sách giá trị lọc, phân tách bởi dấu phẩy",
        "",
    ),
    ParamSpec::optional(
        "clear",
        ParamKind::Logical,
        "Xóa điều kiện lọc của cột",
        "false",
    ),
    ParamSpec::optional("blanks", ParamKind::Logical, "Bao gồm ô trống", "false"),
    ParamSpec::optional("op", ParamKind::Text, "Toán tử lọc tùy chỉnh", ""),
    ParamSpec::optional(
        "value",
        ParamKind::Text,
        "Giá trị so sánh cho toán tử lọc",
        "",
    ),
];

const ADV_FILTER_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("range", ParamKind::Text, "Vùng dữ liệu nguồn", ""),
    ParamSpec::optional("criteria", ParamKind::Text, "Vùng điều kiện lọc", ""),
    ParamSpec::choice(
        "mode",
        "Chế độ lọc nâng cao",
        &["inPlace", "copy"],
        Some("inPlace"),
    ),
    ParamSpec::optional("copyTo", ParamKind::Text, "Ô đích khi sao chép kết quả", ""),
    ParamSpec::optional(
        "unique",
        ParamKind::Logical,
        "Chỉ giữ các dòng duy nhất",
        "false",
    ),
];

const FILTER_VIEW_PARAMS: &[ParamSpec] = &[
    ParamSpec::choice(
        "action",
        "Thao tác chế độ lọc",
        &["list", "save", "apply", "delete", "exit"],
        Some("list"),
    ),
    ParamSpec::optional("name", ParamKind::Text, "Tên chế độ lọc", ""),
];

const OUTLINE_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("rows", ParamKind::Text, "Phạm vi hàng (ví dụ 2:5)", ""),
    ParamSpec::optional("cols", ParamKind::Text, "Phạm vi cột (ví dụ B:D)", ""),
    ParamSpec::choice(
        "by",
        "Trục phân nhóm",
        &["auto", "rows", "cols"],
        Some("auto"),
    ),
];

const SHOW_LEVELS_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("rows", ParamKind::Text, "Cấp phân cấp hàng (1..8)", ""),
    ParamSpec::optional("cols", ParamKind::Text, "Cấp phân cấp cột (1..8)", ""),
];

const OUTLINE_SETTINGS_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional(
        "summaryBelow",
        ParamKind::Logical,
        "Dòng tổng hợp nằm dưới chi tiết",
        "true",
    ),
    ParamSpec::optional(
        "summaryRight",
        ParamKind::Logical,
        "Cột tổng hợp nằm bên phải chi tiết",
        "true",
    ),
];

const SUBTOTAL_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional(
        "range",
        ParamKind::Text,
        "Vùng dữ liệu cần tính tổng phụ",
        "",
    ),
    ParamSpec::optional("groupBy", ParamKind::Text, "Cột phân nhóm", ""),
    ParamSpec::choice(
        "function",
        "Hàm tổng hợp",
        &[
            "sum",
            "count",
            "average",
            "max",
            "min",
            "product",
            "countNums",
            "stdDev",
            "var",
        ],
        Some("sum"),
    ),
    ParamSpec::optional("columns", ParamKind::Text, "Các cột tính tổng phụ", ""),
    ParamSpec::optional(
        "header",
        ParamKind::Logical,
        "Dòng đầu tiên là tiêu đề",
        "true",
    ),
];

const SHEET_VIEW_PARAMS: &[ParamSpec] = &[ParamSpec::choice(
    "mode",
    "Chế độ hiển thị trang tính",
    &["normal", "pageLayout", "pageBreakPreview"],
    Some("normal"),
)];

const CUSTOM_VIEWS_PARAMS: &[ParamSpec] = &[
    ParamSpec::choice(
        "action",
        "Thao tác chế độ xem tùy chỉnh",
        &["list", "save", "show", "delete"],
        Some("list"),
    ),
    ParamSpec::optional("name", ParamKind::Text, "Tên chế độ xem", ""),
];

const PAGE_BREAKS_PARAMS: &[ParamSpec] = &[
    ParamSpec::choice(
        "action",
        "Thao tác ngắt trang",
        &["insert", "remove", "reset"],
        Some("insert"),
    ),
    ParamSpec::optional("cell", ParamKind::Text, "Ô đặt hoặc xóa ngắt trang", ""),
];

pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
        Undo,
    );
    let entries: [Entry; 19] = [
        (
            "data.filter",
            "Lọc tự động",
            FILTER_PARAMS,
            cmd_filter,
            Undo::Undoable,
        ),
        (
            "data.filterBy",
            "Lọc theo cột",
            FILTER_BY_PARAMS,
            cmd_filter_by,
            Undo::Undoable,
        ),
        (
            "data.clearFilter",
            "Xóa bộ lọc",
            &[],
            cmd_clear_filter,
            Undo::Undoable,
        ),
        (
            "data.reapply",
            "Áp dụng lại bộ lọc",
            &[],
            cmd_reapply,
            Undo::Undoable,
        ),
        (
            "data.advancedFilter",
            "Lọc nâng cao",
            ADV_FILTER_PARAMS,
            cmd_advanced_filter,
            Undo::Undoable,
        ),
        (
            "data.filterView",
            "Chế độ lọc",
            FILTER_VIEW_PARAMS,
            cmd_filter_view,
            Undo::Undoable,
        ),
        (
            "data.group",
            "Nhóm phân cấp",
            OUTLINE_PARAMS,
            cmd_group,
            Undo::Undoable,
        ),
        (
            "data.ungroup",
            "Bỏ nhóm phân cấp",
            OUTLINE_PARAMS,
            cmd_ungroup,
            Undo::Undoable,
        ),
        (
            "data.hideDetail",
            "Ẩn chi tiết",
            OUTLINE_PARAMS,
            |w, p| cmd_detail(w, p, true),
            Undo::Undoable,
        ),
        (
            "data.showDetail",
            "Hiện chi tiết",
            OUTLINE_PARAMS,
            |w, p| cmd_detail(w, p, false),
            Undo::Undoable,
        ),
        (
            "data.showLevels",
            "Hiển thị cấp phân cấp",
            SHOW_LEVELS_PARAMS,
            cmd_show_levels,
            Undo::Undoable,
        ),
        (
            "data.outlineSettings",
            "Cài đặt phân cấp",
            OUTLINE_SETTINGS_PARAMS,
            cmd_outline_settings,
            Undo::Undoable,
        ),
        (
            "data.subtotal",
            "Tổng phụ",
            SUBTOTAL_PARAMS,
            cmd_subtotal,
            Undo::Undoable,
        ),
        (
            "view.normal",
            "Chế độ xem bình thường",
            &[],
            |w, _| set_sheet_view_mode(w, "normal"),
            Undo::Undoable,
        ),
        (
            "view.pageLayout",
            "Bố cục trang",
            &[],
            |w, _| set_sheet_view_mode(w, "pageLayout"),
            Undo::Undoable,
        ),
        (
            "view.pageBreakPreview",
            "Xem trước ngắt trang",
            &[],
            |w, _| set_sheet_view_mode(w, "pageBreakPreview"),
            Undo::Undoable,
        ),
        (
            "view.customViews",
            "Chế độ xem tùy chỉnh",
            CUSTOM_VIEWS_PARAMS,
            cmd_custom_views,
            Undo::Undoable,
        ),
        (
            "view.sheetView",
            "Chế độ xem trang tính",
            SHEET_VIEW_PARAMS,
            cmd_sheet_view,
            Undo::Undoable,
        ),
        (
            "pageLayout.breaks",
            "Ngắt trang",
            PAGE_BREAKS_PARAMS,
            cmd_page_breaks,
            Undo::Undoable,
        ),
    ];

    for (id, label, params, run, undo) in entries {
        registry.register(CommandSpec {
            id: CommandId::new(id).map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label,
            description: label,
            menu: None,
            shortcut: None,
            params,
            enabled: spec::needs_document,
            undo,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}

/// The sheet's view mode as set by the View tab: "normal", "pageLayout" or
/// "pageBreakPreview".
pub fn view_mode(book: &Workbook, sheet: &vietcell_model::sheet::Sheet) -> String {
    read_stash::<BTreeMap<String, String>>(book, VIEW_MODE_STASH, Some(sheet.id()))
        .and_then(|modes| modes.get("mode").cloned())
        .unwrap_or_else(|| "normal".to_owned())
}
