//! Deterministic, byte-only PDF output with embedded Vietnamese outline subsets.
mod font;
pub mod limits;
mod outline;
mod write;
pub use font::{Face, TextMetrics, measure};
pub use write::{Document, Page, Rect, Rgb};

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    Limit(&'static str),
    Invalid(&'static str),
    MissingGlyph(char),
    Font(String),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Limit(limit) => write!(f, "PDF limit: {limit}"),
            Self::Invalid(reason) => f.write_str(reason),
            Self::MissingGlyph(ch) => {
                write!(f, "No embedded PDF glyph for U+{:04X} ({ch})", *ch as u32)
            }
            Self::Font(reason) => f.write_str(reason),
        }
    }
}
impl std::error::Error for Error {}
impl From<craft_pdf::classic::Error> for Error {
    fn from(error: craft_pdf::classic::Error) -> Self {
        Self::Font(error.to_string())
    }
}
pub(crate) fn n(value: f32) -> String {
    let text = format!("{value:.4}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}
