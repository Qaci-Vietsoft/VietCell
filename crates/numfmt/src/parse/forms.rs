//! Two forms that show a number as something other than a run of digits: a fraction and a
//! scientific exponent.
//!
//! Both are chosen by the shape of the code rather than by a flag. `# ??/??` asks for a mixed
//! fraction whose denominator has at most two digits; `0,00E+00` asks for a mantissa and a
//! signed two-digit exponent. Neither changes the stored value.

use super::digits::Digits;

/// What limits a fraction's denominator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denominator {
    /// Any denominator whose decimal width is at most this: `??/??` allows up to 99.
    Width(u32),
    /// A denominator the code names outright: `?/8` is always eighths.
    Fixed(u64),
}

/// A fraction form read out of a section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FractionForm {
    /// Whether placeholders sit before the fraction, making it a mixed number.
    pub mixed: bool,
    pub denominator: Denominator,
}

/// A scientific form read out of a section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScientificForm {
    /// The mantissa's own placeholders, kept rather than counted: `##0` pads nothing while
    /// `000` pads to three, and a count cannot tell the two apart.
    pub mantissa: Digits,
    pub exponent_digits: usize,
    /// `E+` shows the sign whichever way the exponent goes; `E-` shows only a minus.
    pub always_sign: bool,
}

impl ScientificForm {
    /// Integer placeholders in the mantissa. More than one asks for engineering notation, where
    /// the exponent moves in steps of that many.
    pub fn mantissa_integer(&self) -> usize {
        self.mantissa.integer.len().max(1)
    }

    pub fn mantissa_decimals(&self) -> usize {
        self.mantissa.fraction.len()
    }
}

/// Read a fraction form, if the section asks for one.
///
/// A `/` between digit placeholders is what makes a fraction. A quoted or escaped slash is
/// text, which matters because a date code written with slashes is not a fraction.
pub fn fraction(section: &str) -> Option<FractionForm> {
    let chars: Vec<char> = section.chars().collect();
    let slash = unquoted_slash(&chars)?;
    let before = chars.get(..slash)?;
    let after = chars.get(slash + 1..)?;

    // Digits must sit on both sides, or the slash separates nothing.
    let numerator_width = before.iter().rev().take_while(|c| is_place(**c)).count();
    if numerator_width == 0 {
        return None;
    }
    let denominator_width = after.iter().take_while(|c| is_place(**c)).count();
    let literal: String = after.iter().take_while(|c| c.is_ascii_digit()).collect();

    let denominator = if denominator_width > 0 {
        Denominator::Width(u32::try_from(denominator_width).unwrap_or(1))
    } else if let Ok(fixed) = literal.parse::<u64>() {
        if fixed == 0 {
            return None;
        }
        Denominator::Fixed(fixed)
    } else {
        return None;
    };

    // Anything before the numerator run makes this a mixed number: `# ??/??` shows a whole part.
    let mixed = before
        .iter()
        .rev()
        .skip_while(|c| is_place(**c))
        .any(|c| is_place(*c));
    Some(FractionForm { mixed, denominator })
}

/// Read a scientific form, if the section asks for one.
pub fn scientific(section: &str) -> Option<ScientificForm> {
    let chars: Vec<char> = section.chars().collect();
    let mut quoted = false;
    let mut at = 0usize;
    while let Some(ch) = chars.get(at).copied() {
        match ch {
            '\\' => at += 1,
            '"' => quoted = !quoted,
            'e' | 'E' if !quoted => {
                let sign = chars.get(at + 1).copied();
                let always_sign = match sign {
                    Some('+') => true,
                    Some('-') => false,
                    _ => {
                        at += 1;
                        continue;
                    }
                };
                let exponent_digits = chars
                    .get(at + 2..)
                    .unwrap_or_default()
                    .iter()
                    .take_while(|c| is_place(**c))
                    .count();
                if exponent_digits == 0 {
                    at += 1;
                    continue;
                }
                let mantissa: String = chars.get(..at).unwrap_or_default().iter().collect();
                return Some(ScientificForm {
                    mantissa: Digits::parse(&mantissa),
                    exponent_digits,
                    always_sign,
                });
            }
            _ => {}
        }
        at += 1;
    }
    None
}

const fn is_place(ch: char) -> bool {
    matches!(ch, '0' | '#' | '?')
}

/// The position of the first `/` that is neither quoted nor escaped.
fn unquoted_slash(chars: &[char]) -> Option<usize> {
    let mut quoted = false;
    let mut at = 0usize;
    while let Some(ch) = chars.get(at).copied() {
        match ch {
            '\\' => at += 1,
            '"' => quoted = !quoted,
            '/' if !quoted => return Some(at),
            _ => {}
        }
        at += 1;
    }
    None
}

/// Render a value as a fraction.
pub fn render_fraction(form: &FractionForm, value: f64) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    let negative = value < 0.0;
    let magnitude = value.abs();
    let whole = magnitude.trunc();
    // A mixed form keeps the whole part aside; otherwise the whole value goes in the numerator.
    let (whole, remainder) = if form.mixed {
        (whole, magnitude.fract())
    } else {
        (0.0, magnitude)
    };

    let (numerator, denominator) = match form.denominator {
        Denominator::Fixed(fixed) => ((remainder * fixed as f64).round() as u64, fixed),
        Denominator::Width(width) => {
            let limit = 10u64.checked_pow(width.min(18)).unwrap_or(u64::MAX) - 1;
            nearest_fraction(remainder, limit.max(1))
        }
    };

    let mut out = String::new();
    if negative {
        out.push('-');
    }
    if form.mixed {
        out.push_str(&format!("{whole}"));
        // A fraction that rounded away leaves the whole number standing alone.
        if numerator == 0 {
            return Some(out);
        }
        out.push(' ');
    } else if numerator == 0 {
        out.push('0');
        return Some(out);
    }
    out.push_str(&format!("{numerator}/{denominator}"));
    Some(out)
}

/// Render a value in scientific form, with the locale's decimal separator.
pub fn render_scientific(form: &ScientificForm, value: f64, decimal: char) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    if value == 0.0 {
        let mantissa = zero_mantissa(form, decimal);
        return Some(format!(
            "{mantissa}E{}{}",
            if form.always_sign { "+" } else { "" },
            pad(0, form.exponent_digits),
        ));
    }

    // Decimal decomposition avoids dividing by 10^-324 (which underflows to zero for the
    // smallest subnormals). Seventeen significant digits retain the f64's precision even
    // when its shortest spelling, such as 5e-324, has only one digit.
    let scientific = format!("{:.16e}", value.abs());
    let (coefficient, power) = scientific.split_once('e')?;
    let coefficient = coefficient.parse::<f64>().ok()?;
    let base_exponent = power.parse::<i64>().ok()?;
    let mut exponent = base_exponent;
    // More than one integer placeholder is engineering notation: the exponent moves in steps,
    // so the mantissa carries the extra digits instead.
    let step = i64::try_from(form.mantissa_integer()).ok()?;
    if step > 1 {
        exponent = exponent.div_euclid(step) * step;
    }
    let shift = i32::try_from(base_exponent - exponent).ok()?;
    let mantissa = coefficient * 10f64.powi(shift);
    if !mantissa.is_finite() {
        return None;
    }
    let mut rendered = form.mantissa.render(mantissa, decimal);
    // Rounding 9.99 to one digit carries into the exponent. Engineering notation carries
    // after its whole group of integer places, for example 999.99 -> 1.0E+03.
    let integer = rendered.split(decimal).next()?;
    if integer.chars().filter(char::is_ascii_digit).count() > form.mantissa_integer() {
        exponent = exponent.checked_add(step)?;
        rendered = form.mantissa.render(1.0, decimal);
    }

    let mut out = String::new();
    if value < 0.0 {
        out.push('-');
    }
    out.push_str(&rendered);
    out.push('E');
    if exponent < 0 {
        out.push('-');
    } else if form.always_sign {
        out.push('+');
    }
    out.push_str(&pad(exponent.unsigned_abs(), form.exponent_digits));
    Some(out)
}

fn zero_mantissa(form: &ScientificForm, decimal: char) -> String {
    form.mantissa.render(0.0, decimal)
}

fn pad(value: u64, width: usize) -> String {
    let text = value.to_string();
    if text.len() >= width {
        return text;
    }
    let mut out = String::with_capacity(width);
    for _ in 0..width - text.len() {
        out.push('0');
    }
    out.push_str(&text);
    out
}

/// The fraction nearest to `value` whose denominator is at most `max_den`.
///
/// Walks the continued-fraction expansion and then takes the best semiconvergent, which is the
/// standard way to get the nearest bounded-denominator fraction. Searching every denominator
/// would also work and would be unusable: a six-digit limit is a million candidates per cell.
fn nearest_fraction(value: f64, max_den: u64) -> (u64, u64) {
    if !value.is_finite() || value <= 0.0 {
        return (0, 1);
    }
    let (mut p0, mut q0): (u64, u64) = (0, 1);
    let (mut p1, mut q1): (u64, u64) = (1, 0);
    let mut x = value;
    let mut best: (u64, u64) = (0, 1);
    // A continued fraction of a double never needs more terms than this; the bound also stops
    // a pathological value from spinning.
    for _ in 0..64 {
        if !x.is_finite() {
            break;
        }
        let floor = x.floor();
        if floor < 0.0 || floor > u64::MAX as f64 {
            break;
        }
        let a = floor as u64;
        let (Some(p2), Some(q2)) = (
            a.checked_mul(p1).and_then(|v| v.checked_add(p0)),
            a.checked_mul(q1).and_then(|v| v.checked_add(q0)),
        ) else {
            break;
        };
        if q2 > max_den {
            if q1 > 0 && max_den >= q0 {
                let t = (max_den - q0) / q1;
                if let (Some(pn), Some(qn)) = (
                    p1.checked_mul(t).and_then(|v| v.checked_add(p0)),
                    q1.checked_mul(t).and_then(|v| v.checked_add(q0)),
                ) && qn > 0
                    && qn <= max_den
                    && error(value, pn, qn) < error(value, best.0, best.1)
                {
                    best = (pn, qn);
                }
            }
            break;
        }
        (p0, q0, p1, q1) = (p1, q1, p2, q2);
        if q1 > 0 && error(value, p1, q1) < error(value, best.0, best.1) {
            best = (p1, q1);
        }
        let fract = x - a as f64;
        if fract.abs() < 1e-15 {
            break;
        }
        x = 1.0 / fract;
    }
    best
}

fn error(value: f64, numerator: u64, denominator: u64) -> f64 {
    if denominator == 0 {
        return f64::INFINITY;
    }
    (value - numerator as f64 / denominator as f64).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Task 2.6's first clause: a two-digit denominator limit picks the nearest fraction under
    /// 100.
    #[test]
    fn a_two_digit_limit_picks_the_nearest_denominator_under_a_hundred() {
        let form = fraction("# ??/??").expect("that is a mixed fraction code");
        assert_eq!(form.denominator, Denominator::Width(2));
        assert!(form.mixed, "placeholders before the fraction make it mixed");

        // pi. The nearest denominator under 100 is 99, not the famous 7: 14/99 is 0.141414 and
        // 1/7 is 0.142857, and pi's fractional part is 0.141593.
        assert_eq!(
            render_fraction(&form, std::f64::consts::PI).as_deref(),
            Some("3 14/99"),
        );
        let one_digit = fraction("# ?/?").expect("a one-digit code");
        assert_eq!(one_digit.denominator, Denominator::Width(1));
        assert_eq!(
            render_fraction(&one_digit, std::f64::consts::PI).as_deref(),
            Some("3 1/7"),
            "with only one digit to spend, sevenths are the nearest available",
        );
    }

    /// Task 2.6's second clause: a scientific code requiring a sign shows the exponent sign and
    /// the digit count it specifies.
    #[test]
    fn a_scientific_code_shows_the_sign_and_the_width_it_asks_for() {
        let form = scientific("0.00E+00").expect("that is a scientific code");
        assert_eq!(form.mantissa_decimals(), 2);
        assert_eq!(form.exponent_digits, 2);
        assert!(form.always_sign);
        assert_eq!(
            render_scientific(&form, 12_345.678, ',').as_deref(),
            Some("1,23E+04"),
            "a positive exponent still carries its plus, because the code asked with E+",
        );
        assert_eq!(
            render_scientific(&form, 0.00012, ',').as_deref(),
            Some("1,20E-04"),
            "and a negative exponent its minus",
        );

        let unsigned = scientific("0.00E-00").expect("E- is also a scientific code");
        assert!(!unsigned.always_sign);
        assert_eq!(
            render_scientific(&unsigned, 12_345.678, ',').as_deref(),
            Some("1,23E04"),
            "E- shows only a minus, so a positive exponent shows no sign at all",
        );

        let wide = scientific("0.0E+000").expect("three exponent digits");
        assert_eq!(wide.exponent_digits, 3);
        assert_eq!(
            render_scientific(&wide, 1.5e100, ',').as_deref(),
            Some("1,5E+100"),
        );
        assert_eq!(
            render_scientific(&wide, 12_345.678, ',').as_deref(),
            Some("1,2E+004"),
            "a narrow exponent is padded to the width the code wrote",
        );
    }

    #[test]
    fn a_fixed_denominator_is_used_as_written() {
        let eighths = fraction("# ?/8").expect("eighths");
        assert_eq!(eighths.denominator, Denominator::Fixed(8));
        assert_eq!(render_fraction(&eighths, 2.5).as_deref(), Some("2 4/8"));
        assert_eq!(
            render_fraction(&eighths, 2.3).as_deref(),
            Some("2 2/8"),
            "0.3 is nearer two eighths than three, and the code does not get to reduce",
        );
    }

    #[test]
    fn a_date_code_is_not_a_fraction_even_though_it_has_slashes() {
        assert_eq!(
            fraction("dd/mm/yyyy"),
            None,
            "a slash between letters separates date fields, not a numerator and a denominator",
        );
        assert_eq!(
            fraction("0\"/\"0"),
            None,
            "a quoted slash is the character itself",
        );
        assert_eq!(fraction("0\\/0"), None, "and so is an escaped one");
        assert_eq!(fraction("0.00"), None, "no slash, no fraction");
    }

    #[test]
    fn an_unmixed_fraction_puts_the_whole_value_in_the_numerator() {
        let plain = fraction("??/??").expect("an unmixed code");
        assert!(!plain.mixed);
        assert_eq!(
            render_fraction(&plain, 2.5).as_deref(),
            Some("5/2"),
            "without a whole part, two and a half is five halves",
        );
    }

    #[test]
    fn a_whole_number_under_a_fraction_code_keeps_its_fraction_out_of_the_way() {
        let form = fraction("# ??/??").expect("mixed");
        assert_eq!(
            render_fraction(&form, 3.0).as_deref(),
            Some("3"),
            "three is not three and nought over something",
        );
    }

    #[test]
    fn zero_and_non_finite_values_are_handled_rather_than_guessed() {
        let sci = scientific("0.00E+00").expect("scientific");
        assert_eq!(
            render_scientific(&sci, 0.0, ',').as_deref(),
            Some("0,00E+00"),
            "zero has no logarithm, so its exponent is written as nought",
        );
        for value in [f64::NAN, f64::INFINITY] {
            assert_eq!(render_scientific(&sci, value, ','), None);
            let form = fraction("# ??/??").expect("mixed");
            assert_eq!(render_fraction(&form, value), None);
        }
    }

    #[test]
    fn a_negative_value_keeps_its_sign_in_both_forms() {
        let form = fraction("# ??/??").expect("mixed");
        assert_eq!(
            render_fraction(&form, -std::f64::consts::PI).as_deref(),
            Some("-3 14/99"),
        );
        let sci = scientific("0.00E+00").expect("scientific");
        assert_eq!(
            render_scientific(&sci, -12_345.678, ',').as_deref(),
            Some("-1,23E+04"),
        );
    }

    #[test]
    fn engineering_notation_moves_the_exponent_in_steps() {
        let engineering = scientific("##0.0E+0").expect("three integer placeholders");
        assert_eq!(engineering.mantissa_integer(), 3);
        assert_eq!(
            render_scientific(&engineering, 12_345.678, ',').as_deref(),
            Some("12,3E+3"),
            "the exponent steps by three, so the mantissa carries two integer digits",
        );
    }

    #[test]
    fn scientific_keeps_a_mantissa_at_both_finite_extremes() {
        let form = scientific("0.00E+00").expect("scientific code");
        for (value, expected) in [
            (f64::from_bits(1), "4,94E-324"),
            (-f64::from_bits(1), "-4,94E-324"),
            (f64::MIN_POSITIVE, "2,23E-308"),
            (f64::MAX, "1,80E+308"),
        ] {
            assert_eq!(
                render_scientific(&form, value, ',').as_deref(),
                Some(expected)
            );
        }
    }

    #[test]
    fn scientific_rounding_carries_into_the_exponent() {
        for (code, value, expected) in [
            ("0E+00", 9.99, "1E+01"),
            ("0.0E+00", -9.99, "-1,0E+01"),
            ("0.0E+00", 0.09999, "1,0E-01"),
            ("##0.0E+00", 999.99, "1,0E+03"),
            ("000.0E+00", 999.99, "001,0E+03"),
            ("##0.0E+00", 99.99, "100,0E+00"),
        ] {
            let form = scientific(code).expect("scientific code");
            assert_eq!(
                render_scientific(&form, value, ',').as_deref(),
                Some(expected),
                "value {value} under {code}",
            );
        }
    }
}
