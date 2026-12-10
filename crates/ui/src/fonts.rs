use std::sync::Arc;

pub const REGULAR: &[u8] = include_bytes!("../../../assets/fonts/BeVietnamPro-Regular.ttf");
pub const SEMIBOLD: &[u8] = include_bytes!("../../../assets/fonts/BeVietnamPro-SemiBold.ttf");

/// No bundled or host font is required for Vietnamese interface text.
pub fn install(ctx: &egui::Context) {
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
