//! Splitting a format code into its sections, and choosing which section formats a value.
//!
//! A code carries up to four sections separated by semicolons, applied to positive numbers,
//! negative numbers, zero and text in that order. Writing fewer is the common case, so the
//! fallbacks are not an edge: `0,00` is one section and has to cover every number.

use std::fmt;

pub mod datetime;
pub mod digits;
pub mod elapsed;
pub mod forms;
pub mod literal;
pub mod scale;
pub mod select;

pub use datetime::{Field, Moment, Names};
pub use digits::{Digits, Placeholder};
pub use scale::Scale;

/// What went wrong reading a format code.
///
/// Structured, not phrased: this crate cannot reach the translation system, and a message
/// written here would ship in English.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// More sections than the four a code can hold. Carries the count found, because a person
    /// who typed five semicolon-separated parts needs to know the limit was four.
    TooManySections { found: usize },
    /// A code with nothing in it at all.
    Empty,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManySections { found } => write!(
                f,
                "a format code holds at most 4 sections, and this one has {found}"
            ),
            Self::Empty => f.write_str("a format code cannot be empty"),
        }
    }
}

impl std::error::Error for Error {}

/// Which kind of value is being formatted.
///
/// Zero is its own case rather than a positive number because a code may give it a third
/// section, which is how a sheet shows a dash instead of `0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selector {
    Positive,
    Negative,
    Zero,
    Text,
}

impl Selector {
    /// The selector a number falls under. `-0.0` is zero, as arithmetic says it is.
    pub fn for_number(value: f64) -> Self {
        if value > 0.0 {
            Self::Positive
        } else if value < 0.0 {
            Self::Negative
        } else {
            Self::Zero
        }
    }
}

/// The section chosen for a value, and how its sign is to be produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chosen<'a> {
    pub section: &'a str,
    /// Whether the formatter must drop the sign and let the section's own text carry it.
    ///
    /// A code with a dedicated negative section owns the sign: `0,00;(0,00)` shows `(5,00)`,
    /// and a minus prepended on top of that would read `-(5,00)`. A single-section code has no
    /// such text, so there the formatter supplies the minus.
    pub use_absolute: bool,
}

/// A parsed format code: between one and four sections.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code {
    sections: Vec<String>,
}

impl Code {
    /// Read a code, or say why it cannot be read.
    pub fn parse(code: &str) -> Result<Self, Error> {
        if code.is_empty() {
            return Err(Error::Empty);
        }
        let sections = split_sections(code);
        if sections.len() > 4 {
            return Err(Error::TooManySections {
                found: sections.len(),
            });
        }
        Ok(Self { sections })
    }

    /// How many sections the code was written with.
    pub fn section_count(&self) -> usize {
        self.sections.len()
    }

    /// The sections, in the order the code wrote them.
    pub fn sections(&self) -> impl Iterator<Item = &str> {
        self.sections.iter().map(String::as_str)
    }

    /// The section that formats this kind of value, with the documented fallbacks.
    ///
    /// `None` means the value is shown unformatted: a code of three sections or fewer says
    /// nothing about text, and inventing a rule for it would format text that the author of
    /// the code never asked to be formatted.
    pub fn choose(&self, selector: Selector) -> Option<Chosen<'_>> {
        let at = |index: usize| self.sections.get(index).map(String::as_str);
        match selector {
            Selector::Text => match self.sections.len() {
                // Only a full four-section code speaks about text.
                4 => plain(at(3)),
                _ => None,
            },
            Selector::Positive => plain(at(0)),
            Selector::Zero => match self.sections.len() {
                // Three or more sections give zero its own; otherwise it rides with positive.
                3..=4 => plain(at(2)),
                _ => plain(at(0)),
            },
            Selector::Negative => match self.sections.len() {
                // A dedicated negative section carries its own sign.
                2..=4 => at(1).map(|s| Chosen {
                    section: s,
                    use_absolute: true,
                }),
                _ => plain(at(0)),
            },
        }
    }
}

/// A section used as written, with the sign left to the formatter.
fn plain(section: Option<&str>) -> Option<Chosen<'_>> {
    section.map(|s| Chosen {
        section: s,
        use_absolute: false,
    })
}

/// Split on the semicolons that separate sections, leaving the rest of the code alone.
///
/// A semicolon is only a separator when it is bare. Inside quotes it is literal text, after a
/// backslash it is an escaped character, and inside brackets it belongs to a colour, a
/// condition or an elapsed-time pattern. Splitting on every semicolon would cut `"a;b"` in two
/// and silently change what the code means.
fn split_sections(code: &str) -> Vec<String> {
    let mut sections = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut bracketed = false;
    let mut chars = code.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                // The backslash and whatever follows it stay together, semicolon included.
                current.push(ch);
                if let Some(escaped) = chars.next() {
                    current.push(escaped);
                }
            }
            '"' => {
                quoted = !quoted;
                current.push(ch);
            }
            '[' if !quoted => {
                bracketed = true;
                current.push(ch);
            }
            ']' if !quoted => {
                bracketed = false;
                current.push(ch);
            }
            ';' if !quoted && !bracketed => {
                sections.push(std::mem::take(&mut current));
            }
            _ => current.push(ch),
        }
    }
    sections.push(current);
    sections
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Task 2.1's first clause: a two-section code formats a negative with its second section.
    #[test]
    fn a_two_section_code_formats_a_negative_with_its_second_section() {
        let code = Code::parse("0,00;(0,00)").expect("two sections parse");
        let chosen = code
            .choose(Selector::Negative)
            .expect("a negative has a section");
        assert_eq!(chosen.section, "(0,00)");
        assert!(
            chosen.use_absolute,
            "the second section carries the sign itself, so the formatter must not also \
             prepend a minus and produce -(5,00)",
        );
        // The first section still serves positives and, with only two sections, zero as well.
        assert_eq!(
            code.choose(Selector::Positive).map(|c| c.section),
            Some("0,00"),
        );
        assert_eq!(
            code.choose(Selector::Zero).map(|c| c.section),
            Some("0,00"),
            "two sections split by sign, and zero is not negative",
        );
    }

    /// Task 2.1's second clause: a four-section code uses its fourth for text.
    #[test]
    fn a_four_section_code_uses_its_fourth_for_text_and_consults_no_other() {
        let code = Code::parse("0,00;(0,00);\"-\";@ \" (ghi chú)\"").expect("four sections parse");
        assert_eq!(
            code.choose(Selector::Text).map(|c| c.section),
            Some("@ \" (ghi chú)\""),
        );
        assert_eq!(
            code.choose(Selector::Zero).map(|c| c.section),
            Some("\"-\""),
            "three or more sections give zero its own section",
        );
    }

    /// Task 2.1's third clause: a five-section code fails naming the count.
    #[test]
    fn a_five_section_code_is_rejected_naming_how_many_it_found() {
        let error = Code::parse("0;0;0;@;0").expect_err("five sections are too many");
        assert_eq!(error, Error::TooManySections { found: 5 });
        assert!(
            error.to_string().contains('5') && error.to_string().contains('4'),
            "the message must name both what was found and the limit: {error}",
        );
    }

    #[test]
    fn fewer_sections_fall_back_rather_than_leaving_a_value_unformatted() {
        let one = Code::parse("0,00").expect("one section parses");
        for selector in [Selector::Positive, Selector::Negative, Selector::Zero] {
            assert_eq!(
                one.choose(selector).map(|c| c.section),
                Some("0,00"),
                "one section applies to all numbers",
            );
        }
        assert!(
            !one.choose(Selector::Negative)
                .map(|c| c.use_absolute)
                .unwrap_or(true),
            "with no negative section there is no text to carry the sign, so the formatter \
             supplies the minus",
        );
        assert_eq!(
            one.choose(Selector::Text),
            None,
            "a one-section code says nothing about text, and guessing would format text its \
             author never asked to format",
        );

        let three = Code::parse("0;-0;\"\"").expect("three sections parse");
        assert_eq!(
            three.choose(Selector::Text),
            None,
            "three sections leave text unformatted",
        );
    }

    #[test]
    fn a_semicolon_that_is_not_a_separator_does_not_split_the_code() {
        let quoted = Code::parse("\"a;b\"0").expect("a quoted semicolon is literal text");
        assert_eq!(
            quoted.section_count(),
            1,
            "a semicolon inside quotes is text, not a separator: {quoted:?}",
        );

        let escaped = Code::parse("0\\;0").expect("an escaped semicolon is literal text");
        assert_eq!(escaped.section_count(), 1);

        let bracketed = Code::parse("[>0]0;[<0]-0").expect("brackets parse");
        assert_eq!(
            bracketed.section_count(),
            2,
            "a bracket holds a colour or a condition, and the semicolons between brackets \
             still separate sections",
        );
    }

    #[test]
    fn an_empty_code_is_rejected_rather_than_treated_as_one_empty_section() {
        assert_eq!(Code::parse(""), Err(Error::Empty));
        // A single semicolon is two empty sections, which is a code, not an absence of one.
        assert_eq!(
            Code::parse(";").map(|c| c.section_count()),
            Ok(2),
            "an empty section is how a code hides a value, so it is not an error",
        );
    }

    #[test]
    fn zero_selects_as_zero_whichever_sign_it_carries() {
        assert_eq!(Selector::for_number(0.0), Selector::Zero);
        assert_eq!(
            Selector::for_number(-0.0),
            Selector::Zero,
            "negative zero is zero, and showing it under the negative section would read as a \
             loss of nothing",
        );
        assert_eq!(Selector::for_number(-1.5), Selector::Negative);
        assert_eq!(Selector::for_number(1.5), Selector::Positive);
    }
}
