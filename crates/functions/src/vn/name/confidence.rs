//! How much to trust a split.
//!
//! [`split`](super::split) always produces an answer, because position is the only rule a
//! Vietnamese name reliably follows. But some names do not fit that rule, and the honest thing
//! is to say so rather than to hand back a confident answer somebody then sorts a payroll by.
//!
//! Three things make a split uncertain, and each is reported with its reason:
//!
//! - **Too few parts.** One token cannot be taken apart.
//! - **A possible compound family name.** Two different names look like this. Some family
//!   names are two tokens in their own right -- `Tôn Thất Thuyết`, `Nguyễn Phúc Ánh` -- and a
//!   child given both parents' family names has two as well. Position cannot tell either from
//!   `Trần Văn Nam`, where the second token is a middle name, so the split follows the
//!   documented rule -- the first token is the family name -- and says it may be wrong.
//! - **A family name nobody recognises.** Not an error: Vietnam has family names outside any
//!   list, and names get entered in a hurry. It is a signal that the first token may not be a
//!   family name at all, which is exactly when a person should look.
//!
//! Matching ignores case and accents, through `vietcell_core::ord`, so `NGUYEN` and `Nguyễn`
//! are the same name -- a column typed without diacritics still gets the signal.

use vietcell_core::ord::search_key;

/// Family names common enough that seeing one is evidence.
///
/// Common knowledge, not a corpus: these are the family names anyone in Vietnam can list, and
/// the list is used only as a signal, never to reject a name. It being incomplete is expected
/// and is why an unrecognised family name is a remark rather than a refusal.
const COMMON_FAMILY_NAMES: &[&str] = &[
    "Nguyễn", "Trần", "Lê", "Phạm", "Hoàng", "Huỳnh", "Phan", "Vũ", "Võ", "Đặng", "Bùi", "Đỗ",
    "Hồ", "Ngô", "Dương", "Lý", "Đinh", "Đoàn", "Trương", "Tạ", "Lương", "Mai", "Cao", "Chu",
    "Thái", "Lâm", "Quách", "Tôn", "Hà", "Kiều", "Vương", "Nghiêm", "Trịnh", "Tô", "Lại", "Hứa",
    "Tăng", "Khổng", "Chử", "Ông",
];

/// Family names that are two tokens in their own right.
///
/// Short on purpose: each pair here is a family name somebody is actually called, mostly from
/// the Nguyễn dynasty's branches, and a pair that is merely plausible would turn the signal
/// into noise. As with the list above, this is used only to raise a doubt.
const COMPOUND_FAMILY_NAMES: &[[&str; 2]] = &[
    ["Tôn", "Thất"],
    ["Tôn", "Nữ"],
    ["Nguyễn", "Phúc"],
    ["Hoàng", "Phủ"],
    ["Công", "Tằng"],
    ["Đặng", "Trần"],
    ["Trần", "Lê"],
];

/// Whether the split can be relied on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Certainty {
    #[default]
    Certain,
    Uncertain,
}

/// Why a split is uncertain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// One token, or none: there is nothing to take apart.
    TooFewParts,
    /// The family name may be both of the first two tokens: either because the pair is a
    /// compound family name, or because the second token is a family name in its own right and
    /// the person carries one from each parent.
    PossibleCompoundFamilyName,
    /// The first token is not a family name this list knows.
    FamilyNameNotRecognised,
}

impl Reason {
    /// What to tell the person looking at the cell.
    pub const fn explanation(self) -> &'static str {
        match self {
            Self::TooFewParts => "the name has too few parts to split",
            Self::PossibleCompoundFamilyName => {
                "the family name may be both of the first two tokens"
            }
            Self::FamilyNameNotRecognised => "the first token is not a recognised family name",
        }
    }
}

/// The confidence in a split, and every reason behind it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Confidence {
    pub certainty: Certainty,
    pub reasons: Vec<Reason>,
}

impl Confidence {
    pub fn is_certain(&self) -> bool {
        self.certainty == Certainty::Certain
    }
}

/// Whether these two tokens together are a family name in their own right.
fn is_compound_family_name(first: &str, second: &str) -> bool {
    let (first, second) = (search_key(first, true), search_key(second, true));
    !first.is_empty()
        && !second.is_empty()
        && COMPOUND_FAMILY_NAMES
            .iter()
            .any(|[a, b]| search_key(a, true) == first && search_key(b, true) == second)
}

fn is_common_family_name(token: &str) -> bool {
    let key = search_key(token, true);
    !key.is_empty()
        && COMMON_FAMILY_NAMES
            .iter()
            .any(|known| search_key(known, true) == key)
}

/// Judge a split by the tokens it came from.
pub fn confidence(tokens: &[&str]) -> Confidence {
    let mut reasons = Vec::new();
    match tokens {
        [] | [_] => reasons.push(Reason::TooFewParts),
        [family, rest @ ..] => {
            if !is_common_family_name(family) {
                reasons.push(Reason::FamilyNameNotRecognised);
            }
            // A doubt either way: the two tokens are a compound family name, or the second
            // token is a family name of its own and the person carries both parents'. Only
            // when a given name is still left afterwards -- in "Lê An", "An" is the given
            // name and nothing remains, so there is no compound reading to doubt.
            if let [second, _, ..] = rest
                && (is_compound_family_name(family, second) || is_common_family_name(second))
            {
                reasons.push(Reason::PossibleCompoundFamilyName);
            }
        }
    }
    Confidence {
        certainty: if reasons.is_empty() {
            Certainty::Certain
        } else {
            Certainty::Uncertain
        },
        reasons,
    }
}

#[cfg(test)]
mod tests {
    use super::super::split;
    use super::*;

    /// The scenario the requirement names: a compound family name is split by the documented
    /// rule **and** reported as uncertain. Both halves matter -- an answer with no warning
    /// would be trusted, and a warning with no answer would be useless.
    #[test]
    fn a_compound_family_name_is_split_by_the_rule_and_reported_as_uncertain() {
        let full = "Tôn Thất Thuyết";
        let parts = split::split(full);
        assert_eq!(
            parts.family, "Tôn",
            "the documented rule takes the first token"
        );
        assert_eq!(parts.given, "Thuyết");

        let judged = confidence(&split::tokens(full));
        assert!(!judged.is_certain());
        assert!(
            judged.reasons.contains(&Reason::PossibleCompoundFamilyName),
            "the reason must say which doubt it is: {:?}",
            judged.reasons,
        );
    }

    /// The other scenario: a single token goes to the given name with the too-few-parts reason.
    #[test]
    fn a_single_token_name_is_reported_as_having_too_few_parts() {
        let parts = split::split("An");
        assert_eq!(parts.given, "An");
        let judged = confidence(&split::tokens("An"));
        assert_eq!(judged.reasons, [Reason::TooFewParts]);
        assert!(!judged.is_certain());
    }

    #[test]
    fn an_ordinary_name_is_certain_with_no_reasons_to_report() {
        let judged = confidence(&split::tokens("Nguyễn Văn An"));
        assert!(judged.is_certain());
        assert!(judged.reasons.is_empty());
    }

    /// A middle name that is not a family name raises no doubt, which is what keeps the signal
    /// worth reading: `Văn` and `Thị` are the commonest middle names in the country.
    #[test]
    fn a_middle_name_that_is_not_a_family_name_raises_no_compound_doubt() {
        for full in ["Trần Văn Nam", "Phạm Thị Hoa", "Lê Minh Quân"] {
            let judged = confidence(&split::tokens(full));
            assert!(
                !judged.reasons.contains(&Reason::PossibleCompoundFamilyName),
                "{full} should raise no compound doubt: {:?}",
                judged.reasons,
            );
        }
    }

    /// A two-token name has no compound reading to doubt: taking both tokens for the family
    /// name would leave nobody with a given name.
    #[test]
    fn a_two_token_name_raises_no_compound_doubt_even_when_both_are_family_names() {
        let judged = confidence(&split::tokens("Lê Vũ"));
        assert!(
            !judged.reasons.contains(&Reason::PossibleCompoundFamilyName),
            "{:?}",
            judged.reasons,
        );
        assert!(judged.is_certain());
    }

    /// The signal has to survive a column typed without diacritics, which is how a great many
    /// name columns arrive.
    #[test]
    fn the_family_name_is_recognised_without_diacritics_and_in_any_case() {
        for family in ["Nguyễn", "Nguyen", "NGUYEN", "nguyen"] {
            assert!(
                is_common_family_name(family),
                "{family} should be recognised",
            );
        }
        assert!(!is_common_family_name("Zzyzx"));
        assert!(!is_common_family_name(""));
    }

    #[test]
    fn an_unrecognised_family_name_is_a_remark_rather_than_a_refusal() {
        let full = "Zzyzx Văn An";
        let parts = split::split(full);
        assert_eq!(parts.family, "Zzyzx", "the split still happens");
        let judged = confidence(&split::tokens(full));
        assert!(judged.reasons.contains(&Reason::FamilyNameNotRecognised));
    }

    /// The two ways a family name can be two tokens, each raising the doubt for its own
    /// reason. Without the pair list the first of these reads as certain, because `Thất` is
    /// not a family name on its own.
    #[test]
    fn both_kinds_of_two_token_family_name_raise_the_doubt() {
        for full in ["Tôn Thất Thuyết", "Nguyễn Phúc Ánh", "Công Tằng Tôn Nữ Mai"] {
            let judged = confidence(&split::tokens(full));
            assert!(
                judged.reasons.contains(&Reason::PossibleCompoundFamilyName),
                "{full} is a compound family name: {:?}",
                judged.reasons,
            );
        }
        // Both parents' family names, neither pair a compound one.
        let judged = confidence(&split::tokens("Nguyễn Trần Minh Anh"));
        assert!(judged.reasons.contains(&Reason::PossibleCompoundFamilyName));
    }

    #[test]
    fn every_reason_can_say_what_it_means() {
        for reason in [
            Reason::TooFewParts,
            Reason::PossibleCompoundFamilyName,
            Reason::FamilyNameNotRecognised,
        ] {
            assert!(!reason.explanation().is_empty());
        }
    }
}
