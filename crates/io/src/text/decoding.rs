use super::{Encoding, detect_encoding, legacy};
use crate::{Error, MAX_FILE_BYTES};
use unicode_normalization::UnicodeNormalization;
pub const MAX_DECODING_ERRORS: usize = 10_000;
/// Replacement offsets are sorted UTF-8 offsets in `text`, excluding any consumed BOM.
#[derive(Debug)]
pub struct DecodedText {
    pub text: String,
    pub encoding: Encoding,
    pub replacement_offsets: Vec<usize>,
}
pub fn decode_with_warnings(bytes: &[u8], encoding: Encoding) -> Result<DecodedText, Error> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(Error::Limit("128 MiB input"));
    }
    let selected = if encoding == Encoding::Auto {
        detect_encoding(bytes)?.encoding
    } else {
        encoding
    };
    if matches!(selected, Encoding::Tcvn3 | Encoding::Vni) {
        let text = legacy::decode(bytes, selected)?.text;
        if text.contains('\0') {
            return Err(Error::Corrupt("NUL in delimited text".into()));
        }
        return Ok(DecodedText {
            text,
            encoding: selected,
            replacement_offsets: Vec::new(),
        });
    }
    let (codec, bytes) = match selected {
        Encoding::Utf16Le => (
            encoding_rs::UTF_16LE,
            bytes.strip_prefix(&[0xff, 0xfe]).unwrap_or(bytes),
        ),
        Encoding::Utf16Be => (
            encoding_rs::UTF_16BE,
            bytes.strip_prefix(&[0xfe, 0xff]).unwrap_or(bytes),
        ),
        Encoding::Windows1258 => (encoding_rs::WINDOWS_1258, bytes),
        _ => (
            encoding_rs::UTF_8,
            bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes),
        ),
    };
    let (quick, errors) = codec.decode_without_bom_handling(bytes);
    let (mut text, mut replacement_offsets) = (String::new(), Vec::new());
    if !errors {
        text = quick.into_owned();
    } else {
        drop(quick);
        let mut decoder = codec.new_decoder_without_bom_handling();
        let mut remaining = bytes;
        loop {
            let mut output = [0u8; 4096];
            let (result, read, written) =
                decoder.decode_to_utf8_without_replacement(remaining, &mut output, true);
            let chunk = output
                .get(..written)
                .ok_or_else(|| Error::Corrupt("decoder output bounds".into()))?;
            text.push_str(std::str::from_utf8(chunk).map_err(|e| Error::Corrupt(e.to_string()))?);
            remaining = remaining
                .get(read..)
                .ok_or_else(|| Error::Corrupt("decoder input bounds".into()))?;
            match result {
                encoding_rs::DecoderResult::InputEmpty => break,
                encoding_rs::DecoderResult::Malformed(_, _) => {
                    if replacement_offsets.len() >= MAX_DECODING_ERRORS {
                        return Err(Error::Limit("10000 undecodable sequences"));
                    }
                    replacement_offsets.push(text.len());
                    text.push('\u{fffd}');
                }
                encoding_rs::DecoderResult::OutputFull if read == 0 && written == 0 => {
                    return Err(Error::Corrupt("decoder made no progress".into()));
                }
                _ => {}
            }
        }
    }
    // NFC is the conventional representation of Windows-1258's decomposed tone marks.
    // When replacements exist, retain offsets by leaving normalization until the cells exist.
    if selected == Encoding::Windows1258 && replacement_offsets.is_empty() {
        text = text.nfc().collect();
    }
    if text.contains('\0') {
        return Err(Error::Corrupt("NUL in delimited text".into()));
    }
    Ok(DecodedText {
        text,
        encoding: selected,
        replacement_offsets,
    })
}
