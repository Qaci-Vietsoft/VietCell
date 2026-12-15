//! AutoFilter state: which column filters are active and which rows are hidden by them.

use vietcell_core::addr::RangeAddr;

/// Text/comparison operators for [`FilterCriterion::Custom`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomOp {
    Equal,
    NotEqual,
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
    BeginsWith,
    EndsWith,
    Contains,
    NotContains,
}

/// The kind of filter criterion on one column.
#[derive(Clone, Debug, PartialEq)]
pub enum FilterCriterion {
    /// Only rows whose value is in this list pass.
    ValueList(Vec<String>),
    /// Value list with an explicit blanks toggle.
    Values { values: Vec<String>, blanks: bool },
    /// Greater than / less than / equals comparison.
    Comparison {
        op: FilterOp,
        value: vietcell_core::value::Value,
    },
    /// One or two custom comparison / text conditions combined with AND or OR.
    Custom {
        first: (CustomOp, String),
        second: Option<(CustomOp, String)>,
        and: bool,
    },
    /// Text substring or wildcard.
    Text { pattern: String, contains: bool },
    /// Only blank cells pass.
    Blanks,
    /// Only non-blank cells pass.
    NonBlanks,
    /// Top N or top N % of values.
    TopN { n: u32, percent: bool, top: bool },
    /// Values strictly above (`above = true`) or below (`above = false`) the column mean.
    AboveAverage { above: bool },
    /// Values whose date falls in a calendar period.
    DatePeriod(crate::cf::kinds::Period),
    /// Cells matching a fill foreground colour.
    FillColor(vietcell_core::style::Color),
    /// Cells matching a font colour.
    FontColor(vietcell_core::style::Color),
}

/// Comparison operators for [`FilterCriterion::Comparison`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterOp {
    Equal,
    NotEqual,
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
}

/// One column's filter criteria.
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnFilter {
    /// 0-based offset from the AutoFilter's left column.
    pub column_offset: u32,
    pub criteria: FilterCriterion,
}

/// AutoFilter state for a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct AutoFilter {
    /// The range the filter covers (including header row).
    pub range: RangeAddr,
    /// Active filter criteria, one per column at most.
    pub filters: Vec<ColumnFilter>,
}

impl AutoFilter {
    pub fn new(range: RangeAddr) -> Self {
        Self {
            range,
            filters: Vec::new(),
        }
    }

    /// Whether any criteria are active.
    pub fn has_active_criteria(&self) -> bool {
        !self.filters.is_empty()
    }
}
