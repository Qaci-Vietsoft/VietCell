//! Printed annotations use the same bounded, shaped text path as cell content.
//! GridCraft's pinned print implementation was reviewed; it has no printed-note adapter
//! compatible with VietCell annotations, so this adapter is local implementation.
use super::*;

pub const MAX_PRINT_NOTES: usize = 10_000;
pub const MAX_PRINT_NOTE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct PrintedNote {
    pub cell: CellAddr,
    pub lines: Vec<String>,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub line_height: f32,
    pub size: f32,
    pub frame: bool,
}

fn eligible(sheet: &Sheet, cell: CellAddr) -> bool {
    sheet.lines.row_height(cell.row()) > 0.0
        && sheet.lines.col_width(cell.column()) > 0.0
        && (sheet.print.areas.is_empty() || sheet.print.areas.iter().any(|a| a.contains(cell)))
}
fn note_lines(
    cell: CellAddr,
    note: &vietcell_model::annotation::note::Note,
    width: f32,
    size: f32,
) -> Result<Vec<String>, PrintError> {
    let title = if note.author.is_empty() {
        cell.to_string()
    } else {
        format!("{cell}: {}", note.author)
    };
    let text = format!("{title}\n{}", note.text);
    wrapped(&text, width, size, Face::Regular, true).map_err(|e| at(e, cell))
}
fn note_page(
    result: &Pagination,
    sheet: &Sheet,
    width: f32,
    height: f32,
    cell: CellAddr,
) -> LayoutPage {
    LayoutPage {
        range: RangeAddr::new(cell, cell),
        rows: Vec::new(),
        columns: Vec::new(),
        width,
        height,
        scale: 1.0,
        x: sheet.print.margins[0] * 72.0,
        y: sheet.print.margins[2] * 72.0,
        number: sheet
            .print
            .first_page_number
            .saturating_add(result.pages.len() as u32),
        area: sheet.print.areas.len(),
        notes: Vec::new(),
        notes_only: true,
    }
}
fn line_height(lines: &[String], size: f32, cell: CellAddr) -> Result<f32, PrintError> {
    let mut height = size * 1.2;
    for line in lines {
        let m = vietcell_pdf::measure(line, size, Face::Regular).map_err(|e| at(e, cell))?;
        height = height.max(m.ascent + m.descent + size * 0.15);
    }
    Ok(height)
}
fn append_end(
    result: &mut Pagination,
    sheet: &Sheet,
    width: f32,
    height: f32,
) -> Result<(), PrintError> {
    let [left, right, top, bottom, _, _] = sheet.print.margins.map(|v| v * 72.0);
    let room = height - top - bottom;
    let content_width = width - left - right;
    if room < 36.0 || content_width < 24.0 {
        return Err(invalid(t!("Margins leave no room for printed notes")));
    }
    let mut pending = None::<LayoutPage>;
    let mut y = top;
    for (cell, note) in &sheet.notes {
        if !eligible(sheet, *cell) {
            continue;
        }
        let lines = note_lines(*cell, note, content_width, 9.0)?;
        let line_height = line_height(&lines, 9.0, *cell)?.max(12.0);
        if line_height * 2.0 > room {
            return Err(invalid(t!(
                "A printed note line exceeds the printable page height"
            )));
        }
        let mut remaining = lines.as_slice();
        while !remaining.is_empty() {
            if result.pages.len() >= vietcell_pdf::limits::MAX_PAGES {
                return Err(invalid(t!("1000 printed pages limit")));
            }
            if pending.is_none() {
                pending = Some(note_page(result, sheet, width, height, *cell));
                y = top;
            }
            let available = ((height - bottom - y) / line_height).floor().max(0.0) as usize;
            if available < 2 {
                if let Some(page) = pending.take() {
                    result.pages.push(page);
                }
                continue;
            }
            let continuation = remaining.len() != lines.len();
            let take = remaining.len().min(available - usize::from(continuation));
            let (part, rest) = remaining.split_at(take);
            let mut part = part.to_vec();
            if continuation {
                part.insert(0, cell.to_string());
            }
            let block = PrintedNote {
                cell: *cell,
                height: part.len() as f32 * line_height,
                lines: part,
                x: left,
                y,
                width: content_width,
                line_height,
                size: 9.0,
                frame: false,
            };
            y += block.height + line_height;
            if let Some(page) = pending.as_mut() {
                page.range = RangeAddr::new(
                    CellAddr::new(
                        page.range.top_row().min(cell.row()),
                        page.range.left_column().min(cell.column()),
                    )
                    .map_err(|e| invalid(&e.to_string()))?,
                    CellAddr::new(
                        page.range.bottom_row().max(cell.row()),
                        page.range.right_column().max(cell.column()),
                    )
                    .map_err(|e| invalid(&e.to_string()))?,
                );
                page.notes.push(block);
            }
            remaining = rest;
            if !remaining.is_empty()
                && let Some(page) = pending.take()
            {
                result.pages.push(page);
            }
        }
    }
    if let Some(page) = pending {
        result.pages.push(page);
    }
    Ok(())
}
fn offset(index: u32, count: i32, size: impl Fn(u32) -> f32) -> Result<f32, PrintError> {
    if count.unsigned_abs() > 10_000 {
        return Err(invalid(t!(
            "Printed note offsets allow at most 10000 cells"
        )));
    }
    if count >= 0 {
        Ok((0..count.unsigned_abs())
            .map(|i| size(index.saturating_add(i)))
            .sum())
    } else {
        Ok(-(1..=count.unsigned_abs())
            .map(|i| size(index.saturating_sub(i)))
            .sum::<f32>())
    }
}
fn append_shown(result: &mut Pagination, sheet: &Sheet) -> Result<(), PrintError> {
    let mut clipped = false;
    let mut instances = 0usize;
    for page in &mut result.pages {
        for (cell, note) in &sheet.notes {
            if !note.visible || !eligible(sheet, *cell) {
                continue;
            }
            let Some(row_pos) = page.rows.iter().position(|r| r.index == cell.row()) else {
                continue;
            };
            let Some(col_pos) = page.columns.iter().position(|c| c.index == cell.column()) else {
                continue;
            };
            instances += 1;
            if instances > MAX_PRINT_NOTES {
                return Err(invalid(t!(
                    "Printed notes exceed 10000 notes or 4 MiB text"
                )));
            }
            let scale = page.scale;
            let heading = if sheet.print.headings {
                (24.0, 15.0)
            } else {
                (0.0, 0.0)
            };
            let col_origin = page.x
                + (heading.0
                    + page
                        .columns
                        .iter()
                        .take(col_pos)
                        .map(|l| l.size)
                        .sum::<f32>())
                    * scale;
            let row_origin = page.y
                + (heading.1 + page.rows.iter().take(row_pos).map(|l| l.size).sum::<f32>()) * scale;
            let g = note.box_geometry;
            let x = col_origin
                + (offset(cell.column(), g.from.col, |i| {
                    sheet.lines.col_width(i) * PX_TO_PT
                })? + g.from.col_px as f32 * PX_TO_PT)
                    * scale;
            let y = row_origin
                + (offset(cell.row(), g.from.row, |i| {
                    sheet.lines.row_height(i) * PX_TO_PT
                })? + g.from.row_px as f32 * PX_TO_PT)
                    * scale;
            let width = g.width_px as f32 * PX_TO_PT * scale;
            let height = g.height_px as f32 * PX_TO_PT * scale;
            if width < 8.0 || height < 8.0 {
                return Err(invalid(t!("Printed note dimensions are too small")));
            }
            let lines = note_lines(*cell, note, (width - 6.0 * scale).max(1.0), 9.0 * scale)?;
            let line_height = line_height(&lines, 9.0 * scale, *cell)?.max(12.0 * scale);
            clipped |= lines.len() as f32 * line_height + 6.0 * scale > height
                || x < 0.0
                || y < 0.0
                || x + width > page.width
                || y + height > page.height;
            page.notes.push(PrintedNote {
                cell: *cell,
                lines,
                x,
                y,
                width,
                height,
                line_height,
                size: 9.0 * scale,
                frame: true,
            });
        }
    }
    if clipped {
        result.warnings.push(t!("Some displayed notes are clipped to their boxes or page edges; print notes at the end to include all text"));
    }
    Ok(())
}
pub(super) fn paginate(
    result: &mut Pagination,
    sheet: &Sheet,
    width: f32,
    height: f32,
) -> Result<(), PrintError> {
    if sheet.print.comments == PrintComments::None {
        return Ok(());
    }
    let mut count = 0usize;
    let mut bytes = 0usize;
    for (cell, note) in &sheet.notes {
        if eligible(sheet, *cell)
            && (sheet.print.comments != PrintComments::AsShown || note.visible)
        {
            count += 1;
            bytes = bytes
                .saturating_add(note.author.len())
                .saturating_add(note.text.len());
            if count > MAX_PRINT_NOTES || bytes > MAX_PRINT_NOTE_BYTES {
                return Err(invalid(t!(
                    "Printed notes exceed 10000 notes or 4 MiB text"
                )));
            }
        }
    }
    match sheet.print.comments {
        PrintComments::End => append_end(result, sheet, width, height),
        PrintComments::AsShown => append_shown(result, sheet),
        PrintComments::None => Ok(()),
    }
}
pub(super) fn render(
    output: &mut vietcell_pdf::Page,
    page: &LayoutPage,
    mono: bool,
) -> Result<(), PrintError> {
    for note in &page.notes {
        let rect = vietcell_pdf::Rect {
            x: note.x,
            y: note.y,
            width: note.width,
            height: note.height,
        };
        let pad = if note.frame { 3.0 * page.scale } else { 0.0 };
        if note.frame {
            output.fill_rect(rect, colour([255, 255, 210], mono))?;
            for (a, b) in [
                ([note.x, note.y], [note.x + note.width, note.y]),
                (
                    [note.x, note.y + note.height],
                    [note.x + note.width, note.y + note.height],
                ),
                ([note.x, note.y], [note.x, note.y + note.height]),
                (
                    [note.x + note.width, note.y],
                    [note.x + note.width, note.y + note.height],
                ),
            ] {
                output.line(a, b, 0.5, [70, 70, 70])?;
            }
        }
        for (index, line) in note.lines.iter().enumerate() {
            let metrics = vietcell_pdf::measure(line, note.size, Face::Regular)
                .map_err(|e| at(e, note.cell))?;
            output
                .text(
                    [
                        note.x + pad,
                        note.y + pad + index as f32 * note.line_height + metrics.ascent,
                    ],
                    note.size,
                    Face::Regular,
                    line,
                    [0, 0, 0],
                    Some(rect),
                )
                .map_err(|e| at(e, note.cell))?;
        }
    }
    Ok(())
}
