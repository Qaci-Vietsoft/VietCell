//! Filesystem transactions belong here; codecs only receive bytes.
mod open_state;
mod paths;
mod sheet_settings;
mod text_export;
mod text_formulas;
mod text_options;
use super::*;
use crate::session::{FileInfo, Selection};
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
use vietcell_core::addr::CellAddr;
use vietcell_i18n::t;
use vietcell_io::{FileCell, FileSheet, FileWorkbook, SheetState, spreadsheet, text};
use vietcell_model::{
    Workbook,
    cells::{Cell, CellContent},
    sheet::visibility::Visibility,
};
const _: &[&str] = &[
    t!("Text encoding used (detection confidence is an estimate)"),
    t!("Text encoding chosen"),
    t!("Undecodable input was replaced in this cell"),
    t!("Mixed line endings were accepted in this text file"),
    t!("Value does not match the chosen column type; kept as text"),
    t!(
        "Imported sheet layout, rules, drawings and print settings are not yet carried into VietCell."
    ),
    t!("Some legacy workbook records were unreadable or unsupported; keep the original file."),
    t!(
        "XLS import keeps values, formulas, basic cell formatting and notes. Save as XLSX; XLS writing is not supported."
    ),
    t!("This sheet is not a worksheet and was not imported."),
    t!(
        "XLSB import keeps values and formulas. Formatting, layout, charts, notes and other objects are omitted; save as XLSX."
    ),
    t!("Some binary workbook records were unreadable or unsupported; keep the original file."),
    t!(
        "ODS import keeps values and saved formula results. Save as XLSX to keep your edits. Source formatting, visibility and objects are omitted."
    ),
    t!("Some ODS cells have no readable value. Displayed text is kept when available."),
    t!(
        "Only cell values and basic formatting are imported. Keep the original file for full fidelity."
    ),
    t!("This workbook contains objects that cannot be edited in this build."),
    t!("Imported formulas initially show their saved results. Recalculate to refresh them."),
];

fn failure(error: impl std::fmt::Display) -> Outcome {
    Outcome::failed_with(
        t!("File operation failed: {detail}"),
        [("detail", error.to_string())],
    )
}
fn io_failure(error: vietcell_io::Error) -> Outcome {
    use outcome::FileFailure;
    match error {
        vietcell_io::Error::Encrypted => Outcome::FileFailed {
            kind: FileFailure::Encrypted,
            reason: t!("Password-protected files are not supported"),
            arguments: Vec::new(),
        },
        vietcell_io::Error::Limit(limit) => Outcome::failed_with(
            t!("The file exceeds the supported limit: {limit}"),
            [("limit", limit.to_owned())],
        ),
        vietcell_io::Error::Unsupported(format) => Outcome::FileFailed {
            kind: FileFailure::Unsupported,
            reason: t!("This file format is not supported yet: {format}"),
            arguments: vec![("format", format)],
        },
        vietcell_io::Error::Unrecognized { inspected } => Outcome::FileFailed {
            kind: FileFailure::Unsupported,
            reason: t!("Unrecognized file content in the first {count} bytes"),
            arguments: vec![("count", inspected.to_string())],
        },
        vietcell_io::Error::Corrupt(detail) => Outcome::FileFailed {
            kind: FileFailure::Corrupt,
            reason: t!("Damaged file: {detail}"),
            arguments: vec![("detail", detail)],
        },
        vietcell_io::Error::InvalidEncoding => {
            Outcome::failed(t!("The file could not be decoded with this encoding"))
        }
    }
}
pub fn export_book(
    book: &Workbook,
    date_system: vietcell_core::serial::DateSystem,
) -> FileWorkbook {
    export_book_reporting(book, date_system, true).0
}
/// The file form of a workbook, with every modelled setting the file form cannot keep, by
/// sheet. Saving reports these as loss. `vietnamese` says which entry conventions the
/// formulas of custom validation rules were typed in; it is tried first.
pub fn export_book_reporting(
    book: &Workbook,
    date_system: vietcell_core::serial::DateSystem,
    vietnamese: bool,
) -> (FileWorkbook, Vec<vietcell_io::Warning>) {
    let mut losses = Vec::new();
    let mut names: Vec<vietcell_io::FileDefinedName> = book
        .names
        .iter()
        .filter(|n| {
            !n.name.eq_ignore_ascii_case(crate::cf_store::NAME)
                && !n.name.eq_ignore_ascii_case(crate::thread_store::NAME)
                && !n.name.eq_ignore_ascii_case(crate::table_store::NAME)
        })
        .map(|n| vietcell_io::FileDefinedName {
            name: n.name.clone(),
            scope: n
                .scope
                .and_then(|id| book.sheets().iter().position(|s| s.id() == id)),
            formula: crate::xlsx_formula::text_to_file(&n.formula),
            comment: n.comment.clone(),
            hidden: n.hidden,
        })
        .collect();
    // Conditional formatting rules travel in a hidden name, as charts and pictures do.
    if let Some(rules) = crate::cf_store::encode(book) {
        names.push(vietcell_io::FileDefinedName {
            name: crate::cf_store::NAME.to_owned(),
            scope: None,
            formula: crate::xlsx_formula::text_to_file(&rules),
            comment: String::new(),
            hidden: true,
        });
    }
    // Threaded comments too: the file format's own threaded-comment parts are not written.
    if let Some(threads) = crate::thread_store::encode(book) {
        names.push(vietcell_io::FileDefinedName {
            name: crate::thread_store::NAME.to_owned(),
            scope: None,
            formula: crate::xlsx_formula::text_to_file(&threads),
            comment: String::new(),
            hidden: true,
        });
    }
    // Tables as well: the file format's own table parts are not written yet.
    if let Some(tables) = crate::table_store::encode(book) {
        names.push(vietcell_io::FileDefinedName {
            name: crate::table_store::NAME.to_owned(),
            scope: None,
            formula: crate::xlsx_formula::text_to_file(&tables),
            comment: String::new(),
            hidden: true,
        });
    }
    let sheets = book
        .sheets()
        .iter()
        .map(|s| export_sheet(s, &book.theme, vietnamese, &mut losses))
        .collect();
    let file = FileWorkbook {
        names,
        manual_calculation: book.manual_calculation,
        date_system,
        theme: book.theme.clone(),
        styles: book.styles.clone(),
        sheets,
    };
    (file, losses)
}
fn export_note(note: &vietcell_model::annotation::note::Note) -> vietcell_io::FileNote {
    let corner = |c: vietcell_model::annotation::note::NoteCorner| vietcell_io::FileNoteCorner {
        col: c.col,
        col_px: c.col_px,
        row: c.row,
        row_px: c.row_px,
    };
    vietcell_io::FileNote {
        author: note.author.clone(),
        text: note.text.clone(),
        visible: note.visible,
        box_geometry: vietcell_io::FileNoteBox {
            from: corner(note.box_geometry.from),
            to: corner(note.box_geometry.to),
            width_px: note.box_geometry.width_px,
            height_px: note.box_geometry.height_px,
        },
    }
}
fn export_sheet(
    s: &vietcell_model::sheet::Sheet,
    theme: &vietcell_core::style::Theme,
    vietnamese: bool,
    losses: &mut Vec<vietcell_io::Warning>,
) -> FileSheet {
    FileSheet {
        layout: vietcell_io::FileLayout {
            conditional: crate::cf_store::file_rules(s, theme),
            validations: s
                .validations
                .iter()
                .map(|v| sheet_settings::export_validation(v, vietnamese))
                .collect(),
            view: sheet_settings::export_view(s),
            outline: sheet_settings::export_outline(s, losses),
            merges: s.merges.areas().collect(),
            protected: s.protect_sheet,
            print: s.print.clone(),
            default_row_height: s.lines.default_row_height,
            default_column_width: s.lines.default_col_width,
            rows: s
                .lines
                .rows
                .entries()
                .map(|(index, info)| vietcell_io::FileLine {
                    index,
                    size: info.size,
                    hidden: info.hidden.is_hidden(),
                })
                .collect(),
            columns: s
                .lines
                .cols
                .entries()
                .map(|(index, info)| vietcell_io::FileLine {
                    index,
                    size: info.size,
                    hidden: info.hidden.is_hidden(),
                })
                .collect(),
        },
        notes: s
            .notes
            .iter()
            .map(|(addr, note)| (*addr, export_note(note)))
            .collect(),
        name: s.name().to_owned(),
        state: match s.visibility() {
            Visibility::Visible => SheetState::Visible,
            Visibility::Hidden => SheetState::Hidden,
            Visibility::VeryHidden => SheetState::VeryHidden,
        },
        tab_colour: s.tab_colour,
        cells: s
            .cells
            .iter()
            .map(|(address, c)| FileCell {
                address,
                value: c.content.value().clone(),
                array_range: s.spill_ranges.get(&address).copied(),
                formula: match &c.content {
                    CellContent::Formula { source, .. } => {
                        Some(crate::xlsx_formula::text_to_file(source))
                    }
                    _ => None,
                },
                style: c.style,
                hyperlink: s.hyperlinks.get(&address).cloned(),
            })
            .collect(),
    }
}
/// ODS permits names that XLSX cannot represent. Reserve all usable originals before
/// allocating replacements, so a later sheet never loses a valid name to a generated one.
fn prepare_ods_names(input: &mut vietcell_io::ReadResult) {
    use std::collections::HashSet;
    let mut reserved: HashSet<_> = input
        .workbook
        .sheets
        .iter()
        .map(|s| s.name.to_lowercase())
        .collect();
    let mut seen = HashSet::new();
    let mut next = 1;
    for sheet in &mut input.workbook.sheets {
        if vietcell_model::sheet::name::validate(&sheet.name).is_ok()
            && seen.insert(sheet.name.to_lowercase())
        {
            continue;
        }
        let name = loop {
            let candidate = format!("Trang {next}");
            next += 1;
            if reserved.insert(candidate.to_lowercase()) {
                break candidate;
            }
        };
        input.warnings.push(vietcell_io::Warning {
            kind: vietcell_io::WarningKind::Repair,
            detail_key: t!("Sheet name changed to fit XLSX naming rules"),
            location: format!("{} → {name}", sheet.name),
        });
        sheet.name = name;
    }
}
/// A workbook as xlsx bytes, the form version snapshots are kept in on disk.
pub(crate) fn book_to_xlsx(
    book: &Workbook,
    system: vietcell_core::serial::DateSystem,
) -> Result<Vec<u8>, String> {
    spreadsheet::write(&export_book(book, system)).map_err(|e| e.to_string())
}

/// A workbook read back from xlsx bytes written by [`book_to_xlsx`].
pub(crate) fn book_from_xlsx(bytes: &[u8]) -> Result<Workbook, String> {
    let input = spreadsheet::read(bytes).map_err(|e| e.to_string())?;
    import_book(input.workbook, true).map(|(book, _)| book)
}

/// `vietnamese` picks the entry conventions custom validation formulas are shown in.
fn import_book(input: FileWorkbook, vietnamese: bool) -> Result<(Workbook, Selection), String> {
    if input.sheets.is_empty() || !input.sheets.iter().any(|s| s.state == SheetState::Visible) {
        return Err(t!("No visible worksheet is available").to_owned());
    }
    let mut book = Workbook::default();
    let mut ids = Vec::new();
    for (at, sheet) in input.sheets.iter().enumerate() {
        let id = if at == 0 {
            let id = book
                .sheets()
                .first()
                .ok_or(t!("No worksheet is available"))?
                .id();
            book.rename_sheet(id, &sheet.name)
                .map_err(|e| e.to_string())?;
            id
        } else {
            book.add_sheet(&sheet.name).map_err(|e| e.to_string())?
        };
        ids.push(id);
        let out = book.sheet_mut(id).ok_or(t!("No worksheet is available"))?;
        out.tab_colour = sheet.tab_colour;
        out.print = sheet.layout.print.clone();
        out.protect_sheet = sheet.layout.protected;
        for area in &sheet.layout.merges {
            // An overlapping or single-cell area in a damaged file is dropped, not fatal.
            out.merges.insert_from_file(*area);
        }
        out.lines.default_row_height = sheet.layout.default_row_height;
        out.lines.default_col_width = sheet.layout.default_column_width;
        for row in &sheet.layout.rows {
            if let Some(size) = row.size {
                out.lines
                    .set_row_height(row.index, size)
                    .map_err(|e| e.to_string())?;
            }
        }
        for column in &sheet.layout.columns {
            if let Some(size) = column.size {
                out.lines
                    .set_col_width(column.index, size)
                    .map_err(|e| e.to_string())?;
            }
        }
        let hidden = |lines: &[vietcell_io::FileLine]| -> Vec<u32> {
            lines.iter().filter(|l| l.hidden).map(|l| l.index).collect()
        };
        sheet_settings::import_outline(
            out,
            &sheet.layout.outline,
            &hidden(&sheet.layout.rows),
            &hidden(&sheet.layout.columns),
        );
        sheet_settings::import_view(out, &sheet.layout.view);
        out.validations = sheet
            .layout
            .validations
            .iter()
            .map(|v| sheet_settings::import_validation(v, vietnamese))
            .collect();
        out.notes = sheet
            .notes
            .iter()
            .map(|(at, note)| {
                use vietcell_model::annotation::note::{Note, NoteBox, NoteCorner};
                let corner = |c: vietcell_io::FileNoteCorner| NoteCorner {
                    col: c.col,
                    col_px: c.col_px,
                    row: c.row,
                    row_px: c.row_px,
                };
                (
                    *at,
                    Note {
                        author: note.author.clone(),
                        text: note.text.clone(),
                        visible: note.visible,
                        box_geometry: NoteBox {
                            from: corner(note.box_geometry.from),
                            to: corner(note.box_geometry.to),
                            width_px: note.box_geometry.width_px,
                            height_px: note.box_geometry.height_px,
                        },
                    },
                )
            })
            .collect();
        let cells = sheet
            .cells
            .iter()
            .map(|c| {
                (
                    c.address,
                    Cell {
                        style: c.style,
                        attributes: c.hyperlink.as_ref().map(|_| {
                            vietcell_model::cells::CellAttributes {
                                hyperlink: Some(
                                    (u64::from(c.address.row()) << 16)
                                        | u64::from(c.address.column()),
                                ),
                                ..Default::default()
                            }
                        }),
                        content: match &c.formula {
                            Some(source) => CellContent::Formula {
                                source: crate::xlsx_formula::from_file(source),
                                cached: c.value.clone(),
                                dirty: input.manual_calculation,
                            },
                            None => CellContent::Value(c.value.clone()),
                        },
                    },
                )
            })
            .collect::<Vec<_>>();
        let ranges: std::collections::BTreeMap<_, _> = sheet
            .cells
            .iter()
            .filter_map(|c| c.array_range.map(|r| (c.address, r)))
            .collect();
        let cells = cells
            .into_iter()
            .map(|(address, mut cell)| {
                if matches!(cell.content, CellContent::Value(_))
                    && let Some((&anchor, _)) = ranges
                        .iter()
                        .find(|(anchor, r)| **anchor != address && r.contains(address))
                {
                    cell.content = CellContent::Spill {
                        anchor,
                        value: cell.cached_value().clone(),
                    };
                }
                (address, cell)
            })
            .collect::<Vec<_>>();
        out.spill_ranges = ranges;
        out.cells.write_batch(cells).map_err(|e| e.to_string())?;
        out.hyperlinks = sheet
            .cells
            .iter()
            .filter_map(|c| c.hyperlink.as_ref().map(|url| (c.address, url.clone())))
            .collect();
    }
    let selected = input
        .sheets
        .iter()
        .find(|s| s.state == SheetState::Visible)
        .ok_or(t!("No visible worksheet is available"))?;
    let selection = Selection::new(
        &selected.name,
        CellAddr::new(1, 1).map_err(|e| e.to_string())?,
    );
    for (sheet, id) in input.sheets.iter().zip(ids) {
        let state = match sheet.state {
            SheetState::Visible => Visibility::Visible,
            SheetState::Hidden => Visibility::Hidden,
            SheetState::VeryHidden => Visibility::VeryHidden,
        };
        book.set_visibility(id, state).map_err(|e| e.to_string())?;
    }
    book.styles = input.styles;
    book.theme = input.theme;
    book.manual_calculation = input.manual_calculation;
    for n in input.names {
        let scope = n
            .scope
            .map(|index| {
                book.sheets()
                    .get(index)
                    .map(|s| s.id())
                    .ok_or(t!("The defined name scope is invalid"))
            })
            .transpose()?;
        let formula = crate::xlsx_formula::from_file(&n.formula);
        if scope.is_none() && n.name.eq_ignore_ascii_case(crate::cf_store::NAME) {
            crate::cf_store::decode(&mut book, &formula);
            continue;
        }
        if scope.is_none() && n.name.eq_ignore_ascii_case(crate::thread_store::NAME) {
            crate::thread_store::decode(&mut book, &formula);
            continue;
        }
        if scope.is_none() && n.name.eq_ignore_ascii_case(crate::table_store::NAME) {
            crate::table_store::decode(&mut book, &formula);
            continue;
        }
        book.names.push(vietcell_model::workbook::DefinedName {
            name: n.name,
            scope,
            formula,
            comment: n.comment,
            hidden: n.hidden,
        });
    }
    Ok((book, selection))
}
fn read_file(path: &Path) -> std::io::Result<Vec<u8>> {
    let file = fs::File::open(path)?;
    if file.metadata()?.len() > vietcell_io::MAX_FILE_BYTES as u64 {
        return Err(std::io::Error::other("128 MiB input limit"));
    }
    let mut bytes = Vec::new();
    file.take(vietcell_io::MAX_FILE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > vietcell_io::MAX_FILE_BYTES {
        return Err(std::io::Error::other("128 MiB input limit"));
    }
    Ok(bytes)
}
fn parse_columns(text: &str) -> Result<Vec<usize>, &'static str> {
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut columns = Vec::new();
    for item in text.split(',') {
        let column = item
            .trim()
            .parse::<usize>()
            .map_err(|_| t!("Text columns must be comma-separated column numbers"))?;
        if !(1..=16384).contains(&column) {
            return Err(t!("Text columns must be comma-separated column numbers"));
        }
        columns.push(column);
    }
    columns.sort_unstable();
    columns.dedup();
    Ok(columns)
}
pub struct TextPreview {
    pub rows: Vec<Vec<String>>,
    pub columns: usize,
    pub row_count: usize,
    pub first_column: usize,
    pub encoding: &'static str,
    pub confidence: Option<u8>,
    pub warnings: Vec<vietcell_io::Warning>,
    pub separator: u8,
}
/// Read-only preview. Path access stays in the engine; committing still uses `file.open`.
pub fn preview_text(values: &ParamValues) -> Result<TextPreview, String> {
    let selected = crate::locale::select(None, None).map_err(|e| e.to_string())?;
    preview_text_with_locale(values, &selected.locale)
}
pub fn preview_text_with_locale(
    values: &ParamValues,
    locale: &vietcell_i18n::Locale,
) -> Result<TextPreview, String> {
    preview_text_window(values, locale, 1)
}
/// A bounded horizontal preview window; column choices still use original source positions.
pub fn preview_text_window(
    values: &ParamValues,
    locale: &vietcell_i18n::Locale,
    first_column: usize,
) -> Result<TextPreview, String> {
    let p = values.validate(OPEN).map_err(|e| e.to_string())?;
    let path = p.text("path").map_err(|e| e.to_string())?;
    let bytes = read_file(Path::new(path.value())).map_err(|e| e.to_string())?;
    let options = text_options::options(&p, Some(locale))?;
    let imported = text::read_with_details(&bytes, &options).map_err(|e| e.to_string())?;
    let (mut read, encoding, separator) = (imported.read, imported.encoding, imported.separator);
    if p.logical("interpretFormulas")
        .map_err(|e| e.to_string())?
        .value()
    {
        text_formulas::interpret(&mut read, &options).map_err(|e| e.to_string())?;
    }
    let sheet = read
        .workbook
        .sheets
        .first()
        .ok_or(t!("No worksheet is available"))?;
    let columns = imported.source_columns;
    let row_count = imported.source_rows;
    let first_column = first_column.clamp(1, columns.max(1));
    let width = columns.saturating_sub(first_column - 1).min(16);
    let mut rows = vec![vec![String::new(); width]; row_count.min(10)];
    let borrowed = vietcell_model::display::Borrowed::new(locale);
    let conventions = borrowed.conventions();
    for cell in &sheet.cells {
        if let Some(column) = (cell.address.column() as usize).checked_sub(first_column)
            && let Some(field) = rows
                .get_mut(cell.address.row() as usize - 1)
                .and_then(|r| r.get_mut(column))
        {
            *field = match &cell.formula {
                Some(source) => crate::calculation::display_formula(
                    source,
                    options.conventions.numeric.decimal == ',',
                ),
                None => vietcell_model::display::value(
                    &cell.value,
                    read.workbook.styles.get(cell.style).num_fmt.as_str(),
                    read.workbook.date_system,
                    &conventions,
                ),
            };
            if field.chars().count() > 256 {
                *field = field.chars().take(256).collect::<String>() + "…";
            }
        }
    }
    Ok(TextPreview {
        rows,
        columns,
        row_count,
        first_column,
        encoding: encoding.label(),
        warnings: read
            .warnings
            .into_iter()
            .filter(|w| {
                w.kind == vietcell_io::WarningKind::Unreadable
                    || w.detail_key == "Mixed line endings were accepted in this text file"
                    || w.detail_key
                        == "Formula interpretation was enabled; imported content was not evaluated"
            })
            .collect(),
        confidence: if options.encoding == text::Encoding::Auto {
            Some(
                text::detect_encoding(&bytes)
                    .map_err(|e| e.to_string())?
                    .confidence,
            )
        } else {
            None
        },
        separator,
    })
}
/// Read-only detection used by the interface before offering text import options.
pub fn needs_text_preview(path: &Path) -> Result<bool, String> {
    let bytes = read_file(path).map_err(|e| e.to_string())?;
    vietcell_io::sniff::detect(&bytes, path.extension().and_then(|e| e.to_str()))
        .map(|d| d.format == vietcell_io::sniff::Format::Delimited)
        .map_err(|e| e.to_string())
}
pub fn needs_read_only(path: &Path) -> Result<bool, String> {
    open_state::requires_read_only(path).map_err(|e| e.to_string())
}
pub fn case_collision(path: &Path) -> Result<Option<PathBuf>, String> {
    paths::validate(path).map_err(|o| {
        crate::cmd::CommandOutcome::from(o)
            .format(&vietcell_i18n::Catalogue::source())
            .text
    })?;
    paths::case_collision(path).map_err(|e| e.to_string())
}
pub fn is_already_open(session: &crate::Session, path: &Path) -> bool {
    open_state::identity(path).is_ok_and(|path| {
        session.documents().any(|(_, doc)| {
            doc.file()
                .is_some_and(|f| f.source_path.as_ref() == Some(&path))
        })
    })
}
pub(crate) fn refuse_read_only_destination(w: &dyn Workspace, path: &Path) -> Option<Outcome> {
    w.file()
        .filter(|info| {
            info.read_only
                && info
                    .source_path
                    .as_ref()
                    .is_some_and(|source| open_state::is_source(path, source))
        })
        .map(|_| {
            Outcome::failed(t!(
                "This is a read-only source. Save the copy to a different file."
            ))
        })
}
fn open(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let path = match p.text("path") {
        Ok(p) => PathBuf::from(p.value()),
        Err(e) => return failure(e),
    };
    if let Err(failed) = paths::validate(&path) {
        return failed;
    }
    let identity = match open_state::identity(&path) {
        Ok(path) => path,
        Err(e) => return paths::failure(&path, e),
    };
    if let Some(id) = w.document_for_source(&identity) {
        return match w.command_activate_document(id) {
            Ok(()) => Outcome::DoneWithContext {
                message: t!("Activated the already-open document: {path}"),
                arguments: vec![("path", path.display().to_string())],
                warnings: Vec::new(),
            },
            Err(e) => failure(e),
        };
    }
    let read_only = match p.logical("readOnly") {
        Ok(p) => p.value(),
        Err(e) => return failure(e),
    };
    if !read_only {
        match open_state::requires_read_only(&path) {
            Ok(true) => return Outcome::failed(open_state::READ_ONLY_REQUIRED),
            Ok(false) => {}
            Err(e) => return paths::failure(&path, e),
        }
    }
    let bytes = match read_file(&path) {
        Ok(b) => b,
        Err(e) => return paths::failure(&path, e),
    };
    let detection =
        match vietcell_io::sniff::detect(&bytes, path.extension().and_then(|e| e.to_str())) {
            Ok(detection) => detection,
            Err(error) => return io_failure(error),
        };
    let result = if detection.format == vietcell_io::sniff::Format::Xls {
        vietcell_io::foreign::read_xls(&bytes)
    } else if detection.format != vietcell_io::sniff::Format::Delimited {
        vietcell_io::read_package(&bytes)
    } else {
        let options = match text_options::options(p, w.locale().map(|s| &s.locale)) {
            Ok(options) => options,
            Err(error) => return Outcome::failed(error),
        };
        let enabled = match p.logical("interpretFormulas") {
            Ok(enabled) => enabled.value(),
            Err(error) => return failure(error),
        };
        text::read(&bytes, &options).and_then(|(mut read, _, _)| {
            if enabled {
                text_formulas::interpret(&mut read, &options)?;
            }
            Ok(read)
        })
    };
    let mut input = match result {
        Ok(r) => r,
        Err(e) => return io_failure(e),
    };
    let is_xlsx = input.format == "xlsx";
    if detection.extension_mismatch {
        input.warnings.push(vietcell_io::Warning {
            kind: vietcell_io::WarningKind::ExtensionMismatch,
            location: path.display().to_string(),
            detail_key: t!("The file content differs from its extension"),
        });
    }
    let system = input.workbook.date_system;
    if input.format == "ods" {
        prepare_ods_names(&mut input);
    }
    let vietnamese = w.locale().is_none_or(|l| l.tag() == "vi-VN");
    let (mut book, selection) = match import_book(input.workbook, vietnamese) {
        Ok(r) => r,
        Err(e) => return failure(e),
    };
    // A file written by a tool that stores formulas without their results (scripts, some
    // converters) would show empty cells until the user recalculated; compute them on open.
    // Text files are excluded: their formulas are only calculated on an explicit command.
    let spreadsheet = detection.format != vietcell_io::sniff::Format::Delimited;
    let missing_results = spreadsheet
        && book.sheets().iter().any(|sheet| {
            sheet.cells.iter().any(|(_, cell)| {
                matches!(
                    &cell.content,
                    CellContent::Formula {
                        cached: vietcell_core::value::Value::Blank,
                        ..
                    }
                )
            })
        });
    if missing_results {
        let before = book.clone();
        if crate::calculation::recalculate(&before, &mut book, system, true).is_ok() {
            input.warnings.retain(|w| {
                w.detail_key
                    != "Imported formulas initially show their saved results. Recalculate to refresh them."
            });
        }
    }
    if let Err(e) = w.command_open_document(Arc::new(book), selection, system) {
        return failure(e);
    }
    if let Err(e) = w.command_set_file(FileInfo {
        source_path: Some(identity),
        read_only,
        path: if is_xlsx && !read_only {
            Some(path)
        } else {
            None
        },
        original: if is_xlsx {
            Some(Arc::from(bytes))
        } else {
            None
        },
        requires_conversion: is_xlsx,
    }) {
        return failure(e);
    }
    if read_only {
        input.warnings.push(vietcell_io::Warning {
            kind: vietcell_io::WarningKind::Notice,
            location: String::new(),
            detail_key: t!("Opened a read-only copy; save to a different file"),
        });
    }
    Outcome::done_with(
        input
            .warnings
            .into_iter()
            .map(|warning| outcome::Warning::about(warning.detail_key, warning.location))
            .collect(),
    )
}
static TEMP_ID: AtomicU64 = AtomicU64::new(0);
struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
/// Check path access before expensive pagination/rendering, without changing the destination.
pub(crate) fn preflight_destination(path: &Path) -> std::io::Result<()> {
    if let Ok(metadata) = fs::metadata(path) {
        if metadata.is_dir() {
            return Err(std::io::ErrorKind::IsADirectory.into());
        }
        if metadata.permissions().readonly() {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        drop(OpenOptions::new().write(true).open(path)?);
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| std::io::Error::other("missing file name"))?;
    for _ in 0..32 {
        let id = TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(
            ".{}.{}.{}.probe",
            name.to_string_lossy(),
            std::process::id(),
            id
        ));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => {
                let temporary = Temporary(candidate);
                drop(file);
                drop(temporary);
                return Ok(());
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::other("temporary file collision"))
}
/// The destination changes only after the complete temporary file is synced and re-read.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    atomic_write_before_commit(path, bytes, false, |_| Ok(()))
}
pub(crate) fn atomic_write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    atomic_write_before_commit(path, bytes, true, |_| Ok(()))
}
fn atomic_write_before_commit(
    path: &Path,
    bytes: &[u8],
    private: bool,
    before_commit: impl FnOnce(&Path) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| std::io::Error::other("missing file name"))?;
    let mut temporary = None;
    for _ in 0..32 {
        let id = TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(
            ".{}.{}.{}.tmp",
            name.to_string_lossy(),
            std::process::id(),
            id
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        if private {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let _ = private;
        match options.open(&candidate) {
            Ok(file) => {
                temporary = Some((Temporary(candidate), file));
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    let (temporary, mut file) =
        temporary.ok_or_else(|| std::io::Error::other("temporary file collision"))?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    if fs::read(&temporary.0)? != bytes {
        return Err(std::io::Error::other("saved bytes failed verification"));
    }
    before_commit(&temporary.0)?;
    fs::rename(&temporary.0, path)?;
    // Best effort after commit: the replacement is already installed. Same durability design
    // as GridCraft engine/io.rs; no failure is reported after a successful replacement.
    #[cfg(unix)]
    if let Ok(directory) = fs::File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}
fn save(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    if w.history_group_depth() > 0 {
        return Outcome::failed(t!("Finish or roll back the undo group before saving"));
    }
    let supplied = p.text("path").map(|p| p.value()).unwrap_or_default();
    let path = if supplied.is_empty() {
        match w.file().and_then(|f| f.path.clone()) {
            Some(p) => p,
            None => return Outcome::failed(t!("Choose a file name before saving")),
        }
    } else {
        PathBuf::from(supplied)
    };
    if let Err(failed) = paths::validate(&path) {
        return failed;
    }
    if !path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("xlsx"))
    {
        return Outcome::FileFailed {
            kind: outcome::FileFailure::Unsupported,
            reason: t!("Save uses the .xlsx format. Use Export for CSV or TSV."),
            arguments: Vec::new(),
        };
    }
    if let Some(failed) = refuse_read_only_destination(w, &path) {
        return failed;
    }
    let collision = match paths::case_collision(&path) {
        Ok(collision) => collision,
        Err(e) => return paths::failure(&path, e),
    };
    if let Some(existing) = &collision
        && !p.logical("allowCaseOverwrite").is_ok_and(|v| v.value())
    {
        return Outcome::failed_with(
            t!(
                "An existing file differs only in letter case: {path}. Confirm replacement before saving."
            ),
            [("path", existing.display().to_string())],
        );
    }
    let changed = w.state().modified;
    let info = w.file().cloned();
    let allow = p.logical("allowConversion").is_ok_and(|b| b.value());
    if changed && info.as_ref().is_some_and(|f| f.requires_conversion) && !allow {
        return Outcome::failed(t!(
            "Saving edits will keep cell values and basic formatting only. Confirm conversion or save the original unchanged."
        ));
    }
    if let Err(error) = preflight_destination(&path) {
        return paths::failure(&path, error);
    }
    let original = if !changed {
        info.as_ref().and_then(|f| f.original.clone())
    } else {
        None
    };
    let mut losses = Vec::new();
    let bytes = match original {
        Some(bytes) => bytes,
        None => {
            let Some(book) = w
                .content()
                .and_then(|c| c.as_any().downcast_ref::<Workbook>())
            else {
                return Outcome::failed(t!("No workbook is open"));
            };
            let vietnamese = w.locale().is_none_or(|l| l.tag() == "vi-VN");
            let (file, exported) =
                export_book_reporting(book, w.date_system().unwrap_or_default(), vietnamese);
            match spreadsheet::write_reporting(&file) {
                Ok((b, written)) => {
                    losses = exported;
                    losses.extend(written);
                    Arc::from(b)
                }
                Err(e) => return io_failure(e),
            }
        }
    };
    if let Err(e) = spreadsheet::read(&bytes) {
        return io_failure(e);
    }
    if let Err(e) = atomic_write(&path, &bytes) {
        return paths::failure(&path, e);
    }
    if let Err(e) = w.command_set_file(FileInfo {
        source_path: open_state::identity(&path).ok(),
        read_only: false,
        path: Some(path),
        original: Some(bytes),
        requires_conversion: !changed && info.is_some_and(|f| f.requires_conversion),
    }) {
        return failure(e);
    }
    match w.command_mark_saved() {
        Ok(()) => {
            let mut warnings: Vec<outcome::Warning> = losses
                .into_iter()
                .map(|loss| outcome::Warning::about(loss.detail_key, loss.location))
                .collect();
            if let Err(error) = super::recovery::clear(w) {
                warnings.push(outcome::Warning::about(
                    t!("The workbook was saved, but its recovery copy could not be removed"),
                    error.to_string(),
                ));
            }
            if changed && allow {
                warnings.push(outcome::Warning::about(
                    t!("The saved workbook contains cell values and basic formatting only"),
                    String::new(),
                ));
            }
            if let Some(existing) = collision {
                warnings.push(outcome::Warning::about(
                    t!("Replaced the file whose name differed only in letter case"),
                    existing.display().to_string(),
                ));
            }
            Outcome::done_with(warnings)
        }
        Err(e) => failure(e),
    }
}

fn active_file_sheet(w: &dyn Workspace) -> Result<FileSheet, Outcome> {
    let book = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
        .ok_or_else(|| Outcome::failed(t!("No workbook is open")))?;
    w.selection()
        .and_then(|s| book.sheet_named(&s.sheet))
        // Text and ODS exports keep values only; outline settings are not part of them.
        .map(|s| export_sheet(s, &book.theme, true, &mut Vec::new()))
        .ok_or_else(|| Outcome::failed(t!("No worksheet is available")))
}
fn export_ods(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let path = match p.text("path") {
        Ok(p) => Path::new(p.value()),
        Err(e) => return failure(e),
    };
    if let Some(failed) = refuse_read_only_destination(w, path) {
        return failed;
    }
    if !path
        .extension()
        .and_then(|v| v.to_str())
        .is_some_and(|v| v.eq_ignore_ascii_case("ods"))
    {
        return Outcome::failed(t!("Choose an .ods file for OpenDocument export"));
    }
    let sheet = match active_file_sheet(w) {
        Ok(sheet) => sheet,
        Err(e) => return e,
    };
    let bytes = match vietcell_io::ods::write_values(&sheet) {
        Ok(bytes) => bytes,
        Err(e) => return io_failure(e),
    };
    if let Err(e) = atomic_write(path, &bytes) {
        return failure(e);
    }
    Outcome::done_with(vec![outcome::Warning::about(
        t!(
            "ODS export includes active-sheet values only. Dates are serial numbers and errors are text. Formulas, formatting and other sheets are omitted."
        ),
        sheet.name,
    )])
}
const OPEN: &[ParamSpec] = &[
    ParamSpec::required("path", ParamKind::Text, t!("File path")),
    ParamSpec::optional(
        "readOnly",
        ParamKind::Logical,
        t!("Open a read-only copy"),
        "false",
    ),
    ParamSpec::choice(
        "encoding",
        t!("Text encoding"),
        &[
            "auto",
            "utf8",
            "utf16le",
            "utf16be",
            "windows1258",
            "tcvn3",
            "vni",
        ],
        Some("auto"),
    ),
    ParamSpec::choice(
        "delimiter",
        t!("Column separator"),
        &["auto", "comma", "semicolon", "tab"],
        Some("auto"),
    ),
    ParamSpec::optional(
        "allText",
        ParamKind::Logical,
        t!("Import every column as text"),
        "false",
    ),
    ParamSpec::optional(
        "interpretFormulas",
        ParamKind::Logical,
        t!("Interpret formulas in automatic columns (without calculating)"),
        "false",
    ),
    ParamSpec::optional(
        "textColumns",
        ParamKind::Text,
        t!("Columns imported as text"),
        "",
    ),
    ParamSpec::optional(
        "columnTypes",
        ParamKind::Text,
        t!("Column types (for example 1:text,2:date-dmy)"),
        "",
    ),
];
const SAVE: &[ParamSpec] = &[
    ParamSpec::optional("path", ParamKind::Text, t!("File path"), ""),
    ParamSpec::optional(
        "allowCaseOverwrite",
        ParamKind::Logical,
        t!("Confirm replacement when letter case differs"),
        "false",
    ),
    ParamSpec::optional(
        "allowConversion",
        ParamKind::Logical,
        t!("Confirm conversion of unsupported content"),
        "false",
    ),
];
const SAVE_AS: &[ParamSpec] = &[
    ParamSpec::required("path", ParamKind::Text, t!("File path")),
    ParamSpec::optional(
        "allowCaseOverwrite",
        ParamKind::Logical,
        t!("Confirm replacement when letter case differs"),
        "false",
    ),
    ParamSpec::optional(
        "allowConversion",
        ParamKind::Logical,
        t!("Confirm conversion of unsupported content"),
        "false",
    ),
];
const EXPORT: &[ParamSpec] = &[ParamSpec::required(
    "path",
    ParamKind::Text,
    t!("File path"),
)];
fn formats(_: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    Outcome::DoneWithContext {
        message: t!(
            "Read: {read}. Save: {save}. Export: {export}. XLS and XLSB are import-only; imported coverage is reported when opening."
        ),
        arguments: vec![
            ("read", "xlsx, xls, xlsb, ods, csv, tsv".into()),
            ("save", "xlsx".into()),
            ("export", "ods, csv, tsv, pdf".into()),
        ],
        warnings: Vec::new(),
    }
}
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
        spec::EnablementFn,
    );
    let entries: [Entry; 6] = [
        (
            "file.formats",
            t!("Supported file formats"),
            &[],
            formats,
            spec::always,
        ),
        (
            "file.exportOds",
            t!("Export active sheet as ODS"),
            EXPORT,
            export_ods,
            spec::needs_document,
        ),
        ("file.open", t!("Open workbook"), OPEN, open, spec::always),
        (
            "file.save",
            t!("Save workbook"),
            SAVE,
            save,
            spec::needs_document,
        ),
        (
            "file.saveAs",
            t!("Save workbook as"),
            SAVE_AS,
            save,
            spec::needs_document,
        ),
        (
            "file.exportCsv",
            t!("Export CSV or TSV"),
            text_export::PARAMS,
            text_export::run,
            spec::needs_document,
        ),
    ];
    for (id, label, params, run, enabled) in entries {
        registry.register(CommandSpec {
            id: CommandId::new(id).map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label,
            description: label,
            menu: None,
            shortcut: None,
            params,
            enabled,
            undo: Undo::ViewOnly,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod atomic_tests {
    use super::*;
    #[test]
    fn interrupted_precommit_keeps_original_and_removes_temporary_file() {
        let folder = std::env::temp_dir().join(format!(
            "vietcell-atomic-interrupt-{}-{}",
            std::process::id(),
            TEMP_ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&folder).unwrap();
        let target = folder.join("Bảng điểm.xlsx");
        fs::write(&target, b"original workbook").unwrap();
        let failed =
            atomic_write_before_commit(&target, b"complete replacement", false, |staged| {
                assert_eq!(fs::read(staged).unwrap(), b"complete replacement");
                Err(std::io::Error::new(
                    std::io::ErrorKind::Interrupted,
                    "injected interruption before commit",
                ))
            });
        assert_eq!(failed.unwrap_err().kind(), std::io::ErrorKind::Interrupted);
        assert_eq!(fs::read(&target).unwrap(), b"original workbook");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        atomic_write(&target, b"complete replacement").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"complete replacement");
        fs::remove_file(target).unwrap();
        fs::remove_dir(folder).unwrap();
    }
}
