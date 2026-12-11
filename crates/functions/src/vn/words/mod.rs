//! An amount written out in Vietnamese words.
//!
//! Every Vietnamese invoice carries the amount twice: in figures, and written out in words on
//! the line that begins "Bằng chữ". The second one is done by hand, or by an add-in of unknown
//! provenance, in every spreadsheet in the country. This is that line.
//!
//! The work is split by what can go wrong. [`bounds`] decides what is readable at all and what
//! to do with a fraction; [`groups`] walks the number three digits at a time and names each
//! magnitude; [`irregular`] holds the four places where Vietnamese does not read a digit by its
//! own name; [`options`] is what the caller chooses.

pub mod bounds;
pub mod groups;
pub mod irregular;
pub mod options;

pub use bounds::WordsError;
pub use options::{Capitalize, Options};

/// Write `value` out in Vietnamese words.
///
/// # Errors
///
/// [`WordsError`] when the number is not finite, is past [`bounds::MAGNITUDE_LIMIT`], or is
/// negative with the options not allowing one.
pub fn words(value: f64, options: &Options<'_>) -> Result<String, WordsError> {
    let parts = bounds::split(value, options)?;
    let mut spoken: Vec<String> = Vec::with_capacity(8);
    if parts.negative {
        spoken.push(bounds::NEGATIVE_WORD.to_string());
    }
    spoken.push(groups::read(parts.whole));
    if !parts.fraction.is_empty() {
        spoken.push(bounds::DECIMAL_WORD.to_string());
        for digit in &parts.fraction {
            spoken.push(irregular::digit(*digit).to_string());
        }
    }
    options::trailing(&mut spoken, options);
    Ok(options::capitalize(spoken.join(" "), options.capitalize))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line this function exists for.
    #[test]
    fn an_invoice_amount_reads_as_an_invoice_line() {
        let text = words(1_250_000.0, &Options::invoice()).expect("a readable amount");
        assert_eq!(text, "Một triệu hai trăm năm mươi nghìn đồng chẵn");
    }

    #[test]
    fn the_currency_and_closing_words_come_after_the_number_in_that_order() {
        let text = words(100.0, &Options::invoice()).expect("readable");
        let currency = text.find(options::DONG).unwrap_or_default();
        let closing = text.find(options::CLOSING_WORD).unwrap_or_default();
        assert!(
            currency < closing,
            "the currency is named before the amount is closed: {text}",
        );
        let plain = words(100.0, &Options::plain()).expect("readable");
        assert_eq!(plain, "một trăm", "neither word appears unasked");
    }

    /// A fraction is read where it belongs: after the whole number and before the currency,
    /// because the fraction is part of the amount and the currency names the whole thing.
    #[test]
    fn a_fraction_is_read_between_the_number_and_the_currency() {
        let text = words(1.5, &Options::default().with_currency(options::DONG))
            .expect("a readable amount");
        assert_eq!(text, "Một phẩy năm đồng");
    }

    #[test]
    fn a_negative_amount_is_marked_at_the_front_when_it_is_allowed_at_all() {
        let allowed = Options {
            allow_negative: true,
            ..Options::plain()
        };
        let text = words(-21.0, &allowed).expect("allowed");
        assert_eq!(text, "âm hai mươi mốt");
        assert_eq!(
            words(-21.0, &Options::plain()),
            Err(WordsError::NegativeRefused),
        );
    }

    #[test]
    fn an_empty_cell_reads_as_zero_rather_than_as_nothing() {
        let text = words(0.0, &Options::invoice()).expect("readable");
        assert_eq!(text, "Không đồng chẵn");
    }
}
