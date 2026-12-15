pub mod dimensions;
pub mod name;
pub mod outline;
pub mod panes;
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
    /// A screen-only backdrop behind the grid, never printed and never part of
    /// `PrintSettings` -- the path to a local image file, the same lightweight
    /// reference-by-path storage `object.insertImage` already uses.
    pub background_image: Option<String>,
    pub lines: crate::lines::Lines,
    pub print: crate::print::PrintSettings,
    pub hyperlinks: std::collections::BTreeMap<vietcell_core::addr::CellAddr, String>,
    pub notes:
        std::collections::BTreeMap<vietcell_core::addr::CellAddr, crate::annotation::note::Note>,
    pub spill_ranges:
        std::collections::BTreeMap<vietcell_core::addr::CellAddr, vietcell_core::addr::RangeAddr>,
    /// Freeze pane position for this sheet's view. `None` means no freeze.
    pub freeze: Option<panes::FreezePoint>,
    /// Outline groups (row and column) for this sheet.
    pub outlines: outline::Outlines,
    /// Whether structural editing is blocked on this sheet (password not modelled here).
    pub protect_sheet: bool,
    /// CF rules for this sheet.
    pub cf_rules: crate::cf::Rules,
    /// Validation rules for this sheet.
    pub validations: Vec<crate::validation::Validation>,
    /// Comment threads keyed by cell address.
    pub threads: std::collections::BTreeMap<
        vietcell_core::addr::CellAddr,
        crate::annotation::thread::CommentThread,
    >,
    /// Tables contained in this sheet.
    pub tables: Vec<crate::table::Table>,
    /// AutoFilter state for this sheet.
    pub autofilter: Option<crate::filter::AutoFilter>,
    /// Whether gridlines are visible on this sheet.
    pub show_gridlines: bool,
    /// Whether row and column headings are visible on this sheet.
    pub show_headings: bool,
    /// Per-sheet view zoom percentage (10..=400, default 100).
    pub view_zoom: u16,
    /// Merged cell ranges on this sheet.
    pub merges: crate::merge::Merges,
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
            background_image: None,
            lines: Default::default(),
            print: Default::default(),
            hyperlinks: Default::default(),
            notes: Default::default(),
            spill_ranges: Default::default(),
            freeze: None,
            outlines: Default::default(),
            protect_sheet: false,
            cf_rules: Default::default(),
            validations: Vec::new(),
            threads: Default::default(),
            tables: Vec::new(),
            autofilter: None,
            show_gridlines: true,
            show_headings: true,
            view_zoom: 100,
            merges: crate::merge::Merges::new(),
        }
    }
}
