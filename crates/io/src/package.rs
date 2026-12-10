//! Bounds checked before passing a package to its content reader. No extraction to disk.
use crate::{Error, MAX_CELLS, MAX_FILE_BYTES};
use quick_xml::{Reader, events::Event};
use std::io::{Cursor, Read};
use vietcell_core::addr::CellAddr;

pub const MAX_ENTRIES: usize = 10_000;
pub const MAX_UNCOMPRESSED: u64 = 512 * 1024 * 1024;
pub const MAX_COMPRESSION_RATIO: u64 = 500;
pub const MAX_XML_DEPTH: usize = 128;
pub struct PackageInfo {
    pub manual_calculation: bool,
    pub date_1904: bool,
    pub has_unmodelled_parts: bool,
}
pub(crate) fn bounded_archive(bytes: &[u8]) -> Result<zip::ZipArchive<Cursor<&[u8]>>, Error> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(Error::Limit("128 MiB input"));
    }
    let mut archive =
        zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| Error::Corrupt(e.to_string()))?;
    if archive.len() > MAX_ENTRIES {
        return Err(Error::Limit("10000 archive entries"));
    }
    let mut total = 0u64;
    for at in 0..archive.len() {
        let file = archive
            .by_index(at)
            .map_err(|e| Error::Corrupt(e.to_string()))?;
        if file.size() > 64 * 1024 * 1024 {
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
pub(crate) fn inspect_xml(
    mut archive: zip::ZipArchive<Cursor<&[u8]>>,
) -> Result<PackageInfo, Error> {
    let mut info = PackageInfo {
        manual_calculation: false,
        date_1904: false,
        has_unmodelled_parts: false,
    };
    for at in 0..archive.len() {
        let mut file = archive
            .by_index(at)
            .map_err(|e| Error::Corrupt(e.to_string()))?;
        let name = file
            .name()
            .map_err(|e| Error::Corrupt(e.to_string()))?
            .into_owned();
        if name.contains("/charts/")
            || name.contains("/drawings/")
            || name.contains("vbaProject")
            || name.contains("/pivot")
            || name.contains("/comments")
            || name.contains("/externalLinks/")
        {
            info.has_unmodelled_parts = true;
        }
        if !name.ends_with(".xml") {
            continue;
        }
        let mut data = Vec::new();
        data.try_reserve(usize::try_from(file.size()).map_err(|_| Error::Limit("XML part size"))?)
            .map_err(|_| Error::Limit("XML allocation"))?;
        file.read_to_end(&mut data)
            .map_err(|e| Error::Corrupt(e.to_string()))?;
        let mut reader = Reader::from_reader(data.as_slice());
        let mut depth = 0usize;
        let mut top = u32::MAX;
        let mut left = u32::MAX;
        let mut bottom = 0;
        let mut right = 0;
        let mut count = 0usize;
        loop {
            let event = reader
                .read_event()
                .map_err(|e| Error::Corrupt(e.to_string()))?;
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
                            | "definedNames"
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
                    if name.contains("/worksheets/") && tag.local_name().as_ref() == "c" {
                        count = count.checked_add(1).ok_or(Error::Limit("stored cells"))?;
                        if count > MAX_CELLS {
                            return Err(Error::Limit("2000000 stored cells per sheet"));
                        }
                        for attr in tag.attributes().with_checks(true) {
                            let a = attr.map_err(|e| Error::Corrupt(e.to_string()))?;
                            if a.key.local_name().as_ref() == "r" {
                                let text = a.value.as_ref();
                                let address = text
                                    .parse::<CellAddr>()
                                    .map_err(|e| Error::Corrupt(e.to_string()))?;
                                top = top.min(address.row());
                                bottom = bottom.max(address.row());
                                left = left.min(address.column());
                                right = right.max(address.column());
                            }
                        }
                        if bottom > 0
                            && u64::from(bottom - top + 1) * u64::from(right - left + 1)
                                > MAX_CELLS as u64
                        {
                            return Err(Error::Limit("2000000 cells in dense import rectangle"));
                        }
                    }
                }
                Event::DocType(_) => {
                    return Err(Error::Unsupported(
                        "XML document types and entity definitions".to_owned(),
                    ));
                }
                Event::Eof => {
                    if depth != 0 {
                        return Err(Error::Corrupt("unterminated XML".to_owned()));
                    }
                    break;
                }
                _ => {}
            }
        }
    }
    Ok(info)
}
