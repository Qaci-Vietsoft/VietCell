use super::sheet_cells::SheetCells;
use std::sync::Arc;

impl SheetCells {
    /// O(1) strong-handle clone. No cell or directory entry is copied.
    pub fn snapshot(&self) -> Self {
        self.clone()
    }
    pub fn shares_root_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.root, &other.root)
    }
    pub fn shared_bands_with(&self, other: &Self) -> usize {
        self.root
            .bands
            .iter()
            .filter(|band| {
                other
                    .root
                    .bands
                    .binary_search_by_key(&band.index, |b| b.index)
                    .ok()
                    .and_then(|index| other.root.bands.get(index))
                    .is_some_and(|b| Arc::ptr_eq(&band.data, &b.data))
            })
            .count()
    }
}
