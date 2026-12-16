//! Data validation rules: what a cell is allowed to hold.
//!
//! A validation rule is checked before a value is committed.  Failing means the write is
//! refused and the previous value is kept.

use vietcell_core::addr::RangeAddr;

/// What kind of values a cell may hold.
#[derive(Clone, Debug, PartialEq)]
pub enum ValidationKind {
    /// Only values from a fixed list are accepted.
    List { items: Vec<String> },
    /// Only values in a range (another sheet region) are accepted.
    Range { source: RangeAddr },
    /// Integer within bounds.
    Integer { min: Option<f64>, max: Option<f64> },
    /// Decimal within bounds.
    Decimal { min: Option<f64>, max: Option<f64> },
    /// A date serial within bounds.
    Date { min: Option<f64>, max: Option<f64> },
    /// A time serial within bounds.
    Time { min: Option<f64>, max: Option<f64> },
    /// Text length within bounds.
    Length { min: Option<u32>, max: Option<u32> },
    /// A formula that must return truthy.  Formula evaluation is handled by the engine.
    Custom { formula: String },
}

/// When to block a write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ErrorStyle {
    /// Refuse the write entirely and keep the previous value.
    #[default]
    Stop,
    /// Allow the write but report the violation.
    Warning,
    /// Inform only.
    Information,
}

/// A human-readable message accompanying the error.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValidationMessage {
    pub title: String,
    pub body: String,
    /// When `true` the strings were written by the author; when `false` a generic message is
    /// used and the strings here may be empty.
    pub authored: bool,
}

/// One validation rule covering one or more cell ranges on a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Validation {
    pub ranges: Vec<RangeAddr>,
    pub kind: ValidationKind,
    pub error_style: ErrorStyle,
    pub message: ValidationMessage,
    /// Whether to show a drop-down for list validations.
    pub show_dropdown: bool,
    /// Whether to show an input prompt.
    pub show_input_message: bool,
    pub input_title: String,
    pub input_body: String,
}

impl Validation {
    /// Whether this rule covers `range`.
    pub fn covers(&self, addr: vietcell_core::addr::CellAddr) -> bool {
        self.ranges.iter().any(|r| {
            addr.row() >= r.top_row()
                && addr.row() <= r.bottom_row()
                && addr.column() >= r.left_column()
                && addr.column() <= r.right_column()
        })
    }

    /// Whether a Stop-style validation would block this write.  `matched` is supplied by the
    /// engine which has access to the formula evaluator; for non-formula rules it defaults to
    /// `true` (blocked).
    pub fn blocks_on_stop(&self) -> bool {
        self.error_style == ErrorStyle::Stop
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addr(row: u32, col: u32) -> vietcell_core::addr::CellAddr {
        vietcell_core::addr::CellAddr::new(row, col).expect("valid")
    }

    #[test]
    fn validation_covers_its_ranges() {
        let v = Validation {
            ranges: vec!["A1:C3".parse().expect("range")],
            kind: ValidationKind::Integer {
                min: Some(1.0),
                max: Some(10.0),
            },
            error_style: ErrorStyle::Stop,
            message: ValidationMessage::default(),
            show_dropdown: false,
            show_input_message: false,
            input_title: String::new(),
            input_body: String::new(),
        };
        assert!(v.covers(addr(1, 1)));
        assert!(v.covers(addr(3, 3)));
        assert!(!v.covers(addr(4, 1)));
    }
}
