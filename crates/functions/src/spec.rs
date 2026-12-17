//! What the library declares about a function, and the rule that keeps the two kinds apart.
//!
//! A reader looking at a formula has to be able to tell, from the name alone, whether it will
//! still calculate in another application. That is what the prefix is for, and why declaring a
//! function of one kind under the other kind's spelling is refused here rather than accepted
//! and reported later.

use vietcell_i18n::t;

/// The prefix every VietCell extension function carries.
///
/// A leading dot segment, because published function names use dots inside a name
/// (`NORM.DIST`) and never as a leading namespace, so nothing a parity function is called can
/// begin with this.
pub const EXTENSION_PREFIX: &str = "VN.";

/// Whether a function is one a spreadsheet user expects to find, or one VietCell adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Named and behaving as the published function of that name.
    Parity,
    /// A VietCell addition. Carries [`EXTENSION_PREFIX`], does not recalculate elsewhere, and
    /// is counted apart from parity coverage.
    Extension,
}

/// How many arguments a function takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arity {
    pub least: usize,
    /// `None` for a function that takes any number beyond `least`.
    pub most: Option<usize>,
}

impl Arity {
    pub const fn exactly(count: usize) -> Self {
        Self {
            least: count,
            most: Some(count),
        }
    }

    pub const fn between(least: usize, most: usize) -> Self {
        Self {
            least,
            most: Some(most),
        }
    }

    pub const fn at_least(least: usize) -> Self {
        Self { least, most: None }
    }

    pub fn accepts(&self, count: usize) -> bool {
        count >= self.least && self.most.is_none_or(|most| count <= most)
    }
}

/// One function, as the library declares it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub kind: Kind,
    pub arity: Arity,
    /// English help text, which is also its translation key, so the interface shows it in the
    /// interface language.
    pub help: &'static str,
}

/// Why a declaration was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpecError {
    /// An extension declared without [`EXTENSION_PREFIX`]: a reader could not tell it apart
    /// from a function that calculates everywhere.
    ExtensionWithoutPrefix { name: String },
    /// A parity function declared with the extension prefix: the name would claim to be ours
    /// when the behaviour is the published one.
    ParityWithPrefix { name: String },
    /// Two declarations of the same name.
    Duplicate { name: String },
    /// A name with no body, or help with no text: neither can be shown to anyone.
    Empty { name: String },
}

impl std::fmt::Display for SpecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ExtensionWithoutPrefix { name } => write!(
                f,
                "the extension function {name} must be named with the {EXTENSION_PREFIX} prefix",
            ),
            Self::ParityWithPrefix { name } => write!(
                f,
                "{name} carries the extension prefix but is declared as a parity function",
            ),
            Self::Duplicate { name } => write!(f, "{name} is declared more than once"),
            Self::Empty { name } => write!(f, "a function needs a name and help text: {name:?}"),
        }
    }
}

impl std::error::Error for SpecError {}

/// Every function the library declares.
#[derive(Clone, Debug, Default)]
pub struct Catalogue {
    entries: Vec<FunctionSpec>,
}

impl Catalogue {
    /// Declare a function.
    ///
    /// # Errors
    ///
    /// [`SpecError`] when the name and the kind disagree, the name repeats, or either the name
    /// or the help text is empty.
    pub fn declare(&mut self, spec: FunctionSpec) -> Result<(), SpecError> {
        if spec.name.is_empty() || spec.help.is_empty() {
            return Err(SpecError::Empty {
                name: spec.name.to_string(),
            });
        }
        let prefixed = spec.name.starts_with(EXTENSION_PREFIX);
        match (spec.kind, prefixed) {
            (Kind::Extension, false) => {
                return Err(SpecError::ExtensionWithoutPrefix {
                    name: spec.name.to_string(),
                });
            }
            (Kind::Parity, true) => {
                return Err(SpecError::ParityWithPrefix {
                    name: spec.name.to_string(),
                });
            }
            _ => {}
        }
        if self.entries.iter().any(|e| e.name == spec.name) {
            return Err(SpecError::Duplicate {
                name: spec.name.to_string(),
            });
        }
        self.entries.push(spec);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&FunctionSpec> {
        self.entries.iter().find(|e| e.name == name)
    }

    /// Every declaration, in the order they were made.
    pub fn entries(&self) -> &[FunctionSpec] {
        &self.entries
    }

    /// Only the functions of one kind, which is how the coverage report counts them apart.
    pub fn of_kind(&self, kind: Kind) -> impl Iterator<Item = &FunctionSpec> + '_ {
        self.entries.iter().filter(move |e| e.kind == kind)
    }

    /// The parity and extension counts, which must not be added together: one measures how
    /// much of the published library VietCell covers, the other how much VietCell adds.
    pub fn counts(&self) -> (usize, usize) {
        (
            self.of_kind(Kind::Parity).count(),
            self.of_kind(Kind::Extension).count(),
        )
    }
}

/// The library as it stands.
///
/// # Errors
///
/// [`SpecError`] if a declaration is inconsistent, which is a mistake in the declarations
/// themselves and is surfaced rather than quietly dropped.
pub fn catalogue() -> Result<Catalogue, SpecError> {
    let mut catalogue = Catalogue::default();
    for spec in crate::vn::SPECS {
        catalogue.declare(*spec)?;
    }
    Ok(catalogue)
}

/// Help text the interface looks up at display time rather than from a literal here.
const _: &[&str] = &[
    t!("Writes a number out in Vietnamese words, for an amount on an invoice"),
    t!("Splits a Vietnamese name into family, middle and given parts"),
    t!("Converts a date to the Vietnamese lunar calendar"),
    t!("Converts a Vietnamese lunar date back to a calendar date"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The listing has to let a reader tell the two kinds apart, because only one of them
    /// still calculates in another application.
    #[test]
    fn every_extension_is_listed_with_its_prefix_and_marked_as_an_extension() {
        let catalogue = catalogue().expect("the declarations are consistent");
        let extensions: Vec<_> = catalogue.of_kind(Kind::Extension).collect();
        assert!(
            !extensions.is_empty(),
            "the library declares at least one extension",
        );
        for spec in extensions {
            assert!(
                spec.name.starts_with(EXTENSION_PREFIX),
                "{} is listed as an extension without the prefix",
                spec.name,
            );
            assert_ne!(spec.kind, Kind::Parity);
        }
    }

    /// The counts measure two different things, so one must never be inflated by the other.
    #[test]
    fn the_two_kinds_are_counted_apart() {
        let mut catalogue = Catalogue::default();
        catalogue
            .declare(FunctionSpec {
                name: "SUM",
                kind: Kind::Parity,
                arity: Arity::at_least(1),
                help: "Adds its arguments",
            })
            .expect("a parity declaration");
        catalogue
            .declare(FunctionSpec {
                name: "VN.WORDS",
                kind: Kind::Extension,
                arity: Arity::between(1, 4),
                help: "Writes a number out in Vietnamese words",
            })
            .expect("an extension declaration");
        assert_eq!(catalogue.counts(), (1, 1));
    }

    #[test]
    fn a_name_and_a_kind_that_disagree_are_refused() {
        let mut catalogue = Catalogue::default();
        let unprefixed = FunctionSpec {
            name: "VNWORDS",
            kind: Kind::Extension,
            arity: Arity::exactly(1),
            help: "help",
        };
        assert_eq!(
            catalogue.declare(unprefixed),
            Err(SpecError::ExtensionWithoutPrefix {
                name: "VNWORDS".into()
            }),
        );
        let claiming = FunctionSpec {
            name: "VN.SUM",
            kind: Kind::Parity,
            arity: Arity::exactly(1),
            help: "help",
        };
        assert_eq!(
            catalogue.declare(claiming),
            Err(SpecError::ParityWithPrefix {
                name: "VN.SUM".into()
            }),
        );
        assert!(catalogue.entries().is_empty(), "neither was declared");
    }

    #[test]
    fn a_name_cannot_be_declared_twice() {
        let mut catalogue = Catalogue::default();
        let spec = FunctionSpec {
            name: "VN.WORDS",
            kind: Kind::Extension,
            arity: Arity::exactly(1),
            help: "help",
        };
        catalogue.declare(spec).expect("the first declaration");
        assert_eq!(
            catalogue.declare(spec),
            Err(SpecError::Duplicate {
                name: "VN.WORDS".into()
            }),
        );
    }

    #[test]
    fn arity_accepts_the_counts_it_declares_and_no_others() {
        let fixed = Arity::exactly(2);
        assert!(!fixed.accepts(1) && fixed.accepts(2) && !fixed.accepts(3));
        let ranged = Arity::between(1, 4);
        assert!(!ranged.accepts(0) && ranged.accepts(1) && ranged.accepts(4) && !ranged.accepts(5));
        let open = Arity::at_least(1);
        assert!(!open.accepts(0) && open.accepts(1) && open.accepts(255));
    }
}
