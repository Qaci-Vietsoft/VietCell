//! Metadata follows the same row permutation as its cells, inside the affected block only.
use std::collections::BTreeMap;
use vietcell_core::addr::{CellAddr, RangeAddr};
use vietcell_i18n::t;
use vietcell_model::sheet::Sheet;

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
