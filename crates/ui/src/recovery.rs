//! A startup offer and the same File command can reopen retained unsaved work.
use std::time::Instant;
use vietcell_engine::io::autosave::Info;
use vietcell_i18n::{Catalogue, t};

pub(crate) struct State {
    pub records: Vec<Info>,
    pub last_tick: Instant,
    pub focused: bool,
}
impl Default for State {
    fn default() -> Self {
        Self {
            records: Vec::new(),
            last_tick: Instant::now(),
            focused: true,
        }
    }
}
pub(crate) enum Action {
    Restore(String),
    Later(Vec<String>),
}
pub(crate) fn show(
    ctx: &egui::Context,
    catalogue: &Catalogue,
    records: &[Info],
    vietnamese: bool,
) -> Option<Action> {
    if records.is_empty() {
        return None;
    }
    let mut action = None;
    egui::Modal::new(egui::Id::unique("recover-unsaved-work")).show(ctx, |ui| {
        ui.set_max_width(520.0);
        ui.heading(t!(catalogue, "Recover unsaved work"));
        ui.label(t!(
            catalogue,
            "Recovery opens a new unsaved copy. Your original files stay unchanged."
        ));
        egui::ScrollArea::vertical()
            .max_height(320.0)
            .show(ui, |ui| {
                for record in records {
                    ui.push_id(&record.id, |ui| {
                        let title = if record.source.is_empty() {
                            catalogue.translate(t!("Unsaved workbook"))
                        } else {
                            &record.title
                        };
                        ui.label(title);
                        ui.label(record.time_label(vietnamese));
                        if !record.source.is_empty() {
                            ui.label(&record.source);
                        }
                        // A real per-record command; the label identifies the right copy for assistive technology.
                        if ui
                            .button(t!(catalogue, "Restore {name}", name = title).text)
                            .clicked()
                        {
                            action = Some(Action::Restore(record.id.clone()));
                        }
                        ui.separator();
                    });
                }
            });
        ui.label(t!(
            catalogue,
            "Copies kept for later remain available for another seven days."
        ));
        if ui.button(t!(catalogue, "Keep all for later")).clicked()
            || ui.input(|input| input.key_pressed(egui::Key::Escape))
        {
            action = Some(Action::Later(
                records.iter().map(|r| r.id.clone()).collect(),
            ));
        }
    });
    action
}
