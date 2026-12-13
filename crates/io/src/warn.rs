//! Located format warnings remain structured until a client chooses its language.
use vietcell_i18n::{Catalogue, t};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarningKind {
    Loss,
    Unreadable,
    Repair,
    ExtensionMismatch,
    Notice,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warning {
    pub location: String,
    pub kind: WarningKind,
    pub detail_key: &'static str,
}
impl Warning {
    pub fn render(&self, catalogue: &Catalogue) -> String {
        let message = catalogue.translate(self.detail_key);
        if self.location.is_empty() {
            return message.to_owned();
        }
        t!(
            catalogue,
            "{message}: {about}",
            message = message,
            about = &self.location
        )
        .text
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_warning_is_translated_but_the_cell_reference_is_not() {
        let warning = Warning {
            location: "Bảng điểm!$A$1".into(),
            kind: WarningKind::ExtensionMismatch,
            detail_key: "The file content differs from its extension",
        };
        assert_eq!(
            warning.render(&Catalogue::vietnamese().unwrap()),
            "Nội dung tệp khác với phần mở rộng: Bảng điểm!$A$1"
        );
        assert_eq!(
            warning.render(&Catalogue::source()),
            "The file content differs from its extension: Bảng điểm!$A$1"
        );
    }
}
