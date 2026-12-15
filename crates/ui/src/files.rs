//! Native path selection is replaceable in interaction tests; commands own all file access.
mod export;
pub use export::{TextExport, TextExportAction};
use std::path::PathBuf;
use vietcell_i18n::{Catalogue, t};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Open,
    Save,
    ExportText,
    ExportOds,
    ExportPdf,
    ImportCsv,
    InsertImage,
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
                    &["xlsx", "xls", "xlsb", "ods", "csv", "tsv", "txt"],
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
            Purpose::ExportPdf => dialog
                .set_title(catalogue.translate(t!("Export PDF")))
                .add_filter("PDF", &["pdf"])
                .set_file_name("VietCell.pdf")
                .save_file(),
            Purpose::ImportCsv => dialog
                .add_filter("CSV / TSV", &["csv", "tsv", "txt"])
                .pick_file(),
            Purpose::InsertImage => dialog
                .add_filter("Images", &["png", "jpg", "jpeg", "gif"])
                .pick_file(),
        }
    }
}
pub struct Conversion {
    pub command: &'static str,
    pub path: PathBuf,
    pub allow_conversion: bool,
    pub case_collision: Option<PathBuf>,
}
pub fn timestamp_hint<'a>(cat: &'a Catalogue, locale: &vietcell_i18n::Locale) -> &'a str {
    match locale.date_order {
        vietcell_i18n::DateOrder::DayMonthYear => t!(cat, "Example: 31/12/2026 19:30"),
        vietcell_i18n::DateOrder::MonthDayYear => t!(cat, "Example: 12/31/2026 19:30"),
        vietcell_i18n::DateOrder::YearMonthDay => t!(cat, "Example: 2026/12/31 19:30"),
    }
}
pub struct PdfExport {
    path: PathBuf,
    timestamp: String,
    focus: bool,
}
pub enum PdfAction {
    Cancel,
    Apply(vietcell_engine::cmd::ParamValues),
}
impl PdfExport {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            timestamp: String::new(),
            focus: true,
        }
    }
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        cat: &Catalogue,
        locale: &vietcell_i18n::Locale,
    ) -> Option<PdfAction> {
        let mut action = None;
        let modal = egui::Modal::new(egui::Id::unique("pdf-export-date")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.heading(t!(cat, "Choose the print date/time"));
            ui.label(
                self.path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            );
            let label = ui.label(t!(cat, "Print date/time"));
            let response = ui
                .text_edit_singleline(&mut self.timestamp)
                .labelled_by(label.id);
            if self.focus {
                response.request_focus();
                self.focus = false;
            }
            ui.label(timestamp_hint(cat, locale));
            let parsed = vietcell_engine::printing::parse_timestamp(&self.timestamp, locale);
            if let Err(key) = &parsed {
                ui.colored_label(crate::theme::ERROR, cat.translate(key));
            }
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        parsed.is_ok_and(|t| t.is_some()),
                        egui::Button::new(t!(cat, "Create PDF")),
                    )
                    .clicked()
                {
                    use vietcell_engine::cmd::{ParamValue, ParamValues};
                    action = Some(PdfAction::Apply(
                        ParamValues::new()
                            .with("path", ParamValue::Text(self.path.display().to_string()))
                            .with("timestamp", ParamValue::Text(self.timestamp.clone())),
                    ));
                }
                if ui.button(t!(cat, "Cancel")).clicked() {
                    action = Some(PdfAction::Cancel);
                }
            });
        });
        if action.is_none() && modal.should_close() {
            action = Some(PdfAction::Cancel);
        }
        action
    }
}

pub struct Import {
    path: PathBuf,
    read_only: bool,
    locale: Option<vietcell_i18n::Locale>,
    encoding: &'static str,
    delimiter: &'static str,
    all_text: bool,
    interpret_formulas: bool,
    column_types: std::collections::BTreeMap<usize, &'static str>,
    first_column: usize,
    first_column_text: String,
    preview: Result<vietcell_engine::cmd::file::TextPreview, String>,
}
pub enum ImportAction {
    Cancel,
    Apply(vietcell_engine::cmd::ParamValues),
}
impl Import {
    pub fn new(path: PathBuf) -> Self {
        Self::with_locale(path, None)
    }
    pub fn with_locale(path: PathBuf, locale: Option<vietcell_i18n::Locale>) -> Self {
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
            read_only: false,
            locale,
            encoding: "auto",
            delimiter,
            all_text: false,
            interpret_formulas: false,
            column_types: Default::default(),
            first_column: 1,
            first_column_text: "1".into(),
            preview: Err(String::new()),
        };
        result.reload();
        result
    }
    pub fn with_read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }
    fn params(&self) -> vietcell_engine::cmd::ParamValues {
        use vietcell_engine::cmd::{ParamValue, ParamValues};
        ParamValues::new()
            .with("readOnly", ParamValue::Logical(self.read_only))
            .with("path", ParamValue::Text(self.path.display().to_string()))
            .with("encoding", ParamValue::Choice(self.encoding.to_owned()))
            .with("delimiter", ParamValue::Choice(self.delimiter.to_owned()))
            .with("allText", ParamValue::Logical(self.all_text))
            .with(
                "interpretFormulas",
                ParamValue::Logical(self.interpret_formulas),
            )
            .with(
                "columnTypes",
                ParamValue::Text(
                    self.column_types
                        .iter()
                        .map(|(column, kind)| format!("{column}:{kind}"))
                        .collect::<Vec<_>>()
                        .join(","),
                ),
            )
    }
    fn reload(&mut self) {
        self.preview = match &self.locale {
            Some(locale) => vietcell_engine::cmd::file::preview_text_window(
                &self.params(),
                locale,
                self.first_column,
            ),
            None => vietcell_engine::locale::select(None, None)
                .map_err(|e| e.to_string())
                .and_then(|selected| {
                    vietcell_engine::cmd::file::preview_text_window(
                        &self.params(),
                        &selected.locale,
                        self.first_column,
                    )
                }),
        };
        if let Ok(preview) = &self.preview {
            self.first_column = preview.first_column;
            self.first_column_text = self.first_column.to_string();
        }
    }
    pub fn show(&mut self, ctx: &egui::Context, cat: &Catalogue) -> Option<ImportAction> {
        let mut action = None;
        let mut changed = false;
        let mut choosing_options = false;
        let modal=egui::Modal::new(egui::Id::unique("text-import-preview")).show(ctx,|ui|{
            ui.set_width(680.0);ui.heading(t!(cat,"Import text preview"));
            ui.label(self.path.file_name().map_or_else(String::new,|n|n.to_string_lossy().into_owned()));
            ui.horizontal(|ui|{
                let label=ui.label(t!(cat,"Text encoding"));
                let picker=egui::ComboBox::from_id_salt("import-encoding").selected_text(encoding_label(cat,self.encoding)).show_ui(ui,|ui|{
                    for key in ["auto","utf8","utf16le","utf16be","windows1258","tcvn3","vni"]{changed|=ui.selectable_value(&mut self.encoding,key,encoding_label(cat,key)).changed();}
                }); choosing_options|=picker.inner.is_some(); picker.response.labelled_by(label.id);
                let label=ui.label(t!(cat,"Column separator"));
                let picker=egui::ComboBox::from_id_salt("import-separator").selected_text(cat.translate(separator_label(self.delimiter))).show_ui(ui,|ui|{
                    for key in ["auto","comma","semicolon","tab"]{changed|=ui.selectable_value(&mut self.delimiter,key,cat.translate(separator_label(key))).changed();}
                }); choosing_options|=picker.inner.is_some(); picker.response.labelled_by(label.id);
            });
            changed|=ui.checkbox(&mut self.all_text,t!(cat,"Import every column as text")).changed();
            ui.add_enabled_ui(!self.all_text,|ui|{
                changed|=ui.checkbox(&mut self.interpret_formulas,t!(cat,"Interpret formulas in automatic columns (without calculating)")).changed();
            });
            match &self.preview{
                Ok(preview)=>{
                    ui.label(t!(cat,"Detected {encoding}; {rows} rows and {columns} columns",encoding=preview.encoding,rows=preview.row_count,columns=preview.columns).text);
                    let separator=match preview.separator{b','=>"comma",b';'=>"semicolon",b'\t'=>"tab",_=>"auto"};
                    ui.label(t!(cat,"Separator used: {separator}",separator=cat.translate(separator_label(separator))).text);
                    if let Some(confidence)=preview.confidence { ui.label(t!(cat,"Encoding confidence: {confidence}% (estimate)",confidence=confidence).text); }
                    if !preview.warnings.is_empty() {
                        ui.label(t!(cat,"Import warnings: {count}",count=preview.warnings.len()).text);
                        let height=ui.text_style_height(&egui::TextStyle::Body);
                        egui::ScrollArea::vertical().id_salt("import-decoding-warnings").max_height(80.0)
                            .show_rows(ui,height,preview.warnings.len(),|ui,range| {
                                for index in range { if let Some(warning)=preview.warnings.get(index) {
                                    let text=warning.render(cat);
                                    ui.add(egui::Label::new(&text).truncate()).on_hover_text(text);
                                }}
                            });
                    }
                    ui.label(t!(cat,"Preview shows up to 10 rows and 16 columns. Select Text to preserve identifiers."));
                    ui.horizontal(|ui|{
                        let label=ui.label(t!(cat,"First preview column"));
                        let input=ui.add(egui::TextEdit::singleline(&mut self.first_column_text).desired_width(65.0).char_limit(5)).labelled_by(label.id);
                        let chosen=self.first_column_text.parse::<usize>().ok().filter(|c| (1..=preview.columns.max(1)).contains(c));
                        let enter=input.lost_focus() && ui.input(|i|i.key_pressed(egui::Key::Enter));
                        if (ui.add_enabled(chosen.is_some(),egui::Button::new(t!(cat,"Show columns"))).clicked() || enter)
                            && let Some(column)=chosen {
                            self.first_column=column; changed=true;
                        }
                    });
                    egui::ScrollArea::both().max_height(240.0).auto_shrink([false,true])
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                        .animated(false).show(ui,|ui|{
                        egui::Grid::new("import-preview-table").striped(true).show(ui,|ui|{
                            let end=preview.first_column.saturating_add(15).min(preview.columns);
                            for col in preview.first_column..=end {
                                ui.vertical(|ui|{
                                    ui.set_width(170.0);
                                    let label=ui.label(t!(cat,"Column {number} type",number=col).text);
                                    let mut chosen=self.column_types.get(&col).copied().unwrap_or("auto");
                                    let picker=ui.add_enabled_ui(!self.all_text,|ui|
                                        egui::ComboBox::from_id_salt(("import-column-type",col)).width(160.0).truncate().selected_text(cat.translate(column_type_label(chosen))).show_ui(ui,|ui|{
                                            for key in ["auto","text","number","date-dmy","date-mdy","date-ymd","skip"] {
                                                if ui.selectable_value(&mut chosen,key,cat.translate(column_type_label(key))).changed() {
                                                    if chosen=="auto" { self.column_types.remove(&col); }
                                                    else { self.column_types.insert(col,chosen); }
                                                    changed=true;
                                                }
                                            }
                                        })).inner;
                                    choosing_options|=picker.inner.is_some(); picker.response.labelled_by(label.id);
                                });
                            }ui.end_row();
                            for row in &preview.rows{for field in row{ui.label(field);}ui.end_row();}
                        });
                    });
                },
                Err(error)=>{ui.label(t!(cat,"Preview failed: {detail}",detail=error).text);},
            }
            ui.horizontal(|ui|{
                if ui.add_enabled(self.preview.is_ok() && !changed && !choosing_options,egui::Button::new(t!(cat,"Import"))).clicked(){action=Some(ImportAction::Apply(self.params()));}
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
fn column_type_label(key: &str) -> &'static str {
    match key {
        "text" => t!("Text"),
        "number" => t!("Number"),
        "date-dmy" => t!("Date (day/month/year)"),
        "date-mdy" => t!("Date (month/day/year)"),
        "date-ymd" => t!("Date (year/month/day)"),
        "skip" => t!("Skip column"),
        _ => t!("Automatic"),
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
        "tcvn3" => cat.translate(t!("TCVN3 (ABC)")),
        "vni" => cat.translate(t!("VNI Windows")),
        _ => cat.translate(t!("Automatic")),
    }
}
