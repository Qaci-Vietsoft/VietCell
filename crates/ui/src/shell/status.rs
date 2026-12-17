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
        let mut formatted = outcome.format(cat);
        if let Some(readable) =
            vietcell_engine::cmd::data_cleanup::readable_summary(&formatted.text)
        {
            formatted.text = readable;
        }
        // "Default applied: name = value" is a note for scripts; in the window it only puts
        // parameter names in front of the person after almost every click.
        let marker = t!(
            cat,
            "Default applied: {name} = {value}",
            name = "\u{1}",
            value = ""
        )
        .text;
        if let Some((prefix, _)) = marker.split_once('\u{1}')
            && !prefix.is_empty()
        {
            formatted.warnings.retain(|w| !w.starts_with(prefix));
            if formatted.warnings.is_empty() && formatted.status == "done-with-warnings" {
                formatted.status = "done";
                formatted.text = t!(cat, "Completed").to_owned();
            }
        }
        let is_failure = !matches!(
            formatted.status,
            "done" | "done-with-text" | "done-with-warnings" | "partial" | "unsupported"
        );
        let colour = match formatted.status {
            "done" | "done-with-text" => theme::SUCCESS,
            "done-with-warnings" | "partial" | "unsupported" => theme::WARNING,
            _ => theme::ERROR,
        };
        // A failure that looked exactly like a success message, just in a different colour,
        // was easy to miss in a status line sharing space with the sheet tabs. A filled banner
        // with an icon gives it a shape a glance catches even when the text goes unread.
        if is_failure {
            egui::Frame::NONE
                .fill(theme::ERROR_BACKGROUND)
                .corner_radius(4.0)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        // A plain "!" rather than a Unicode symbol glyph: the bundled interface
                        // font (Be Vietnam Pro) covers Latin and Vietnamese diacritics only, and
                        // an uncovered glyph is a missing-glyph panic, not a blank space.
                        ui.label(
                            egui::RichText::new("!")
                                .color(theme::ERROR)
                                .strong()
                                .size(15.0),
                        );
                        ui.label(
                            egui::RichText::new(formatted.text)
                                .color(theme::ERROR)
                                .strong(),
                        );
                        for warning in formatted.warnings.iter().take(3) {
                            ui.label(egui::RichText::new(warning).color(theme::ERROR));
                        }
                    });
                });
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(colour, formatted.text);
                for warning in formatted.warnings.iter().take(3) {
                    ui.label(warning);
                }
            });
        }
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
