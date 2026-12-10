//! Range notation: `A1:C9`, `$B$2:$D$4`, `B:D`, `3:7`.
//!
//! A range is always a rectangle, whichever way it was written, so a consumer asking for bounds
//! never has to care about the spelling. What the spelling decides is [`Span`]: a whole-column
//! range covers every row there is and keeps doing so as rows are filled, which is both its
//! meaning and the reason it can be written back as `B:D` rather than `B1:D1048576`.
//!
//! One normalization does not round-trip byte-identically: `A1:A1` is written back as `A1`. The
//! two spellings denote the same one-cell range, and `A1` is the form a formula uses, so that is
//! the canonical text. Everything else here round-trips exactly.

use super::{
    AddrError, Anchor, CellAddr, Component, Found, MAX_COLUMN, MAX_ROW, RangeAddr, Span,
    a1::{column_from_letters, column_letters},
};

impl RangeAddr {
    /// Every row of the columns from `from` to `to`, written `B:D`.
    ///
    /// # Errors
    ///
    /// [`AddrError::OutOfBounds`] naming the column when either end is outside the grid.
    pub fn columns(
        from: u32,
        to: u32,
        from_anchor: Anchor,
        to_anchor: Anchor,
    ) -> Result<Self, AddrError> {
        let (left, left_anchor, right, right_anchor) = if from <= to {
            (from, from_anchor, to, to_anchor)
        } else {
            (to, to_anchor, from, from_anchor)
        };
        let first = CellAddr::anchored(1, left, Anchor::Relative, left_anchor)?;
        let second = CellAddr::anchored(MAX_ROW, right, Anchor::Relative, right_anchor)?;
        Ok(Self::with_span(first, second, Span::WholeColumns))
    }

    /// Every column of the rows from `from` to `to`, written `3:7`.
    ///
    /// # Errors
    ///
    /// [`AddrError::OutOfBounds`] naming the row when either end is outside the grid.
    pub fn rows(
        from: u32,
        to: u32,
        from_anchor: Anchor,
        to_anchor: Anchor,
    ) -> Result<Self, AddrError> {
        let (top, top_anchor, bottom, bottom_anchor) = if from <= to {
            (from, from_anchor, to, to_anchor)
        } else {
            (to, to_anchor, from, from_anchor)
        };
        let first = CellAddr::anchored(top, 1, top_anchor, Anchor::Relative)?;
        let second = CellAddr::anchored(bottom, MAX_COLUMN, bottom_anchor, Anchor::Relative)?;
        Ok(Self::with_span(first, second, Span::WholeRows))
    }

    /// The top row of the rectangle.
    pub fn top_row(self) -> u32 {
        self.first().row()
    }

    /// The bottom row of the rectangle.
    pub fn bottom_row(self) -> u32 {
        self.second().row()
    }

    /// The leftmost column of the rectangle.
    pub fn left_column(self) -> u32 {
        self.first().column()
    }

    /// The rightmost column of the rectangle.
    pub fn right_column(self) -> u32 {
        self.second().column()
    }

    /// How many rows the rectangle spans. A whole-column range spans every row in the grid.
    pub fn row_count(self) -> u32 {
        self.bottom_row() - self.top_row() + 1
    }

    /// How many columns the rectangle spans. A whole-row range spans every column in the grid.
    pub fn column_count(self) -> u32 {
        self.right_column() - self.left_column() + 1
    }

    /// Whether the rectangle contains a cell. Anchoring plays no part: it says what copying does,
    /// not where a cell is.
    pub fn contains(self, cell: CellAddr) -> bool {
        (self.top_row()..=self.bottom_row()).contains(&cell.row())
            && (self.left_column()..=self.right_column()).contains(&cell.column())
    }

    /// Whether this range covers exactly one cell.
    pub fn is_single_cell(self) -> bool {
        self.row_count() == 1 && self.column_count() == 1
    }

    /// Parse range notation in A1 style.
    ///
    /// Accepts a rectangle (`A1:C9`), a whole-column span (`B:D`), a whole-row span (`3:7`) and a
    /// bare cell, which is a range of one. Each end may carry its own `$`.
    ///
    /// # Errors
    ///
    /// An [`AddrError`] naming what was wrong. [`AddrError::MismatchedRangeEnds`] when the two
    /// ends are different kinds, as in `A1:B` — guessing which end to believe would be worse
    /// than refusing.
    pub fn parse_a1(text: &str) -> Result<Self, AddrError> {
        if text.is_empty() {
            return Err(AddrError::EmptyText);
        }

        let Some((left, right)) = split_once_char(text, ':') else {
            return Ok(Self::single(CellAddr::parse_a1(text)?));
        };

        match (classify(left)?, classify(right)?) {
            (End::Cell(first), End::Cell(second)) => Ok(Self::new(first, second)),
            (End::Column(from, from_anchor), End::Column(to, to_anchor)) => {
                Self::columns(from, to, from_anchor, to_anchor)
            }
            (End::Row(from, from_anchor), End::Row(to, to_anchor)) => {
                Self::rows(from, to, from_anchor, to_anchor)
            }
            (first, second) => Err(AddrError::MismatchedRangeEnds {
                first: first.kind(),
                second: second.kind(),
            }),
        }
    }

    /// Write this range in A1 notation, in the form its span calls for.
    pub fn to_a1(self) -> String {
        match self.span() {
            Span::WholeColumns => format!(
                "{}{}:{}{}",
                self.first().column_anchor().prefix(),
                column_letters(self.left_column()).unwrap_or_default(),
                self.second().column_anchor().prefix(),
                column_letters(self.right_column()).unwrap_or_default(),
            ),
            Span::WholeRows => format!(
                "{}{}:{}{}",
                self.first().row_anchor().prefix(),
                self.top_row(),
                self.second().row_anchor().prefix(),
                self.bottom_row(),
            ),
            // `A1:A1` is written as `A1`: the same range, in the form a formula uses.
            Span::Cells if self.first() == self.second() => self.first().to_a1(),
            Span::Cells => format!("{}:{}", self.first().to_a1(), self.second().to_a1()),
        }
    }
}

impl core::fmt::Display for RangeAddr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.to_a1())
    }
}

impl core::str::FromStr for RangeAddr {
    type Err = AddrError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse_a1(text)
    }
}

/// What one side of a `:` turned out to be.
enum End {
    Cell(CellAddr),
    Column(u32, Anchor),
    Row(u32, Anchor),
}

impl End {
    /// A stable identifier for the kind, for the mismatch report. Not user-facing text.
    const fn kind(&self) -> &'static str {
        match self {
            Self::Cell(_) => "cell",
            Self::Column(_, _) => "column",
            Self::Row(_, _) => "row",
        }
    }
}

/// Decide whether one side of a `:` is a cell, a bare column or a bare row.
fn classify(text: &str) -> Result<End, AddrError> {
    if text.is_empty() {
        return Err(AddrError::EmptyText);
    }

    let (anchor, body) = match text.strip_prefix('$') {
        Some(rest) => (Anchor::Absolute, rest),
        None => (Anchor::Relative, text),
    };
    if body.is_empty() {
        return Err(AddrError::Truncated {
            expected: Component::Column,
        });
    }

    // All letters: a whole column. All digits: a whole row. Anything else must be a full cell,
    // which `CellAddr::parse_a1` will either accept or explain.
    if body.chars().all(|c| c.is_ascii_alphabetic()) {
        return Ok(End::Column(column_from_letters(body)?, anchor));
    }
    if body.chars().all(|c| c.is_ascii_digit()) {
        return Ok(End::Row(row_from_digits(body)?, anchor));
    }
    Ok(End::Cell(CellAddr::parse_a1(text)?))
}

/// Read a bare row number, the `3` in `3:7`.
fn row_from_digits(digits: &str) -> Result<u32, AddrError> {
    if digits.len() > 1 && digits.starts_with('0') {
        return Err(AddrError::LeadingZero { at: 0 });
    }
    match digits.parse::<u32>() {
        Ok(row) if (1..=MAX_ROW).contains(&row) => Ok(row),
        Ok(row) => Err(AddrError::out_of_bounds(Component::Row, Found::Number(row))),
        Err(_) => Err(AddrError::out_of_bounds(Component::Row, Found::Beyond)),
    }
}

/// Split on the first occurrence of `separator`. A range has exactly one `:`, so a second one
/// stays in the right-hand side and is reported there rather than silently ignored.
fn split_once_char(text: &str, separator: char) -> Option<(&str, &str)> {
    text.find(separator).map(|at| {
        (
            text.get(..at).unwrap_or(""),
            text.get(at + 1..).unwrap_or(""),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(text: &str) -> RangeAddr {
        match RangeAddr::parse_a1(text) {
            Ok(range) => range,
            Err(e) => unreachable!("`{text}` must parse: {e}"),
        }
    }

    fn cell(text: &str) -> CellAddr {
        match CellAddr::parse_a1(text) {
            Ok(cell) => cell,
            Err(e) => unreachable!("`{text}` must parse: {e}"),
        }
    }

    #[test]
    fn reversed_corners_normalize_to_the_same_range() {
        assert_eq!(range("C9:A1"), range("A1:C9"));
        assert_eq!(range("C9:A1").to_a1(), "A1:C9");
    }

    #[test]
    fn a_single_axis_inversion_normalizes_component_wise() {
        // `A9:C1` must come out as `A1:C9`. Row 1 was written with the second corner and column A
        // with the first, so there is no way to keep corner identity -- each component keeps the
        // marker it was written with instead.
        let normalized = range("A9:C1");
        assert_eq!(normalized.to_a1(), "A1:C9");
        assert_eq!(normalized, range("A1:C9"));
    }

    #[test]
    fn normalization_carries_each_markers_with_its_own_component() {
        // `$C9:A$1`: column C is absolute, row 1 is absolute. After reordering the left column
        // is A (relative, from the right end) and the top row is 1 (absolute, from the right
        // end); the bottom row is 9 (relative) and the right column is C (absolute).
        let normalized = range("$C9:A$1");
        assert_eq!(normalized.to_a1(), "A$1:$C9");
        assert_eq!(
            normalized.first().row_anchor(),
            Anchor::Absolute,
            "row 1 was $1"
        );
        assert_eq!(
            normalized.first().column_anchor(),
            Anchor::Relative,
            "column A was written without a $",
        );
        assert_eq!(normalized.second().row_anchor(), Anchor::Relative, "row 9");
        assert_eq!(normalized.second().column_anchor(), Anchor::Absolute, "$C");
    }

    #[test]
    fn whole_columns_cover_every_row() {
        let bd = range("B:D");
        assert_eq!(bd.span(), Span::WholeColumns);
        assert_eq!(bd.left_column(), 2, "B");
        assert_eq!(bd.right_column(), 4, "D");
        assert_eq!(bd.column_count(), 3, "columns 2 to 4");
        assert_eq!(bd.top_row(), 1);
        assert_eq!(bd.bottom_row(), MAX_ROW, "every row there is");
        assert_eq!(bd.row_count(), MAX_ROW);

        assert!(bd.contains(cell("C1")));
        assert!(
            bd.contains(cell("C1048576")),
            "the last row is still in B:D"
        );
        assert!(!bd.contains(cell("A1")), "column A is outside B:D");
        assert!(!bd.contains(cell("E1")));
    }

    #[test]
    fn whole_rows_cover_every_column() {
        let three_to_seven = range("3:7");
        assert_eq!(three_to_seven.span(), Span::WholeRows);
        assert_eq!(three_to_seven.top_row(), 3);
        assert_eq!(three_to_seven.bottom_row(), 7);
        assert_eq!(three_to_seven.row_count(), 5, "rows 3 to 7");
        assert_eq!(three_to_seven.left_column(), 1);
        assert_eq!(
            three_to_seven.right_column(),
            MAX_COLUMN,
            "every column there is",
        );

        assert!(three_to_seven.contains(cell("A3")));
        assert!(
            three_to_seven.contains(cell("XFD7")),
            "the last column is in 3:7"
        );
        assert!(!three_to_seven.contains(cell("A2")));
        assert!(!three_to_seven.contains(cell("A8")));
    }

    #[test]
    fn a_span_is_written_back_in_the_form_it_was_written() {
        for text in ["B:D", "$B:$D", "B:$D", "3:7", "$3:$7", "3:$7"] {
            assert_eq!(range(text).to_a1(), text, "`{text}` must round-trip");
        }
    }

    #[test]
    fn a_whole_column_range_is_not_the_same_as_its_rectangle() {
        let span = range("B:D");
        let rectangle = range("B1:D1048576");
        assert_eq!(
            span.first(),
            rectangle.first(),
            "they cover the same cells today",
        );
        assert_ne!(
            span, rectangle,
            "but they are different ranges: only one keeps covering new rows",
        );
        assert_eq!(span.to_a1(), "B:D");
        assert_eq!(rectangle.to_a1(), "B1:D1048576");
    }

    #[test]
    fn reversed_span_ends_normalize() {
        assert_eq!(range("D:B"), range("B:D"));
        assert_eq!(range("7:3"), range("3:7"));
        assert_eq!(range("D:B").to_a1(), "B:D");
    }

    #[test]
    fn rectangles_round_trip() {
        for text in ["A1:C9", "$B$2:$D$4", "A$1:$C9", "A1:XFD1048576", "B7:B7"] {
            let expected = if text == "B7:B7" { "B7" } else { text };
            assert_eq!(range(text).to_a1(), expected, "`{text}`");
        }
    }

    #[test]
    fn a_bare_cell_is_a_range_of_one() {
        let one = range("B7");
        assert!(one.is_single_cell());
        assert_eq!(one.span(), Span::Cells);
        assert_eq!(one.cell_count(), 1);
        assert_eq!(one.to_a1(), "B7");
        assert_eq!(
            one,
            range("B7:B7"),
            "`B7` and `B7:B7` are the same one-cell range",
        );
    }

    #[test]
    fn mismatched_ends_are_refused_rather_than_guessed() {
        for text in ["A1:B", "B:A1", "A1:3", "3:A1", "B:3", "3:B"] {
            let error = RangeAddr::parse_a1(text)
                .err()
                .unwrap_or_else(|| unreachable!("`{text}` must not parse"));
            assert!(
                matches!(error, AddrError::MismatchedRangeEnds { .. }),
                "`{text}` gave {error:?}",
            );
        }
    }

    #[test]
    fn the_mismatch_report_names_both_kinds() {
        let error = RangeAddr::parse_a1("A1:B")
            .err()
            .unwrap_or_else(|| unreachable!("A1:B must not parse"));
        let message = error.to_string();
        assert!(message.contains("cell"), "{message}");
        assert!(message.contains("column"), "{message}");
    }

    #[test]
    fn a_span_end_outside_the_grid_is_rejected_naming_its_component() {
        let cases = [
            ("B:XFE", Component::Column),
            ("XFE:B", Component::Column),
            ("3:1048577", Component::Row),
            ("1048577:3", Component::Row),
            ("0:3", Component::Row),
        ];
        for (text, component) in cases {
            let error = RangeAddr::parse_a1(text)
                .err()
                .unwrap_or_else(|| unreachable!("`{text}` must not parse"));
            assert!(
                matches!(error, AddrError::OutOfBounds { component: c, .. } if c == component),
                "`{text}` gave {error:?}",
            );
        }
    }

    #[test]
    fn the_whole_grid_as_a_range_counts_without_overflowing() {
        let all = range("A1:XFD1048576");
        assert_eq!(all.cell_count(), u64::from(MAX_ROW) * u64::from(MAX_COLUMN));
        assert_eq!(range("B:D").cell_count(), u64::from(MAX_ROW) * 3);
        assert_eq!(range("3:7").cell_count(), u64::from(MAX_COLUMN) * 5);
    }

    #[test]
    fn hostile_input_returns_an_error_and_never_panics() {
        let cases: Vec<String> = vec![
            String::new(),
            ":".to_owned(),
            "A1:".to_owned(),
            ":A1".to_owned(),
            "A1:B2:C3".to_owned(),
            "$:$".to_owned(),
            "$".to_owned(),
            "A1:A0".to_owned(),
            "A0:A1".to_owned(),
            "B:D:F".to_owned(),
            "Sheet1!A1:B2".to_owned(),
            "A1\u{0}:B2".to_owned(),
            "3:07".to_owned(),
            "A1:-B2".to_owned(),
            format!("{}:{}", "A".repeat(40_000), "B"),
            format!("{}:{}", "9".repeat(40_000), "3"),
            ":".repeat(10_000),
        ];
        for text in cases {
            let outcome = RangeAddr::parse_a1(&text);
            assert!(
                outcome.is_err(),
                "`{}` must be rejected, got {outcome:?}",
                text.chars().take(24).collect::<String>(),
            );
        }
    }

    #[test]
    fn display_and_from_str_agree_with_the_inherent_methods() {
        let parsed: RangeAddr = "$B$2:$D$4".parse().expect("$B$2:$D$4");
        assert_eq!(parsed.to_string(), "$B$2:$D$4");
        assert_eq!(parsed.to_string(), parsed.to_a1());
    }
}
