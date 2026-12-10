//! A1 notation: `A1`, `$C$9`, `XFD1048576`.
//!
//! Columns are written in a bijective base-26 where `A` is 1 — there is no zero digit, so `Z`
//! is 26 and `AA` is 27, not 0 and 10. A `$` before either component marks it absolute.
//!
//! Parsing is strict and total: every input either produces an address or an error naming what
//! was wrong and where. Nothing here panics, and nothing overflows — a 40,000-letter column run
//! is rejected the moment the running value passes the last column, so the arithmetic never
//! leaves the grid's range.
//!
//! **Leading zeros in the row are rejected.** `A01` would parse to the same cell as `A1` and
//! then format back as `A1`, which is not the text that went in. The requirement is that
//! parsing and formatting round-trip to identical text, so the only way to keep that true for
//! every input is to refuse the spellings that cannot survive it. Where typed entry needs to be
//! forgiving — a person typing `a01` into the formula bar — that leniency belongs to the layer
//! that normalises what a person typed, not to the canonical parser every file format shares.

use super::{AddrError, Anchor, CellAddr, Component, Found, MAX_COLUMN, MAX_ROW};

/// The number of letters in the column alphabet.
const ALPHABET: u32 = 26;

/// Write a column number as its letters: 1 is `A`, 26 is `Z`, 27 is `AA`, 16,384 is `XFD`.
///
/// # Errors
///
/// [`AddrError::OutOfBounds`] when `column` is outside the grid.
pub fn column_letters(column: u32) -> Result<String, AddrError> {
    if !(1..=MAX_COLUMN).contains(&column) {
        return Err(AddrError::out_of_bounds(
            Component::Column,
            Found::Number(column),
        ));
    }

    let mut letters = Vec::new();
    let mut remaining = column;
    while remaining > 0 {
        // Shift to 0-based for the digit, which is what makes the system bijective.
        let zero_based = remaining - 1;
        let digit = u8::try_from(zero_based % ALPHABET).unwrap_or(0);
        letters.push(b'A' + digit);
        remaining = zero_based / ALPHABET;
    }
    letters.reverse();
    Ok(String::from_utf8_lossy(&letters).into_owned())
}

/// Read a column's letters as its number. Lowercase is accepted and means the same thing.
///
/// # Errors
///
/// [`AddrError::EmptyText`] for no letters, [`AddrError::UnexpectedChar`] for anything that is
/// not an ASCII letter, and [`AddrError::OutOfBounds`] for letters denoting a column past the
/// last. A run long enough to overflow is reported as [`Found::Beyond`] rather than computed.
pub fn column_from_letters(letters: &str) -> Result<u32, AddrError> {
    if letters.is_empty() {
        return Err(AddrError::EmptyText);
    }

    let mut value: u32 = 0;
    for (at, ch) in letters.chars().enumerate() {
        if !ch.is_ascii_alphabetic() {
            return Err(AddrError::UnexpectedChar { found: ch, at });
        }
        let digit = u32::from(ch.to_ascii_uppercase() as u8 - b'A') + 1;

        // Bail before the multiply can overflow, and before the sum can leave the grid. Checked
        // arithmetic alone would still let a 40,000-letter run spin for 40,000 iterations; this
        // stops at the third or fourth letter.
        value = match value
            .checked_mul(ALPHABET)
            .and_then(|v| v.checked_add(digit))
        {
            Some(v) if v <= MAX_COLUMN => v,
            _ => {
                return Err(AddrError::out_of_bounds(Component::Column, Found::Beyond));
            }
        };
    }
    Ok(value)
}

/// One component's anchoring and the text that follows it.
struct Marked<'a> {
    anchor: Anchor,
    rest: &'a str,
    /// How many characters were consumed, so a later error can report a position in the whole
    /// input rather than in the remainder.
    consumed: usize,
}

/// Split a leading `$` off, if there is one.
fn take_anchor(text: &str) -> Marked<'_> {
    match text.strip_prefix('$') {
        Some(rest) => Marked {
            anchor: Anchor::Absolute,
            rest,
            consumed: 1,
        },
        None => Marked {
            anchor: Anchor::Relative,
            rest: text,
            consumed: 0,
        },
    }
}

/// Split the leading run of ASCII letters off, returning it and the rest.
fn take_letters(text: &str) -> (&str, &str) {
    let end = text
        .char_indices()
        .find(|&(_, c)| !c.is_ascii_alphabetic())
        .map_or(text.len(), |(i, _)| i);
    text.split_at(end)
}

/// Split the leading run of ASCII digits off, returning it and the rest.
fn take_digits(text: &str) -> (&str, &str) {
    let end = text
        .char_indices()
        .find(|&(_, c)| !c.is_ascii_digit())
        .map_or(text.len(), |(i, _)| i);
    text.split_at(end)
}

/// Read a row number's digits.
fn row_from_digits(digits: &str, at: usize) -> Result<u32, AddrError> {
    if digits.is_empty() {
        return Err(AddrError::Truncated {
            expected: Component::Row,
        });
    }
    if digits.len() > 1 && digits.starts_with('0') {
        return Err(AddrError::LeadingZero { at });
    }
    if digits == "0" {
        return Err(AddrError::out_of_bounds(Component::Row, Found::Number(0)));
    }

    // Parsing rejects anything that does not fit in a u32; a longer run of digits is far outside
    // the grid either way, so both cases report the same thing.
    match digits.parse::<u32>() {
        Ok(row) if row <= MAX_ROW => Ok(row),
        Ok(row) => Err(AddrError::out_of_bounds(Component::Row, Found::Number(row))),
        Err(_) => Err(AddrError::out_of_bounds(Component::Row, Found::Beyond)),
    }
}

impl CellAddr {
    /// Parse A1 notation.
    ///
    /// Lowercase column letters are accepted and normalised, so `bc12` and `BC12` are the same
    /// address. Each `$` is independent, so all four anchor combinations parse.
    ///
    /// # Errors
    ///
    /// An [`AddrError`] naming what was wrong. The text must be exactly one address: leading or
    /// trailing characters, including whitespace, are reported rather than ignored, because an
    /// address that quietly accepts `A1 ` would accept `A1 B2` next.
    pub fn parse_a1(text: &str) -> Result<Self, AddrError> {
        if text.is_empty() {
            return Err(AddrError::EmptyText);
        }

        let column_mark = take_anchor(text);
        let (letters, after_letters) = take_letters(column_mark.rest);
        if letters.is_empty() {
            return match after_letters.chars().next() {
                Some(found) => Err(AddrError::UnexpectedChar {
                    found,
                    at: column_mark.consumed,
                }),
                None => Err(AddrError::Truncated {
                    expected: Component::Column,
                }),
            };
        }
        let column = column_from_letters(letters)?;

        let row_mark = take_anchor(after_letters);
        let row_at = column_mark.consumed + letters.chars().count() + row_mark.consumed;
        let (digits, leftover) = take_digits(row_mark.rest);
        let row = row_from_digits(digits, row_at)?;

        if let Some(found) = leftover.chars().next() {
            return Err(AddrError::UnexpectedChar {
                found,
                at: row_at + digits.len(),
            });
        }

        Self::anchored(row, column, row_mark.anchor, column_mark.anchor)
    }

    /// Write this address in A1 notation, with uppercase column letters and a `$` before each
    /// absolute component.
    ///
    /// Infallible: the address is already inside the grid, so its letters always exist.
    pub fn to_a1(self) -> String {
        let letters = column_letters(self.column()).unwrap_or_default();
        format!(
            "{}{letters}{}{}",
            self.column_anchor().prefix(),
            self.row_anchor().prefix(),
            self.row(),
        )
    }
}

impl core::fmt::Display for CellAddr {
    /// A1 notation, which is the canonical text for an address and the same in every locale.
    /// R1C1 is not here because it needs a base cell, which a formatter cannot supply.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.to_a1())
    }
}

impl core::str::FromStr for CellAddr {
    type Err = AddrError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse_a1(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parse and format again, which is the property the requirement states.
    fn round_trip(text: &str) -> String {
        match CellAddr::parse_a1(text) {
            Ok(address) => address.to_a1(),
            Err(e) => unreachable!("`{text}` must parse: {e}"),
        }
    }

    #[test]
    fn the_listed_addresses_round_trip_to_identical_text() {
        for text in [
            "A1",
            "Z1",
            "AA1",
            "AZ1",
            "BA1",
            "XFD1048576",
            "$A1",
            "A$1",
            "$A$1",
        ] {
            assert_eq!(round_trip(text), text, "`{text}` must survive a round trip");
        }
    }

    #[test]
    fn lowercase_columns_are_accepted_and_normalised() {
        assert_eq!(round_trip("bc12"), "BC12");
        assert_eq!(
            round_trip("$bc$12"),
            "$BC$12",
            "normalising keeps the anchors"
        );
        assert_eq!(
            CellAddr::parse_a1("bc12"),
            CellAddr::parse_a1("BC12"),
            "case is not part of an address's identity",
        );
    }

    #[test]
    fn anchoring_is_part_of_identity_but_not_of_location() {
        let relative = CellAddr::parse_a1("A1").expect("A1");
        let absolute = CellAddr::parse_a1("$A$1").expect("$A$1");

        assert_ne!(relative, absolute, "A1 and $A$1 are not the same address");
        assert!(
            relative.is_same_cell(absolute),
            "they resolve to the same cell",
        );
        assert_eq!(relative.row(), absolute.row());
        assert_eq!(relative.column(), absolute.column());
    }

    #[test]
    fn each_dollar_is_independent() {
        let cases = [
            ("A1", Anchor::Relative, Anchor::Relative),
            ("$A1", Anchor::Relative, Anchor::Absolute),
            ("A$1", Anchor::Absolute, Anchor::Relative),
            ("$A$1", Anchor::Absolute, Anchor::Absolute),
        ];
        for (text, row_anchor, column_anchor) in cases {
            let address = CellAddr::parse_a1(text).unwrap_or_else(|e| {
                unreachable!("`{text}` must parse: {e}");
            });
            assert_eq!(address.row_anchor(), row_anchor, "{text}");
            assert_eq!(address.column_anchor(), column_anchor, "{text}");
        }
    }

    #[test]
    fn the_column_alphabet_is_bijective_base_26() {
        let cases = [
            (1, "A"),
            (26, "Z"),
            (27, "AA"),
            (52, "AZ"),
            (53, "BA"),
            (702, "ZZ"),
            (703, "AAA"),
            (16_384, "XFD"),
        ];
        for (number, letters) in cases {
            assert_eq!(
                column_letters(number).as_deref(),
                Ok(letters),
                "column {number}",
            );
            assert_eq!(column_from_letters(letters), Ok(number), "`{letters}`");
        }
    }

    #[test]
    fn every_column_in_the_grid_round_trips_through_its_letters() {
        for column in 1..=MAX_COLUMN {
            let letters = match column_letters(column) {
                Ok(letters) => letters,
                Err(e) => unreachable!("column {column} must have letters: {e}"),
            };
            assert_eq!(
                column_from_letters(&letters),
                Ok(column),
                "`{letters}` must read back as {column}",
            );
        }
    }

    #[test]
    fn the_column_after_the_last_is_rejected_naming_the_column() {
        let error = column_from_letters("XFE").expect_err("XFE is past the last column");
        assert!(
            matches!(
                error,
                AddrError::OutOfBounds {
                    component: Component::Column,
                    ..
                }
            ),
            "{error:?}",
        );
        assert!(error.to_string().contains("column"), "{error}");
    }

    #[test]
    fn an_enormous_column_run_is_rejected_without_overflowing() {
        // Checked arithmetic alone would iterate 40,000 times; bailing at the grid edge stops
        // after a handful of letters. Either way the requirement is that it reports, not panics.
        for length in [5usize, 100, 40_000] {
            let letters = "A".repeat(length);
            assert_eq!(
                column_from_letters(&letters),
                Err(AddrError::out_of_bounds(Component::Column, Found::Beyond)),
                "a {length}-letter run must be reported as outside the grid",
            );
        }
    }

    #[test]
    fn a_row_past_the_last_is_rejected_naming_the_row() {
        let error = CellAddr::parse_a1("A1048577").expect_err("one past the last row");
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
    }

    #[test]
    fn an_enormous_row_number_is_rejected_without_overflowing() {
        for digits in ["99999999999", &"9".repeat(40_000)] {
            let error =
                CellAddr::parse_a1(&format!("A{digits}")).expect_err("far past the last row");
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
    }

    #[test]
    fn row_zero_is_rejected() {
        assert!(
            matches!(
                CellAddr::parse_a1("A0"),
                Err(AddrError::OutOfBounds {
                    component: Component::Row,
                    found: Found::Number(0),
                    ..
                })
            ),
            "rows are numbered from 1",
        );
    }

    #[test]
    fn a_leading_zero_is_rejected_because_it_could_not_round_trip() {
        let error = CellAddr::parse_a1("A01").expect_err("A01 would format back as A1");
        assert!(matches!(error, AddrError::LeadingZero { .. }), "{error:?}");
    }

    #[test]
    fn text_that_holds_no_address_is_rejected_with_what_was_found() {
        /// Named so the array of cases below stays readable.
        type Expectation = fn(&AddrError) -> bool;

        let cases: [(&str, Expectation); 7] = [
            ("", |e| matches!(e, AddrError::EmptyText)),
            ("$", |e| {
                matches!(
                    e,
                    AddrError::Truncated {
                        expected: Component::Column
                    }
                )
            }),
            ("A", |e| {
                matches!(
                    e,
                    AddrError::Truncated {
                        expected: Component::Row
                    }
                )
            }),
            ("$A$", |e| {
                matches!(
                    e,
                    AddrError::Truncated {
                        expected: Component::Row
                    }
                )
            }),
            ("1", |e| {
                matches!(e, AddrError::UnexpectedChar { found: '1', .. })
            }),
            ("!A1", |e| {
                matches!(e, AddrError::UnexpectedChar { found: '!', .. })
            }),
            ("A1B", |e| {
                matches!(e, AddrError::UnexpectedChar { found: 'B', .. })
            }),
        ];
        for (text, matches_expected) in cases {
            let error = CellAddr::parse_a1(text)
                .map(|a| a.to_a1())
                .err()
                .unwrap_or_else(|| unreachable!("`{text}` must not parse"));
            assert!(matches_expected(&error), "`{text}` gave {error:?}");
        }
    }

    #[test]
    fn surrounding_whitespace_is_reported_rather_than_trimmed() {
        for text in [" A1", "A1 ", "A 1", "\tA1"] {
            assert!(
                CellAddr::parse_a1(text).is_err(),
                "`{text}` must not quietly parse; accepting it would accept `A1 B2` next",
            );
        }
    }

    #[test]
    fn hostile_input_returns_an_error_and_never_panics() {
        let long_mixed = format!("{}{}", "$A".repeat(1_000), "1");
        let cases: Vec<String> = vec![
            String::new(),
            "$".to_owned(),
            "$$".to_owned(),
            "$$A$$1".to_owned(),
            "A1:B2".to_owned(),
            "A1!".to_owned(),
            "Sheet1!A1".to_owned(),
            "A\u{0}1".to_owned(),
            "\u{0}".to_owned(),
            "Ă1".to_owned(),
            "A１".to_owned(),
            "-A1".to_owned(),
            "+A1".to_owned(),
            "A-1".to_owned(),
            "A1.5".to_owned(),
            "R1C1".to_owned(),
            "A".repeat(40_000),
            "1".repeat(40_000),
            "$".repeat(10_000),
            long_mixed,
        ];
        for text in cases {
            // The assertion is simply that this returns. A panic fails the test by aborting it.
            let outcome = CellAddr::parse_a1(&text);
            assert!(
                outcome.is_err(),
                "`{}` must be rejected, got {outcome:?}",
                text.chars().take(24).collect::<String>(),
            );
        }
    }

    #[test]
    fn r1c1_text_is_not_mistaken_for_an_a1_address() {
        // `R1C1` is letters then digits then letters then digits, so a careless parser could
        // read `R1` and stop. It must not.
        assert!(CellAddr::parse_a1("R1C1").is_err());
        assert!(CellAddr::parse_a1("R[-1]C[2]").is_err());
    }

    #[test]
    fn display_and_from_str_agree_with_the_inherent_methods() {
        let address: CellAddr = "$BC$12".parse().expect("$BC$12");
        assert_eq!(address.to_string(), "$BC$12");
        assert_eq!(address.to_string(), address.to_a1());
    }

    #[test]
    fn the_last_cell_round_trips() {
        let last = CellAddr::parse_a1("XFD1048576").expect("the last cell");
        assert_eq!(last.row(), MAX_ROW);
        assert_eq!(last.column(), MAX_COLUMN);
        assert_eq!(last.to_a1(), "XFD1048576");
    }
}
