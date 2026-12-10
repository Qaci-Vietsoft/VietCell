//! Sheet-qualified references: `Sheet1!A1`, `'Báo cáo tháng 1'!A1:C9`, `'Q1''24'!B7`,
//! `Sheet1:Sheet3!A1`.
//!
//! Two properties of the reserved-character set decide the whole design here.
//!
//! `:` **is** reserved in a sheet name, so a quoted sheet part can be split on `:` with no
//! ambiguity: `'Tháng 1:Tháng 3'` is unmistakably two names. That is why a sheet span is written
//! inside one pair of quotes rather than quoting each name separately.
//!
//! `!` is **not** reserved, so `My!Sheet` is a legal sheet name. Splitting a reference on `!`
//! would therefore be ambiguous — which is why a name containing `!` must be quoted, and why an
//! unquoted sheet part is read only up to its first `!`.
//!
//! An apostrophe is legal inside a name too. On output it is doubled, which is what lets the
//! closing quote be found: a single `'` ends the name, a doubled `''` is one apostrophe in it.

use super::{AddrError, CellAddr, RangeAddr, SheetName, SheetRef, a1::column_from_letters};

/// A reference as written: a range, and the sheet or sheets it belongs to if any were named.
///
/// An unqualified reference means "on the active sheet", but *which* sheet is active is not this
/// type's business — it is the resolution context's. [`Reference::resolve`] is where the two
/// meet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    sheets: Option<SheetRef>,
    range: RangeAddr,
}

/// A reference that names its sheet, whether it was written that way or resolved against the
/// active sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedReference {
    sheets: SheetRef,
    range: RangeAddr,
}

impl ResolvedReference {
    /// The sheet or sheets.
    pub fn sheets(&self) -> &SheetRef {
        &self.sheets
    }

    /// The range.
    pub fn range(&self) -> RangeAddr {
        self.range
    }

    /// Write this reference, quoting the sheet part if it needs it.
    pub fn to_text(&self) -> String {
        format!("{}!{}", write_sheets(&self.sheets), self.range.to_a1())
    }
}

impl core::fmt::Display for ResolvedReference {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.to_text())
    }
}

impl Reference {
    /// A reference to a range on an unnamed sheet, meaning the active one.
    pub const fn local(range: RangeAddr) -> Self {
        Self {
            sheets: None,
            range,
        }
    }

    /// A reference to a range on named sheets.
    pub const fn qualified(sheets: SheetRef, range: RangeAddr) -> Self {
        Self {
            sheets: Some(sheets),
            range,
        }
    }

    /// The sheets named, if any were.
    pub fn sheets(&self) -> Option<&SheetRef> {
        self.sheets.as_ref()
    }

    /// The range.
    pub fn range(&self) -> RangeAddr {
        self.range
    }

    /// Whether a sheet was named.
    pub fn is_qualified(&self) -> bool {
        self.sheets.is_some()
    }

    /// Fill in the sheet from the resolution context when the reference did not name one.
    ///
    /// A reference that already names its sheets keeps them: the active sheet is a default, never
    /// an override.
    pub fn resolve(&self, active: &SheetName) -> ResolvedReference {
        ResolvedReference {
            sheets: self
                .sheets
                .clone()
                .unwrap_or_else(|| SheetRef::one(active.clone())),
            range: self.range,
        }
    }

    /// Parse a reference, with or without a sheet part.
    ///
    /// # Errors
    ///
    /// An [`AddrError`] naming what was wrong, including every reason a sheet name can be
    /// rejected.
    pub fn parse(text: &str) -> Result<Self, AddrError> {
        if text.is_empty() {
            return Err(AddrError::EmptyText);
        }

        let Some((sheet_part, range_part)) = split_sheet_part(text)? else {
            return Ok(Self::local(RangeAddr::parse_a1(text)?));
        };

        let sheets = parse_sheets(&sheet_part)?;
        let range = RangeAddr::parse_a1(range_part)?;
        Ok(Self::qualified(sheets, range))
    }

    /// Write this reference. An unqualified one is written without a sheet part.
    pub fn to_text(&self) -> String {
        match &self.sheets {
            None => self.range.to_a1(),
            Some(sheets) => format!("{}!{}", write_sheets(sheets), self.range.to_a1()),
        }
    }
}

impl core::fmt::Display for Reference {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.to_text())
    }
}

impl core::str::FromStr for Reference {
    type Err = AddrError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}

/// Split a reference into its sheet part, unquoted and unescaped, and the range text after `!`.
///
/// Returns `None` when there is no sheet part at all.
fn split_sheet_part(text: &str) -> Result<Option<(String, &str)>, AddrError> {
    if text.starts_with('\'') {
        let (name, after) = take_quoted(text)?;
        return match after.strip_prefix('!') {
            Some(range) => Ok(Some((name, range))),
            None => Err(AddrError::MissingSheetSeparator),
        };
    }

    match text.find('!') {
        None => Ok(None),
        Some(at) => {
            let name = text.get(..at).unwrap_or("").to_owned();
            let range = text.get(at + 1..).unwrap_or("");
            Ok(Some((name, range)))
        }
    }
}

/// Read a quoted sheet part, turning each doubled apostrophe back into one.
fn take_quoted(text: &str) -> Result<(String, &str), AddrError> {
    let mut out = String::new();
    let mut chars = text.char_indices();

    // The opening quote, already known to be there.
    chars.next();

    while let Some((at, ch)) = chars.next() {
        if ch != '\'' {
            out.push(ch);
            continue;
        }
        // An apostrophe: doubled means one literal apostrophe, single means the name ends.
        match text.get(at + 1..).and_then(|rest| rest.chars().next()) {
            Some('\'') => {
                out.push('\'');
                chars.next();
            }
            _ => {
                let after = text.get(at + 1..).unwrap_or("");
                return Ok((out, after));
            }
        }
    }
    Err(AddrError::UnterminatedQuote)
}

/// Read one or two sheet names from an unescaped sheet part.
///
/// Splitting on `:` is safe because `:` is reserved in a sheet name, so it can only be the span
/// separator.
fn parse_sheets(part: &str) -> Result<SheetRef, AddrError> {
    match part.split_once(':') {
        None => Ok(SheetRef::one(SheetName::new(part)?)),
        Some((first, last)) => Ok(SheetRef::span(
            SheetName::new(first)?,
            SheetName::new(last)?,
        )),
    }
}

/// Write a sheet part, quoting it if any of its names needs quoting.
///
/// The quotes wrap the whole part, span included, because that is the only place they can go: a
/// name cannot contain `:`, so `'A:B'` is two names, while `'A':'B'` would put a reserved
/// character inside a quoted name.
fn write_sheets(sheets: &SheetRef) -> String {
    let names: Vec<&SheetName> = match sheets.last() {
        None => vec![sheets.first()],
        Some(last) => vec![sheets.first(), last],
    };

    let plain: Vec<&str> = names.iter().map(|n| n.as_str()).collect();
    if names.iter().all(|n| is_plain(n.as_str())) {
        return plain.join(":");
    }

    let escaped: Vec<String> = plain.iter().map(|n| n.replace('\'', "''")).collect();
    format!("'{}'", escaped.join(":"))
}

/// Whether a sheet name can be written without quotes.
///
/// Conservative on purpose: anything that is not plainly an identifier gets quoted, because a
/// missing pair of quotes turns a valid reference into a different one, while an unnecessary
/// pair only costs two characters.
fn is_plain(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }

    // A leading digit or period would read as the start of a number.
    let starts_badly = name
        .chars()
        .next()
        .is_none_or(|c| c.is_ascii_digit() || c == '.');
    if starts_badly {
        return false;
    }

    // Letters, digits, underscore and period only. A space, an apostrophe, a `!` or anything
    // else needs quoting. Vietnamese letters are letters, so `Báocáo` stays unquoted.
    if !name
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '.')
    {
        return false;
    }

    // A name that reads as an address would make the reference ambiguous to a person even though
    // the `!` keeps it unambiguous to a parser.
    !reads_as_address(name)
}

/// Whether a name would read as a cell address, a bare column or a bare row.
fn reads_as_address(name: &str) -> bool {
    if CellAddr::parse_a1(name).is_ok() {
        return true;
    }
    if name.chars().all(|c| c.is_ascii_digit()) {
        return true;
    }
    name.chars().all(|c| c.is_ascii_alphabetic()) && column_from_letters(name).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(text: &str) -> Reference {
        match Reference::parse(text) {
            Ok(reference) => reference,
            Err(e) => unreachable!("`{text}` must parse: {e}"),
        }
    }

    fn sheet(name: &str) -> SheetName {
        match SheetName::new(name) {
            Ok(name) => name,
            Err(e) => unreachable!("`{name}` must be a valid sheet name: {e}"),
        }
    }

    #[test]
    fn a_vietnamese_sheet_name_round_trips_byte_identically() {
        let text = "'Báo cáo tháng 1'!A1";
        let parsed = reference(text);
        assert_eq!(parsed.to_text(), text, "the diacritics must be unchanged");
        assert_eq!(
            parsed.sheets().map(|s| s.first().as_str()),
            Some("Báo cáo tháng 1"),
        );
        assert_eq!(
            parsed.to_text().as_bytes(),
            text.as_bytes(),
            "byte-identical, not merely equal after some normalisation",
        );
    }

    #[test]
    fn an_embedded_apostrophe_is_doubled_on_output_and_reparses() {
        let name = sheet("Q1'24");
        let range = RangeAddr::single(match CellAddr::parse_a1("A1") {
            Ok(cell) => cell,
            Err(e) => unreachable!("A1 must parse: {e}"),
        });
        let written = Reference::qualified(SheetRef::one(name), range).to_text();

        assert_eq!(written, "'Q1''24'!A1");
        let reparsed = reference(&written);
        assert_eq!(
            reparsed.sheets().map(|s| s.first().as_str()),
            Some("Q1'24"),
            "the doubled apostrophe must come back as one",
        );
        assert_eq!(reparsed.to_text(), written, "and write the same way again");
    }

    #[test]
    fn an_unqualified_reference_resolves_against_the_active_sheet() {
        let local = reference("A1");
        assert!(!local.is_qualified());
        assert_eq!(local.sheets(), None);

        let active = sheet("Tháng 1");
        let resolved = local.resolve(&active);
        assert_eq!(resolved.sheets().first().as_str(), "Tháng 1");
        assert_eq!(resolved.to_text(), "'Tháng 1'!A1");
    }

    #[test]
    fn the_active_sheet_is_a_default_not_an_override() {
        let qualified = reference("Sheet2!A1");
        let resolved = qualified.resolve(&sheet("Sheet1"));
        assert_eq!(
            resolved.sheets().first().as_str(),
            "Sheet2",
            "a reference that names its sheet keeps it",
        );
    }

    #[test]
    fn a_plain_name_is_written_without_quotes() {
        for text in ["Sheet1!A1", "Baocao!A1:C9", "du_lieu.2026!B7", "Báocáo!A1"] {
            assert_eq!(
                reference(text).to_text(),
                text,
                "`{text}` needs no quotes and must not gain any",
            );
        }
    }

    #[test]
    fn a_name_that_needs_quoting_gets_it() {
        let cases = [
            ("Báo cáo", "'Báo cáo'!A1", "a space"),
            ("Q1'24", "'Q1''24'!A1", "an apostrophe"),
            ("My!Sheet", "'My!Sheet'!A1", "an exclamation mark"),
            ("2026", "'2026'!A1", "all digits would read as a row"),
            ("A1", "'A1'!A1", "it would read as a cell address"),
            ("B", "'B'!A1", "it would read as a column"),
            ("1st", "'1st'!A1", "a leading digit"),
            ("a-b", "'a-b'!A1", "a hyphen"),
        ];
        for (name, expected, why) in cases {
            let range = RangeAddr::single(match CellAddr::parse_a1("A1") {
                Ok(cell) => cell,
                Err(e) => unreachable!("A1 must parse: {e}"),
            });
            let written = Reference::qualified(SheetRef::one(sheet(name)), range).to_text();
            assert_eq!(written, expected, "`{name}` needs quoting: {why}");
            assert_eq!(
                reference(&written).sheets().map(|s| s.first().as_str()),
                Some(name),
                "and must come back as `{name}`",
            );
        }
    }

    #[test]
    fn a_sheet_span_is_quoted_as_one_part_not_two() {
        let span = SheetRef::span(sheet("Tháng 1"), sheet("Tháng 3"));
        let range = RangeAddr::single(match CellAddr::parse_a1("A1") {
            Ok(cell) => cell,
            Err(e) => unreachable!("A1 must parse: {e}"),
        });
        let written = Reference::qualified(span, range).to_text();

        assert_eq!(
            written, "'Tháng 1:Tháng 3'!A1",
            "the quotes wrap the whole span; a name cannot contain `:` so this is unambiguous",
        );
        let reparsed = reference(&written);
        let sheets = reparsed
            .sheets()
            .unwrap_or_else(|| unreachable!("the span must survive"));
        assert!(sheets.is_span());
        assert_eq!(sheets.first().as_str(), "Tháng 1");
        assert_eq!(sheets.last().map(SheetName::as_str), Some("Tháng 3"));
    }

    #[test]
    fn a_colon_inside_a_quoted_part_is_the_span_separator_not_a_name_character() {
        // `'Sheet:1'` is two sheets, not one sheet called `Sheet:1`. It cannot be the latter:
        // `:` is reserved, so no sheet can be named that.
        let parsed = reference("'Sheet:1'!A1");
        let sheets = parsed
            .sheets()
            .unwrap_or_else(|| unreachable!("a sheet part was written"));
        assert!(sheets.is_span());
        assert_eq!(sheets.first().as_str(), "Sheet");
        assert_eq!(sheets.last().map(SheetName::as_str), Some("1"));
        assert_eq!(
            parsed.to_text(),
            "'Sheet:1'!A1",
            "`1` needs quoting on its own, so the whole part stays quoted",
        );
    }

    #[test]
    fn a_plain_sheet_span_needs_no_quotes() {
        let text = "Sheet1:Sheet3!A1";
        let parsed = reference(text);
        assert_eq!(parsed.to_text(), text);
        assert!(parsed.sheets().map(SheetRef::is_span).unwrap_or(false),);
    }

    #[test]
    fn a_span_where_one_name_needs_quoting_quotes_the_whole_part() {
        let span = SheetRef::span(sheet("Sheet1"), sheet("Báo cáo"));
        let range = RangeAddr::single(match CellAddr::parse_a1("A1") {
            Ok(cell) => cell,
            Err(e) => unreachable!("A1 must parse: {e}"),
        });
        assert_eq!(
            Reference::qualified(span, range).to_text(),
            "'Sheet1:Báo cáo'!A1",
            "quoting is a property of the part, not of each name",
        );
    }

    #[test]
    fn ranges_and_spans_round_trip_together() {
        for text in [
            "Sheet1!A1:C9",
            "'Báo cáo'!$B$2:$D$4",
            "Sheet1!B:D",
            "'Báo cáo tháng 1'!3:7",
            "Sheet1:Sheet3!A1:C9",
            "'Q1''24'!XFD1048576",
        ] {
            assert_eq!(reference(text).to_text(), text, "`{text}` must round-trip");
        }
    }

    #[test]
    fn a_rejected_sheet_name_is_reported_with_its_reason() {
        /// Named so the array of cases below stays readable.
        type Expectation = fn(&AddrError) -> bool;

        let cases: [(&str, Expectation); 4] = [
            ("'!A1", |e| matches!(e, AddrError::UnterminatedQuote)),
            ("!A1", |e| matches!(e, AddrError::SheetNameEmpty)),
            ("Sheet/1!A1", |e| {
                matches!(e, AddrError::SheetNameReservedChar { found: '/' })
            }),
            ("'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa'!A1", |e| {
                matches!(e, AddrError::SheetNameTooLong { characters: 32, .. })
            }),
        ];
        for (text, matches_expected) in cases {
            let error = Reference::parse(text)
                .err()
                .unwrap_or_else(|| unreachable!("`{text}` must not parse"));
            assert!(matches_expected(&error), "`{text}` gave {error:?}");
        }
    }

    #[test]
    fn a_quoted_name_with_no_separator_after_it_is_reported() {
        let error = Reference::parse("'Sheet1'A1")
            .err()
            .unwrap_or_else(|| unreachable!("there is no `!`"));
        assert!(
            matches!(error, AddrError::MissingSheetSeparator),
            "{error:?}"
        );
    }

    #[test]
    fn hostile_input_returns_an_error_and_never_panics() {
        let cases: Vec<String> = vec![
            String::new(),
            "!".to_owned(),
            "!!".to_owned(),
            "'".to_owned(),
            "''".to_owned(),
            "'''".to_owned(),
            "'!".to_owned(),
            "Sheet1!".to_owned(),
            "Sheet1!!A1".to_owned(),
            "Sheet1!A1!B2".to_owned(),
            "'Sheet1'!".to_owned(),
            "'Sheet1:'!A1".to_owned(),
            "':Sheet1'!A1".to_owned(),
            "'Sheet1::Sheet2'!A1".to_owned(),
            "Sheet1\u{0}!A1".to_owned(),
            "'\u{0}'!A1".to_owned(),
            format!("{}!A1", "a".repeat(40_000)),
            format!("'{}'!A1", "'".repeat(10_000)),
            "'".repeat(10_000),
            format!("{}!A1", "!".repeat(1_000)),
        ];
        for text in cases {
            let outcome = Reference::parse(&text);
            assert!(
                outcome.is_err(),
                "`{}` must be rejected, got {outcome:?}",
                text.chars().take(24).collect::<String>(),
            );
        }
    }

    #[test]
    fn display_and_from_str_agree_with_the_inherent_methods() {
        let parsed: Reference = "'Báo cáo'!A1:C9".parse().expect("a valid reference");
        assert_eq!(parsed.to_string(), "'Báo cáo'!A1:C9");
        assert_eq!(parsed.to_string(), parsed.to_text());
    }
}
