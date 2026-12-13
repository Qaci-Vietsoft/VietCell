//! Heuristic suggestions are estimates, never a guarantee; the preview always allows override.
use super::{Encoding, legacy, tables};
use crate::{Error, MAX_FILE_BYTES};
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncodingDetection {
    pub encoding: Encoding,
    pub confidence: u8,
}
fn score(text: &str) -> i64 {
    let mut score = 0i64;
    for c in text.chars() {
        if tables::TCVN3.iter().any(|(_, letter)| *letter == c) {
            score += 2;
        } else if c == '\u{fffd}' {
            score -= 30;
        } else if c.is_control() && !matches!(c, '\r' | '\n' | '\t') {
            score -= 10;
        } else if c.is_alphabetic() && !c.is_ascii() {
            score -= 3;
        }
    }
    let lower = text.to_lowercase();
    for token in lower.split(|c: char| !c.is_alphabetic()) {
        if [
            "việt",
            "nam",
            "nguyễn",
            "trần",
            "lê",
            "phạm",
            "hoàng",
            "họ",
            "tên",
            "lớp",
            "điểm",
            "bảng",
            "danh",
            "sách",
            "trường",
            "thị",
            "văn",
            "số",
            "tiền",
            "đồng",
            "ngày",
            "tháng",
            "năm",
            "học",
            "sinh",
            "của",
            "và",
            "được",
            "không",
            "nước",
            "này",
            "trong",
            "có",
            "cho",
            "từ",
            "đến",
            "người",
            "tổng",
            "sinh",
            "hà",
            "nội",
        ]
        .contains(&token)
        {
            score += 12;
        }
    }
    score
}
/// A bounded suggestion for unmarked UTF-16. Quotes at the start also cover mostly CJK
/// exports, whose non-ASCII code units need not contain a zero byte.
pub(crate) fn utf16_hint(bytes: &[u8]) -> Option<Encoding> {
    let size = bytes.len().min(64 * 1024) & !1;
    let sample = bytes.get(..size)?;
    if size < 4 {
        return None;
    }
    let even_zeros = sample.iter().step_by(2).filter(|&&b| b == 0).count();
    let odd_zeros = sample
        .iter()
        .skip(1)
        .step_by(2)
        .filter(|&&b| b == 0)
        .count();
    for (encoding, codec, zeros, other, quoted) in [
        (
            Encoding::Utf16Le,
            encoding_rs::UTF_16LE,
            odd_zeros,
            even_zeros,
            sample.starts_with(&[b'"', 0]),
        ),
        (
            Encoding::Utf16Be,
            encoding_rs::UTF_16BE,
            even_zeros,
            odd_zeros,
            sample.starts_with(&[0, b'"']),
        ),
    ] {
        if !quoted && !(zeros >= 2 && zeros > other.saturating_mul(4)) {
            continue;
        }
        // A bounded prefix can finish in the middle of a surrogate pair.
        let sample = if (bytes.len() > size || size == 64 * 1024)
            && sample.as_chunks::<2>().0.last().is_some_and(|p| {
                let high = if encoding == Encoding::Utf16Le {
                    p.get(1)
                } else {
                    p.first()
                };
                high.is_some_and(|b| (0xd8..=0xdb).contains(b))
            }) {
            sample.get(..size - 2)?
        } else {
            sample
        };
        if let Some(text) = codec.decode_without_bom_handling_and_without_replacement(sample)
            && !text
                .chars()
                .any(|c| c.is_control() && !matches!(c, '\r' | '\n' | '\t'))
        {
            return Some(encoding);
        }
    }
    None
}
pub fn detect_encoding(bytes: &[u8]) -> Result<EncodingDetection, Error> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(Error::Limit("128 MiB input"));
    }
    for (mark, encoding) in [
        (&[0xef, 0xbb, 0xbf][..], Encoding::Utf8),
        (&[0xff, 0xfe][..], Encoding::Utf16Le),
        (&[0xfe, 0xff][..], Encoding::Utf16Be),
    ] {
        if bytes.starts_with(mark) {
            return Ok(EncodingDetection {
                encoding,
                confidence: 100,
            });
        }
    }
    if let Some(encoding) = utf16_hint(bytes) {
        return Ok(EncodingDetection {
            encoding,
            confidence: 85,
        });
    }
    if std::str::from_utf8(bytes).is_ok() {
        return Ok(EncodingDetection {
            encoding: Encoding::Utf8,
            confidence: if bytes.is_ascii() { 35 } else { 95 },
        });
    }
    let sample = bytes.get(..bytes.len().min(64 * 1024)).unwrap_or(bytes);
    let mut candidates = Vec::new();
    let (windows, errors) = encoding_rs::WINDOWS_1258.decode_without_bom_handling(sample);
    if !errors {
        candidates.push((
            Encoding::Windows1258,
            score(&windows.nfc().collect::<String>()),
        ));
    }
    for encoding in [Encoding::Tcvn3, Encoding::Vni] {
        if let Ok(decoded) = legacy::decode(sample, encoding) {
            candidates.push((
                encoding,
                score(&decoded.text) + (decoded.multi_matches as i64) * 3,
            ));
        }
    }
    candidates.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
    let &(encoding, best) = candidates.first().ok_or(Error::InvalidEncoding)?;
    let difference = best - candidates.get(1).map_or(best, |(_, score)| *score);
    let confidence = if best > 0 && difference >= 15 {
        80
    } else if best > 0 && difference >= 4 {
        65
    } else {
        35
    };
    Ok(EncodingDetection {
        encoding,
        confidence,
    })
}
