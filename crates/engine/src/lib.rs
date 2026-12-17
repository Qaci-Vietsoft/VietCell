//! The session and the command registry.
//!
//! One rule shapes this crate: **every change to a document happens by executing a registered
//! command.** Interface panels, keyboard shortcuts, the command line and the agent interface all
//! call the same entry point, and nothing reaches document state by another path. That is what
//! makes a feature impossible to build for the mouse alone.
//!
//! This crate sits at layer 5. It may use the layer-0 vocabulary and the translation system, and
//! nothing above it exists as far as it is concerned — the interface is a client of this crate,
//! never the reverse.

pub mod assist_hook;
pub mod cmd;
pub mod function_help_vi;
pub mod history;
pub mod io;
pub mod locale;
pub mod session;
pub use session::Session;

#[doc = include_str!("../../../docs/commands.md")]
pub mod command_contract {}
mod calc_vn;
pub mod calculation;
pub mod cf_store;
pub mod print_hook;
pub mod printing;
pub mod table_store;
pub mod thread_store;
mod xlsx_formula;
