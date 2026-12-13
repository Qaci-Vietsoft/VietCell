//! Commands: the only way engine state changes.
//!
//! A command is a declaration, not a function with a comment. [`spec::CommandSpec`] states its
//! identifier, the English text of its label, where it appears, its keyboard shortcut, the
//! parameters it takes, when it can run, whether it is undoable, whether it is recordable, and
//! what it does. [`registry::Registry`] holds them and can be listed.
//!
//! Everything about a command that an interface, the command line or an agent needs is therefore
//! *data*, which is what makes all three able to reach the same behaviour without any of them
//! knowing about the others.

pub mod annotation;
pub mod assist_formula;
pub mod automate;
pub mod axis_format;
pub mod clipboard;
pub(crate) mod context;
pub mod data_locale;
pub mod file;
pub mod fill;
pub mod find;
pub mod formula;
pub mod home;
pub mod insert;
pub mod names;
pub mod outcome;
pub mod params;
pub mod print;
pub mod recovery;
pub mod registry;
pub mod remove_duplicates;
mod row_tools;
pub mod sheet;
pub mod sort;
pub mod spec;
pub mod templates;
pub mod workbook;

pub use outcome::{CommandOutcome, Outcome, UiRequest};
pub use params::{AppliedDefault, Param, ParamError, ParamValue, ParamValues, ValidatedParams};
pub use registry::{Registry, RegistryError};
pub use spec::{
    CommandId, CommandSpec, Enabled, IdError, MenuPath, ParamKind, ParamSpec, Recording, Shortcut,
    State, Undo, Workspace,
};
