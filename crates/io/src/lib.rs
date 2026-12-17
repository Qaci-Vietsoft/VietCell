//! Byte-oriented spreadsheet codecs; filesystem access belongs to the engine layer.

mod array_metadata;
mod conformance;
pub use conformance::SpreadsheetForm;
mod conditional;
pub mod foreign;
mod layout;
mod legacy_styles;
mod notes;
pub mod ods;
pub mod package;
pub mod sniff;
pub mod spreadsheet;
pub mod text;
pub mod warn;
use vietcell_core::{
    addr::CellAddr,
    serial::DateSystem,
    style::{StyleId, StyleTable, Theme},
    value::Value,
};
pub use warn::{Warning, WarningKind};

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
    pub layout: FileLayout,
    pub notes: std::collections::BTreeMap<CellAddr, FileNote>,
    pub name: String,
    pub cells: Vec<FileCell>,
    pub state: SheetState,
    pub tab_colour: Option<[u8; 3]>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FileLayout {
    pub print: vietcell_core::print::PrintSettings,
    pub rows: Vec<FileLine>,
    pub columns: Vec<FileLine>,
    pub default_row_height: f32,
    pub default_column_width: f32,
    /// Merged areas, each at least two cells and none overlapping another.
    pub merges: Vec<vietcell_core::addr::RangeAddr>,
    /// The sheet is protected (`<sheetProtection sheet="1"/>`): locked cells refuse edits.
    pub protected: bool,
    /// Conditional formatting, written as Excel's own rules.
    pub conditional: Vec<FileConditional>,
}

/// One conditional formatting rule as a file carries it: where it applies, what it tests and
/// how a matching cell looks. Colours are already resolved to RGB.
#[derive(Clone, Debug, PartialEq)]
pub struct FileConditional {
    pub ranges: Vec<vietcell_core::addr::RangeAddr>,
    pub test: FileCfTest,
    pub fill: Option<[u8; 3]>,
    pub font: Option<[u8; 3]>,
    pub bold: bool,
    pub italic: bool,
    pub stop: bool,
}

/// What a conditional formatting rule tests.
#[derive(Clone, Debug, PartialEq)]
pub enum FileCfTest {
    /// The cell's value against one or two operands (numbers, or text).
    Cell {
        op: FileCfOp,
        first: String,
        second: Option<String>,
    },
    /// Text: 0 contains, 1 does not contain, 2 begins with, 3 ends with.
    Text {
        mode: u8,
        needle: String,
    },
    Blank(bool),
    Error(bool),
    Top {
        top: bool,
        count: u32,
        percent: bool,
    },
    Average {
        above: bool,
        inclusive: bool,
    },
    Duplicate(bool),
    Formula(String),
    /// Two or three colours, lowest to highest.
    ColorScale(Vec<[u8; 3]>),
    DataBar([u8; 3]),
    IconSet {
        count: u8,
        arrows: bool,
        reverse: bool,
    },
}

/// A cell-value comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileCfOp {
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
    Equal,
    NotEqual,
    Between,
    NotBetween,
}
impl Default for FileLayout {
    fn default() -> Self {
        Self {
            print: Default::default(),
            rows: Vec::new(),
            columns: Vec::new(),
            default_row_height: 20.0,
            default_column_width: 64.0,
            merges: Vec::new(),
            protected: false,
            conditional: Vec::new(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileLine {
    pub index: u32,
    pub size: Option<f32>,
    pub hidden: bool,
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
    Unrecognized { inspected: usize },
    Encrypted,
    Limit(&'static str),
    InvalidEncoding,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Corrupt(why) => write!(f, "Damaged file: {why}"),
            Self::Unsupported(what) => write!(f, "Unsupported format: {what}"),
            Self::Unrecognized { inspected } => {
                write!(f, "Unrecognized content in the first {inspected} bytes")
            }
            Self::Encrypted => f.write_str("Password-protected files are not supported"),
            Self::Limit(name) => write!(f, "File limit exceeded: {name}"),
            Self::InvalidEncoding => {
                f.write_str("The selected encoding cannot represent this content")
            }
        }
    }
}
impl std::error::Error for Error {}
pub struct ReadResult {
    pub form: Option<SpreadsheetForm>,
    pub workbook: FileWorkbook,
    pub warnings: Vec<Warning>,
    pub format: &'static str,
}
pub const MAX_FILE_BYTES: usize = 128 * 1024 * 1024;
pub const MAX_CELLS: usize = 2_000_000;

/// Detect ZIP workbook content after checking package sizes, including renamed files.
pub fn read_package(bytes: &[u8]) -> Result<ReadResult, Error> {
    let mut archive = package::bounded_archive(bytes)?;
    if ods::has_mimetype(&mut archive.archive) {
        ods::read(bytes)
    } else if craft_xlsx::is_xlsb(bytes) {
        foreign::read_xlsb(bytes)
    } else {
        spreadsheet::read_archive(bytes, archive)
    }
}

/// Classic cell note, distinct from a threaded discussion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileNote {
    pub author: String,
    pub text: String,
    pub visible: bool,
    pub box_geometry: FileNoteBox,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileNoteCorner {
    pub col: i32,
    pub col_px: u32,
    pub row: i32,
    pub row_px: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileNoteBox {
    pub from: FileNoteCorner,
    pub to: FileNoteCorner,
    pub width_px: u32,
    pub height_px: u32,
}
impl Default for FileNoteBox {
    fn default() -> Self {
        Self {
            from: FileNoteCorner {
                col: 1,
                col_px: 15,
                row: 0,
                row_px: 2,
            },
            to: FileNoteCorner {
                col: 3,
                col_px: 15,
                row: 4,
                row_px: 2,
            },
            width_px: 128,
            height_px: 80,
        }
    }
}
