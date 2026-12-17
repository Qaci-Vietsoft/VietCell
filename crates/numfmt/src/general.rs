//! The General format: what a cell shows when no format code has been set.
//!
//! General is not a pattern of placeholders to parse -- see `vietcell_model::display::is_general`,
//! which exists precisely because reading the word that way very nearly shipped a defect. Here
//! it is a behaviour instead: a number shows as many digits as the fixed decimal form needs,
//! switching to scientific notation when that does not fit the column, and a value that still
//! does not fit after that switch shows the width-overflow marker rather than being cut. Text
//! shows unchanged -- Excel lets it run over into neighbouring cells rather than marking it.

use crate::format::{Conventions, Subject};
use crate::parse::digits::{Digits, Placeholder};
use crate::parse::forms::{self, ScientificForm};

/// The character the overflow marker is made of, repeated once per column character.
const OVERFLOW_CHAR: char = '#';

/// Render a value under the General format, fitted to `width` when one is given.
///
/// `width` is `None` for a caller with no column -- the command line, a file writer -- and then
/// nothing is ever too wide, the same convention [`crate::format_unconstrained`] uses.
pub fn render(subject: Subject<'_>, conventions: &Conventions<'_>, width: Option<usize>) -> String {
    match subject {
        Subject::Blank => String::new(),
        Subject::Text(text) => text.to_owned(),
        Subject::Verbatim(text) => text.to_owned(),
        Subject::Number { value, .. } => number(value, conventions, width),
    }
}

fn number(value: f64, conventions: &Conventions<'_>, width: Option<usize>) -> String {
    if !value.is_finite() {
        return String::new();
    }
    // Excel keeps 15 significant digits, so binary noise such as 4.4 + 7.2 =
    // 11.600000000000001 shows as 11.6.
    let value = significant(value, 15);
    let plain = plain_decimal(value, conventions.decimal);
    let Some(width) = width else {
        return plain;
    };
    if plain.chars().count() <= width {
        return plain;
    }
    // A fraction that does not fit loses decimal places before it turns scientific, as in
    // Excel: 3.14159265 in a narrow column reads 3.1416, not 3.1E+00.
    if let Some(text) = fewer_decimals(value, conventions.decimal, width) {
        return text;
    }
    match scientific(value, conventions.decimal, width) {
        Some(text) => text,
        None => overflow(width),
    }
}

/// The digits as they are, with the locale's decimal separator and no grouping: a code has to
/// ask for grouping, General does not supply it.
fn plain_decimal(value: f64, decimal: char) -> String {
    let text = format!("{value}");
    match text.split_once('.') {
        Some((integer, fraction)) => format!("{integer}{decimal}{fraction}"),
        None => text,
    }
}

/// `value` rounded to `digits` significant decimal digits.
fn significant(value: f64, digits: usize) -> f64 {
    if value == 0.0 {
        return value;
    }
    format!("{value:.*e}", digits.saturating_sub(1))
        .parse::<f64>()
        .unwrap_or(value)
}

/// The fixed decimal form with as many fraction digits as fit `width`, trailing zeros dropped,
/// or `None` when even the whole number does not fit.
fn fewer_decimals(value: f64, decimal: char, width: usize) -> Option<String> {
    for places in (0..=15usize).rev() {
        let text = format!("{value:.places$}");
        let text = if text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            text
        };
        if text == "-0" {
            continue;
        }
        let text = match text.split_once('.') {
            Some((integer, fraction)) => format!("{integer}{decimal}{fraction}"),
            None => text,
        };
        if text.chars().count() <= width {
            return Some(text);
        }
    }
    None
}

/// The widest scientific rendering that fits `width`, narrowing the mantissa's precision one
/// digit at a time, or `None` when even a bare one-digit mantissa does not fit.
fn scientific(value: f64, decimal: char, width: usize) -> Option<String> {
    for precision in (0..=9).rev() {
        let form = ScientificForm {
            mantissa: Digits {
                integer: vec![Placeholder::Zero],
                fraction: vec![Placeholder::Zero; precision],
            },
            exponent_digits: 2,
            always_sign: true,
        };
        if let Some(text) = forms::render_scientific(&form, value, decimal)
            && text.chars().count() <= width
        {
            return Some(text);
        }
    }
    None
}

/// The marker a cell shows when its value cannot fit however it is laid out: a run of `#`
/// exactly as wide as the column, so the marker itself never overflows.
pub(crate) fn overflow(width: usize) -> String {
    OVERFLOW_CHAR.to_string().repeat(width)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::datetime::Names;

    const NAMES: Names<'static> = Names {
        months: &[""; 12],
        months_short: &[""; 12],
        weekdays: &[""; 7],
        weekdays_short: &[""; 7],
        meridiem: ("", ""),
    };

    fn vietnamese() -> Conventions<'static> {
        Conventions {
            decimal: ',',
            grouping: '.',
            names: NAMES,
        }
    }

    fn number(value: f64) -> Subject<'static> {
        Subject::Number {
            value,
            moment: None,
        }
    }

    /// Task 3.2's first clause: a very large number in a narrow column switches to scientific
    /// rather than being cut.
    #[test]
    fn a_very_large_number_in_a_narrow_column_shows_scientific() {
        let wide = render(number(123_456_789_012.0), &vietnamese(), None);
        assert_eq!(
            wide, "123456789012",
            "unconstrained, the plain digits stand"
        );

        let narrow = render(number(123_456_789_012.0), &vietnamese(), Some(8));
        assert!(
            narrow.contains('E'),
            "a column too narrow for the plain form switches to scientific: {narrow:?}",
        );
        assert!(
            narrow.chars().count() <= 8,
            "and the scientific form itself fits the column: {narrow:?}",
        );
    }

    /// Task 3.2's second clause: a value that cannot fit even in scientific form shows the
    /// overflow marker, and widening the column recovers the value.
    #[test]
    fn a_value_too_narrow_even_for_scientific_shows_the_marker_and_recovers_on_widening() {
        let too_narrow = render(number(123_456_789_012.0), &vietnamese(), Some(3));
        assert_eq!(
            too_narrow, "###",
            "three characters cannot hold a mantissa, an E and a signed exponent",
        );

        let widened = render(number(123_456_789_012.0), &vietnamese(), Some(8));
        assert_ne!(
            widened, "###",
            "the same value under a wider column is not stuck showing the marker: {widened:?}",
        );
    }

    /// Task 3.2's third clause: a fractional number under vi-VN uses a comma, the same as every
    /// other formatter in this crate.
    #[test]
    fn a_fractional_number_under_vi_vn_uses_a_comma() {
        assert_eq!(render(number(1234.5), &vietnamese(), None), "1234,5");
    }

    #[test]
    fn text_and_blank_pass_through_unmarked_however_narrow_the_column() {
        assert_eq!(
            render(Subject::Text("Hà Nội"), &vietnamese(), Some(2)),
            "Hà Nội",
            "text overflows into neighbouring cells in a real grid; it is not this module's \
             job to mark it",
        );
        assert_eq!(render(Subject::Blank, &vietnamese(), Some(2)), "");
    }
}
