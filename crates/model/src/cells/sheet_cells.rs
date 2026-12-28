use super::{
    alloc::{AllocationBudget, StorageError, reserve},
    band::{BAND_COLUMNS, BAND_ROWS, Band, BandRef, Slot},
    cell::{BLANK_CELL, Cell, CellContent, ClearKind},
    used_range::UsedRange,
};
use std::sync::{Arc, OnceLock};
use vietcell_core::addr::{CellAddr, MAX_ROW};
use vietcell_core::value::Value;

#[derive(Debug, Default)]
pub(crate) struct Root {
    pub bands: Vec<BandRef>,
    pub cells: usize,
    pub bytes: usize,
    pub used_cache: OnceLock<Option<UsedRange>>,
}
impl PartialEq for Root {
    fn eq(&self, other: &Self) -> bool {
        self.bands == other.bands
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SheetCells {
    pub(crate) root: Arc<Root>,
    budget: AllocationBudget,
}
impl Default for SheetCells {
    fn default() -> Self {
        Self::new(AllocationBudget::default())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WriteStats {
    pub copied_bands: usize,
    pub copied_cells: usize,
}

impl SheetCells {
    pub fn new(budget: AllocationBudget) -> Self {
        Self {
            root: Arc::new(Root::default()),
            budget,
        }
    }
    pub fn len(&self) -> usize {
        self.root.cells
    }
    pub fn is_empty(&self) -> bool {
        self.root.cells == 0
    }
    pub fn band_count(&self) -> usize {
        self.root.bands.len()
    }
    pub fn estimated_bytes(&self) -> usize {
        self.root.bytes
    }
    pub fn used_range(&self) -> Option<UsedRange> {
        *self
            .root
            .used_cache
            .get_or_init(|| bounds(&self.root.bands))
    }
    /// `range` with its bottom and right edges pulled in to the last row and column that hold
    /// anything. Cells beyond them are blank, so a read-only scan of the result sees exactly
    /// what a scan of `range` would -- but a whole-sheet range is seventeen billion cells, and
    /// a scan of it never finishes. The top-left corner is kept, so a range's first row is
    /// still its header. On an empty sheet, just the top-left cell.
    pub fn within_used(
        &self,
        range: vietcell_core::addr::RangeAddr,
    ) -> vietcell_core::addr::RangeAddr {
        let first = range.first();
        let Some(used) = self.used_range() else {
            return vietcell_core::addr::RangeAddr::single(first);
        };
        let bottom = range.bottom_row().min(used.bottom.max(range.top_row()));
        let right = range
            .right_column()
            .min(used.right.max(range.left_column()));
        match CellAddr::new(bottom, right) {
            Ok(last) => vietcell_core::addr::RangeAddr::new(first, last),
            Err(_) => range,
        }
    }
    pub fn budget(&self) -> AllocationBudget {
        self.budget
    }
    pub fn get(&self, address: CellAddr) -> &Cell {
        let index = (address.row() - 1) / BAND_ROWS;
        let key = ((address.row() - 1) % BAND_ROWS) * BAND_COLUMNS + address.column() - 1;
        let Ok(pos) = self.root.bands.binary_search_by_key(&index, |b| b.index) else {
            return &BLANK_CELL;
        };
        let Some(band) = self.root.bands.get(pos) else {
            return &BLANK_CELL;
        };
        let Ok(slot) = band.data.slots.binary_search_by_key(&key, |s| s.key) else {
            return &BLANK_CELL;
        };
        band.data
            .slots
            .get(slot)
            .map_or(&BLANK_CELL, |slot| &slot.cell)
    }
    pub fn iter(&self) -> impl Iterator<Item = (CellAddr, &Cell)> {
        self.root.bands.iter().flat_map(|band| {
            band.data.slots.iter().filter_map(move |slot| {
                let row = band.index * BAND_ROWS + slot.key / BAND_COLUMNS + 1;
                let col = slot.key % BAND_COLUMNS + 1;
                CellAddr::new(row, col)
                    .ok()
                    .map(|address| (address, &slot.cell))
            })
        })
    }
    pub fn visible(&self, range: UsedRange) -> impl Iterator<Item = (CellAddr, &Cell)> {
        self.root
            .bands
            .iter()
            .filter(move |band| {
                let start = band.index * BAND_ROWS + 1;
                start <= range.bottom && start + BAND_ROWS > range.top
            })
            .flat_map(move |band| {
                band.data.slots.iter().filter_map(move |slot| {
                    CellAddr::new(
                        band.index * BAND_ROWS + slot.key / BAND_COLUMNS + 1,
                        slot.key % BAND_COLUMNS + 1,
                    )
                    .ok()
                    .filter(|a| range.contains(*a))
                    .map(|a| (a, &slot.cell))
                })
            })
    }
    pub fn set(&mut self, address: CellAddr, cell: Cell) -> Result<WriteStats, StorageError> {
        let cell = nfc_cell(cell);
        cell.validate()?;
        let old = self.get(address);
        if old == &cell || (old.is_empty() && cell.is_empty()) {
            return Ok(WriteStats::default());
        }
        let remove = cell.is_empty();
        let old_bytes = if old.is_empty() {
            0
        } else {
            old.estimated_bytes()
        };
        let new_bytes = if remove { 0 } else { cell.estimated_bytes() };
        let count = self
            .len()
            .saturating_sub(usize::from(!old.is_empty()))
            .saturating_add(usize::from(!remove));
        let bytes = self
            .root
            .bytes
            .saturating_sub(old_bytes)
            .saturating_add(new_bytes);
        if count > self.budget.cells || bytes > self.budget.content_bytes {
            return Err(StorageError::OutOfMemory {
                operation: "write cell",
            });
        }
        let band_index = (address.row() - 1) / BAND_ROWS;
        let key = ((address.row() - 1) % BAND_ROWS) * BAND_COLUMNS + address.column() - 1;
        let root_shared = Arc::strong_count(&self.root) > 1 || Arc::weak_count(&self.root) > 0;
        // All data copies and growth reservations happen before replacing the live root.
        let mut next = if root_shared {
            let mut bands = Vec::new();
            reserve(&mut bands, self.root.bands.len() + 1, "copy band directory")?;
            bands.extend(self.root.bands.iter().cloned());
            Some(Root {
                bands,
                cells: self.root.cells,
                bytes: self.root.bytes,
                used_cache: self.root.used_cache.clone(),
            })
        } else {
            None
        };
        let root = match &mut next {
            Some(root) => root,
            None => Arc::get_mut(&mut self.root).ok_or(StorageError::OutOfMemory {
                operation: "acquire cell directory",
            })?,
        };
        let pos = match root.bands.binary_search_by_key(&band_index, |b| b.index) {
            Ok(pos) => pos,
            Err(pos) => {
                let mut band = Band::default();
                reserve(&mut band.slots, 1, "grow cell band")?;
                reserve(&mut root.bands, 1, "add cell band")?;
                root.bands.insert(
                    pos,
                    BandRef {
                        index: band_index,
                        data: Arc::new(band),
                    },
                );
                pos
            }
        };
        let band_ref = root.bands.get_mut(pos).ok_or(StorageError::OutOfMemory {
            operation: "locate cell band",
        })?;
        let mut stats = WriteStats::default();
        let mut fork =
            if Arc::strong_count(&band_ref.data) > 1 || Arc::weak_count(&band_ref.data) > 0 {
                stats.copied_bands = 1;
                stats.copied_cells = band_ref.data.len();
                Some(band_ref.data.try_fork()?)
            } else {
                None
            };
        let band = match &mut fork {
            Some(band) => band,
            None => Arc::get_mut(&mut band_ref.data).ok_or(StorageError::OutOfMemory {
                operation: "acquire cell band",
            })?,
        };
        match band.slots.binary_search_by_key(&key, |s| s.key) {
            Ok(slot) if remove => {
                band.slots.remove(slot);
            }
            Ok(slot) => {
                if let Some(stored) = band.slots.get_mut(slot) {
                    stored.cell = cell;
                }
            }
            Err(slot) if !remove => {
                reserve(&mut band.slots, 1, "grow cell band")?;
                band.slots.insert(slot, Slot { key, cell });
            }
            Err(_) => {}
        }
        if let Some(fork) = fork {
            band_ref.data = Arc::new(fork);
        }
        let band_empty = band_ref.data.is_empty();
        if band_empty {
            root.bands.remove(pos);
        }
        root.cells = count;
        root.bytes = bytes;
        if remove {
            root.used_cache.take();
        } else if let Some(used) = root.used_cache.get_mut() {
            include(used, address);
        }
        if let Some(next) = next {
            self.root = Arc::new(next);
        }
        Ok(stats)
    }
    pub fn clear(
        &mut self,
        address: CellAddr,
        kind: ClearKind,
    ) -> Result<WriteStats, StorageError> {
        self.set(address, self.get(address).cleared(kind)?)
    }
    pub fn write_batch(
        &mut self,
        entries: impl IntoIterator<Item = (CellAddr, Cell)>,
    ) -> Result<WriteStats, StorageError> {
        let before = self.clone();
        let mut stats = WriteStats::default();
        for (address, cell) in entries {
            match self.set(address, cell) {
                Ok(step) => {
                    stats.copied_bands += step.copied_bands;
                    stats.copied_cells += step.copied_cells;
                }
                Err(error) => {
                    *self = before;
                    return Err(error);
                }
            }
        }
        Ok(stats)
    }
}
/// Shift all cells at rows >= `start_row` downward by `count` rows (insert semantics).
///
/// Rows that would exceed `MAX_ROW` are dropped; existing cells in the vacated rows are cleared.
pub fn shift_cells_down(
    cells: &mut SheetCells,
    start_row: u32,
    count: u32,
) -> Result<(), StorageError> {
    // Collect all (address, cell) pairs that need to move.
    let entries: Vec<(CellAddr, Cell)> = cells
        .iter()
        .filter(|(a, _)| a.row() >= start_row)
        .filter_map(|(a, cell)| {
            let new_row = a.row().checked_add(count)?;
            if new_row > MAX_ROW {
                return None; // drop cells pushed beyond the grid
            }
            let new_addr = CellAddr::new(new_row, a.column()).ok()?;
            cell.try_clone().ok().map(|c| (new_addr, c))
        })
        .collect();
    // Erase the source range first to avoid collisions during re-insertion.
    let sources: Vec<CellAddr> = cells
        .iter()
        .filter(|(a, _)| a.row() >= start_row)
        .map(|(a, _)| a)
        .collect();
    for addr in sources {
        cells.set(addr, Cell::default())?;
    }
    cells.write_batch(entries)?;
    Ok(())
}

/// Shift all cells at rows >= `start_row` upward by `count` rows (delete semantics).
///
/// Cells in the deleted range (`start_row ..= start_row + count - 1`) are dropped.
pub fn shift_cells_up(
    cells: &mut SheetCells,
    start_row: u32,
    count: u32,
) -> Result<(), StorageError> {
    let first_kept = start_row.saturating_add(count);
    let entries: Vec<(CellAddr, Cell)> = cells
        .iter()
        .filter(|(a, _)| a.row() >= first_kept)
        .filter_map(|(a, cell)| {
            let new_row = a.row().checked_sub(count)?;
            if new_row < 1 {
                return None;
            }
            let new_addr = CellAddr::new(new_row, a.column()).ok()?;
            cell.try_clone().ok().map(|c| (new_addr, c))
        })
        .collect();
    // Erase from start_row onwards before re-inserting at the shifted positions.
    let sources: Vec<CellAddr> = cells
        .iter()
        .filter(|(a, _)| a.row() >= start_row)
        .map(|(a, _)| a)
        .collect();
    for addr in sources {
        cells.set(addr, Cell::default())?;
    }
    cells.write_batch(entries)?;
    Ok(())
}

/// Shift all cells at columns >= `start_col` rightward by `count` columns (insert semantics).
pub fn shift_cells_right(
    cells: &mut SheetCells,
    start_col: u32,
    count: u32,
) -> Result<(), StorageError> {
    use vietcell_core::addr::MAX_COLUMN;
    let entries: Vec<(CellAddr, Cell)> = cells
        .iter()
        .filter(|(a, _)| a.column() >= start_col)
        .filter_map(|(a, cell)| {
            let new_col = a.column().checked_add(count)?;
            if new_col > MAX_COLUMN {
                return None;
            }
            let new_addr = CellAddr::new(a.row(), new_col).ok()?;
            cell.try_clone().ok().map(|c| (new_addr, c))
        })
        .collect();
    let sources: Vec<CellAddr> = cells
        .iter()
        .filter(|(a, _)| a.column() >= start_col)
        .map(|(a, _)| a)
        .collect();
    for addr in sources {
        cells.set(addr, Cell::default())?;
    }
    cells.write_batch(entries)?;
    Ok(())
}

/// Shift all cells at columns >= `start_col` leftward by `count` columns (delete semantics).
///
/// Cells in the deleted range are dropped.
pub fn shift_cells_left(
    cells: &mut SheetCells,
    start_col: u32,
    count: u32,
) -> Result<(), StorageError> {
    let first_kept = start_col.saturating_add(count);
    let entries: Vec<(CellAddr, Cell)> = cells
        .iter()
        .filter(|(a, _)| a.column() >= first_kept)
        .filter_map(|(a, cell)| {
            let new_col = a.column().checked_sub(count)?;
            if new_col < 1 {
                return None;
            }
            let new_addr = CellAddr::new(a.row(), new_col).ok()?;
            cell.try_clone().ok().map(|c| (new_addr, c))
        })
        .collect();
    let sources: Vec<CellAddr> = cells
        .iter()
        .filter(|(a, _)| a.column() >= start_col)
        .map(|(a, _)| a)
        .collect();
    for addr in sources {
        cells.set(addr, Cell::default())?;
    }
    cells.write_batch(entries)?;
    Ok(())
}

fn bounds(bands: &[BandRef]) -> Option<UsedRange> {
    let mut used = None;
    for band in bands {
        for slot in &band.data.slots {
            if let Ok(address) = CellAddr::new(
                band.index * BAND_ROWS + slot.key / BAND_COLUMNS + 1,
                slot.key % BAND_COLUMNS + 1,
            ) {
                include(&mut used, address);
            }
        }
    }
    used
}
fn include(used: &mut Option<UsedRange>, address: CellAddr) {
    match used {
        Some(used) => used.include(address),
        None => {
            *used = Some(UsedRange {
                top: address.row(),
                bottom: address.row(),
                left: address.column(),
                right: address.column(),
            })
        }
    }
}

/// Text and formula sources are stored in Unicode NFC, whichever path wrote them (typing,
/// paste, fill, file import, scripts). Text already in NFC is returned untouched.
fn nfc_cell(mut cell: Cell) -> Cell {
    use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};
    let nfc = |text: &mut String| {
        if is_nfc_quick(text.chars()) != IsNormalized::Yes {
            let normalized: String = text.nfc().collect();
            if normalized != *text {
                *text = normalized;
            }
        }
    };
    match &mut cell.content {
        CellContent::Value(Value::Text(text)) => nfc(text),
        CellContent::Formula { source, .. } => nfc(source),
        _ => {}
    }
    cell
}
