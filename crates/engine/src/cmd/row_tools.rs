//! Metadata follows the same row permutation as its cells, inside the affected block only.
use std::collections::BTreeMap;
use vietcell_core::addr::{CellAddr, RangeAddr};
use vietcell_i18n::t;
use vietcell_model::sheet::Sheet;

/// How a row insert/delete changes one range-holding object's span -- the same rule Excel
/// applies to a table, a conditional formatting rule, a chart's source range, and so on: an
/// edit strictly above the range shifts it; an edit that lands inside the range grows or shrinks
/// it; an edit strictly below leaves it alone.
///
/// `at`/`count` describe the inserted block: rows `at..at+count` (1-indexed, `count` rows) are
/// new. Returns the adjusted range, or the same range unchanged if the insert does not touch it.
pub(super) fn shift_range_for_row_insert(range: RangeAddr, at: u32, count: u32) -> RangeAddr {
    let (top, bottom) = (range.top_row(), range.bottom_row());
    let (new_top, new_bottom) = if at <= top {
        (top.saturating_add(count), bottom.saturating_add(count))
    } else if at <= bottom {
        // The insert point is inside the range (including its own last row, since inserting
        // "above row N" through a block that ends at N is still inside it): the range grows to
        // cover the new rows, same as a table or a CF rule growing when a row is inserted
        // through its middle in Excel.
        (top, bottom.saturating_add(count))
    } else {
        (top, bottom)
    };
    let (Ok(first), Ok(second)) = (
        CellAddr::new(new_top, range.left_column()),
        CellAddr::new(new_bottom, range.right_column()),
    ) else {
        return range;
    };
    RangeAddr::new(first, second)
}

/// The row-delete counterpart of [`shift_range_for_row_insert`]. Rows `at..at+count` (1-indexed)
/// are being removed. `None` means the whole range was inside the deleted block and no longer
/// has anything left to cover; the caller decides what that means for its object (dropping it,
/// or leaving it as a reported conflict).
pub(super) fn shift_range_for_row_delete(
    range: RangeAddr,
    at: u32,
    count: u32,
) -> Option<RangeAddr> {
    let del_end = at.saturating_add(count).saturating_sub(1);
    let (top, bottom) = (range.top_row(), range.bottom_row());
    let new_top = if top < at {
        top
    } else if top > del_end {
        top.saturating_sub(count)
    } else {
        at
    };
    let new_bottom = if bottom < at {
        bottom
    } else if bottom > del_end {
        bottom.saturating_sub(count)
    } else {
        at.saturating_sub(1)
    };
    if new_top > new_bottom || new_bottom == 0 {
        return None;
    }
    let (Ok(first), Ok(second)) = (
        CellAddr::new(new_top, range.left_column()),
        CellAddr::new(new_bottom, range.right_column()),
    ) else {
        return None;
    };
    Some(RangeAddr::new(first, second))
}

/// The column counterpart of [`shift_range_for_row_insert`]. Columns `at..at+count` (1-indexed,
/// `count` columns) are new.
pub(super) fn shift_range_for_col_insert(range: RangeAddr, at: u32, count: u32) -> RangeAddr {
    let (left, right) = (range.left_column(), range.right_column());
    let (new_left, new_right) = if at <= left {
        (left.saturating_add(count), right.saturating_add(count))
    } else if at <= right {
        (left, right.saturating_add(count))
    } else {
        (left, right)
    };
    let (Ok(first), Ok(second)) = (
        CellAddr::new(range.top_row(), new_left),
        CellAddr::new(range.bottom_row(), new_right),
    ) else {
        return range;
    };
    RangeAddr::new(first, second)
}

/// The column counterpart of [`shift_range_for_row_delete`]. Columns `at..at+count` (1-indexed)
/// are being removed.
pub(super) fn shift_range_for_col_delete(
    range: RangeAddr,
    at: u32,
    count: u32,
) -> Option<RangeAddr> {
    let del_end = at.saturating_add(count).saturating_sub(1);
    let (left, right) = (range.left_column(), range.right_column());
    let new_left = if left < at {
        left
    } else if left > del_end {
        left.saturating_sub(count)
    } else {
        at
    };
    let new_right = if right < at {
        right
    } else if right > del_end {
        right.saturating_sub(count)
    } else {
        at.saturating_sub(1)
    };
    if new_left > new_right || new_right == 0 {
        return None;
    }
    let (Ok(first), Ok(second)) = (
        CellAddr::new(range.top_row(), new_left),
        CellAddr::new(range.bottom_row(), new_right),
    ) else {
        return None;
    };
    Some(RangeAddr::new(first, second))
}

/// Grow or shift every table's range and every conditional-formatting rule's ranges for a column
/// insert, the column-side counterpart of [`adjust_structural_ranges_for_row_insert`].
pub(super) fn adjust_structural_ranges_for_col_insert(sheet: &mut Sheet, at: u32, count: u32) {
    // Validation ranges, and a list's source range, follow like conditional-format ranges.
    for rule in &mut sheet.validations {
        for r in &mut rule.ranges {
            *r = shift_range_for_col_insert(*r, at, count);
        }
        if let vietcell_model::validation::ValidationKind::Range { source } = &mut rule.kind {
            *source = shift_range_for_col_insert(*source, at, count);
        }
    }
    for table in &mut sheet.tables {
        table.range = shift_range_for_col_insert(table.range, at, count);
    }
    for rule in sheet.cf_rules.iter_mut() {
        for r in &mut rule.ranges {
            *r = shift_range_for_col_insert(*r, at, count);
        }
    }
}

/// The column-delete counterpart of [`adjust_structural_ranges_for_col_insert`].
pub(super) fn adjust_structural_ranges_for_col_delete(sheet: &mut Sheet, at: u32, count: u32) {
    // Validation ranges follow like conditional-format ranges; a rule whose every range was
    // deleted goes, as in Excel.
    for rule in &mut sheet.validations {
        rule.ranges = rule
            .ranges
            .iter()
            .filter_map(|r| shift_range_for_col_delete(*r, at, count))
            .collect();
        if let vietcell_model::validation::ValidationKind::Range { source } = &mut rule.kind
            && let Some(shifted) = shift_range_for_col_delete(*source, at, count)
        {
            *source = shifted;
        }
    }
    sheet.validations.retain(|rule| !rule.ranges.is_empty());
    for table in &mut sheet.tables {
        if let Some(shifted) = shift_range_for_col_delete(table.range, at, count) {
            table.range = shifted;
        }
    }
    for rule in sheet.cf_rules.iter_mut() {
        for r in &mut rule.ranges {
            if let Some(shifted) = shift_range_for_col_delete(*r, at, count) {
                *r = shifted;
            }
        }
    }
}

/// Grow or shift every table's range and every conditional-formatting rule's ranges for a row
/// insert, the structural-edit coverage a table and a CF rule need exactly like a formula
/// reference does.
pub(super) fn adjust_structural_ranges_for_row_insert(sheet: &mut Sheet, at: u32, count: u32) {
    // Validation ranges, and a list's source range, follow like conditional-format ranges.
    for rule in &mut sheet.validations {
        for r in &mut rule.ranges {
            *r = shift_range_for_row_insert(*r, at, count);
        }
        if let vietcell_model::validation::ValidationKind::Range { source } = &mut rule.kind {
            *source = shift_range_for_row_insert(*source, at, count);
        }
    }
    for table in &mut sheet.tables {
        table.range = shift_range_for_row_insert(table.range, at, count);
    }
    for rule in sheet.cf_rules.iter_mut() {
        for r in &mut rule.ranges {
            *r = shift_range_for_row_insert(*r, at, count);
        }
    }
}

/// The row-delete counterpart of [`adjust_structural_ranges_for_row_insert`]. A table or CF rule
/// entirely inside the deleted rows is left with its range unchanged -- the caller (`row_delete`)
/// still has to decide whether that is itself worth reporting; this function only computes the
/// geometry, not the policy.
pub(super) fn adjust_structural_ranges_for_row_delete(sheet: &mut Sheet, at: u32, count: u32) {
    // Validation ranges follow like conditional-format ranges; a rule whose every range was
    // deleted goes, as in Excel.
    for rule in &mut sheet.validations {
        rule.ranges = rule
            .ranges
            .iter()
            .filter_map(|r| shift_range_for_row_delete(*r, at, count))
            .collect();
        if let vietcell_model::validation::ValidationKind::Range { source } = &mut rule.kind
            && let Some(shifted) = shift_range_for_row_delete(*source, at, count)
        {
            *source = shifted;
        }
    }
    sheet.validations.retain(|rule| !rule.ranges.is_empty());
    for table in &mut sheet.tables {
        if let Some(shifted) = shift_range_for_row_delete(table.range, at, count) {
            table.range = shifted;
        }
    }
    for rule in sheet.cf_rules.iter_mut() {
        for r in &mut rule.ranges {
            if let Some(shifted) = shift_range_for_row_delete(*r, at, count) {
                *r = shifted;
            }
        }
    }
}

pub(super) fn intersects_array(sheet: &Sheet, block: RangeAddr) -> bool {
    sheet.spill_ranges.values().any(|array| {
        array.left_column() <= block.right_column()
            && array.right_column() >= block.left_column()
            && array.top_row() <= block.bottom_row()
            && array.bottom_row() >= block.top_row()
    })
}
fn remap<T>(
    map: &mut BTreeMap<CellAddr, T>,
    block: RangeAddr,
    first_row: u32,
    rows: &BTreeMap<u32, u32>,
) -> Result<(), &'static str> {
    let addresses: Vec<_> = map
        .keys()
        .copied()
        .filter(|a| a.row() >= first_row && block.contains(*a))
        .collect();
    // Remove every source first: an overlapping move must not overwrite metadata not moved yet.
    let entries: Vec<_> = addresses
        .into_iter()
        .filter_map(|a| map.remove(&a).map(|value| (a, value)))
        .collect();
    for (from, value) in entries {
        if let Some(row) = rows.get(&from.row()) {
            let target = CellAddr::new(*row, from.column())
                .map_err(|_| t!("The moved block leaves the grid"))?;
            map.insert(target, value);
        }
        // A source row absent from the permutation was removed as a duplicate.
    }
    Ok(())
}
pub(super) fn move_annotations(
    sheet: &mut Sheet,
    block: RangeAddr,
    first_row: u32,
    rows: &BTreeMap<u32, u32>,
) -> Result<(), &'static str> {
    remap(&mut sheet.notes, block, first_row, rows)?;
    remap(&mut sheet.hyperlinks, block, first_row, rows)
}

fn remap_cols<T>(
    map: &mut BTreeMap<CellAddr, T>,
    start_col: u32,
    cols: &BTreeMap<u32, u32>,
) -> Result<(), &'static str> {
    let addresses: Vec<_> = map
        .keys()
        .copied()
        .filter(|a| a.column() >= start_col)
        .collect();
    let entries: Vec<_> = addresses
        .into_iter()
        .filter_map(|a| map.remove(&a).map(|value| (a, value)))
        .collect();
    for (from, value) in entries {
        if let Some(col) = cols.get(&from.column()) {
            let target = CellAddr::new(from.row(), *col)
                .map_err(|_| t!("The moved block leaves the grid"))?;
            map.insert(target, value);
        }
        // Absent columns were in the deleted range — drop them.
    }
    Ok(())
}

/// Move annotation metadata for a column insert/delete.
///
/// `cols` maps old column index -> new column index for all columns that survive and shift.
/// Columns absent from the map (deleted range) are dropped.
pub(super) fn move_annotations_cols(
    sheet: &mut Sheet,
    start_col: u32,
    cols: &BTreeMap<u32, u32>,
) -> Result<(), &'static str> {
    remap_cols(&mut sheet.notes, start_col, cols)?;
    remap_cols(&mut sheet.hyperlinks, start_col, cols)
}
