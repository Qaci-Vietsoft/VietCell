//! Classic XLSX notes. Text is data; relationships never cause network access.
use crate::array_metadata::{attrs, resolve, xml};
use crate::{Error, FileNote, FileNoteBox, FileNoteCorner, FileWorkbook};
use quick_xml::{Reader, events::Event};
use std::{collections::BTreeMap, io::Cursor};
use vietcell_core::addr::CellAddr;

fn bad(e: impl std::fmt::Display) -> Error {
    Error::Corrupt(e.to_string())
}
type Archive<'a> = zip::ZipArchive<Cursor<&'a [u8]>>;
type Notes = BTreeMap<CellAddr, FileNote>;

fn relationships(zip: &mut Archive<'_>, sheet: &str) -> Result<Vec<(String, String)>, Error> {
    let (dir, file) = sheet.rsplit_once('/').unwrap_or(("", sheet));
    let base = if dir.is_empty() {
        String::new()
    } else {
        format!("{dir}/")
    };
    let path = format!("{base}_rels/{file}.rels");
    if zip.by_name(&path).is_err() {
        return Ok(Vec::new());
    }
    let content = xml(zip, &path)?;
    let mut reader = Reader::from_str(&content);
    let mut result = Vec::new();
    loop {
        match reader.read_event().map_err(bad)? {
            Event::Start(tag) | Event::Empty(tag)
                if tag.local_name().as_ref() == "Relationship" =>
            {
                let a = attrs(&tag)?;
                if a.get("TargetMode").is_some_and(|x| x == "External") {
                    continue;
                }
                if let (Some(kind), Some(target)) = (a.get("Type"), a.get("Target")) {
                    result.push((kind.clone(), resolve(&base, target)));
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(result)
}

pub(crate) fn read_sheet(zip: &mut Archive<'_>, path: &str) -> Result<Notes, Error> {
    let rels = relationships(zip, path)?;
    let mut notes = Notes::new();
    for (_, target) in rels.iter().filter(|(kind, _)| kind.ends_with("/comments")) {
        let content = xml(zip, target)?;
        read_comments(&content, &mut notes)?;
    }
    for (_, target) in rels
        .iter()
        .filter(|(kind, _)| kind.ends_with("/vmlDrawing"))
    {
        read_shapes(&xml(zip, target)?, &mut notes)?;
    }
    Ok(notes)
}

fn read_comments(content: &str, notes: &mut Notes) -> Result<(), Error> {
    let mut reader = Reader::from_str(content);
    let mut authors = Vec::new();
    let mut current = None;
    let mut text = String::new();
    loop {
        match reader.read_event().map_err(bad)? {
            Event::Start(tag) if tag.local_name().as_ref() == "author" => {
                let raw = reader.read_text(tag.name()).map_err(bad)?;
                let author = quick_xml::escape::unescape(&raw).map_err(bad)?.into_owned();
                if authors.len() >= 10_000 || author.chars().count() > 255 {
                    return Err(Error::Limit("note authors"));
                }
                authors.push(author);
            }
            Event::Start(tag) if tag.local_name().as_ref() == "comment" => {
                let a = attrs(&tag)?;
                let at = a
                    .get("ref")
                    .ok_or_else(|| bad("missing note cell"))?
                    .parse::<CellAddr>()
                    .map_err(bad)?;
                let author = a
                    .get("authorId")
                    .ok_or_else(|| bad("missing note author"))?
                    .parse::<usize>()
                    .map_err(bad)?;
                current = Some((at, author));
                text.clear();
            }
            Event::Start(tag) if tag.local_name().as_ref() == "t" && current.is_some() => {
                let raw = reader.read_text(tag.name()).map_err(bad)?;
                text.push_str(&quick_xml::escape::unescape(&raw).map_err(bad)?);
                if text.chars().count() > 32767 {
                    return Err(Error::Limit("32767 note characters"));
                }
            }
            Event::End(tag) if tag.local_name().as_ref() == "comment" => {
                if let Some((at, author)) = current.take() {
                    if notes.len() >= 10_000 {
                        return Err(Error::Limit("10000 notes per sheet"));
                    }
                    let author = authors
                        .get(author)
                        .ok_or_else(|| bad("invalid note author index"))?
                        .clone();
                    if notes
                        .insert(
                            at,
                            FileNote {
                                author,
                                text: std::mem::take(&mut text),
                                visible: false,
                                box_geometry: FileNoteBox::default(),
                            },
                        )
                        .is_some()
                    {
                        return Err(bad("duplicate note cell"));
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(())
}

fn dimension(style: &str, name: &str) -> Option<u32> {
    let raw = style
        .split(';')
        .filter_map(|s| s.split_once(':'))
        .find(|(key, _)| key.trim() == name)?
        .1
        .trim();
    let (number, scale) = if let Some(n) = raw.strip_suffix("pt") {
        (n, 4.0 / 3.0)
    } else {
        (raw.strip_suffix("px")?, 1.0)
    };
    let pixels = number.parse::<f64>().ok()? * scale;
    (pixels.is_finite() && (1.0..=4096.0).contains(&pixels)).then_some(pixels.round() as u32)
}

fn read_shapes(content: &str, notes: &mut Notes) -> Result<(), Error> {
    let mut reader = Reader::from_str(content);
    let mut geometry = FileNoteBox::default();
    let mut anchor = Vec::<i64>::new();
    let (mut row, mut col) = (None, None);
    let (mut is_note, mut visible) = (false, false);
    loop {
        match reader.read_event().map_err(bad)? {
            Event::Start(tag) if tag.local_name().as_ref() == "shape" => {
                geometry = FileNoteBox::default();
                anchor.clear();
                row = None;
                col = None;
                is_note = false;
                visible = false;
                let a = attrs(&tag)?;
                if let Some(style) = a.get("style") {
                    geometry.width_px = dimension(style, "width").unwrap_or(geometry.width_px);
                    geometry.height_px = dimension(style, "height").unwrap_or(geometry.height_px);
                    visible = style.split(';').any(|x| x.trim() == "visibility:visible");
                }
            }
            Event::Start(tag) if tag.local_name().as_ref() == "ClientData" => {
                is_note = attrs(&tag)?.get("ObjectType").is_some_and(|x| x == "Note");
            }
            Event::Start(tag)
                if is_note && matches!(tag.local_name().as_ref(), "Row" | "Column" | "Anchor") =>
            {
                let local = tag.local_name().as_ref().to_owned();
                let value = reader.read_text(tag.name()).map_err(bad)?;
                match local.as_str() {
                    "Row" => row = Some(value.trim().parse::<u32>().map_err(bad)?),
                    "Column" => col = Some(value.trim().parse::<u32>().map_err(bad)?),
                    _ => {
                        anchor = value
                            .split(',')
                            .map(|x| x.trim().parse::<i64>().map_err(bad))
                            .collect::<Result<_, _>>()?
                    }
                }
            }
            Event::Empty(tag) | Event::Start(tag)
                if is_note && tag.local_name().as_ref() == "Visible" =>
            {
                visible = true
            }
            Event::End(tag) if tag.local_name().as_ref() == "shape" && is_note => {
                if let (Some(row), Some(col)) = (row, col) {
                    let at = CellAddr::new(
                        row.checked_add(1).ok_or_else(|| bad("note row"))?,
                        col.checked_add(1).ok_or_else(|| bad("note column"))?,
                    )
                    .map_err(bad)?;
                    if let Some(note) = notes.get_mut(&at) {
                        if anchor.len() == 8 {
                            let corner = |i: usize| -> Result<FileNoteCorner, Error> {
                                let [column, column_px, line, row_px]: [i64; 4] = anchor
                                    .get(i..i.saturating_add(4))
                                    .and_then(|values| values.try_into().ok())
                                    .ok_or_else(|| bad("invalid note anchor"))?;
                                if !(0..16384).contains(&column)
                                    || !(0..1048576).contains(&line)
                                    || !(0..=4096).contains(&column_px)
                                    || !(0..=4096).contains(&row_px)
                                {
                                    return Err(bad("note anchor outside grid"));
                                }
                                Ok(FileNoteCorner {
                                    col: (column - i64::from(col)) as i32,
                                    col_px: column_px as u32,
                                    row: (line - i64::from(row)) as i32,
                                    row_px: row_px as u32,
                                })
                            };
                            geometry.from = corner(0)?;
                            geometry.to = corner(4)?;
                        } else if !anchor.is_empty() {
                            return Err(bad("invalid note anchor"));
                        }
                        note.visible = visible;
                        note.box_geometry = geometry;
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(())
}

pub(crate) fn write_sheet(
    out: &mut rust_xlsxwriter::Worksheet,
    notes: &Notes,
) -> Result<(), Error> {
    if notes.len() > 10_000 {
        return Err(Error::Limit("10000 notes per sheet"));
    }
    for (at, note) in notes {
        if note.text.chars().count() > 32767 || note.author.chars().count() > 255 {
            return Err(Error::Limit("note text or author length"));
        }
        let b = note.box_geometry;
        if !(1..=4096).contains(&b.width_px) || !(1..=4096).contains(&b.height_px) {
            return Err(Error::Limit("note dimensions"));
        }
        let output = rust_xlsxwriter::Note::new(&note.text)
            .set_author(&note.author)
            .add_author_prefix(false)
            .set_width(b.width_px)
            .set_height(b.height_px)
            .set_visible(note.visible);
        out.insert_note(at.row() - 1, (at.column() - 1) as u16, &output)
            .map_err(bad)?;
    }
    Ok(())
}

pub(crate) fn vml_parts(
    zip: &mut Archive<'_>,
    book: &FileWorkbook,
) -> Result<BTreeMap<String, String>, Error> {
    let mut parts = BTreeMap::new();
    for (i, sheet) in book.sheets.iter().enumerate() {
        if sheet.notes.is_empty() {
            continue;
        }
        for (kind, target) in relationships(zip, &format!("xl/worksheets/sheet{}.xml", i + 1))? {
            if kind.ends_with("/vmlDrawing") {
                parts.insert(target, vml(&sheet.notes));
            }
        }
    }
    Ok(parts)
}

// Adapted from GridCraft sheet_write/parts.rs note_anchor/vml_xml, MIT.
// Original copyright 2026 ArtCraft Team / GridCraft contributors; see ATTRIBUTION.md.
fn vml(notes: &Notes) -> String {
    use std::fmt::Write;
    let mut s = String::from(
        "<xml xmlns:v=\"urn:schemas-microsoft-com:vml\" xmlns:o=\"urn:schemas-microsoft-com:office:office\" xmlns:x=\"urn:schemas-microsoft-com:office:excel\"><o:shapelayout v:ext=\"edit\"><o:idmap v:ext=\"edit\" data=\"1\"/></o:shapelayout><v:shapetype id=\"_x0000_t202\" coordsize=\"21600,21600\" o:spt=\"202\" path=\"m,l,21600r21600,l21600,xe\"><v:stroke joinstyle=\"miter\"/><v:path gradientshapeok=\"t\" o:connecttype=\"rect\"/></v:shapetype>",
    );
    for (i, (at, note)) in notes.iter().enumerate() {
        let b = note.box_geometry;
        let corner = |c: FileNoteCorner| {
            format!(
                "{}, {}, {}, {}",
                (i64::from(at.column() - 1) + i64::from(c.col)).clamp(0, 16383),
                c.col_px,
                (i64::from(at.row() - 1) + i64::from(c.row)).clamp(0, 1048575),
                c.row_px
            )
        };
        let anchor = format!("{}, {}", corner(b.from), corner(b.to));
        let visibility = if note.visible { "visible" } else { "hidden" };
        let visible = if note.visible { "<x:Visible/>" } else { "" };
        let _ = write!(
            s,
            "<v:shape id=\"_x0000_s{}\" type=\"#_x0000_t202\" style=\"position:absolute;margin-left:59.25pt;margin-top:1.5pt;width:{}pt;height:{}pt;z-index:{};visibility:{visibility}\" fillcolor=\"#ffffe1\" o:insetmode=\"auto\"><v:fill color2=\"#ffffe1\"/><v:shadow on=\"t\" color=\"black\" obscured=\"t\"/><v:path o:connecttype=\"none\"/><v:textbox style=\"mso-direction-alt:auto\"><div style=\"text-align:left\"></div></v:textbox><x:ClientData ObjectType=\"Note\"><x:MoveWithCells/><x:SizeWithCells/><x:Anchor>{anchor}</x:Anchor><x:AutoFill>False</x:AutoFill><x:Row>{}</x:Row><x:Column>{}</x:Column>{visible}</x:ClientData></v:shape>",
            1025 + i,
            f64::from(b.width_px) * 0.75,
            f64::from(b.height_px) * 0.75,
            i + 1,
            at.row() - 1,
            at.column() - 1
        );
    }
    s.push_str("</xml>");
    s
}
