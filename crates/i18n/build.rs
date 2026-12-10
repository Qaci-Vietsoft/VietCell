//! Refuses to build a VietCell that ships an incomplete locale.
//!
//! The loader in `src/locale.rs` already refuses one at run time, but by then the product is
//! installed and the refusal is a dialog somebody has to read. A locale definition is ours, not
//! a user's, so a missing convention is a packaging mistake and belongs at the earliest moment
//! it can be caught.
//!
//! Fails by returning an error rather than panicking: nothing in this workspace panics, and the
//! lint that enforces that covers a build script too.

use std::{error::Error, fmt, fs};

// One list, shared with the loader. See the file's own comment for why it is included rather
// than written twice.
include!("locale_check.rs");

struct Incomplete {
    path: String,
    missing: Vec<&'static str>,
}

// Cargo prints a build-script error with `Debug`, not `Display`, so a derived Debug would show
// `Incomplete { path: ..., missing: [...] }` and the sentence below would never be read by
// anyone. Both spellings are the sentence.
impl fmt::Debug for Incomplete {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for Incomplete {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} does not define {}. Every convention is required: a locale missing one is not \
             completed from another locale.",
            self.path,
            self.missing.join(", "),
        )
    }
}

impl Error for Incomplete {}

fn main() -> Result<(), Box<dyn Error>> {
    // Both shipped locales. en-US is checked too, because it is the documented default and a
    // gap in it would surface only for the users who did not choose a locale at all.
    for path in ["locales/vi-VN.locale.toml", "locales/en-US.locale.toml"] {
        println!("cargo::rerun-if-changed={path}");
        let text = fs::read_to_string(path)?;
        let missing = missing_conventions(&text);
        if !missing.is_empty() {
            return Err(Box::new(Incomplete {
                path: path.to_owned(),
                missing,
            }));
        }
    }
    println!("cargo::rerun-if-changed=locale_check.rs");
    Ok(())
}
