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
pub mod assist_connect;
pub mod assist_formula;
pub mod auditing;
pub mod automate;
pub mod axis_format;
pub mod cf_styles;
pub mod charts;
pub mod clipboard;
pub mod collab_extra;
pub(crate) mod context;
pub mod controls;
pub mod data_cleanup;
pub mod data_locale;
pub mod file;
pub mod fill;
pub mod filter_outline;
pub mod find;
pub mod format_extra;
pub mod formula;
pub mod goto;
pub mod home;
pub mod insert;
pub mod names;
pub mod outcome;
pub mod params;
pub mod pivot;
pub mod print;
pub mod recovery;
pub mod registry;
pub mod remove_duplicates;
pub mod review_protect;
pub mod row_col_ops;
mod row_tools;
pub mod sheet;
pub mod sort;
pub mod spec;
pub mod spelling_a11y;
pub mod tables;
pub mod templates;
pub mod view;
pub mod visual_objects;
pub mod whatif_solver;
pub mod workbook;

pub use outcome::{CommandOutcome, Outcome, UiRequest};
pub use params::{AppliedDefault, Param, ParamError, ParamValue, ParamValues, ValidatedParams};
pub use registry::{Registry, RegistryError};
pub use spec::{
    CommandId, CommandSpec, Enabled, IdError, MenuPath, ParamKind, ParamSpec, Recording, Shortcut,
    State, Undo, Workspace,
};
