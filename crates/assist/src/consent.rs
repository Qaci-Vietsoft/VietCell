//! Per-category consent: whether the user has been shown, and has agreed to, what a task of
//! this data category would send -- this session only, nothing persisted across a restart.
//!
//! One category exists today: [`DataCategory::Structure`] -- headers, function names and
//! defined names, which is everything a formula draft currently sends (`crates/assist/src/
//! draft.rs`'s `Context` has no field for a cell's own value). The type is shaped so a second,
//! wider category such as cell values can be added later as another enum variant without
//! reshaping [`Consent`] itself: each category tracks its own confirmed bit, independently of
//! every other one, which is exactly what "a wider category asks again" needs.
//!
//! This module is a pure state machine -- no UI, no network, no I/O. The disclosure dialog that
//! shows the provider and the payload before confirming lives above this, in `vietcell-ui`.

use std::collections::BTreeSet;

/// A category of data a task might send. More will be added as later tasks need them; see the
/// module doc for why that is additive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DataCategory {
    /// Headers, function names, defined names and other shape -- never a cell's own value.
    Structure,
}

/// Which data categories the user has already seen the disclosure for and confirmed, this
/// session. Starts with nothing confirmed: the first request in any category must show its
/// disclosure before anything is sent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Consent {
    confirmed: BTreeSet<DataCategory>,
}

impl Consent {
    /// Whether `category` still needs its disclosure shown before a request carrying it may be
    /// sent. `true` until [`Consent::confirm`] is called for that category, and `true` again
    /// after [`Consent::decline`].
    pub fn needs_disclosure(&self, category: DataCategory) -> bool {
        !self.confirmed.contains(&category)
    }

    /// Record that the user has seen `category`'s disclosure and agreed to proceed. Only this
    /// category is affected -- confirming `Structure` does not confirm a wider category added
    /// later, which is the mechanism behind "a wider payload asks again".
    pub fn confirm(&mut self, category: DataCategory) {
        self.confirmed.insert(category);
    }

    /// The user declined at the disclosure for `category`. The category reverts to needing
    /// disclosure again; the caller is responsible for reporting the task itself as cancelled
    /// and for not sending anything.
    pub fn decline(&mut self, category: DataCategory) {
        self.confirmed.remove(&category);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh session has confirmed nothing: the first request of a category must disclose.
    #[test]
    fn a_fresh_consent_needs_disclosure_for_every_category() {
        let consent = Consent::default();
        assert!(consent.needs_disclosure(DataCategory::Structure));
    }

    /// Once confirmed, the same category no longer asks -- until something declines it again.
    #[test]
    fn confirming_a_category_stops_it_asking_again() {
        let mut consent = Consent::default();
        consent.confirm(DataCategory::Structure);
        assert!(!consent.needs_disclosure(DataCategory::Structure));
    }

    /// Declining leaves the category exactly as unconfirmed as it started: nothing was sent,
    /// and the next request in that category discloses again rather than being remembered as
    /// already agreed to.
    #[test]
    fn declining_leaves_the_category_needing_disclosure() {
        let mut consent = Consent::default();
        consent.confirm(DataCategory::Structure);
        consent.decline(DataCategory::Structure);
        assert!(
            consent.needs_disclosure(DataCategory::Structure),
            "declining must not leave the category looking agreed-to",
        );
    }

    /// Confirming one category never confirms another: the mechanism "a wider payload asks
    /// again" relies on each category's bit being independent of every other one.
    #[test]
    fn categories_are_independent() {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        enum Wider {
            Structure,
            Values,
        }
        // `Consent` itself has one category today; this test demonstrates the independence
        // property the real type relies on using a local two-variant stand-in, since adding a
        // second real category is later work this one is deliberately shaped to not block.
        let mut confirmed = BTreeSet::new();
        confirmed.insert(Wider::Structure);
        assert!(confirmed.contains(&Wider::Structure));
        assert!(!confirmed.contains(&Wider::Values));
    }
}
