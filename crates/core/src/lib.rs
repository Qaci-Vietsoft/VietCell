//! The vocabulary every other VietCell crate shares: how a cell is named, what a cell can hold,
//! what can go wrong, and how dates are numbered.
//!
//! This crate sits at layer 0 and depends on nothing else in VietCell. In particular it does
//! **not** depend on `vietcell-i18n`, which is also layer 0 and therefore unreachable from here.
//! That is deliberate, not an oversight: errors from this crate are structured data naming what
//! went wrong, and turning one into a sentence a person reads is the job of a layer that has the
//! translation system. An error here never contains a user-facing message.

pub mod addr;
pub mod coerce;
pub mod ord;
pub mod paper;
pub mod print;
pub mod serial;
pub mod style;
pub mod typed_input;
pub const DEFAULT_FONT: &str = "Be Vietnam Pro";
pub const DEFAULT_FONT_SIZE: f32 = 11.0;
pub mod value;
