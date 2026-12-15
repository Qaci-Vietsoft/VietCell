//! Page settings are undoable commands; preview and export share one deterministic layout.
use super::*;
use crate::printing;
use std::path::Path;
use vietcell_core::{
    addr::{MAX_COLUMN, MAX_ROW, RangeAddr},
    print::*,
};
use vietcell_i18n::t;
use vietcell_model::Workbook;
fn supplied(p: &ValidatedParams, name: &str) -> bool {
    !p.defaults().iter().any(|d| d.name == name)
}
fn text<'a>(p: &'a ValidatedParams, name: &str) -> &'a str {
    p.text(name).map(|v| v.value()).unwrap_or_default()
}
fn failure(error: impl std::fmt::Display) -> Outcome {
    Outcome::failed_with(
        t!("Print operation failed: {detail}"),
        [("detail", error.to_string())],
    )
}
fn print_failure(error: printing::PrintError) -> Outcome {
    match error {
        printing::PrintError::MissingGlyph { cell, character } => Outcome::failed_with(
            t!("Cannot export PDF: {cell} has no glyph for {character}"),
            [
                ("cell", cell.map(|c| c.to_string()).unwrap_or_default()),
                ("character", format!("U+{:04X}", character as u32)),
            ],
        ),
        printing::PrintError::Invalid(reason) => Outcome::failed(reason),
    }
}
fn setup(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    match configure(w, p) {
        Ok(()) => Outcome::Done,
        Err(e) => Outcome::failed(e),
    }
}
fn configure(w: &mut dyn Workspace, p: &ValidatedParams) -> Result<(), String> {
    let selection = w.selection().cloned().ok_or(t!("No workbook is open"))?;
    let book = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
        .ok_or(t!("No workbook is open"))?;
    let sheet = book
        .sheet_named(&selection.sheet)
        .ok_or(t!("No worksheet is available"))?;
    let id = sheet.id();
    let mut settings = sheet.print.clone();
    if supplied(p, "preset")
        && let Ok(value) = p.choice("preset")
        && let Some((header, footer)) = preset_fields(value.value())
    {
        settings.header = header;
        settings.footer = footer;
    }
    if supplied(p, "paper") {
        settings.paper = vietcell_model::paper::canonical(text(p, "paper"))
            .ok_or(t!("Choose a supported paper size"))?
            .to_owned();
    }
    if supplied(p, "orientation") {
        settings.orientation = if p
            .choice("orientation")
            .is_ok_and(|v| v.value() == "landscape")
        {
            Orientation::Landscape
        } else {
            Orientation::Portrait
        };
    }
    if supplied(p, "scale") {
        settings.scale_percent = text(p, "scale")
            .parse::<u16>()
            .ok()
            .filter(|n| (MIN_PRINT_SCALE..=MAX_PRINT_SCALE).contains(n))
            .ok_or(t!("Print scale must be 10 to 400 percent"))?;
    }
    if supplied(p, "fit") {
        settings.fit_to = if text(p, "fit").is_empty() {
            None
        } else {
            let v = pair(text(p, "fit"), 1000)?;
            if v == (0, 0) {
                return Err(t!("Fit-to-pages needs a width or height").to_owned());
            }
            Some((v.0 as u16, v.1 as u16))
        };
    }
    if supplied(p, "areas") {
        settings.areas = text(p, "areas")
            .split(';')
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim().parse::<RangeAddr>().map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        if settings.areas.len() > 64 {
            return Err(t!("At most 64 print areas are supported").to_owned());
        }
    }
    if supplied(p, "margins") {
        let margins = text(p, "margins")
            .split(';')
            .map(|s| {
                s.trim()
                    .replace(',', ".")
                    .parse::<f32>()
                    .map_err(|_| t!("Enter six margins separated by semicolons").to_owned())
            })
            .collect::<Result<Vec<_>, _>>()?;
        settings.margins = margins
            .try_into()
            .map_err(|_| t!("Enter six margins separated by semicolons").to_owned())?;
    }
    for (key, target, limit) in [
        ("titleRows", &mut settings.title_rows, MAX_ROW),
        ("titleColumns", &mut settings.title_columns, MAX_COLUMN),
    ] {
        if supplied(p, key) {
            *target = if text(p, key).is_empty() {
                None
            } else {
                let v = pair(text(p, key), limit)?;
                if v.0 == 0 || v.0 > v.1 || v.1 - v.0 > 10_000 {
                    return Err(t!("Invalid repeating title range").to_owned());
                }
                Some(v)
            };
        }
    }
    for (key, target, limit) in [
        ("rowBreaks", &mut settings.row_breaks, MAX_ROW),
        ("columnBreaks", &mut settings.column_breaks, MAX_COLUMN),
    ] {
        if supplied(p, key) {
            *target = text(p, key)
                .split(';')
                .filter(|s| !s.is_empty())
                .map(|s| {
                    s.parse::<u32>()
                        .ok()
                        .filter(|n| *n > 1 && *n <= limit)
                        .ok_or(t!("Page breaks must be valid row or column numbers"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            target.sort_unstable();
            target.dedup();
            if target.len() > 1000 {
                return Err(t!("At most 1000 manual page breaks are supported").to_owned());
            }
        }
    }
    for (key, target) in [
        ("gridlines", &mut settings.gridlines),
        ("headings", &mut settings.headings),
        ("centerH", &mut settings.center_h),
        ("centerV", &mut settings.center_v),
        ("monochrome", &mut settings.black_and_white),
        ("draft", &mut settings.draft),
    ] {
        if supplied(p, key) {
            *target = p.logical(key).is_ok_and(|v| v.value());
        }
    }
    if supplied(p, "pageOrder") {
        settings.page_order = if p.choice("pageOrder").is_ok_and(|v| v.value() == "across") {
            PageOrder::OverThenDown
        } else {
            PageOrder::DownThenOver
        };
    }
    for (keys, sections) in [
        (
            ["headerLeft", "headerCenter", "headerRight"],
            &mut settings.header,
        ),
        (
            ["footerLeft", "footerCenter", "footerRight"],
            &mut settings.footer,
        ),
    ] {
        for (key, section) in keys.into_iter().zip(sections) {
            if supplied(p, key) {
                *section = text(p, key).to_owned();
            }
        }
    }
    if supplied(p, "firstPage") {
        settings.first_page_number = text(p, "firstPage")
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=65535).contains(n))
            .ok_or(t!("First page number must be 1 to 65535"))?;
    }
    if supplied(p, "quality") {
        settings.quality_dpi = text(p, "quality")
            .parse::<u16>()
            .ok()
            .filter(|n| (72..=2400).contains(n))
            .ok_or(t!("Print quality must be 72 to 2400 DPI"))?;
    }
    if supplied(p, "errors") {
        settings.errors = match p.choice("errors").map(|v| v.value()) {
            Ok("blank") => PrintErrors::Blank,
            Ok("dash") => PrintErrors::Dash,
            Ok("na") => PrintErrors::NotAvailable,
            _ => PrintErrors::Displayed,
        };
    }
    if supplied(p, "notes") {
        settings.comments = match p.choice("notes").map(|v| v.value()) {
            Ok("end") => PrintComments::End,
            Ok("shown") => PrintComments::AsShown,
            _ => PrintComments::None,
        };
    }
    if settings
        .margins
        .iter()
        .any(|n| !n.is_finite() || !(0.0..=10.0).contains(n))
    {
        return Err(t!("Margins must be 0 to 10 inches").to_owned());
    }
    let (mut width, mut height) = vietcell_model::paper::size_pt(&settings.paper)
        .ok_or(t!("Choose a supported paper size"))?;
    if settings.orientation == Orientation::Landscape {
        std::mem::swap(&mut width, &mut height);
    }
    let [l, r, t, b, _, _] = settings.margins;
    if width - (l + r) * 72.0 < 12.0 || height - (t + b) * 72.0 < 12.0 {
        return Err(t!("Margins leave no printable page").to_owned());
    }
    if [&settings.header, &settings.footer].into_iter().any(|a| {
        a.iter().map(|s| s.chars().count()).sum::<usize>() > 249
            || a.iter().any(|s| s.chars().any(char::is_control))
    }) {
        return Err(
            t!("Header and footer allow 249 characters each without control characters").to_owned(),
        );
    }
    let book = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
        .ok_or(t!("No workbook is open"))?;
    book.sheet_mut(id)
        .ok_or(t!("No worksheet is available"))?
        .print = settings;
    Ok(())
}
fn pair(text: &str, max: u32) -> Result<(u32, u32), String> {
    let mut values = text
        .split([';', ':'])
        .map(|s| s.trim().parse::<u32>().ok().filter(|n| *n <= max));
    match (values.next(), values.next(), values.next()) {
        (Some(Some(a)), Some(Some(b)), None) => Ok((a, b)),
        _ => Err(t!("Enter two valid numbers separated by a semicolon").to_owned()),
    }
}
fn area(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(sel) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(id) = book.sheet_named(&sel.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if p.choice("mode").is_ok_and(|v| v.value() == "clear") {
        sheet.print.areas.clear();
    } else {
        sheet.print.areas = if sel.areas.is_empty() {
            vec![RangeAddr::single(sel.active_cell)]
        } else {
            sel.areas
        };
    }
    Outcome::Done
}
const MAX_BACKGROUND_BYTES: u64 = 20 * 1024 * 1024;

/// A screen-only backdrop behind the grid. Never part of `PrintSettings`: it is explicitly
/// excluded from printing and from PDF export, the same way Excel's own Page Layout >
/// Background works.
fn set_background(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let path = text(p, "path");
    if path.trim().is_empty() {
        return Outcome::failed("Đường dẫn ảnh nền không được để trống");
    }
    let meta = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(_) => return Outcome::failed("Không thể đọc tệp ảnh"),
    };
    if meta.len() > MAX_BACKGROUND_BYTES {
        return Outcome::failed("Kích thước ảnh vượt quá giới hạn cho phép (20 MB)");
    }
    let mut file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return Outcome::failed("Không thể đọc tệp ảnh"),
    };
    let mut header = [0u8; 16];
    let read_n = match std::io::Read::read(&mut file, &mut header) {
        Ok(n) => n,
        Err(_) => return Outcome::failed("Không thể đọc tệp ảnh"),
    };
    let Some(header_slice) = header.get(..read_n) else {
        return Outcome::failed("Tệp không phải ảnh hợp lệ (PNG, JPEG hoặc GIF)");
    };
    if super::visual_objects::detect_image_format(header_slice).is_none() {
        return Outcome::failed("Tệp không phải ảnh hợp lệ (PNG, JPEG hoặc GIF)");
    }

    let Some(sel) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(id) = book.sheet_named(&sel.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    sheet.background_image = Some(path.to_owned());
    Outcome::Done
}

fn clear_background(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let Some(sel) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(id) = book.sheet_named(&sel.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    sheet.background_image = None;
    Outcome::Done
}

fn preview(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = w.selection().and_then(|s| book.sheet_named(&s.sheet)) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(locale) = w.locale() else {
        return Outcome::failed(t!("No data locale is available"));
    };
    match printing::paginate(
        book,
        sheet,
        &locale.locale,
        w.date_system().unwrap_or_default(),
    ) {
        Ok(layout) if layout.pages.is_empty() => Outcome::failed(t!("Nothing to print")),
        Ok(layout) => report(&layout, None),
        Err(e) => print_failure(e),
    }
}
fn report(layout: &printing::Pagination, size: Option<usize>) -> Outcome {
    let ranges = layout
        .pages
        .iter()
        .map(|p| format!("{}: {}", p.number, p.range))
        .collect::<Vec<_>>()
        .join("\n");
    let warnings = layout
        .warnings
        .iter()
        .map(|key| outcome::Warning::plain(key))
        .collect();
    Outcome::DoneWithContext {
        message: if size.is_some() {
            t!("Exported PDF: {count} pages, {bytes} bytes; scale {scale}%{ranges}")
        } else {
            t!("Print preview: {count} pages; scale {scale}%{ranges}")
        },
        arguments: vec![
            ("count", layout.pages.len().to_string()),
            ("bytes", size.unwrap_or_default().to_string()),
            ("scale", format!("{:.2}", layout.effective_scale)),
            ("ranges", format!("\n{ranges}")),
        ],
        warnings,
    }
}
fn export(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let path = Path::new(text(p, "path"));
    if !path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
    {
        return Outcome::failed(t!("PDF export requires a .pdf destination"));
    }
    if let Err(e) = super::file::preflight_destination(path) {
        return failure(e);
    }
    let output = match render_document(w, text(p, "timestamp")) {
        Ok(value) => value,
        Err(error) => return error,
    };
    match super::file::atomic_write(path, &output.bytes) {
        Ok(()) => report(&output.layout, Some(output.bytes.len())),
        Err(error) => failure(error),
    }
}
struct RenderedPdf {
    layout: printing::Pagination,
    bytes: Vec<u8>,
    title: String,
    monochrome: bool,
}
fn render_document(w: &dyn Workspace, timestamp_text: &str) -> Result<RenderedPdf, Outcome> {
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(sheet) = w.selection().and_then(|s| book.sheet_named(&s.sheet)) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    let Some(locale) = w.locale() else {
        return Err(Outcome::failed(t!("No data locale is available")));
    };
    let timestamp =
        printing::parse_timestamp(timestamp_text, &locale.locale).map_err(Outcome::failed)?;
    let source = w.file().and_then(|f| f.path.as_deref());
    let fields = printing::Fields {
        timestamp,
        file_name: source
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        path: source
            .and_then(Path::parent)
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
    };
    let layout = match printing::paginate(
        book,
        sheet,
        &locale.locale,
        w.date_system().unwrap_or_default(),
    ) {
        Ok(p) => p,
        Err(e) => return Err(print_failure(e)),
    };
    if layout.pages.is_empty() {
        return Err(Outcome::failed(t!("Nothing to print")));
    }
    let bytes = match printing::render(sheet, book, &layout, &locale.locale, &fields)
        .and_then(|doc| doc.write().map_err(Into::into))
    {
        Ok(b) => b,
        Err(e) => return Err(print_failure(e)),
    };
    Ok(RenderedPdf {
        layout,
        bytes,
        title: sheet.name().to_owned(),
        monochrome: sheet.print.black_and_white,
    })
}
fn printers(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let Some(service) = w.print_service() else {
        return Outcome::Unsupported {
            what: t!("No system printing service is configured"),
        };
    };
    match service.printers() {
        Ok(printers) if printers.is_empty() => Outcome::DoneWithWarnings {
            warnings: vec![outcome::Warning::plain(t!(
                "No system printers were found. Configure a printer or export PDF."
            ))],
        },
        Ok(printers) => Outcome::DoneWithContext {
            message: t!("System printers: {printers}"),
            arguments: vec![(
                "printers",
                printers
                    .into_iter()
                    .map(|p| format!("{}{}", p.name, if p.is_default { " *" } else { "" }))
                    .collect::<Vec<_>>()
                    .join("\n"),
            )],
            warnings: vec![outcome::Warning::plain(t!(
                "An asterisk marks the system default printer."
            ))],
        },
        Err(error) => failure(error),
    }
}
fn submit(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    if w.history_group_depth() > 0 {
        return Outcome::failed(t!("Finish or roll back the undo group before printing"));
    }
    let Some(service) = w.print_service().cloned() else {
        return Outcome::Unsupported {
            what: t!("No system printing service is configured"),
        };
    };
    let printer = text(p, "printer");
    if printer.chars().count() > 255 || printer.chars().any(char::is_control) {
        return Outcome::failed(t!(
            "Printer names allow 255 characters without control characters"
        ));
    }
    let copies = match text(p, "copies").parse::<u32>() {
        Ok(n) if (1..=999).contains(&n) => n,
        _ => return Outcome::failed(t!("Print copies must be 1 to 999")),
    };
    let output = match render_document(w, text(p, "timestamp")) {
        Ok(value) => value,
        Err(error) => return error,
    };
    let duplex = match p.choice("duplex").map(|v| v.value()) {
        Ok("off") => crate::print_hook::Duplex::Off,
        Ok("long") => crate::print_hook::Duplex::LongEdge,
        Ok("short") => crate::print_hook::Duplex::ShortEdge,
        _ => crate::print_hook::Duplex::PrinterDefault,
    };
    let job = crate::print_hook::PrintJob {
        printer: (!printer.is_empty()).then(|| printer.to_owned()),
        copies,
        duplex,
        monochrome: output.monochrome,
        title: format!("VietCell - {}", output.title),
    };
    match service.submit(&output.bytes, &job) {
        Ok(receipt) => {
            let mut warnings: Vec<_> = output
                .layout
                .warnings
                .iter()
                .map(|key| outcome::Warning::plain(key))
                .collect();
            warnings.push(outcome::Warning::plain(t!(
                "Spooler acceptance does not confirm physical printing."
            )));
            Outcome::DoneWithContext {
                message: t!("Submitted {count} pages to the system spooler: {receipt}"),
                arguments: vec![
                    ("count", output.layout.pages.len().to_string()),
                    ("receipt", receipt),
                ],
                warnings,
            }
        }
        Err(error) => {
            Outcome::failed_with(t!("Print submission failed: {detail}"), [("detail", error)])
        }
    }
}

pub fn values(p: &PrintSettings) -> std::collections::BTreeMap<&'static str, String> {
    let mut result = std::collections::BTreeMap::from([
        (
            "preset",
            ["none", "page", "date", "file"]
                .into_iter()
                .find(|key| preset_fields(key).is_some_and(|(h, f)| h == p.header && f == p.footer))
                .unwrap_or("custom")
                .to_owned(),
        ),
        ("paper", p.paper.clone()),
        (
            "orientation",
            if p.orientation == Orientation::Landscape {
                "landscape"
            } else {
                "portrait"
            }
            .to_owned(),
        ),
        ("scale", p.scale_percent.to_string()),
        (
            "fit",
            p.fit_to
                .map(|(w, h)| format!("{w};{h}"))
                .unwrap_or_default(),
        ),
        (
            "areas",
            p.areas
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(";"),
        ),
        (
            "margins",
            p.margins
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(";"),
        ),
        (
            "titleRows",
            p.title_rows
                .map(|(a, b)| format!("{a};{b}"))
                .unwrap_or_default(),
        ),
        (
            "titleColumns",
            p.title_columns
                .map(|(a, b)| format!("{a};{b}"))
                .unwrap_or_default(),
        ),
        ("firstPage", p.first_page_number.to_string()),
        ("quality", p.quality_dpi.to_string()),
        (
            "pageOrder",
            if p.page_order == PageOrder::DownThenOver {
                "down"
            } else {
                "across"
            }
            .to_owned(),
        ),
        (
            "rowBreaks",
            p.row_breaks
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(";"),
        ),
        (
            "columnBreaks",
            p.column_breaks
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(";"),
        ),
        (
            "notes",
            match p.comments {
                PrintComments::None => "none",
                PrintComments::End => "end",
                PrintComments::AsShown => "shown",
            }
            .to_owned(),
        ),
        (
            "errors",
            match p.errors {
                PrintErrors::Displayed => "display",
                PrintErrors::Blank => "blank",
                PrintErrors::Dash => "dash",
                PrintErrors::NotAvailable => "na",
            }
            .to_owned(),
        ),
    ]);
    for (key, value) in [
        ("gridlines", p.gridlines),
        ("headings", p.headings),
        ("centerH", p.center_h),
        ("centerV", p.center_v),
        ("monochrome", p.black_and_white),
        ("draft", p.draft),
    ] {
        result.insert(key, value.to_string());
    }
    for (keys, sections) in [
        (["headerLeft", "headerCenter", "headerRight"], &p.header),
        (["footerLeft", "footerCenter", "footerRight"], &p.footer),
    ] {
        for (key, value) in keys.into_iter().zip(sections) {
            result.insert(key, value.clone());
        }
    }
    result
}
pub fn preset_fields(name: &str) -> Option<([String; 3], [String; 3])> {
    let empty = || std::array::from_fn(|_| String::new());
    match name {
        "none" => Some((empty(), empty())),
        "page" => Some((
            empty(),
            [String::new(), "&P / &N".to_owned(), String::new()],
        )),
        "date" => Some((
            ["&A".to_owned(), String::new(), String::new()],
            [String::new(), String::new(), "&D".to_owned()],
        )),
        "file" => Some((["&F".to_owned(), String::new(), "&A".to_owned()], empty())),
        _ => None,
    }
}
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    const SETUP: &[ParamSpec] = &[
        ParamSpec::choice(
            "preset",
            t!("Header and footer preset"),
            &["custom", "none", "page", "date", "file"],
            Some("custom"),
        ),
        ParamSpec::optional("paper", ParamKind::Text, t!("Paper size"), ""),
        ParamSpec::choice(
            "orientation",
            t!("Orientation"),
            &["portrait", "landscape"],
            Some("portrait"),
        ),
        ParamSpec::optional("scale", ParamKind::Text, t!("Print scale percent"), "100"),
        ParamSpec::optional(
            "fit",
            ParamKind::Text,
            t!("Fit pages wide; tall (0 is unconstrained)"),
            "",
        ),
        ParamSpec::optional(
            "areas",
            ParamKind::Text,
            t!("Print areas separated by semicolons"),
            "",
        ),
        ParamSpec::optional(
            "margins",
            ParamKind::Text,
            t!("Margins in inches: left; right; top; bottom; header; footer"),
            "",
        ),
        ParamSpec::optional(
            "titleRows",
            ParamKind::Text,
            t!("Repeat rows: first; last"),
            "",
        ),
        ParamSpec::optional(
            "titleColumns",
            ParamKind::Text,
            t!("Repeat columns: first; last (numbers)"),
            "",
        ),
        ParamSpec::optional(
            "rowBreaks",
            ParamKind::Text,
            t!("Break before rows (semicolon separated)"),
            "",
        ),
        ParamSpec::optional(
            "columnBreaks",
            ParamKind::Text,
            t!("Break before columns (semicolon separated)"),
            "",
        ),
        ParamSpec::choice(
            "pageOrder",
            t!("Page order"),
            &["down", "across"],
            Some("down"),
        ),
        ParamSpec::optional(
            "gridlines",
            ParamKind::Logical,
            t!("Print gridlines"),
            "false",
        ),
        ParamSpec::optional(
            "headings",
            ParamKind::Logical,
            t!("Print row and column headings"),
            "false",
        ),
        ParamSpec::optional(
            "centerH",
            ParamKind::Logical,
            t!("Center horizontally"),
            "false",
        ),
        ParamSpec::optional(
            "centerV",
            ParamKind::Logical,
            t!("Center vertically"),
            "false",
        ),
        ParamSpec::optional(
            "monochrome",
            ParamKind::Logical,
            t!("Print black and white"),
            "false",
        ),
        ParamSpec::optional(
            "draft",
            ParamKind::Logical,
            t!("Draft print quality"),
            "false",
        ),
        ParamSpec::optional("headerLeft", ParamKind::Text, t!("Header left"), ""),
        ParamSpec::optional("headerCenter", ParamKind::Text, t!("Header center"), ""),
        ParamSpec::optional("headerRight", ParamKind::Text, t!("Header right"), ""),
        ParamSpec::optional("footerLeft", ParamKind::Text, t!("Footer left"), ""),
        ParamSpec::optional("footerCenter", ParamKind::Text, t!("Footer center"), ""),
        ParamSpec::optional("footerRight", ParamKind::Text, t!("Footer right"), ""),
        ParamSpec::optional("firstPage", ParamKind::Text, t!("First page number"), "1"),
        ParamSpec::optional("quality", ParamKind::Text, t!("Print quality DPI"), "600"),
        ParamSpec::choice(
            "errors",
            t!("Printed cell errors"),
            &["display", "blank", "dash", "na"],
            Some("display"),
        ),
        ParamSpec::choice(
            "notes",
            t!("Printed notes"),
            &["none", "end", "shown"],
            Some("none"),
        ),
    ];
    const EXPORT: &[ParamSpec] = &[
        ParamSpec::required("path", ParamKind::Text, t!("File path")),
        ParamSpec::optional("timestamp", ParamKind::Text, t!("Print date/time"), ""),
    ];
    const AREA: &[ParamSpec] = &[ParamSpec::choice(
        "mode",
        t!("Print area action"),
        &["selection", "clear"],
        Some("selection"),
    )];
    const BACKGROUND: &[ParamSpec] = &[ParamSpec::required(
        "path",
        ParamKind::Text,
        t!("Background image path"),
    )];
    const PRINT: &[ParamSpec] = &[
        ParamSpec::required(
            "printer",
            ParamKind::Text,
            t!("Printer name (blank uses system default)"),
        ),
        ParamSpec::optional("copies", ParamKind::Text, t!("Number of copies"), "1"),
        ParamSpec::choice(
            "duplex",
            t!("Two-sided printing"),
            &["default", "off", "long", "short"],
            Some("default"),
        ),
        ParamSpec::optional("timestamp", ParamKind::Text, t!("Print date/time"), ""),
    ];
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
        Undo,
    );
    let entries: [Entry; 8] = [
        (
            "print.printers",
            t!("List system printers"),
            &[],
            printers,
            Undo::ViewOnly,
        ),
        ("print.submit", t!("Print"), PRINT, submit, Undo::ViewOnly),
        ("page.setup", t!("Page setup"), SETUP, setup, Undo::Undoable),
        (
            "page.setBackground",
            t!("Set sheet background"),
            BACKGROUND,
            set_background,
            Undo::Undoable,
        ),
        (
            "page.clearBackground",
            t!("Clear sheet background"),
            &[],
            clear_background,
            Undo::Undoable,
        ),
        (
            "page.printArea",
            t!("Set print area from selection"),
            AREA,
            area,
            Undo::Undoable,
        ),
        (
            "print.preview",
            t!("Print preview"),
            &[],
            preview,
            Undo::ViewOnly,
        ),
        (
            "file.exportPdf",
            t!("Export PDF"),
            EXPORT,
            export,
            Undo::ViewOnly,
        ),
    ];
    for (id, label, params, run, undo) in entries {
        registry.register(CommandSpec {
            id: CommandId::new(id).map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label,
            description: label,
            params,
            run,
            undo,
            menu: None,
            shortcut: None,
            enabled: spec::needs_document,
            recording: Recording::Recordable,
        })?;
    }
    Ok(())
}
