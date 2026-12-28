//! Standard XLSX page setup and sparse axis dimensions. File access stays in the engine.
use crate::array_metadata::attrs;
use crate::{Error, FileDefinedName, FileLayout, FileLine, FileOutlineLine, FileSheet};
use quick_xml::{Reader, events::Event};
use std::collections::BTreeMap;
use vietcell_core::{
    addr::{MAX_COLUMN, MAX_ROW, RangeAddr, Span},
    paper,
    print::*,
};
fn bad(e: impl std::fmt::Display) -> Error {
    Error::Corrupt(e.to_string())
}
fn number(a: &BTreeMap<String, String>, key: &str, limit: f32) -> Result<Option<f32>, Error> {
    a.get(key)
        .map(|s| {
            s.parse::<f32>().map_err(bad).and_then(|n| {
                if n.is_finite() && (0.0..=limit).contains(&n) {
                    Ok(n)
                } else {
                    Err(bad("invalid print or axis dimension"))
                }
            })
        })
        .transpose()
}
fn enabled(a: &BTreeMap<String, String>, key: &str) -> bool {
    a.get(key).is_some_and(|s| s == "1" || s == "true")
}
fn paper_dimension(text: &str, unit: Option<&str>) -> Result<f32, Error> {
    let text = text.trim();
    let (number, factor) = if let Some(n) = text.strip_suffix("mm") {
        (n, 72.0 / 25.4)
    } else if let Some(n) = text.strip_suffix("cm") {
        (n, 72.0 / 2.54)
    } else if let Some(n) = text.strip_suffix("in") {
        (n, 72.0)
    } else if let Some(n) = text.strip_suffix("pt") {
        (n, 1.0)
    } else if let Some(n) = text.strip_suffix("pc").or_else(|| text.strip_suffix("pi")) {
        (n, 12.0)
    } else {
        (
            text,
            match unit {
                Some("mm") => 72.0 / 25.4,
                Some("cm") => 72.0 / 2.54,
                Some("in") => 72.0,
                Some("pt") => 1.0,
                _ => return Err(bad("missing or invalid custom paper units")),
            },
        )
    };
    let points = number.parse::<f32>().map_err(bad)? * factor;
    if !points.is_finite() || !(1.0..=14400.0).contains(&points) {
        return Err(bad("invalid custom paper dimensions"));
    }
    Ok(points)
}
/// GridCraft xlsx/tables.rs conversion, MIT, pinned revision in third_party/gridcraft/sources.json.
fn column_pixels(width: f32) -> f32 {
    (((256.0 * f64::from(width) + (128.0_f64 / 7.0).trunc()) / 256.0) * 7.0).trunc() as f32
}
fn sections(text: &str) -> [String; 3] {
    let mut result: [String; 3] = Default::default();
    let mut current = 1;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '&' {
            match chars.peek() {
                Some('L') => {
                    current = 0;
                    chars.next();
                    continue;
                }
                Some('C') => {
                    current = 1;
                    chars.next();
                    continue;
                }
                Some('R') => {
                    current = 2;
                    chars.next();
                    continue;
                }
                Some('&') => {
                    chars.next();
                    if let Some(section) = result.get_mut(current) {
                        section.push_str("&&");
                    }
                    continue;
                }
                _ => {}
            }
        }
        if let Some(section) = result.get_mut(current) {
            section.push(ch);
        }
    }
    result
}
pub(crate) fn read(
    content: &str,
    names: &[FileDefinedName],
    sheet_index: usize,
) -> Result<FileLayout, Error> {
    let mut result = FileLayout::default();
    let mut reader = Reader::from_str(content);
    let mut axis = None;
    loop {
        match reader.read_event().map_err(bad)? {
            Event::Start(tag) | Event::Empty(tag) => {
                let name = tag.local_name();
                let a = attrs(&tag)?;
                match name.as_ref() {
                    "sheetFormatPr" => {
                        if let Some(h) = number(&a, "defaultRowHeight", 409.5)? {
                            result.default_row_height = h * 4.0 / 3.0;
                        }
                        if let Some(w) = number(&a, "defaultColWidth", 255.0)? {
                            result.default_column_width = column_pixels(w);
                        }
                    }
                    "row" => {
                        if a.contains_key("ht") || enabled(&a, "hidden") {
                            let index = a
                                .get("r")
                                .ok_or_else(|| bad("row dimension has no index"))?
                                .parse::<u32>()
                                .map_err(bad)?;
                            if index == 0 || index > MAX_ROW {
                                return Err(bad("row dimension outside worksheet"));
                            }
                            result.rows.push(FileLine {
                                index,
                                size: number(&a, "ht", 409.5)?.map(|v| v * 4.0 / 3.0),
                                hidden: enabled(&a, "hidden"),
                            });
                        }
                    }
                    "col" => {
                        let first = a
                            .get("min")
                            .ok_or_else(|| bad("column dimension has no start"))?
                            .parse::<u32>()
                            .map_err(bad)?;
                        let last = a
                            .get("max")
                            .ok_or_else(|| bad("column dimension has no end"))?
                            .parse::<u32>()
                            .map_err(bad)?;
                        if first == 0 || first > last || last > MAX_COLUMN {
                            return Err(bad("column dimension outside worksheet"));
                        }
                        let size = number(&a, "width", 255.0)?.map(column_pixels);
                        for index in first..=last {
                            result.columns.push(FileLine {
                                index,
                                size,
                                hidden: enabled(&a, "hidden"),
                            });
                        }
                    }
                    "sheetProtection" => {
                        result.protected = enabled(&a, "sheet");
                    }
                    "mergeCell" => {
                        let area = a
                            .get("ref")
                            .ok_or_else(|| bad("merged area has no reference"))?
                            .parse::<RangeAddr>()
                            .map_err(bad)?;
                        if result.merges.len() >= 100_000 {
                            return Err(Error::Limit("100000 merged areas per sheet"));
                        }
                        if !area.is_single_cell() {
                            result.merges.push(area);
                        }
                    }
                    "pageMargins" => {
                        for (key, slot) in ["left", "right", "top", "bottom", "header", "footer"]
                            .into_iter()
                            .zip(&mut result.print.margins)
                        {
                            if let Some(n) = number(&a, key, 10.0)? {
                                *slot = n;
                            }
                        }
                    }
                    "pageSetup" => {
                        if let Some(id) = a
                            .get("paperSize")
                            .and_then(|s| s.parse::<u32>().ok())
                            .and_then(paper::paper_name)
                        {
                            result.print.paper = id.to_owned();
                        }
                        if a.contains_key("paperWidth") || a.contains_key("paperHeight") {
                            let units = a.get("paperUnits").map(String::as_str);
                            let width = paper_dimension(
                                a.get("paperWidth")
                                    .ok_or_else(|| bad("missing custom paper width"))?,
                                units,
                            )?;
                            let height = paper_dimension(
                                a.get("paperHeight")
                                    .ok_or_else(|| bad("missing custom paper height"))?,
                                units,
                            )?;
                            result.print.paper = paper::for_size(width, height)
                                .ok_or_else(|| {
                                    Error::Unsupported(
                                        "custom paper size outside the named paper table"
                                            .to_owned(),
                                    )
                                })?
                                .to_owned();
                        }
                        result.print.orientation =
                            if a.get("orientation").is_some_and(|s| s == "landscape") {
                                Orientation::Landscape
                            } else {
                                Orientation::Portrait
                            };
                        if let Some(n) = number(&a, "scale", 400.0)? {
                            result.print.scale_percent = (n as u16).max(MIN_PRINT_SCALE);
                        }
                        if a.contains_key("fitToWidth") || a.contains_key("fitToHeight") {
                            result.print.fit_to = Some((
                                number(&a, "fitToWidth", 1000.0)?.unwrap_or(1.0) as u16,
                                number(&a, "fitToHeight", 1000.0)?.unwrap_or(1.0) as u16,
                            ));
                        }
                        if enabled(&a, "useFirstPageNumber") {
                            result.print.first_page_number =
                                number(&a, "firstPageNumber", 65535.0)?.unwrap_or(1.0) as u32;
                        }
                        result.print.page_order =
                            if a.get("pageOrder").is_some_and(|s| s == "overThenDown") {
                                PageOrder::OverThenDown
                            } else {
                                PageOrder::DownThenOver
                            };
                        result.print.black_and_white = enabled(&a, "blackAndWhite");
                        result.print.draft = enabled(&a, "draft");
                        result.print.comments = match a.get("cellComments").map(String::as_str) {
                            Some("atEnd") => PrintComments::End,
                            Some("asDisplayed") => PrintComments::AsShown,
                            _ => PrintComments::None,
                        };
                        result.print.errors = match a.get("errors").map(String::as_str) {
                            Some("blank") => PrintErrors::Blank,
                            Some("dash") => PrintErrors::Dash,
                            Some("NA") => PrintErrors::NotAvailable,
                            _ => PrintErrors::Displayed,
                        };
                        if let Some(n) = number(&a, "horizontalDpi", 2400.0)? {
                            result.print.quality_dpi = n as u16;
                        }
                    }
                    "printOptions" => {
                        result.print.gridlines = enabled(&a, "gridLines");
                        result.print.headings = enabled(&a, "headings");
                        result.print.center_h = enabled(&a, "horizontalCentered");
                        result.print.center_v = enabled(&a, "verticalCentered");
                    }
                    "rowBreaks" => axis = Some(true),
                    "colBreaks" => axis = Some(false),
                    "brk" => {
                        if let Some(axis) = axis {
                            let limit = if axis { MAX_ROW } else { MAX_COLUMN };
                            if let Some(id) = number(&a, "id", limit as f32)? {
                                let n = id as u32 + 1;
                                if n <= limit {
                                    if axis {
                                        result.print.row_breaks.push(n)
                                    } else {
                                        result.print.column_breaks.push(n)
                                    }
                                }
                            }
                        }
                    }
                    "oddHeader" | "oddFooter" => {
                        let text = reader.read_text(tag.name()).map_err(bad)?;
                        let text = quick_xml::escape::unescape(&text).map_err(bad)?;
                        if text.len() > 4096 {
                            return Err(Error::Limit("4096 bytes header/footer"));
                        }
                        if name.as_ref() == "oddHeader" {
                            result.print.header = sections(&text)
                        } else {
                            result.print.footer = sections(&text)
                        }
                    }
                    _ => {}
                }
                if result.rows.len() + result.columns.len() > 100_000 {
                    return Err(Error::Limit("100000 axis metadata entries"));
                }
            }
            Event::End(tag) if matches!(tag.local_name().as_ref(), "rowBreaks" | "colBreaks") => {
                axis = None
            }
            Event::Eof => break,
            _ => {}
        }
    }
    for name in names.iter().filter(|n| n.scope == Some(sheet_index)) {
        if !matches!(
            name.name.as_str(),
            "_xlnm.Print_Area" | "_xlnm.Print_Titles"
        ) {
            continue;
        }
        for part in split_areas(&name.formula) {
            let text = part.rsplit_once('!').map_or(part, |(_, r)| r);
            let range = text.parse::<RangeAddr>().map_err(bad)?;
            if name.name == "_xlnm.Print_Area" {
                let first =
                    vietcell_core::addr::CellAddr::new(range.top_row(), range.left_column())
                        .map_err(bad)?;
                let last =
                    vietcell_core::addr::CellAddr::new(range.bottom_row(), range.right_column())
                        .map_err(bad)?;
                result.print.areas.push(RangeAddr::new(first, last));
            } else {
                match range.span() {
                    Span::WholeRows => {
                        result.print.title_rows = Some((range.top_row(), range.bottom_row()))
                    }
                    Span::WholeColumns => {
                        result.print.title_columns =
                            Some((range.left_column(), range.right_column()))
                    }
                    _ => return Err(bad("invalid print title definition")),
                }
            }
        }
        if result.print.areas.len() > 64 {
            return Err(Error::Limit("64 print areas"));
        }
    }
    result.print.row_breaks.sort_unstable();
    result.print.row_breaks.dedup();
    result.print.column_breaks.sort_unstable();
    result.print.column_breaks.dedup();
    Ok(result)
}
// GridCraft layout.rs multi-area split, adapted without unchecked slices.
fn split_areas(text: &str) -> Vec<&str> {
    let (mut start, mut quoted) = (0, false);
    let mut parts = Vec::new();
    for (i, ch) in text.char_indices() {
        match ch {
            '\'' => quoted = !quoted,
            ',' if !quoted => {
                if let Some(part) = text.get(start..i) {
                    parts.push(part);
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    if let Some(part) = text.get(start..) {
        parts.push(part);
    }
    parts
}
pub(crate) fn write(out: &mut rust_xlsxwriter::Worksheet, sheet: &FileSheet) -> Result<(), Error> {
    let layout = &sheet.layout;
    if layout.protected {
        out.protect();
    }
    if layout.merges.len() > 100_000 {
        return Err(Error::Limit("100000 merged areas per sheet"));
    }
    // Written before the cells: the writer puts a blank in every cell of the area, and the cell
    // loop that follows then overwrites the ones VietCell actually holds.
    let blank = rust_xlsxwriter::Format::new();
    for area in &layout.merges {
        if area.is_single_cell() {
            continue;
        }
        out.merge_range(
            area.top_row() - 1,
            (area.left_column() - 1) as u16,
            area.bottom_row() - 1,
            (area.right_column() - 1) as u16,
            "",
            &blank,
        )
        .map_err(bad)?;
    }
    let p = &layout.print;
    if !layout.default_row_height.is_finite()
        || !(0.0..=546.0).contains(&layout.default_row_height)
        || !layout.default_column_width.is_finite()
        || !(0.0..=1787.0).contains(&layout.default_column_width)
    {
        return Err(bad("invalid default axis size"));
    }
    for (entries, limit, size_limit) in [
        (&layout.rows, MAX_ROW, 546.0),
        (&layout.columns, MAX_COLUMN, 1787.0),
    ] {
        if entries.len() > 100_000 {
            return Err(Error::Limit("100000 axis metadata entries"));
        }
        if entries.iter().any(|l| {
            l.index == 0
                || l.index > limit
                || l.size
                    .is_some_and(|s| !s.is_finite() || !(0.0..=size_limit).contains(&s))
        }) {
            return Err(bad("invalid axis metadata"));
        }
    }
    if p.margins
        .iter()
        .any(|v| !v.is_finite() || !(0.0..=10.0).contains(v))
        || !(MIN_PRINT_SCALE..=MAX_PRINT_SCALE).contains(&p.scale_percent)
    {
        return Err(bad("invalid page setup"));
    }
    if [&p.header, &p.footer]
        .into_iter()
        .any(|s| join_sections(s).chars().count() > 255)
    {
        return Err(Error::Limit("255 characters per header/footer"));
    }
    paper::size_pt(&p.paper)
        .ok_or_else(|| Error::Unsupported(format!("XLSX paper {}", p.paper)))?;
    out.set_paper_size(paper::paper_id(&p.paper).unwrap_or(0) as u8);
    if p.orientation == Orientation::Landscape {
        out.set_landscape();
    } else {
        out.set_portrait();
    }
    let [l, r, t, b, h, f] = p.margins;
    out.set_margins(
        f64::from(l),
        f64::from(r),
        f64::from(t),
        f64::from(b),
        f64::from(h),
        f64::from(f),
    );
    if let Some((w, h)) = p.fit_to {
        out.set_print_fit_to_pages(w, h);
    } else {
        out.set_print_scale(p.scale_percent);
    }
    out.set_print_center_horizontally(p.center_h)
        .set_print_center_vertically(p.center_v)
        .set_print_gridlines(p.gridlines)
        .set_print_headings(p.headings)
        .set_print_black_and_white(p.black_and_white)
        .set_print_draft(p.draft)
        .set_page_order(p.page_order == PageOrder::DownThenOver);
    out.set_print_first_page_number(p.first_page_number.min(65535) as u16);
    out.set_header(join_sections(&p.header))
        .set_footer(join_sections(&p.footer));
    out.set_page_breaks(
        &p.row_breaks
            .iter()
            .map(|n| n.saturating_sub(1))
            .collect::<Vec<_>>(),
    )
    .map_err(bad)?;
    out.set_vertical_page_breaks(
        &p.column_breaks
            .iter()
            .map(|n| n.saturating_sub(1))
            .collect::<Vec<_>>(),
    )
    .map_err(bad)?;
    out.set_default_row_height(f64::from(layout.default_row_height * 0.75));
    for row in &layout.rows {
        if let Some(size) = row.size {
            out.set_row_height(row.index - 1, f64::from(size * 0.75))
                .map_err(bad)?;
        }
        if row.hidden {
            out.set_row_hidden(row.index - 1).map_err(bad)?;
        }
    }
    for col in &layout.columns {
        if let Some(size) = col.size {
            out.set_column_width_pixels((col.index - 1) as u16, size.round() as u32)
                .map_err(bad)?;
        }
        if col.hidden {
            out.set_column_hidden((col.index - 1) as u16).map_err(bad)?;
        }
    }
    write_view(out, layout)?;
    write_outline(out, layout)
}
fn write_view(out: &mut rust_xlsxwriter::Worksheet, layout: &FileLayout) -> Result<(), Error> {
    let view = &layout.view;
    if view.frozen_rows >= MAX_ROW || view.frozen_cols >= MAX_COLUMN {
        return Err(bad("frozen panes outside worksheet"));
    }
    if view.frozen_rows > 0 || view.frozen_cols > 0 {
        out.set_freeze_panes(view.frozen_rows, view.frozen_cols as u16)
            .map_err(bad)?;
    }
    if view.zoom != 100 {
        out.set_zoom(view.zoom.clamp(10, 400));
    }
    out.set_screen_gridlines(view.gridlines);
    // Hidden headings have no writer setting; the `<sheetView>` is patched after writing.
    Ok(())
}
/// Outline levels are given to the writer one level at a time, so it emits every grouped
/// line; collapsed markers and the exact levels are set when the package is patched.
fn write_outline(out: &mut rust_xlsxwriter::Worksheet, layout: &FileLayout) -> Result<(), Error> {
    let outline = &layout.outline;
    if outline.rows.len() + outline.columns.len() > crate::sheet_settings::MAX_OUTLINE_LINES {
        return Err(Error::Limit("100000 outline entries per sheet"));
    }
    for (lines, limit) in [(&outline.rows, MAX_ROW), (&outline.columns, MAX_COLUMN)] {
        if lines.iter().any(|l| {
            l.index == 0 || l.index > limit || l.level > crate::sheet_settings::MAX_OUTLINE_LEVEL
        }) {
            return Err(bad("invalid outline entry"));
        }
    }
    out.group_symbols_above(!outline.summary_below);
    out.group_symbols_to_left(!outline.summary_right);
    let rows: std::collections::BTreeSet<u32> = layout.rows.iter().map(|l| l.index).collect();
    for line in &outline.rows {
        let row = line.index - 1;
        for _ in 0..line.level {
            out.group_rows(row, row).map_err(bad)?;
        }
        if line.level == 0 && !rows.contains(&line.index) {
            // A collapsed marker on an otherwise plain row: make the writer emit the row.
            out.set_row_height(row, f64::from(layout.default_row_height * 0.75))
                .map_err(bad)?;
        }
    }
    let columns: std::collections::BTreeSet<u32> = layout.columns.iter().map(|l| l.index).collect();
    for line in &outline.columns {
        let col = (line.index - 1) as u16;
        for _ in 0..line.level {
            out.group_columns(col, col).map_err(bad)?;
        }
        if line.level == 0 && !columns.contains(&line.index) {
            out.set_column_width_pixels(col, layout.default_column_width.round() as u32)
                .map_err(bad)?;
        }
    }
    Ok(())
}
fn join_sections(sections: &[String; 3]) -> String {
    let [l, c, r] = sections;
    format!("&L{l}&C{c}&R{r}")
}
pub(crate) fn names(book: &crate::FileWorkbook) -> Result<Vec<FileDefinedName>, Error> {
    let mut names = book.names.clone();
    for (index, sheet) in book.sheets.iter().enumerate() {
        let scope = format!("'{}'!", sheet.name.replace('\'', "''"));
        let p = &sheet.layout.print;
        let mut areas = Vec::new();
        for r in &p.areas {
            let a = vietcell_core::addr::a1::column_letters(r.left_column()).map_err(bad)?;
            let b = vietcell_core::addr::a1::column_letters(r.right_column()).map_err(bad)?;
            areas.push(format!(
                "{scope}${a}${}:${b}${}",
                r.top_row(),
                r.bottom_row()
            ));
        }
        let area = areas.join(",");
        let mut titles = Vec::new();
        if let Some((a, b)) = p.title_rows {
            titles.push(format!("{scope}${a}:${b}"));
        }
        if let Some((a, b)) = p.title_columns {
            let a = vietcell_core::addr::a1::column_letters(a).map_err(bad)?;
            let b = vietcell_core::addr::a1::column_letters(b).map_err(bad)?;
            titles.push(format!("{scope}${a}:${b}"));
        }
        for (name, formula) in [
            ("_xlnm.Print_Area", area),
            ("_xlnm.Print_Titles", titles.join(",")),
        ] {
            if !formula.is_empty() {
                names.push(FileDefinedName {
                    name: name.to_owned(),
                    scope: Some(index),
                    formula,
                    comment: String::new(),
                    hidden: false,
                });
            }
        }
    }
    Ok(names)
}
fn stored_column_width(px: f32) -> f64 {
    // Smallest 1/256-character width that reads back as the requested rounded pixel width.
    ((f64::from(px.round()) * 256.0 / 7.0 - 18.0).ceil().max(0.0)) / 256.0
}
pub(crate) struct Index<'a> {
    sheet: &'a FileSheet,
    rows: BTreeMap<u32, &'a FileLine>,
    columns: BTreeMap<u32, &'a FileLine>,
    row_outline: BTreeMap<u32, &'a FileOutlineLine>,
    column_outline: BTreeMap<u32, &'a FileOutlineLine>,
}
impl<'a> Index<'a> {
    pub(crate) fn new(sheet: &'a FileSheet) -> Self {
        let outline = &sheet.layout.outline;
        Self {
            sheet,
            rows: sheet.layout.rows.iter().map(|l| (l.index, l)).collect(),
            columns: sheet.layout.columns.iter().map(|l| (l.index, l)).collect(),
            row_outline: outline.rows.iter().map(|l| (l.index, l)).collect(),
            column_outline: outline.columns.iter().map(|l| (l.index, l)).collect(),
        }
    }
}
/// Sets or clears the outline attributes of a `<row>` or `<col>` from its outline entry.
fn set_outline(a: &mut BTreeMap<String, String>, line: Option<&&FileOutlineLine>) {
    match line.map(|l| l.level).filter(|level| *level > 0) {
        Some(level) => {
            a.insert("outlineLevel".to_owned(), level.to_string());
        }
        None => {
            a.remove("outlineLevel");
        }
    }
    if line.is_some_and(|l| l.collapsed) {
        a.insert("collapsed".to_owned(), "1".to_owned());
    } else {
        a.remove("collapsed");
    }
}
fn rebuilt(
    tag: &quick_xml::events::BytesStart<'_>,
    a: &BTreeMap<String, String>,
) -> quick_xml::events::BytesStart<'static> {
    let mut out = tag.to_owned();
    out.clear_attributes();
    for (key, value) in a {
        out.push_attribute((key.as_str(), value.as_str()));
    }
    out
}
/// A `<col>` the writer emitted for a run of columns, split wherever the columns differ in
/// stored width or outline, with the width removed for columns that keep the default.
pub(crate) fn patch_columns(
    tag: &quick_xml::events::BytesStart<'_>,
    index: &Index<'_>,
) -> Result<Vec<quick_xml::events::BytesStart<'static>>, Error> {
    let a = attrs(tag)?;
    let bound = |key: &str| a.get(key).and_then(|s| s.parse::<u32>().ok());
    let (Some(first), Some(last)) = (bound("min"), bound("max")) else {
        return Ok(vec![patch(tag, index)?]);
    };
    let key = |c: u32| {
        let outline = index.column_outline.get(&c);
        (
            index.columns.get(&c).is_none_or(|l| l.size.is_none()),
            outline.map_or(0, |l| l.level),
            outline.is_some_and(|l| l.collapsed),
        )
    };
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for c in first..=last {
        match runs.last_mut() {
            Some((_, end)) if key(*end) == key(c) => *end = c,
            _ => runs.push((c, c)),
        }
    }
    let mut out = Vec::new();
    for (start, end) in runs {
        let mut a = a.clone();
        a.insert("min".to_owned(), start.to_string());
        a.insert("max".to_owned(), end.to_string());
        if key(start).0 {
            a.remove("width");
            a.remove("customWidth");
        }
        set_outline(&mut a, index.column_outline.get(&start));
        out.push(rebuilt(tag, &a));
    }
    Ok(out)
}
pub(crate) fn patch(
    tag: &quick_xml::events::BytesStart<'_>,
    index: &Index<'_>,
) -> Result<quick_xml::events::BytesStart<'static>, Error> {
    let mut a = attrs(tag)?;
    let sheet = index.sheet;
    let p = &sheet.layout.print;
    let name = tag.local_name();
    if name.as_ref() == "row" {
        let row = a
            .get("r")
            .and_then(|s| s.parse::<u32>().ok())
            .and_then(|n| index.rows.get(&n));
        if let Some(size) = row.and_then(|r| r.size) {
            a.insert("ht".to_owned(), (size * 0.75).to_string());
            a.insert("customHeight".to_owned(), "1".to_owned());
        } else {
            a.remove("ht");
            a.remove("customHeight");
        }
        let line = a
            .get("r")
            .and_then(|s| s.parse::<u32>().ok())
            .and_then(|n| index.row_outline.get(&n));
        set_outline(&mut a, line);
    } else if name.as_ref() == "col" {
        let col = a
            .get("min")
            .and_then(|s| s.parse::<u32>().ok())
            .and_then(|n| index.columns.get(&n));
        if col.is_some_and(|c| c.size.is_none()) {
            a.remove("width");
            a.remove("customWidth");
        }
    } else if name.as_ref() == "sheetFormatPr" {
        a.insert(
            "defaultColWidth".to_owned(),
            stored_column_width(sheet.layout.default_column_width).to_string(),
        );
        let outline = &sheet.layout.outline;
        for (key, lines) in [
            ("outlineLevelRow", &outline.rows),
            ("outlineLevelCol", &outline.columns),
        ] {
            match lines.iter().map(|l| l.level).max().filter(|l| *l > 0) {
                Some(level) => {
                    a.insert(key.to_owned(), level.to_string());
                }
                None => {
                    a.remove(key);
                }
            }
        }
    } else if name.as_ref() == "sheetView" {
        if sheet.layout.view.headings {
            a.remove("showRowColHeaders");
        } else {
            a.insert("showRowColHeaders".to_owned(), "0".to_owned());
        }
    } else {
        if paper::paper_id(&p.paper).is_none() {
            let (width, height) =
                paper::size_pt(&p.paper).ok_or_else(|| bad("invalid paper name"))?;
            a.remove("paperSize");
            a.insert("paperWidth".to_owned(), format!("{width}pt"));
            a.insert("paperHeight".to_owned(), format!("{height}pt"));
        }
        a.insert(
            "firstPageNumber".to_owned(),
            p.first_page_number.to_string(),
        );
        a.insert("useFirstPageNumber".to_owned(), "1".to_owned());
        a.insert("horizontalDpi".to_owned(), p.quality_dpi.to_string());
        a.insert("verticalDpi".to_owned(), p.quality_dpi.to_string());
        a.insert(
            "cellComments".to_owned(),
            match p.comments {
                PrintComments::None => "none",
                PrintComments::End => "atEnd",
                PrintComments::AsShown => "asDisplayed",
            }
            .to_owned(),
        );
        a.insert(
            "errors".to_owned(),
            match p.errors {
                PrintErrors::Displayed => "displayed",
                PrintErrors::Blank => "blank",
                PrintErrors::Dash => "dash",
                PrintErrors::NotAvailable => "NA",
            }
            .to_owned(),
        );
    }
    Ok(rebuilt(tag, &a))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_paper_dimensions_override_ids_and_reject_bad_units() {
        for xml in [
            "<worksheet><pageSetup paperSize=\"9\" paperWidth=\"841mm\" paperHeight=\"1189mm\"/></worksheet>",
            "<worksheet><pageSetup paperSize=\"9\" paperWidth=\"841\" paperHeight=\"1189\" paperUnits=\"mm\"/></worksheet>",
        ] {
            assert_eq!(read(xml, &[], 0).unwrap().print.paper, "A0");
        }
        for value in ["NaNmm", "-1in", "999999cm", "297bogus"] {
            assert!(paper_dimension(value, None).is_err());
        }
        assert!((paper_dimension("21cm", None).unwrap() - 595.28).abs() < 0.01);
        assert_eq!(paper_dimension("8.5in", None).unwrap(), 612.0);
    }
}
