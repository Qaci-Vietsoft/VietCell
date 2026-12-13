//! Detect the workbook namespace form; this does not perform schema conformance validation.
use crate::Error;
use quick_xml::{Reader, events::Event};
use vietcell_i18n::t;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpreadsheetForm {
    Strict,
    Transitional,
}
impl SpreadsheetForm {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Strict => "strict",
            Self::Transitional => "transitional",
        }
    }
    pub const fn notice(self) -> &'static str {
        match self {
            Self::Strict => t!("XLSX workbook form: Strict"),
            Self::Transitional => t!("XLSX workbook form: Transitional"),
        }
    }
}
pub(crate) fn workbook(xml: &str) -> Result<SpreadsheetForm, Error> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader
            .read_event()
            .map_err(|e| Error::Corrupt(e.to_string()))?
        {
            Event::Start(tag) | Event::Empty(tag) => {
                if tag.local_name().as_ref() != "workbook" {
                    return Err(Error::Corrupt(
                        "expected a workbook root element".to_owned(),
                    ));
                }
                let name = tag.name();
                let namespace_key = name
                    .as_ref()
                    .split_once(':')
                    .map(|(prefix, _)| format!("xmlns:{prefix}"))
                    .unwrap_or_else(|| "xmlns".to_owned());
                let mut namespace = None;
                for attribute in tag.attributes().with_checks(true) {
                    let a = attribute.map_err(|e| Error::Corrupt(e.to_string()))?;
                    if a.key.as_ref() == namespace_key {
                        namespace = Some(
                            quick_xml::escape::unescape(a.value.as_ref())
                                .map_err(|e| Error::Corrupt(e.to_string()))?
                                .into_owned(),
                        );
                    }
                }
                return match namespace.as_deref() {
                    Some("http://purl.oclc.org/ooxml/spreadsheetml/main") => {
                        Ok(SpreadsheetForm::Strict)
                    }
                    Some("http://schemas.openxmlformats.org/spreadsheetml/2006/main") => {
                        Ok(SpreadsheetForm::Transitional)
                    }
                    other => Err(Error::Unsupported(format!(
                        "SpreadsheetML workbook namespace: {}",
                        other
                            .unwrap_or("missing")
                            .chars()
                            .take(256)
                            .collect::<String>()
                    ))),
                };
            }
            Event::DocType(_) => return Err(Error::Limit("XML entity expansion 0")),
            Event::Eof => return Err(Error::Corrupt("missing workbook root element".to_owned())),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn form_uses_the_actual_root_namespace_and_not_an_unused_prefix() {
        assert_eq!(
            workbook(r#"<s:workbook xmlns:s="http://purl.oclc.org/ooxml/spreadsheetml/main"/>"#)
                .unwrap(),
            SpreadsheetForm::Strict
        );
        assert_eq!(workbook(r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:unused="http://purl.oclc.org/ooxml/spreadsheetml/main"/>"#).unwrap(),SpreadsheetForm::Transitional);
        assert!(
            workbook(r#"<workbook xmlns:unused="http://purl.oclc.org/ooxml/spreadsheetml/main"/>"#)
                .is_err()
        );
        assert!(
            workbook(r#"<wrong xmlns="http://purl.oclc.org/ooxml/spreadsheetml/main"/>"#).is_err()
        );
    }
}
