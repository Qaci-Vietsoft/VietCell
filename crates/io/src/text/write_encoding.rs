//! Encoders share the recorded Vietnamese mapping tables with the decoder.
use super::{Encoding, legacy, tables};
use crate::Error;
use std::{collections::BTreeMap, sync::OnceLock};
use unicode_normalization::UnicodeNormalization;

static TCVN3: OnceLock<BTreeMap<char, &'static [u8]>> = OnceLock::new();
static VNI: OnceLock<BTreeMap<char, &'static [u8]>> = OnceLock::new();

pub(super) fn legacy_encoding(encoding: Encoding) -> bool {
    matches!(
        encoding,
        Encoding::Windows1258 | Encoding::Tcvn3 | Encoding::Vni
    )
}
fn allocation() -> Error {
    Error::Limit("text encoding allocation")
}
fn extend(bytes: &mut Vec<u8>, part: &[u8]) -> Result<(), Error> {
    bytes.try_reserve(part.len()).map_err(|_| allocation())?;
    bytes.extend_from_slice(part);
    Ok(())
}
/// None means unrepresentable; no replacement bytes are returned.
pub(super) fn encode(text: &str, encoding: Encoding) -> Result<Option<Vec<u8>>, Error> {
    let mut bytes = Vec::new();
    bytes.try_reserve(text.len()).map_err(|_| allocation())?;
    match encoding {
        Encoding::Utf8 => extend(&mut bytes, text.as_bytes())?,
        Encoding::Utf16Le | Encoding::Utf16Be => {
            for unit in text.encode_utf16() {
                let part = if encoding == Encoding::Utf16Le {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                };
                extend(&mut bytes, &part)?;
            }
        }
        Encoding::Windows1258 => {
            for c in text.chars() {
                if c.is_ascii() {
                    bytes.push(c as u8);
                    continue;
                }
                let mut raw = [0u8; 4];
                let scalar = c.encode_utf8(&mut raw);
                let (direct, _, errors) = encoding_rs::WINDOWS_1258.encode(scalar);
                if !errors {
                    extend(&mut bytes, &direct)?;
                    continue;
                }
                // Windows-1258 carries vowel shapes as base letters and Vietnamese tones
                // as combining marks. Decompose only an unrepresentable scalar so marks
                // with equal combining classes are never reordered across source scalars.
                let (mut base, mut tones) = (String::new(), String::new());
                for part in scalar.nfd() {
                    if matches!(
                        part,
                        '\u{300}' | '\u{301}' | '\u{303}' | '\u{309}' | '\u{323}'
                    ) {
                        tones.push(part);
                    } else {
                        base.push(part);
                    }
                }
                let prepared = base.nfc().chain(tones.chars()).collect::<String>();
                let (encoded, _, errors) = encoding_rs::WINDOWS_1258.encode(&prepared);
                if errors {
                    return Ok(None);
                }
                extend(&mut bytes, &encoded)?;
            }
        }
        Encoding::Tcvn3 | Encoding::Vni => {
            let (cache, table) = if encoding == Encoding::Tcvn3 {
                (&TCVN3, tables::TCVN3)
            } else {
                (&VNI, tables::VNI)
            };
            let reverse =
                cache.get_or_init(|| table.iter().map(|&(bytes, c)| (c, bytes)).collect());
            for c in text.chars() {
                if let Some(pattern) = reverse.get(&c) {
                    extend(&mut bytes, pattern)?;
                } else if c.is_ascii() {
                    bytes.push(c as u8);
                } else {
                    let mut raw = [0u8; 4];
                    let scalar = c.encode_utf8(&mut raw);
                    let (encoded, _, errors) = encoding_rs::WINDOWS_1252.encode(scalar);
                    if errors {
                        return Ok(None);
                    }
                    extend(&mut bytes, &encoded)?;
                }
            }
        }
        Encoding::Auto => return Err(Error::Unsupported("automatic text export encoding".into())),
    }
    Ok(Some(bytes))
}
pub(super) fn roundtrips(text: &str, bytes: &[u8], encoding: Encoding) -> bool {
    match encoding {
        Encoding::Tcvn3 | Encoding::Vni => {
            legacy::decode(bytes, encoding).is_ok_and(|decoded| decoded.text == text)
        }
        Encoding::Windows1258 => {
            let (decoded, errors) = encoding_rs::WINDOWS_1258.decode_without_bom_handling(bytes);
            !errors && decoded.nfc().eq(text.chars())
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_recorded_vietnamese_letter_is_representable_without_substitution() {
        for &(_, letter) in tables::TCVN3 {
            let source = letter.to_string();
            for encoding in [Encoding::Windows1258, Encoding::Tcvn3, Encoding::Vni] {
                let bytes = encode(&source, encoding).unwrap().unwrap();
                assert!(
                    roundtrips(&source, &bytes, encoding),
                    "{letter} in {encoding:?}"
                );
            }
        }
    }
}
