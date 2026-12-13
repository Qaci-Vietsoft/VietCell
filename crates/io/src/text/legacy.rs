//! Linear byte conversion with longest matches: replacing characters in passes can re-convert
//! its own output or confuse a one-byte base with a two-byte toned vowel.
use super::{Encoding, tables};
use crate::Error;
use std::sync::OnceLock;
type Index = [Vec<(&'static [u8], char)>; 256];
static TCVN3: OnceLock<Index> = OnceLock::new();
static VNI: OnceLock<Index> = OnceLock::new();
pub(super) struct Decoded {
    pub text: String,
    pub multi_matches: usize,
}
fn index(table: &'static [(&'static [u8], char)]) -> Index {
    let mut result: Index = std::array::from_fn(|_| Vec::new());
    for &(pattern, letter) in table {
        if let Some(bucket) = pattern
            .first()
            .and_then(|b| result.get_mut(usize::from(*b)))
        {
            bucket.push((pattern, letter));
        }
    }
    for bucket in &mut result {
        bucket.sort_by_key(|(p, _)| std::cmp::Reverse(p.len()));
    }
    result
}
pub(super) fn decode(bytes: &[u8], encoding: Encoding) -> Result<Decoded, Error> {
    let index = match encoding {
        Encoding::Tcvn3 => TCVN3.get_or_init(|| index(tables::TCVN3)),
        Encoding::Vni => VNI.get_or_init(|| index(tables::VNI)),
        _ => return Err(Error::InvalidEncoding),
    };
    let mut rest = bytes;
    let mut text = String::with_capacity(bytes.len());
    let mut multi_matches = 0usize;
    while let Some(&first) = rest.first() {
        let found = index
            .get(usize::from(first))
            .into_iter()
            .flatten()
            .find(|(pattern, _)| rest.starts_with(pattern));
        let consumed = if let Some((pattern, letter)) = found {
            text.push(*letter);
            multi_matches += usize::from(pattern.len() > 1);
            pattern.len()
        } else {
            if first.is_ascii() {
                text.push(char::from(first));
            } else {
                let raw = [first];
                let (decoded, errors) = encoding_rs::WINDOWS_1252.decode_without_bom_handling(&raw);
                if errors {
                    return Err(Error::InvalidEncoding);
                }
                text.push_str(&decoded);
            }
            1
        };
        rest = rest.get(consumed..).ok_or(Error::InvalidEncoding)?;
    }
    Ok(Decoded {
        text,
        multi_matches,
    })
}
