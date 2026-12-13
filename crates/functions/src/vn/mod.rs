//! The calculations VietCell adds for Vietnamese, and how they are declared.
//!
//! These are extensions, not parity functions: they carry
//! [`EXTENSION_PREFIX`](crate::spec::EXTENSION_PREFIX), they are counted apart from parity
//! coverage, and a workbook that uses one does not recalculate it elsewhere. That is the
//! trade: the calculation is one a Vietnamese user otherwise does by hand, and the name says
//! plainly where it comes from.

pub mod name;
pub mod words;

use crate::spec::{Arity, FunctionSpec, Kind};

/// The number-to-words function.
///
/// Arguments: the number, then the currency word, whether to close with "chẵn", and whether to
/// leave the first letter lower case.
pub const WORDS: FunctionSpec = FunctionSpec {
    name: "VN.WORDS",
    kind: Kind::Extension,
    arity: Arity::between(1, 4),
    help: "Writes a number out in Vietnamese words, for an amount on an invoice",
};

/// The name-splitting function.
///
/// Arguments: the name, then which part to return.
pub const NAME: FunctionSpec = FunctionSpec {
    name: "VN.NAME",
    kind: Kind::Extension,
    arity: Arity::between(1, 2),
    help: "Splits a Vietnamese name into family, middle and given parts",
};

/// Every extension this crate declares.
pub const SPECS: &[FunctionSpec] = &[WORDS, NAME];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::EXTENSION_PREFIX;

    #[test]
    fn the_declaration_matches_what_the_function_accepts() {
        assert!(WORDS.name.starts_with(EXTENSION_PREFIX));
        assert!(
            WORDS.arity.accepts(1),
            "the number alone is enough to read it out",
        );
        assert!(!WORDS.arity.accepts(5), "there is no fifth option");
    }
}
