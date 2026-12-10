//! Byte-oriented spreadsheet codecs; filesystem access belongs to the engine layer.

mod array_metadata;
pub mod ods;
pub mod package;
pub mod spreadsheet;
pub mod text;
use vietcell_core::{
    addr::CellAddr,
    serial::DateSystem,
    style::{StyleId, StyleTable, Theme},
    value::Value,
};

#[derive(Clone, Debug, PartialEq)]
pub struct FileCell {
    pub address: CellAddr,
    pub value: Value,
    pub formula: Option<String>,
    pub array_range: Option<vietcell_core::addr::RangeAddr>,
    pub style: StyleId,
    pub hyperlink: Option<String>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetState {
    #[default]
    Visible,
    Hidden,
    VeryHidden,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FileSheet {
    pub name: String,
    pub cells: Vec<FileCell>,
    pub state: SheetState,
    pub tab_colour: Option<[u8; 3]>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FileWorkbook {
    pub names: Vec<FileDefinedName>,
    pub manual_calculation: bool,
    pub sheets: Vec<FileSheet>,
    pub date_system: DateSystem,
    pub theme: Theme,
    pub styles: StyleTable,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDefinedName {
    pub name: String,
    pub scope: Option<usize>,
    pub formula: String,
    pub comment: String,
    pub hidden: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Corrupt(String),
    Unsupported(String),
    Encrypted,
    Limit(&'static str),
    InvalidEncoding,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Corrupt(why) => write!(f, "Damaged file: {why}"),
            Self::Unsupported(what) => write!(f, "Unsupported format: {what}"),
            Self::Encrypted => f.write_str("Password-protected files are not supported"),
            Self::Limit(name) => write!(f, "File limit exceeded: {name}"),
            Self::InvalidEncoding => {
                f.write_str("The selected encoding cannot represent this content")
            }
        }
    }
}
impl std::error::Error for Error {}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warning {
    pub location: String,
    pub detail_key: &'static str,
}
pub struct ReadResult {
    pub workbook: FileWorkbook,
    pub warnings: Vec<Warning>,
    pub format: &'static str,
}
pub const MAX_FILE_BYTES: usize = 128 * 1024 * 1024;
pub const MAX_CELLS: usize = 2_000_000;

/// Detect ZIP workbook content after checking package sizes, including renamed files.
pub fn read_package(bytes: &[u8]) -> Result<ReadResult, Error> {
    let mut archive = package::bounded_archive(bytes)?;
    if ods::has_mimetype(&mut archive) {
        ods::read(bytes)
    } else {
        spreadsheet::read_archive(bytes, archive)
    }
}
