//! View commands: freeze panes, split, gridlines, headings, and zoom (`10%..=400%`),
//! adapted from GridCraft (`4e8fe95d`) under MIT.
use super::*;
use vietcell_i18n::t;
use vietcell_model::{Workbook, sheet::panes::FreezePoint};

const TOGGLE_PARAMS: &[ParamSpec] = &[ParamSpec::optional(
    "on",
    ParamKind::Text,
    t!("Whether to show"),
    "",
)];

const ZOOM_PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "zoom",
    ParamKind::Number,
    t!("Zoom percentage (10 to 400)"),
)];

const THEME_PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "name",
    ParamKind::Text,
    t!("Theme name"),
)];

fn apply_theme(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let name = match p.text("name") {
        Ok(t) => t.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let palette: [u32; 12] = match name.to_ascii_lowercase().as_str() {
        "vietcell" => [
            0xFFFFFF, 0x1D1D1F, 0xF5F5F7, 0x44546A, 0x08774D, 0x4338CA, 0xD97706, 0x0EA5E9,
            0x10B981, 0xF59E0B, 0x4338CA, 0x6D28D9,
        ],
        "emerald" => [
            0xFFFFFF, 0x0F172A, 0xECFDF5, 0x334155, 0x059669, 0x0D9488, 0x84CC16, 0x0284C7,
            0x10B981, 0xF59E0B, 0x059669, 0x047857,
        ],
        "slate" => [
            0xFFFFFF, 0x0F172A, 0xF1F5F9, 0x334155, 0x475569, 0x64748B, 0x0EA5E9, 0x6366F1,
            0x14B8A6, 0xF43F5E, 0x2563EB, 0x4F46E5,
        ],
        "warm" => [
            0xFFFFFF, 0x292524, 0xFEF7EE, 0x57534E, 0xD97706, 0xEA580C, 0xDC2626, 0xCA8A04,
            0x65A30D, 0x0D9488, 0xB45309, 0x9A3412,
        ],
        _ => [
            0xFFFFFF, 0x000000, 0xE7E6E6, 0x44546A, 0x4472C4, 0xED7D31, 0xA5A5A5, 0xFFC000,
            0x5B9BD5, 0x70AD47, 0x0563C1, 0x954F72,
        ],
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    book.theme.name = name.clone();
    book.theme.colors = palette;
    Outcome::done_with_text(format!("Đã áp dụng chủ đề: {name}"), Vec::new())
}

fn set_freeze(w: &mut dyn Workspace, mode: &str) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    sheet.freeze = match mode {
        "top_row" => Some(FreezePoint {
            frozen_rows: 1,
            frozen_cols: 0,
        }),
        "first_col" => Some(FreezePoint {
            frozen_rows: 0,
            frozen_cols: 1,
        }),
        "unfreeze" => None,
        "split" | "panes" => {
            if sheet.freeze.is_some() {
                None
            } else {
                let rows = selection.active_cell.row().saturating_sub(1);
                let cols = selection.active_cell.column().saturating_sub(1);
                if rows == 0 && cols == 0 {
                    Some(FreezePoint {
                        frozen_rows: 1,
                        frozen_cols: 0,
                    })
                } else {
                    Some(FreezePoint {
                        frozen_rows: rows,
                        frozen_cols: cols,
                    })
                }
            }
        }
        _ => None,
    };
    Outcome::Done
}

fn toggle_flag(w: &mut dyn Workspace, p: &ValidatedParams, gridlines: bool) -> Outcome {
    let explicit = p
        .text("on")
        .ok()
        .map(|v| v.value().trim())
        .filter(|s| !s.is_empty())
        .and_then(|s| match s.to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" => Some(false),
            _ => None,
        });
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if gridlines {
        sheet.show_gridlines = explicit.unwrap_or(!sheet.show_gridlines);
    } else {
        sheet.show_headings = explicit.unwrap_or(!sheet.show_headings);
    }
    Outcome::Done
}

fn set_zoom(w: &mut dyn Workspace, percent: f64) -> Outcome {
    if !percent.is_finite() || !(10.0..=400.0).contains(&percent) {
        return Outcome::failed(t!("Zoom must be between 10% and 400%"));
    }
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    sheet.view_zoom = percent.round() as u16;
    Outcome::Done
}

fn zoom(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let percent = match p.number("zoom") {
        Ok(v) => v.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    set_zoom(w, percent)
}

pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (&'static str, &'static str, &'static [ParamSpec], spec::RunFn);
    let entries: [Entry; 10] = [
        (
            "view.freezeTopRow",
            t!("Freeze top row"),
            &[],
            |w, _| set_freeze(w, "top_row"),
        ),
        (
            "view.freezeFirstColumn",
            t!("Freeze first column"),
            &[],
            |w, _| set_freeze(w, "first_col"),
        ),
        (
            "view.freezePanes",
            t!("Freeze panes"),
            &[],
            |w, _| set_freeze(w, "panes"),
        ),
        (
            "view.unfreezePanes",
            t!("Unfreeze panes"),
            &[],
            |w, _| set_freeze(w, "unfreeze"),
        ),
        (
            "view.split",
            t!("Split"),
            &[],
            |w, _| set_freeze(w, "split"),
        ),
        (
            "view.gridlines",
            t!("Gridlines"),
            TOGGLE_PARAMS,
            |w, p| toggle_flag(w, p, true),
        ),
        (
            "view.headings",
            t!("Headings"),
            TOGGLE_PARAMS,
            |w, p| toggle_flag(w, p, false),
        ),
        ("view.zoom", t!("Zoom"), ZOOM_PARAMS, zoom),
        (
            "view.zoom100",
            t!("Zoom 100%"),
            &[],
            |w, _| set_zoom(w, 100.0),
        ),
        (
            "pageLayout.theme",
            t!("Themes"),
            THEME_PARAMS,
            apply_theme,
        ),
    ];
    for (id, label, params, run) in entries {
        registry.register(CommandSpec {
            id: CommandId::new(id).map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label,
            description: label,
            menu: None,
            shortcut: None,
            params,
            enabled: spec::needs_document,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
