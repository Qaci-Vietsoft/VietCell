//! Row and column dimension helpers on [`Sheet`].
//!
//! Delegate to the existing [`Lines`] / [`Axis`] infrastructure so a sheet's dimension API is a
//! single consistent surface and nothing duplicates the sparse-storage logic.

use crate::{
    lines::{Hidden, MAX_COL_WIDTH, SizeError},
    sheet::Sheet,
};

impl Sheet {
    // ── rows ─────────────────────────────────────────────────────────────────

    /// The row height a caller should draw at: 0 when hidden, the row's own size when it has
    /// one, otherwise the sheet default.
    pub fn get_row(&self, row: u32) -> f32 {
        self.lines.row_height(row)
    }

    /// Set `row` to exactly `pixels`.
    ///
    /// # Errors
    /// [`SizeError`] when the value is not a valid pixel size or exceeds [`MAX_ROW_HEIGHT`].
    pub fn set_row(&mut self, row: u32, pixels: f32) -> Result<(), SizeError> {
        self.lines.set_row_height(row, pixels)
    }

    // ── columns ───────────────────────────────────────────────────────────────

    /// The column width a caller should draw at: 0 when hidden, the column's own width when it
    /// has one, otherwise the sheet default.
    pub fn get_col(&self, col: u32) -> f32 {
        self.lines.col_width(col)
    }

    /// Set `col` to exactly `pixels`.
    ///
    /// # Errors
    /// [`SizeError`] when the value is not a valid pixel size or exceeds [`MAX_COL_WIDTH`].
    pub fn set_col(&mut self, col: u32, pixels: f32) -> Result<(), SizeError> {
        self.lines.set_col_width(col, pixels)
    }

    /// Fit `col` to its content extent.
    ///
    /// `rendered_extent` is the width the caller measured, in pixels.  The column is set to
    /// that width, clamped into the valid range.  Passing 0.0 or a non-finite value is a no-op
    /// (nothing measured; keep whatever is there).
    pub fn autofit_col(&mut self, col: u32, rendered_extent: f32) -> Result<(), SizeError> {
        if !rendered_extent.is_finite() || rendered_extent <= 0.0 {
            return Ok(());
        }
        let clamped = rendered_extent.min(MAX_COL_WIDTH);
        self.lines.cols.set_size(col, clamped, MAX_COL_WIDTH)
    }

    /// Whether `row` is hidden for any reason.
    pub fn row_hidden(&self, row: u32) -> bool {
        self.lines.rows.is_hidden(row)
    }

    /// Whether `col` is hidden for any reason.
    pub fn col_hidden(&self, col: u32) -> bool {
        self.lines.cols.is_hidden(col)
    }

    /// Hide `row` by hand.
    pub fn hide_row(&mut self, row: u32) {
        self.lines.rows.hide(row, Hidden::ByHand);
    }

    /// Show `row`.
    pub fn show_row(&mut self, row: u32) {
        self.lines.rows.show(row);
    }

    /// Hide `col` by hand.
    pub fn hide_col(&mut self, col: u32) {
        self.lines.cols.hide(col, Hidden::ByHand);
    }

    /// Show `col`.
    pub fn show_col(&mut self, col: u32) {
        self.lines.cols.show(col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::{Sheet, SheetId};

    fn sheet() -> Sheet {
        Sheet::new(SheetId(1), "Test".to_owned())
    }

    /// An untouched sheet stores no per-row/column record (the sparse invariant).
    #[test]
    fn untouched_sheet_stores_no_row_col_records() {
        let s = sheet();
        assert!(s.lines.rows.is_empty(), "no row entries yet");
        assert!(s.lines.cols.is_empty(), "no col entries yet");
    }

    #[test]
    fn get_row_returns_default_when_nothing_set() {
        let s = sheet();
        assert_eq!(s.get_row(1), crate::lines::DEFAULT_ROW_HEIGHT);
    }

    #[test]
    fn get_col_returns_default_when_nothing_set() {
        let s = sheet();
        assert_eq!(s.get_col(1), crate::lines::DEFAULT_COL_WIDTH);
    }

    #[test]
    fn set_and_get_row_roundtrip() {
        let mut s = sheet();
        s.set_row(3, 40.0).expect("valid size");
        assert_eq!(s.get_row(3), 40.0);
    }

    #[test]
    fn set_and_get_col_roundtrip() {
        let mut s = sheet();
        s.set_col(5, 100.0).expect("valid size");
        assert_eq!(s.get_col(5), 100.0);
    }

    /// Hiding is a distinct concept from zero height.
    #[test]
    fn hiding_is_distinct_from_zero_height() {
        let mut s = sheet();
        s.set_row(2, 0.0).expect("zero is a valid size");
        // Zero height: not hidden, but draws at 0.
        assert!(!s.row_hidden(2), "zero height is not the same as hidden");
        assert_eq!(s.get_row(2), 0.0);

        s.show_row(2);
        s.hide_row(2);
        // Hidden: drawn at 0, but stored as hidden.
        assert!(s.row_hidden(2), "explicitly hidden");
        assert_eq!(s.get_row(2), 0.0, "drawn at zero when hidden");
    }

    #[test]
    fn autofit_col_clamps_to_max() {
        let mut s = sheet();
        // A finite extent far beyond the maximum: a non-finite one is ignored altogether (see
        // `autofit_col_no_op_on_zero_or_nonfinite`), so it cannot exercise the clamp.
        s.autofit_col(1, 1.0e6).expect("clamped to max");
        // After clamping, the value should be MAX_COL_WIDTH.
        assert_eq!(s.get_col(1), MAX_COL_WIDTH);
    }

    #[test]
    fn autofit_col_no_op_on_zero_or_nonfinite() {
        let mut s = sheet();
        s.autofit_col(1, 0.0).expect("no-op");
        s.autofit_col(1, f32::NAN).expect("no-op");
        assert!(s.lines.cols.is_empty());
    }
}
