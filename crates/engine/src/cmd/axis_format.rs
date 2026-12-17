//! Exact row/column formatting through the same command path as other workbook edits.
use super::*;
use vietcell_core::{
    addr::RangeAddr,
    coerce::{self, NumericConventions},
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    lines::{Hidden, MAX_ROW_HEIGHT},
};

pub const MAX_FORMATTED_LINES: u64 = 100_000;
pub const MIN_LINE_SIZE: f32 = 1.0;
/// Largest whole-pixel width whose XLSX encoding stays within the 255-character field limit.
pub const MAX_COLUMN_SIZE: f32 = 1785.0;
const PARAMS: &[ParamSpec] = &[
    ParamSpec::optional(
        "range",
        ParamKind::Text,
        t!("Ranges to format; empty uses the selection"),
        "",
    ),
    ParamSpec::optional(
        "size",
        ParamKind::Text,
        t!("Size in pixels at 96 dpi; empty keeps existing sizes"),
        "",
    ),
    ParamSpec::optional(
        "resetSize",
        ParamKind::Logical,
        t!("Restore automatic or default sizes"),
        "false",
    ),
    ParamSpec::choice(
        "visibility",
        t!("Row or column visibility"),
        &["keep", "hidden", "visible"],
        Some("keep"),
    ),
    ParamSpec::optional(
        "autofit",
        ParamKind::Logical,
        t!("Fit each row or column to its content"),
        "false",
    ),
    ParamSpec::optional(
        "fitted",
        ParamKind::Text,
        t!("Content sizes measured by the interface, as line=pixels pairs; empty estimates them"),
        "",
    ),
];

/// The cell padding on each side, in pixels: 2 points at 96 dpi, as the grid draws it.
const PADDING: f32 = 2.0 / 0.75;

/// `line=pixels` pairs, separated by `;` or `,`, with `.` as the decimal point whatever the
/// locale, since an interface writes them for a machine to read.
fn parse_fitted(text: &str) -> Result<std::collections::HashMap<u32, f32>, Outcome> {
    let mut sizes = std::collections::HashMap::new();
    for pair in text
        .split([';', ','])
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        let parsed = pair.split_once('=').and_then(|(line, px)| {
            let line = line.trim().parse::<u32>().ok()?;
            let px = px.trim().parse::<f32>().ok()?;
            (line >= 1 && px.is_finite() && px > 0.0).then_some((line, px))
        });
        match parsed {
            Some((line, px)) => {
                sizes.insert(line, px);
            }
            None => {
                return Err(Outcome::failed_with(
                    t!("Invalid measured size: {detail}"),
                    [("detail", pair.to_owned())],
                ));
            }
        }
    }
    Ok(sizes)
}

/// An estimate of the size each of `lines` needs, from its cells' text, for callers that cannot
/// measure rendered text (the command line, automation). Lines that hold nothing to show are
/// absent. One pass over the stored cells, whatever the number of lines.
fn estimates(
    sheet: &vietcell_model::sheet::Sheet,
    book: &Workbook,
    lines: &std::collections::HashSet<u32>,
    rows: bool,
    conventions: Option<&vietcell_model::display::Borrowed<'_>>,
    system: vietcell_core::serial::DateSystem,
) -> std::collections::HashMap<u32, f32> {
    let mut best = std::collections::HashMap::new();
    if lines.is_empty() {
        return best;
    }
    for (at, cell) in sheet.cells.iter() {
        let line = if rows { at.row() } else { at.column() };
        if !lines.contains(&line) || matches!(cell.cached_value(), Value::Blank) {
            continue;
        }
        let style = book.styles.get(cell.style);
        let text = match conventions {
            Some(c) => vietcell_model::display::value(
                cell.cached_value(),
                style.num_fmt.as_str(),
                system,
                &c.conventions(),
            ),
            None => vietcell_model::display::plain(cell.cached_value()),
        };
        let font = style.font.size / 0.75;
        let size = if rows {
            let column = sheet.lines.col_width(at.column());
            let per_line = ((column - 2.0 * PADDING).max(font) / (font * 0.6)).max(1.0);
            let lines: f32 = text
                .split('\n')
                .map(|l| {
                    if style.align.wrap {
                        (l.chars().count() as f32 / per_line).ceil().max(1.0)
                    } else {
                        1.0
                    }
                })
                .sum();
            lines * font * 1.3 + 2.0 * PADDING
        } else {
            let longest = text
                .split('\n')
                .map(|l| l.chars().count())
                .max()
                .unwrap_or(0);
            longest as f32 * font * 0.6 + 2.0 * PADDING
        };
        let slot = best.entry(line).or_insert(0.0_f32);
        *slot = slot.max(size);
    }
    best
}
fn format(w: &mut dyn Workspace, p: &ValidatedParams, rows: bool) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let range_text = p.text("range").map_or("", |v| v.value());
    let mut areas = Vec::new();
    if range_text.trim().is_empty() {
        areas = selection.areas.clone();
    } else {
        if range_text.len() > 32767 {
            return Outcome::failed(t!(
                "Enter at most 1024 formatting ranges within 32767 characters"
            ));
        }
        for (index, piece) in range_text.split(',').enumerate() {
            if index >= 1024 {
                return Outcome::failed(t!(
                    "Enter at most 1024 formatting ranges within 32767 characters"
                ));
            }
            match piece.trim().parse::<RangeAddr>() {
                Ok(area) => areas.push(area),
                Err(error) => {
                    return Outcome::failed_with(
                        t!("Invalid formatting range: {detail}"),
                        [("detail", error.to_string())],
                    );
                }
            }
        }
    }
    if areas.len() > 1024 {
        return Outcome::failed(t!(
            "Enter at most 1024 formatting ranges within 32767 characters"
        ));
    }
    if areas.is_empty() {
        areas.push(RangeAddr::new(selection.active_cell, selection.active_cell));
    }
    let mut intervals: Vec<_> = areas
        .iter()
        .map(|a| {
            if rows {
                (a.top_row(), a.bottom_row())
            } else {
                (a.left_column(), a.right_column())
            }
        })
        .collect();
    intervals.sort_unstable();
    let mut merged: Vec<(u32, u32)> = Vec::new();
    for (start, end) in intervals {
        if let Some(last) = merged.last_mut()
            && start <= last.1.saturating_add(1)
        {
            last.1 = last.1.max(end);
        } else {
            merged.push((start, end));
        }
    }
    let count: u64 = merged
        .iter()
        .map(|(start, end)| u64::from(end - start) + 1)
        .sum();
    if count > MAX_FORMATTED_LINES {
        return Outcome::failed_with(
            t!("Formatting is limited to {limit} rows or columns per command"),
            [("limit", MAX_FORMATTED_LINES.to_string())],
        );
    }
    let size_text = p.text("size").map_or("", |v| v.value()).trim();
    let limit = if rows {
        MAX_ROW_HEIGHT
    } else {
        MAX_COLUMN_SIZE
    };
    let size = if size_text.is_empty() {
        None
    } else {
        let conventions =
            w.locale()
                .map_or(NumericConventions::COMMA_DECIMAL, |l| NumericConventions {
                    decimal: l.locale.decimal_separator,
                    group: l.locale.grouping_separator,
                });
        let value = if size_text.len() <= 64 {
            coerce::to_number(&Value::text(size_text), conventions).ok()
        } else {
            None
        };
        match value {
            Some(n)
                if n.is_finite()
                    && (n == 0.0 || (f64::from(MIN_LINE_SIZE)..=f64::from(limit)).contains(&n)) =>
            {
                Some(n as f32)
            }
            _ => {
                return Outcome::failed_with(
                    t!(
                        "Use zero to hide, or a size from 1 to {limit} pixels in the spreadsheet locale"
                    ),
                    [("limit", limit.to_string())],
                );
            }
        }
    };
    let reset = p.logical("resetSize").is_ok_and(|v| v.value());
    let autofit = p.logical("autofit").is_ok_and(|v| v.value());
    let fitted = match parse_fitted(p.text("fitted").map_or("", |v| v.value())) {
        Ok(fitted) => fitted,
        Err(outcome) => return outcome,
    };
    if autofit && (size.is_some() || reset) {
        return Outcome::failed(t!(
            "Choose a size, restore the default or fit to content, not more than one"
        ));
    }
    let visibility = p.choice("visibility").map_or("keep", |v| v.value());
    if reset && size.is_some() {
        return Outcome::failed(t!("Choose a new size or restore the default, not both"));
    }
    if size == Some(0.0) && visibility == "visible" {
        return Outcome::failed(t!(
            "A zero-sized line cannot also be shown; enter a positive size or restore its default"
        ));
    }
    if size.is_none() && !reset && !autofit && visibility == "keep" {
        return Outcome::failed(t!("Choose a size or visibility change before applying"));
    }
    let mut warnings = Vec::new();
    let size = size.map(|value| {
        if rows { return value; }
        let rounded = value.round();
        if rounded != value {
            warnings.push(outcome::Warning::about(
                t!("Column widths use whole pixels; the requested width was rounded for XLSX compatibility"),
                format!("{size_text} -> {rounded}"),
            ));
        }
        rounded
    });
    let locale = w.locale().map(|l| l.locale.clone());
    let system = w.date_system().unwrap_or_default();
    let Some(book) = w
        .command_content_mut()
        .and_then(|b| b.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let fits: Vec<(u32, Option<f32>)> = if autofit {
        let Some(sheet) = book.sheet(id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        let borrowed = locale.as_ref().map(vietcell_model::display::Borrowed::new);
        let all: Vec<u32> = merged
            .iter()
            .flat_map(|(start, end)| *start..=*end)
            .collect();
        // Lines the interface measured are taken as measured; an absent one held nothing it
        // could measure. Only a command with no measurements at all estimates.
        let estimated = if fitted.is_empty() {
            let wanted = all.iter().copied().collect();
            estimates(sheet, book, &wanted, rows, borrowed.as_ref(), system)
        } else {
            std::collections::HashMap::new()
        };
        all.into_iter()
            .map(|line| {
                let measured = fitted.get(&line).or_else(|| estimated.get(&line)).copied();
                (
                    line,
                    measured.map(|px| px.ceil().clamp(MIN_LINE_SIZE, limit)),
                )
            })
            .collect()
    } else {
        Vec::new()
    };
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let axis = if rows {
        &mut sheet.lines.rows
    } else {
        &mut sheet.lines.cols
    };
    for (index, fit) in fits {
        match fit {
            Some(px) => {
                if let Err(error) = axis.set_size(index, px, limit) {
                    return Outcome::failed(error.to_string());
                }
            }
            // Nothing to fit: back to the standard size.
            None => axis.clear_size(index),
        }
    }
    for (start, end) in merged {
        for index in start..=end {
            if reset {
                axis.clear_size(index);
            }
            if let Some(size) = size {
                if size == 0.0 {
                    axis.hide(index, Hidden::ByHand);
                } else if let Err(error) = axis.set_size(index, size, limit) {
                    return Outcome::failed(error.to_string());
                }
            }
            match visibility {
                "hidden" => axis.hide(index, Hidden::ByHand),
                "visible" => {
                    if axis.get(index).size == Some(0.0) {
                        axis.clear_size(index);
                    }
                    axis.show(index);
                }
                _ => {}
            }
        }
    }
    Outcome::DoneWithContext {
        message: if rows {
            t!("Formatted {count} rows")
        } else {
            t!("Formatted {count} columns")
        },
        arguments: vec![("count", count.to_string())],
        warnings,
    }
}
fn rows(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    format(w, p, true)
}
fn columns(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    format(w, p, false)
}
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    for (id, label, run) in [
        ("row.format", t!("Format rows"), rows as spec::RunFn),
        (
            "column.format",
            t!("Format columns"),
            columns as spec::RunFn,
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
            params: PARAMS,
            enabled: spec::needs_document,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
