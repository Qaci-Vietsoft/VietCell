//! What this function refuses, and what it does with a fraction.
//!
//! Both answers are stated rather than left to happen. A reading that quietly drops the
//! fraction of an amount, or that reads a number the sheet does not actually hold, is worse
//! than a refusal: the person copies it onto an invoice and never learns it was wrong.

use super::options::Options;

/// The largest magnitude that can be read out.
///
/// 2^53. Past this a `f64` no longer holds every whole number, so the digits that would be
/// read out are not the digits anyone entered -- the reading would be a confident statement
/// about a number the sheet never had. The limit is where the storage stops being exact, not a
/// number chosen for roundness.
pub const MAGNITUDE_LIMIT: f64 = 9_007_199_254_740_992.0;

/// How many decimal places of a fraction are read.
///
/// Four. Beyond this a `f64` carries the artefacts of its own arithmetic -- 0.1 plus 0.2 is
/// not exactly 0.3 -- and reading those out loud would be reading noise.
pub const FRACTION_DIGITS: u32 = 4;

/// The word that introduces the fractional part.
pub const DECIMAL_WORD: &str = "phẩy";

/// The word that marks a negative amount, when the options allow one.
pub const NEGATIVE_WORD: &str = "âm";

/// Why a number could not be read out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WordsError {
    /// Not a number at all: infinity, or the result of an undefined calculation.
    NotANumber,
    /// Past [`MAGNITUDE_LIMIT`].
    TooLarge { limit: f64 },
    /// Negative, with the options not allowing one.
    NegativeRefused,
}

impl std::fmt::Display for WordsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotANumber => f.write_str("only a finite number can be written out in words"),
            Self::TooLarge { limit } => write!(
                f,
                "a number written out in words must be no larger than {limit:.0}, \
                 beyond which the stored value is no longer exact",
            ),
            Self::NegativeRefused => {
                f.write_str("the number is negative; turn on the negative option to read it")
            }
        }
    }
}

impl std::error::Error for WordsError {}

/// A number taken apart into the pieces the reading needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parts {
    pub negative: bool,
    pub whole: u64,
    /// The fractional digits to read, most significant first, with trailing zeros already
    /// dropped. Empty when there is no fraction left to read.
    pub fraction: Vec<u8>,
}

/// Take a number apart, refusing what cannot be read.
///
/// The fraction is rounded to [`FRACTION_DIGITS`] places, half away from zero. Rounding that
/// carries into the whole number carries properly: 1.99999 is two, not one and a fraction of
/// ten thousand ten-thousandths.
///
/// # Errors
///
/// [`WordsError`] for a non-finite number, one past [`MAGNITUDE_LIMIT`], or a negative one the
/// options do not allow.
pub fn split(value: f64, options: &Options<'_>) -> Result<Parts, WordsError> {
    if !value.is_finite() {
        return Err(WordsError::NotANumber);
    }
    let magnitude = value.abs();
    // -0.0 is zero, and reading "âm không" for it would be nonsense.
    let negative = value.is_sign_negative() && magnitude > 0.0;
    if negative && !options.allow_negative {
        return Err(WordsError::NegativeRefused);
    }
    if magnitude > MAGNITUDE_LIMIT {
        return Err(WordsError::TooLarge {
            limit: MAGNITUDE_LIMIT,
        });
    }

    let scale = 10f64.powi(FRACTION_DIGITS as i32);
    let mut whole = magnitude.trunc() as u64;
    let mut scaled = (magnitude.fract() * scale).round() as u64;
    if scaled >= scale as u64 {
        whole = whole.saturating_add(1);
        scaled = 0;
    }

    let mut fraction = Vec::new();
    if scaled > 0 {
        let mut digits = Vec::with_capacity(FRACTION_DIGITS as usize);
        let mut rest = scaled;
        for _ in 0..FRACTION_DIGITS {
            digits.push((rest % 10) as u8);
            rest /= 10;
        }
        digits.reverse();
        // Trailing zeros are not spoken: 1.50 is "một phẩy năm".
        while digits.last() == Some(&0) {
            digits.pop();
        }
        fraction = digits;
    }

    Ok(Parts {
        negative,
        whole,
        fraction,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scenario the requirement names: a fraction must be dealt with as documented, not
    /// dropped without a word.
    #[test]
    fn a_fraction_is_kept_rather_than_dropped() {
        let parts = split(1.5, &Options::default()).expect("one and a half is readable");
        assert_eq!(parts.whole, 1);
        assert_eq!(parts.fraction, [5], "the half is still there to read");
    }

    #[test]
    fn a_fraction_is_rounded_to_the_documented_places_and_trailing_zeros_are_not_spoken() {
        let quarter = split(0.25, &Options::default()).expect("a readable quarter");
        assert_eq!(quarter.fraction, [2, 5]);
        let padded = split(2.5000, &Options::default()).expect("a readable half");
        assert_eq!(padded.fraction, [5], "1.50 reads as one phẩy five");
        let beyond = split(1.000_01, &Options::default()).expect("readable");
        assert_eq!(
            beyond.fraction,
            Vec::<u8>::new(),
            "past the documented places there is nothing left to read",
        );
        assert_eq!(beyond.whole, 1);
    }

    /// Rounding that reaches one whole has to become one whole, or 1.99999 would be read as
    /// one and a fraction that no longer exists.
    #[test]
    fn a_fraction_that_rounds_up_to_one_carries_into_the_whole_number() {
        let parts = split(1.99999, &Options::default()).expect("readable");
        assert_eq!(parts.whole, 2);
        assert!(parts.fraction.is_empty());
    }

    /// The limit is where the stored number stops being exact, and the refusal says so.
    #[test]
    fn a_number_past_the_limit_is_refused_with_the_limit_named() {
        let over = MAGNITUDE_LIMIT * 2.0;
        let error = split(over, &Options::default()).expect_err("past the limit");
        assert_eq!(
            error,
            WordsError::TooLarge {
                limit: MAGNITUDE_LIMIT
            },
        );
        assert!(
            error.to_string().contains("9007199254740992"),
            "the message must name the limit: {error}",
        );
        assert!(
            split(MAGNITUDE_LIMIT, &Options::default()).is_ok(),
            "the limit itself is still exact and still readable",
        );
    }

    #[test]
    fn a_negative_number_is_refused_unless_the_options_allow_it() {
        assert_eq!(
            split(-5.0, &Options::default()),
            Err(WordsError::NegativeRefused),
        );
        let allowed = Options {
            allow_negative: true,
            ..Options::default()
        };
        let parts = split(-5.0, &allowed).expect("allowed");
        assert!(parts.negative);
        assert_eq!(parts.whole, 5);
    }

    /// Negative zero is zero. Reading "âm không" would invent a distinction the number does
    /// not have, and refusing it would refuse a cell holding nothing.
    #[test]
    fn negative_zero_is_read_as_zero_rather_than_refused() {
        let parts = split(-0.0, &Options::default()).expect("zero is readable");
        assert!(!parts.negative);
        assert_eq!(parts.whole, 0);
    }

    #[test]
    fn what_is_not_a_number_is_refused_rather_than_read() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                split(value, &Options::default()),
                Err(WordsError::NotANumber),
            );
        }
    }
}
