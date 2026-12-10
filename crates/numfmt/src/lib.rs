//! Number-format codes: what a stored value looks like once a person reads it.
//!
//! A format code never changes the value underneath. `1500000` stored under a code ending in a
//! grouping separator reads as `1.500` in Vietnamese, and it is still one and a half million.
//! Everything in this crate is a view.
//!
//! This crate sits at layer 0, so it cannot reach the translation system: an error here is
//! structured data naming what went wrong, never a sentence. Turning one into something a
//! person reads belongs to a layer that has a catalogue.

pub mod builtin;
pub mod cache;
pub mod format;
pub mod general;
pub mod parse;

pub use cache::Cache;
pub use format::{Conventions, Format, Formatted, Subject, format, format_unconstrained};
pub use parse::{Code, Error, Selector};
