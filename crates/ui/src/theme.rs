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
/// A failed command's status-line background. A plain-text line that looked identical to a
/// success message was easy to miss entirely; this gives a failure a shape a glance catches
/// even when the text itself goes unread.
pub const ERROR_BACKGROUND: Color32 = Color32::from_rgb(254, 242, 242);
pub const SELECTION_FILL: Color32 = Color32::from_rgb(239, 247, 242);
pub const GRID_LINE: Color32 = Color32::from_rgb(225, 230, 234);
pub const NOTE_BACKGROUND: Color32 = Color32::from_rgb(255, 255, 210);
/// Glyph coverage is an alpha mask, tinted by the text colour when painted.
pub fn glyph_coverage(opaque: bool) -> Color32 {
    if opaque {
        Color32::WHITE
    } else {
        Color32::TRANSPARENT
    }
}
pub const HEADER_WIDTH: f32 = 46.0;
pub const HEADER_HEIGHT: f32 = 26.0;

/// Workbook colours are user data. They are not used for required interface text contrast.
pub fn tab_colour([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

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
        style.spacing.item_spacing = egui::vec2(8.0, 5.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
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

/// Every colour the shell draws as text or as a glyph.
pub const FOREGROUNDS: [(&str, Color32); 7] = [
    ("TEXT", TEXT),
    ("MUTED_TEXT", MUTED_TEXT),
    ("PRIMARY", PRIMARY),
    ("APP_TINT", APP_TINT),
    ("ERROR", ERROR),
    ("WARNING", WARNING),
    ("SUCCESS", SUCCESS),
];

/// Every colour a foreground is drawn on.
pub const BACKGROUNDS: [(&str, Color32); 6] = [
    ("BACKGROUND", BACKGROUND),
    ("CARD", CARD),
    ("MUTED", MUTED),
    ("SELECTION_FILL", SELECTION_FILL),
    ("NOTE_BACKGROUND", NOTE_BACKGROUND),
    ("ERROR_BACKGROUND", ERROR_BACKGROUND),
];

/// Relative luminance, as WCAG 2.1 defines it.
fn luminance(colour: Color32) -> f64 {
    let channel = |value: u8| {
        let value = f64::from(value) / 255.0;
        if value <= 0.03928 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(colour.r()) + 0.7152 * channel(colour.g()) + 0.0722 * channel(colour.b())
}

/// The contrast ratio between two colours, as WCAG 2.1 defines it: 1.0 for two identical
/// colours, 21.0 for black on white.
pub fn contrast(a: Color32, b: Color32) -> f64 {
    let (first, second) = (luminance(a), luminance(b));
    let (lighter, darker) = if first >= second {
        (first, second)
    } else {
        (second, first)
    };
    (lighter + 0.05) / (darker + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Colour constants that are neither a foreground nor a background, with the reason. A
    /// constant absent from here and from the two lists fails
    /// `every_colour_token_is_covered_by_a_contrast_check`.
    const NOT_A_TEXT_PAIR: [&str; 2] = [
        // A 1px divider between blocks, not an input boundary and never a glyph. The shared
        // design system records it at 1.32:1 against the card and says so; relying on it for a
        // control boundary is what the note there warns against.
        "BORDER",
        "GRID_LINE",
    ];

    #[test]
    fn the_contrast_formula_matches_its_two_fixed_points() {
        let black = Color32::from_rgb(0, 0, 0);
        let white = Color32::from_rgb(255, 255, 255);
        assert!(
            (contrast(black, white) - 21.0).abs() < 0.01,
            "black on white is 21:1, got {}",
            contrast(black, white),
        );
        assert!(
            (contrast(TEXT, TEXT) - 1.0).abs() < 0.001,
            "a colour on itself is 1:1",
        );
        assert!(
            (contrast(black, white) - contrast(white, black)).abs() < 0.001,
            "the ratio does not depend on which way round the pair is given",
        );
    }

    #[test]
    fn every_foreground_on_every_background_is_legible() {
        let mut checked = 0usize;
        for (fg_name, fg) in FOREGROUNDS {
            for (bg_name, bg) in BACKGROUNDS {
                let ratio = contrast(fg, bg);
                assert!(
                    ratio >= 4.5,
                    "{fg_name} on {bg_name} is {ratio:.2}:1, below the 4.5:1 text requirement",
                );
                assert!(
                    ratio >= 3.0,
                    "{fg_name} on {bg_name} is {ratio:.2}:1, below the 3:1 glyph requirement",
                );
                checked += 1;
            }
        }
        assert_eq!(checked, 42, "every pair of the two lists was checked");
    }

    #[test]
    fn every_colour_token_is_covered_by_a_contrast_check() {
        const SOURCE: &str = include_str!("theme.rs");
        let declared: Vec<&str> = SOURCE
            .lines()
            .filter_map(|line| line.trim().strip_prefix("pub const "))
            .filter(|rest| rest.contains(": Color32"))
            .filter_map(|rest| rest.split(':').next())
            .collect();
        assert!(
            declared.len() >= 11,
            "the extractor found {} colour tokens, fewer than exist, so this check would pass \
             without covering them",
            declared.len(),
        );
        let uncovered: Vec<&&str> = declared
            .iter()
            .filter(|name| {
                !FOREGROUNDS.iter().any(|(listed, _)| listed == *name)
                    && !BACKGROUNDS.iter().any(|(listed, _)| listed == *name)
                    && !NOT_A_TEXT_PAIR.contains(name)
            })
            .collect();
        assert!(
            uncovered.is_empty(),
            "these colour tokens are in neither contrast list nor recorded as not being a text \
             pair, so nothing checks they are legible: {uncovered:?}",
        );
    }
}
