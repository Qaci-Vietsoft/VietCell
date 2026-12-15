//! Compatibility tokens: borrowed widgets use VietCell's own colour and font system.
use crate::theme;
use egui::{Color32, FontId};
pub const CELL: &str = "GridcraftCell";
pub const CELL_BOLD: &str = "Semibold";
pub const CELL_ITALIC: &str = "GridcraftCell";
pub fn ui_font(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn ui_bold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("Semibold".into()))
}
#[derive(Clone, Copy)]
pub enum Cat {
    Blue,
    Green,
    Orange,
    Red,
    Purple,
    Teal,
    Amber,
    Slate,
}
#[derive(Clone, Copy)]
pub struct Tokens {
    pub window: Color32,
    pub ribbon: Color32,
    pub ribbon_border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub separator: Color32,
    pub paper: Color32,
    pub cat: [Color32; 8],
    pub recording: Color32,
}
impl Tokens {
    pub fn light() -> Self {
        Self {
            window: theme::BACKGROUND,
            ribbon: theme::CARD,
            ribbon_border: Color32::from_rgb(212, 216, 220),
            text: theme::TEXT,
            text_dim: theme::MUTED_TEXT,
            accent: theme::APP_TINT,
            accent_soft: theme::SELECTION_FILL,
            on_accent: Color32::WHITE,
            hover: Color32::from_rgb(232, 238, 235),
            pressed: Color32::from_rgb(214, 226, 220),
            separator: theme::BORDER,
            paper: theme::CARD,
            cat: [
                theme::PRIMARY,
                theme::APP_TINT,
                theme::WARNING,
                theme::ERROR,
                theme::PRIMARY,
                theme::APP_TINT,
                theme::WARNING,
                theme::MUTED_TEXT,
            ],
            recording: theme::ERROR,
        }
    }
    pub fn get(_: &egui::Context) -> Self {
        Self::light()
    }
}
