//! XLSX cells and styles. Package limits are checked before the independent reader allocates.
use crate::{Error, FileCell, FileSheet, FileWorkbook, MAX_CELLS, ReadResult, SheetState, Warning};
use calamine::{Data, Reader, SheetVisible};
use rust_xlsxwriter::{
    DocProperties, ExcelDateTime, Format, FormatAlign, FormatUnderline, Formula, Workbook,
};
use std::{
    collections::BTreeMap,
    io::{Cursor, Read, Write},
};
use vietcell_core::{addr::CellAddr, serial::DateSystem, style::*, value::Value};

fn corrupt(error: impl std::fmt::Display) -> Error {
    Error::Corrupt(error.to_string())
}
fn colour(c: calamine::Color) -> Color {
    Color::Rgb((u32::from(c.red) << 16) | (u32::from(c.green) << 8) | u32::from(c.blue))
}

macro_rules! convert_enum {
    ($value:expr, $from:ident, $to:ident, $default:ident, [$($variant:ident),*]) => {
        match $value {$($from::$variant => $to::$variant,)* _ => $to::$default}
    };
}
fn import_border(border: &calamine::Border) -> BorderLine {
    use calamine::BorderStyle as Input;
    BorderLine {
        style: convert_enum!(
            border.style,
            Input,
            BorderStyle,
            None,
            [
                None,
                Thin,
                Medium,
                Thick,
                Dashed,
                Dotted,
                Double,
                Hair,
                MediumDashed,
                DashDot,
                MediumDashDot,
                DashDotDot,
                MediumDashDotDot,
                SlantDashDot
            ]
        ),
        color: border.color.map_or(Color::Auto, colour),
    }
}
fn import_style(input: &calamine::Style) -> Style {
    let mut style = Style::default();
    if let Some(font) = &input.font {
        if let Some(name) = &font.name {
            style.font.name = name.clone();
        }
        if let Some(size) = font
            .size
            .filter(|s| s.is_finite() && *s > 0.0 && *s <= 409.0)
        {
            style.font.size = size as f32;
        }
        style.font.bold = font.is_bold();
        style.font.italic = font.is_italic();
        style.font.strike = font.strikethrough;
        style.font.underline = if font.has_underline() {
            Underline::Single
        } else {
            Underline::None
        };
        style.font.color = font.color.map_or(Color::Auto, colour);
    }
    if let Some(fill) = &input.fill {
        use calamine::FillPattern as Input;
        style.fill.pattern = match fill.pattern {
            Input::MediumGray => PatternType::Gray50,
            Input::DarkGray => PatternType::Gray75,
            Input::LightGray => PatternType::Gray25,
            other => convert_enum!(
                other,
                Input,
                PatternType,
                None,
                [
                    None,
                    Solid,
                    Gray125,
                    Gray0625,
                    DarkHorizontal,
                    DarkVertical,
                    DarkDown,
                    DarkUp,
                    DarkGrid,
                    DarkTrellis,
                    LightHorizontal,
                    LightVertical,
                    LightDown,
                    LightUp,
                    LightGrid,
                    LightTrellis
                ]
            ),
        };
        style.fill.fg = fill.foreground_color.map_or(Color::Auto, colour);
        style.fill.bg = fill.background_color.map_or(Color::Auto, colour);
    }
    if let Some(b) = &input.borders {
        style.borders = Borders {
            left: import_border(&b.left),
            right: import_border(&b.right),
            top: import_border(&b.top),
            bottom: import_border(&b.bottom),
            diag_down: import_border(&b.diagonal_down),
            diag_up: import_border(&b.diagonal_up),
        };
    }
    if let Some(a) = &input.alignment {
        use calamine::{HorizontalAlignment as H, TextRotation, VerticalAlignment as V};
        style.align.h = match a.horizontal {
            H::Left => HAlign::Left,
            H::Center => HAlign::Center,
            H::Right => HAlign::Right,
            H::CenterContinuous => HAlign::CenterAcross,
            H::Fill => HAlign::Fill,
            H::Justify => HAlign::Justify,
            H::Distributed => HAlign::Distributed,
            _ => HAlign::General,
        };
        style.align.v = match a.vertical {
            V::Top => VAlign::Top,
            V::Center => VAlign::Center,
            V::Justify => VAlign::Justify,
            V::Distributed => VAlign::Distributed,
            _ => VAlign::Bottom,
        };
        style.align.wrap = a.wrap_text;
        style.align.shrink = a.shrink_to_fit;
        style.align.indent = a.indent.unwrap_or(0);
        style.align.rotation = match a.text_rotation {
            TextRotation::Degrees(d) if d <= 90 => d as i16,
            TextRotation::Degrees(d) if d <= 180 => 90 - d as i16,
            TextRotation::Stacked => 255,
            _ => 0,
        };
    }
    if let Some(n) = &input.number_format {
        style.num_fmt = NumFmt::new(&n.format_code);
    }
    if let Some(p) = &input.protection {
        style.protection = Protection {
            locked: p.locked,
            hidden: p.hidden,
        };
    }
    style
}
fn value(input: &Data) -> Value {
    match input {
        Data::Empty => Value::Blank,
        Data::String(s) | Data::DateTimeIso(s) | Data::DurationIso(s) => Value::Text(s.clone()),
        Data::Float(n) => Value::Number(*n),
        Data::Int(n) => Value::Number(*n as f64),
        Data::Bool(b) => Value::Logical(*b),
        Data::DateTime(d) => Value::Number(d.as_f64()),
        Data::Error(e) => Value::Error(
            vietcell_core::value::CellError::read_interchange_text(&e.to_string()).error(),
        ),
    }
}
pub fn read(bytes: &[u8]) -> Result<ReadResult, Error> {
    read_archive(bytes, crate::package::bounded_archive(bytes)?)
}
pub(crate) fn read_archive(
    bytes: &[u8],
    archive: crate::package::BoundedArchive<'_>,
) -> Result<ReadResult, Error> {
    let info = crate::package::inspect_xml(archive)?;
    let workbook_metadata = crate::array_metadata::read(bytes)?;
    let mut book: calamine::Xlsx<_> = calamine::Xlsx::new(Cursor::new(bytes)).map_err(corrupt)?;
    let metadata = book.sheets_metadata().to_vec();
    let mut styles = StyleTable::default();
    let mut sheets = Vec::new();
    let mut count = 0usize;
    for meta in metadata {
        let values = book.worksheet_range(&meta.name).map_err(corrupt)?;
        let formulas = book.worksheet_formula(&meta.name).map_err(corrupt)?;
        let formats = book.worksheet_style(&meta.name).map_err(corrupt)?;
        if values.height().saturating_mul(values.width()) > MAX_CELLS
            || formulas.height().saturating_mul(formulas.width()) > MAX_CELLS
            || formats.height().saturating_mul(formats.width()) > MAX_CELLS
        {
            return Err(Error::Limit("2000000 cells per sheet"));
        }
        let mut cells = BTreeMap::new();
        let (start_row, start_col) = values.start().unwrap_or((0, 0));
        for (row, col, data) in values.used_cells() {
            let row = start_row + row as u32;
            let col = start_col + col as u32;
            let address = CellAddr::new(row + 1, col + 1).map_err(corrupt)?;
            let style = formats
                .get((row, col))
                .map_or(StyleId::DEFAULT, |s| styles.intern(import_style(s)));
            cells.insert(
                (row, col),
                FileCell {
                    address,
                    value: value(data),
                    formula: None,
                    array_range: None,
                    style,
                    hyperlink: None,
                },
            );
        }
        let (fr, fc) = formulas.start().unwrap_or((0, 0));
        for (row, col, formula) in formulas.used_cells() {
            let row = fr + row as u32;
            let col = fc + col as u32;
            let address = CellAddr::new(row + 1, col + 1).map_err(corrupt)?;
            cells
                .entry((row, col))
                .or_insert(FileCell {
                    address,
                    value: Value::Blank,
                    formula: None,
                    array_range: None,
                    style: StyleId::DEFAULT,
                    hyperlink: None,
                })
                .formula = Some(formula.clone());
        }
        // The style grid is dense over the used rectangle: a position the file never styled
        // comes back holding the default format, not as an absent entry. Only positions the
        // sheet actually gives a non-default format count; importing the rest would fill the
        // whole rectangle with blank cells (two cells at A1 and Z500 became 13 000).
        let styled: std::collections::HashSet<(u32, u32)> = {
            let mut reader = book.worksheet_cells_reader(&meta.name).map_err(corrupt)?;
            let mut set = std::collections::HashSet::new();
            while let Some((row, col, id)) = reader.next_style_id().map_err(corrupt)? {
                if id > 0 {
                    set.insert((row, col));
                }
            }
            set
        };
        for (row, col, format) in formats.cells() {
            if cells.contains_key(&(row, col)) || !styled.contains(&(row, col)) {
                continue;
            }
            let style = styles.intern(import_style(format));
            if style != StyleId::DEFAULT {
                let address = CellAddr::new(row + 1, col + 1).map_err(corrupt)?;
                cells.insert(
                    (row, col),
                    FileCell {
                        address,
                        value: Value::Blank,
                        formula: None,
                        array_range: None,
                        style,
                        hyperlink: None,
                    },
                );
            }
        }
        for link in book.hyperlinks_by_sheet_name(&meta.name).map_err(corrupt)? {
            let (row, col) = link.range.start;
            let target = if let Some(target) = link.target {
                Some(match link.location {
                    Some(location) => format!("{target}#{location}"),
                    None => target,
                })
            } else {
                link.location.map(|location| format!("internal:{location}"))
            };
            if let Some(target) = target {
                let address = CellAddr::new(row + 1, col + 1).map_err(corrupt)?;
                cells
                    .entry((row, col))
                    .or_insert(FileCell {
                        address,
                        value: Value::Blank,
                        formula: None,
                        array_range: None,
                        style: StyleId::DEFAULT,
                        hyperlink: None,
                    })
                    .hyperlink = Some(target);
            }
        }
        if let Some(ranges) = workbook_metadata.arrays.get(&meta.name) {
            for cell in cells.values_mut() {
                cell.array_range = ranges.get(&cell.address).copied();
                // Calamine expands an array formula into its cached result cells.
                // Only the anchor owns the formula in the VietCell model.
                if ranges
                    .iter()
                    .any(|(anchor, range)| *anchor != cell.address && range.contains(cell.address))
                {
                    cell.formula = None;
                }
            }
        }
        count = count
            .checked_add(cells.len())
            .ok_or(Error::Limit("stored cells"))?;
        if count > MAX_CELLS {
            return Err(Error::Limit("2000000 cells per workbook"));
        }
        let state = match meta.visible {
            SheetVisible::Hidden => SheetState::Hidden,
            SheetVisible::VeryHidden => SheetState::VeryHidden,
            _ => SheetState::Visible,
        };
        sheets.push(FileSheet {
            layout: workbook_metadata
                .layouts
                .get(&meta.name)
                .cloned()
                .unwrap_or_default(),
            notes: workbook_metadata
                .notes
                .get(&meta.name)
                .cloned()
                .unwrap_or_default(),
            name: meta.name,
            cells: cells.into_values().collect(),
            state,
            tab_colour: None,
        });
    }
    let mut warnings = vec![Warning {
        kind: crate::WarningKind::Loss,
        location: String::new(),
        detail_key: "Only cell values and basic formatting are imported. Keep the original file for full fidelity.",
    }];
    warnings.push(Warning {
        kind: crate::WarningKind::Notice,
        location: String::new(),
        detail_key: workbook_metadata.form.notice(),
    });
    warnings.extend(workbook_metadata.warnings.iter().cloned());
    if info.has_unmodelled_parts {
        warnings.push(Warning {
            kind: crate::WarningKind::Loss,
            location: String::new(),
            detail_key: "This workbook contains objects that cannot be edited in this build.",
        });
    }
    if sheets
        .iter()
        .flat_map(|s| &s.cells)
        .any(|c| c.formula.is_some())
    {
        warnings.push(Warning {
            kind: crate::WarningKind::Notice,
            location: String::new(),
            detail_key: "Imported formulas initially show their saved results. Recalculate to refresh them.",
        });
    }
    Ok(ReadResult {
        form: Some(workbook_metadata.form),
        workbook: FileWorkbook {
            names: workbook_metadata.names,
            manual_calculation: info.manual_calculation,
            sheets,
            date_system: if info.date_1904 {
                DateSystem::Y1904
            } else {
                DateSystem::Y1900
            },
            theme: Theme::default(),
            styles,
        },
        warnings,
        format: "xlsx",
    })
}
fn export_colour(c: Color, theme: &Theme) -> rust_xlsxwriter::Color {
    match c.resolve(theme) {
        Some([r, g, b]) => {
            rust_xlsxwriter::Color::RGB((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b))
        }
        None => rust_xlsxwriter::Color::Automatic,
    }
}
fn export_format(style: &Style, theme: &Theme) -> Format {
    let mut f = Format::new()
        .set_font_name(&style.font.name)
        .set_font_size(style.font.size)
        .set_num_format(style.num_fmt.as_str());
    if style.font.bold {
        f = f.set_bold();
    }
    if style.font.italic {
        f = f.set_italic();
    }
    if style.font.strike {
        f = f.set_font_strikethrough();
    }
    f = match style.font.underline {
        Underline::Single => f.set_underline(FormatUnderline::Single),
        Underline::Double => f.set_underline(FormatUnderline::Double),
        Underline::SingleAccounting => f.set_underline(FormatUnderline::SingleAccounting),
        Underline::DoubleAccounting => f.set_underline(FormatUnderline::DoubleAccounting),
        _ => f,
    };
    if style.font.color != Color::Auto {
        f = f.set_font_color(export_colour(style.font.color, theme));
    }
    use rust_xlsxwriter::{FormatBorder as Border, FormatPattern as Pattern};
    f = f.set_pattern(match style.fill.pattern {
        PatternType::Gray50 => Pattern::MediumGray,
        PatternType::Gray75 => Pattern::DarkGray,
        PatternType::Gray25 => Pattern::LightGray,
        other => convert_enum!(
            other,
            PatternType,
            Pattern,
            None,
            [
                None,
                Solid,
                Gray125,
                Gray0625,
                DarkHorizontal,
                DarkVertical,
                DarkDown,
                DarkUp,
                DarkGrid,
                DarkTrellis,
                LightHorizontal,
                LightVertical,
                LightDown,
                LightUp,
                LightGrid,
                LightTrellis
            ]
        ),
    });
    // rust_xlsxwriter reverses two explicitly supplied colors for solid XF fills.
    // Our fields already use SpreadsheetML foreground/background roles.
    let (fg, bg) = if style.fill.pattern == PatternType::Solid
        && style.fill.fg != Color::Auto
        && style.fill.bg != Color::Auto
    {
        (style.fill.bg, style.fill.fg)
    } else {
        (style.fill.fg, style.fill.bg)
    };
    if fg != Color::Auto {
        f = f.set_foreground_color(export_colour(fg, theme));
    }
    if bg != Color::Auto {
        f = f.set_background_color(export_colour(bg, theme));
    }
    let border = |b: BorderStyle| {
        convert_enum!(
            b,
            BorderStyle,
            Border,
            None,
            [
                Thin,
                Medium,
                Thick,
                Dashed,
                Dotted,
                Double,
                Hair,
                MediumDashed,
                DashDot,
                MediumDashDot,
                DashDotDot,
                MediumDashDotDot,
                SlantDashDot
            ]
        )
    };
    f = f
        .set_border_left(border(style.borders.left.style))
        .set_border_right(border(style.borders.right.style))
        .set_border_top(border(style.borders.top.style))
        .set_border_bottom(border(style.borders.bottom.style));
    for (line, side) in [
        (style.borders.left, 0),
        (style.borders.right, 1),
        (style.borders.top, 2),
        (style.borders.bottom, 3),
    ] {
        if line.color != Color::Auto {
            let c = export_colour(line.color, theme);
            f = match side {
                0 => f.set_border_left_color(c),
                1 => f.set_border_right_color(c),
                2 => f.set_border_top_color(c),
                _ => f.set_border_bottom_color(c),
            };
        }
    }
    f = f.set_align(match style.align.h {
        HAlign::Left => FormatAlign::Left,
        HAlign::Center => FormatAlign::Center,
        HAlign::Right => FormatAlign::Right,
        HAlign::Fill => FormatAlign::Fill,
        HAlign::Justify => FormatAlign::Justify,
        HAlign::CenterAcross => FormatAlign::CenterAcross,
        HAlign::Distributed => FormatAlign::Distributed,
        _ => FormatAlign::General,
    });
    f = f.set_align(match style.align.v {
        VAlign::Top => FormatAlign::Top,
        VAlign::Center => FormatAlign::VerticalCenter,
        VAlign::Justify => FormatAlign::VerticalJustify,
        VAlign::Distributed => FormatAlign::VerticalDistributed,
        _ => FormatAlign::Bottom,
    });
    if style.align.wrap {
        f = f.set_text_wrap();
    }
    if style.align.shrink {
        f = f.set_shrink();
    }
    f = f
        .set_indent(style.align.indent)
        .set_rotation(if style.align.rotation == 255 {
            270
        } else {
            style.align.rotation
        });
    if !style.protection.locked {
        f = f.set_unlocked();
    }
    if style.protection.hidden {
        f = f.set_hidden();
    }
    f
}
/// A hyperlink's visible label.
///
/// This crate sits beside `vietcell-model` at layer 2 and cannot use its display adapter, and
/// it has no locale to consult in any case: a label stored inside a file is read by whatever
/// opens it next. So the value is written as stored, which is what interchange wants.
fn link_text(value: &vietcell_core::value::Value) -> String {
    use vietcell_core::value::Value;
    match value {
        Value::Blank => String::new(),
        Value::Text(text) => text.clone(),
        Value::Logical(flag) => if *flag { "TRUE" } else { "FALSE" }.to_owned(),
        Value::Error(error) => error.interchange_text().to_owned(),
        Value::Number(number) => number.to_string(),
    }
}

pub fn write(book: &FileWorkbook) -> Result<Vec<u8>, Error> {
    write_reporting(book).map(|(bytes, _)| bytes)
}

/// Writes the workbook and reports, by sheet and range, every setting the format could not
/// hold and that was therefore left out or shortened.
pub fn write_reporting(book: &FileWorkbook) -> Result<(Vec<u8>, Vec<Warning>), Error> {
    if book.sheets.is_empty() || !book.sheets.iter().any(|s| s.state == SheetState::Visible) {
        return Err(Error::Corrupt("a visible sheet is required".to_owned()));
    }
    let mut writer = Workbook::new();
    if book.manual_calculation {
        writer.set_calculation_mode(rust_xlsxwriter::CalculationMode::Manual);
    }
    writer.set_properties(
        &DocProperties::new()
            .set_creation_datetime(&ExcelDateTime::from_ymd(2000, 1, 1).map_err(corrupt)?),
    );
    let formats: Vec<_> = book
        .styles
        .iter()
        .map(|(_, s)| export_format(s, &book.theme))
        .collect();
    for sheet in &book.sheets {
        let out = writer.add_worksheet();
        out.set_name(&sheet.name).map_err(corrupt)?;
        match sheet.state {
            SheetState::Hidden => {
                out.set_hidden(true);
            }
            SheetState::VeryHidden => {
                out.set_very_hidden(true);
            }
            _ => {}
        }
        if let Some([r, g, b]) = sheet.tab_colour {
            out.set_tab_color(rust_xlsxwriter::Color::RGB(
                (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b),
            ));
        }
        crate::notes::write_sheet(out, &sheet.notes)?;
        crate::layout::write(out, sheet)?;
        crate::conditional::write(out, &sheet.layout.conditional)?;
        for cell in &sheet.cells {
            let row = cell.address.row() - 1;
            let col = (cell.address.column() - 1) as u16;
            let f = formats
                .get(cell.style.0 as usize)
                .or_else(|| formats.first())
                .ok_or_else(|| Error::Corrupt("missing normal style".to_owned()))?;
            if let Some(url) = &cell.hyperlink {
                let text = link_text(&cell.value);
                out.write_url_with_format(
                    row,
                    col,
                    rust_xlsxwriter::Url::new(url).set_text(text),
                    f,
                )
                .map_err(corrupt)?;
            }
            if let Some(source) = &cell.formula {
                if source.chars().count() > 8192 {
                    return Err(Error::Limit("8192 characters in an XLSX formula"));
                }
                let formula = Formula::new(source).set_result(match &cell.value {
                    Value::Number(n) => n.to_string(),
                    Value::Text(s) => s.clone(),
                    Value::Logical(b) => if *b { "TRUE" } else { "FALSE" }.to_owned(),
                    Value::Error(e) => e.interchange_text().to_owned(),
                    Value::Blank => String::new(),
                });
                if let Some(range) = cell.array_range {
                    out.write_dynamic_array_formula_with_format(
                        row,
                        col,
                        range.bottom_row() - 1,
                        (range.right_column() - 1) as u16,
                        formula,
                        f,
                    )
                    .map_err(corrupt)?;
                } else {
                    out.write_formula_with_format(row, col, formula, f)
                        .map_err(corrupt)?;
                }
            } else {
                match &cell.value {
                    Value::Blank => {
                        out.write_blank(row, col, f).map_err(corrupt)?;
                    }
                    Value::Number(n) => {
                        if !n.is_finite() {
                            return Err(Error::Corrupt("non-finite number".to_owned()));
                        }
                        out.write_number_with_format(row, col, *n, f)
                            .map_err(corrupt)?;
                    }
                    Value::Text(s) => {
                        out.write_string_with_format(row, col, s, f)
                            .map_err(corrupt)?;
                    }
                    Value::Logical(b) => {
                        out.write_boolean_with_format(row, col, *b, f)
                            .map_err(corrupt)?;
                    }
                    Value::Error(e) => {
                        out.write_string_with_format(row, col, e.interchange_text(), f)
                            .map_err(corrupt)?;
                    }
                }
            }
        }
    }
    let bytes = writer.save_to_buffer().map_err(corrupt)?;
    let mut losses = Vec::new();
    let bytes = patch_package(&bytes, book, &mut losses)?;
    Ok((bytes, losses))
}

// Preserve epoch, literal errors and complete defined-name metadata, with XML escaping.
fn write_names(xml: &mut quick_xml::Writer<Vec<u8>>, book: &FileWorkbook) -> Result<(), Error> {
    use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
    let names = crate::layout::names(book)?;
    if names.is_empty() {
        return Ok(());
    }
    if names.len() > 10_000 {
        return Err(Error::Limit("10000 defined names"));
    }
    xml.write_event(Event::Start(BytesStart::new("definedNames")))
        .map_err(corrupt)?;
    for n in &names {
        if n.formula.chars().count() > 8192 {
            return Err(Error::Limit("8192 characters in an XLSX name formula"));
        }
        if n.scope.is_some_and(|i| i >= book.sheets.len()) {
            return Err(corrupt("invalid defined name scope"));
        }
        let mut tag = BytesStart::new("definedName");
        tag.push_attribute(("name", n.name.as_str()));
        let scope = n.scope.map(|i| i.to_string());
        if let Some(scope) = &scope {
            tag.push_attribute(("localSheetId", scope.as_str()));
        }
        if n.hidden {
            tag.push_attribute(("hidden", "1"));
        }
        if !n.comment.is_empty() {
            tag.push_attribute(("comment", n.comment.as_str()));
        }
        xml.write_event(Event::Start(tag)).map_err(corrupt)?;
        xml.write_event(Event::Text(BytesText::new(&n.formula)))
            .map_err(corrupt)?;
        xml.write_event(Event::End(BytesEnd::new("definedName")))
            .map_err(corrupt)?;
    }
    xml.write_event(Event::End(BytesEnd::new("definedNames")))
        .map_err(corrupt)?;
    Ok(())
}
fn patch_package(
    bytes: &[u8],
    book: &FileWorkbook,
    losses: &mut Vec<Warning>,
) -> Result<Vec<u8>, Error> {
    use quick_xml::{
        Reader, Writer,
        events::{BytesText, Event},
    };
    let mut input = zip::ZipArchive::new(Cursor::new(bytes)).map_err(corrupt)?;
    let vml = crate::notes::vml_parts(&mut input, book)?;
    let names_present = !crate::layout::names(book)?.is_empty();
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for at in 0..input.len() {
        let mut file = input.by_index(at).map_err(corrupt)?;
        let name = file
            .name()
            .map_err(|e| Error::Corrupt(e.to_string()))?
            .into_owned();
        let mut data = Vec::new();
        file.read_to_end(&mut data).map_err(corrupt)?;
        if let Some(replacement) = vml.get(&name) {
            data = replacement.as_bytes().to_vec();
        }
        let sheet_data = book
            .sheets
            .iter()
            .enumerate()
            .find(|(i, _)| name == format!("xl/worksheets/sheet{}.xml", i + 1))
            .map(|(_, s)| s);
        let errors = sheet_data
            .map(|s| {
                s.cells
                    .iter()
                    .filter_map(|c| {
                        if c.formula.is_none() {
                            if let Value::Error(e) = &c.value {
                                Some((c.address.to_string(), e.interchange_text()))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    })
                    .collect::<BTreeMap<_, _>>()
            })
            .unwrap_or_default();
        let layout_index = sheet_data.map(crate::layout::Index::new);
        let mut validations = match sheet_data {
            Some(sheet) => Some(crate::sheet_settings::validations_xml(
                &sheet.name,
                &sheet.layout.validations,
                losses,
            )?)
            .filter(|xml| !xml.is_empty()),
            None => None,
        };
        if (name == "xl/workbook.xml" && (book.date_system == DateSystem::Y1904 || names_present))
            || sheet_data.is_some()
            || !errors.is_empty()
        {
            let mut reader = Reader::from_reader(data.as_slice());
            let mut xml = Writer::new(Vec::new());
            let mut replacement: Option<&str> = None;
            let mut skip = 0usize;
            let mut names_written = false;
            let mut depth = 0usize;
            loop {
                let event = reader.read_event().map_err(corrupt)?;
                if matches!(event, Event::Eof) {
                    break;
                }
                let child_of_root = depth == 1;
                match &event {
                    Event::Start(_) => depth += 1,
                    Event::End(_) => depth = depth.saturating_sub(1),
                    _ => {}
                }
                // `<dataValidations>` goes before the first worksheet element that follows it
                // in the schema's order, or at the end of the worksheet.
                if validations.is_some()
                    && (matches!(&event, Event::Start(t) | Event::Empty(t)
                        if child_of_root && crate::sheet_settings::follows_validations(t.local_name().as_ref()))
                        || matches!(&event, Event::End(t) if t.local_name().as_ref() == "worksheet"))
                    && let Some(fragment) = validations.take()
                {
                    xml.get_mut().extend_from_slice(&fragment);
                }
                if skip > 0 {
                    match event {
                        Event::Start(_) => skip += 1,
                        Event::End(_) => skip -= 1,
                        _ => {}
                    }
                    continue;
                }
                if name == "xl/workbook.xml"
                    && !names_written
                    && (matches!(&event, Event::Start(t) | Event::Empty(t) if t.local_name().as_ref() == "calcPr")
                        || matches!(&event, Event::End(t) if t.local_name().as_ref() == "workbook"))
                {
                    write_names(&mut xml, book)?;
                    names_written = true;
                }
                match event {
                    Event::Empty(tag)
                        if layout_index.is_some() && tag.local_name().as_ref() == "col" =>
                    {
                        if let Some(index) = &layout_index {
                            for column in crate::layout::patch_columns(&tag, index)? {
                                xml.write_event(Event::Empty(column)).map_err(corrupt)?;
                            }
                        }
                    }
                    Event::Empty(tag)
                        if layout_index.is_some()
                            && matches!(
                                tag.local_name().as_ref(),
                                "pageSetup" | "sheetFormatPr" | "row" | "sheetView"
                            ) =>
                    {
                        if let Some(index) = &layout_index {
                            xml.write_event(Event::Empty(crate::layout::patch(&tag, index)?))
                                .map_err(corrupt)?;
                        }
                    }
                    Event::Start(tag)
                        if layout_index.is_some()
                            && matches!(tag.local_name().as_ref(), "row" | "sheetView") =>
                    {
                        if let Some(index) = &layout_index {
                            xml.write_event(Event::Start(crate::layout::patch(&tag, index)?))
                                .map_err(corrupt)?;
                        }
                    }
                    Event::Start(tag) if tag.local_name().as_ref() == "c" => {
                        let address = tag
                            .try_get_attribute("r")
                            .map_err(corrupt)?
                            .map(|a| a.value.into_owned())
                            .unwrap_or_default();
                        replacement = errors.get(&address).copied();
                        if replacement.is_some() {
                            let mut own = tag.to_owned();
                            own.clear_attributes();
                            for a in tag.attributes() {
                                let a = a.map_err(corrupt)?;
                                if a.key.as_ref() != "t" {
                                    own.push_attribute(a);
                                }
                            }
                            own.push_attribute(("t", "e"));
                            xml.write_event(Event::Start(own)).map_err(corrupt)?;
                        } else {
                            xml.write_event(Event::Start(tag)).map_err(corrupt)?;
                        }
                    }
                    Event::Start(tag)
                        if replacement.is_some() && tag.local_name().as_ref() == "v" =>
                    {
                        xml.write_event(Event::Start(tag)).map_err(corrupt)?;
                        xml.write_event(Event::Text(BytesText::new(
                            replacement.unwrap_or_default(),
                        )))
                        .map_err(corrupt)?;
                        xml.write_event(Event::End(quick_xml::events::BytesEnd::new("v")))
                            .map_err(corrupt)?;
                        skip = 1;
                    }
                    Event::End(tag) if tag.local_name().as_ref() == "c" => {
                        replacement = None;
                        xml.write_event(Event::End(tag)).map_err(corrupt)?;
                    }
                    Event::Empty(tag)
                        if name == "xl/workbook.xml"
                            && book.date_system == DateSystem::Y1904
                            && tag.local_name().as_ref() == "workbookPr" =>
                    {
                        let mut tag = tag.to_owned();
                        tag.push_attribute(("date1904", "1"));
                        xml.write_event(Event::Empty(tag)).map_err(corrupt)?;
                    }
                    other => xml.write_event(other).map_err(corrupt)?,
                }
            }
            data = xml.into_inner();
        }
        output
            .start_file(
                name,
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated),
            )
            .map_err(corrupt)?;
        output.write_all(&data).map_err(corrupt)?;
    }
    Ok(output.finish().map_err(corrupt)?.into_inner())
}
