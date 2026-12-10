use egui::{Color32, FontId, TextStyle, Visuals};

pub const BACKGROUND: Color32 = Color32::from_rgb(245, 245, 247);
pub const CARD: Color32 = Color32::WHITE;
pub const TEXT: Color32 = Color32::from_rgb(29, 29, 31);
pub const MUTED_TEXT: Color32 = Color32::from_rgb(98, 98, 103);
pub const MUTED: Color32 = Color32::from_rgb(239, 239, 242);
pub const BORDER: Color32 = Color32::from_rgb(224, 224, 229);
pub const PRIMARY: Color32 = Color32::from_rgb(67, 56, 202);
pub const APP_TINT: Color32 = Color32::from_rgb(8, 119, 77);
pub const ERROR: Color32 = Color32::from_rgb(153, 27, 27);
pub const WARNING: Color32 = Color32::from_rgb(138, 75, 8);
pub const SUCCESS: Color32 = Color32::from_rgb(22, 101, 52);
pub const ROW_HEIGHT: f32 = 30.0;
pub const COLUMN_WIDTH: f32 = 116.0;
pub const HEADER_WIDTH: f32 = 54.0;
pub const HEADER_HEIGHT: f32 = 30.0;

pub fn install(ctx: &egui::Context) {
    ctx.set_visuals(Visuals::light());
    ctx.global_style_mut(|style| {
        style.visuals.override_text_color = Some(TEXT);
        style.visuals.panel_fill = BACKGROUND;
        style.visuals.window_fill = CARD;
        style.visuals.extreme_bg_color = CARD;
        style.visuals.selection.bg_fill = PRIMARY;
        style.visuals.selection.stroke = egui::Stroke::new(1.0, CARD);
        style.visuals.widgets.inactive.bg_fill = CARD;
        style.visuals.widgets.inactive.weak_bg_fill = CARD;
        style.visuals.widgets.hovered.bg_fill = MUTED;
        style.visuals.widgets.hovered.weak_bg_fill = MUTED;
        style.visuals.widgets.active.bg_fill = MUTED;
        style.visuals.widgets.active.weak_bg_fill = MUTED;
        style.spacing.item_spacing = egui::vec2(10.0, 8.0);
        style.spacing.button_padding = egui::vec2(13.0, 7.0);
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(14.0));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(14.0));
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::monospace(14.0));
    });
}
