//! A bounded recovery envelope; paths are metadata, never destinations supplied by a record.
use super::{Info, MAX_BYTES, RETENTION_SECONDS};
use std::io::{self, Read, Write};
use vietcell_core::addr::CellAddr;

const MAGIC: &[u8] = b"VietCell-Recovery\0\x01";
const MAX_TEXT: usize = 8192;

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
fn number<const N: usize>(input: &mut impl Read) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}
fn text(input: &mut impl Read) -> io::Result<String> {
    let length = u32::from_le_bytes(number(input)?) as usize;
    if length > MAX_TEXT {
        return Err(invalid("recovery metadata exceeds 8192 bytes per field"));
    }
    let mut bytes = vec![0; length];
    input.read_exact(&mut bytes)?;
    String::from_utf8(bytes).map_err(|_| invalid("recovery metadata is not UTF-8"))
}
fn write_text(output: &mut impl Write, text: &str) -> io::Result<()> {
    if text.len() > MAX_TEXT {
        return Err(invalid("recovery metadata exceeds 8192 bytes per field"));
    }
    output.write_all(&(text.len() as u32).to_le_bytes())?;
    output.write_all(text.as_bytes())
}
pub(super) fn header(input: &mut impl Read, id: &str) -> io::Result<(Info, usize)> {
    let mut magic = vec![0; MAGIC.len()];
    input.read_exact(&mut magic)?;
    if magic != MAGIC {
        return Err(invalid("unrecognized recovery record version"));
    }
    let recorded_at = u64::from_le_bytes(number(input)?);
    let expires_at = u64::from_le_bytes(number(input)?);
    if expires_at < recorded_at {
        return Err(invalid("invalid recovery retention time"));
    }
    let title = text(input)?;
    let source = text(input)?;
    let sheet = text(input)?;
    let locale = text(input)?;
    let row = u32::from_le_bytes(number(input)?);
    let column = u32::from_le_bytes(number(input)?);
    let cell = CellAddr::new(row, column).map_err(|e| invalid(&e.to_string()))?;
    let length = u32::from_le_bytes(number(input)?) as usize;
    if length == 0 || length > MAX_BYTES {
        return Err(invalid("recovery workbook exceeds 128 MiB or is empty"));
    }
    Ok((
        Info {
            id: id.to_owned(),
            title,
            source,
            sheet,
            locale,
            cell,
            recorded_at,
            expires_at,
        },
        length,
    ))
}
pub(super) fn encode(info: &Info, workbook: &[u8]) -> io::Result<Vec<u8>> {
    if workbook.is_empty() || workbook.len() > MAX_BYTES {
        return Err(invalid("recovery workbook exceeds 128 MiB or is empty"));
    }
    let mut output = Vec::new();
    output.extend_from_slice(MAGIC);
    output.extend_from_slice(&info.recorded_at.to_le_bytes());
    output.extend_from_slice(&info.expires_at.to_le_bytes());
    for field in [&info.title, &info.source, &info.sheet, &info.locale] {
        write_text(&mut output, field)?;
    }
    output.extend_from_slice(&info.cell.row().to_le_bytes());
    output.extend_from_slice(&u32::from(info.cell.column()).to_le_bytes());
    output.extend_from_slice(&(workbook.len() as u32).to_le_bytes());
    output.extend_from_slice(workbook);
    Ok(output)
}
pub(super) fn retained_until(now: u64) -> u64 {
    now.saturating_add(RETENTION_SECONDS)
}
