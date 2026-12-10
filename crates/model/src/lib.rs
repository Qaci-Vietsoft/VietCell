//! Workbook data, with no toolkit, engine, file or network dependency.
pub mod cells;
pub mod display;
pub mod merge;
pub mod sheet;
pub mod workbook;
pub use workbook::Workbook;
