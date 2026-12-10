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
fn xml(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<String, Error> {
    let mut file = zip.by_name(name).map_err(bad)?;
    let mut data = String::new();
    file.read_to_string(&mut data).map_err(bad)?;
    Ok(data)
}
fn attrs(tag: &quick_xml::events::BytesStart<'_>) -> Result<BTreeMap<String, String>, Error> {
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
fn resolve(base: &str, target: &str) -> String {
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
pub(crate) fn read(bytes: &[u8]) -> Result<BTreeMap<String, BTreeMap<CellAddr, RangeAddr>>, Error> {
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
    let mut reader = Reader::from_str(&workbook);
    let mut sheets = Vec::new();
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
            Event::Eof => break,
            _ => {}
        }
    }
    let mut result = BTreeMap::new();
    for (name, path) in sheets {
        if !path.ends_with(".xml") {
            continue;
        }
        let content = xml(&mut zip, &path)?;
        let mut reader = Reader::from_str(&content);
        let mut address = None;
        let mut ranges = BTreeMap::new();
        loop {
            match reader.read_event().map_err(bad)? {
                Event::Start(tag) | Event::Empty(tag) => {
                    if tag.local_name().as_ref() == "c" {
                        address = attrs(&tag)?
                            .get("r")
                            .map(|s| s.parse::<CellAddr>())
                            .transpose()
                            .map_err(bad)?;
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
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn array_metadata_resolves_nonstandard_workbook_and_sheet_relationships() {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (path, xml) in [
            (
                "_rels/.rels",
                r#"<Relationships><Relationship Type="urn:test/officeDocument" Target="/custom/book.xml"/></Relationships>"#,
            ),
            (
                "custom/book.xml",
                r#"<workbook xmlns:r="urn:r"><sheets><sheet name="Demo" r:id="sheet1"/></sheets></workbook>"#,
            ),
            (
                "custom/_rels/book.xml.rels",
                r#"<Relationships><Relationship Id="sheet1" Target="../sheets/data.xml"/></Relationships>"#,
            ),
            (
                "sheets/data.xml",
                r#"<worksheet><sheetData><row><c r="B2"><f t="array" ref="B2:B4">SEQUENCE(3)</f></c></row></sheetData></worksheet>"#,
            ),
        ] {
            zip.start_file(path, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(xml.as_bytes()).unwrap();
        }
        let bytes = zip.finish().unwrap().into_inner();
        let result = read(&bytes).unwrap();
        assert_eq!(result["Demo"][&"B2".parse().unwrap()].to_string(), "B2:B4");
    }
}
