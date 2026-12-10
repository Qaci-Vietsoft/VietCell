//! Grouping, thousands scaling and percent: the three things that change how big a number
//! looks without changing how big it is.
//!
//! The same character does two jobs in a format code. A `,` among the digit placeholders turns
//! on grouping; the same `,` after the last placeholder divides the displayed number by a
//! thousand instead. `#.##0` and `#.##0,` differ by one character and by three orders of
//! magnitude, so which side of the digits it falls on has to be read, not guessed.
//!
//! A format code is written with `,` for grouping and `.` for the decimal point whatever the
//! locale, and the locale decides what is shown. Under vi-VN the code `#,##0.00` displays
//! `1.234,50`: the separators swap places, and the code does not change.

use super::digits::Digits;

/// What a section says about scaling and grouping.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scale {
    /// A grouping separator sits between digit placeholders.
    pub grouped: bool,
    /// How many separators trail the digits, each dividing the display by a thousand.
    pub thousands: u32,
    /// How many percent signs the section carries, each multiplying the display by a hundred.
    pub percents: u32,
}

impl Scale {
    /// Read the scaling a section asks for.
    pub fn parse(section: &str) -> Self {
        let mut scale = Self::default();
        let mut seen_digit = false;
        // Commas counted since the last digit placeholder. A comma followed by another digit
        // turns out to have been a grouping separator, so the count is only trailing once the
        // walk ends.
        let mut commas_since_digit = 0u32;
        let mut quoted = false;
        let mut bracketed = false;
        let mut chars = section.chars();
        while let Some(ch) = chars.next() {
            match ch {
                // A backslash escapes the next character; `*` and `_` take it as an argument.
                // The comma in `*,` is a fill character, not a grouping separator, and
                // counting it would divide the displayed value by a thousand.
                '\\' | '*' | '_' => {
                    chars.next();
                }
                '"' => quoted = !quoted,
                _ if quoted => {}
                '[' => bracketed = true,
                ']' => bracketed = false,
                _ if bracketed => {}
                '0' | '#' | '?' => {
                    if commas_since_digit > 0 && seen_digit {
                        // Digits on both sides: those commas were grouping all along.
                        scale.grouped = true;
                    }
                    commas_since_digit = 0;
                    seen_digit = true;
                }
                ',' => {
                    if seen_digit {
                        commas_since_digit += 1;
                    }
                }
                '%' => scale.percents += 1,
                _ => {}
            }
        }
        scale.thousands = commas_since_digit;
        scale
    }

    /// The number to display. The stored value is untouched; this is the view of it.
    pub fn apply(&self, value: f64) -> f64 {
        let mut shown = value;
        for _ in 0..self.percents {
            shown *= 100.0;
        }
        for _ in 0..self.thousands {
            shown /= 1000.0;
        }
        shown
    }
}

/// Insert `separator` every three digits from the right.
pub fn group(digits: &str, separator: char) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    let count = digits.chars().count();
    for (at, ch) in digits.chars().enumerate() {
        // A separator goes before every position whose distance from the end is a multiple of
        // three, except the first.
        if at > 0 && (count - at).is_multiple_of(3) && ch.is_ascii_digit() {
            out.push(separator);
        }
        out.push(ch);
    }
    out
}

/// Render one section of a code over a number.
///
/// Literal characters pass through so a đồng symbol or the percent sign appears where the code
/// put it. Conditions, colours and date patterns are not handled here; they arrive with their
/// own tasks, and a section carrying them renders its digits and its literals only.
pub fn render(section: &str, value: f64, decimal: char, grouping: char) -> String {
    // Nothing at all for a value that is not a number: the literals of the section would
    // otherwise be shown around an absent number, reading as a currency amount with no amount.
    if !value.is_finite() {
        return String::new();
    }
    let scale = Scale::parse(section);
    let digits = Digits::parse(section);
    let shown = scale.apply(value);
    let number = digits.render(shown, decimal);
    let number = if scale.grouped {
        match number.split_once(decimal) {
            Some((integer, fraction)) => {
                let mut grouped = group(integer, grouping);
                grouped.push(decimal);
                grouped.push_str(fraction);
                grouped
            }
            None => group(&number, grouping),
        }
    } else {
        number
    };

    let mut out = String::new();
    let mut emitted = false;
    let mut quoted = false;
    let mut chars = section.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                if let Some(escaped) = chars.next() {
                    out.push(escaped);
                }
            }
            '"' => quoted = !quoted,
            _ if quoted => out.push(ch),
            // The whole digit block is emitted once, where the first placeholder stood.
            '0' | '#' | '?' => {
                if !emitted {
                    out.push_str(&number);
                    emitted = true;
                }
            }
            // Already accounted for in the number itself.
            ',' | '.' => {}
            _ => out.push(ch),
        }
    }
    if !emitted {
        out.push_str(&number);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Task 2.3's first clause: a trailing grouping separator scales by a thousand, and the
    /// stored value is unchanged.
    #[test]
    fn a_trailing_separator_scales_to_thousands_and_leaves_the_value_alone() {
        let stored = 1_500_000.0_f64;
        let scale = Scale::parse("#.##0,");
        assert_eq!(scale.thousands, 1, "{scale:?}");
        assert_eq!(scale.apply(stored), 1_500.0);
        assert_eq!(
            stored, 1_500_000.0,
            "scaling is a view: the stored value must not move",
        );
        assert_eq!(
            render("#,##0,", stored, ',', '.'),
            "1.500",
            "displayed in thousands, with the vi-VN grouping separator",
        );

        let twice = Scale::parse("#,##0,,");
        assert_eq!(
            twice.thousands, 2,
            "two separators mean millions: {twice:?}"
        );
        assert_eq!(twice.apply(stored), 1.5);
    }

    /// Task 2.3's second clause: 0.075 under a one-decimal percent code displays as 7,5 with
    /// the locale decimal separator.
    #[test]
    fn a_percent_code_scales_by_a_hundred_and_shows_the_sign() {
        assert_eq!(
            render("0.0%", 0.075, ',', '.'),
            "7,5%",
            "the percent sign scales the display and is shown, with the vi-VN decimal comma",
        );
        assert_eq!(
            render("0.0%", 0.075, '.', ','),
            "7.5%",
            "the same code under en-US, and the code did not change",
        );
        let scale = Scale::parse("0.0%");
        assert_eq!(scale.percents, 1);
        assert_eq!(
            scale.apply(0.075),
            7.5,
            "the stored value stays a fraction; only the display is a percentage",
        );
    }

    /// The spec's Vietnamese grouping scenario.
    #[test]
    fn vietnamese_grouping_uses_a_dot_and_a_decimal_comma() {
        assert_eq!(
            render("#,##0.00", 1_234_567.5, ',', '.'),
            "1.234.567,50",
            "groups separated by dots, decimals by a comma: the convention the VietSoft design \
             records as 1.248 V-Coin",
        );
        assert_eq!(
            render("#,##0.00", 1_234_567.5, '.', ','),
            "1,234,567.50",
            "and the mirror image under en-US from the same code",
        );
    }

    #[test]
    fn a_separator_between_digits_groups_while_one_after_them_scales() {
        assert!(
            Scale::parse("#,##0").grouped,
            "a comma with digits on both sides is grouping",
        );
        assert_eq!(Scale::parse("#,##0").thousands, 0);
        assert!(
            !Scale::parse("0,").grouped,
            "a comma with no digit after it is not grouping",
        );
        assert_eq!(Scale::parse("0,").thousands, 1);
        // Both jobs in one code: group the thousands and divide by a thousand.
        let both = Scale::parse("#,##0,");
        assert!(both.grouped, "{both:?}");
        assert_eq!(both.thousands, 1, "{both:?}");
    }

    #[test]
    fn a_comma_that_is_literal_text_does_neither() {
        let quoted = Scale::parse("0\",\"");
        assert!(!quoted.grouped, "{quoted:?}");
        assert_eq!(
            quoted.thousands, 0,
            "a quoted comma is text and must not divide the value by a thousand: {quoted:?}",
        );
        let escaped = Scale::parse("0\\,");
        assert_eq!(escaped.thousands, 0, "{escaped:?}");
    }

    #[test]
    fn grouping_starts_from_the_right_whatever_the_digit_count() {
        assert_eq!(group("1", '.'), "1");
        assert_eq!(group("12", '.'), "12");
        assert_eq!(group("123", '.'), "123", "three digits need no separator");
        assert_eq!(group("1234", '.'), "1.234");
        assert_eq!(group("1234567", '.'), "1.234.567");
        assert_eq!(
            group(" 1234", '.'),
            " 1.234",
            "an aligning space is not a digit and must not be grouped away from its number",
        );
    }

    #[test]
    fn literal_text_in_a_section_is_placed_where_the_code_put_it() {
        assert_eq!(
            render("#,##0 \"₫\"", 1_234_567.0, ',', '.'),
            "1.234.567 ₫",
            "the đồng symbol trails with a space, as the vi-VN convention has it",
        );
        assert_eq!(
            render("\"US$\"#,##0.00", 1234.5, ',', '.'),
            "US$1.234,50",
            "and a leading symbol stays leading",
        );
    }
}
