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
/// Text and glyphs drawn on a filled `APP_TINT` or `PRIMARY` surface: a table's header row, the
/// active File tab, a primary button, a filter arrow.
pub const ON_TINT: Color32 = Color32::WHITE;
/// Every other row of a banded table.
pub const TABLE_STRIPE: Color32 = Color32::from_rgb(242, 247, 245);
/// The tint an image is drawn with. White leaves the picture exactly as stored.
pub const IMAGE_TINT: Color32 = Color32::WHITE;
/// Chart series colours after the four semantic ones (`APP_TINT`, `PRIMARY`, `WARNING`, `ERROR`).
pub const CHART_TEAL: Color32 = Color32::from_rgb(14, 116, 144);
pub const CHART_VIOLET: Color32 = Color32::from_rgb(124, 58, 237);
/// Smart chip backgrounds, one per kind of chip; the chip's text is a foreground token.
pub const CHIP_INDIGO: Color32 = Color32::from_rgb(238, 242, 255);
pub const CHIP_GREEN: Color32 = Color32::from_rgb(236, 253, 245);
pub const CHIP_ORANGE: Color32 = Color32::from_rgb(255, 247, 237);
pub const CHIP_TEAL: Color32 = Color32::from_rgb(240, 253, 250);
/// A drawn shape's fill: `APP_TINT` at low opacity, so cells under the shape stay readable.
pub const SHAPE_FILL: Color32 = Color32::from_rgba_unmultiplied_const(8, 119, 77, 36);
/// Icon-set traffic lights for conditional formatting: good, middling and poor.
pub const ICON_SET_GOOD: Color32 = Color32::from_rgb(0x63, 0xBE, 0x7B);
pub const ICON_SET_MIDDLE: Color32 = Color32::from_rgb(0xFF, 0xC0, 0x00);
pub const ICON_SET_POOR: Color32 = Color32::from_rgb(0xF8, 0x69, 0x6B);
/// Page-break preview outlines and formula-auditing arrows.
pub const PAGE_BREAK: Color32 = Color32::from_rgb(0x1F, 0x4E, 0xD8);
/// The faint "Trang n" watermark drawn over each page in page-break preview.
pub const PAGE_WATERMARK: Color32 = Color32::from_rgba_unmultiplied_const(0x80, 0x80, 0x80, 70);
/// Dashed automatic page breaks in normal view.
pub const PAGE_BREAK_AUTO: Color32 = Color32::from_rgb(0x60, 0x60, 0x60);
/// The light fill behind a "connected" success chip.
pub const SUCCESS_BACKGROUND: Color32 = Color32::from_rgb(236, 253, 243);
/// The assistant icon's gradient stops: indigo, violet, pink and the glow around them.
pub const ASSIST_INDIGO: Color32 = Color32::from_rgb(79, 70, 229);
pub const ASSIST_VIOLET: Color32 = Color32::from_rgb(147, 51, 234);
pub const ASSIST_PINK: Color32 = Color32::from_rgb(219, 39, 119);
pub const ASSIST_GLOW: Color32 = Color32::from_rgb(196, 181, 253);

/// A colour that comes from the document (a cell fill, a colour-scale stop), not from the
/// interface's palette. Document colours are data, so they are built here rather than spelled
/// as literals elsewhere.
pub fn document_rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// The straight-alpha form of [`document_rgb`].
pub fn document_rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}
/// A colour the user picked -- a fill, a font colour, a swatch they chose. Data, not a design
/// colour, so it is never relied on for the interface's own text contrast.
pub fn user_colour(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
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
    user_colour(r, g, b)
}

pub fn install(ctx: &egui::Context) {
    // Pin the light theme. egui follows the operating system's theme by default and keeps a
    // separate style per theme, and both `set_visuals` and `global_style_mut` below change only
    // the style active right now -- so on Windows in dark mode the other, untouched dark style
    // (light text) would be drawn over this module's white surfaces and the text would all but
    // vanish. Every token here is designed for a light ground.
    ctx.set_theme(egui::Theme::Light);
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

/// Text on a filled surface, checked pair by pair: these are not legible on the light grounds
/// above, and are never drawn there.
/// Each pair is named by its two tokens: the foreground, then the surface it is drawn on.
pub const ON_FILLED: [((&str, &str), Color32, Color32); 2] = [
    (("ON_TINT", "APP_TINT"), ON_TINT, APP_TINT),
    (("ON_TINT", "PRIMARY"), ON_TINT, PRIMARY),
];

/// Every colour a foreground is drawn on.
pub const BACKGROUNDS: [(&str, Color32); 12] = [
    ("BACKGROUND", BACKGROUND),
    ("CARD", CARD),
    ("MUTED", MUTED),
    ("SELECTION_FILL", SELECTION_FILL),
    ("NOTE_BACKGROUND", NOTE_BACKGROUND),
    ("ERROR_BACKGROUND", ERROR_BACKGROUND),
    ("TABLE_STRIPE", TABLE_STRIPE),
    ("CHIP_INDIGO", CHIP_INDIGO),
    ("CHIP_GREEN", CHIP_GREEN),
    ("CHIP_ORANGE", CHIP_ORANGE),
    ("CHIP_TEAL", CHIP_TEAL),
    ("SUCCESS_BACKGROUND", SUCCESS_BACKGROUND),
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
    const NOT_A_TEXT_PAIR: [&str; 16] = [
        // A 1px divider between blocks, not an input boundary and never a glyph. The shared
        // design system records it at 1.32:1 against the card and says so; relying on it for a
        // control boundary is what the note there warns against.
        "BORDER",
        "GRID_LINE",
        // A tint multiplied into a picture, never text.
        "IMAGE_TINT",
        // Chart series and shape fills: areas and lines, never text.
        "CHART_TEAL",
        "CHART_VIOLET",
        "SHAPE_FILL",
        // Conditional-format icons and page-break lines: marks on the sheet, never text.
        "ICON_SET_GOOD",
        "ICON_SET_MIDDLE",
        "ICON_SET_POOR",
        "PAGE_BREAK",
        "PAGE_BREAK_AUTO",
        // The page-break preview's "Trang n" watermark is deliberately faint decoration, as in
        // Excel; the page outlines carry the information.
        "PAGE_WATERMARK",
        // The assistant icon's gradient and glow: a picture, never text.
        "ASSIST_INDIGO",
        "ASSIST_VIOLET",
        "ASSIST_PINK",
        "ASSIST_GLOW",
    ];

    #[test]
    fn text_on_a_filled_surface_is_legible() {
        for ((text, surface), fg, bg) in ON_FILLED {
            let ratio = contrast(fg, bg);
            assert!(
                ratio >= 4.5,
                "{text} on {surface} is {ratio:.2}:1, below 4.5:1"
            );
        }
    }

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
        assert_eq!(
            checked,
            FOREGROUNDS.len() * BACKGROUNDS.len(),
            "every pair of the two lists was checked"
        );
    }

    /// On a machine whose operating system is in dark mode, the interface must still draw this
    /// module's dark text, not egui's own dark-theme light text over the light surfaces.
    #[test]
    fn a_dark_operating_system_theme_does_not_wash_out_the_text() {
        let ctx = egui::Context::default();
        // The operating system reports its theme with every frame's input, as here.
        let input = egui::RawInput {
            system_theme: Some(egui::Theme::Dark),
            ..Default::default()
        };
        for _ in 0..2 {
            // Two frames: the first installs, the second is drawn under whatever theme stuck.
            let mut output = ctx.run_ui(input.clone(), |ui| install(ui.ctx()));
            output.textures_delta.clear();
        }
        assert_eq!(ctx.theme(), egui::Theme::Light, "the light theme is pinned");
        let style = ctx.global_style();
        assert_eq!(style.visuals.override_text_color, Some(TEXT));
        assert_eq!(style.visuals.window_fill, CARD);
        assert!(
            contrast(TEXT, CARD) >= 4.5,
            "the pinned text colour stays legible on the pinned surface"
        );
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
                    && !ON_FILLED.iter().any(|((text, _), _, _)| text == *name)
            })
            .collect();
        assert!(
            uncovered.is_empty(),
            "these colour tokens are in neither contrast list nor recorded as not being a text \
             pair, so nothing checks they are legible: {uncovered:?}",
        );
    }
}
