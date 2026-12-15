//! Structured table model.
//!
//! A table covers a rectangular range of a sheet.  It may have a header row, a totals row,
//! and named columns.  Styling is a named style (like Excel's Table Style Medium 9).

use vietcell_core::addr::RangeAddr;

/// A named column inside a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableColumn {
    pub id: u32,
    pub name: String,
    /// Formula for the totals row, if any.
    pub totals_formula: Option<String>,
    /// Label shown in the totals row.
    pub totals_label: Option<String>,
}

/// A named table style.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableStyle {
    pub name: String,
    pub show_first_column: bool,
    pub show_last_column: bool,
    pub show_row_stripes: bool,
    pub show_column_stripes: bool,
}

impl Default for TableStyle {
    fn default() -> Self {
        Self {
            name: "TableStyleMedium9".to_owned(),
            show_first_column: false,
            show_last_column: false,
            show_row_stripes: true,
            show_column_stripes: false,
        }
    }
}

/// A structured table on a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub id: u32,
    pub name: String,
    pub range: RangeAddr,
    /// Whether the first row of the range is a header row.
    pub header_row: bool,
    /// Whether the last row of the range is a totals row.
    pub totals_row: bool,
    pub columns: Vec<TableColumn>,
    pub style: TableStyle,
}

impl Table {
    /// Whether `addr` falls within this table's range.
    pub fn contains(&self, addr: vietcell_core::addr::CellAddr) -> bool {
        addr.row() >= self.range.top_row()
            && addr.row() <= self.range.bottom_row()
            && addr.column() >= self.range.left_column()
            && addr.column() <= self.range.right_column()
    }

    /// The body range (excluding header and totals rows).
    pub fn body_range(&self) -> Option<RangeAddr> {
        let top = self.range.top_row()
            + if self.header_row { 1 } else { 0 };
        let bottom = self.range.bottom_row()
            - if self.totals_row { 1 } else { 0 };
        if top > bottom {
            return None;
        }
        let first = vietcell_core::addr::CellAddr::new(top, self.range.left_column()).ok()?;
        let last = vietcell_core::addr::CellAddr::new(bottom, self.range.right_column()).ok()?;
        Some(RangeAddr::new(first, last))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Table {
        Table {
            id: 1,
            name: "Bảng1".to_owned(),
            range: "A1:D5".parse().expect("range"),
            header_row: true,
            totals_row: false,
            columns: Vec::new(),
            style: TableStyle::default(),
        }
    }

    #[test]
    fn contains_cell_inside() {
        let t = table();
        let addr = vietcell_core::addr::CellAddr::new(2, 2).expect("valid");
        assert!(t.contains(addr));
    }

    #[test]
    fn does_not_contain_cell_outside() {
        let t = table();
        let addr = vietcell_core::addr::CellAddr::new(6, 1).expect("valid");
        assert!(!t.contains(addr));
    }

    #[test]
    fn body_range_excludes_header() {
        let t = table();
        let body = t.body_range().expect("has body");
        assert_eq!(body.top_row(), 2, "header occupies row 1");
    }
}
