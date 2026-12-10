//! Digit placeholders: how many digits show, and what fills the gaps.
//!
//! Three placeholders, and the difference between them is what happens when there is no digit
//! to put there. `0` shows a zero, `#` shows nothing, and `?` shows a space so a column of
//! numbers lines up on its decimal separator.
//!
//! Rounding is done on the number's decimal text rather than by arithmetic on the double. A
//! person who typed `1,005` and asked for two decimals expects `1,01`; multiplying by a
//! hundred and rounding gives `1,00`, because the nearest double to 1.005 is slightly below it
//! (1.00499999999999989). The binary value is not what they typed, and the display should
//! answer to what they typed.

/// What fills a position with no digit in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placeholder {
    /// `0` -- show a zero.
    Zero,
    /// `#` -- show nothing.
    Optional,
    /// `?` -- show a space, so decimal separators line up down a column.
    Space,
}

impl Placeholder {
    const fn from_char(ch: char) -> Option<Self> {
        match ch {
            '0' => Some(Self::Zero),
            '#' => Some(Self::Optional),
            '?' => Some(Self::Space),
            _ => None,
        }
    }

    /// The text this placeholder shows when no digit reaches it.
    const fn filler(self) -> &'static str {
        match self {
            Self::Zero => "0",
            Self::Optional => "",
            Self::Space => " ",
        }
    }
}

/// The digit placeholders of one section, split at the decimal point.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Digits {
    pub integer: Vec<Placeholder>,
    pub fraction: Vec<Placeholder>,
}

impl Digits {
    /// Read the placeholders out of a section, ignoring everything that is not one.
    ///
    /// A section carries literal text as well as placeholders -- a currency symbol, a space,
    /// quoted words -- and this is only about the digits. The first unquoted `.` divides the
    /// integer placeholders from the fractional ones.
    pub fn parse(section: &str) -> Self {
        let mut digits = Self::default();
        let mut in_fraction = false;
        let mut quoted = false;
        let mut chars = section.chars();
        while let Some(ch) = chars.next() {
            match ch {
                // A backslash escapes the next character; `*` and `_` take it as an argument.
                // In each case it is not a placeholder, and reading the dot in `*.` as a
                // decimal point would put every digit of the code into the fraction.
                '\\' | '*' | '_' => {
                    chars.next();
                }
                '"' => quoted = !quoted,
                '.' if !quoted => in_fraction = true,
                _ if quoted => {}
                _ => {
                    if let Some(placeholder) = Placeholder::from_char(ch) {
                        if in_fraction {
                            digits.fraction.push(placeholder);
                        } else {
                            digits.integer.push(placeholder);
                        }
                    }
                }
            }
        }
        digits
    }

    /// How many fractional digits the value is rounded to.
    pub fn scale(&self) -> usize {
        self.fraction.len()
    }

    /// Render the magnitude of `value`, without sign and without grouping.
    ///
    /// `decimal` is the locale's decimal separator, so the same code reads `1.24` in en-US and
    /// `1,24` in vi-VN without the code changing.
    /// A value that is not a number renders as nothing, never as zeros. `rounded_parts` has no
    /// digits to give for a NaN or an infinity, and the zero placeholders would otherwise fill
    /// the gap: NaN under `0.00` would read `0,00`, which is a number, and a wrong one. The
    /// caller is expected to refuse a non-finite value and report it rather than display it.
    pub fn render(&self, value: f64, decimal: char) -> String {
        if !value.is_finite() {
            return String::new();
        }
        let (integer, fraction) = rounded_parts(value.abs(), self.scale());
        let mut out = self.render_integer(&integer);
        let fraction = self.render_fraction(&fraction);
        if !fraction.is_empty() {
            out.push(decimal);
            out.push_str(&fraction);
        }
        out
    }

    /// The integer side, never truncated.
    ///
    /// A code with two integer placeholders and a four-digit value shows all four. Dropping the
    /// leading digits would turn 1234 into 34, which is not a rounder number, it is a different
    /// one.
    fn render_integer(&self, digits: &str) -> String {
        let placeholders = self.integer.len();
        if digits.len() >= placeholders {
            // Longer than the pattern: show every digit. `#` with a value of 0 shows nothing,
            // which is how a code hides a zero integer part.
            if digits == "0" && !self.integer.contains(&Placeholder::Zero) {
                let mut out = String::new();
                for placeholder in &self.integer {
                    out.push_str(placeholder.filler());
                }
                return out;
            }
            return digits.to_owned();
        }
        // Shorter: the leading placeholders have no digit and show their filler.
        let missing = placeholders - digits.len();
        let mut out = String::new();
        for placeholder in self.integer.iter().take(missing) {
            out.push_str(placeholder.filler());
        }
        out.push_str(digits);
        out
    }

    /// The fractional side, with trailing positions that have no digit filled or dropped.
    fn render_fraction(&self, digits: &str) -> String {
        let mut out = String::new();
        let mut chars = digits.chars();
        for placeholder in &self.fraction {
            match chars.next() {
                Some(digit) => out.push(digit),
                None => out.push_str(placeholder.filler()),
            }
        }
        // A rounded zero under optional placeholders leaves nothing to show, and then the
        // decimal separator has nothing to separate.
        if out.chars().all(|c| c == '0') && self.fraction.contains(&Placeholder::Zero) {
            return out;
        }
        if out.chars().all(|c| c == '0' || c == ' ') && !out.is_empty() {
            let kept: String = out
                .chars()
                .zip(self.fraction.iter())
                .filter(|(_, placeholder)| **placeholder != Placeholder::Optional)
                .map(|(c, _)| c)
                .collect();
            return kept;
        }
        // Trailing zeros sitting under optional placeholders go, and so does a trailing space
        // under one; a `0` or `?` keeps its position.
        while let Some(last) = out.chars().last() {
            let at = out.chars().count();
            let placeholder = self.fraction.get(at.saturating_sub(1));
            if last == '0' && placeholder == Some(&Placeholder::Optional) {
                out.pop();
            } else {
                break;
            }
        }
        out
    }
}

/// Split `value` into its integer and fractional digit strings, rounded to `scale` places
/// half away from zero.
///
/// Works on the shortest decimal text that round-trips the double, which is the text a person
/// typed, so a third decimal of 5 rounds the second up.
fn rounded_parts(value: f64, scale: usize) -> (String, String) {
    if !value.is_finite() {
        return (String::new(), String::new());
    }
    let text = format!("{value}");
    let (integer, fraction) = match text.split_once('.') {
        Some((integer, fraction)) => (integer.to_owned(), fraction.to_owned()),
        None => (text, String::new()),
    };
    if fraction.len() <= scale {
        return (integer, fraction);
    }

    // Decide the carry from the first digit dropped, then propagate it leftwards by hand.
    let kept: Vec<u8> = fraction
        .bytes()
        .take(scale)
        .map(|b| b.saturating_sub(b'0'))
        .collect();
    let rounds_up = fraction
        .as_bytes()
        .get(scale)
        .is_some_and(|digit| *digit >= b'5');
    let mut digits: Vec<u8> = integer
        .bytes()
        .map(|b| b.saturating_sub(b'0'))
        .chain(kept)
        .collect();
    if rounds_up {
        let mut carry = 1u8;
        for digit in digits.iter_mut().rev() {
            let sum = *digit + carry;
            *digit = sum % 10;
            carry = sum / 10;
            if carry == 0 {
                break;
            }
        }
        if carry > 0 {
            digits.insert(0, carry);
        }
    }

    let split = digits.len().saturating_sub(scale);
    let render = |slice: &[u8]| -> String {
        slice
            .iter()
            .map(|d| char::from(b'0' + (d % 10)))
            .collect::<String>()
    };
    let integer = render(digits.get(..split).unwrap_or_default());
    let fraction = render(digits.get(split..).unwrap_or_default());
    let integer = if integer.is_empty() {
        "0".to_owned()
    } else {
        integer
    };
    (integer, fraction)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digits(code: &str) -> Digits {
        Digits::parse(code)
    }

    /// Task 2.2's first clause: the integer part is never truncated.
    #[test]
    fn the_integer_part_is_never_truncated() {
        let two = digits("00");
        assert_eq!(
            two.render(1234.0, ','),
            "1234",
            "a code asking for two integer digits must still show all four: 34 is not a \
             rounder 1234, it is a different number",
        );
        assert_eq!(
            two.render(7.0, ','),
            "07",
            "and a zero placeholder with no digit shows a zero",
        );
        assert_eq!(digits("??").render(7.0, ','), " 7", "? aligns with a space");
        assert_eq!(digits("##").render(7.0, ','), "7", "# shows nothing");
    }

    /// Task 2.2's second clause: a fractional third decimal of 5 rounds the second up.
    #[test]
    fn a_third_decimal_of_five_rounds_the_second_up() {
        let two = digits("0.00");
        assert_eq!(two.render(1.235, ','), "1,24");
        assert_eq!(
            two.render(1.005, ','),
            "1,01",
            "rounding must follow the decimal the person typed: the nearest double to 1.005 is \
             1.00499999999999989, so arithmetic on it rounds down to 1,00",
        );
        assert_eq!(two.render(2.675, ','), "2,68");
        assert_eq!(
            two.render(1.234, ','),
            "1,23",
            "and a fourth-place digit below five does not round up",
        );
        assert_eq!(
            two.render(9.999, ','),
            "10,00",
            "a carry must cross the decimal point and lengthen the integer part",
        );
        assert_eq!(
            digits("0").render(0.5, ','),
            "1",
            "half away from zero, not half to even",
        );
    }

    /// Task 2.2's third clause: an optional fractional placeholder omits a trailing zero and
    /// its separator.
    #[test]
    fn an_optional_fractional_placeholder_drops_a_trailing_zero_and_the_separator_with_it() {
        let optional = digits("0.##");
        assert_eq!(
            optional.render(7.0, ','),
            "7",
            "a whole number under optional decimals shows no separator and no zeros",
        );
        assert_eq!(optional.render(7.5, ','), "7,5", "one decimal, not 7,50");
        assert_eq!(optional.render(7.25, ','), "7,25");

        let required = digits("0.00");
        assert_eq!(
            required.render(7.0, ','),
            "7,00",
            "a zero placeholder keeps its position, which is what money wants",
        );
    }

    #[test]
    fn the_decimal_separator_comes_from_the_locale_and_not_from_the_code() {
        let code = digits("0.00");
        assert_eq!(code.render(1234.5, ','), "1234,50", "vi-VN");
        assert_eq!(code.render(1234.5, '.'), "1234.50", "en-US");
    }

    #[test]
    fn literal_text_in_a_section_is_not_mistaken_for_a_placeholder() {
        // The zero inside quotes and the escaped hash are text, not placeholders.
        let code = Digits::parse("\"m0c #\"0.0");
        assert_eq!(code.integer.len(), 1, "{code:?}");
        assert_eq!(code.fraction.len(), 1, "{code:?}");
    }
}
