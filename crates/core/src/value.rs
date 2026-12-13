//! What a cell can hold, and what can go wrong in it.
//!
//! There are five kinds and **no date kind**. A date or a time is a number carrying a date
//! number format, which is why arithmetic on dates needs no special case: adding 1 to a date
//! adds a day because adding 1 to a number adds 1.
//!
//! Numbers are IEEE-754 binary64. That is a deliberate interchange choice, not an oversight, and
//! it has a consequence worth stating plainly: **a double carries about 15 significant decimal
//! digits**, so VietCell rounds what it displays rather than claiming exact decimal arithmetic.
//! One third is stored as the nearest double to one third, not as a third.
//!
//! A non-finite double never lives in a cell. [`Value::number`] turns an infinity or a NaN into
//! [`CellError::InvalidNumber`], which is what that error member is for. That keeps `NaN` out of
//! comparison, where it would make a value unequal to itself.
//!
//! # Error text is interchange, not language
//!
//! The ten error members each have one textual form, and it is the same in every locale —
//! vi-VN included — because that text is part of the file and formula interchange contract. A
//! Vietnamese user sees `#DIV/0!` in the cell. What *is* translated is the explanation of why,
//! which belongs to a layer that has the translation system; this one is layer 0 and cannot
//! reach it.
//!
//! [`CellError::interchange_text`] is the single function that produces that text. It is an
//! exhaustive match, so adding a member without giving it a text does not compile, and
//! [`CellError::ALL`] is the only other place a member is named — guarded by a test on its
//! length, so adding a member without adding it there does not pass.

pub mod propagate;
use serde::{Deserialize, Serialize};

/// Something a cell's value cannot be, as a value in its own right.
///
/// Exactly ten members. The set is closed: a file declaring an error outside it does not get a
/// new member invented for it, because a member is something formulas can test for and
/// interchange can carry, and inventing one would mean neither is true of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CellError {
    /// A divisor was zero.
    DivisionByZero,
    /// A value was of the wrong kind for the operation. Also the fallback for an unrecognised
    /// error text on import.
    WrongType,
    /// A reference no longer points at anything, usually because its target was deleted.
    BrokenReference,
    /// A name in a formula resolves to nothing.
    UnknownName,
    /// A number was outside what the operation can compute.
    InvalidNumber,
    /// A lookup found nothing, or a value is genuinely not available.
    NotAvailable,
    /// Two ranges were intersected and share no cell.
    EmptyIntersection,
    /// A result needed more room than it had, and something is in the way.
    BlockedSpill,
    /// A formula cannot be computed as written, though nothing about it is malformed.
    Uncomputable,
    /// A value is still being fetched.
    StillLoading,
}

impl CellError {
    /// Every member, in the order the specification lists them.
    ///
    /// The reverse lookup in [`CellError::read_interchange_text`] iterates this, so a member
    /// missing here could not be read back from a file. A test pins the length at ten, which is
    /// what makes adding a member without adding it here fail rather than silently half-work.
    pub const ALL: [Self; 10] = [
        Self::DivisionByZero,
        Self::WrongType,
        Self::BrokenReference,
        Self::UnknownName,
        Self::InvalidNumber,
        Self::NotAvailable,
        Self::EmptyIntersection,
        Self::BlockedSpill,
        Self::Uncomputable,
        Self::StillLoading,
    ];

    /// This member's interchange text.
    ///
    /// The same in every locale. There is no locale parameter and no global to consult, so being
    /// locale-independent is a property of the signature rather than a rule to remember.
    pub const fn interchange_text(self) -> &'static str {
        match self {
            Self::DivisionByZero => "#DIV/0!",
            Self::WrongType => "#VALUE!",
            Self::BrokenReference => "#REF!",
            Self::UnknownName => "#NAME?",
            Self::InvalidNumber => "#NUM!",
            Self::NotAvailable => "#N/A",
            Self::EmptyIntersection => "#NULL!",
            Self::BlockedSpill => "#SPILL!",
            Self::Uncomputable => "#CALC!",
            Self::StillLoading => "#GETTING_DATA",
        }
    }

    /// A stable identifier for the member, for logs and automation results that want a name
    /// rather than the interchange text. Not user-facing: a caller showing this to a person
    /// translates an explanation instead.
    pub const fn id(self) -> &'static str {
        match self {
            Self::DivisionByZero => "division-by-zero",
            Self::WrongType => "wrong-type",
            Self::BrokenReference => "broken-reference",
            Self::UnknownName => "unknown-name",
            Self::InvalidNumber => "invalid-number",
            Self::NotAvailable => "not-available",
            Self::EmptyIntersection => "empty-intersection",
            Self::BlockedSpill => "blocked-spill",
            Self::Uncomputable => "uncomputable",
            Self::StillLoading => "still-loading",
        }
    }

    /// Read an interchange text back into a member.
    ///
    /// Never fails, and never invents a member. Text outside the set yields
    /// [`ErrorTextReading::Unrecognised`], which carries both the fallback to store and the text
    /// to quote in the warning.
    pub fn read_interchange_text(text: &str) -> ErrorTextReading {
        match Self::ALL
            .into_iter()
            .find(|member| member.interchange_text() == text)
        {
            Some(member) => ErrorTextReading::Known(member),
            None => ErrorTextReading::Unrecognised {
                fallback: Self::WrongType,
                found: text.to_owned(),
            },
        }
    }
}

impl core::fmt::Display for CellError {
    /// The interchange text, which is what a cell shows in every locale.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.interchange_text())
    }
}

/// What reading an error's interchange text produced.
///
/// An enum rather than a struct with an optional warning, so a caller cannot read the error and
/// drop the warning by not looking at a field. Matching is the only way to get the value out,
/// and the unrecognised arm is impossible to match without seeing what it carries.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub enum ErrorTextReading {
    /// The text named a member of the set.
    Known(CellError),
    /// The text is not in the set.
    ///
    /// `fallback` is what to store — [`CellError::WrongType`] — and `found` is the text to name
    /// in the warning. The caller adds which cell it was in, which this layer does not know.
    Unrecognised { fallback: CellError, found: String },
}

impl ErrorTextReading {
    /// The member to store, recognised or not.
    pub const fn error(&self) -> CellError {
        match self {
            Self::Known(error) => *error,
            Self::Unrecognised { fallback, .. } => *fallback,
        }
    }

    /// The text that was not recognised, when it was not.
    pub fn unrecognised(&self) -> Option<&str> {
        match self {
            Self::Known(_) => None,
            Self::Unrecognised { found, .. } => Some(found),
        }
    }
}

/// Which kind a value is, without its contents.
///
/// Ordered as the specification orders values across kinds: blank-equivalent, then numbers, then
/// text, then logicals. Errors are last because they do not sort against the others — an
/// operation that reads one propagates it instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Blank,
    Number,
    Text,
    Logical,
    Error,
}

/// What a cell holds.
///
/// `Number` holds a finite double. [`Value::number`] is the way to build one, and it maps a
/// non-finite double to [`CellError::InvalidNumber`]; the variant is public so matching works,
/// but nothing in VietCell constructs it directly with a value it has not checked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Value {
    /// Nothing has been entered. Distinct from the empty string: a blankness test must tell them
    /// apart, and arithmetic treats blank as zero while text would be a wrong-type error.
    Blank,
    /// A number. A date or a time is one of these with a date number format.
    Number(f64),
    /// Text, exactly as entered.
    Text(String),
    /// A logical. Its text form is the untranslated interchange literal.
    Logical(bool),
    /// An error, as a value.
    Error(CellError),
}

/// How many significant decimal digits a binary64 double carries, which is the precision limit
/// VietCell states rather than hides.
pub const SIGNIFICANT_DECIMAL_DIGITS: u32 = 15;

/// The interchange literal for logical true. Not translated: a formula result must not change
/// meaning with the interface language.
pub const TRUE_LITERAL: &str = "TRUE";

/// The interchange literal for logical false.
pub const FALSE_LITERAL: &str = "FALSE";

impl Value {
    /// A number, or [`CellError::InvalidNumber`] when the double is not finite.
    ///
    /// Infinities and NaNs are results an operation can produce but a cell cannot hold. Mapping
    /// them here means `NaN` never reaches comparison, where it would make a value unequal to
    /// itself and make sorting intransitive.
    pub fn number(n: f64) -> Self {
        if n.is_finite() {
            Self::Number(n)
        } else {
            Self::Error(CellError::InvalidNumber)
        }
    }

    /// Text.
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(text.into())
    }

    /// Which kind this is.
    pub const fn kind(&self) -> Kind {
        match self {
            Self::Blank => Kind::Blank,
            Self::Number(_) => Kind::Number,
            Self::Text(_) => Kind::Text,
            Self::Logical(_) => Kind::Logical,
            Self::Error(_) => Kind::Error,
        }
    }

    /// Whether nothing has been entered. The empty string is **not** blank.
    pub const fn is_blank(&self) -> bool {
        matches!(self, Self::Blank)
    }

    /// Whether this is an error, and which.
    pub const fn as_error(&self) -> Option<CellError> {
        match self {
            Self::Error(error) => Some(*error),
            _ => None,
        }
    }

    /// Whether this is an error of any member.
    pub const fn is_error(&self) -> bool {
        matches!(self, Self::Error(_))
    }

    /// The number this holds, if it holds one. No coercion: a logical or numeric text returns
    /// `None` here, because converting them is a locale-dependent decision made elsewhere.
    pub const fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            _ => None,
        }
    }

    /// The text this holds, if it holds text. No coercion, for the same reason.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The logical this holds, if it holds one.
    pub const fn as_logical(&self) -> Option<bool> {
        match self {
            Self::Logical(b) => Some(*b),
            _ => None,
        }
    }
}

impl From<CellError> for Value {
    fn from(error: CellError) -> Self {
        Self::Error(error)
    }
}

impl From<bool> for Value {
    fn from(logical: bool) -> Self {
        Self::Logical(logical)
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<f64> for Value {
    /// Goes through [`Value::number`], so a non-finite double becomes the invalid-number error
    /// rather than entering a cell.
    fn from(n: f64) -> Self {
        Self::number(n)
    }
}

/// Tests that keep `docs/value-model.md` honest about the error set.
///
/// The document is where a reader learns what the errors are, so a member missing from it, or a
/// row in it naming a member that does not exist, is a defect rather than a documentation lapse.
/// Both directions are checked.
#[cfg(test)]
mod value_model_doc {
    use super::*;

    const DOC: &str = include_str!("../../../docs/value-model.md");

    /// The error table's rows, as `(interchange text, identifier)`.
    ///
    /// A row is a markdown table line whose first cell is wrapped in backticks and starts with
    /// `#`, which is what the interchange texts look like and what nothing else in the document
    /// does.
    fn rows() -> Vec<(String, String)> {
        let mut found = Vec::new();
        for line in DOC.lines() {
            let trimmed = line.trim();
            if !trimmed.starts_with('|') {
                continue;
            }
            let cells: Vec<&str> = trimmed.trim_matches('|').split('|').collect();
            let Some(first) = cells.first().map(|c| c.trim()) else {
                continue;
            };
            let Some(text) = first.strip_prefix('`').and_then(|c| c.strip_suffix('`')) else {
                continue;
            };
            if !text.starts_with('#') {
                continue;
            }
            let id = cells
                .get(1)
                .map(|c| c.trim().trim_matches('`').to_owned())
                .unwrap_or_default();
            found.push((text.to_owned(), id));
        }
        found
    }

    #[test]
    fn the_document_lists_every_member_exactly_once() {
        let rows = rows();
        assert_eq!(
            rows.len(),
            CellError::ALL.len(),
            "the document lists {} members and the set has {}: {rows:?}",
            rows.len(),
            CellError::ALL.len(),
        );
    }

    #[test]
    fn every_documented_text_and_identifier_belongs_to_a_member() {
        for (text, id) in rows() {
            let member = CellError::ALL
                .into_iter()
                .find(|m| m.interchange_text() == text)
                .unwrap_or_else(|| {
                    unreachable!("the document names `{text}`, which is not in the error set")
                });
            assert_eq!(
                member.id(),
                id,
                "the document pairs `{text}` with `{id}`, but its identifier is `{}`",
                member.id(),
            );
        }
    }

    #[test]
    fn every_member_appears_in_the_document() {
        let documented: Vec<String> = rows().into_iter().map(|(text, _)| text).collect();
        for member in CellError::ALL {
            assert!(
                documented.iter().any(|t| t == member.interchange_text()),
                "{member:?} is in the error set but not in docs/value-model.md, so a reader of \
                 the document would not know it exists",
            );
        }
    }

    #[test]
    fn the_document_states_the_things_that_are_easy_to_get_wrong() {
        // Each of these is a claim the code makes and a reader needs. Checked as presence rather
        // than wording, so the prose can be improved without failing the test.
        let claims = [
            ("#GETTING_DATA", "the tenth member, the one people forget"),
            ("1900-02-29", "the phantom day, named as such"),
            ("45,000", "the serial the specification uses as its example"),
            ("1,462", "the gap between the two epochs"),
            ("2,958,465", "the last serial of the 1900 system"),
            ("15 significant decimal", "the precision limit, stated"),
            ("1.234,56", "a Vietnamese number"),
            ("3 April", "how an ambiguous date is read under vi-VN"),
            ("U+0110", "why code-point order is wrong for Vietnamese"),
        ];
        for (needle, why) in claims {
            assert!(
                DOC.contains(needle),
                "docs/value-model.md must state {why}; `{needle}` is missing",
            );
        }
    }

    #[test]
    fn the_documented_serial_limits_match_the_code() {
        use crate::serial::{DateSystem, max_serial};

        // Written with thousands separators in the document, which is how a person reads them.
        let with_separators = |n: i64| {
            let digits: Vec<char> = n.to_string().chars().collect();
            let mut out = String::new();
            for (i, c) in digits.iter().enumerate() {
                if i > 0 && (digits.len() - i).is_multiple_of(3) {
                    out.push(',');
                }
                out.push(*c);
            }
            out
        };

        for system in [DateSystem::Y1900, DateSystem::Y1904] {
            let shown = with_separators(max_serial(system));
            assert!(
                DOC.contains(&shown),
                "the document must state {system:?}'s last serial as `{shown}`",
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The texts the specification documents, written out separately from the implementation so
    /// the test compares two independent statements of them rather than the code with itself.
    const DOCUMENTED: [(CellError, &str); 10] = [
        (CellError::DivisionByZero, "#DIV/0!"),
        (CellError::WrongType, "#VALUE!"),
        (CellError::BrokenReference, "#REF!"),
        (CellError::UnknownName, "#NAME?"),
        (CellError::InvalidNumber, "#NUM!"),
        (CellError::NotAvailable, "#N/A"),
        (CellError::EmptyIntersection, "#NULL!"),
        (CellError::BlockedSpill, "#SPILL!"),
        (CellError::Uncomputable, "#CALC!"),
        (CellError::StillLoading, "#GETTING_DATA"),
    ];

    #[test]
    fn the_error_set_has_exactly_ten_members() {
        assert_eq!(
            CellError::ALL.len(),
            10,
            "the set is closed at ten; if a member was added, add it to ALL and to DOCUMENTED \
             and change this number deliberately",
        );
        assert_eq!(DOCUMENTED.len(), 10);
    }

    #[test]
    fn every_member_has_the_documented_interchange_text() {
        for (member, text) in DOCUMENTED {
            assert_eq!(
                member.interchange_text(),
                text,
                "{member:?} must carry its documented text",
            );
        }
    }

    #[test]
    fn every_member_is_in_all() {
        for (member, _) in DOCUMENTED {
            assert!(
                CellError::ALL.contains(&member),
                "{member:?} is missing from ALL, so it could not be read back from a file",
            );
        }
    }

    #[test]
    fn interchange_texts_are_unique() {
        for (i, a) in CellError::ALL.iter().enumerate() {
            for b in CellError::ALL.iter().skip(i + 1) {
                assert_ne!(
                    a.interchange_text(),
                    b.interchange_text(),
                    "{a:?} and {b:?} share a text, so reading it back is ambiguous",
                );
            }
        }
    }

    #[test]
    fn identifiers_are_unique_too() {
        for (i, a) in CellError::ALL.iter().enumerate() {
            for b in CellError::ALL.iter().skip(i + 1) {
                assert_ne!(a.id(), b.id(), "{a:?} and {b:?} share an identifier");
            }
        }
    }

    #[test]
    fn every_members_text_round_trips() {
        for member in CellError::ALL {
            let text = member.interchange_text();
            assert_eq!(
                CellError::read_interchange_text(text),
                ErrorTextReading::Known(member),
                "`{text}` must read back as {member:?}",
            );
        }
    }

    #[test]
    fn the_text_is_the_same_whatever_the_locale() {
        // There is no locale to pass and no global to set: `interchange_text` is a method on the
        // member alone. What a test can still check is that the text carries nothing a locale
        // could reasonably vary -- it is plain ASCII, with no digits a numbering system would
        // change and no letters a script would.
        for member in CellError::ALL {
            let text = member.interchange_text();
            assert!(
                text.is_ascii(),
                "{member:?} has a non-ASCII text `{text}`, which invites per-locale variants",
            );
            assert!(
                text.starts_with('#'),
                "{member:?} has text `{text}`, which does not follow the interchange shape",
            );
            assert_eq!(
                text,
                member.interchange_text(),
                "the text must not depend on anything outside the member",
            );
        }
    }

    #[test]
    fn unknown_text_falls_back_to_wrong_type_and_reports_what_it_found() {
        for text in [
            "#MADE_UP!",
            "#DIV/0",
            "#div/0!",
            "",
            "#VALUE",
            "#N/A ",
            "DIV/0!",
            "#GETTING_DATA!",
        ] {
            let reading = CellError::read_interchange_text(text);
            assert_eq!(
                reading,
                ErrorTextReading::Unrecognised {
                    fallback: CellError::WrongType,
                    found: text.to_owned(),
                },
                "`{text}` must not be recognised",
            );
            assert_eq!(
                reading.error(),
                CellError::WrongType,
                "the stored value is the wrong-type error, not a new member",
            );
            assert_eq!(
                reading.unrecognised(),
                Some(text),
                "the warning must be able to quote exactly what was in the file",
            );
        }
    }

    #[test]
    fn reading_an_unknown_text_adds_no_member() {
        let reading = CellError::read_interchange_text("#MADE_UP!");
        assert!(
            CellError::ALL.contains(&reading.error()),
            "the fallback is an existing member, so the set stays closed at ten",
        );
        assert_eq!(CellError::ALL.len(), 10);
    }

    #[test]
    fn matching_on_a_reading_cannot_skip_the_warning() {
        // The point of the enum: `error()` alone gives a usable value, but a caller that wants to
        // know whether to warn has to look, and a caller that matches sees the arm.
        let known = CellError::read_interchange_text("#REF!");
        let unknown = CellError::read_interchange_text("#NOPE!");
        assert!(known.unrecognised().is_none());
        assert!(unknown.unrecognised().is_some());
        assert_eq!(
            known.error(),
            CellError::BrokenReference,
            "a recognised text keeps its own member",
        );
    }

    #[test]
    fn display_is_the_interchange_text() {
        assert_eq!(CellError::DivisionByZero.to_string(), "#DIV/0!");
        for member in CellError::ALL {
            assert_eq!(member.to_string(), member.interchange_text());
        }
    }

    #[test]
    fn there_are_five_kinds_and_none_of_them_is_a_date() {
        let samples = [
            (Value::Blank, Kind::Blank),
            (Value::number(45_000.0), Kind::Number),
            (Value::text("xin chào"), Kind::Text),
            (Value::Logical(true), Kind::Logical),
            (Value::Error(CellError::NotAvailable), Kind::Error),
        ];
        for (value, kind) in &samples {
            assert_eq!(value.kind(), *kind, "{value:?}");
        }
        assert_eq!(samples.len(), 5, "blank, number, text, logical, error");
    }

    #[test]
    fn a_date_is_a_number() {
        // Serial 45,000 is a date, and its kind is Number. There is no third thing to check,
        // which is the point: date arithmetic is number arithmetic.
        let date = Value::number(45_000.0);
        assert_eq!(date.kind(), Kind::Number);
        assert_eq!(date.as_number(), Some(45_000.0));
    }

    #[test]
    fn blank_is_distinct_from_empty_text() {
        let blank = Value::Blank;
        let empty = Value::text("");

        assert!(blank.is_blank());
        assert!(!empty.is_blank(), "the empty string is text, not blankness");
        assert_ne!(blank, empty);
        assert_eq!(blank.kind(), Kind::Blank);
        assert_eq!(empty.kind(), Kind::Text);
        assert_eq!(empty.as_text(), Some(""));
        assert_eq!(blank.as_text(), None);
    }

    #[test]
    fn a_non_finite_double_becomes_the_invalid_number_error() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                Value::number(bad),
                Value::Error(CellError::InvalidNumber),
                "{bad} cannot live in a cell",
            );
            assert_eq!(
                Value::from(bad),
                Value::Error(CellError::InvalidNumber),
                "the From impl must go through the same guard",
            );
        }
    }

    #[test]
    fn a_value_is_always_equal_to_itself() {
        // The reason non-finite doubles are refused: NaN would break this, and with it sorting
        // and lookup.
        let values = [
            Value::Blank,
            Value::number(0.0),
            Value::number(f64::NAN),
            Value::number(f64::MAX),
            Value::text(""),
            Value::text("Đà Nẵng"),
            Value::Logical(false),
            Value::Error(CellError::StillLoading),
        ];
        for value in &values {
            assert_eq!(value, value, "{value:?} must equal itself");
        }
    }

    #[test]
    fn the_precision_limit_is_stated_rather_than_hidden() {
        assert_eq!(
            SIGNIFICANT_DECIMAL_DIGITS, 15,
            "a binary64 double carries about fifteen significant decimal digits",
        );

        // One third is the nearest double to one third, not a third. Asserted as a relation:
        // the error is within what the format can carry, and a sixteenth significant digit is
        // not something the stored value knows.
        let third = 1.0_f64 / 3.0;
        assert!(
            (third * 3.0 - 1.0).abs() < 1e-15,
            "the stored value is the nearest double to one third",
        );

        // The limit, demonstrated rather than asserted: a change past the stated precision does
        // not change the double at all, while one within it does. Computed rather than written
        // as a literal, since a literal carrying more digits than a double holds is itself the
        // mistake this is about.
        let one = 1.0_f64;
        assert_eq!(
            one,
            one + 1e-16,
            "past fifteen significant digits a double cannot tell two values apart, so              VietCell must not show digits the stored value does not carry",
        );
        assert_ne!(one, one + 1e-15, "within the limit it can");
    }

    #[test]
    fn the_logical_literals_are_not_translated() {
        assert_eq!(TRUE_LITERAL, "TRUE");
        assert_eq!(FALSE_LITERAL, "FALSE");
        assert!(
            TRUE_LITERAL.is_ascii() && FALSE_LITERAL.is_ascii(),
            "a formula result must not change meaning with the interface language",
        );
    }

    #[test]
    fn conversions_land_on_the_kind_they_should() {
        assert_eq!(Value::from(true), Value::Logical(true));
        assert_eq!(Value::from("xin chào"), Value::text("xin chào"));
        assert_eq!(Value::from("xin chào".to_owned()), Value::text("xin chào"));
        assert_eq!(Value::from(2.5_f64), Value::Number(2.5));
        assert_eq!(
            Value::from(CellError::BlockedSpill),
            Value::Error(CellError::BlockedSpill),
        );
    }

    #[test]
    fn accessors_do_not_coerce() {
        let logical = Value::Logical(true);
        assert_eq!(
            logical.as_number(),
            None,
            "turning a logical into 1 is a coercion, and coercion is locale-aware and lives \
             elsewhere",
        );
        assert_eq!(
            Value::text("5").as_number(),
            None,
            "numeric text is still text"
        );
        assert_eq!(Value::number(5.0).as_text(), None);
        assert_eq!(
            Value::Blank.as_number(),
            None,
            "blank coerces to 0, but is not 0"
        );
    }

    #[test]
    fn errors_are_recognised_as_errors() {
        for member in CellError::ALL {
            let value = Value::Error(member);
            assert!(value.is_error());
            assert_eq!(value.as_error(), Some(member));
        }
        for value in [Value::Blank, Value::number(0.0), Value::text("#REF!")] {
            assert!(!value.is_error(), "{value:?} is not an error value");
            assert_eq!(
                value.as_error(),
                None,
                "text that looks like an error text is still text",
            );
        }
    }

    #[test]
    fn kinds_order_blank_number_text_logical() {
        assert!(Kind::Blank < Kind::Number);
        assert!(Kind::Number < Kind::Text);
        assert!(Kind::Text < Kind::Logical);
        assert!(
            Kind::Logical < Kind::Error,
            "errors sort last because they propagate rather than compare",
        );
    }
}
