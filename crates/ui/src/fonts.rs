use std::sync::Arc;

pub const REGULAR: &[u8] = include_bytes!("../../../assets/fonts/BeVietnamPro-Regular.ttf");
pub const SEMIBOLD: &[u8] = include_bytes!("../../../assets/fonts/BeVietnamPro-SemiBold.ttf");

/// No bundled or host font is required for Vietnamese interface text.
pub fn install(ctx: &egui::Context) {
    // A procedural replacement marker supplies U+FFFD without weakening strict glyph checks
    // or modifying/distributing another font. It handles no other character.
    ctx.add_glyph_rasterizer(egui::epaint::text::GlyphRasterizer::new(
        "vietcell::replacement-character",
        |request: &egui::epaint::text::GlyphRasterizerRequest<'_>| {
            if request.cluster != "\u{fffd}" {
                return None;
            }
            let side = request.font_size_px.clamp(8.0, 128.0).round() as usize;
            let mut pixels = Vec::with_capacity(side * side);
            for row in 0..side {
                for col in 0..side {
                    let x = (col as f32 + 0.5) / side as f32 * 2.0 - 1.0;
                    let y = (row as f32 + 0.5) / side as f32 * 2.0 - 1.0;
                    let diamond = x.abs() + y.abs() < 0.92;
                    let question = ((-0.24..=0.24).contains(&x) && (-0.48..=-0.32).contains(&y))
                        || ((0.08..=0.25).contains(&x) && (-0.4..=-0.05).contains(&y))
                        || ((-0.08..=0.18).contains(&x) && (-0.08..=0.08).contains(&y))
                        || ((-0.12..=0.04).contains(&x) && (0.0..=0.2).contains(&y))
                        || ((-0.12..=0.04).contains(&x) && (0.35..=0.51).contains(&y));
                    pixels.push(crate::theme::glyph_coverage(diamond && !question));
                }
            }
            Some(egui::epaint::text::RasterizedGlyph {
                bitmap: egui::epaint::text::GlyphBitmap {
                    image: egui::ColorImage::new([side, side], pixels),
                    offset_px: egui::vec2(0.0, -(side as f32) * 0.8),
                    is_color: false,
                },
                advance_px: side as f32 + 1.0,
            })
        },
    ));
    let mut definitions = egui::FontDefinitions::empty();
    definitions.font_data.insert(
        "be-vietnam-pro".to_owned(),
        Arc::new(egui::FontData::from_static(REGULAR)),
    );
    definitions.font_data.insert(
        "be-vietnam-pro-semibold".to_owned(),
        Arc::new(egui::FontData::from_static(SEMIBOLD)),
    );
    definitions.families.insert(
        egui::FontFamily::Proportional,
        vec!["be-vietnam-pro".to_owned()],
    );
    // The first shell uses the same complete font for numeric labels; requested cell font
    // families and substitution reporting belong to workbook styles, not host defaults.
    definitions.families.insert(
        egui::FontFamily::Monospace,
        vec!["be-vietnam-pro".to_owned()],
    );
    definitions.families.insert(
        egui::FontFamily::Name("Semibold".into()),
        vec!["be-vietnam-pro-semibold".to_owned()],
    );
    definitions.families.insert(
        egui::FontFamily::Name("GridcraftCell".into()),
        vec!["be-vietnam-pro".to_owned()],
    );
    ctx.set_fonts(definitions);
}
