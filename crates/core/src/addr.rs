//! How VietCell names a cell, a range and a sheet.
//!
//! The grid bounds are an interchange contract with the file formats VietCell reads and writes,
//! so they are the same on every build: **1,048,576 rows × 16,384 columns**, numbered from 1.
//!
//! Every constructor here validates. There is no way to hold a [`CellAddr`] outside the grid or
//! a [`SheetName`] the interchange formats would reject, because the fields are private and the
//! only way in returns a [`Result`].
//!
//! Notation lives in the submodules and is identical in every locale — column letters, `$`, `!`,
//! `:` and the R1C1 letters are never translated. Only text VietCell presents *around* an
//! address is. That is why [`AddrError`] carries structured data and names the component that
//! was wrong, rather than a sentence: the sentence belongs to a layer that has the translation
//! system, which layer 0 cannot reach.

pub mod a1;
pub mod r1c1;
pub mod range;
mod serde_addr;
pub mod sheet_ref;

/// The last row of a worksheet. Rows are numbered from 1.
pub const MAX_ROW: u32 = 1_048_576;

/// The last column of a worksheet, `XFD`. Columns are numbered from 1.
pub const MAX_COLUMN: u32 = 16_384;

/// The longest a sheet name may be, in characters — not bytes, which matters for Vietnamese.
pub const MAX_SHEET_NAME_CHARS: usize = 31;

/// Characters the interchange formats reserve in a sheet name.
pub const RESERVED_SHEET_CHARS: [char; 7] = [':', '\\', '/', '?', '*', '[', ']'];

/// Which half of an address was wrong, so a report can say which.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Component {
    Row,
    Column,
}

impl Component {
    /// A stable identifier for the component. Not user-facing text: a caller that shows this to
    /// a person translates it first.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Column => "column",
        }
    }

    /// The last valid value for this component.
    pub const fn limit(self) -> u32 {
        match self {
            Self::Row => MAX_ROW,
            Self::Column => MAX_COLUMN,
        }
    }
}

/// What was found where a row or column number was expected.
///
/// `Beyond` exists for input whose value cannot be represented at all — a 40,000-character
/// column run, say. Such input must be reported, not computed, and certainly not overflowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// A representable number that is nevertheless outside the grid.
    Number(u32),
    /// A value too large to represent.
    Beyond,
}

/// Why an address could not be formed.
///
/// Structured on purpose: every variant names what was wrong precisely enough for a caller to
/// build a message in the reader's language without parsing a string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddrError {
    /// A row or column outside the grid.
    OutOfBounds {
        component: Component,
        found: Found,
        limit: u32,
    },
    /// The text held no address at all.
    EmptyText,
    /// A character that cannot appear where it did. `at` counts characters from the start of the
    /// text, so a report can point at it.
    UnexpectedChar { found: char, at: usize },
    /// The text ended before the named component was written.
    Truncated { expected: Component },
    /// A row number written with a leading zero. Rejected because `A01` and `A1` are the same
    /// cell but only one of them is the text that formatting produces.
    LeadingZero { at: usize },
    /// The two ends of a range are different kinds, as in `A1:B`. Each field names a kind --
    /// `cell`, `column` or `row` -- so a report can say what was mixed without guessing which
    /// end to believe.
    MismatchedRangeEnds {
        first: &'static str,
        second: &'static str,
    },
    /// A quoted sheet name with no closing apostrophe. Reported rather than read to the end of
    /// the text, because a missing quote usually means the name itself is wrong.
    UnterminatedQuote,
    /// A quoted sheet name with no `!` after it, so nothing says what range it qualifies.
    MissingSheetSeparator,
    /// A sheet name with no characters.
    SheetNameEmpty,
    /// A sheet name longer than the limit. Counted in characters.
    SheetNameTooLong { characters: usize, limit: usize },
    /// A sheet name containing a character the interchange formats reserve.
    SheetNameReservedChar { found: char },
    /// A sheet name containing a control character. XML, which every interchange format here is
    /// built on, cannot carry one at all, so such a name could never survive a save and reopen.
    SheetNameControlChar { found: char },
    /// A sheet name starting or ending with an apostrophe, which quoting cannot express
    /// unambiguously.
    SheetNameEdgeApostrophe,
}

impl AddrError {
    /// The out-of-bounds error for a component, with its limit filled in.
    fn out_of_bounds(component: Component, found: Found) -> Self {
        Self::OutOfBounds {
            component,
            found,
            limit: component.limit(),
        }
    }
}

impl core::fmt::Display for AddrError {
    /// English, for logs, test failures and developer-facing output. What a person sees in the
    /// application is built from the structured fields and translated.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::OutOfBounds {
                component,
                found,
                limit,
            } => match found {
                Found::Number(n) => write!(
                    f,
                    "{} {n} is outside the grid; the last {} is {limit}",
                    component.as_str(),
                    component.as_str(),
                ),
                Found::Beyond => write!(
                    f,
                    "that {} is outside the grid; valid values are 1 to {limit}",
                    component.as_str(),
                ),
            },
            Self::EmptyText => f.write_str("there is no address here"),
            Self::UnexpectedChar { found, at } => {
                write!(f, "`{found}` cannot appear at position {at} of an address",)
            }
            Self::Truncated { expected } => {
                write!(f, "the address ends before its {}", expected.as_str(),)
            }
            Self::LeadingZero { at } => write!(
                f,
                "the row number at position {at} starts with a zero; write it without one",
            ),
            Self::MismatchedRangeEnds { first, second } => write!(
                f,
                "a range cannot run from a {first} to a {second}; both ends must be the same kind",
            ),
            Self::UnterminatedQuote => {
                f.write_str("the quoted sheet name has no closing apostrophe")
            }
            Self::MissingSheetSeparator => {
                f.write_str("a sheet name must be followed by `!` and the range it qualifies")
            }
            Self::SheetNameEmpty => f.write_str("a sheet name cannot be empty"),
            Self::SheetNameTooLong { characters, limit } => write!(
                f,
                "a sheet name may be at most {limit} characters; this one has {characters}",
            ),
            Self::SheetNameReservedChar { found } => write!(
                f,
                "a sheet name cannot contain `{found}`, which the file formats reserve",
            ),
            Self::SheetNameControlChar { found } => write!(
                f,
                "a sheet name cannot contain the control character U+{:04X}; \
                 the file formats cannot store one",
                u32::from(*found),
            ),
            Self::SheetNameEdgeApostrophe => {
                f.write_str("a sheet name cannot start or end with an apostrophe")
            }
        }
    }
}

impl core::error::Error for AddrError {}

/// Whether a component moves when the address is copied elsewhere.
///
/// Written as `$` before the absolute component in A1 notation. Part of an address's identity:
/// `A1` and `$A$1` designate the same cell but are not the same address, because copying them
/// does different things.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Anchor {
    /// Moves with the formula when copied. The default.
    #[default]
    Relative,
    /// Stays put when copied, written `$`.
    Absolute,
}

impl Anchor {
    /// Whether this is [`Anchor::Absolute`].
    pub const fn is_absolute(self) -> bool {
        matches!(self, Self::Absolute)
    }

    /// The `$` an absolute component is written with, or nothing.
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Absolute => "$",
            Self::Relative => "",
        }
    }
}

/// One cell, with each component independently anchored.
///
/// Row and column are 1-based and always inside the grid; the fields are private so they cannot
/// be set otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CellAddr {
    row: u32,
    column: u32,
    row_anchor: Anchor,
    column_anchor: Anchor,
}

impl CellAddr {
    /// A relative address at `row` and `column`, both 1-based.
    ///
    /// # Errors
    ///
    /// [`AddrError::OutOfBounds`] naming the row or the column, whichever is outside the grid.
    /// The row is checked first, so a call with both wrong reports the row.
    pub const fn new(row: u32, column: u32) -> Result<Self, AddrError> {
        Self::anchored(row, column, Anchor::Relative, Anchor::Relative)
    }

    /// An address with each component's anchoring stated.
    ///
    /// # Errors
    ///
    /// As [`CellAddr::new`].
    pub const fn anchored(
        row: u32,
        column: u32,
        row_anchor: Anchor,
        column_anchor: Anchor,
    ) -> Result<Self, AddrError> {
        if row < 1 || row > MAX_ROW {
            return Err(AddrError::OutOfBounds {
                component: Component::Row,
                found: Found::Number(row),
                limit: MAX_ROW,
            });
        }
        if column < 1 || column > MAX_COLUMN {
            return Err(AddrError::OutOfBounds {
                component: Component::Column,
                found: Found::Number(column),
                limit: MAX_COLUMN,
            });
        }
        Ok(Self {
            row,
            column,
            row_anchor,
            column_anchor,
        })
    }

    /// Build an address from components already known to be inside the grid.
    ///
    /// Private, and every caller derives its values from addresses that were already validated
    /// -- normalizing a range, for instance, only ever reorders numbers that came from two valid
    /// corners. Nothing outside this module can reach it, so the public invariant holds.
    const fn from_parts(row: u32, column: u32, row_anchor: Anchor, column_anchor: Anchor) -> Self {
        Self {
            row,
            column,
            row_anchor,
            column_anchor,
        }
    }

    /// The row, 1-based.
    pub const fn row(self) -> u32 {
        self.row
    }

    /// The column, 1-based.
    pub const fn column(self) -> u32 {
        self.column
    }

    /// How the row is anchored.
    pub const fn row_anchor(self) -> Anchor {
        self.row_anchor
    }

    /// How the column is anchored.
    pub const fn column_anchor(self) -> Anchor {
        self.column_anchor
    }

    /// Whether two addresses designate the same cell, ignoring how each is anchored.
    ///
    /// Distinct from equality: `A1 == $A$1` is false, while `A1.is_same_cell($A$1)` is true.
    pub const fn is_same_cell(self, other: Self) -> bool {
        self.row == other.row && self.column == other.column
    }

    /// The same cell with both components anchored as given.
    pub const fn with_anchors(self, row_anchor: Anchor, column_anchor: Anchor) -> Self {
        Self {
            row_anchor,
            column_anchor,
            ..self
        }
    }

    /// The cell `rows` down and `columns` right of this one, with anchoring preserved.
    ///
    /// # Errors
    ///
    /// [`AddrError::OutOfBounds`] when the offset leaves the grid, in either direction. Nothing
    /// wraps and nothing saturates: leaving the grid is an error, not a clamp, because silently
    /// clamping would make a formula refer to a cell the user did not write.
    pub fn offset(self, rows: i64, columns: i64) -> Result<Self, AddrError> {
        let row = shift(self.row, rows, Component::Row)?;
        let column = shift(self.column, columns, Component::Column)?;
        Self::anchored(row, column, self.row_anchor, self.column_anchor)
    }
}

/// Apply a signed offset to a 1-based component, reporting anything that leaves the grid.
fn shift(base: u32, by: i64, component: Component) -> Result<u32, AddrError> {
    let moved = i64::from(base)
        .checked_add(by)
        .ok_or_else(|| AddrError::out_of_bounds(component, Found::Beyond))?;

    if moved < 1 {
        // Below the grid. `0` is worth quoting back; anything negative is not representable as
        // a component number, so it is reported as simply outside.
        return Err(AddrError::out_of_bounds(
            component,
            u32::try_from(moved).map_or(Found::Beyond, Found::Number),
        ));
    }
    u32::try_from(moved)
        .map_err(|_| AddrError::out_of_bounds(component, Found::Beyond))
        .and_then(|value| {
            if value > component.limit() {
                Err(AddrError::out_of_bounds(component, Found::Number(value)))
            } else {
                Ok(value)
            }
        })
}

/// What a range was written as, which decides what it means as the sheet changes.
///
/// A rectangle of cells is fixed. A whole-column range covers every row there is, so it keeps
/// covering them as rows are filled; the same for a whole-row range. Keeping the distinction is
/// also what lets `B:D` format back as `B:D` instead of as `B1:D1048576`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Span {
    /// A fixed rectangle: `A1:C9`.
    #[default]
    Cells,
    /// Every row of a span of columns: `B:D`.
    WholeColumns,
    /// Every column of a span of rows: `3:7`.
    WholeRows,
}

/// Two cells naming a rectangle, normalized so the first corner is the top-left.
///
/// The rectangle is always available, whatever the range was written as, so a consumer that
/// wants bounds never has to ask which spelling it came from. **A whole-column range is
/// deliberately full height** — all 1,048,576 rows — so a caller that iterates a range must
/// bound itself by the sheet's used range rather than by the range's own extent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RangeAddr {
    first: CellAddr,
    second: CellAddr,
    span: Span,
}

impl RangeAddr {
    /// A rectangle between two corners, normalized.
    ///
    /// Infallible: both corners are already validated addresses, so there is nothing left to
    /// reject. `C9:A1` and `A1:C9` produce the same range.
    pub const fn new(first: CellAddr, second: CellAddr) -> Self {
        let (first, second) = normalize(first, second);
        Self {
            first,
            second,
            span: Span::Cells,
        }
    }

    /// A range whose span is stated, with its corners already in order.
    ///
    /// Private: the span carries an invariant -- a whole-column range runs from row 1 to the
    /// last row, a whole-row range from column 1 to the last column -- and the constructors in
    /// `addr/range.rs` are the only places that establish it.
    const fn with_span(first: CellAddr, second: CellAddr, span: Span) -> Self {
        Self {
            first,
            second,
            span,
        }
    }

    /// A range covering exactly one cell.
    pub const fn single(cell: CellAddr) -> Self {
        Self {
            first: cell,
            second: cell,
            span: Span::Cells,
        }
    }

    /// The top-left corner.
    pub const fn first(self) -> CellAddr {
        self.first
    }

    /// The bottom-right corner.
    pub const fn second(self) -> CellAddr {
        self.second
    }

    /// What this range was written as.
    pub const fn span(self) -> Span {
        self.span
    }

    /// How many cells the rectangle covers.
    ///
    /// Returns `u64` because the whole grid is 17,179,869,184 cells, which does not fit in 32
    /// bits.
    pub fn cell_count(self) -> u64 {
        let rows = u64::from(self.first.row.abs_diff(self.second.row)) + 1;
        let columns = u64::from(self.first.column.abs_diff(self.second.column)) + 1;
        rows * columns
    }
}

/// Put two corners in top-left, bottom-right order.
///
/// Reordering is **component-wise**: the top row keeps the marker written with whichever corner
/// supplied it, and so does the left column, independently.
///
/// Corner-wise reordering is not merely a different taste here, it is impossible. Normalizing
/// `A9:C1` has to produce the corners `A1` and `C9`, and row 1 was written with `C1` while
/// column A was written with `A9` — so no assignment of the two written corners to top-left and
/// bottom-right preserves corner identity when exactly one axis inverts. Component-wise is the
/// only reading under which "keeping each corner's absolute and relative markers" is satisfiable
/// at all.
const fn normalize(a: CellAddr, b: CellAddr) -> (CellAddr, CellAddr) {
    let (top, top_anchor, bottom, bottom_anchor) = if a.row <= b.row {
        (a.row, a.row_anchor, b.row, b.row_anchor)
    } else {
        (b.row, b.row_anchor, a.row, a.row_anchor)
    };
    let (left, left_anchor, right, right_anchor) = if a.column <= b.column {
        (a.column, a.column_anchor, b.column, b.column_anchor)
    } else {
        (b.column, b.column_anchor, a.column, a.column_anchor)
    };

    (
        CellAddr::from_parts(top, left, top_anchor, left_anchor),
        CellAddr::from_parts(bottom, right, bottom_anchor, right_anchor),
    )
}

/// A sheet name the interchange formats accept.
///
/// Validated on construction and immutable after, so nothing downstream has to re-check. The
/// length limit counts **characters, not bytes**: a 31-character Vietnamese name whose UTF-8
/// encoding runs past 31 bytes is a valid name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SheetName(String);

impl SheetName {
    /// Validate a sheet name.
    ///
    /// # Errors
    ///
    /// [`AddrError::SheetNameEmpty`], [`AddrError::SheetNameTooLong`],
    /// [`AddrError::SheetNameReservedChar`] or [`AddrError::SheetNameEdgeApostrophe`].
    pub fn new(name: impl Into<String>) -> Result<Self, AddrError> {
        let name = name.into();

        if name.is_empty() {
            return Err(AddrError::SheetNameEmpty);
        }
        let characters = name.chars().count();
        if characters > MAX_SHEET_NAME_CHARS {
            return Err(AddrError::SheetNameTooLong {
                characters,
                limit: MAX_SHEET_NAME_CHARS,
            });
        }
        if let Some(found) = name.chars().find(|c| RESERVED_SHEET_CHARS.contains(c)) {
            return Err(AddrError::SheetNameReservedChar { found });
        }
        if let Some(found) = name.chars().find(|c| c.is_control()) {
            return Err(AddrError::SheetNameControlChar { found });
        }
        if name.starts_with('\'') || name.ends_with('\'') {
            return Err(AddrError::SheetNameEdgeApostrophe);
        }

        Ok(Self(name))
    }

    /// The name as stored, with its diacritics and case exactly as given.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// How many characters the name has.
    pub fn char_count(&self) -> usize {
        self.0.chars().count()
    }
}

/// One sheet, or a span of sheets, that a reference names.
///
/// Reference *syntax* — the `!`, the quoting, the `:` between two sheet names — is the next
/// tasks' work in `addr/sheet_ref.rs`. This type is the validated value those will parse into
/// and print from.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SheetRef {
    first: SheetName,
    last: Option<SheetName>,
}

impl SheetRef {
    /// A reference to one sheet.
    pub fn one(sheet: SheetName) -> Self {
        Self {
            first: sheet,
            last: None,
        }
    }

    /// A reference spanning from one sheet to another, in the workbook's sheet order.
    ///
    /// The two names are kept as given. Whether they exist, and in which order they sit, is the
    /// workbook's business; this type carries what was written.
    pub fn span(first: SheetName, last: SheetName) -> Self {
        Self {
            first,
            last: Some(last),
        }
    }

    /// The first, or only, sheet named.
    pub fn first(&self) -> &SheetName {
        &self.first
    }

    /// The last sheet named, when this reference spans several.
    pub fn last(&self) -> Option<&SheetName> {
        self.last.as_ref()
    }

    /// Whether this reference names more than one sheet.
    pub fn is_span(&self) -> bool {
        self.last.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_bounds_are_the_interchange_contract() {
        assert_eq!(MAX_ROW, 1_048_576);
        assert_eq!(MAX_COLUMN, 16_384, "column XFD");
    }

    #[test]
    fn the_last_cell_is_accepted() {
        let cell = CellAddr::new(MAX_ROW, MAX_COLUMN).expect("the last cell is inside the grid");
        assert_eq!(cell.row(), 1_048_576);
        assert_eq!(cell.column(), 16_384);
    }

    #[test]
    fn row_zero_is_rejected_naming_the_row() {
        let error = CellAddr::new(0, 1).expect_err("rows are numbered from 1");
        assert_eq!(
            error,
            AddrError::OutOfBounds {
                component: Component::Row,
                found: Found::Number(0),
                limit: MAX_ROW,
            },
        );
        assert!(
            error.to_string().contains("row"),
            "the report must name the component: {error}",
        );
    }

    #[test]
    fn the_row_after_the_last_is_rejected_naming_the_row() {
        let error = CellAddr::new(MAX_ROW + 1, 1).expect_err("1,048,577 is past the last row");
        assert!(
            matches!(
                error,
                AddrError::OutOfBounds {
                    component: Component::Row,
                    found: Found::Number(1_048_577),
                    ..
                }
            ),
            "{error:?}",
        );
        assert!(error.to_string().contains("1048577"), "{error}");
    }

    #[test]
    fn the_column_after_the_last_is_rejected_naming_the_column() {
        // 16,385 is the number the letters XFE denote, one past XFD.
        let error = CellAddr::new(1, MAX_COLUMN + 1).expect_err("XFE is past the last column");
        assert_eq!(
            error,
            AddrError::OutOfBounds {
                component: Component::Column,
                found: Found::Number(16_385),
                limit: MAX_COLUMN,
            },
        );
        let message = error.to_string();
        assert!(message.contains("column"), "{message}");
        assert!(
            !message.contains("row"),
            "naming the wrong component is worse than naming none: {message}",
        );
    }

    #[test]
    fn column_zero_is_rejected() {
        assert!(
            matches!(
                CellAddr::new(1, 0),
                Err(AddrError::OutOfBounds {
                    component: Component::Column,
                    ..
                })
            ),
            "columns are numbered from 1",
        );
    }

    #[test]
    fn an_address_wrong_in_both_components_reports_the_row() {
        let error = CellAddr::new(0, 0).expect_err("both are outside the grid");
        assert!(
            matches!(
                error,
                AddrError::OutOfBounds {
                    component: Component::Row,
                    ..
                }
            ),
            "one definite answer beats an ambiguous one: {error:?}",
        );
    }

    #[test]
    fn anchoring_is_part_of_identity_but_not_of_location() {
        let relative = CellAddr::new(1, 1).expect("A1");
        let absolute = relative.with_anchors(Anchor::Absolute, Anchor::Absolute);

        assert_ne!(relative, absolute, "A1 and $A$1 are different addresses");
        assert!(
            relative.is_same_cell(absolute),
            "they designate the same cell",
        );
        assert_eq!(relative.row_anchor(), Anchor::Relative);
        assert_eq!(absolute.column_anchor(), Anchor::Absolute);
    }

    #[test]
    fn all_four_anchor_combinations_are_distinct() {
        let combinations = [
            (Anchor::Relative, Anchor::Relative),
            (Anchor::Relative, Anchor::Absolute),
            (Anchor::Absolute, Anchor::Relative),
            (Anchor::Absolute, Anchor::Absolute),
        ];
        let addresses: Vec<CellAddr> = combinations
            .into_iter()
            .map(|(row, column)| {
                CellAddr::anchored(1, 1, row, column).expect("A1 with every anchoring")
            })
            .collect();

        for (i, a) in addresses.iter().enumerate() {
            for (j, b) in addresses.iter().enumerate() {
                if i == j {
                    continue;
                }
                assert_ne!(a, b, "{a:?} and {b:?} must differ");
                assert!(a.is_same_cell(*b), "all four are cell A1");
            }
        }
    }

    #[test]
    fn a_relative_offset_leaving_the_grid_is_an_error_not_a_clamp() {
        let base = CellAddr::new(2, 1).expect("A2");
        let error = base
            .offset(-5, 0)
            .expect_err("five rows above row 2 is outside the grid");
        assert!(
            matches!(
                error,
                AddrError::OutOfBounds {
                    component: Component::Row,
                    ..
                }
            ),
            "{error:?}",
        );
    }

    #[test]
    fn an_offset_within_the_grid_preserves_anchoring() {
        let base = CellAddr::anchored(3, 3, Anchor::Absolute, Anchor::Relative).expect("$C3");
        let moved = base.offset(-1, 2).expect("one up and two right of C3");
        assert_eq!(moved.row(), 2);
        assert_eq!(moved.column(), 5);
        assert_eq!(moved.row_anchor(), Anchor::Absolute, "anchoring is carried");
        assert_eq!(moved.column_anchor(), Anchor::Relative);
    }

    #[test]
    fn an_offset_that_would_overflow_is_reported_not_wrapped() {
        let base = CellAddr::new(1, 1).expect("A1");
        for (rows, columns) in [(i64::MAX, 0), (i64::MIN, 0), (0, i64::MAX), (0, i64::MIN)] {
            assert!(
                base.offset(rows, columns).is_err(),
                "offset({rows}, {columns}) must report, not wrap",
            );
        }
    }

    #[test]
    fn a_range_counts_its_cells_whichever_way_round_the_corners_are() {
        let a1 = CellAddr::new(1, 1).expect("A1");
        let c9 = CellAddr::new(9, 3).expect("C9");
        let forwards = RangeAddr::new(a1, c9);
        let backwards = RangeAddr::new(c9, a1);

        assert_eq!(forwards.cell_count(), 27, "nine rows by three columns");
        assert_eq!(
            backwards, forwards,
            "normalization makes C9:A1 the same range as A1:C9",
        );
    }

    #[test]
    fn a_single_cell_is_a_range_of_one() {
        let cell = CellAddr::new(7, 2).expect("B7");
        let range = RangeAddr::single(cell);
        assert_eq!(range.cell_count(), 1);
        assert_eq!(range.first(), range.second());
    }

    #[test]
    fn the_whole_grid_is_a_range_whose_count_does_not_overflow() {
        let top_left = CellAddr::new(1, 1).expect("A1");
        let bottom_right = CellAddr::new(MAX_ROW, MAX_COLUMN).expect("XFD1048576");
        let all = RangeAddr::new(top_left, bottom_right);
        assert_eq!(
            all.cell_count(),
            u64::from(MAX_ROW) * u64::from(MAX_COLUMN),
            "17,179,869,184 cells needs more than 32 bits",
        );
    }

    #[test]
    fn a_vietnamese_sheet_name_is_accepted_with_its_diacritics_intact() {
        let name = SheetName::new("Báo cáo tháng 1").expect("a Vietnamese name is a valid name");
        assert_eq!(name.as_str(), "Báo cáo tháng 1");
    }

    #[test]
    fn the_name_limit_counts_characters_not_bytes() {
        // 31 Vietnamese characters whose UTF-8 encoding is longer than 31 bytes.
        let name: String = "ă".repeat(MAX_SHEET_NAME_CHARS);
        assert!(
            name.len() > MAX_SHEET_NAME_CHARS,
            "the fixture must be longer in bytes than in characters",
        );
        let accepted = SheetName::new(&name).expect("31 characters is within the limit");
        assert_eq!(accepted.char_count(), MAX_SHEET_NAME_CHARS);

        let error = SheetName::new("ă".repeat(MAX_SHEET_NAME_CHARS + 1))
            .expect_err("32 characters is past the limit");
        assert_eq!(
            error,
            AddrError::SheetNameTooLong {
                characters: 32,
                limit: 31,
            },
        );
    }

    #[test]
    fn an_empty_sheet_name_is_rejected() {
        assert_eq!(
            SheetName::new("").expect_err("a sheet must be called something"),
            AddrError::SheetNameEmpty,
        );
    }

    #[test]
    fn every_reserved_character_is_rejected_and_named() {
        for reserved in RESERVED_SHEET_CHARS {
            let error = SheetName::new(format!("Q1{reserved}24"))
                .expect_err("the file formats reserve this character");
            assert_eq!(
                error,
                AddrError::SheetNameReservedChar { found: reserved },
                "the report must name the offending character, not just refuse",
            );
            assert!(
                error.to_string().contains(reserved),
                "{error} must quote {reserved:?}",
            );
        }
    }

    #[test]
    fn a_control_character_in_a_name_is_rejected_and_identified() {
        for bad in ['\u{0}', '\u{1}', '\t', '\n', '\r', '\u{7f}'] {
            let error = SheetName::new(format!("Q1{bad}24"))
                .expect_err("the file formats cannot store a control character");
            assert_eq!(
                error,
                AddrError::SheetNameControlChar { found: bad },
                "U+{:04X}",
                u32::from(bad),
            );
        }
        assert!(
            SheetName::new("Báo cáo").is_ok(),
            "an ordinary space is not a control character",
        );
    }

    #[test]
    fn an_apostrophe_inside_a_name_is_allowed() {
        let name = SheetName::new("Q1'24").expect("quoting doubles it; it is not reserved");
        assert_eq!(name.as_str(), "Q1'24");
    }

    #[test]
    fn an_apostrophe_at_either_edge_is_rejected() {
        for name in ["'Q1", "Q1'", "'Q1'"] {
            assert_eq!(
                SheetName::new(name).expect_err("an edge apostrophe cannot be quoted"),
                AddrError::SheetNameEdgeApostrophe,
                "{name}",
            );
        }
    }

    #[test]
    fn a_sheet_reference_is_one_sheet_or_a_span() {
        let first = SheetName::new("Tháng 1").expect("a valid name");
        let last = SheetName::new("Tháng 12").expect("a valid name");

        let one = SheetRef::one(first.clone());
        assert!(!one.is_span());
        assert_eq!(one.last(), None);
        assert_eq!(one.first().as_str(), "Tháng 1");

        let span = SheetRef::span(first, last);
        assert!(span.is_span());
        assert_eq!(span.last().map(SheetName::as_str), Some("Tháng 12"));
    }
}
