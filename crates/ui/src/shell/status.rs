use crate::theme;
use vietcell_engine::cmd::CommandOutcome;
use vietcell_i18n::{Catalogue, t};

pub fn draw(ui: &mut egui::Ui, outcome: Option<&CommandOutcome>, bound: bool, cat: &Catalogue) {
    if bound {
        ui.colored_label(
            theme::WARNING,
            t!(cat, "The selection has reached the worksheet boundary"),
        );
        return;
    }
    if let Some(outcome) = outcome {
        let formatted = outcome.format(cat);
        let colour = match formatted.status {
            "done" => theme::SUCCESS,
            "done-with-warnings" | "partial" | "unsupported" => theme::WARNING,
            _ => theme::ERROR,
        };
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(colour, formatted.text);
            for warning in formatted.warnings {
                ui.label(warning);
            }
        });
    } else {
        ui.label(t!(cat, "Ready"));
    }
}
