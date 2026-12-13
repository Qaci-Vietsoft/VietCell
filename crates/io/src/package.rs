//! Bounds checked before passing a package to its content reader. No extraction to disk.
use crate::{Error, MAX_FILE_BYTES};
use quick_xml::{Reader, events::Event};
use std::{
    cell::Cell,
    io::Read,
    ops::{Deref, DerefMut},
    rc::Rc,
};
mod cursor;
mod text_budget;
pub(crate) struct BoundedArchive<'a> {
    pub archive: zip::ZipArchive<cursor::TrackedCursor<'a>>,
    position: Rc<Cell<u64>>,
}
impl<'a> Deref for BoundedArchive<'a> {
    type Target = zip::ZipArchive<cursor::TrackedCursor<'a>>;
    fn deref(&self) -> &Self::Target {
        &self.archive
    }
}
impl DerefMut for BoundedArchive<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.archive
    }
}
pub use text_budget::{
    MAX_ATTRIBUTE_CHARACTERS, MAX_CELL_CHARACTERS, MAX_FORMULA_CHARACTERS, MAX_IMPORTED_TEXT_BYTES,
    MAX_XML_ATTRIBUTES,
};

pub const MAX_ENTRIES: usize = 10_000;
pub const MAX_UNCOMPRESSED: u64 = 512 * 1024 * 1024;
pub const MAX_PART_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_COMPRESSION_RATIO: u64 = 500;
pub const MAX_XML_DEPTH: usize = 128;
pub struct PackageInfo {
    pub manual_calculation: bool,
    pub date_1904: bool,
    pub has_unmodelled_parts: bool,
}
pub(crate) fn bounded_archive(bytes: &[u8]) -> Result<BoundedArchive<'_>, Error> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(Error::Limit("128 MiB input"));
    }
    let position = Rc::new(Cell::new(0));
    let reader = cursor::TrackedCursor::new(bytes, position.clone());
    let archive = zip::ZipArchive::new(reader)
        .map_err(|e| Error::Corrupt(format!("ZIP at byte {}: {e}", position.get())))?;
    let mut archive = BoundedArchive { archive, position };
    if archive.len() > MAX_ENTRIES {
        return Err(Error::Limit("10000 archive entries"));
    }
    let mut total = 0u64;
    let position = archive.position.clone();
    for at in 0..archive.len() {
        let file = archive
            .by_index(at)
            .map_err(|e| Error::Corrupt(format!("ZIP at byte {}: {e}", position.get())))?;
        if file.size() > MAX_PART_BYTES {
            return Err(Error::Limit("64 MiB archive part"));
        }
        total = total
            .checked_add(file.size())
            .ok_or(Error::Limit("uncompressed archive size"))?;
        if total > MAX_UNCOMPRESSED {
            return Err(Error::Limit("512 MiB uncompressed archive"));
        }
        if file.size()
            > file
                .compressed_size()
                .max(1)
                .saturating_mul(MAX_COMPRESSION_RATIO)
        {
            return Err(Error::Limit("compression ratio 500"));
        }
    }
    Ok(archive)
}
pub fn inspect(bytes: &[u8]) -> Result<PackageInfo, Error> {
    inspect_xml(bounded_archive(bytes)?)
}
pub(crate) fn inspect_xml(mut archive: BoundedArchive<'_>) -> Result<PackageInfo, Error> {
    let mut info = PackageInfo {
        manual_calculation: false,
        date_1904: false,
        has_unmodelled_parts: false,
    };
    let mut text_budget = text_budget::TextBudget::default();
    let position = archive.position.clone();
    for at in 0..archive.len() {
        let mut file = archive
            .by_index(at)
            .map_err(|e| Error::Corrupt(format!("ZIP at byte {}: {e}", position.get())))?;
        let name = file
            .name()
            .map_err(|e| Error::Corrupt(e.to_string()))?
            .into_owned();
        if name.contains("/charts/")
            || (name.contains("/drawings/") && !name.ends_with(".vml"))
            || name.contains("vbaProject")
            || name.contains("/pivot")
            || name.contains("/threadedComments")
            || name.contains("/externalLinks/")
        {
            info.has_unmodelled_parts = true;
        }
        if !(name.ends_with(".xml") || name.ends_with(".rels") || name.ends_with(".vml")) {
            continue;
        }
        let mut data = Vec::new();
        data.try_reserve(usize::try_from(file.size()).map_err(|_| Error::Limit("XML part size"))?)
            .map_err(|_| Error::Limit("XML allocation"))?;
        file.read_to_end(&mut data).map_err(|e| {
            Error::Corrupt(format!(
                "ZIP part {} at byte {}: {e}",
                name.chars().take(256).collect::<String>(),
                position.get()
            ))
        })?;
        let mut reader = Reader::from_reader(data.as_slice());
        let mut part_budget = text_budget::PartBudget::default();
        let mut depth = 0usize;
        loop {
            let event = reader.read_event().map_err(|e| {
                Error::Corrupt(format!(
                    "XML part {} at byte {}: {e}",
                    name.chars().take(256).collect::<String>(),
                    reader.error_position()
                ))
            })?;
            part_budget.event(&event, &mut text_budget)?;
            if matches!(event, Event::Start(_)) {
                depth += 1;
                if depth > MAX_XML_DEPTH {
                    return Err(Error::Limit("XML nesting depth 128"));
                }
            }
            if matches!(event, Event::End(_)) {
                depth = depth
                    .checked_sub(1)
                    .ok_or_else(|| Error::Corrupt("unbalanced XML".to_owned()))?;
            }
            match event {
                Event::Start(ref tag) | Event::Empty(ref tag) => {
                    if tag.local_name().as_ref() == "calcPr" {
                        for attr in tag.attributes().with_checks(true) {
                            let a = attr.map_err(|e| Error::Corrupt(e.to_string()))?;
                            if a.key.local_name().as_ref() == "calcMode" {
                                info.manual_calculation = a.value.as_ref() == "manual";
                            }
                        }
                    }
                    if matches!(
                        tag.local_name().as_ref(),
                        "conditionalFormatting"
                            | "dataValidations"
                            | "mergeCells"
                            | "drawing"
                            | "tableParts"
                    ) {
                        info.has_unmodelled_parts = true;
                    }
                    if tag.local_name().as_ref() == "workbookPr" {
                        for attr in tag.attributes().with_checks(true) {
                            let a = attr.map_err(|e| Error::Corrupt(e.to_string()))?;
                            if a.key.local_name().as_ref() == "date1904" {
                                info.date_1904 = matches!(a.value.as_ref(), "1" | "true");
                            }
                        }
                    }
                }
                Event::DocType(_) => {
                    return Err(Error::Limit("XML entity expansion 0"));
                }
                Event::Eof => {
                    if depth != 0 {
                        return Err(Error::Corrupt(format!(
                            "XML part {} at byte {}: unterminated XML",
                            name.chars().take(256).collect::<String>(),
                            reader.buffer_position()
                        )));
                    }
                    break;
                }
                _ => {}
            }
        }
        part_budget.finish(&mut text_budget)?;
    }
    text_budget.validate()?;
    Ok(info)
}
