//! Native path selection is replaceable in interaction tests; commands own all file access.
use std::path::PathBuf;
use vietcell_i18n::{Catalogue, t};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Open,
    Save,
    ExportText,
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
                    &["xlsx", "csv", "tsv", "txt"],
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
        }
    }
}
pub struct Conversion {
    pub command: &'static str,
    pub path: PathBuf,
}
