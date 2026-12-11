//! Parsing a format code once, however many cells carry it.
//!
//! A column of ten thousand cells sharing one currency code would otherwise parse that code ten
//! thousand times over just to draw a frame. [`Cache`] keys on the code's text and hands out a
//! shared [`Format`] instead of a fresh parse, so the cost of a code is paid once no matter how
//! many cells carry it.

use std::collections::HashMap;
use std::rc::Rc;

use crate::format::{Error, Format};

/// A cache of parsed format codes, keyed by the code's own text.
///
/// Not thread-safe by design: a cache belongs to whatever is rendering, the same way a glyph
/// cache belongs to one renderer rather than being shared and locked across them.
#[derive(Debug, Default)]
pub struct Cache {
    entries: HashMap<String, Rc<Format>>,
}

impl Cache {
    pub fn new() -> Self {
        Self::default()
    }

    /// The parsed form of `code`, parsing it only the first time this cache sees it.
    ///
    /// The returned [`Format`] is shared, not cloned: every caller handed the same code gets a
    /// reference to the one parse rather than a copy of it.
    ///
    /// # Errors
    ///
    /// Whatever [`Format::parse`] returns. A code that fails to parse is not cached, so a cell
    /// whose code is corrected later gets a fresh attempt rather than a remembered failure.
    pub fn get(&mut self, code: &str) -> Result<Rc<Format>, Error> {
        if let Some(found) = self.entries.get(code) {
            return Ok(Rc::clone(found));
        }
        let parsed = Rc::new(Format::parse(code)?);
        self.entries.insert(code.to_owned(), Rc::clone(&parsed));
        Ok(parsed)
    }

    /// How many distinct codes this cache has parsed.
    pub fn parses(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Task 3.3's clause, as a correctness test rather than only as a benchmark: ten thousand
    /// lookups of one code parse it once, and each lookup gets the same parsed value.
    #[test]
    fn ten_thousand_lookups_of_one_code_parse_it_once() {
        let mut cache = Cache::new();
        let code = "#,##0.00";
        for at in 0..10_000 {
            // Built fresh each time, not the same `&str` reused, so the cache cannot be
            // succeeding by pointer identity rather than by the text.
            let built = code.to_owned();
            let format = cache
                .get(&built)
                .unwrap_or_else(|e| panic!("lookup {at} of a code that parses on its own: {e}"));
            assert_eq!(*format, Format::parse(code).expect("the code parses"));
        }
        assert_eq!(
            cache.parses(),
            1,
            "one code, asked for ten thousand times, is one entry",
        );
    }

    #[test]
    fn two_different_codes_are_two_entries() {
        let mut cache = Cache::new();
        cache.get("0.00").expect("parses");
        cache.get("#,##0").expect("parses");
        cache.get("0.00").expect("parses");
        assert_eq!(cache.parses(), 2);
    }

    #[test]
    fn a_code_that_fails_to_parse_is_not_cached() {
        let mut cache = Cache::new();
        assert!(cache.get("0;0;0;@;0").is_err(), "five sections is refused");
        assert!(
            cache.is_empty(),
            "a failed parse must not occupy a cache slot a later, corrected code could use",
        );
    }

    #[test]
    fn two_lookups_of_the_same_code_share_the_allocation() {
        let mut cache = Cache::new();
        let first = cache.get("#,##0").expect("parses");
        let second = cache.get("#,##0").expect("parses");
        assert!(
            Rc::ptr_eq(&first, &second),
            "the second lookup must hand back the same allocation, not an equal copy of it",
        );
    }
}
