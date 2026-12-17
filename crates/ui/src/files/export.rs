use super::{encoding_label, separator_label};
use std::path::PathBuf;
use vietcell_engine::cmd::{ParamValue, ParamValues};
use vietcell_i18n::{Catalogue, t};

pub struct TextExport {
    path: PathBuf,
    encoding: &'static str,
    delimiter: &'static str,
    locale_separator: char,
    tsv: bool,
    bom: bool,
    pub error: Option<String>,
}
pub enum TextExportAction {
    Cancel,
    Apply(ParamValues),
}
impl TextExport {
    pub fn new(path: PathBuf, locale_separator: char) -> Self {
        let tsv = path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("tsv"));
        Self {
            path,
            encoding: "utf8",
            delimiter: if tsv { "tab" } else { "locale" },
            locale_separator,
            tsv,
            bom: false,
            error: None,
        }
    }
    fn params(&self) -> ParamValues {
        ParamValues::new()
            .with("path", ParamValue::Text(self.path.display().to_string()))
            .with("encoding", ParamValue::Choice(self.encoding.into()))
            .with("delimiter", ParamValue::Choice(self.delimiter.into()))
            .with("bom", ParamValue::Logical(self.bom))
    }
    fn separator(&self, cat: &Catalogue, key: &str) -> String {
        if key == "locale" {
            t!(
                cat,
                "Locale list separator ({separator})",
                separator = self.locale_separator
            )
            .text
        } else {
            cat.translate(separator_label(key)).into()
        }
    }
    pub fn show(&mut self, ctx: &egui::Context, cat: &Catalogue) -> Option<TextExportAction> {
        let mut action = None;
        let modal = egui::Modal::new(egui::Id::unique("text-export-options")).show(ctx, |ui| {
            ui.set_width(480.0);
            ui.heading(t!(cat, "Text export options"));
            ui.label(
                self.path
                    .file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
            );
            let mut choosing = false;
            ui.horizontal(|ui| {
                let label = ui.label(t!(cat, "Text encoding"));
                let picker = egui::ComboBox::from_id_salt("export-encoding")
                    .height(320.0)
                    .selected_text(encoding_label(cat, self.encoding))
                    .show_ui(ui, |ui| {
                        for key in ["utf8", "utf16le", "utf16be", "windows1258", "tcvn3", "vni"] {
                            if ui
                                .selectable_value(&mut self.encoding, key, encoding_label(cat, key))
                                .changed()
                            {
                                self.error = None;
                            }
                        }
                    });
                choosing |= picker.inner.is_some();
                picker.response.labelled_by(label.id);
            });
            let legacy = matches!(self.encoding, "windows1258" | "tcvn3" | "vni");
            if legacy {
                self.bom = false;
            }
            ui.add_enabled_ui(!legacy, |ui| {
                ui.checkbox(&mut self.bom, t!(cat, "Include a byte-order mark"));
            });
            ui.horizontal(|ui| {
                let label = ui.label(t!(cat, "Column separator"));
                let selected = self.separator(cat, self.delimiter);
                let picker = ui
                    .add_enabled_ui(!self.tsv, |ui| {
                        egui::ComboBox::from_id_salt("export-separator")
                            .selected_text(selected)
                            .show_ui(ui, |ui| {
                                for key in ["locale", "comma", "semicolon", "tab"] {
                                    let label = self.separator(cat, key);
                                    ui.selectable_value(&mut self.delimiter, key, label);
                                }
                            })
                    })
                    .inner;
                choosing |= picker.inner.is_some();
                picker.response.labelled_by(label.id);
            });
            ui.label(t!(
                cat,
                "Exports the active sheet's displayed values. The result lists content not carried."
            ));
            if let Some(error) = &self.error {
                egui::ScrollArea::vertical()
                    .id_salt("text-export-errors")
                    .max_height(140.0)
                    .show(ui, |ui| {
                        ui.colored_label(crate::theme::ERROR, error);
                    });
            }
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!choosing, egui::Button::new(t!(cat, "Export text file")))
                    .clicked()
                {
                    action = Some(TextExportAction::Apply(self.params()));
                }
                if ui.button(t!(cat, "Cancel")).clicked() {
                    action = Some(TextExportAction::Cancel);
                }
            });
        });
        if action.is_none() && modal.should_close() {
            action = Some(TextExportAction::Cancel);
        }
        action
    }
}
