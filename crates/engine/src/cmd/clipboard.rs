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
    for r in 0..height {
        for c in 0..width {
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
                    match typed_input::resolve(
                        field,
                        EntryConventions {
                            date_system: system,
                            ..EntryConventions::VIETNAMESE
                        },
                    ) {
                        TypedEntry::Value { value, hint } => (value, hint),
                        TypedEntry::Formula { .. } => (Value::text(field), FormatHint::General),
                    }
                };
                cell.content = CellContent::Value(value);
                let code = match hint {
                    FormatHint::Date(_) => Some("dd/mm/yyyy"),
                    FormatHint::Time => Some("hh:mm:ss"),
                    FormatHint::DateTime(_) => Some("dd/mm/yyyy hh:mm:ss"),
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
