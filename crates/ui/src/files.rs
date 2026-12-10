//! Native path selection is replaceable in interaction tests; commands own all file access.
use std::path::PathBuf;
use vietcell_i18n::{Catalogue, t};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Open,
    Save,
    ExportText,
    ExportOds,
}
pub trait FilePicker {
    fn choose(&mut self, purpose: Purpose, catalogue: &Catalogue) -> Option<PathBuf>;
}
pub struct NativePicker;
impl FilePicker for NativePicker {
    fn choose(&mut self, purpose: Purpose, catalogue: &Catalogue) -> Option<PathBuf> {
        let dialog = rfd::FileDialog::new();
        match purpose {
            Purpose::Open => dialog
                .set_title(catalogue.translate(t!("Open workbook")))
                .add_filter(
                    catalogue.translate(t!("Spreadsheet files")),
                    &["xlsx", "ods", "csv", "tsv", "txt"],
                )
                .add_filter(catalogue.translate(t!("All files")), &["*"])
                .pick_file(),
            Purpose::Save => dialog
                .set_title(catalogue.translate(t!("Save workbook as")))
                .add_filter("Excel", &["xlsx"])
                .set_file_name("VietCell.xlsx")
                .save_file(),
            Purpose::ExportText => dialog
                .set_title(catalogue.translate(t!("Export CSV or TSV")))
                .add_filter("CSV", &["csv"])
                .add_filter("TSV", &["tsv"])
                .set_file_name("VietCell.csv")
                .save_file(),
            Purpose::ExportOds => dialog
                .set_title(catalogue.translate(t!("Export active sheet as ODS")))
                .add_filter("OpenDocument", &["ods"])
                .set_file_name("VietCell.ods")
                .save_file(),
        }
    }
}
pub struct Conversion {
    pub command: &'static str,
    pub path: PathBuf,
}

pub struct Import {
    path: PathBuf,
    encoding: &'static str,
    delimiter: &'static str,
    all_text: bool,
    text_columns: std::collections::BTreeSet<usize>,
    preview: Result<vietcell_engine::cmd::file::TextPreview, String>,
}
pub enum ImportAction {
    Cancel,
    Apply(vietcell_engine::cmd::ParamValues),
}
impl Import {
    pub fn new(path: PathBuf) -> Self {
        let delimiter = if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("tsv"))
        {
            "tab"
        } else {
            "auto"
        };
        let mut result = Self {
            path,
            encoding: "auto",
            delimiter,
            all_text: false,
            text_columns: Default::default(),
            preview: Err(String::new()),
        };
        result.reload();
        result
    }
    fn params(&self) -> vietcell_engine::cmd::ParamValues {
        use vietcell_engine::cmd::{ParamValue, ParamValues};
        ParamValues::new()
            .with("path", ParamValue::Text(self.path.display().to_string()))
            .with("encoding", ParamValue::Choice(self.encoding.to_owned()))
            .with("delimiter", ParamValue::Choice(self.delimiter.to_owned()))
            .with("allText", ParamValue::Logical(self.all_text))
            .with(
                "textColumns",
                ParamValue::Text(
                    self.text_columns
                        .iter()
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join(","),
                ),
            )
    }
    fn reload(&mut self) {
        self.preview = vietcell_engine::cmd::file::preview_text(&self.params());
    }
    pub fn show(&mut self, ctx: &egui::Context, cat: &Catalogue) -> Option<ImportAction> {
        let mut action = None;
        let mut changed = false;
        let modal=egui::Modal::new(egui::Id::unique("text-import-preview")).show(ctx,|ui|{
            ui.set_width(680.0);ui.heading(t!(cat,"Import text preview"));
            ui.label(self.path.file_name().map_or_else(String::new,|n|n.to_string_lossy().into_owned()));
            ui.horizontal(|ui|{
                let label=ui.label(t!(cat,"Text encoding"));
                egui::ComboBox::from_id_salt("import-encoding").selected_text(encoding_label(cat,self.encoding)).show_ui(ui,|ui|{
                    for key in ["auto","utf8","utf16le","utf16be","windows1258"]{changed|=ui.selectable_value(&mut self.encoding,key,encoding_label(cat,key)).changed();}
                }).response.labelled_by(label.id);
                let label=ui.label(t!(cat,"Column separator"));
                egui::ComboBox::from_id_salt("import-separator").selected_text(cat.translate(separator_label(self.delimiter))).show_ui(ui,|ui|{
                    for key in ["auto","comma","semicolon","tab"]{changed|=ui.selectable_value(&mut self.delimiter,key,cat.translate(separator_label(key))).changed();}
                }).response.labelled_by(label.id);
            });
            changed|=ui.checkbox(&mut self.all_text,t!(cat,"Import every column as text")).changed();
            match &self.preview{
                Ok(preview)=>{
                    ui.label(t!(cat,"Detected {encoding}; {rows} rows and {columns} columns",encoding=preview.encoding,rows=preview.row_count,columns=preview.columns).text);
                    ui.label(t!(cat,"Preview shows the first 10 rows and 16 columns. Select Text to preserve identifiers."));
                    egui::ScrollArea::both().max_height(240.0).show(ui,|ui|{
                        egui::Grid::new("import-preview-table").striped(true).show(ui,|ui|{
                            for col in 1..=preview.columns.min(16){ui.label(t!(cat,"Column {number}",number=col).text);}ui.end_row();
                            for col in 1..=preview.columns.min(16){let mut text=self.text_columns.contains(&col);
                                if ui.checkbox(&mut text,t!(cat,"Column {number} as text",number=col).text).changed(){if text{self.text_columns.insert(col);}else{self.text_columns.remove(&col);}changed=true;}
                            }ui.end_row();
                            for row in &preview.rows{for field in row{ui.label(field);}ui.end_row();}
                        });
                    });
                },
                Err(error)=>{ui.label(t!(cat,"Preview failed: {detail}",detail=error).text);},
            }
            ui.horizontal(|ui|{
                if ui.add_enabled(self.preview.is_ok(),egui::Button::new(t!(cat,"Import"))).clicked(){action=Some(ImportAction::Apply(self.params()));}
                if ui.button(t!(cat,"Cancel")).clicked(){action=Some(ImportAction::Cancel);}
            });
        });
        if changed {
            self.reload();
        }
        if action.is_none() && modal.should_close() {
            action = Some(ImportAction::Cancel);
        }
        action
    }
}
fn separator_label(key: &str) -> &'static str {
    match key {
        "comma" => t!("Comma"),
        "semicolon" => t!("Semicolon"),
        "tab" => t!("Tab"),
        _ => t!("Automatic"),
    }
}

fn encoding_label<'a>(cat: &'a Catalogue, key: &str) -> &'a str {
    match key {
        "utf8" => "UTF-8",
        "utf16le" => "UTF-16LE",
        "utf16be" => "UTF-16BE",
        "windows1258" => "Windows-1258",
        _ => cat.translate(t!("Automatic")),
    }
}
