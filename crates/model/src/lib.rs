//! Workbook data, with no toolkit, engine, file or network dependency.
pub mod annotation;
pub mod cells;
pub mod cf;
pub mod display;
pub mod lines;
pub mod merge;
pub mod paper;
pub mod print;
pub mod sheet;
pub mod workbook;
pub use workbook::Workbook;
