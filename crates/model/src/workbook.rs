use crate::sheet::{
    Sheet, SheetId,
    name::{self, NameError},
    visibility::Visibility,
};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinedName {
    pub name: String,
    pub scope: Option<SheetId>,
    pub formula: String,
    pub comment: String,
    pub hidden: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Workbook {
    sheets: Vec<Sheet>,
    next_id: u64,
    pub styles: vietcell_core::style::StyleTable,
    pub theme: vietcell_core::style::Theme,
    pub manual_calculation: bool,
    pub names: Vec<DefinedName>,
    /// User-defined and custom cell styles stored on this workbook.
    pub cell_styles: Vec<(String, vietcell_core::style::Style)>,
    /// Whether the workbook structure is protected (rename/add/delete sheets disabled).
    pub protect_workbook: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkbookError {
    Name(NameError),
    MissingSheet(SheetId),
    LastVisibleSheet,
    InvalidPosition,
    IdentifierExhausted,
}
impl fmt::Display for WorkbookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(error) => error.fmt(f),
            Self::MissingSheet(id) => write!(f, "Sheet {} does not exist", id.0),
            Self::LastVisibleSheet => f.write_str("Keep at least one visible sheet"),
            Self::InvalidPosition => f.write_str("The sheet position is outside this workbook"),
            Self::IdentifierExhausted => f.write_str("Sheet identifiers are exhausted"),
        }
    }
}
impl std::error::Error for WorkbookError {}
impl From<NameError> for WorkbookError {
    fn from(e: NameError) -> Self {
        Self::Name(e)
    }
}

impl Default for Workbook {
    fn default() -> Self {
        Self {
            sheets: vec![Sheet::new(SheetId(1), "Trang 1".to_owned())],
            next_id: 1,
            styles: Default::default(),
            theme: Default::default(),
            manual_calculation: false,
            names: Vec::new(),
            cell_styles: Vec::new(),
            protect_workbook: false,
        }
    }
}
impl Workbook {
    pub fn sheets(&self) -> &[Sheet] {
        &self.sheets
    }
    pub fn sheet(&self, id: SheetId) -> Option<&Sheet> {
        self.sheets.iter().find(|s| s.id == id)
    }
    pub fn sheet_mut(&mut self, id: SheetId) -> Option<&mut Sheet> {
        self.sheets.iter_mut().find(|s| s.id == id)
    }
    pub fn sheet_named(&self, name: &str) -> Option<&Sheet> {
        self.sheets.iter().find(|s| name::equal(&s.name, name))
    }
    pub fn unhide_list(&self) -> impl Iterator<Item = &Sheet> {
        self.sheets
            .iter()
            .filter(|s| s.visibility == Visibility::Hidden)
    }
    pub fn estimated_bytes(&self) -> usize {
        self.sheets
            .iter()
            .fold(
                std::mem::size_of::<Self>()
                    .saturating_add(self.styles.estimated_bytes())
                    .saturating_add(self.theme.major_font.len())
                    .saturating_add(self.theme.minor_font.len()),
                |sum, s| {
                    sum.saturating_add(
                        std::mem::size_of::<Sheet>()
                            .saturating_add(s.name.len())
                            .saturating_add(s.cells.estimated_bytes()),
                    )
                    .saturating_add(s.hyperlinks.iter().fold(0usize, |n, (_, url)| {
                        n.saturating_add(
                            std::mem::size_of::<(vietcell_core::addr::CellAddr, String)>(),
                        )
                        .saturating_add(url.len())
                    }))
                    .saturating_add(s.notes.values().fold(0usize, |n, note| {
                        n.saturating_add(note.estimated_bytes())
                            .saturating_add(std::mem::size_of::<vietcell_core::addr::CellAddr>())
                            .saturating_add(32)
                    }))
                    .saturating_add(s.lines.estimated_bytes())
                    .saturating_add(s.print.estimated_bytes())
                    .saturating_add(
                        s.spill_ranges
                            .len()
                            .saturating_mul(std::mem::size_of::<(
                                vietcell_core::addr::CellAddr,
                                vietcell_core::addr::RangeAddr,
                            )>())
                            .saturating_mul(2),
                    )
                },
            )
            .saturating_add(self.names.iter().fold(0usize, |sum, n| {
                sum.saturating_add(std::mem::size_of::<DefinedName>())
                    .saturating_add(n.name.len())
                    .saturating_add(n.formula.len())
                    .saturating_add(n.comment.len())
            }))
            .saturating_add(self.cell_styles.iter().fold(0usize, |sum, (name, _)| {
                sum.saturating_add(std::mem::size_of::<(String, vietcell_core::style::Style)>())
                    .saturating_add(name.len())
            }))
    }
    fn valid_name(&self, name: &str, except: Option<SheetId>) -> Result<(), NameError> {
        name::validate(name)?;
        if let Some(conflict) = self
            .sheets
            .iter()
            .find(|s| Some(s.id) != except && name::equal(&s.name, name))
        {
            return Err(NameError::Duplicate {
                name: conflict.name.clone(),
            });
        }
        Ok(())
    }
    fn allocate_id(&mut self) -> Result<SheetId, WorkbookError> {
        let next = self
            .next_id
            .checked_add(1)
            .ok_or(WorkbookError::IdentifierExhausted)?;
        self.next_id = next;
        Ok(SheetId(next))
    }
    pub fn add_sheet(&mut self, name: &str) -> Result<SheetId, WorkbookError> {
        self.valid_name(name, None)?;
        let id = self.allocate_id()?;
        self.sheets.push(Sheet::new(id, name.to_owned()));
        Ok(id)
    }
    pub fn rename_sheet(&mut self, id: SheetId, name: &str) -> Result<(), WorkbookError> {
        if self.sheet(id).is_none() {
            return Err(WorkbookError::MissingSheet(id));
        }
        self.valid_name(name, Some(id))?;
        if let Some(sheet) = self.sheet_mut(id) {
            sheet.name = name.to_owned();
        }
        Ok(())
    }
    pub fn move_sheet(&mut self, id: SheetId, position: usize) -> Result<(), WorkbookError> {
        if position >= self.sheets.len() {
            return Err(WorkbookError::InvalidPosition);
        }
        let index = self
            .sheets
            .iter()
            .position(|s| s.id == id)
            .ok_or(WorkbookError::MissingSheet(id))?;
        let sheet = self.sheets.remove(index);
        self.sheets.insert(position, sheet);
        Ok(())
    }
    pub fn copy_sheet(&mut self, id: SheetId, name: &str) -> Result<SheetId, WorkbookError> {
        self.valid_name(name, None)?;
        let index = self
            .sheets
            .iter()
            .position(|s| s.id == id)
            .ok_or(WorkbookError::MissingSheet(id))?;
        let mut copy = self
            .sheet(id)
            .ok_or(WorkbookError::MissingSheet(id))?
            .clone();
        copy.id = self.allocate_id()?;
        copy.name = name.to_owned();
        let id = copy.id;
        self.sheets.insert(index + 1, copy);
        Ok(id)
    }
    fn ensure_other_visible(&self, id: SheetId) -> Result<(), WorkbookError> {
        if self
            .sheets
            .iter()
            .any(|s| s.id != id && s.visibility == Visibility::Visible)
        {
            Ok(())
        } else {
            Err(WorkbookError::LastVisibleSheet)
        }
    }
    pub fn delete_sheet(&mut self, id: SheetId) -> Result<(), WorkbookError> {
        let index = self
            .sheets
            .iter()
            .position(|s| s.id == id)
            .ok_or(WorkbookError::MissingSheet(id))?;
        self.ensure_other_visible(id)?;
        self.sheets.remove(index);
        self.names.retain(|n| n.scope != Some(id));
        Ok(())
    }
    pub fn set_visibility(
        &mut self,
        id: SheetId,
        visibility: Visibility,
    ) -> Result<(), WorkbookError> {
        if self.sheet(id).is_none() {
            return Err(WorkbookError::MissingSheet(id));
        }
        if visibility != Visibility::Visible {
            self.ensure_other_visible(id)?;
        }
        if let Some(sheet) = self.sheet_mut(id) {
            sheet.visibility = visibility;
        }
        Ok(())
    }
}
