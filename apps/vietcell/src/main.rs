// Release builds run as a GUI app with no console window; debug builds keep the console so
// `println!`/panic output during development stays visible.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod icon;
#[path = "../../native_print.rs"]
mod native_print;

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
            vietcell_ui::fonts::install(&cc.egui_ctx);
            vietcell_ui::theme::install(&cc.egui_ctx);
            let mut session = native_print::install(vietcell_engine::Session::new(
                vietcell_engine::cmd::workbook::registry()?,
            )?);
            let recovery = vietcell_engine::io::autosave::Store::platform_directory()
                .and_then(vietcell_engine::io::autosave::Store::at);
            let mut recovery_error = None;
            match recovery {
                Ok(store) => session = session.with_recovery_store(store),
                Err(error) => recovery_error = Some(error.to_string()),
            }
            session.execute("file.new", vietcell_engine::cmd::ParamValues::new());
            let mut shell =
                vietcell_ui::Shell::from_session(session, vietcell_i18n::Catalogue::vietnamese()?);
            if let Some(error) = recovery_error {
                shell.recovery_unavailable(error);
            }
            if let Some(path) = &startup_file {
                shell.open_file(path);
            }
            Ok(Box::new(shell))
        }),
    )
}
