//! What the caller can change about the reading.
//!
//! The defaults are the invoice: that is what this function is for. An amount written out in
//! words on a Vietnamese invoice starts with a capital letter, so capitalization is on unless
//! the caller turns it off; the currency and the closing word are not assumed, because only
//! the person filling in the invoice knows which currency it is in.

/// The word that closes an amount to say it is exact, as invoices write it.
pub const CLOSING_WORD: &str = "chẵn";

/// Vietnamese đồng, the currency this is most often wanted for.
pub const DONG: &str = "đồng";

/// What to do with the first letter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Capitalize {
    /// "Một trăm nghìn" -- an amount on its own line.
    #[default]
    First,
    /// "một trăm nghìn" -- the reading dropped into the middle of a sentence.
    None,
}

/// How to read the number.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options<'a> {
    pub capitalize: Capitalize,
    /// The currency word to end with, such as [`DONG`]. `None` reads the number alone.
    pub currency: Option<&'a str>,
    /// Whether to end with [`CLOSING_WORD`].
    pub closing: bool,
    /// Whether a negative number is read with "âm" rather than refused. Off by default: on an
    /// invoice a negative amount is far more often a mistake in the sheet than an amount
    /// somebody meant to write out in words.
    pub allow_negative: bool,
}

impl<'a> Options<'a> {
    /// The reading an invoice line wants: capitalised, in đồng, closed as exact.
    pub fn invoice() -> Self {
        Self {
            capitalize: Capitalize::First,
            currency: Some(DONG),
            closing: true,
            allow_negative: false,
        }
    }

    /// The number alone, lower case, for a reading used inside a sentence.
    pub fn plain() -> Self {
        Self {
            capitalize: Capitalize::None,
            ..Self::default()
        }
    }

    pub fn with_currency(mut self, word: &'a str) -> Self {
        self.currency = Some(word);
        self
    }
}

/// Add the currency and closing words, in the order an invoice writes them.
pub fn trailing(words: &mut Vec<String>, options: &Options<'_>) {
    if let Some(currency) = options.currency.map(str::trim).filter(|c| !c.is_empty()) {
        words.push(currency.to_string());
    }
    if options.closing {
        words.push(CLOSING_WORD.to_string());
    }
}

/// Apply the capitalization choice.
///
/// The first character, not the first byte: a reading can begin with a letter that is more
/// than one byte long, and `đồng` is the obvious one.
pub fn capitalize(text: String, choice: Capitalize) -> String {
    if choice == Capitalize::None {
        return text;
    }
    let mut chars = text.chars();
    match chars.next() {
        None => text,
        Some(first) => {
            let mut out = String::with_capacity(text.len() + 4);
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The currency word ends the reading, and the closing word appears only when asked for:
    /// "chẵn" on an amount that is not exact would be a false statement about the money.
    #[test]
    fn the_currency_word_ends_the_reading_and_the_closing_word_is_opt_in() {
        let mut words = vec!["một".to_string(), "trăm".to_string()];
        trailing(&mut words, &Options::default().with_currency(DONG));
        assert_eq!(words.last().map(String::as_str), Some(DONG));
        assert!(!words.iter().any(|w| w == CLOSING_WORD));

        let mut closed = vec!["một".to_string()];
        trailing(
            &mut closed,
            &Options {
                currency: Some(DONG),
                closing: true,
                ..Options::default()
            },
        );
        assert_eq!(closed, ["một", DONG, CLOSING_WORD]);
    }

    #[test]
    fn no_currency_adds_no_word_and_neither_does_an_empty_one() {
        let mut words = vec!["năm".to_string()];
        trailing(&mut words, &Options::plain());
        assert_eq!(words, ["năm"]);
        trailing(&mut words, &Options::default().with_currency("   "));
        assert_eq!(words, ["năm"], "whitespace is not a currency");
    }

    /// Capitalising has to work on a letter that is several bytes long, which is most of the
    /// interesting ones in Vietnamese.
    #[test]
    fn capitalising_lifts_the_first_character_and_leaves_the_rest_alone() {
        assert_eq!(
            capitalize("một trăm".to_string(), Capitalize::First),
            "Một trăm",
        );
        assert_eq!(
            capitalize("đồng".to_string(), Capitalize::First),
            "Đồng",
            "a multi-byte first letter must not be cut in half",
        );
        assert_eq!(
            capitalize("một trăm".to_string(), Capitalize::None),
            "một trăm",
        );
        assert_eq!(capitalize(String::new(), Capitalize::First), "");
    }

    #[test]
    fn the_invoice_defaults_are_the_ones_an_invoice_needs() {
        let options = Options::invoice();
        assert_eq!(options.currency, Some(DONG));
        assert!(options.closing);
        assert_eq!(options.capitalize, Capitalize::First);
        assert!(
            !options.allow_negative,
            "a negative amount on an invoice is a mistake worth reporting",
        );
    }
}
