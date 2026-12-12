pub mod name;
pub mod visibility;

use crate::cells::SheetCells;
use visibility::Visibility;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SheetId(pub u64);

#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub(crate) id: SheetId,
    pub(crate) name: String,
    pub(crate) visibility: Visibility,
    pub cells: SheetCells,
    pub tab_colour: Option<[u8; 3]>,
    pub lines: crate::lines::Lines,
    pub print: crate::print::PrintSettings,
    pub hyperlinks: std::collections::BTreeMap<vietcell_core::addr::CellAddr, String>,
    pub notes:
        std::collections::BTreeMap<vietcell_core::addr::CellAddr, crate::annotation::note::Note>,
    pub spill_ranges:
        std::collections::BTreeMap<vietcell_core::addr::CellAddr, vietcell_core::addr::RangeAddr>,
}
impl Sheet {
    pub fn id(&self) -> SheetId {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn visibility(&self) -> Visibility {
        self.visibility
    }
    pub(crate) fn new(id: SheetId, name: String) -> Self {
        Self {
            id,
            name,
            visibility: Visibility::Visible,
            cells: SheetCells::default(),
            tab_colour: None,
            lines: Default::default(),
            print: Default::default(),
            hyperlinks: Default::default(),
            notes: Default::default(),
            spill_ranges: Default::default(),
        }
    }
}
