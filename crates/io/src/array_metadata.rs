//! Dynamic array extents, resolved through workbook relationships.
use crate::Error;
use quick_xml::{Reader, events::Event};
use std::{
    collections::BTreeMap,
    io::{Cursor, Read},
};
use vietcell_core::addr::{CellAddr, RangeAddr};
fn bad(e: impl std::fmt::Display) -> Error {
    Error::Corrupt(e.to_string())
}
pub(crate) fn xml(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<String, Error> {
    let mut file = zip.by_name(name).map_err(bad)?;
    let mut data = String::new();
    file.read_to_string(&mut data).map_err(bad)?;
    Ok(data)
}
pub(crate) fn attrs(
    tag: &quick_xml::events::BytesStart<'_>,
) -> Result<BTreeMap<String, String>, Error> {
    tag.attributes()
        .map(|attr| {
            let a = attr.map_err(bad)?;
            Ok((
                a.key.local_name().as_ref().to_owned(),
                quick_xml::escape::unescape(a.value.as_ref())
                    .map_err(bad)?
                    .into_owned(),
            ))
        })
        .collect()
}
pub(crate) fn resolve(base: &str, target: &str) -> String {
    let path = if target.starts_with('/') {
        target.trim_start_matches('/').to_owned()
    } else {
        format!("{base}{target}")
    };
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            _ => parts.push(part),
        }
    }
    parts.join("/")
}
pub(crate) struct Metadata {
    pub form: crate::SpreadsheetForm,
    pub layouts: BTreeMap<String, crate::FileLayout>,
    pub arrays: BTreeMap<String, BTreeMap<CellAddr, RangeAddr>>,
    pub names: Vec<crate::FileDefinedName>,
    pub notes: BTreeMap<String, BTreeMap<CellAddr, crate::FileNote>>,
    /// Settings skipped because they could not be interpreted, by sheet and range.
    pub warnings: Vec<crate::Warning>,
}
pub(crate) fn read(bytes: &[u8]) -> Result<Metadata, Error> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(bad)?;
    let root = xml(&mut zip, "_rels/.rels")?;
    let mut reader = Reader::from_str(&root);
    let mut workbook_path = None;
    loop {
        match reader.read_event().map_err(bad)? {
            Event::Start(tag) | Event::Empty(tag)
                if tag.local_name().as_ref() == "Relationship" =>
            {
                let a = attrs(&tag)?;
                if a.get("TargetMode").is_some_and(|s| s == "External") {
                    continue;
                }
                if a.get("Type")
                    .is_some_and(|s| s.ends_with("/officeDocument"))
                    && let Some(target) = a.get("Target")
                {
                    workbook_path = Some(resolve("", target));
                    break;
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let workbook_path = workbook_path.ok_or_else(|| bad("missing workbook relationship"))?;
    let (directory, filename) = workbook_path
        .rsplit_once('/')
        .unwrap_or(("", &workbook_path));
    let base = if directory.is_empty() {
        String::new()
    } else {
        format!("{directory}/")
    };
    let mut paths = BTreeMap::new();
    let relationships = xml(&mut zip, &format!("{base}_rels/{filename}.rels"))?;
    let mut reader = Reader::from_str(&relationships);
    loop {
        match reader.read_event().map_err(bad)? {
            Event::Start(tag) | Event::Empty(tag)
                if tag.local_name().as_ref() == "Relationship" =>
            {
                let a = attrs(&tag)?;
                if a.get("TargetMode").is_some_and(|s| s == "External") {
                    continue;
                }
                if let (Some(id), Some(target)) = (a.get("Id"), a.get("Target")) {
                    paths.insert(id.clone(), resolve(&base, target));
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let workbook = xml(&mut zip, &workbook_path)?;
    let form = crate::conformance::workbook(&workbook)?;
    let mut reader = Reader::from_str(&workbook);
    let mut sheets = Vec::new();
    let mut names = Vec::new();
    loop {
        match reader.read_event().map_err(bad)? {
            Event::Start(tag) | Event::Empty(tag) if tag.local_name().as_ref() == "sheet" => {
                let a = attrs(&tag)?;
                if let (Some(name), Some(path)) =
                    (a.get("name"), a.get("id").and_then(|id| paths.get(id)))
                {
                    sheets.push((name.clone(), path.clone()));
                }
            }
            Event::Start(tag) if tag.local_name().as_ref() == "definedName" => {
                let a = attrs(&tag)?;
                let formula = reader.read_text(tag.name()).map_err(bad)?;
                let formula = quick_xml::escape::unescape(&formula)
                    .map_err(bad)?
                    .into_owned();
                let name = a
                    .get("name")
                    .cloned()
                    .ok_or_else(|| bad("missing defined name"))?;
                let comment = a.get("comment").cloned().unwrap_or_default();
                if names.len() >= 10_000
                    || name.chars().count() > 255
                    || formula.chars().count() > 8192
                    || comment.chars().count() > 32767
                {
                    return Err(Error::Limit("defined name count or text length"));
                }
                names.push(crate::FileDefinedName {
                    name,
                    scope: a
                        .get("localSheetId")
                        .map(|s| s.parse::<usize>())
                        .transpose()
                        .map_err(bad)?,
                    formula,
                    comment,
                    hidden: a.get("hidden").is_some_and(|s| s == "1" || s == "true"),
                });
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let mut result = BTreeMap::new();
    let mut notes = BTreeMap::new();
    let mut layouts = BTreeMap::new();
    let mut warnings = Vec::new();
    for (sheet_index, (name, path)) in sheets.into_iter().enumerate() {
        if !path.ends_with(".xml") {
            continue;
        }
        notes.insert(name.clone(), crate::notes::read_sheet(&mut zip, &path)?);
        let content = xml(&mut zip, &path)?;
        let mut layout = crate::layout::read(&content, &names, sheet_index)?;
        let settings = crate::sheet_settings::read(&content, &name, &mut warnings)?;
        layout.validations = settings.validations;
        layout.view = settings.view;
        layout.outline = settings.outline;
        layouts.insert(name.clone(), layout);
        let mut reader = Reader::from_str(&content);
        let mut address = None;
        let mut ranges = BTreeMap::new();
        let (mut top, mut left, mut bottom, mut right) = (u32::MAX, u32::MAX, 0, 0);
        let mut count = 0usize;
        loop {
            match reader.read_event().map_err(bad)? {
                Event::Start(tag) | Event::Empty(tag) => {
                    if tag.local_name().as_ref() == "c" {
                        count = count.saturating_add(1);
                        if count > crate::MAX_CELLS {
                            return Err(Error::Limit("2000000 stored cells per sheet"));
                        }
                        address = attrs(&tag)?
                            .get("r")
                            .map(|s| s.parse::<CellAddr>())
                            .transpose()
                            .map_err(bad)?;
                        // Resolve bounds from relationships, regardless of the part's
                        // directory name, before an independent reader allocates a grid.
                        if let Some(at) = address {
                            top = top.min(at.row());
                            left = left.min(at.column());
                            bottom = bottom.max(at.row());
                            right = right.max(at.column());
                            if u64::from(bottom - top + 1) * u64::from(right - left + 1)
                                > crate::MAX_CELLS as u64
                            {
                                return Err(Error::Limit(
                                    "2000000 cells in dense import rectangle",
                                ));
                            }
                        }
                    } else if tag.local_name().as_ref() == "f" {
                        let a = attrs(&tag)?;
                        if a.get("t").is_some_and(|s| s == "array")
                            && let (Some(at), Some(range)) = (address, a.get("ref"))
                        {
                            let range = range.parse::<RangeAddr>().map_err(bad)?;
                            if range.first() != at
                                || u64::from(range.row_count()) * u64::from(range.column_count())
                                    > 100_000
                            {
                                return Err(Error::Limit("100000 array formula cells"));
                            }
                            ranges.insert(at, range);
                        }
                    }
                }
                Event::End(tag) if tag.local_name().as_ref() == "c" => address = None,
                Event::Eof => break,
                _ => {}
            }
        }
        result.insert(name, ranges);
    }
    Ok(Metadata {
        form,
        layouts,
        arrays: result,
        notes,
        warnings,
        names: names
            .into_iter()
            .filter(|n| !matches!(n.name.as_str(), "_xlnm.Print_Area" | "_xlnm.Print_Titles"))
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn archive(sheet: &str) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (path, xml) in [
            (
                "_rels/.rels",
                r#"<Relationships><Relationship Type="urn:test/officeDocument" Target="/custom/book.xml"/></Relationships>"#,
            ),
            (
                "custom/book.xml",
                r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="urn:r"><sheets><sheet name="Demo" r:id="sheet1"/></sheets></workbook>"#,
            ),
            (
                "custom/_rels/book.xml.rels",
                r#"<Relationships><Relationship Id="sheet1" Target="../sheets/data.xml"/></Relationships>"#,
            ),
            ("sheets/data.xml", sheet),
        ] {
            zip.start_file(path, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(xml.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    #[test]
    fn array_metadata_resolves_nonstandard_workbook_and_sheet_relationships() {
        let bytes = archive(
            r#"<worksheet><sheetData><row><c r="B2"><f t="array" ref="B2:B4">SEQUENCE(3)</f></c></row></sheetData></worksheet>"#,
        );
        let result = read(&bytes).unwrap();
        assert_eq!(
            result.arrays["Demo"][&"B2".parse().unwrap()].to_string(),
            "B2:B4"
        );
    }

    #[test]
    fn resolved_sheet_paths_keep_the_dense_import_bound() {
        let bytes = archive(
            r#"<worksheet><sheetData><row><c r="A1"/><c r="XFD1048576"/></row></sheetData></worksheet>"#,
        );
        assert!(matches!(read(&bytes), Err(Error::Limit(_))));
    }
}
