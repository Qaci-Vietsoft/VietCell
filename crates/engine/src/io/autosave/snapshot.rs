//! Private, versioned recovery data. Unlike XLSX conversion, this keeps every current model field.
use crate::session::Selection;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::{self, Write},
};
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr},
    print::PrintSettings,
    serial::DateSystem,
    style::{StyleId, StyleTable, Theme},
    value::Value,
};
use vietcell_model::{
    Workbook,
    annotation::note::{Note, NoteBox, NoteCorner},
    cells::{Cell, CellAttributes, CellContent},
    lines::{Axis, Hidden, MAX_COL_WIDTH, MAX_ROW_HEIGHT},
    sheet::visibility::Visibility,
};

pub const MAX_CONTENT_BYTES: usize = 64 * 1024 * 1024;
const MAX_CELLS: usize = 2_000_000;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    version: u32,
    date_1904: bool,
    selection: SavedSelection,
    styles: StyleTable,
    theme: Theme,
    manual_calculation: bool,
    names: Vec<SavedName>,
    sheets: Vec<SavedSheet>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedSelection {
    sheet: String,
    cell: CellAddr,
    areas: Vec<RangeAddr>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedName {
    name: String,
    scope: Option<usize>,
    formula: String,
    comment: String,
    hidden: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedSheet {
    name: String,
    visibility: u8,
    tab_colour: Option<[u8; 3]>,
    default_row_height: f32,
    default_column_width: f32,
    rows: Vec<(u32, Option<f32>, u8)>,
    columns: Vec<(u32, Option<f32>, u8)>,
    print: PrintSettings,
    cells: Vec<SavedCell>,
    notes: Vec<SavedNote>,
    hyperlinks: BTreeMap<CellAddr, String>,
    spill_ranges: BTreeMap<CellAddr, RangeAddr>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedCell {
    address: CellAddr,
    style: StyleId,
    content: SavedContent,
    attributes: Option<SavedAttributes>,
}
type SavedAttributes = (
    Option<u64>,
    Option<u64>,
    Option<u64>,
    Option<u32>,
    Option<u32>,
    bool,
);
#[derive(Serialize, Deserialize)]
enum SavedContent {
    Value(Value),
    Formula {
        source: String,
        cached: Value,
        dirty: bool,
    },
    Spill {
        anchor: CellAddr,
        value: Value,
    },
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedNote {
    address: CellAddr,
    author: String,
    text: String,
    visible: bool,
    from: (i32, u32, i32, u32),
    to: (i32, u32, i32, u32),
    width: u32,
    height: u32,
}

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}
fn hidden(value: Hidden) -> u8 {
    match value {
        Hidden::No => 0,
        Hidden::ByHand => 1,
        Hidden::ByFilter => 2,
    }
}
fn lines(axis: &Axis) -> Vec<(u32, Option<f32>, u8)> {
    axis.entries()
        .map(|(index, line)| (index, line.size, hidden(line.hidden)))
        .collect()
}
fn restore_lines(
    axis: &mut Axis,
    entries: Vec<(u32, Option<f32>, u8)>,
    last: u32,
    size_limit: f32,
) -> io::Result<()> {
    let mut previous = 0;
    for (index, size, reason) in entries {
        if index <= previous || index > last {
            return Err(invalid("invalid or unordered recovery line index"));
        }
        previous = index;
        if let Some(size) = size {
            axis.set_size(index, size, size_limit).map_err(invalid)?;
        }
        axis.hide(
            index,
            match reason {
                0 => Hidden::No,
                1 => Hidden::ByHand,
                2 => Hidden::ByFilter,
                _ => return Err(invalid("invalid recovery visibility")),
            },
        );
    }
    Ok(())
}

struct Limited(Vec<u8>);
impl Write for Limited {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.0.len().saturating_add(bytes.len()) > super::MAX_BYTES {
            return Err(invalid("recovery snapshot exceeds 128 MiB"));
        }
        self.0.try_reserve(bytes.len()).map_err(invalid)?;
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
pub(crate) fn encode(
    book: &Workbook,
    system: DateSystem,
    selection: &Selection,
) -> io::Result<Vec<u8>> {
    if book.estimated_bytes() > MAX_CONTENT_BYTES {
        return Err(invalid("recovery workbook content exceeds 64 MiB"));
    }
    let names = book
        .names
        .iter()
        .map(|name| {
            let scope = match name.scope {
                Some(id) => Some(
                    book.sheets()
                        .iter()
                        .position(|sheet| sheet.id() == id)
                        .ok_or_else(|| invalid("invalid recovery defined-name scope"))?,
                ),
                None => None,
            };
            Ok(SavedName {
                name: name.name.clone(),
                scope,
                formula: name.formula.clone(),
                comment: name.comment.clone(),
                hidden: name.hidden,
            })
        })
        .collect::<io::Result<Vec<_>>>()?;
    let snapshot = Snapshot {
        version: 1,
        date_1904: system == DateSystem::Y1904,
        selection: SavedSelection {
            sheet: selection.sheet.clone(),
            cell: selection.active_cell,
            areas: selection.areas.clone(),
        },
        styles: book.styles.clone(),
        theme: book.theme.clone(),
        manual_calculation: book.manual_calculation,
        names,
        sheets: book
            .sheets()
            .iter()
            .map(|sheet| SavedSheet {
                name: sheet.name().to_owned(),
                visibility: match sheet.visibility() {
                    Visibility::Visible => 0,
                    Visibility::Hidden => 1,
                    Visibility::VeryHidden => 2,
                },
                tab_colour: sheet.tab_colour,
                default_row_height: sheet.lines.default_row_height,
                default_column_width: sheet.lines.default_col_width,
                rows: lines(&sheet.lines.rows),
                columns: lines(&sheet.lines.cols),
                print: sheet.print.clone(),
                hyperlinks: sheet.hyperlinks.clone(),
                spill_ranges: sheet.spill_ranges.clone(),
                cells: sheet
                    .cells
                    .iter()
                    .map(|(address, cell)| SavedCell {
                        address,
                        style: cell.style,
                        content: match &cell.content {
                            CellContent::Value(value) => SavedContent::Value(value.clone()),
                            CellContent::Formula {
                                source,
                                cached,
                                dirty,
                            } => SavedContent::Formula {
                                source: source.clone(),
                                cached: cached.clone(),
                                dirty: *dirty,
                            },
                            CellContent::Spill { anchor, value } => SavedContent::Spill {
                                anchor: *anchor,
                                value: value.clone(),
                            },
                        },
                        attributes: cell.attributes.map(|a| {
                            (
                                a.note,
                                a.comment,
                                a.hyperlink,
                                a.validation,
                                a.rich_text,
                                a.checkbox,
                            )
                        }),
                    })
                    .collect(),
                notes: sheet
                    .notes
                    .iter()
                    .map(|(address, note)| {
                        let corner = |p: NoteCorner| (p.col, p.col_px, p.row, p.row_px);
                        SavedNote {
                            address: *address,
                            author: note.author.clone(),
                            text: note.text.clone(),
                            visible: note.visible,
                            from: corner(note.box_geometry.from),
                            to: corner(note.box_geometry.to),
                            width: note.box_geometry.width_px,
                            height: note.box_geometry.height_px,
                        }
                    })
                    .collect(),
            })
            .collect(),
    };
    let mut output = Limited(Vec::new());
    serde_json::to_writer(&mut output, &snapshot).map_err(invalid)?;
    // Validate our own bytes before installing a record, just like a normal atomic save.
    decode(&output.0)?;
    Ok(output.0)
}
pub(crate) fn decode(bytes: &[u8]) -> io::Result<(Workbook, DateSystem, Selection)> {
    if bytes.len() > super::MAX_BYTES {
        return Err(invalid("recovery snapshot exceeds 128 MiB"));
    }
    let data: Snapshot = serde_json::from_slice(bytes).map_err(invalid)?;
    if data.version != 1
        || data.sheets.is_empty()
        || data.sheets.len() > 256
        || data.styles.is_empty()
        || data.styles.len() > 65_536
        || data.selection.areas.len() > 1024
    {
        return Err(invalid(
            "unsupported recovery version, sheets, styles or selection limit",
        ));
    }
    let mut book = Workbook::default();
    let mut ids = Vec::new();
    for (index, source) in data.sheets.iter().enumerate() {
        let id = if index == 0 {
            let id = book
                .sheets()
                .first()
                .ok_or_else(|| invalid("missing recovery worksheet"))?
                .id();
            book.rename_sheet(id, &source.name).map_err(invalid)?;
            id
        } else {
            book.add_sheet(&source.name).map_err(invalid)?
        };
        ids.push(id);
    }
    let mut total = 0usize;
    for (id, source) in ids.iter().copied().zip(data.sheets) {
        total = total.saturating_add(source.cells.len());
        if total > MAX_CELLS {
            return Err(invalid("recovery snapshot exceeds 2000000 cells"));
        }
        if !source.default_row_height.is_finite()
            || source.default_row_height < 0.0
            || source.default_row_height > MAX_ROW_HEIGHT
            || !source.default_column_width.is_finite()
            || source.default_column_width < 0.0
            || source.default_column_width > MAX_COL_WIDTH
        {
            return Err(invalid("invalid recovery default line size"));
        }
        let visibility = match source.visibility {
            0 => Visibility::Visible,
            1 => Visibility::Hidden,
            2 => Visibility::VeryHidden,
            _ => return Err(invalid("invalid recovery sheet visibility")),
        };
        book.set_visibility(id, visibility).map_err(invalid)?;
        let sheet = book
            .sheet_mut(id)
            .ok_or_else(|| invalid("missing recovery worksheet"))?;
        sheet.tab_colour = source.tab_colour;
        sheet.lines.default_row_height = source.default_row_height;
        sheet.lines.default_col_width = source.default_column_width;
        restore_lines(&mut sheet.lines.rows, source.rows, MAX_ROW, MAX_ROW_HEIGHT)?;
        restore_lines(
            &mut sheet.lines.cols,
            source.columns,
            MAX_COLUMN,
            MAX_COL_WIDTH,
        )?;
        sheet.print = source.print;
        if sheet
            .print
            .margins
            .iter()
            .any(|m| !m.is_finite() || *m < 0.0)
            || !(vietcell_core::print::MIN_PRINT_SCALE..=vietcell_core::print::MAX_PRINT_SCALE)
                .contains(&sheet.print.scale_percent)
            || sheet
                .print
                .row_breaks
                .iter()
                .any(|n| *n == 0 || *n > MAX_ROW)
            || sheet
                .print
                .column_breaks
                .iter()
                .any(|n| *n == 0 || *n > MAX_COLUMN)
        {
            return Err(invalid("invalid recovery print settings"));
        }
        sheet.hyperlinks = source.hyperlinks;
        sheet.spill_ranges = source.spill_ranges;
        let mut previous = None;
        let mut cells = Vec::new();
        for cell in source.cells {
            let coordinate = (cell.address.row(), cell.address.column());
            if previous.is_some_and(|p| p >= coordinate)
                || cell.style.0 as usize >= data.styles.len()
            {
                return Err(invalid("invalid recovery cell order or style"));
            }
            previous = Some(coordinate);
            cells.push((
                cell.address,
                Cell {
                    style: cell.style,
                    content: match cell.content {
                        SavedContent::Value(value) => CellContent::Value(value),
                        SavedContent::Formula {
                            source,
                            cached,
                            dirty,
                        } => CellContent::Formula {
                            source,
                            cached,
                            dirty,
                        },
                        SavedContent::Spill { anchor, value } => {
                            CellContent::Spill { anchor, value }
                        }
                    },
                    attributes: cell.attributes.map(
                        |(note, comment, hyperlink, validation, rich_text, checkbox)| {
                            CellAttributes {
                                note,
                                comment,
                                hyperlink,
                                validation,
                                rich_text,
                                checkbox,
                            }
                        },
                    ),
                },
            ));
        }
        sheet.cells.write_batch(cells).map_err(invalid)?;
        for note in source.notes {
            let corner = |(col, col_px, row, row_px)| NoteCorner {
                col,
                col_px,
                row,
                row_px,
            };
            if sheet
                .notes
                .insert(
                    note.address,
                    Note {
                        author: note.author,
                        text: note.text,
                        visible: note.visible,
                        box_geometry: NoteBox {
                            from: corner(note.from),
                            to: corner(note.to),
                            width_px: note.width,
                            height_px: note.height,
                        },
                    },
                )
                .is_some()
            {
                return Err(invalid("duplicate recovery note"));
            }
        }
    }
    book.styles = data.styles;
    book.styles.rebuild_index();
    book.theme = data.theme;
    book.manual_calculation = data.manual_calculation;
    book.names = data
        .names
        .into_iter()
        .map(|name| {
            let scope = match name.scope {
                None => None,
                Some(index) => Some(
                    *ids.get(index)
                        .ok_or_else(|| invalid("invalid recovery name scope"))?,
                ),
            };
            Ok(vietcell_model::workbook::DefinedName {
                name: name.name,
                scope,
                formula: name.formula,
                comment: name.comment,
                hidden: name.hidden,
            })
        })
        .collect::<io::Result<Vec<_>>>()?;
    if book.estimated_bytes() > MAX_CONTENT_BYTES {
        return Err(invalid("recovery workbook content exceeds 64 MiB"));
    }
    let sheet = book
        .sheet_named(&data.selection.sheet)
        .ok_or_else(|| invalid("recovery selection names a missing sheet"))?;
    if sheet.visibility() != Visibility::Visible {
        return Err(invalid("recovery selection names a hidden sheet"));
    }
    let selection = Selection {
        sheet: data.selection.sheet,
        active_cell: data.selection.cell,
        areas: data.selection.areas,
    };
    Ok((
        book,
        if data.date_1904 {
            DateSystem::Y1904
        } else {
            DateSystem::Y1900
        },
        selection,
    ))
}
