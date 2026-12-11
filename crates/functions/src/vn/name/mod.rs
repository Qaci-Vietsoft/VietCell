//! A Vietnamese personal name, taken apart.
//!
//! Three things, kept apart because they can each be wrong on their own: [`split`] decides
//! which token is which by position, [`confidence`] says how much to trust that, and [`join`]
//! puts the parts back. None of them rewrites the name.

pub mod confidence;
pub mod join;
pub mod split;

pub use confidence::{Certainty, Confidence, Reason};
pub use split::Parts;

/// A name split, with the confidence in the split.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Name {
    pub parts: Parts,
    pub confidence: Confidence,
}

/// Take a name apart and judge the result.
///
/// Never fails: a name that does not fit the rule is still split, and the confidence says so.
/// Restoring missing diacritics is explicitly not attempted -- see
/// `docs/vietnamese-functions.md`.
pub fn name(full: &str) -> Name {
    Name {
        parts: split::split(full),
        confidence: confidence::confidence(&split::tokens(full)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_split_and_judged_together() {
        let judged = name("Nguyễn Văn An");
        assert_eq!(judged.parts.given, "An");
        assert!(judged.confidence.is_certain());

        let doubted = name("Tôn Thất Thuyết");
        assert_eq!(doubted.parts.family, "Tôn");
        assert!(!doubted.confidence.is_certain());
    }

    /// The source cell is never rewritten, which is the promise the documentation makes: what
    /// goes in comes back out of the parts unchanged.
    #[test]
    fn taking_a_name_apart_never_changes_it() {
        let full = "nguyễn   thị  HOA";
        let judged = name(full);
        assert_eq!(judged.parts.family, "nguyễn", "case was changed");
        assert_eq!(judged.parts.given, "HOA", "case was changed");
        assert_eq!(join::join(&judged.parts), "nguyễn thị HOA");
    }
}
