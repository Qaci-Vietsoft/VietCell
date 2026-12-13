//! The worksheet function library.
//!
//! Two kinds of function live here. Most are **parity** functions: they carry the name a
//! spreadsheet user already knows and behave the way that name is expected to behave. A few
//! are **extensions** -- calculations VietCell adds because Vietnamese users otherwise do them
//! by hand. An extension is not a parity function wearing a different name, so it is declared
//! as a different kind, carries a prefix that says so, and is counted apart.

pub mod spec;
pub mod vn;
