//! Shared, toolkit-free pagination and PDF layout. Geometry is in points (96 px = 72 pt).
//! Axis banding and fit-to-page design adapted from GridCraft engine/cmd/print/layout.rs
//! at 0f2589bfef85b5a6abb4feef6ec3ce2831215e40 (MIT; third_party/gridcraft/LICENSE-MIT).
use std::collections::{BTreeMap, BTreeSet};
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    print::*,
    serial::DateSystem,
    style::{HAlign, PatternType, Style, VAlign},
    value::Value,
};
use vietcell_i18n::{Locale, t};
use vietcell_model::{Workbook, display, sheet::Sheet};
use vietcell_pdf::{Face, TextMetrics};
pub mod extras;
mod drawings;
pub const MAX_LAYOUT_LINES: usize = 2_000_000;
pub const MAX_LAYOUT_CELLS: usize = 100_000;
const PX_TO_PT: f32 = 0.75;
#[derive(Clone, Debug, PartialEq)]
pub enum PrintError {
    Invalid(String),
    MissingGlyph {
        cell: Option<CellAddr>,
        character: char,
    },
}
impl std::fmt::Display for PrintError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(reason) => f.write_str(reason),
            Self::MissingGlyph { cell, character } => write!(
                f,
                "{}: no PDF glyph for U+{:04X}",
                cell.map(|c| c.to_string()).unwrap_or_default(),
                *character as u32
            ),
        }
    }
}
impl std::error::Error for PrintError {}
impl From<vietcell_pdf::Error> for PrintError {
    fn from(error: vietcell_pdf::Error) -> Self {
        match error {
            vietcell_pdf::Error::MissingGlyph(character) => Self::MissingGlyph {
                cell: None,
                character,
            },
            other => Self::Invalid(other.to_string()),
        }
    }
}
fn invalid(message: &str) -> PrintError {
    PrintError::Invalid(message.to_owned())
}
fn at(error: vietcell_pdf::Error, cell: CellAddr) -> PrintError {
    match error {
        vietcell_pdf::Error::MissingGlyph(character) => PrintError::MissingGlyph {
            cell: Some(cell),
            character,
        },
        other => invalid(&format!("{cell}: {other}")),
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub index: u32,
    pub size: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutPage {
    pub range: RangeAddr,
    pub rows: Vec<Line>,
    pub columns: Vec<Line>,
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub x: f32,
    pub y: f32,
    pub number: u32,
    pub area: usize,
    pub notes: Vec<extras::PrintedNote>,
    pub notes_only: bool,
}
#[derive(Clone, Debug)]
pub struct PrintedCell {
    pub lines: Vec<String>,
    pub metrics: TextMetrics,
    pub line_height: f32,
    pub face: Face,
    pub style: Style,
}
/// One shaped layout path for grid auto-height, wrapping, pagination and PDF cells.
/// Width is the full column width in points, including cell padding.
pub fn layout_text(
    text: &str,
    style: Style,
    width: f32,
) -> Result<PrintedCell, vietcell_pdf::Error> {
    let face = face(&style);
    let lines = wrapped(
        text,
        (width - 5.0).max(1.0),
        style.font.size,
        face,
        style.align.wrap,
    )?;
    let mut metrics = TextMetrics::default();
    for line in &lines {
        let m = vietcell_pdf::measure(line, style.font.size, face)?;
        metrics.width = metrics.width.max(m.width);
        metrics.ascent = metrics.ascent.max(m.ascent);
        metrics.descent = metrics.descent.max(m.descent);
    }
    let line_height =
        (metrics.ascent + metrics.descent + style.font.size * 0.15).max(style.font.size * 1.2);
    Ok(PrintedCell {
        lines,
        metrics,
        line_height,
        face,
        style,
    })
}
#[derive(Clone, Debug)]
pub struct Pagination {
    pub pages: Vec<LayoutPage>,
    pub cells: BTreeMap<CellAddr, PrintedCell>,
    pub warnings: Vec<&'static str>,
    pub effective_scale: f32,
}
fn face(style: &Style) -> Face {
    match (style.font.bold, style.font.italic) {
        (false, false) => Face::Regular,
        (true, false) => Face::Bold,
        (false, true) => Face::Italic,
        (true, true) => Face::BoldItalic,
    }
}
fn wrapped(
    text: &str,
    width: f32,
    size: f32,
    face: Face,
    wrap: bool,
) -> Result<Vec<String>, vietcell_pdf::Error> {
    let mut lines = Vec::new();
    for paragraph in text.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
        if !wrap || paragraph.is_empty() {
            lines.push(paragraph.to_owned());
            continue;
        }
        let mut line = String::new();
        for word in paragraph.split_inclusive(char::is_whitespace) {
            let candidate = format!("{line}{word}");
            if !line.is_empty() && vietcell_pdf::measure(&candidate, size, face)?.width > width {
                lines.push(std::mem::take(&mut line));
            }
            for ch in word.chars() {
                let mut candidate = line.clone();
                candidate.push(ch);
                if !line.is_empty()
                    && vietcell_pdf::measure(&candidate, size, face)?.width > width
                    && !matches!(ch, '\u{0300}'..='\u{036f}')
                {
                    lines.push(std::mem::take(&mut line));
                }
                line.push(ch);
            }
        }
        lines.push(line);
        if lines.len() > 10_000 {
            return Err(vietcell_pdf::Error::Limit("10000 wrapped lines per cell"));
        }
    }
    Ok(lines)
}
fn used(sheet: &Sheet) -> Result<Option<RangeAddr>, PrintError> {
    let mut bounds = sheet
        .cells
        .used_range()
        .map(|u| (u.top, u.left, u.bottom, u.right));
    if sheet.print.comments != PrintComments::None {
        for (at, note) in &sheet.notes {
            if sheet.print.comments == PrintComments::AsShown && !note.visible {
                continue;
            }
            bounds = Some(bounds.map_or(
                (at.row(), at.column(), at.row(), at.column()),
                |(t, l, b, r)| {
                    (
                        t.min(at.row()),
                        l.min(at.column()),
                        b.max(at.row()),
                        r.max(at.column()),
                    )
                },
            ));
        }
    }
    let Some((top, left, bottom, right)) = bounds else {
        return Ok(None);
    };
    Ok(Some(RangeAddr::new(
        CellAddr::new(top, left).map_err(|e| invalid(&e.to_string()))?,
        CellAddr::new(bottom, right).map_err(|e| invalid(&e.to_string()))?,
    )))
}
fn title_lines(title: Option<(u32, u32)>, size: impl Fn(u32) -> f32) -> Vec<Line> {
    title
        .map(|(a, b)| {
            (a..=b)
                .filter_map(|index| {
                    let size = size(index);
                    (size > 0.0).then_some(Line { index, size })
                })
                .collect()
        })
        .unwrap_or_default()
}
fn bands(lines: Vec<Line>, room: f32, breaks: &[u32]) -> Result<Vec<Vec<Line>>, PrintError> {
    let breaks: BTreeSet<_> = breaks.iter().copied().collect();
    let mut out = Vec::new();
    let mut current: Vec<Line> = Vec::new();
    let mut used = 0.0;
    for line in lines {
        let manual = current
            .last()
            .is_some_and(|last| breaks.range((last.index + 1)..=line.index).next().is_some());
        if !current.is_empty() && (manual || used + line.size > room + 0.01) {
            out.push(std::mem::take(&mut current));
            used = 0.0;
            if out.len() >= vietcell_pdf::limits::MAX_PAGES {
                return Err(invalid(t!("1000 page bands limit")));
            }
        }
        used += line.size;
        current.push(line);
    }
    if !current.is_empty() {
        out.push(current);
    }
    Ok(out)
}
fn combine(titles: &[Line], body: &[Line]) -> Vec<Line> {
    let mut out = titles.to_vec();
    out.extend(
        body.iter()
            .filter(|l| !titles.iter().any(|t| t.index == l.index))
            .cloned(),
    );
    out
}
pub fn paginate(
    book: &Workbook,
    sheet: &Sheet,
    locale: &Locale,
    system: DateSystem,
) -> Result<Pagination, PrintError> {
    let settings = &sheet.print;
    let (mut width, mut height) = vietcell_model::paper::size_pt(&settings.paper)
        .ok_or_else(|| invalid(t!("Unknown paper size")))?;
    if settings.orientation == Orientation::Landscape {
        std::mem::swap(&mut width, &mut height);
    }
    let [left, right, top, bottom, header, footer] = settings.margins.map(|m| m * 72.0);
    if [left, right, top, bottom, header, footer]
        .iter()
        .any(|v| !v.is_finite() || *v < 0.0)
        || width - left - right < 12.0
        || height - top - bottom < 12.0
    {
        return Err(invalid(t!("Margins leave no printable page")));
    }
    if !(MIN_PRINT_SCALE..=MAX_PRINT_SCALE).contains(&settings.scale_percent) {
        return Err(invalid(t!("Print scale must be 10 to 400 percent")));
    }
    if settings
        .title_rows
        .is_some_and(|(a, b)| a == 0 || a > b || b > vietcell_core::addr::MAX_ROW || b - a > 10_000)
        || settings.title_columns.is_some_and(|(a, b)| {
            a == 0 || a > b || b > vietcell_core::addr::MAX_COLUMN || b - a > 10_000
        })
    {
        return Err(invalid(t!("Invalid repeating title range")));
    }
    let mut result = Pagination {
        pages: Vec::new(),
        cells: BTreeMap::new(),
        warnings: Vec::new(),
        effective_scale: settings.scale_percent as f32,
    };
    let areas = if settings.areas.is_empty() {
        // Without a print area, Excel prints charts, shapes and sparklines too, so the printed
        // block reaches as far as they do.
        let mut area = used(sheet)?;
        for extent in drawings::extents(book, sheet) {
            area = Some(area.map_or(extent, |a| {
                RangeAddr::new(
                    CellAddr::new(
                        a.top_row().min(extent.top_row()),
                        a.left_column().min(extent.left_column()),
                    )
                    .unwrap_or(a.first()),
                    CellAddr::new(
                        a.bottom_row().max(extent.bottom_row()),
                        a.right_column().max(extent.right_column()),
                    )
                    .unwrap_or(a.second()),
                )
            }));
        }
        area.into_iter().collect()
    } else {
        settings.areas.clone()
    };
    if areas.len() > 64 {
        return Err(invalid(t!("64 print areas limit")));
    }
    let mut row_heights = BTreeMap::<u32, f32>::new();
    let conventions = display::Borrowed::new(locale);
    for (address, cell) in sheet.cells.iter() {
        let in_title = settings
            .title_rows
            .is_some_and(|(a, b)| (a..=b).contains(&address.row()))
            || settings
                .title_columns
                .is_some_and(|(a, b)| (a..=b).contains(&address.column()));
        if (!in_title && !areas.iter().any(|a| a.contains(address)))
            || sheet.lines.row_height(address.row()) <= 0.0
            || sheet.lines.col_width(address.column()) <= 0.0
        {
            continue;
        }
        if result.cells.len() >= MAX_LAYOUT_CELLS {
            return Err(invalid(t!("100000 print cells limit")));
        }
        let style = book.styles.get(cell.style).clone();
        if !style.font.size.is_finite() || !(1.0..=409.0).contains(&style.font.size) {
            return Err(invalid(t!("Invalid print font size")));
        }
        let text = match (cell.content.value(), settings.errors) {
            (Value::Error(_), PrintErrors::Blank) => String::new(),
            (Value::Error(_), PrintErrors::Dash) => "--".to_owned(),
            (Value::Error(_), PrintErrors::NotAvailable) => "#N/A".to_owned(),
            // A checkbox prints as a box, ticked or not, rather than the TRUE/FALSE it holds.
            (Value::Logical(on), _) if style.num_fmt.as_str() == "checkbox" => {
                if *on { "[x]" } else { "[ ]" }.to_owned()
            }
            (value, _) => display::value(
                value,
                style.num_fmt.as_str(),
                system,
                &conventions.conventions(),
            ),
        };
        let prepared = layout_text(
            &text,
            style,
            sheet.lines.col_width(address.column()) * PX_TO_PT,
        )
        .map_err(|e| at(e, address))?;
        if sheet.lines.rows.get(address.row()).size.is_none() {
            let h = row_heights.entry(address.row()).or_default();
            *h = h.max(prepared.line_height * prepared.lines.len() as f32 + 4.0);
        }
        result.cells.insert(address, prepared);
    }
    let row_size = |row: u32| {
        let base = sheet.lines.row_height(row) * PX_TO_PT;
        if base == 0.0 {
            0.0
        } else {
            row_heights.get(&row).copied().unwrap_or(base).max(base)
        }
    };
    let col_size = |col: u32| sheet.lines.col_width(col) * PX_TO_PT;
    let title_rows = title_lines(settings.title_rows, row_size);
    let title_cols = title_lines(settings.title_columns, col_size);
    let title_h: f32 = title_rows.iter().map(|l| l.size).sum();
    let title_w: f32 = title_cols.iter().map(|l| l.size).sum();
    let mut processed = 0usize;
    for (area_index, area) in areas.into_iter().enumerate() {
        let shown_note = settings.comments == PrintComments::AsShown
            && sheet.notes.iter().any(|(at, n)| {
                n.visible
                    && area.contains(*at)
                    && sheet.lines.row_height(at.row()) > 0.0
                    && sheet.lines.col_width(at.column()) > 0.0
            });
        if !result.cells.keys().any(|at| area.contains(*at)) && !shown_note {
            continue;
        }
        processed = processed
            .saturating_add(area.row_count() as usize)
            .saturating_add(area.column_count() as usize);
        if processed > MAX_LAYOUT_LINES {
            return Err(invalid(t!("2000000 print axis lines limit")));
        }
        let rows: Vec<_> = (area.top_row()..=area.bottom_row())
            .filter_map(|index| {
                let size = row_size(index);
                (size > 0.0).then_some(Line { index, size })
            })
            .collect();
        let cols: Vec<_> = (area.left_column()..=area.right_column())
            .filter_map(|index| {
                let size = col_size(index);
                (size > 0.0).then_some(Line { index, size })
            })
            .collect();
        if rows.is_empty() || cols.is_empty() {
            continue;
        }
        let mut scale = f32::from(settings.scale_percent) / 100.0;
        let heading_w = if settings.headings { 24.0 } else { 0.0 };
        let heading_h = if settings.headings { 15.0 } else { 0.0 };
        if let Some((wide, tall)) = settings.fit_to {
            if wide == 0 && tall == 0 {
                return Err(invalid(t!("Fit-to-pages needs a width or height")));
            }
            let sum_w: f32 = cols
                .iter()
                .filter(|l| !title_cols.iter().any(|t| t.index == l.index))
                .map(|l| l.size)
                .sum();
            let sum_h: f32 = rows
                .iter()
                .filter(|l| !title_rows.iter().any(|t| t.index == l.index))
                .map(|l| l.size)
                .sum();
            scale = 1.0;
            if wide > 0 {
                scale = scale.min(
                    (width - left - right) * f32::from(wide)
                        / (sum_w + (title_w + heading_w) * f32::from(wide)),
                );
            }
            if tall > 0 {
                scale = scale.min(
                    (height - top - bottom) * f32::from(tall)
                        / (sum_h + (title_h + heading_h) * f32::from(tall)),
                );
            }
            if scale < f32::from(MIN_PRINT_SCALE) / 100.0 {
                scale = f32::from(MIN_PRINT_SCALE) / 100.0;
                result.warnings.push(t!("The minimum print scale was applied; content does not fit the requested page count"));
            }
        }
        result.effective_scale = result.effective_scale.min(scale * 100.0);
        let available_w = (width - left - right) / scale - title_w - heading_w;
        let available_h = (height - top - bottom) / scale - title_h - heading_h;
        if available_w <= 0.0 || available_h <= 0.0 {
            return Err(invalid(t!("Repeating titles leave no printable content")));
        }
        let body_rows: Vec<_> = rows
            .into_iter()
            .filter(|l| !title_rows.iter().any(|t| t.index == l.index))
            .collect();
        let body_cols: Vec<_> = cols
            .into_iter()
            .filter(|l| !title_cols.iter().any(|t| t.index == l.index))
            .collect();
        let mut row_bands = bands(body_rows, available_h, &settings.row_breaks)?;
        let mut col_bands = bands(body_cols, available_w, &settings.column_breaks)?;
        if row_bands.is_empty() {
            row_bands.push(Vec::new());
        }
        if col_bands.is_empty() {
            col_bands.push(Vec::new());
        }
        if row_bands
            .len()
            .saturating_mul(col_bands.len())
            .saturating_add(result.pages.len())
            > vietcell_pdf::limits::MAX_PAGES
        {
            return Err(invalid(t!("1000 printed pages limit")));
        }
        let mut order = Vec::new();
        for (ri, rows) in row_bands.iter().enumerate() {
            for (ci, cols) in col_bands.iter().enumerate() {
                order.push((ri, ci, rows, cols));
            }
        }
        if settings.page_order == PageOrder::DownThenOver {
            order.sort_by_key(|(ri, ci, _, _)| (*ci, *ri));
        }
        for (_, _, rows, cols) in order {
            let all_rows = combine(&title_rows, rows);
            let all_cols = combine(&title_cols, cols);
            if all_rows.iter().any(|r| r.size > available_h + 0.01)
                || all_cols.iter().any(|c| c.size > available_w + 0.01)
            {
                result.warnings.push(t!(
                    "Some rows or columns exceed the printable page size and will be clipped"
                ));
            }
            let rw = all_cols.iter().map(|l| l.size).sum::<f32>() + heading_w;
            let rh = all_rows.iter().map(|l| l.size).sum::<f32>() + heading_h;
            let range = RangeAddr::new(
                CellAddr::new(
                    rows.first().map_or(area.top_row(), |l| l.index),
                    cols.first().map_or(area.left_column(), |l| l.index),
                )
                .map_err(|e| invalid(&e.to_string()))?,
                CellAddr::new(
                    rows.last().map_or(area.bottom_row(), |l| l.index),
                    cols.last().map_or(area.right_column(), |l| l.index),
                )
                .map_err(|e| invalid(&e.to_string()))?,
            );
            let x = left
                + if settings.center_h {
                    ((width - left - right - rw * scale) / 2.0).max(0.0)
                } else {
                    0.0
                };
            let y = top
                + if settings.center_v {
                    ((height - top - bottom - rh * scale) / 2.0).max(0.0)
                } else {
                    0.0
                };
            result.pages.push(LayoutPage {
                range,
                rows: all_rows,
                columns: all_cols,
                width,
                height,
                scale,
                x,
                y,
                number: settings
                    .first_page_number
                    .saturating_add(result.pages.len() as u32),
                area: area_index,
                notes: Vec::new(),
                notes_only: false,
            });
        }
    }
    extras::paginate(&mut result, sheet, width, height)?;
    result.warnings.sort_unstable();
    result.warnings.dedup();
    Ok(result)
}

#[derive(Clone, Debug, Default)]
pub struct Fields {
    pub timestamp: Option<chrono::NaiveDateTime>,
    pub file_name: String,
    pub path: String,
}
pub fn parse_timestamp(
    text: &str,
    locale: &Locale,
) -> Result<Option<chrono::NaiveDateTime>, &'static str> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let local = match locale.date_order {
        vietcell_i18n::DateOrder::DayMonthYear => "%d/%m/%Y %H:%M",
        vietcell_i18n::DateOrder::MonthDayYear => "%m/%d/%Y %H:%M",
        vietcell_i18n::DateOrder::YearMonthDay => "%Y/%m/%d %H:%M",
    };
    for format in [
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M",
        local,
    ] {
        if let Ok(value) = chrono::NaiveDateTime::parse_from_str(text, format) {
            return Ok(Some(value));
        }
    }
    Err(t!("Enter a valid print date and time"))
}
pub fn needs_timestamp(settings: &PrintSettings) -> bool {
    settings.header.iter().chain(&settings.footer).any(|text| {
        let mut chars = text.chars();
        while let Some(ch) = chars.next() {
            if ch == '&'
                && let Some(code) = chars.next()
                && matches!(code.to_ascii_uppercase(), 'D' | 'T')
            {
                return true;
            }
        }
        false
    })
}
fn fields(
    text: &str,
    page: &LayoutPage,
    count: usize,
    sheet: &str,
    locale: &Locale,
    values: &Fields,
) -> Result<String, PrintError> {
    use chrono::{Datelike, Timelike};
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if ch != '&' {
            out.push(ch);
            continue;
        }
        let Some(field) = chars.next() else {
            out.push('&');
            break;
        };
        match field.to_ascii_uppercase() {
            '&' => out.push('&'),
            'P' => out.push_str(&page.number.to_string()),
            'N' => out.push_str(&count.to_string()),
            'A' => out.push_str(sheet),
            'F' => out.push_str(&values.file_name),
            'Z' => out.push_str(&values.path),
            'D' => {
                let date = values
                    .timestamp
                    .ok_or_else(|| {
                        invalid(t!(
                            "Header/footer date fields require an explicit timestamp"
                        ))
                    })?
                    .date();
                out.push_str(&match locale.date_order {
                    vietcell_i18n::DateOrder::DayMonthYear => {
                        format!("{:02}/{:02}/{:04}", date.day(), date.month(), date.year())
                    }
                    vietcell_i18n::DateOrder::MonthDayYear => {
                        format!("{:02}/{:02}/{:04}", date.month(), date.day(), date.year())
                    }
                    vietcell_i18n::DateOrder::YearMonthDay => {
                        format!("{:04}/{:02}/{:02}", date.year(), date.month(), date.day())
                    }
                });
            }
            'T' => {
                let time = values.timestamp.ok_or_else(|| {
                    invalid(t!(
                        "Header/footer time fields require an explicit timestamp"
                    ))
                })?;
                if locale.clock == vietcell_i18n::Clock::Twelve {
                    let hour = if time.hour().is_multiple_of(12) {
                        12
                    } else {
                        time.hour() % 12
                    };
                    out.push_str(&format!(
                        "{hour:02}:{:02} {}",
                        time.minute(),
                        if time.hour() < 12 {
                            &locale.meridiem.0
                        } else {
                            &locale.meridiem.1
                        }
                    ));
                } else {
                    out.push_str(&time.format("%H:%M").to_string());
                }
            }
            _ => {
                out.push('&');
                out.push(field);
            }
        }
    }
    Ok(out)
}
fn elide(text: &str, width: f32, size: f32, face: Face) -> Result<String, PrintError> {
    if vietcell_pdf::measure(text, size, face)?.width <= width {
        return Ok(text.to_owned());
    }
    let mut out = text.to_owned();
    while !out.is_empty() {
        out.pop();
        let short = format!("{out}…");
        if vietcell_pdf::measure(&short, size, face)?.width <= width {
            return Ok(short);
        }
    }
    Ok(String::new())
}
#[derive(Clone, Debug)]
pub struct HeaderText {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub ascent: f32,
    pub width: f32,
}
pub fn header_sections(
    page: &LayoutPage,
    count: usize,
    sheet: &Sheet,
    locale: &Locale,
    values: &Fields,
) -> Result<Vec<HeaderText>, PrintError> {
    let mut result = Vec::new();
    let [left, right, _, _, header, footer] = sheet.print.margins.map(|m| m * 72.0);
    let slot = (page.width - left - right) / 3.0;
    for (sections, y) in [
        (&sheet.print.header, header + 9.0),
        (&sheet.print.footer, page.height - footer),
    ] {
        for (index, section) in sections.iter().enumerate() {
            let text = fields(section, page, count, sheet.name(), locale, values)?;
            let text = elide(&text, slot - 6.0, 9.0, Face::Regular)?;
            if text.is_empty() {
                continue;
            }
            let m = vietcell_pdf::measure(&text, 9.0, Face::Regular)?;
            let offset = match index {
                1 => (slot - m.width) / 2.0,
                2 => slot - m.width,
                _ => 0.0,
            };
            result.push(HeaderText {
                text,
                x: left + index as f32 * slot + offset,
                y,
                ascent: m.ascent,
                width: m.width,
            });
        }
    }
    Ok(result)
}
fn colour(rgb: [u8; 3], mono: bool) -> [u8; 3] {
    if mono {
        let [r, g, b] = rgb;
        let grey =
            ((u32::from(r) * 2126 + u32::from(g) * 7152 + u32::from(b) * 722) / 10_000) as u8;
        [grey; 3]
    } else {
        rgb
    }
}
pub fn render(
    sheet: &Sheet,
    book: &Workbook,
    pagination: &Pagination,
    locale: &Locale,
    values: &Fields,
) -> Result<vietcell_pdf::Document, PrintError> {
    if pagination.pages.is_empty() {
        return Err(invalid(t!("Nothing to print")));
    }
    let mut doc = vietcell_pdf::Document::default();
    for page in &pagination.pages {
        let mut output = vietcell_pdf::Page::new(page.width, page.height)?;
        for header in header_sections(page, pagination.pages.len(), sheet, locale, values)? {
            output.text(
                [header.x, header.y],
                9.0,
                Face::Regular,
                &header.text,
                [0, 0, 0],
                None,
            )?;
        }
        if page.notes_only {
            extras::render(&mut output, page, sheet.print.black_and_white)?;
            doc.add_page(output)?;
            continue;
        }
        let scale = page.scale;
        let (heading_w, heading_h) = if sheet.print.headings {
            (24.0, 15.0)
        } else {
            (0.0, 0.0)
        };
        let mut rows = BTreeMap::new();
        let mut y = page.y + heading_h * scale;
        for line in &page.rows {
            rows.insert(line.index, (y, line.size * scale));
            y += line.size * scale;
        }
        let mut columns = BTreeMap::new();
        let mut x = page.x + heading_w * scale;
        for line in &page.columns {
            columns.insert(line.index, (x, line.size * scale));
            x += line.size * scale;
        }
        if sheet.print.headings {
            for (row, (py, h)) in &rows {
                output.text(
                    [page.x + 2.0, *py + h * 0.7],
                    8.0 * scale,
                    Face::Regular,
                    &row.to_string(),
                    [70, 70, 70],
                    None,
                )?;
            }
            for (col, (px, _)) in &columns {
                let label = vietcell_core::addr::a1::column_letters(*col)
                    .map_err(|e| invalid(&e.to_string()))?;
                output.text(
                    [*px + 2.0, page.y + 10.0 * scale],
                    8.0 * scale,
                    Face::Regular,
                    &label,
                    [70, 70, 70],
                    None,
                )?;
            }
        }
        if sheet.print.gridlines {
            for (py, _) in rows.values() {
                output.line([page.x, *py], [x, *py], 0.3, [190, 190, 190])?;
            }
            output.line([page.x, y], [x, y], 0.3, [190, 190, 190])?;
            for (px, _) in columns.values() {
                output.line([*px, page.y], [*px, y], 0.3, [190, 190, 190])?;
            }
            output.line([x, page.y], [x, y], 0.3, [190, 190, 190])?;
        }
        for (address, cell) in &pagination.cells {
            let (Some(&(x, yheight)), Some(&(y, height))) =
                (columns.get(&address.column()), rows.get(&address.row()))
            else {
                continue;
            };
            let width = yheight;
            let rect = vietcell_pdf::Rect {
                x,
                y,
                width,
                height,
            };
            let st = &cell.style;
            if st.align.rotation != 0 {
                return Err(invalid(&format!(
                    "{address}: rotated text is not implemented in PDF yet"
                )));
            }
            if !matches!(st.fill.pattern, PatternType::None | PatternType::Solid) {
                return Err(invalid(&format!(
                    "{address}: patterned fill is not implemented in PDF yet"
                )));
            }
            if st.fill.pattern == PatternType::Solid
                && let Some(rgb) = st.fill.fg.resolve(&book.theme)
            {
                output.fill_rect(rect, colour(rgb, sheet.print.black_and_white))?;
            }
            let fg = colour(
                st.font.color.resolve(&book.theme).unwrap_or([0, 0, 0]),
                sheet.print.black_and_white,
            );
            let text_height = cell.line_height * cell.lines.len() as f32 * scale;
            let top = match st.align.v {
                VAlign::Top => y + 2.0 * scale,
                VAlign::Center => y + (height - text_height).max(0.0) / 2.0,
                _ => y + (height - text_height - 2.0 * scale).max(0.0),
            };
            for (index, line) in cell.lines.iter().enumerate() {
                let size = st.font.size * scale;
                let m =
                    vietcell_pdf::measure(line, size, cell.face).map_err(|e| at(e, *address))?;
                let right = st.align.h == HAlign::Right
                    || (st.align.h == HAlign::General
                        && matches!(sheet.cells.get(*address).content.value(), Value::Number(_)));
                let tx = if right {
                    x + width - m.width - 2.0 * scale
                } else if st.align.h == HAlign::Center {
                    x + (width - m.width) / 2.0
                } else {
                    x + 2.0 * scale
                };
                output
                    .text(
                        [
                            tx,
                            top + cell.metrics.ascent * scale
                                + index as f32 * cell.line_height * scale,
                        ],
                        size,
                        cell.face,
                        line,
                        fg,
                        Some(rect),
                    )
                    .map_err(|e| at(e, *address))?;
            }
            for (border, from, to) in [
                (&st.borders.top, [x, y], [x + width, y]),
                (&st.borders.bottom, [x, y + height], [x + width, y + height]),
                (&st.borders.left, [x, y], [x, y + height]),
                (&st.borders.right, [x + width, y], [x + width, y + height]),
            ] {
                if !border.is_none() {
                    output.line(
                        from,
                        to,
                        border.style.width() * PX_TO_PT * scale,
                        colour(
                            border.color.resolve(&book.theme).unwrap_or([0, 0, 0]),
                            sheet.print.black_and_white,
                        ),
                    )?;
                }
            }
        }
        drawings::render(
            &mut output,
            sheet,
            book,
            &drawings::Layout {
                rows: &rows,
                columns: &columns,
                scale,
                mono: sheet.print.black_and_white,
            },
        )?;
        extras::render(&mut output, page, sheet.print.black_and_white)?;
        doc.add_page(output)?;
    }
    Ok(doc)
}
