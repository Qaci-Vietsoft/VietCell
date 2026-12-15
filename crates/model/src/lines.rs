//! Row and column metadata: which lines are hidden, how big they are, and **why** a line is
//! hidden.
//!
//! Sparse on purpose. A sheet of a million rows where someone set two row heights stores two
//! entries, not a million, so the memory a sheet costs follows what a person actually changed.
//!
//! ## Why hiding records a reason
//!
//! A filter hides rows. So does a person, by hand, for their own reasons. Clearing the filter
//! has to put back exactly the rows the filter took and leave the person's alone -- and that is
//! impossible if hiding is a boolean, because by then the two are the same fact.
//!
//! The design this adapts (GridCraft, MIT -- see `ATTRIBUTION.md`) keeps hiding as a `bool` and
//! recovers the distinction by asking whether the row falls inside a filter's range. That is
//! enough for a row *outside* the filtered block, and it cannot tell them apart *inside* it:
//! a row the person hid by hand in the middle of a filtered table reads as filter-hidden, and
//! clearing the filter reveals a row they deliberately hid. VietCell records the reason on the
//! line instead, so the question is answered where the fact lives rather than reconstructed
//! from somewhere else.
//!
//! A hand hide beats a filter hide: someone who hides a row means it, and a filter being
//! cleared is not them changing their mind.

use std::collections::BTreeMap;
pub mod index;

/// Excel's default row height in pixels at 96 dpi, which is what a row with no size of its own
/// is drawn at.
pub const DEFAULT_ROW_HEIGHT: f32 = 20.0;

/// Excel's default column width in pixels at 96 dpi.
pub const DEFAULT_COL_WIDTH: f32 = 64.0;

/// The largest size a line may be given, in pixels. Excel's own limits (409.5pt tall, 255
/// characters wide) in pixels, rounded down; a size beyond this is refused rather than stored,
/// so no file can ask for a row taller than a screen can scroll past.
pub const MAX_ROW_HEIGHT: f32 = 546.0;
pub const MAX_COL_WIDTH: f32 = 1787.0;

/// Whether a line is hidden, and by what.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hidden {
    #[default]
    No,
    /// A person hid it. A filter being applied or cleared does not change this.
    ByHand,
    /// A filter hid it, and clearing that filter shows it again.
    ByFilter,
}

impl Hidden {
    pub const fn is_hidden(self) -> bool {
        !matches!(self, Self::No)
    }
}

/// What one row or column carries beyond its cells.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineInfo {
    /// Size in pixels at 96 dpi, or `None` for the sheet's default. `None` is not the same as
    /// the default value: a row with no size follows its content's height, and one set to the
    /// default keeps that height when the content grows.
    pub size: Option<f32>,
    pub hidden: Hidden,
    /// Default style applied to all cells in this row/column that have no cell-level style.
    pub default_style: Option<vietcell_core::style::StyleId>,
}

impl LineInfo {
    /// The size this line draws at: zero when hidden, its own size when it has one, otherwise
    /// the default it was asked about.
    pub fn drawn(&self, default: f32) -> f32 {
        if self.hidden.is_hidden() {
            return 0.0;
        }
        self.size.unwrap_or(default)
    }
}

/// Why a size could not be set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SizeError {
    /// Not a finite, non-negative number of pixels.
    NotASize,
    /// Beyond [`MAX_ROW_HEIGHT`] or [`MAX_COL_WIDTH`].
    TooLarge { limit: f32 },
}

impl std::fmt::Display for SizeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotASize => {
                f.write_str("a line size is a finite number of pixels, not below zero")
            }
            Self::TooLarge { limit } => write!(f, "a line may be at most {limit} pixels"),
        }
    }
}

impl std::error::Error for SizeError {}

/// One axis of lines -- the rows, or the columns.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Axis {
    info: BTreeMap<u32, LineInfo>,
}

impl Axis {
    /// What this line carries, which is nothing at all for a line nobody has touched.
    pub fn get(&self, line: u32) -> LineInfo {
        self.info.get(&line).copied().unwrap_or_default()
    }

    pub fn is_hidden(&self, line: u32) -> bool {
        self.get(line).hidden.is_hidden()
    }

    /// The size this line draws at, zero when it is hidden.
    pub fn drawn(&self, line: u32, default: f32) -> f32 {
        self.get(line).drawn(default)
    }

    /// Hide a line, recording what hid it.
    ///
    /// A hand hide replaces a filter hide; a filter hide does **not** replace a hand hide,
    /// because clearing the filter would then reveal a row the person hid deliberately.
    pub fn hide(&mut self, line: u32, by: Hidden) {
        if by == Hidden::No {
            self.show(line);
            return;
        }
        let entry = self.info.entry(line).or_default();
        if by == Hidden::ByFilter && entry.hidden == Hidden::ByHand {
            return;
        }
        entry.hidden = by;
    }

    /// Show a line whatever hid it, and forget the line entirely when it has nothing else to
    /// say -- so hiding and showing a row leaves no trace to pay for.
    pub fn show(&mut self, line: u32) {
        let Some(entry) = self.info.get_mut(&line) else {
            return;
        };
        entry.hidden = Hidden::No;
        if entry.size.is_none() && entry.default_style.is_none() {
            self.info.remove(&line);
        }
    }

    /// Show every line a filter hid, leaving the hand-hidden ones hidden.
    ///
    /// Returns how many were shown, which is what a cleared filter reports.
    pub fn show_filtered(&mut self) -> usize {
        let hidden: Vec<u32> = self
            .info
            .iter()
            .filter(|(_, info)| info.hidden == Hidden::ByFilter)
            .map(|(line, _)| *line)
            .collect();
        for line in &hidden {
            self.show(*line);
        }
        hidden.len()
    }

    /// Set a line's size in pixels.
    ///
    /// # Errors
    ///
    /// [`SizeError::NotASize`] for a negative or non-finite size, [`SizeError::TooLarge`]
    /// beyond `limit`.
    pub fn set_size(&mut self, line: u32, size: f32, limit: f32) -> Result<(), SizeError> {
        if !size.is_finite() || size < 0.0 {
            return Err(SizeError::NotASize);
        }
        if size > limit {
            return Err(SizeError::TooLarge { limit });
        }
        self.info.entry(line).or_default().size = Some(size);
        Ok(())
    }

    /// Forget a line's own size, so it follows the sheet default again.
    pub fn clear_size(&mut self, line: u32) {
        let Some(entry) = self.info.get_mut(&line) else {
            return;
        };
        entry.size = None;
        if entry.hidden == Hidden::No && entry.default_style.is_none() {
            self.info.remove(&line);
        }
    }

    /// Set the default style for a line, creating an entry if needed.
    pub fn set_default_style(&mut self, line: u32, style: Option<vietcell_core::style::StyleId>) {
        if let Some(style_id) = style {
            self.info.entry(line).or_default().default_style = Some(style_id);
        } else if let Some(entry) = self.info.get_mut(&line) {
            entry.default_style = None;
            if entry.size.is_none() && entry.hidden == Hidden::No {
                self.info.remove(&line);
            }
        }
    }

    /// How many lines are hidden, by anything.
    pub fn hidden_count(&self) -> usize {
        self.info
            .values()
            .filter(|info| info.hidden.is_hidden())
            .count()
    }

    /// How many lines a filter is hiding, which is the number a filter reports.
    pub fn filtered_count(&self) -> usize {
        self.info
            .values()
            .filter(|info| info.hidden == Hidden::ByFilter)
            .count()
    }

    /// Every line this axis has something to say about, in order.
    pub fn entries(&self) -> impl Iterator<Item = (u32, LineInfo)> + '_ {
        self.info.iter().map(|(line, info)| (*line, *info))
    }

    /// How many lines carry anything, which is what the sparse storage costs.
    pub fn len(&self) -> usize {
        self.info.len()
    }

    pub fn is_empty(&self) -> bool {
        self.info.is_empty()
    }

    /// Shift axis metadata upward by `count` for insert: entries >= `start` move up by `count`.
    pub fn shift_insert(&mut self, start: u32, count: u32) {
        // Collect all entries that need to be moved, highest key first to avoid key collisions.
        let to_move: Vec<(u32, LineInfo)> = self
            .info
            .range(start..)
            .map(|(k, v)| (*k, *v))
            .collect();
        for (key, _) in &to_move {
            self.info.remove(key);
        }
        for (key, info) in to_move {
            if let Some(new_key) = key.checked_add(count) {
                self.info.insert(new_key, info);
            }
            // entries that overflow u32 are dropped (they would exceed the grid anyway)
        }
    }

    /// Shift axis metadata downward by `count` for delete: entries in `start..=start+count-1`
    /// are dropped; entries > start+count-1 move down by `count`.
    pub fn shift_delete(&mut self, start: u32, count: u32) {
        let end = start.saturating_add(count).saturating_sub(1); // last deleted index
        // Drop entries in the deleted range.
        let deleted: Vec<u32> = self
            .info
            .range(start..=end)
            .map(|(k, _)| *k)
            .collect();
        for key in deleted {
            self.info.remove(&key);
        }
        // Move entries after the deleted range downward.
        let first_kept = end.saturating_add(1);
        let to_move: Vec<(u32, LineInfo)> = self
            .info
            .range(first_kept..)
            .map(|(k, v)| (*k, *v))
            .collect();
        for (key, _) in &to_move {
            self.info.remove(key);
        }
        for (key, info) in to_move {
            let new_key = key.saturating_sub(count);
            if new_key >= 1 {
                self.info.insert(new_key, info);
            }
        }
    }
}

/// A sheet's rows and columns.
#[derive(Clone, Debug, PartialEq)]
pub struct Lines {
    pub rows: Axis,
    pub cols: Axis,
    /// The height a row with no size of its own draws at.
    pub default_row_height: f32,
    pub default_col_width: f32,
}

impl Default for Lines {
    fn default() -> Self {
        Self {
            rows: Axis::default(),
            cols: Axis::default(),
            default_row_height: DEFAULT_ROW_HEIGHT,
            default_col_width: DEFAULT_COL_WIDTH,
        }
    }
}

impl Lines {
    pub fn row_height(&self, row: u32) -> f32 {
        self.rows.drawn(row, self.default_row_height)
    }

    pub fn col_width(&self, col: u32) -> f32 {
        self.cols.drawn(col, self.default_col_width)
    }

    /// Set a row's height, against the row limit.
    ///
    /// # Errors
    ///
    /// As [`Axis::set_size`].
    pub fn set_row_height(&mut self, row: u32, pixels: f32) -> Result<(), SizeError> {
        self.rows.set_size(row, pixels, MAX_ROW_HEIGHT)
    }

    /// Set a column's width, against the column limit.
    ///
    /// # Errors
    ///
    /// As [`Axis::set_size`].
    pub fn set_col_width(&mut self, col: u32, pixels: f32) -> Result<(), SizeError> {
        self.cols.set_size(col, pixels, MAX_COL_WIDTH)
    }

    /// What one sheet's line metadata costs, for the storage budget.
    pub fn estimated_bytes(&self) -> usize {
        self.rows
            .len()
            .saturating_add(self.cols.len())
            .saturating_mul(std::mem::size_of::<(u32, LineInfo)>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reason this module records a reason at all: clearing a filter must put back exactly
    /// the rows the filter took.
    #[test]
    fn clearing_a_filter_shows_its_rows_and_leaves_hand_hidden_ones_hidden() {
        let mut axis = Axis::default();
        axis.hide(2, Hidden::ByFilter);
        axis.hide(3, Hidden::ByFilter);
        axis.hide(7, Hidden::ByHand);

        assert_eq!(axis.hidden_count(), 3);
        assert_eq!(
            axis.filtered_count(),
            2,
            "the hand-hidden row is not the filter's"
        );

        assert_eq!(
            axis.show_filtered(),
            2,
            "and clearing reports what it showed"
        );
        assert!(!axis.is_hidden(2));
        assert!(!axis.is_hidden(3));
        assert!(
            axis.is_hidden(7),
            "a row somebody hid deliberately must survive a filter being cleared",
        );
    }

    /// A hand hide inside a filtered block is the case a boolean cannot represent: with hiding
    /// stored as one flag, this row is indistinguishable from the filter's own and comes back
    /// when the filter is cleared.
    #[test]
    fn a_hand_hide_among_filtered_rows_still_survives_the_filter_being_cleared() {
        let mut axis = Axis::default();
        for row in 2..=9 {
            axis.hide(row, Hidden::ByFilter);
        }
        // The person hides row 5 as well, which the filter had already hidden.
        axis.hide(5, Hidden::ByHand);

        axis.show_filtered();
        for row in [2, 3, 4, 6, 7, 8, 9] {
            assert!(!axis.is_hidden(row), "row {row} was the filter's to show");
        }
        assert!(
            axis.is_hidden(5),
            "the hand hide wins: a filter being cleared is not the person changing their mind",
        );
    }

    /// The opposite order must not lose the hand hide either: a filter re-applied over a row
    /// the person hid leaves their reason in place.
    #[test]
    fn a_filter_does_not_overwrite_a_hand_hide() {
        let mut axis = Axis::default();
        axis.hide(4, Hidden::ByHand);
        axis.hide(4, Hidden::ByFilter);
        assert_eq!(axis.get(4).hidden, Hidden::ByHand);
        axis.show_filtered();
        assert!(axis.is_hidden(4));
    }

    /// A hand hide over a filter hide is the person's decision and takes over, so showing the
    /// row is then their business too.
    #[test]
    fn a_hand_hide_takes_over_from_a_filter_hide() {
        let mut axis = Axis::default();
        axis.hide(4, Hidden::ByFilter);
        axis.hide(4, Hidden::ByHand);
        assert_eq!(axis.get(4).hidden, Hidden::ByHand);
        assert_eq!(
            axis.show_filtered(),
            0,
            "the filter has nothing to show now"
        );
        assert!(axis.is_hidden(4));
    }

    #[test]
    fn a_hidden_line_draws_at_zero_and_a_shown_one_at_its_size_or_the_default() {
        let mut axis = Axis::default();
        assert_eq!(
            axis.drawn(1, 20.0),
            20.0,
            "untouched lines take the default"
        );
        axis.set_size(1, 48.0, MAX_ROW_HEIGHT).expect("a real size");
        assert_eq!(axis.drawn(1, 20.0), 48.0);
        axis.hide(1, Hidden::ByHand);
        assert_eq!(axis.drawn(1, 20.0), 0.0, "hidden draws at nothing");
        axis.show(1);
        assert_eq!(
            axis.drawn(1, 20.0),
            48.0,
            "and showing it restores its size"
        );
    }

    /// Sparse storage is the point: a sheet where nothing was touched stores nothing, and
    /// hiding then showing leaves nothing behind to pay for.
    #[test]
    fn untouched_lines_cost_nothing_and_hiding_then_showing_costs_nothing_either() {
        let mut axis = Axis::default();
        assert!(axis.is_empty());
        for row in 1..=1000 {
            assert!(!axis.is_hidden(row));
        }
        assert!(axis.is_empty(), "asking about a line must not create it");

        axis.hide(500, Hidden::ByFilter);
        assert_eq!(axis.len(), 1);
        axis.show(500);
        assert!(
            axis.is_empty(),
            "a shown line with no size is nothing again"
        );

        // A line with a size keeps its entry when shown, because the size is still a fact.
        axis.set_size(2, 30.0, MAX_ROW_HEIGHT).expect("a real size");
        axis.hide(2, Hidden::ByFilter);
        axis.show(2);
        assert_eq!(axis.len(), 1);
        axis.clear_size(2);
        assert!(axis.is_empty());
    }

    #[test]
    fn a_size_that_is_not_one_is_refused_rather_than_stored() {
        let mut axis = Axis::default();
        assert_eq!(axis.set_size(1, -1.0, 100.0), Err(SizeError::NotASize));
        assert_eq!(axis.set_size(1, f32::NAN, 100.0), Err(SizeError::NotASize));
        assert_eq!(
            axis.set_size(1, 101.0, 100.0),
            Err(SizeError::TooLarge { limit: 100.0 }),
        );
        assert!(axis.is_empty(), "a refused size leaves no entry");
        axis.set_size(1, 0.0, 100.0)
            .expect("zero is a size: it is how a file says a line is collapsed");
        assert_eq!(axis.get(1).size, Some(0.0));
    }

    #[test]
    fn the_two_axes_have_their_own_limits_and_defaults() {
        let mut lines = Lines::default();
        assert_eq!(lines.row_height(1), DEFAULT_ROW_HEIGHT);
        assert_eq!(lines.col_width(1), DEFAULT_COL_WIDTH);

        assert!(lines.set_row_height(1, MAX_ROW_HEIGHT).is_ok());
        assert_eq!(
            lines.set_row_height(1, MAX_ROW_HEIGHT + 1.0),
            Err(SizeError::TooLarge {
                limit: MAX_ROW_HEIGHT
            }),
        );
        assert!(
            lines.set_col_width(1, MAX_ROW_HEIGHT + 1.0).is_ok(),
            "a column may be wider than a row is tall; the limits are not one number",
        );
    }

    #[test]
    fn hiding_with_no_reason_is_showing() {
        let mut axis = Axis::default();
        axis.hide(1, Hidden::ByFilter);
        axis.hide(1, Hidden::No);
        assert!(!axis.is_hidden(1));
    }

    #[test]
    fn the_cost_grows_with_what_was_changed_rather_than_with_the_sheet() {
        let mut lines = Lines::default();
        let empty = lines.estimated_bytes();
        for row in 1..=100 {
            lines.set_row_height(row, 25.0).expect("a real size");
        }
        let hundred = lines.estimated_bytes();
        assert!(hundred > empty);
        // A sheet is a million rows; the cost is the hundred that were touched.
        assert!(
            hundred < 100_000,
            "a hundred changed rows must not cost like a million: {hundred}",
        );
    }
}
