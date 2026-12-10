use super::{
    alloc::{StorageError, reserve},
    cell::Cell,
};
use std::sync::Arc;

pub const BAND_ROWS: u32 = 64;
pub const BAND_COLUMNS: u32 = vietcell_core::addr::MAX_COLUMN;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Slot {
    pub key: u32,
    pub cell: Cell,
}

#[derive(Debug, Default, PartialEq)]
pub struct Band {
    pub(crate) slots: Vec<Slot>,
}
impl Band {
    pub fn len(&self) -> usize {
        self.slots.len()
    }
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
    pub(crate) fn try_fork(&self) -> Result<Self, StorageError> {
        let mut slots = Vec::new();
        reserve(&mut slots, self.slots.len(), "copy cell band")?;
        for slot in &self.slots {
            slots.push(Slot {
                key: slot.key,
                cell: slot.cell.try_clone()?,
            });
        }
        Ok(Self { slots })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BandRef {
    pub index: u32,
    pub data: Arc<Band>,
}
