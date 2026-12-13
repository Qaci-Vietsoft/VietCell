//! Content decides the reader; a filename only resolves delimited-text naming.
use crate::{Error, MAX_FILE_BYTES};

pub const PREFIX_BYTES: usize = 64 * 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Xlsx,
    Xlsb,
    Xls,
    Ods,
    Delimited,
}
impl Format {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Xlsx => "xlsx",
            Self::Xlsb => "xlsb",
            Self::Xls => "xls",
            Self::Ods => "ods",
            Self::Delimited => "csv",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Detection {
    pub format: Format,
    pub extension_mismatch: bool,
    pub prefix_bytes: usize,
}

pub fn detect(bytes: &[u8], extension: Option<&str>) -> Result<Detection, Error> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(Error::Limit("128 MiB input"));
    }
    let prefix = bytes.get(..bytes.len().min(PREFIX_BYTES)).unwrap_or(bytes);
    let format = if prefix.starts_with(&craft_cfb::SIGNATURE) {
        let names = craft_cfb::directory_names(
            bytes,
            &craft_cfb::Limits {
                max_stream_size: MAX_FILE_BYTES as u64,
                max_dir_entries: 10_000,
            },
        )
        .ok_or_else(|| Error::Corrupt("compound file directory".into()))?;
        if names.iter().any(|n| {
            n.eq_ignore_ascii_case("EncryptedPackage") || n.eq_ignore_ascii_case("EncryptionInfo")
        }) {
            return Err(Error::Encrypted);
        }
        if !names
            .iter()
            .any(|n| n.eq_ignore_ascii_case("Workbook") || n.eq_ignore_ascii_case("Book"))
        {
            return Err(Error::Unsupported(
                "compound file without a workbook stream".into(),
            ));
        }
        Format::Xls
    } else if prefix.starts_with(b"PK\x03\x04") {
        let mut archive = crate::package::bounded_archive(bytes)?;
        if crate::ods::has_mimetype(&mut archive.archive) {
            Format::Ods
        } else if craft_xlsx::is_xlsb(bytes) {
            Format::Xlsb
        } else if archive.by_name("[Content_Types].xml").is_ok() {
            Format::Xlsx
        } else {
            return Err(Error::Unsupported(
                "ZIP without spreadsheet content types".into(),
            ));
        }
    } else if prefix.starts_with(b"%PDF-") {
        return Err(Error::Unsupported("PDF import".into()));
    } else {
        let utf16 = prefix.starts_with(&[0xff, 0xfe])
            || prefix.starts_with(&[0xfe, 0xff])
            || crate::text::utf16_hint(prefix).is_some();
        if !utf16
            && prefix
                .iter()
                .any(|b| *b < 0x20 && !matches!(*b, b'\t' | b'\n' | b'\r'))
        {
            return Err(Error::Unrecognized {
                inspected: prefix.len(),
            });
        }
        Format::Delimited
    };
    let extension_mismatch = extension.filter(|s| !s.is_empty()).is_some_and(|ext| {
        if format == Format::Delimited {
            !["csv", "tsv", "txt"]
                .iter()
                .any(|e| ext.eq_ignore_ascii_case(e))
        } else {
            !ext.eq_ignore_ascii_case(format.label())
        }
    });
    Ok(Detection {
        format,
        extension_mismatch,
        prefix_bytes: prefix.len(),
    })
}
