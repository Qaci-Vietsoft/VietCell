//! What the brackets at the front of a section say: a colour for the text, or a condition that
//! decides whether this section applies at all.
//!
//! A condition changes which section formats a value, so it has to be read before the sections
//! are matched by sign. `[>=100]"cao";[<0]"âm";0` has no negative section in the ordinary
//! sense: the first two sections are guarded, and the third is what is left.
//!
//! A colour here is the colour of the displayed text and nothing else. A format code cannot
//! fill a cell's background, and treating a colour as though it could would let a number format
//! quietly override a cell style that a person set deliberately.

use std::fmt;

/// A colour a format code may name.
///
/// Eight names and an indexed palette, which is the whole vocabulary: a code cannot name an
/// arbitrary colour, and anything else is a mistake rather than a colour this crate does not
/// happen to know.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colour {
    Black,
    Blue,
    Cyan,
    Green,
    Magenta,
    Red,
    White,
    Yellow,
    /// `[Color 12]` -- an index into the workbook's palette, 1 to 56.
    Indexed(u8),
}

/// How a condition compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comparison {
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    Equal,
    NotEqual,
}

impl Comparison {
    fn holds(self, left: f64, right: f64) -> bool {
        match self {
            Self::Less => left < right,
            Self::LessOrEqual => left <= right,
            Self::Greater => left > right,
            Self::GreaterOrEqual => left >= right,
            Self::Equal => left == right,
            Self::NotEqual => left != right,
        }
    }
}

/// A guard on a section.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Condition {
    pub comparison: Comparison,
    pub value: f64,
}

impl Condition {
    pub fn holds(&self, value: f64) -> bool {
        self.comparison.holds(value, self.value)
    }
}

/// What a section's brackets declare.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Declared {
    /// The colour of the displayed text. Never a background: a format code cannot fill a cell.
    pub text_colour: Option<Colour>,
    pub condition: Option<Condition>,
}

/// A bracket this crate cannot read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A bracket naming something that is not a colour, a condition or an elapsed unit.
    ///
    /// Carries what was written, because a person who typed `[Mauve]` needs to see which word
    /// was refused.
    UnknownBracket { written: String },
    /// `[Color 70]` -- an index outside the palette.
    ColourIndexOutOfRange { index: u32 },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownBracket { written } => write!(
                f,
                "`[{written}]` is not a colour, a condition or an elapsed-time unit"
            ),
            Self::ColourIndexOutOfRange { index } => {
                write!(f, "a palette colour is 1 to 56, and this one is {index}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Read the brackets of one section.
///
/// An unreadable bracket is an error rather than something to skip. A code is applied to a cell
/// by a command, and that command must refuse the whole code and leave the format that was
/// already there: silently dropping `[Mauve]` would show the number in the default colour and
/// report success, so nobody would learn the word was wrong.
pub fn read(section: &str) -> Result<Declared, Error> {
    let mut declared = Declared::default();
    let mut quoted = false;
    let mut chars = section.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                chars.next();
            }
            '"' => quoted = !quoted,
            '[' if !quoted => {
                let mut inside = String::new();
                for inner in chars.by_ref() {
                    if inner == ']' {
                        break;
                    }
                    inside.push(inner);
                }
                if let Some(colour) = colour(&inside)? {
                    declared.text_colour = Some(colour);
                } else if let Some(condition) = condition(&inside) {
                    declared.condition = Some(condition);
                } else if super::elapsed::bracketed(&format!("[{inside}]")).is_none() {
                    return Err(Error::UnknownBracket { written: inside });
                }
            }
            _ => {}
        }
    }
    Ok(declared)
}

/// A colour name, or `None` when the bracket holds something else.
fn colour(inside: &str) -> Result<Option<Colour>, Error> {
    let trimmed = inside.trim();
    // Unicode lowercasing, not ASCII: `to_ascii_lowercase` leaves `Đ` as it is, so `[Đỏ]`
    // would be refused as an unknown word.
    let named = match trimmed.to_lowercase().as_str() {
        "black" | "đen" => Some(Colour::Black),
        "blue" | "xanh lam" => Some(Colour::Blue),
        "cyan" => Some(Colour::Cyan),
        "green" | "xanh lá" => Some(Colour::Green),
        "magenta" => Some(Colour::Magenta),
        "red" | "đỏ" => Some(Colour::Red),
        "white" | "trắng" => Some(Colour::White),
        "yellow" | "vàng" => Some(Colour::Yellow),
        _ => None,
    };
    if named.is_some() {
        return Ok(named);
    }
    // `[Color 12]`, and its Vietnamese spelling.
    let lower = trimmed.to_lowercase();
    for prefix in ["color", "colour", "màu"] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            let rest = rest.trim();
            if let Ok(index) = rest.parse::<u32>() {
                if (1..=56).contains(&index) {
                    return Ok(Some(Colour::Indexed(index as u8)));
                }
                return Err(Error::ColourIndexOutOfRange { index });
            }
        }
    }
    Ok(None)
}

/// A comparison condition, or `None` when the bracket holds something else.
fn condition(inside: &str) -> Option<Condition> {
    let trimmed = inside.trim();
    // Longest operators first: `<=` must not be read as `<`.
    for (text, comparison) in [
        ("<=", Comparison::LessOrEqual),
        (">=", Comparison::GreaterOrEqual),
        ("<>", Comparison::NotEqual),
        ("=", Comparison::Equal),
        ("<", Comparison::Less),
        (">", Comparison::Greater),
    ] {
        if let Some(rest) = trimmed.strip_prefix(text) {
            let value = rest.trim().parse::<f64>().ok()?;
            return Some(Condition { comparison, value });
        }
    }
    None
}

/// Which section formats this value once conditions are taken into account.
///
/// A guarded section applies only when its condition holds. The first unguarded section is the
/// fallback, and a value matching no condition with no fallback has no section: the caller shows
/// the value unformatted rather than forcing it through a guard that said no.
pub fn choose(sections: &[&str], value: f64) -> Result<Option<usize>, Error> {
    let mut fallback = None;
    for (at, section) in sections.iter().enumerate() {
        let declared = read(section)?;
        match declared.condition {
            Some(condition) if condition.holds(value) => return Ok(Some(at)),
            Some(_) => {}
            None => {
                if fallback.is_none() {
                    fallback = Some(at);
                }
            }
        }
    }
    Ok(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Task 2.8's first clause: a red negative section colours only the displayed text.
    #[test]
    fn a_red_negative_section_colours_the_text_and_nothing_else() {
        let declared = read("[Red]-#,##0").expect("a colour and a sign");
        assert_eq!(declared.text_colour, Some(Colour::Red));
        assert_eq!(
            declared.condition, None,
            "a colour is not a condition, so the section still applies by sign",
        );
        // `Declared` has one colour and it is the text's. There is deliberately nowhere to put
        // a background: a number format that could fill a cell would silently override a style
        // somebody chose.
        let positive = read("#,##0").expect("no brackets at all");
        assert_eq!(positive.text_colour, None);
        assert_eq!(
            format!("{:?}", positive),
            "Declared { text_colour: None, condition: None }",
            "if a background field is ever added, this test should fail and be reconsidered \
             rather than quietly accepting it",
        );
    }

    /// Task 2.8's second clause: a condition selects a later section when it does not match.
    #[test]
    fn a_condition_that_does_not_hold_passes_the_value_to_a_later_section() {
        let sections = ["[>=100]\"cao\"", "[<0]\"âm\"", "0,00"];
        assert_eq!(
            choose(&sections, 250.0),
            Ok(Some(0)),
            "the first condition holds",
        );
        assert_eq!(
            choose(&sections, -3.0),
            Ok(Some(1)),
            "the first does not, the second does",
        );
        assert_eq!(
            choose(&sections, 7.0),
            Ok(Some(2)),
            "neither holds, so the unguarded section takes it",
        );

        // With no unguarded section there is nothing to fall back to, and forcing the value
        // through a guard that said no would show it under a format meant for other values.
        assert_eq!(
            choose(&["[>100]0", "[<0]0"], 7.0),
            Ok(None),
            "no section matches and none is unguarded",
        );
    }

    /// Task 2.8's third clause, as far as this layer can check it: an undocumented colour name
    /// fails. Whether the previous format stays in place is a property of the command that sets
    /// a format, and there is no such command yet.
    #[test]
    fn an_undocumented_colour_name_is_refused_and_names_what_was_written() {
        let error = read("[Mauve]0,00").expect_err("mauve is not a format-code colour");
        assert_eq!(
            error,
            Error::UnknownBracket {
                written: "Mauve".to_owned()
            },
        );
        assert!(
            error.to_string().contains("Mauve"),
            "a person who typed it needs to see which word was refused: {error}",
        );

        // The refusal must be the whole code's refusal, not a dropped bracket.
        assert!(
            choose(&["[Mauve]0", "0"], 5.0).is_err(),
            "choosing a section must fail too, or the unreadable bracket is silently skipped \
             and the number shows in the default colour under a reported success",
        );

        let out_of_range = read("[Color 70]0").expect_err("the palette stops at 56");
        assert_eq!(out_of_range, Error::ColourIndexOutOfRange { index: 70 });
    }

    #[test]
    fn every_documented_colour_name_is_read_and_the_palette_index_with_it() {
        for (written, expected) in [
            ("[Black]0", Colour::Black),
            ("[Blue]0", Colour::Blue),
            ("[Cyan]0", Colour::Cyan),
            ("[Green]0", Colour::Green),
            ("[Magenta]0", Colour::Magenta),
            ("[Red]0", Colour::Red),
            ("[White]0", Colour::White),
            ("[Yellow]0", Colour::Yellow),
            ("[Color 1]0", Colour::Indexed(1)),
            ("[Color 56]0", Colour::Indexed(56)),
        ] {
            assert_eq!(
                read(written).map(|d| d.text_colour),
                Ok(Some(expected)),
                "{written}",
            );
        }
        assert_eq!(
            read("[red]0").map(|d| d.text_colour),
            Ok(Some(Colour::Red)),
            "a colour name is not case-sensitive",
        );
        assert_eq!(
            read("[Đỏ]0").map(|d| d.text_colour),
            Ok(Some(Colour::Red)),
            "the Vietnamese name reads too: a person writing a code in Vietnamese should not \
             have to switch language for the one word inside the brackets",
        );
    }

    #[test]
    fn every_comparison_is_read_and_the_two_character_ones_are_not_cut_short() {
        for (written, comparison, value) in [
            ("[<100]0", Comparison::Less, 100.0),
            ("[<=100]0", Comparison::LessOrEqual, 100.0),
            ("[>100]0", Comparison::Greater, 100.0),
            ("[>=100]0", Comparison::GreaterOrEqual, 100.0),
            ("[=100]0", Comparison::Equal, 100.0),
            ("[<>100]0", Comparison::NotEqual, 100.0),
            // Code syntax, not locale syntax: a condition is stored with a dot even in a
            // workbook authored under vi-VN, the same way the grouping comma is.
            ("[>-0.5]0", Comparison::Greater, -0.5),
        ] {
            let expected = Condition { comparison, value };
            assert_eq!(
                read(written).map(|d| d.condition),
                Ok(Some(expected)),
                "{written}: `<=` must not be read as `<`, nor `<>` as `<`",
            );
        }
    }

    #[test]
    fn an_elapsed_unit_in_brackets_is_not_an_unknown_bracket() {
        // Group 2.5 already reads these. Refusing them here would make every timesheet code
        // fail with a message saying its own unit is not a colour.
        assert_eq!(read("[h]:mm").map(|d| d.text_colour), Ok(None));
        assert!(read("[mm]:ss").is_ok());
        assert!(
            read("[Red][h]:mm").is_ok(),
            "a code may carry a colour and an elapsed unit",
        );
    }

    #[test]
    fn a_bracket_inside_quotes_is_text_and_is_not_read_at_all() {
        assert_eq!(
            read("0\"[Mauve]\"").map(|d| d.text_colour),
            Ok(None),
            "a quoted bracket is characters, so an unknown word inside it is not a mistake",
        );
    }

    #[test]
    fn a_negative_zero_and_a_not_equal_condition_agree_with_arithmetic() {
        let declared = read("[<>0]0,00").expect("a condition");
        let condition = declared.condition.expect("read as a condition");
        assert!(!condition.holds(0.0));
        assert!(
            !condition.holds(-0.0),
            "negative zero is zero, so a `not equal to zero` guard must not let it through",
        );
        assert!(condition.holds(0.5));
    }
}
