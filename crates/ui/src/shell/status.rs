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
            "done" | "done-with-text" => theme::SUCCESS,
            "done-with-warnings" | "partial" | "unsupported" => theme::WARNING,
            _ => theme::ERROR,
        };
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(colour, formatted.text);
            for warning in formatted.warnings.iter().take(3) {
                ui.label(warning);
            }
        });
        if formatted.warnings.len() > 3 {
            let height = ui.text_style_height(&egui::TextStyle::Body);
            ui.collapsing(
                t!(
                    cat,
                    "All warnings ({count})",
                    count = formatted.warnings.len()
                )
                .text,
                |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("command-warnings")
                        .max_height(80.0)
                        .show_rows(ui, height, formatted.warnings.len(), |ui, range| {
                            for index in range {
                                if let Some(warning) = formatted.warnings.get(index) {
                                    ui.add(egui::Label::new(warning).truncate())
                                        .on_hover_text(warning);
                                }
                            }
                        });
                },
            );
        }
    } else {
        ui.label(t!(cat, "Ready"));
    }
}
