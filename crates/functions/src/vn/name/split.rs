//! Splitting a Vietnamese name into its parts.
//!
//! A Vietnamese name is written family name first, then any middle names, then the given name:
//! in `Nguyễn Văn An`, `An` is the name the person is called by. Sorting a column of names, or
//! addressing somebody properly, means knowing which token is which -- and a spreadsheet that
//! treats the first word as the given name gets a whole country's worth of names backwards.
//!
//! This module does the structural part only, and does it by position, which is the one thing
//! about a Vietnamese name that is reliable. Whether the split is *right* is a separate
//! question with its own answer in [`confidence`](super::confidence): a name can be split
//! correctly by this rule and still be a name the rule does not fit.
//!
//! What this never does is rewrite the name. No diacritics are added, no case is changed, no
//! token is corrected. The parts are the tokens as they were written.

/// A name taken apart, each part exactly as it was written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    pub family: String,
    /// Every token between the family name and the given name, joined with single spaces.
    /// Empty when there is none.
    pub middle: String,
    pub given: String,
}

/// Split a name by position.
///
/// - Three or more tokens: the first is the family name, the last is the given name, and
///   everything between is the middle.
/// - Two tokens: family name and given name, no middle.
/// - One token: the given name, because that is the part a person is called by. The name is
///   reported as uncertain for having too few parts.
/// - Nothing at all: every part empty.
pub fn split(full: &str) -> Parts {
    let tokens: Vec<&str> = full.split_whitespace().collect();
    match tokens.as_slice() {
        [] => Parts::default(),
        [only] => Parts {
            given: (*only).to_string(),
            ..Parts::default()
        },
        [family, given] => Parts {
            family: (*family).to_string(),
            middle: String::new(),
            given: (*given).to_string(),
        },
        [family, middle @ .., given] => Parts {
            family: (*family).to_string(),
            middle: middle.join(" "),
            given: (*given).to_string(),
        },
    }
}

/// The tokens of a name, which is what the confidence signal reads.
pub fn tokens(full: &str) -> Vec<&str> {
    full.split_whitespace().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The conventional three-token name, which is most of them.
    #[test]
    fn a_three_token_name_splits_into_the_three_parts() {
        let parts = split("Nguyễn Văn An");
        assert_eq!(parts.family, "Nguyễn");
        assert_eq!(parts.middle, "Văn");
        assert_eq!(
            parts.given, "An",
            "the given name is the last token, not the first"
        );
    }

    /// Every interior token belongs to the middle. The failure this guards is a split that
    /// takes only the second token and silently drops the rest of the name.
    #[test]
    fn a_many_token_name_puts_every_interior_token_in_the_middle() {
        let parts = split("Nguyễn Thị Thu Hồng Minh");
        assert_eq!(parts.family, "Nguyễn");
        assert_eq!(parts.middle, "Thị Thu Hồng");
        assert_eq!(parts.given, "Minh");
        for token in ["Thị", "Thu", "Hồng"] {
            assert!(parts.middle.contains(token), "{token} was dropped");
        }
    }

    #[test]
    fn a_two_token_name_has_no_middle_part() {
        let parts = split("Lê An");
        assert_eq!(parts.family, "Lê");
        assert!(parts.middle.is_empty());
        assert_eq!(parts.given, "An");
    }

    /// A lone token is the name somebody is called by, so it goes where a given name goes.
    /// Putting it in the family name would make a column of them sort by the wrong thing.
    #[test]
    fn a_single_token_becomes_the_given_name_rather_than_the_family_name() {
        let parts = split("An");
        assert_eq!(parts.given, "An");
        assert!(parts.family.is_empty());
    }

    #[test]
    fn nothing_splits_into_nothing_rather_than_into_a_part_that_is_blank_text() {
        assert_eq!(split(""), Parts::default());
        assert_eq!(split("   \t "), Parts::default());
    }

    /// Extra spacing is not a part of the name, and must not become a part of a part.
    #[test]
    fn surrounding_and_repeated_spacing_is_not_taken_for_a_token() {
        let parts = split("  Trần   Thị  Mai  ");
        assert_eq!(parts.family, "Trần");
        assert_eq!(parts.middle, "Thị");
        assert_eq!(parts.given, "Mai");
    }
}
