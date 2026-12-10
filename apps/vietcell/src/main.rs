mod icon;

fn main() -> eframe::Result {
    let startup_file = std::env::args_os().nth(1).map(std::path::PathBuf::from);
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
        Box::new(move |cc| {
            let mut shell = vietcell_ui::Shell::new(&cc.egui_ctx)?;
            if let Some(path) = &startup_file {
                shell.open_file(path);
            }
            Ok(Box::new(shell))
        }),
    )
}
