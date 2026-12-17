//! Native and headless-testable interface. All document actions dispatch engine commands.
pub mod assist;
pub mod autofit;
pub mod commands;
pub mod editor;
pub mod files;
pub mod fonts;
pub mod formula_complete;
pub mod glyphs;
pub mod grid;
pub mod gridcraft;
pub mod paste_special;
pub mod print;
pub mod recovery;
pub mod sheet_tabs;
pub mod shell;
pub mod theme;
pub use shell::Shell;
