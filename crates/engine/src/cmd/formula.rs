//! Formula entry and calculation controls use the same cell-edit transaction.
use super::*;
use vietcell_core::{
    addr::{CellAddr, MAX_ROW},
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{Workbook, cells::CellContent};
fn enter(w: &mut dyn Workspace, cell: CellAddr, text: String) -> Outcome {
    let values = ParamValues::new()
        .with("cell", ParamValue::Cell(cell))
        .with("text", ParamValue::Text(text));
    match values.validate(workbook::EDIT_PARAMS) {
        Ok(params) => workbook::set(w, &params),
        Err(e) => Outcome::failed(e.to_string()),
    }
}
fn insert(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(cell) = w.selection().map(|s| s.active_cell) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let text = p.text("formula").map(|v| v.value()).unwrap_or_default();
    enter(w, cell, format!("={}", text.trim_start_matches('=')))
}
fn auto_sum(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if selection.areas.len() > 1 {
        return Outcome::failed(t!("Select one rectangular range for AutoSum"));
    }
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let (target, start, end) = if let Some(range) = selection
        .areas
        .first()
        .filter(|r| r.row_count() > 1 || r.column_count() > 1)
    {
        if range.bottom_row() == MAX_ROW {
            return Outcome::failed(t!("AutoSum has no room below the selection"));
        }
        let target = match CellAddr::new(range.bottom_row() + 1, range.left_column()) {
            Ok(c) => c,
            Err(e) => return Outcome::failed(e.to_string()),
        };
        (target, range.first(), range.second())
    } else {
        let target = selection.active_cell;
        let mut top = target.row();
        while top > 1 && target.row() - top < 100_000 {
            let Ok(above) = CellAddr::new(top - 1, target.column()) else {
                break;
            };
            if !matches!(sheet.cells.get(above).cached_value(), Value::Number(_)) {
                break;
            }
            top -= 1;
        }
        if top != target.row() {
            let start = match CellAddr::new(top, target.column()) {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            let end = match CellAddr::new(target.row() - 1, target.column()) {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            (target, start, end)
        } else {
            // No numeric run above: fall back to the numeric run immediately to the left, the
            // same order Excel tries AutoSum's two directions in.
            let mut left = target.column();
            while left > 1 && target.column() - left < 16_000 {
                let Ok(before) = CellAddr::new(target.row(), left - 1) else {
                    break;
                };
                if !matches!(sheet.cells.get(before).cached_value(), Value::Number(_)) {
                    break;
                }
                left -= 1;
            }
            if left == target.column() {
                return Outcome::failed(t!(
                    "Enter numbers above or to the left of the AutoSum cell, or select a range"
                ));
            }
            let start = match CellAddr::new(target.row(), left) {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            let end = match CellAddr::new(target.row(), target.column() - 1) {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            (target, start, end)
        }
    };
    if !matches!(
        sheet.cells.get(target).content,
        CellContent::Value(Value::Blank)
    ) {
        return Outcome::failed(t!("AutoSum destination must be empty"));
    }
    let result = enter(w, target, format!("=SUM({start}:{end})"));
    if result.is_complete()
        && let Err(e) =
            w.command_set_selection(crate::session::Selection::new(selection.sheet, target))
    {
        return Outcome::failed(e);
    }
    result
}
fn recalculate(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let system = w.date_system().unwrap_or_default();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let before = book.clone();
    match crate::calculation::recalculate(&before, book, system, true) {
        Ok(warnings) => Outcome::done_with(warnings),
        Err(e) => Outcome::failed(e),
    }
}
fn mode(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let manual = p.choice("mode").is_ok_and(|m| m.value() == "manual");
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    book.manual_calculation = manual;
    Outcome::Done
}
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    const MODE: &[ParamSpec] = &[ParamSpec::choice(
        "mode",
        t!("Calculation mode"),
        &["automatic", "manual"],
        None,
    )];
    const INPUT: &[ParamSpec] = &[ParamSpec::required(
        "formula",
        ParamKind::Text,
        t!("Formula using the current locale"),
    )];
    for (id, label, params, run) in [
        (
            "formula.calculationMode",
            t!("Calculation mode"),
            MODE,
            mode as spec::RunFn,
        ),
        (
            "home.autoSum",
            t!("Auto sum"),
            &[][..],
            auto_sum as spec::RunFn,
        ),
        (
            "formula.insertFunction",
            t!("Insert function"),
            INPUT,
            insert,
        ),
        (
            "formula.recalculate",
            t!("Recalculate workbook"),
            &[][..],
            recalculate,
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
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
