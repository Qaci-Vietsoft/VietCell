mod icon;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1240.0, 780.0])
            .with_min_inner_size([720.0, 480.0])
            .with_icon(icon::icon()),
        ..Default::default()
    };
    eframe::run_native(
        "VietCell",
        options,
        Box::new(|cc| Ok(Box::new(vietcell_ui::Shell::new(&cc.egui_ctx)?))),
    )
}
