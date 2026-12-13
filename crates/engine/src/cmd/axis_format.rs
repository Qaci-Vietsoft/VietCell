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
];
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
    let visibility = p.choice("visibility").map_or("keep", |v| v.value());
    if reset && size.is_some() {
        return Outcome::failed(t!("Choose a new size or restore the default, not both"));
    }
    if size == Some(0.0) && visibility == "visible" {
        return Outcome::failed(t!(
            "A zero-sized line cannot also be shown; enter a positive size or restore its default"
        ));
    }
    if size.is_none() && !reset && visibility == "keep" {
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
    let Some(book) = w
        .command_content_mut()
        .and_then(|b| b.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let axis = if rows {
        &mut sheet.lines.rows
    } else {
        &mut sheet.lines.cols
    };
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
