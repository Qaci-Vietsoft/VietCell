//! row.insert, row.delete, column.insert, column.delete — whole-row/column structural edits.
//!
//! Each command shifts cell data, axis metadata (sizes/visibility), hyperlinks, notes,
//! and rewrites formula references across the workbook using `gridcraft_formula::adjust`.
use super::*;
use gridcraft_formula::adjust::{Axis as FormulaAxis, Edit as FormulaEdit, adjust_if_changed};
use std::collections::BTreeMap;
use vietcell_core::addr::{CellAddr, MAX_COLUMN, MAX_ROW};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::{CellContent, shift_cells_down, shift_cells_left, shift_cells_right, shift_cells_up},
};

/// The first cell, in row-then-column order, that holds content an insert would push past the
/// grid's edge: a value or formula, a note, a comment thread or a hyperlink in `band`.
/// Formatting alone does not count, and spilled results are recomputed rather than moved.
pub(crate) fn content_pushed_off(
    sheet: &vietcell_model::sheet::Sheet,
    band: impl Fn(CellAddr) -> bool,
) -> Option<CellAddr> {
    let cells = sheet.cells.iter().filter_map(|(at, cell)| {
        let content = match &cell.content {
            CellContent::Value(v) => !matches!(v, vietcell_core::value::Value::Blank),
            CellContent::Formula { .. } => true,
            CellContent::Spill { .. } => false,
        };
        content.then_some(at)
    });
    cells
        .chain(sheet.notes.keys().copied())
        .chain(sheet.threads.keys().copied())
        .chain(sheet.hyperlinks.keys().copied())
        .filter(|at| band(*at))
        .min_by_key(|at| (at.row(), at.column()))
}

/// The refusal an insert gives when it would push `cell` off the worksheet.
pub(crate) fn pushed_off_refusal(cell: CellAddr) -> Outcome {
    Outcome::failed_with(
        t!(
            "Cannot insert: cell {cell} holds data that would be pushed off the worksheet. Clear or move that data first."
        ),
        [("cell", cell.to_string())],
    )
}

/// Rewrite all formula references across every sheet in `book` after a structural edit on `target_sheet`.
pub(super) fn rewrite_formulas(
    book: &mut Workbook,
    target_sheet: &str,
    edit: &FormulaEdit,
) -> Result<(), String> {
    let sheet_ids: Vec<_> = book
        .sheets()
        .iter()
        .map(|s| (s.id(), s.name().to_owned()))
        .collect();
    for (sid, host_name) in sheet_ids {
        let Some(sheet) = book.sheet_mut(sid) else {
            continue;
        };
        let updates: Vec<(CellAddr, String)> = sheet
            .cells
            .iter()
            .filter_map(|(addr, cell)| {
                if let CellContent::Formula { source, .. } = &cell.content
                    && let Ok(expr) = gridcraft_formula::parse(source)
                    && let Some(updated) = adjust_if_changed(&expr, &host_name, target_sheet, edit)
                {
                    return Some((addr, gridcraft_formula::print(&updated)));
                }
                None
            })
            .collect();
        for (addr, new_source) in updates {
            let mut updated = sheet
                .cells
                .get(addr)
                .try_clone()
                .map_err(|e| e.to_string())?;
            if let CellContent::Formula { cached, .. } = updated.content {
                updated.content = CellContent::Formula {
                    source: new_source,
                    cached,
                    dirty: true,
                };
            }
            sheet.cells.set(addr, updated).map_err(|e| e.to_string())?;
        }
    }
    // Defined names follow the same rules as cell formulas (`calc/reference-adjustment`). A
    // sheet-scoped name reads unqualified references on its own sheet; a workbook name always
    // names its sheet, so its host matches nothing.
    let hosts: Vec<_> = book
        .sheets()
        .iter()
        .map(|s| (s.id(), s.name().to_owned()))
        .collect();
    for name in &mut book.names {
        let host = name
            .scope
            .and_then(|id| hosts.iter().find(|(sid, _)| *sid == id))
            .map_or("", |(_, n)| n.as_str());
        let (prefix, body) = match name.formula.strip_prefix('=') {
            Some(rest) => ("=", rest),
            None => ("", name.formula.as_str()),
        };
        if let Ok(expr) = gridcraft_formula::parse_name(body)
            && let Some(updated) = adjust_if_changed(&expr, host, target_sheet, edit)
        {
            name.formula = format!("{prefix}{}", gridcraft_formula::print(&updated));
        }
    }
    Ok(())
}

const PARAMS: &[ParamSpec] = &[
    ParamSpec::required("at", ParamKind::Text, t!("Row number or column letter")),
    ParamSpec::optional("count", ParamKind::Text, t!("Count"), "1"),
];

/// Parse a positive integer `count` from the "count" param.
fn parse_count(p: &ValidatedParams) -> Result<u32, Outcome> {
    let text = p
        .text("count")
        .map_err(|e| Outcome::failed(e.to_string()))?
        .value();
    let n: u32 = text
        .trim()
        .parse()
        .ok()
        .filter(|&v: &u32| (1..=1_048_576).contains(&v))
        .ok_or_else(|| Outcome::failed(t!("Count must be a whole number from 1 to 1048576")))?;
    Ok(n)
}

/// Parse `at` as a row number (1-based).
fn parse_row(p: &ValidatedParams) -> Result<u32, Outcome> {
    let text = p
        .text("at")
        .map_err(|e| Outcome::failed(e.to_string()))?
        .value();
    let row: u32 = text
        .trim()
        .parse()
        .ok()
        .filter(|&v: &u32| (1..=MAX_ROW).contains(&v))
        .ok_or_else(|| {
            Outcome::failed(t!("Row number must be a whole number from 1 to 1048576"))
        })?;
    Ok(row)
}

/// Parse `at` as a column number, accepting a column letter like "A" or a number like "1".
fn parse_col(p: &ValidatedParams) -> Result<u32, Outcome> {
    let text = p
        .text("at")
        .map_err(|e| Outcome::failed(e.to_string()))?
        .value()
        .trim()
        .to_owned();
    // Try as a plain number first.
    if let Ok(n) = text.parse::<u32>() {
        if (1..=MAX_COLUMN).contains(&n) {
            return Ok(n);
        }
        return Err(Outcome::failed(t!("Column letter must be A to XFD")));
    }
    // Try as a column letter by parsing "<letters>1".
    let probe = format!("{text}1");
    probe
        .parse::<CellAddr>()
        .map(|a| a.column())
        .map_err(|_| Outcome::failed(t!("Column letter must be A to XFD")))
}

fn row_insert(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let start_row = match parse_row(p) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let count = match parse_count(p) {
        Ok(c) => c,
        Err(o) => return o,
    };

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Some(sheet) = book.sheet(id)
        && let Err(outcome) = super::review_protect::check_structure_op(book, sheet, "insertRows")
    {
        return outcome;
    }
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    // Refuse rather than drop content that the shift would push past the last row.
    let first_lost = MAX_ROW
        .saturating_sub(count)
        .saturating_add(1)
        .max(start_row);
    if let Some(cell) = content_pushed_off(sheet, |at| at.row() >= first_lost) {
        return pushed_off_refusal(cell);
    }

    // Check for array formula intersection.
    if let (Ok(tl), Ok(br)) = (
        CellAddr::new(start_row, 1),
        CellAddr::new(MAX_ROW, MAX_COLUMN),
    ) {
        let block = vietcell_core::addr::RangeAddr::new(tl, br);
        if super::row_tools::intersects_array(sheet, block) {
            return Outcome::Unsupported {
                what: t!("Cannot insert rows through an array formula result"),
            };
        }
    }

    // Shift cells.
    if let Err(e) = shift_cells_down(&mut sheet.cells, start_row, count) {
        return Outcome::failed(e.to_string());
    }

    // Shift axis metadata.
    sheet.lines.rows.shift_insert(start_row, count);

    // Grow or shift every table's range and every CF rule's ranges, the same structural-edit
    // coverage a formula reference already gets below.
    super::row_tools::adjust_structural_ranges_for_row_insert(sheet, start_row, count);

    // Build row permutation for annotations: every row >= start_row moves up by count.
    let affected: Vec<u32> = sheet
        .notes
        .keys()
        .chain(sheet.hyperlinks.keys())
        .map(|a| a.row())
        .filter(|&r| r >= start_row)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut rows: BTreeMap<u32, u32> = BTreeMap::new();
    for r in affected {
        if let Some(new_r) = r.checked_add(count)
            && new_r <= MAX_ROW
        {
            rows.insert(r, new_r);
        }
    }
    if let (Ok(tl), Ok(br)) = (
        CellAddr::new(start_row, 1),
        CellAddr::new(MAX_ROW, MAX_COLUMN),
    ) {
        let block = vietcell_core::addr::RangeAddr::new(tl, br);
        if let Err(e) = super::row_tools::move_annotations(sheet, block, start_row, &rows) {
            return Outcome::failed(e);
        }
    }

    let target_name = sheet.name().to_owned();
    if let Err(e) = rewrite_formulas(
        book,
        &target_name,
        &FormulaEdit::Insert {
            axis: FormulaAxis::Rows,
            at: start_row - 1,
            count,
        },
    ) {
        return Outcome::failed(e);
    }

    Outcome::DoneWithContext {
        message: t!("Inserted {count} rows"),
        arguments: vec![("count", count.to_string())],
        warnings: Vec::new(),
    }
}

fn row_delete(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let start_row = match parse_row(p) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let count = match parse_count(p) {
        Ok(c) => c,
        Err(o) => return o,
    };

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Some(sheet) = book.sheet(id)
        && let Err(outcome) = super::review_protect::check_structure_op(book, sheet, "deleteRows")
    {
        return outcome;
    }
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    // Check for array formula intersection.
    let end_row = start_row
        .saturating_add(count)
        .saturating_sub(1)
        .min(MAX_ROW);
    if let (Ok(tl), Ok(br)) = (
        CellAddr::new(start_row, 1),
        CellAddr::new(end_row, MAX_COLUMN),
    ) {
        let block = vietcell_core::addr::RangeAddr::new(tl, br);
        if super::row_tools::intersects_array(sheet, block) {
            return Outcome::Unsupported {
                what: t!("Cannot delete rows through an array formula result"),
            };
        }
    }

    // Shift cells up (deletes rows start_row..start_row+count-1).
    if let Err(e) = shift_cells_up(&mut sheet.cells, start_row, count) {
        return Outcome::failed(e.to_string());
    }

    // Shift axis metadata.
    sheet.lines.rows.shift_delete(start_row, count);

    // Shift or shrink every table's range and every CF rule's ranges for the same deleted block.
    super::row_tools::adjust_structural_ranges_for_row_delete(sheet, start_row, count);

    // Build annotation permutation: entries in deleted range are dropped,
    // entries > end_row shift down by count.
    let first_kept = end_row.saturating_add(1);
    let affected_above: Vec<u32> = sheet
        .notes
        .keys()
        .chain(sheet.hyperlinks.keys())
        .map(|a| a.row())
        .filter(|&r| r >= first_kept)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut rows: BTreeMap<u32, u32> = BTreeMap::new();
    for r in affected_above {
        let new_r = r.saturating_sub(count);
        if new_r >= 1 {
            rows.insert(r, new_r);
        }
    }
    // Use whole-sheet block so deleted-range entries (absent from map) are dropped.
    if let (Ok(tl), Ok(br)) = (
        CellAddr::new(start_row, 1),
        CellAddr::new(MAX_ROW, MAX_COLUMN),
    ) {
        let block = vietcell_core::addr::RangeAddr::new(tl, br);
        if let Err(e) = super::row_tools::move_annotations(sheet, block, start_row, &rows) {
            return Outcome::failed(e);
        }
    }

    let target_name = sheet.name().to_owned();
    if let Err(e) = rewrite_formulas(
        book,
        &target_name,
        &FormulaEdit::Delete {
            axis: FormulaAxis::Rows,
            at: start_row - 1,
            count,
        },
    ) {
        return Outcome::failed(e);
    }

    Outcome::DoneWithContext {
        message: t!("Deleted {count} rows"),
        arguments: vec![("count", count.to_string())],
        warnings: Vec::new(),
    }
}

fn column_insert(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let start_col = match parse_col(p) {
        Ok(c) => c,
        Err(o) => return o,
    };
    let count = match parse_count(p) {
        Ok(c) => c,
        Err(o) => return o,
    };

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Some(sheet) = book.sheet(id)
        && let Err(outcome) =
            super::review_protect::check_structure_op(book, sheet, "insertColumns")
    {
        return outcome;
    }
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    // Refuse rather than drop content that the shift would push past the last column.
    let first_lost = MAX_COLUMN
        .saturating_sub(count)
        .saturating_add(1)
        .max(start_col);
    if let Some(cell) = content_pushed_off(sheet, |at| at.column() >= first_lost) {
        return pushed_off_refusal(cell);
    }

    // Check for array formula intersection.
    if let (Ok(tl), Ok(br)) = (
        CellAddr::new(1, start_col),
        CellAddr::new(MAX_ROW, MAX_COLUMN),
    ) {
        let block = vietcell_core::addr::RangeAddr::new(tl, br);
        if super::row_tools::intersects_array(sheet, block) {
            return Outcome::Unsupported {
                what: t!("Cannot insert columns through an array formula result"),
            };
        }
    }

    // Shift cells right.
    if let Err(e) = shift_cells_right(&mut sheet.cells, start_col, count) {
        return Outcome::failed(e.to_string());
    }

    // Shift axis metadata.
    sheet.lines.cols.shift_insert(start_col, count);

    super::row_tools::adjust_structural_ranges_for_col_insert(sheet, start_col, count);

    // Build column permutation for annotations.
    let affected: Vec<u32> = sheet
        .notes
        .keys()
        .chain(sheet.hyperlinks.keys())
        .map(|a| a.column())
        .filter(|&c| c >= start_col)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut cols: BTreeMap<u32, u32> = BTreeMap::new();
    for c in affected {
        if let Some(new_c) = c.checked_add(count)
            && new_c <= MAX_COLUMN
        {
            cols.insert(c, new_c);
        }
    }
    if let Err(e) = super::row_tools::move_annotations_cols(sheet, start_col, &cols) {
        return Outcome::failed(e);
    }

    let target_name = sheet.name().to_owned();
    if let Err(e) = rewrite_formulas(
        book,
        &target_name,
        &FormulaEdit::Insert {
            axis: FormulaAxis::Cols,
            at: start_col - 1,
            count,
        },
    ) {
        return Outcome::failed(e);
    }

    Outcome::DoneWithContext {
        message: t!("Inserted {count} columns"),
        arguments: vec![("count", count.to_string())],
        warnings: Vec::new(),
    }
}

fn column_delete(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let start_col = match parse_col(p) {
        Ok(c) => c,
        Err(o) => return o,
    };
    let count = match parse_count(p) {
        Ok(c) => c,
        Err(o) => return o,
    };

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Some(sheet) = book.sheet(id)
        && let Err(outcome) =
            super::review_protect::check_structure_op(book, sheet, "deleteColumns")
    {
        return outcome;
    }
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    // Check for array formula intersection.
    let end_col = start_col
        .saturating_add(count)
        .saturating_sub(1)
        .min(MAX_COLUMN);
    if let (Ok(tl), Ok(br)) = (CellAddr::new(1, start_col), CellAddr::new(MAX_ROW, end_col)) {
        let block = vietcell_core::addr::RangeAddr::new(tl, br);
        if super::row_tools::intersects_array(sheet, block) {
            return Outcome::Unsupported {
                what: t!("Cannot delete columns through an array formula result"),
            };
        }
    }

    // Shift cells left.
    if let Err(e) = shift_cells_left(&mut sheet.cells, start_col, count) {
        return Outcome::failed(e.to_string());
    }

    // Shift axis metadata.
    sheet.lines.cols.shift_delete(start_col, count);

    super::row_tools::adjust_structural_ranges_for_col_delete(sheet, start_col, count);

    // Build column permutation for annotations: deleted range dropped, rest shifted down.
    let first_kept = end_col.saturating_add(1);
    let affected_above: Vec<u32> = sheet
        .notes
        .keys()
        .chain(sheet.hyperlinks.keys())
        .map(|a| a.column())
        .filter(|&c| c >= first_kept)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut cols: BTreeMap<u32, u32> = BTreeMap::new();
    for c in affected_above {
        let new_c = c.saturating_sub(count);
        if new_c >= 1 {
            cols.insert(c, new_c);
        }
    }
    // Entries in start_col..=end_col will be absent from the map and therefore dropped.
    if let Err(e) = super::row_tools::move_annotations_cols(sheet, start_col, &cols) {
        return Outcome::failed(e);
    }

    let target_name = sheet.name().to_owned();
    if let Err(e) = rewrite_formulas(
        book,
        &target_name,
        &FormulaEdit::Delete {
            axis: FormulaAxis::Cols,
            at: start_col - 1,
            count,
        },
    ) {
        return Outcome::failed(e);
    }

    Outcome::DoneWithContext {
        message: t!("Deleted {count} columns"),
        arguments: vec![("count", count.to_string())],
        warnings: Vec::new(),
    }
}

pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (&'static str, &'static str, spec::RunFn);
    let entries: [Entry; 4] = [
        ("row.insert", t!("Insert rows"), row_insert),
        ("row.delete", t!("Delete rows"), row_delete),
        ("column.insert", t!("Insert columns"), column_insert),
        ("column.delete", t!("Delete columns"), column_delete),
    ];
    for (id, label, run) in entries {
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
