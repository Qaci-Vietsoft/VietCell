//! Turning one kind of value into another.
//!
//! Coercion depends on the active locale — `1.234,56` is a number in Vietnamese and nonsense
//! under a dot-decimal convention — but this crate is layer 0 and cannot reach the translation
//! system, which is layer 0 too. So the conventions are an **argument**:
//! [`NumericConventions`] travels in, and nothing here consults a global or guesses a default.
//! A caller that forgets to pass the user's conventions gets a compile error rather than
//! silently reading Vietnamese numbers the wrong way.
//!
//! Three things are deliberately *not* locale-dependent, because a formula's meaning must not
//! change with the interface language:
//!
//! - the logical literals `TRUE` and `FALSE`, as text and as text being read back;
//! - an error's interchange text;
//! - what counts as an error at all.
//!
//! # Grouping is checked, not stripped
//!
//! `1.234.567` is one million two hundred thousand odd in Vietnamese. `1.2.3` is not a number at
//! all. A coercion that simply deleted every group separator would read the second as 123 and
//! quietly put a wrong number in a cell, so grouping is validated: a group separator must
//! separate runs of exactly three digits, with one to three digits before the first.
//!
//! What is *not* accepted is recorded here so the gap is visible rather than surprising:
//! accounting negatives written in parentheses, and currency symbols. Both belong to a number
//! format rather than to a bare number, and reading them here would mean guessing which symbol
//! the locale uses — a question this layer has no way to answer.

use crate::value::{CellError, FALSE_LITERAL, TRUE_LITERAL, Value};

/// How a locale writes numbers.
///
/// Only what coercion needs: which character separates the fraction and which groups the
/// thousands. Everything else about presenting a number is a number format's business.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NumericConventions {
    /// The character before the fractional digits: `,` in Vietnamese, `.` in English.
    pub decimal: char,
    /// The character grouping the integer digits: `.` in Vietnamese, `,` in English.
    pub group: char,
}

impl NumericConventions {
    /// `1.234,56` — comma decimal, dot grouping. The Vietnamese convention, and much of Europe.
    pub const COMMA_DECIMAL: Self = Self {
        decimal: ',',
        group: '.',
    };

    /// `1,234.56` — dot decimal, comma grouping.
    pub const DOT_DECIMAL: Self = Self {
        decimal: '.',
        group: ',',
    };

    /// Whether these conventions are usable: the two characters must differ, or no text could be
    /// read unambiguously.
    pub const fn is_coherent(self) -> bool {
        self.decimal != self.group
    }
}

impl Default for NumericConventions {
    /// Dot decimal. A default is offered only so a test or a tool has something to reach for;
    /// anything acting for a user passes that user's conventions.
    fn default() -> Self {
        Self::DOT_DECIMAL
    }
}

/// Read a value as a number.
///
/// A logical is 1 or 0, blank is 0, a number is itself, and text is read under `conventions`.
///
/// # Errors
///
/// An error value propagates unchanged — coercion reads its operand, so the propagation rule
/// applies. Text that is not a number under these conventions gives
/// [`CellError::WrongType`].
pub fn to_number(value: &Value, conventions: NumericConventions) -> Result<f64, CellError> {
    match value {
        Value::Error(error) => Err(*error),
        Value::Blank => Ok(0.0),
        Value::Number(n) => Ok(*n),
        Value::Logical(true) => Ok(1.0),
        Value::Logical(false) => Ok(0.0),
        Value::Text(text) => parse_number(text, conventions).ok_or(CellError::WrongType),
    }
}

/// Read a value as text.
///
/// A number uses its **general form** — the shortest decimal that reads back as the same double,
/// with this locale's decimal separator and no grouping — rather than whatever number format the
/// cell displays. Joining a cell that shows `1.234.567 ₫` to another string gives the digits,
/// not the currency symbol.
///
/// A logical gives its untranslated interchange literal, so a formula result does not change
/// meaning with the interface language. Blank gives the empty string.
///
/// # Errors
///
/// An error value propagates unchanged.
pub fn to_text(value: &Value, conventions: NumericConventions) -> Result<String, CellError> {
    match value {
        Value::Error(error) => Err(*error),
        Value::Blank => Ok(String::new()),
        Value::Number(n) => Ok(general_form(*n, conventions)),
        Value::Logical(true) => Ok(TRUE_LITERAL.to_owned()),
        Value::Logical(false) => Ok(FALSE_LITERAL.to_owned()),
        Value::Text(text) => Ok(text.clone()),
    }
}

/// Read a value as a logical.
///
/// Zero is false and any other number is true; blank is false. Text is read as a logical only if
/// it spells one of the untranslated literals, in any case — not if it spells a number, because
/// `"0"` as text is a label and turning it into false would be a guess.
///
/// # Errors
///
/// An error value propagates unchanged. Any other text gives [`CellError::WrongType`].
pub fn to_logical(value: &Value, _conventions: NumericConventions) -> Result<bool, CellError> {
    match value {
        Value::Error(error) => Err(*error),
        Value::Blank => Ok(false),
        Value::Number(n) => Ok(*n != 0.0),
        Value::Logical(b) => Ok(*b),
        Value::Text(text) => {
            let trimmed = text.trim();
            if trimmed.eq_ignore_ascii_case(TRUE_LITERAL) {
                Ok(true)
            } else if trimmed.eq_ignore_ascii_case(FALSE_LITERAL) {
                Ok(false)
            } else {
                Err(CellError::WrongType)
            }
        }
    }
}

/// A number's general form: the shortest decimal that reads back as the same double, with this
/// locale's decimal separator and no grouping.
///
/// Scientific notation and the width-dependent switch into it belong to a number format, not
/// here. What this function guarantees is that no digit is invented and none is lost.
pub fn general_form(n: f64, conventions: NumericConventions) -> String {
    if !n.is_finite() {
        // Unreachable through `Value::number`, which maps these to the invalid-number error.
        // Handled anyway so this function is total.
        return String::new();
    }
    // Negative zero is zero. Writing `-0` would make a formula result look wrong for no reason.
    let n = if n == 0.0 { 0.0 } else { n };

    let plain = format!("{n}");
    if conventions.decimal == '.' {
        plain
    } else {
        plain.replace('.', &conventions.decimal.to_string())
    }
}

/// Read text as a number under these conventions, or `None`.
fn parse_number(text: &str, conventions: NumericConventions) -> Option<f64> {
    if !conventions.is_coherent() {
        return None;
    }
    let text = text.trim();
    if text.is_empty() {
        return None;
    }

    let (sign, rest) = take_sign(text);
    let (body, percent) = match rest.strip_suffix('%') {
        Some(body) => (body.trim_end(), true),
        None => (rest, false),
    };

    // An exponent, if there is one. The `E` is not localised: it is part of the numeric
    // interchange form, like the digits themselves.
    let (mantissa, exponent) = split_exponent(body)?;

    let digits = normalise_mantissa(mantissa, conventions)?;
    let mut value: f64 = digits.parse().ok()?;

    if let Some(exponent) = exponent {
        value *= 10.0_f64.powi(exponent);
    }
    if percent {
        value /= 100.0;
    }
    let value = sign * value;

    // A parse that overflowed to infinity read digits the result cannot carry. Refusing is
    // better than storing an infinity, which a cell cannot hold anyway.
    if value.is_finite() { Some(value) } else { None }
}

/// Split a leading sign off, returning its multiplier and the rest.
fn take_sign(text: &str) -> (f64, &str) {
    match text.strip_prefix('-') {
        Some(rest) => (-1.0, rest.trim_start()),
        None => match text.strip_prefix('+') {
            Some(rest) => (1.0, rest.trim_start()),
            None => (1.0, text),
        },
    }
}

/// Split `1,5E3` into its mantissa and exponent. `None` when the exponent is malformed.
fn split_exponent(body: &str) -> Option<(&str, Option<i32>)> {
    let Some(at) = body.find(['e', 'E']) else {
        return Some((body, None));
    };
    let mantissa = body.get(..at)?;
    let exponent_text = body.get(at + 1..)?;
    if exponent_text.is_empty() {
        return None;
    }
    let exponent: i32 = exponent_text.parse().ok()?;
    Some((mantissa, Some(exponent)))
}

/// Turn a localised mantissa into one Rust can parse: grouping checked and removed, the decimal
/// separator replaced by a dot.
fn normalise_mantissa(mantissa: &str, conventions: NumericConventions) -> Option<String> {
    if mantissa.is_empty() {
        return None;
    }

    let (integer, fraction) = match mantissa.split_once(conventions.decimal) {
        Some((integer, fraction)) => (integer, Some(fraction)),
        None => (mantissa, None),
    };

    // A second decimal separator is not a number.
    if fraction.is_some_and(|f| f.contains(conventions.decimal)) {
        return None;
    }
    // Grouping belongs to the integer part only.
    if fraction.is_some_and(|f| f.contains(conventions.group)) {
        return None;
    }
    if fraction.is_some_and(|f| !f.chars().all(|c| c.is_ascii_digit())) {
        return None;
    }

    let integer = check_grouping(integer, conventions.group)?;
    if integer.is_empty() && fraction.is_none_or(str::is_empty) {
        // Nothing but a separator.
        return None;
    }

    let mut out = String::with_capacity(mantissa.len() + 1);
    out.push_str(if integer.is_empty() { "0" } else { &integer });
    if let Some(fraction) = fraction {
        out.push('.');
        out.push_str(if fraction.is_empty() { "0" } else { fraction });
    }
    Some(out)
}

/// Validate the grouping of an integer part and return it without separators.
///
/// With no separator, any run of digits is fine. With separators, every group after the first
/// must be exactly three digits and the first one to three, so `1.234.567` reads and `1.2.3`
/// does not.
fn check_grouping(integer: &str, group: char) -> Option<String> {
    if integer.is_empty() {
        return Some(String::new());
    }
    if !integer.contains(group) {
        return if integer.chars().all(|c| c.is_ascii_digit()) {
            Some(integer.to_owned())
        } else {
            None
        };
    }

    let mut groups = integer.split(group);
    let first = groups.next()?;
    if first.is_empty() || first.len() > 3 || !first.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    let mut out = first.to_owned();
    for part in groups {
        if part.len() != 3 || !part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        out.push_str(part);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VI: NumericConventions = NumericConventions::COMMA_DECIMAL;
    const EN: NumericConventions = NumericConventions::DOT_DECIMAL;

    #[test]
    fn blank_coerces_to_zero_in_arithmetic() {
        assert_eq!(to_number(&Value::Blank, VI), Ok(0.0));
        assert_eq!(to_number(&Value::Blank, EN), Ok(0.0));

        // A blank cell added to 5 is 5, which is this plus addition.
        let sum = to_number(&Value::Blank, VI)
            .and_then(|a| to_number(&Value::number(5.0), VI).map(|b| a + b));
        assert_eq!(sum, Ok(5.0));
    }

    #[test]
    fn blank_coerces_to_the_empty_string_and_to_false() {
        assert_eq!(to_text(&Value::Blank, VI).as_deref(), Ok(""));
        assert_eq!(to_logical(&Value::Blank, VI), Ok(false));
    }

    #[test]
    fn vietnamese_numeric_text_coerces_to_the_number_that_convention_writes() {
        let cases = [
            ("1.234,56", 1234.56),
            ("1.234.567", 1_234_567.0),
            ("0,5", 0.5),
            (",5", 0.5),
            ("-1.234,56", -1234.56),
            ("+1.234,56", 1234.56),
            ("123", 123.0),
            ("1,0", 1.0),
            ("999", 999.0),
            ("1.000", 1000.0),
        ];
        for (text, expected) in cases {
            assert_eq!(
                to_number(&Value::text(text), VI),
                Ok(expected),
                "`{text}` under Vietnamese conventions",
            );
        }
    }

    #[test]
    fn the_same_text_means_different_things_under_different_conventions() {
        // This is why the conventions are an argument rather than a global.
        assert_eq!(to_number(&Value::text("1.234"), VI), Ok(1234.0));
        assert_eq!(to_number(&Value::text("1.234"), EN), Ok(1.234));
        assert_eq!(to_number(&Value::text("1,234"), VI), Ok(1.234));
        assert_eq!(to_number(&Value::text("1,234"), EN), Ok(1234.0));
    }

    #[test]
    fn non_numeric_vietnamese_text_gives_the_wrong_type_error() {
        for text in [
            "xin chào",
            "Đà Nẵng",
            "không phải số",
            "abc",
            "",
            " ",
            "--1",
            "1,2,3",
            "1,2.3",
            "e5",
            "1e",
            "1e1e1",
        ] {
            assert_eq!(
                to_number(&Value::text(text), VI),
                Err(CellError::WrongType),
                "`{text}` is not a number under Vietnamese conventions",
            );
        }
    }

    #[test]
    fn invalid_grouping_is_refused_rather_than_misread() {
        // The reason grouping is checked: deleting every separator would read `1.2.3` as 123 and
        // put a wrong number in a cell with no sign that anything happened.
        for text in [
            "1.2.3", "1.23", "1.2345", "1234.567", ".123", "1..234", "1.234.",
        ] {
            assert_eq!(
                to_number(&Value::text(text), VI),
                Err(CellError::WrongType),
                "`{text}` is not validly grouped",
            );
        }
        // And what valid grouping looks like, so the rule is not merely restrictive.
        for text in ["1.234", "12.345", "123.456", "1.234.567", "1.234.567.890"] {
            assert!(
                to_number(&Value::text(text), VI).is_ok(),
                "`{text}` is validly grouped",
            );
        }
    }

    #[test]
    fn a_number_coerces_to_its_general_form_not_to_any_cell_format() {
        // A cell displaying 1.234.567 under a Vietnamese currency format joins as the digits,
        // with no symbol and no grouping.
        assert_eq!(
            to_text(&Value::number(1_234_567.0), VI).as_deref(),
            Ok("1234567"),
            "no grouping and no currency symbol",
        );
        assert_eq!(
            to_text(&Value::number(1234.56), VI).as_deref(),
            Ok("1234,56"),
            "the decimal separator is the locale's; the grouping is absent",
        );
        assert_eq!(
            to_text(&Value::number(1234.56), EN).as_deref(),
            Ok("1234.56"),
        );
    }

    #[test]
    fn the_general_form_invents_no_digits_and_loses_none() {
        for n in [
            0.0,
            1.0,
            -1.0,
            0.5,
            1.0 / 3.0,
            1e-9,
            1e15,
            f64::MIN_POSITIVE,
            f64::MAX,
            12_345.678_9,
        ] {
            let text = general_form(n, EN);
            assert_eq!(
                text.parse::<f64>(),
                Ok(n),
                "`{text}` must read back as the same double",
            );
        }
    }

    #[test]
    fn negative_zero_writes_as_zero() {
        assert_eq!(
            general_form(-0.0, VI),
            "0",
            "`-0` would look like a mistake"
        );
        assert_eq!(general_form(0.0, VI), "0");
    }

    #[test]
    fn a_logical_coerces_to_an_untranslated_literal() {
        assert_eq!(to_text(&Value::Logical(true), VI).as_deref(), Ok("TRUE"));
        assert_eq!(to_text(&Value::Logical(false), VI).as_deref(), Ok("FALSE"));
        assert_eq!(
            to_text(&Value::Logical(true), VI),
            to_text(&Value::Logical(true), EN),
            "the literal does not vary with the locale, or a formula would change meaning",
        );
    }

    #[test]
    fn a_logical_coerces_to_one_and_zero() {
        assert_eq!(to_number(&Value::Logical(true), VI), Ok(1.0));
        assert_eq!(to_number(&Value::Logical(false), VI), Ok(0.0));
    }

    #[test]
    fn a_number_coerces_to_a_logical_by_being_non_zero() {
        assert_eq!(to_logical(&Value::number(0.0), VI), Ok(false));
        assert_eq!(to_logical(&Value::number(-0.0), VI), Ok(false));
        for n in [1.0, -1.0, 0.5, f64::MAX] {
            assert_eq!(to_logical(&Value::number(n), VI), Ok(true), "{n}");
        }
    }

    #[test]
    fn text_coerces_to_a_logical_only_if_it_spells_one() {
        for (text, expected) in [
            ("TRUE", true),
            ("true", true),
            ("True", true),
            (" TRUE ", true),
            ("FALSE", false),
            ("false", false),
        ] {
            assert_eq!(to_logical(&Value::text(text), VI), Ok(expected), "`{text}`");
        }
        for text in ["0", "1", "ĐÚNG", "SAI", "yes", "", "TRUEish"] {
            assert_eq!(
                to_logical(&Value::text(text), VI),
                Err(CellError::WrongType),
                "`{text}` does not spell a logical; guessing would be worse than refusing",
            );
        }
    }

    #[test]
    fn numeric_text_is_not_a_logical() {
        // `"0"` is a label. Turning it into false would be a guess, and a wrong one as often as
        // not.
        assert_eq!(to_logical(&Value::text("0"), VI), Err(CellError::WrongType),);
        assert_eq!(
            to_number(&Value::text("0"), VI),
            Ok(0.0),
            "as a number it reads fine; the two coercions are not the same question",
        );
    }

    #[test]
    fn an_error_propagates_through_every_coercion() {
        for member in CellError::ALL {
            let value = Value::Error(member);
            assert_eq!(to_number(&value, VI), Err(member), "{member:?} to number");
            assert_eq!(to_text(&value, VI), Err(member), "{member:?} to text");
            assert_eq!(to_logical(&value, VI), Err(member), "{member:?} to logical");
        }
    }

    #[test]
    fn text_passes_through_to_text_unchanged() {
        for text in ["", " ", "Đà Nẵng", "#REF!", "TRUE", "1.234,56"] {
            assert_eq!(
                to_text(&Value::text(text), VI).as_deref(),
                Ok(text),
                "text is already text; nothing normalises it",
            );
        }
    }

    #[test]
    fn a_percentage_reads_as_its_fraction() {
        assert_eq!(to_number(&Value::text("50%"), VI), Ok(0.5));
        assert_eq!(to_number(&Value::text("12,5%"), VI), Ok(0.125));
        assert_eq!(to_number(&Value::text("-50%"), VI), Ok(-0.5));
    }

    #[test]
    fn scientific_notation_reads_with_an_unlocalised_exponent() {
        assert_eq!(to_number(&Value::text("1,5E3"), VI), Ok(1500.0));
        assert_eq!(to_number(&Value::text("1,5e3"), VI), Ok(1500.0));
        assert_eq!(to_number(&Value::text("1,5E-3"), VI), Ok(0.0015));
        assert_eq!(to_number(&Value::text("1.234,5E2"), VI), Ok(123_450.0));
    }

    #[test]
    fn what_is_not_accepted_is_refused_rather_than_half_read() {
        // Recorded in the module docs as out of scope. The point of the test is that these give
        // an error instead of a plausible wrong number.
        for text in ["(1.234,56)", "1.234,56 ₫", "₫1.234,56", "1 234,56"] {
            assert_eq!(
                to_number(&Value::text(text), VI),
                Err(CellError::WrongType),
                "`{text}` is a formatted number, not a bare one",
            );
        }
    }

    #[test]
    fn an_overflowing_number_is_refused_rather_than_stored_as_infinity() {
        let huge = format!("1E{}", 400);
        assert_eq!(
            to_number(&Value::text(&huge), VI),
            Err(CellError::WrongType),
            "a cell cannot hold an infinity, so reading one is not success",
        );
        assert_eq!(
            to_number(&Value::text("9".repeat(400)), VI),
            Err(CellError::WrongType),
        );
    }

    #[test]
    fn incoherent_conventions_read_nothing_rather_than_guessing() {
        let broken = NumericConventions {
            decimal: '.',
            group: '.',
        };
        assert!(!broken.is_coherent());
        assert_eq!(
            to_number(&Value::text("1.234"), broken),
            Err(CellError::WrongType),
            "one character cannot be both separators; refusing beats picking one",
        );
    }

    #[test]
    fn hostile_text_returns_an_error_and_never_panics() {
        let cases: Vec<String> = vec![
            String::new(),
            ",".to_owned(),
            ".".to_owned(),
            ",,".to_owned(),
            "-".to_owned(),
            "+".to_owned(),
            "-,".to_owned(),
            "%".to_owned(),
            "-%".to_owned(),
            ",%".to_owned(),
            "E".to_owned(),
            "e-".to_owned(),
            "1E99999999999999999999".to_owned(),
            "1,2,3,4,5".to_owned(),
            "\u{0}".to_owned(),
            "1\u{0}2".to_owned(),
            "١٢٣".to_owned(),
            "１２３".to_owned(),
            "9".repeat(40_000),
            format!("1{}", ".000".repeat(10_000)),
            format!("1E{}", "9".repeat(10_000)),
        ];
        let mut read = 0usize;
        for text in cases {
            // The call returning at all is property one; a panic would abort this test. There is
            // nothing to assert about that, so nothing is asserted about it.
            let outcome = to_number(&Value::text(&text), VI);

            // Property two: anything that does read must be a number a cell can hold.
            if let Ok(n) = outcome {
                read += 1;
                assert!(
                    n.is_finite(),
                    "`{}` produced a non-finite number",
                    text.chars().take(24).collect::<String>(),
                );
            }
        }
        assert_eq!(
            read, 0,
            "none of these spells a number under Vietnamese conventions; if one now does, it              belongs in the positive tests rather than here",
        );
    }

    #[test]
    fn a_very_long_run_of_zeros_after_the_separator_is_still_that_number() {
        let text = format!("0,{}5", "0".repeat(20));
        assert_eq!(
            to_number(&Value::text(&text), VI),
            Ok(5e-21),
            "the digits are read, not counted",
        );

        // Forty thousand zeros after the separator is zero, written at length. Length alone is
        // not a reason to refuse: only a value the result cannot carry is.
        let padded = format!("0,{}", "0".repeat(40_000));
        assert_eq!(to_number(&Value::text(&padded), VI), Ok(0.0));
    }
}
