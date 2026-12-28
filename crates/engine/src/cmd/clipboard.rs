//! Bounded clipboard snapshots. File and native clipboard access stay outside the engine.
use super::*;
use std::{collections::HashMap, sync::Arc};
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr},
    serial::DateSystem,
    style::{Color, NumFmt, Style, StyleId, StyleTable, Theme},
    typed_input::{self, EntryConventions, FormatHint, TypedEntry},
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::{Cell, CellContent},
};

#[derive(Clone, Debug)]
struct CopiedCell {
    address: CellAddr,
    formula: Option<String>,
    value: Value,
    style: StyleId,
    hyperlink: Option<String>,
}
#[derive(Clone, Debug)]
pub struct Clipboard {
    width: u32,
    height: u32,
    cells: Vec<CopiedCell>,
    styles: StyleTable,
    system: DateSystem,
    text: String,
    /// The sheet the cells were copied from, for pasting links back to them.
    sheet: String,
    /// The width of each copied column, left to right, for pasting column widths.
    widths: Vec<f32>,
    /// The validation rules over the copied cells, cut to the copied range.
    validations: Vec<vietcell_model::validation::Validation>,
}
impl Clipboard {
    pub fn text(&self) -> &str {
        &self.text
    }
}
/// Bind theme colours to their appearance before carrying a style into another workbook.
fn copied_style(source: &Style, theme: &Theme) -> Style {
    let mut style = source.clone();
    for color in [
        &mut style.font.color,
        &mut style.fill.fg,
        &mut style.fill.bg,
        &mut style.borders.left.color,
        &mut style.borders.right.color,
        &mut style.borders.top.color,
        &mut style.borders.bottom.color,
        &mut style.borders.diag_down.color,
        &mut style.borders.diag_up.color,
    ] {
        if matches!(color, Color::Theme(..))
            && let Some([r, g, b]) = color.resolve(theme)
        {
            *color = Color::rgb(r, g, b);
        }
    }
    style
}
fn selected(w: &dyn Workspace) -> Result<RangeAddr, Outcome> {
    let s = w
        .selection()
        .ok_or_else(|| Outcome::failed(t!("No workbook is open")))?;
    let range = match s.areas.as_slice() {
        [] => RangeAddr::single(s.active_cell),
        [range] => *range,
        _ => {
            return Err(Outcome::failed(t!(
                "Select one rectangular range for clipboard operations"
            )));
        }
    };
    if u64::from(range.row_count()) * u64::from(range.column_count()) > 100_000 {
        return Err(Outcome::failed(t!(
            "Select at most 100000 cells for this operation"
        )));
    }
    Ok(range)
}
fn copy_block(w: &mut dyn Workspace, cut: bool) -> Outcome {
    let range = match selected(w) {
        Ok(r) => r,
        Err(e) => return e,
    };
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let sheet_id = sheet.id();
    let sheet_name = sheet.name().to_owned();
    let widths: Vec<f32> = (range.left_column()..=range.right_column())
        .map(|column| sheet.get_col(column))
        .collect();
    let validations: Vec<_> = sheet
        .validations
        .iter()
        .filter_map(|rule| {
            let ranges: Vec<RangeAddr> = rule
                .ranges
                .iter()
                .filter_map(|r| intersection(*r, range))
                .collect();
            (!ranges.is_empty()).then(|| vietcell_model::validation::Validation {
                ranges,
                ..rule.clone()
            })
        })
        .collect();
    let mut cells = Vec::new();
    let mut styles = StyleTable::default();
    let mut mapped = HashMap::new();
    let mut rows = Vec::new();
    let mut addresses = Vec::new();
    let mut bytes = 0usize;
    let mut formulas = false;
    let borrowed = w
        .locale()
        .map(|l| vietcell_model::display::Borrowed::new(&l.locale));
    let conventions = borrowed.as_ref().map(|b| b.conventions());
    let system = w.date_system().unwrap_or_default();
    for row in range.top_row()..=range.bottom_row() {
        let mut fields = Vec::new();
        for column in range.left_column()..=range.right_column() {
            let address = match CellAddr::new(row, column) {
                Ok(a) => a,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            let cell = sheet.cells.get(address);
            formulas |= matches!(cell.content, CellContent::Formula { .. });
            let value = cell.cached_value();
            let hyperlink = sheet.hyperlinks.get(&address);
            let text = match &conventions {
                Some(c) => vietcell_model::display::value(
                    value,
                    book.styles.get(cell.style).num_fmt.as_str(),
                    system,
                    c,
                ),
                None => vietcell_model::display::plain(value),
            };
            bytes = bytes
                .saturating_add(text.len())
                .saturating_add(hyperlink.map_or(0, String::len))
                .saturating_add(match &cell.content {
                    CellContent::Formula { source, .. } => source.len(),
                    _ => 0,
                })
                .saturating_add(match value {
                    Value::Text(s) => s.len(),
                    _ => 0,
                });
            if bytes.saturating_add(styles.estimated_bytes()) > 16 * 1024 * 1024 {
                return Outcome::failed(t!("Clipboard content exceeds 16 MiB"));
            }
            let style = *mapped.entry(cell.style).or_insert_with(|| {
                styles.intern(copied_style(book.styles.get(cell.style), &book.theme))
            });
            cells.push(CopiedCell {
                address,
                formula: match &cell.content {
                    CellContent::Formula { source, .. } => Some(source.clone()),
                    _ => None,
                },
                value: match cell.content {
                    // The copied anchor recreates its children when calculated. Keep
                    // the OS text cache, but do not paste children as obstructions.
                    CellContent::Spill { anchor, .. } if range.contains(anchor) => Value::Blank,
                    _ => value.clone(),
                },
                style,
                hyperlink: hyperlink.cloned(),
            });
            fields.push(text);
            addresses.push(address);
        }
        rows.push(fields);
    }
    if bytes.saturating_add(styles.estimated_bytes()) > 16 * 1024 * 1024 {
        return Outcome::failed(t!("Clipboard content exceeds 16 MiB"));
    }
    if cut && formulas {
        return Outcome::Unsupported {
            what: t!("cutting formula cells"),
        };
    }
    let text = match vietcell_io::text::clipboard_text(&rows) {
        Ok(t) => t,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let clipboard = Arc::new(Clipboard {
        width: range.column_count(),
        height: range.row_count(),
        cells,
        styles,
        system,
        text,
        sheet: sheet_name,
        widths,
        validations,
    });
    if cut {
        let Some(book) = w
            .command_content_mut()
            .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
        else {
            return Outcome::failed(t!("No workbook is open"));
        };
        let Some(sheet) = book.sheet_mut(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        if let Err(e) = sheet.cells.write_batch(
            addresses
                .iter()
                .map(|a| (*a, Cell::default()))
                .collect::<Vec<_>>(),
        ) {
            return Outcome::failed(e.to_string());
        }
        for address in addresses {
            sheet.hyperlinks.remove(&address);
        }
    }
    if let Err(e) = w.command_set_clipboard(clipboard) {
        return Outcome::failed(e);
    }
    Outcome::Done
}
fn copy(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    copy_block(w, false)
}
fn cut(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    copy_block(w, true)
}

fn paste(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let internal = w.clipboard().cloned();
    let text = p.text("text").map(|v| v.value()).unwrap_or_default();
    let use_internal = p.logical("useInternal").is_ok_and(|v| v.value());
    let clip = internal.filter(|c| {
        use_internal
            || text.is_empty()
            || c.text.replace("\r\n", "\n") == text.replace("\r\n", "\n")
    });
    if (use_internal || text.is_empty()) && clip.is_none() {
        return Outcome::failed(t!("Copy cells before pasting"));
    }
    let rows = if clip.is_none() {
        match vietcell_io::text::clipboard_rows(text) {
            Ok(r) => r,
            Err(e) => return Outcome::failed(e.to_string()),
        }
    } else {
        Vec::new()
    };
    let (height, width) = clip.as_ref().map_or_else(
        || {
            (
                rows.len() as u32,
                rows.iter().map(Vec::len).max().unwrap_or(1) as u32,
            )
        },
        |c| (c.height, c.width),
    );
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let anchor = selection
        .areas
        .first()
        .map_or(selection.active_cell, |r| r.first());
    if selection.areas.len() > 1 {
        return Outcome::failed(t!("Select one rectangular range for clipboard operations"));
    }
    let last_row = anchor.row().saturating_add(height.saturating_sub(1));
    let last_column = anchor.column().saturating_add(width.saturating_sub(1));
    if last_row > MAX_ROW || last_column > MAX_COLUMN {
        return Outcome::failed(t!("The pasted range exceeds the worksheet boundary"));
    }
    let system = w.date_system().unwrap_or_default();
    let conventions = super::data_cleanup::entry_conventions(w);
    if clip.as_ref().is_some_and(|c| c.system != system) {
        return Outcome::failed(t!(
            "Copy and paste between different date systems is not supported"
        ));
    }
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let mut updates = Vec::new();
    let mut links = Vec::new();
    let mut mapped = HashMap::new();
    let mut blocked: Vec<CellAddr> = Vec::new();
    let mut first_refusal: Option<Outcome> = None;
    for r in 0..height {
        for c in 0..width {
            let address = match CellAddr::new(anchor.row() + r, anchor.column() + c) {
                Ok(a) => a,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            let Some(sheet) = book.sheet(id) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            // A locked cell of a protected sheet keeps its content; the rest is still pasted.
            if let Err(refused) = super::review_protect::check_cell_write(book, sheet, address) {
                blocked.push(address);
                first_refusal.get_or_insert(refused);
                continue;
            }
            let mut cell = match sheet.cells.get(address).try_clone() {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            if let Some(clip) = &clip {
                let Some(source) = clip.cells.get((r * width + c) as usize) else {
                    return Outcome::failed(t!("Clipboard content is invalid"));
                };
                cell.content = CellContent::Value(source.value.clone());
                if let Some(formula) = &source.formula {
                    let expr = match gridcraft_formula::parse(formula) {
                        Ok(e) => e,
                        Err(e) => return Outcome::failed(e.to_string()),
                    };
                    let adjusted = gridcraft_formula::adjust::shift_relative(
                        expr,
                        i64::from(address.row()) - i64::from(source.address.row()),
                        i64::from(address.column()) - i64::from(source.address.column()),
                    );
                    cell.content = CellContent::Formula {
                        source: gridcraft_formula::print(&adjusted),
                        cached: source.value.clone(),
                        dirty: true,
                    };
                }
                cell.style = *mapped
                    .entry(source.style)
                    .or_insert_with(|| book.styles.intern(clip.styles.get(source.style).clone()));
                cell.attributes =
                    source
                        .hyperlink
                        .as_ref()
                        .map(|_| vietcell_model::cells::CellAttributes {
                            hyperlink: Some(
                                (u64::from(address.row()) << 16) | u64::from(address.column()),
                            ),
                            ..Default::default()
                        });
                links.push((address, source.hyperlink.clone()));
            } else {
                let field = rows
                    .get(r as usize)
                    .and_then(|row| row.get(c as usize))
                    .map_or("", String::as_str);
                let identifier = field.bytes().all(|b| b.is_ascii_digit())
                    && (field.len() > 15 || (field.len() > 1 && field.starts_with('0')));
                let as_text = book.styles.get(cell.style).num_fmt.as_str() == "@"
                    || identifier
                    || field.starts_with('=')
                    || field.starts_with('@');
                let (value, hint) = if as_text && !field.is_empty() {
                    (Value::text(field), FormatHint::General)
                } else {
                    match typed_input::resolve(field, conventions) {
                        TypedEntry::Value { value, hint } => (value, hint),
                        TypedEntry::Formula { .. } => (Value::text(field), FormatHint::General),
                    }
                };
                cell.content = CellContent::Value(value);
                let code = match hint {
                    FormatHint::Date(_) => {
                        Some(super::data_cleanup::entry_date_format(conventions, false))
                    }
                    FormatHint::Time => Some("hh:mm:ss"),
                    FormatHint::DateTime(_) => {
                        Some(super::data_cleanup::entry_date_format(conventions, true))
                    }
                    FormatHint::Percent => Some("0.00%"),
                    _ => None,
                };
                if let Some(code) = code {
                    cell.style = book
                        .styles
                        .derive(cell.style, |s| s.num_fmt = NumFmt::new(code));
                }
            }
            updates.push((address, cell));
        }
    }
    if updates.is_empty()
        && let Some(refused) = first_refusal
    {
        return refused;
    }
    let written = updates.len();
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(e) = sheet.cells.write_batch(updates) {
        return Outcome::failed(e.to_string());
    }
    for (address, link) in links {
        if let Some(url) = link {
            sheet.hyperlinks.insert(address, url);
        } else {
            sheet.hyperlinks.remove(&address);
        }
    }
    if !blocked.is_empty() {
        const LISTED: usize = 10;
        let mut cells: Vec<String> = blocked.iter().take(LISTED).map(|a| a.to_a1()).collect();
        if blocked.len() > LISTED {
            cells.push("…".to_owned());
        }
        let listed = cells.join(", ");
        return Outcome::Partial {
            done: written.to_string(),
            not_done: listed.clone(),
            warnings: vec![super::outcome::Warning::about(
                t!("Protected cells were left unchanged"),
                listed,
            )],
        };
    }
    Outcome::Done
}
/// The overlap of two ranges, or `None` when they do not meet.
fn intersection(a: RangeAddr, b: RangeAddr) -> Option<RangeAddr> {
    let top = a.top_row().max(b.top_row());
    let bottom = a.bottom_row().min(b.bottom_row());
    let left = a.left_column().max(b.left_column());
    let right = a.right_column().min(b.right_column());
    if top > bottom || left > right {
        return None;
    }
    Some(RangeAddr::new(
        CellAddr::new(top, left).ok()?,
        CellAddr::new(bottom, right).ok()?,
    ))
}

/// What one pasted cell brings, whichever clipboard it came from.
struct Item {
    value: Value,
    formula: Option<String>,
    /// Where the cell was copied from; `None` for text from another application.
    origin: Option<CellAddr>,
    style: Option<StyleId>,
    hyperlink: Option<String>,
    /// The number format a typed text entry implies, for text from another application.
    hint: Option<&'static str>,
}

/// Read one field of another application's text the way typing it would.
fn typed_field(
    field: &str,
    text_format: bool,
    conventions: EntryConventions,
) -> (Value, Option<&'static str>) {
    let identifier = field.bytes().all(|b| b.is_ascii_digit())
        && (field.len() > 15 || (field.len() > 1 && field.starts_with('0')));
    let as_text = text_format || identifier || field.starts_with('=') || field.starts_with('@');
    let (value, hint) = if as_text && !field.is_empty() {
        (Value::text(field), FormatHint::General)
    } else {
        match typed_input::resolve(field, conventions) {
            TypedEntry::Value { value, hint } => (value, hint),
            TypedEntry::Formula { .. } => (Value::text(field), FormatHint::General),
        }
    };
    let code = match hint {
        FormatHint::Date(_) => Some(super::data_cleanup::entry_date_format(conventions, false)),
        FormatHint::Time => Some("hh:mm:ss"),
        FormatHint::DateTime(_) => Some(super::data_cleanup::entry_date_format(conventions, true)),
        FormatHint::Percent => Some("0.00%"),
        _ => None,
    };
    (value, code)
}

/// The number a cell offers to an arithmetic paste: blank is zero, anything not a number is
/// `None`.
fn operand(value: &Value) -> Option<f64> {
    match value {
        Value::Blank => Some(0.0),
        Value::Number(n) => Some(*n),
        _ => None,
    }
}

/// `$A$1`, the absolute form a pasted link uses.
fn absolute(address: CellAddr) -> String {
    let a1 = address.to_a1();
    let split = a1.find(|c: char| c.is_ascii_digit()).unwrap_or(a1.len());
    let (letters, digits) = a1.split_at(split);
    format!("${letters}${digits}")
}

fn shifted(formula: &str, from: CellAddr, to: CellAddr) -> Result<String, Outcome> {
    let expr = gridcraft_formula::parse(formula).map_err(|e| Outcome::failed(e.to_string()))?;
    let adjusted = gridcraft_formula::adjust::shift_relative(
        expr,
        i64::from(to.row()) - i64::from(from.row()),
        i64::from(to.column()) - i64::from(from.column()),
    );
    Ok(gridcraft_formula::print(&adjusted))
}

/// Paste the copied cells choosing what is pasted, optionally combined with the destination,
/// transposed or skipping blanks. Text from another application has no formulas, formats,
/// widths or rules, so only its values can be pasted.
fn paste_special(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let what = p.choice("what").map_or("all", |v| v.value());
    let operation = p.choice("operation").map_or("none", |v| v.value());
    let transpose = p.logical("transpose").is_ok_and(|v| v.value());
    let skip_blanks = p.logical("skipBlanks").is_ok_and(|v| v.value());
    let text = p.text("text").map(|v| v.value()).unwrap_or_default();
    let internal = w.clipboard().cloned();
    let clip = internal
        .filter(|c| text.is_empty() || c.text.replace("\r\n", "\n") == text.replace("\r\n", "\n"));
    if clip.is_none() && text.is_empty() {
        return Outcome::failed(t!("There is nothing to paste yet; copy cells first"));
    }
    if clip.is_none() && !matches!(what, "all" | "values") {
        return Outcome::Unsupported {
            what: t!(
                "pasting anything but values from another application's text, which has no formulas, formatting, column widths or rules"
            ),
        };
    }
    let system = w.date_system().unwrap_or_default();
    let conventions = super::data_cleanup::entry_conventions(w);
    if clip.as_ref().is_some_and(|c| c.system != system) {
        return Outcome::failed(t!(
            "Copy and paste between different date systems is not supported"
        ));
    }
    let rows = if clip.is_none() {
        match vietcell_io::text::clipboard_rows(text) {
            Ok(r) => r,
            Err(e) => return Outcome::failed(e.to_string()),
        }
    } else {
        Vec::new()
    };
    let (height, width) = clip.as_ref().map_or_else(
        || {
            (
                rows.len() as u32,
                rows.iter().map(Vec::len).max().unwrap_or(1) as u32,
            )
        },
        |c| (c.height, c.width),
    );
    let (out_height, out_width) = if transpose {
        (width, height)
    } else {
        (height, width)
    };
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if selection.areas.len() > 1 {
        return Outcome::failed(t!("Select one rectangular range for clipboard operations"));
    }
    let anchor = selection
        .areas
        .first()
        .map_or(selection.active_cell, |r| r.first());
    let last_row = anchor.row().saturating_add(out_height.saturating_sub(1));
    let last_column = anchor.column().saturating_add(out_width.saturating_sub(1));
    if last_row > MAX_ROW || last_column > MAX_COLUMN {
        return Outcome::failed(t!("The pasted range exceeds the worksheet boundary"));
    }
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    if what == "columnWidths" {
        let Some(clip) = &clip else {
            return Outcome::failed(t!("There is nothing to paste yet; copy cells first"));
        };
        let Some(sheet) = book.sheet_mut(id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        for (offset, px) in clip.widths.iter().enumerate() {
            let column = anchor.column().saturating_add(offset as u32);
            if column > MAX_COLUMN {
                break;
            }
            if let Err(e) = sheet.set_col(column, *px) {
                return Outcome::failed(e.to_string());
            }
        }
        return Outcome::Done;
    }
    if what == "validation" {
        let Some(clip) = &clip else {
            return Outcome::failed(t!("There is nothing to paste yet; copy cells first"));
        };
        let Some(origin) = clip.cells.first().map(|c| c.address) else {
            return Outcome::failed(t!("Clipboard content is invalid"));
        };
        let place = |at: CellAddr| -> Option<CellAddr> {
            let (dr, dc) = (at.row() - origin.row(), at.column() - origin.column());
            let (dr, dc) = if transpose { (dc, dr) } else { (dr, dc) };
            CellAddr::new(anchor.row() + dr, anchor.column() + dc).ok()
        };
        let mut rules = Vec::new();
        for rule in &clip.validations {
            let ranges: Option<Vec<RangeAddr>> = rule
                .ranges
                .iter()
                .map(|r| Some(RangeAddr::new(place(r.first())?, place(r.second())?)))
                .collect();
            let Some(ranges) = ranges else {
                return Outcome::failed(t!("The pasted range exceeds the worksheet boundary"));
            };
            rules.push(vietcell_model::validation::Validation {
                ranges,
                ..rule.clone()
            });
        }
        let Ok(destination) =
            CellAddr::new(last_row, last_column).map(|corner| RangeAddr::new(anchor, corner))
        else {
            return Outcome::failed(t!("The pasted range exceeds the worksheet boundary"));
        };
        let Some(sheet) = book.sheet_mut(id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        // Rules wholly inside the destination are replaced, as a pasted rule replaces the rule
        // that was there.
        for rule in &mut sheet.validations {
            rule.ranges
                .retain(|r| !(destination.contains(r.first()) && destination.contains(r.second())));
        }
        sheet.validations.retain(|rule| !rule.ranges.is_empty());
        sheet.validations.extend(rules);
        return Outcome::Done;
    }

    let mut updates = Vec::new();
    let mut links = Vec::new();
    let mut mapped = HashMap::new();
    for r in 0..out_height {
        for c in 0..out_width {
            let (sr, sc) = if transpose { (c, r) } else { (r, c) };
            let address = match CellAddr::new(anchor.row() + r, anchor.column() + c) {
                Ok(a) => a,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            let Some(sheet) = book.sheet(id) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            let mut cell = match sheet.cells.get(address).try_clone() {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            let item = if let Some(clip) = &clip {
                let Some(source) = clip.cells.get((sr * width + sc) as usize) else {
                    return Outcome::failed(t!("Clipboard content is invalid"));
                };
                Item {
                    value: source.value.clone(),
                    formula: source.formula.clone(),
                    origin: Some(source.address),
                    style: Some(source.style),
                    hyperlink: source.hyperlink.clone(),
                    hint: None,
                }
            } else {
                let field = rows
                    .get(sr as usize)
                    .and_then(|row| row.get(sc as usize))
                    .map_or("", String::as_str);
                let text_format = book.styles.get(cell.style).num_fmt.as_str() == "@";
                let (value, hint) = typed_field(field, text_format, conventions);
                Item {
                    value,
                    formula: None,
                    origin: None,
                    style: None,
                    hyperlink: None,
                    hint,
                }
            };
            if skip_blanks && matches!(item.value, Value::Blank) && item.formula.is_none() {
                continue;
            }
            let source_style = || -> Option<Style> {
                let clip = clip.as_ref()?;
                item.style.map(|s| clip.styles.get(s).clone())
            };
            // The content: what the variant carries.
            let content = match what {
                "formats" | "numberFormats" => None,
                "link" => {
                    let (Some(clip), Some(origin)) = (&clip, item.origin) else {
                        return Outcome::failed(t!(
                            "There is nothing to paste yet; copy cells first"
                        ));
                    };
                    Some(CellContent::Formula {
                        source: format!(
                            "'{}'!{}",
                            clip.sheet.replace('\'', "''"),
                            absolute(origin)
                        ),
                        cached: item.value.clone(),
                        dirty: true,
                    })
                }
                "values" => Some(CellContent::Value(item.value.clone())),
                _ => Some(match (&item.formula, item.origin) {
                    (Some(formula), Some(origin)) => match shifted(formula, origin, address) {
                        Ok(source) => CellContent::Formula {
                            source,
                            cached: item.value.clone(),
                            dirty: true,
                        },
                        Err(e) => return e,
                    },
                    _ => CellContent::Value(item.value.clone()),
                }),
            };
            let content = match (content, operation) {
                (Some(content), "add" | "subtract" | "multiply" | "divide") => {
                    let destination = cell.cached_value().clone();
                    match (operand(&destination), operand(&item.value)) {
                        // Text under the paste stays as it was.
                        (None, _) => None,
                        // Text in the paste is pasted as it is.
                        (_, None) => Some(content),
                        (Some(d), Some(s)) => Some(CellContent::Value(match operation {
                            "add" => Value::Number(d + s),
                            "subtract" => Value::Number(d - s),
                            "multiply" => Value::Number(d * s),
                            _ if s == 0.0 => {
                                Value::Error(vietcell_core::value::CellError::DivisionByZero)
                            }
                            _ => Value::Number(d / s),
                        })),
                    }
                }
                (content, _) => content,
            };
            if let Some(content) = content {
                cell.content = content;
            }
            // The style: what the variant carries.
            match what {
                "all" | "formats" => {
                    if let Some(style) = source_style() {
                        let key = item.style;
                        cell.style = *mapped
                            .entry(key)
                            .or_insert_with(|| book.styles.intern(style));
                    }
                }
                "allExceptBorders" => {
                    if let Some(mut style) = source_style() {
                        style.borders = book.styles.get(cell.style).borders;
                        cell.style = book.styles.intern(style);
                    }
                }
                "numberFormats" => {
                    if let Some(style) = source_style() {
                        cell.style = book
                            .styles
                            .derive(cell.style, |s| s.num_fmt = style.num_fmt.clone());
                    }
                }
                _ => {}
            }
            if let Some(code) = item.hint {
                cell.style = book
                    .styles
                    .derive(cell.style, |s| s.num_fmt = NumFmt::new(code));
            }
            if matches!(what, "all" | "allExceptBorders") && clip.is_some() {
                cell.attributes =
                    item.hyperlink
                        .as_ref()
                        .map(|_| vietcell_model::cells::CellAttributes {
                            hyperlink: Some(
                                (u64::from(address.row()) << 16) | u64::from(address.column()),
                            ),
                            ..Default::default()
                        });
                links.push((address, item.hyperlink.clone()));
            }
            updates.push((address, cell));
        }
    }
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(e) = sheet.cells.write_batch(updates) {
        return Outcome::failed(e.to_string());
    }
    for (address, link) in links {
        if let Some(url) = link {
            sheet.hyperlinks.insert(address, url);
        } else {
            sheet.hyperlinks.remove(&address);
        }
    }
    Outcome::Done
}
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    const PASTE: &[ParamSpec] = &[
        ParamSpec::optional("text", ParamKind::Text, t!("Clipboard text"), ""),
        ParamSpec::optional(
            "useInternal",
            ParamKind::Logical,
            t!("Use copied VietCell cells"),
            "false",
        ),
    ];
    const PASTE_SPECIAL: &[ParamSpec] = &[
        ParamSpec::choice(
            "what",
            t!("Paste"),
            &[
                "all",
                "values",
                "formulas",
                "formats",
                "numberFormats",
                "validation",
                "columnWidths",
                "allExceptBorders",
                "link",
            ],
            Some("all"),
        ),
        ParamSpec::choice(
            "operation",
            t!("Operation"),
            &["none", "add", "subtract", "multiply", "divide"],
            Some("none"),
        ),
        ParamSpec::optional("transpose", ParamKind::Logical, t!("Transpose"), "false"),
        ParamSpec::optional("skipBlanks", ParamKind::Logical, t!("Skip blanks"), "false"),
        ParamSpec::optional("text", ParamKind::Text, t!("Clipboard text"), ""),
    ];
    for (id, label, params, undo, run) in [
        (
            "edit.copy",
            t!("Copy"),
            &[][..],
            Undo::ViewOnly,
            copy as spec::RunFn,
        ),
        ("edit.cut", t!("Cut"), &[][..], Undo::Undoable, cut),
        ("edit.paste", t!("Paste"), PASTE, Undo::Undoable, paste),
        (
            "edit.pasteSpecial",
            t!("Paste Special"),
            PASTE_SPECIAL,
            Undo::Undoable,
            paste_special,
        ),
    ] {
        registry.register(CommandSpec {
            id: CommandId::new(id).map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label,
            description: label,
            menu: None,
            shortcut: None,
            params,
            enabled: spec::needs_selection,
            undo,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
