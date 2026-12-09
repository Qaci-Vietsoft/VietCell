//! R1C1 notation: `R2C5`, `R[-1]C[2]`, `RC`.
//!
//! The two notations are not interchangeable spellings of the same thing. In A1, a relative
//! component is still written as a position — `A1` names row 1 — and the anchoring only says what
//! happens when the formula is copied. In R1C1 a relative component is written as an *offset*,
//! so `R[-1]C[2]` names no cell at all until a base cell is supplied.
//!
//! That is why parsing here produces an [`R1C1Ref`] rather than a [`CellAddr`]. An `R1C1Ref` is
//! what was written; [`R1C1Ref::resolve`] turns it into a cell against a base. Collapsing the
//! two would mean either inventing a base at parse time or pretending an offset is a position.
//!
//! The mapping to anchoring is exact and round-trips: an absolute component (`R2`) becomes
//! [`Anchor::Absolute`], a bracketed offset (`R[-1]`) or a bare letter (`R`) becomes
//! [`Anchor::Relative`].

use super::{AddrError, Anchor, CellAddr, Component, Found, MAX_COLUMN, MAX_ROW};

/// One component of an R1C1 reference, as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R1C1Component {
    /// A position, written as a bare number: the `2` in `R2C5`. Ignores the base.
    Absolute(u32),
    /// An offset from the base, written in brackets: the `-1` in `R[-1]C[2]`. A bare `R` or `C`
    /// is this with an offset of zero.
    Relative(i64),
}

impl R1C1Component {
    /// Resolve against a base component, both 1-based.
    fn resolve(self, base: u32, component: Component) -> Result<u32, AddrError> {
        let value = match self {
            Self::Absolute(position) => i64::from(position),
            Self::Relative(offset) => i64::from(base)
                .checked_add(offset)
                .ok_or_else(|| AddrError::out_of_bounds(component, Found::Beyond))?,
        };

        if value < 1 {
            return Err(AddrError::out_of_bounds(
                component,
                u32::try_from(value).map_or(Found::Beyond, Found::Number),
            ));
        }
        match u32::try_from(value) {
            Ok(v) if v <= component.limit() => Ok(v),
            Ok(v) => Err(AddrError::out_of_bounds(component, Found::Number(v))),
            Err(_) => Err(AddrError::out_of_bounds(component, Found::Beyond)),
        }
    }

    /// The anchoring this component becomes once resolved.
    const fn anchor(self) -> Anchor {
        match self {
            Self::Absolute(_) => Anchor::Absolute,
            Self::Relative(_) => Anchor::Relative,
        }
    }

    /// Write this component after its letter: `2`, `[-1]`, or nothing for a zero offset.
    fn write(self) -> String {
        match self {
            Self::Absolute(position) => position.to_string(),
            Self::Relative(0) => String::new(),
            Self::Relative(offset) => format!("[{offset}]"),
        }
    }
}

/// An R1C1 reference as written, before a base cell gives it a location.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R1C1Ref {
    row: R1C1Component,
    column: R1C1Component,
}

impl R1C1Ref {
    /// A reference from its two components.
    pub const fn new(row: R1C1Component, column: R1C1Component) -> Self {
        Self { row, column }
    }

    /// The row component, as written.
    pub const fn row(self) -> R1C1Component {
        self.row
    }

    /// The column component, as written.
    pub const fn column(self) -> R1C1Component {
        self.column
    }

    /// Whether this reference names a cell without needing a base.
    pub const fn is_fully_absolute(self) -> bool {
        matches!(self.row, R1C1Component::Absolute(_))
            && matches!(self.column, R1C1Component::Absolute(_))
    }

    /// Resolve to a cell against `base`.
    ///
    /// An absolute component ignores the base entirely; a relative one is an offset from it.
    ///
    /// # Errors
    ///
    /// [`AddrError::OutOfBounds`] naming the component that left the grid. An offset that walks
    /// off the top or the left is an error, not a clamp: a formula must not silently come to
    /// mean a different cell than the one written.
    pub fn resolve(self, base: CellAddr) -> Result<CellAddr, AddrError> {
        let row = self.row.resolve(base.row(), Component::Row)?;
        let column = self.column.resolve(base.column(), Component::Column)?;
        CellAddr::anchored(row, column, self.row.anchor(), self.column.anchor())
    }

    /// Parse R1C1 notation. The `R` and `C` may be written in either case.
    ///
    /// # Errors
    ///
    /// An [`AddrError`] naming what was wrong. The text must be exactly one reference.
    pub fn parse(text: &str) -> Result<Self, AddrError> {
        if text.is_empty() {
            return Err(AddrError::EmptyText);
        }

        let mut cursor = Cursor::new(text);
        cursor.expect_letter('R', Component::Row)?;
        let row = cursor.take_component(Component::Row)?;
        cursor.expect_letter('C', Component::Column)?;
        let column = cursor.take_component(Component::Column)?;
        cursor.expect_end()?;

        Ok(Self { row, column })
    }

    /// Write this reference in R1C1 notation, with uppercase letters.
    pub fn to_text(self) -> String {
        format!("R{}C{}", self.row.write(), self.column.write())
    }
}

impl core::fmt::Display for R1C1Ref {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.to_text())
    }
}

impl core::str::FromStr for R1C1Ref {
    type Err = AddrError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}

impl CellAddr {
    /// Describe this address in R1C1 terms relative to `base`.
    ///
    /// An absolute component becomes a position; a relative one becomes an offset from the base,
    /// which is what makes `A1` written from base `C3` come out as `R[-2]C[-2]`.
    ///
    /// Infallible: both addresses are already inside the grid, so the difference between them
    /// always fits.
    pub fn as_r1c1(self, base: CellAddr) -> R1C1Ref {
        let row = match self.row_anchor() {
            Anchor::Absolute => R1C1Component::Absolute(self.row()),
            Anchor::Relative => {
                R1C1Component::Relative(i64::from(self.row()) - i64::from(base.row()))
            }
        };
        let column = match self.column_anchor() {
            Anchor::Absolute => R1C1Component::Absolute(self.column()),
            Anchor::Relative => {
                R1C1Component::Relative(i64::from(self.column()) - i64::from(base.column()))
            }
        };
        R1C1Ref { row, column }
    }

    /// Write this address in R1C1 notation relative to `base`.
    pub fn to_r1c1(self, base: CellAddr) -> String {
        self.as_r1c1(base).to_text()
    }
}

/// A position in the text being parsed, counted in characters.
struct Cursor {
    chars: Vec<char>,
    at: usize,
}

impl Cursor {
    fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            at: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    /// Consume the component's letter, which may be either case.
    fn expect_letter(&mut self, letter: char, component: Component) -> Result<(), AddrError> {
        match self.peek() {
            None => Err(AddrError::Truncated {
                expected: component,
            }),
            Some(found) if found.eq_ignore_ascii_case(&letter) => {
                self.at += 1;
                Ok(())
            }
            Some(found) => Err(AddrError::UnexpectedChar { found, at: self.at }),
        }
    }

    /// Consume what follows a component's letter: a bare number, a bracketed offset, or nothing.
    fn take_component(&mut self, component: Component) -> Result<R1C1Component, AddrError> {
        match self.peek() {
            Some('[') => {
                self.at += 1;
                let offset = self.take_offset(component)?;
                match self.peek() {
                    Some(']') => {
                        self.at += 1;
                        Ok(R1C1Component::Relative(offset))
                    }
                    Some(found) => Err(AddrError::UnexpectedChar { found, at: self.at }),
                    None => Err(AddrError::Truncated {
                        expected: component,
                    }),
                }
            }
            Some(c) if c.is_ascii_digit() => {
                let position = self.take_digits(component)?;
                if !(1..=component.limit()).contains(&position) {
                    return Err(AddrError::out_of_bounds(component, Found::Number(position)));
                }
                Ok(R1C1Component::Absolute(position))
            }
            // A bare `R` or `C` is the base's own row or column.
            _ => Ok(R1C1Component::Relative(0)),
        }
    }

    /// Consume a signed offset. An offset far outside anything the grid could hold is reported
    /// rather than wrapped.
    fn take_offset(&mut self, component: Component) -> Result<i64, AddrError> {
        let negative = match self.peek() {
            Some('-') => {
                self.at += 1;
                true
            }
            Some('+') => {
                self.at += 1;
                false
            }
            _ => false,
        };

        let magnitude = self.take_digits(component)?;
        let signed = i64::from(magnitude);
        Ok(if negative { -signed } else { signed })
    }

    /// Consume a run of digits as a number, reporting anything too large instead of overflowing.
    fn take_digits(&mut self, component: Component) -> Result<u32, AddrError> {
        let start = self.at;
        let mut value: u32 = 0;
        let mut overflowed = false;

        while let Some(c) = self.peek() {
            if !c.is_ascii_digit() {
                break;
            }
            self.at += 1;
            if overflowed {
                continue;
            }
            let digit = u32::from(c).saturating_sub(u32::from('0'));
            match value.checked_mul(10).and_then(|v| v.checked_add(digit)) {
                // Stop accumulating once the value is past anything the grid can hold. The
                // remaining digits are still consumed so the position reported for whatever
                // follows is right.
                Some(v) if v <= MAX_ROW.max(MAX_COLUMN) => value = v,
                _ => overflowed = true,
            }
        }

        if self.at == start {
            return Err(AddrError::Truncated {
                expected: component,
            });
        }
        if overflowed {
            return Err(AddrError::out_of_bounds(component, Found::Beyond));
        }
        Ok(value)
    }

    fn expect_end(&self) -> Result<(), AddrError> {
        match self.peek() {
            None => Ok(()),
            Some(found) => Err(AddrError::UnexpectedChar { found, at: self.at }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(text: &str) -> CellAddr {
        match CellAddr::parse_a1(text) {
            Ok(address) => address,
            Err(e) => unreachable!("`{text}` must parse: {e}"),
        }
    }

    fn resolved(text: &str, base: &str) -> Result<CellAddr, AddrError> {
        R1C1Ref::parse(text)?.resolve(cell(base))
    }

    #[test]
    fn a_relative_reference_resolves_against_the_base() {
        let resolved = resolved("R[-1]C[2]", "C3").expect("one up and two right of C3");
        assert_eq!(resolved.row(), 2);
        assert_eq!(resolved.column(), 5);
        assert_eq!(
            resolved.row_anchor(),
            Anchor::Relative,
            "a bracketed offset is relative",
        );
        assert_eq!(resolved.column_anchor(), Anchor::Relative);
    }

    #[test]
    fn an_absolute_reference_ignores_the_base() {
        for base in ["C3", "A1", "XFD1048576"] {
            let resolved = resolved("R2C5", base).expect("an absolute reference needs no base");
            assert_eq!(resolved.row(), 2, "from base {base}");
            assert_eq!(resolved.column(), 5, "from base {base}");
            assert_eq!(resolved.row_anchor(), Anchor::Absolute);
            assert_eq!(resolved.column_anchor(), Anchor::Absolute);
        }
    }

    #[test]
    fn a_relative_offset_leaving_the_grid_is_rejected() {
        let error = resolved("R[-5]C1", "A2").expect_err("five rows above row 2 is off the grid");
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
    fn a_bare_letter_means_the_base_itself() {
        let resolved = resolved("RC", "C3").expect("RC is the base cell");
        assert!(resolved.is_same_cell(cell("C3")));
        assert_eq!(R1C1Ref::parse("RC"), R1C1Ref::parse("R[0]C[0]"));
        assert_eq!(
            R1C1Ref::parse("RC").map(R1C1Ref::to_text).as_deref(),
            Ok("RC"),
            "a zero offset is written as a bare letter, not as [0]",
        );
    }

    #[test]
    fn mixed_components_resolve_each_its_own_way() {
        let resolved = resolved("R2C[2]", "C3").expect("absolute row, relative column");
        assert_eq!(resolved.row(), 2);
        assert_eq!(resolved.column(), 5);
        assert_eq!(resolved.row_anchor(), Anchor::Absolute);
        assert_eq!(
            resolved.column_anchor(),
            Anchor::Relative,
            "each component keeps its own kind",
        );
    }

    #[test]
    fn converting_between_the_notations_preserves_anchoring() {
        let base = cell("C3");
        for text in ["A1", "$A1", "A$1", "$A$1", "$BC$12", "XFD1048576"] {
            let original = cell(text);
            let round_tripped = original
                .as_r1c1(base)
                .resolve(base)
                .unwrap_or_else(|e| unreachable!("`{text}` must resolve back: {e}"));

            assert_eq!(
                round_tripped, original,
                "`{text}` must survive A1 -> R1C1 -> A1 with its anchoring",
            );
            assert_eq!(round_tripped.to_a1(), text);
        }
    }

    #[test]
    fn a_relative_address_written_from_a_base_becomes_an_offset() {
        assert_eq!(cell("A1").to_r1c1(cell("C3")), "R[-2]C[-2]");
        assert_eq!(
            cell("C3").to_r1c1(cell("C3")),
            "RC",
            "no offset from itself"
        );
        assert_eq!(
            cell("$A$1").to_r1c1(cell("C3")),
            "R1C1",
            "an absolute address is a position, whatever the base",
        );
        assert_eq!(cell("$A1").to_r1c1(cell("C3")), "R[-2]C1");
        assert_eq!(cell("A$1").to_r1c1(cell("C3")), "R1C[-2]");
    }

    #[test]
    fn the_text_round_trips_through_parsing() {
        for text in [
            "R1C1",
            "R2C5",
            "R[-1]C[2]",
            "RC",
            "R2C[2]",
            "R[5]C",
            "R1048576C16384",
        ] {
            let parsed =
                R1C1Ref::parse(text).unwrap_or_else(|e| unreachable!("`{text}` must parse: {e}"));
            assert_eq!(parsed.to_text(), text, "`{text}` must round-trip");
        }
    }

    #[test]
    fn either_case_is_accepted_and_normalised() {
        assert_eq!(
            R1C1Ref::parse("r[-1]c[2]").map(R1C1Ref::to_text).as_deref(),
            Ok("R[-1]C[2]"),
        );
        assert_eq!(R1C1Ref::parse("rc"), R1C1Ref::parse("RC"));
    }

    #[test]
    fn a_positive_sign_is_accepted_and_normalised_away() {
        assert_eq!(
            R1C1Ref::parse("R[+2]C1").map(R1C1Ref::to_text).as_deref(),
            Ok("R[2]C1"),
            "`[+2]` and `[2]` are the same offset",
        );
    }

    #[test]
    fn an_absolute_component_outside_the_grid_is_rejected_at_parse_time() {
        for (text, component) in [
            ("R0C1", Component::Row),
            ("R1048577C1", Component::Row),
            ("R1C0", Component::Column),
            ("R1C16385", Component::Column),
        ] {
            let error = R1C1Ref::parse(text)
                .err()
                .unwrap_or_else(|| unreachable!("`{text}` must not parse"));
            assert!(
                matches!(error, AddrError::OutOfBounds { component: c, .. } if c == component),
                "`{text}` gave {error:?}",
            );
        }
    }

    #[test]
    fn a_fully_absolute_reference_says_so() {
        assert!(
            R1C1Ref::parse("R2C5")
                .map(R1C1Ref::is_fully_absolute)
                .unwrap_or(false),
        );
        for text in ["R[1]C5", "R2C[1]", "RC"] {
            assert!(
                !R1C1Ref::parse(text)
                    .map(R1C1Ref::is_fully_absolute)
                    .unwrap_or(true),
                "`{text}` needs a base",
            );
        }
    }

    #[test]
    fn hostile_input_returns_an_error_and_never_panics() {
        let cases: Vec<String> = vec![
            String::new(),
            "R".to_owned(),
            "C".to_owned(),
            "CR".to_owned(),
            "R[".to_owned(),
            "R[]C1".to_owned(),
            "R[-]C1".to_owned(),
            "R[1C1".to_owned(),
            "R1]C1".to_owned(),
            "R1C1]".to_owned(),
            "R1C1C1".to_owned(),
            "A1".to_owned(),
            "R[1]C[2]extra".to_owned(),
            "R\u{0}C1".to_owned(),
            "R[--1]C1".to_owned(),
            "R[1.5]C1".to_owned(),
            format!("R[{}]C1", "9".repeat(40_000)),
            format!("R{}C1", "9".repeat(40_000)),
            format!("R[-{}]C1", "9".repeat(40_000)),
            "R".repeat(10_000),
        ];
        for text in cases {
            let outcome = R1C1Ref::parse(&text);
            assert!(
                outcome.is_err(),
                "`{}` must be rejected, got {outcome:?}",
                text.chars().take(24).collect::<String>(),
            );
        }
    }

    #[test]
    fn an_offset_that_cannot_be_represented_is_reported_not_wrapped() {
        // Resolution, rather than parsing, is where a representable-but-absurd offset bites.
        let huge = R1C1Ref::new(
            R1C1Component::Relative(i64::MIN),
            R1C1Component::Relative(0),
        );
        assert!(
            huge.resolve(cell("A1")).is_err(),
            "i64::MIN added to row 1 must report, not wrap",
        );

        let also_huge = R1C1Ref::new(
            R1C1Component::Relative(i64::MAX),
            R1C1Component::Relative(0),
        );
        assert!(also_huge.resolve(cell("A1")).is_err());
    }
}
