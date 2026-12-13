//! `data.removeDuplicates`: keep the first of each repeated row and close the gap.
//!
//! The whole command turns on one question -- **what counts as the same row** -- and in
//! Vietnamese that question has an answer most implementations get half right.
//!
//! `HOA` and `hoa` are the same word typed differently, so two rows that differ only in letter
//! case are duplicates: leaving both would mean the user deduplicated a column and still has
//! the same customer twice. `hoa` and `hoà` are **not** the same word -- one is a flower and
//! the other is peace -- so two rows that differ in a tone mark are two rows, and merging them
//! would silently delete somebody's data. Accent-insensitive matching is right for *searching*,
//! where a wrong guess costs a wasted look, and wrong for *deleting*, where it costs a row.
//!
//! What is compared is what a cell shows, not what it stores: a formula is compared by its
//! result, because that is the value the user sees repeated. Numbers, text, logicals, errors and
//! blanks are each compared within their own kind, so the number 1 and the text `1` are not the
//! same value.
//!
//! The rows that survive move up to close the gap, and formulas that moved have their relative
//! references shifted by the distance they travelled, exactly as a row deletion does. One
//! removal is one undo step, however many rows went.

use super::*;
use std::collections::HashSet;
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    ord::search_key,
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::{Cell, CellContent},
};

/// The most cells one removal may read and rewrite, so a mistaken whole-sheet selection is
/// refused before it moves a million rows rather than part-way through.
const MAX_SCANNED_CELLS: u64 = 200_000;

const PARAMS: &[ParamSpec] = &[
    ParamSpec::optional(
        "range",
        ParamKind::Text,
        t!("The block to deduplicate; empty uses the selection"),
        "",
    ),
    ParamSpec::optional(
        "columns",
        ParamKind::Text,
        t!("Column letters to compare, such as A,C; empty compares every column"),
        "",
    ),
    ParamSpec::optional(
        "headerRow",
        ParamKind::Logical,
        t!("Treat the first row as a header and leave it where it is"),
        "false",
    ),
];

/// What one cell contributes to a row's identity.
///
/// Tagged by kind, so values of different kinds are never equal: a sheet where the number 1 and
/// the text `1` deduplicated into one row would have lost a row to a type coercion nobody asked
/// for.
fn key_of(value: &Value) -> String {
    match value {
        Value::Blank => "b".to_owned(),
        // `{n}` round-trips a binary64 exactly in Rust, so two cells hold the same number only
        // when their keys match.
        Value::Number(n) => format!("n{n}"),
        // Case folded, accents kept: see the module note. This is the one decision in the
        // command that a user cannot check by eye afterwards.
        Value::Text(text) => format!("t{}", search_key(text, false)),
        Value::Logical(b) => format!("l{b}"),
        Value::Error(e) => format!("e{}", e.interchange_text()),
    }
}

/// Which columns of the block to compare, as offsets from its left edge.
fn parse_columns(spec: &str, block: RangeAddr) -> Result<Vec<u32>, String> {
    if spec.trim().is_empty() {
        return Ok((block.left_column()..=block.right_column()).collect());
    }
    let mut columns = Vec::new();
    for piece in spec.split(',') {
        let letters = piece.trim();
        if letters.is_empty() {
            continue;
        }
        let address = format!("{letters}1")
            .parse::<CellAddr>()
            .map_err(|e| e.to_string())?;
        let column = address.column();
        if column < block.left_column() || column > block.right_column() {
            return Err(t!("A compared column must be inside the block").into());
        }
        if !columns.contains(&column) {
            columns.push(column);
        }
    }
    if columns.is_empty() {
        return Err(t!("Name at least one column to compare").into());
    }
    Ok(columns)
}

fn remove_duplicates(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let requested = p
        .text("range")
        .map_or(String::new(), |t| t.value().to_owned());
    let columns_spec = p
        .text("columns")
        .map_or(String::new(), |t| t.value().to_owned());
    let header = p.logical("headerRow").is_ok_and(|b| b.value());

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let block = if requested.trim().is_empty() {
        match selection.areas.first() {
            Some(area) => *area,
            None => return Outcome::failed(t!("Select the block to deduplicate")),
        }
    } else {
        match requested.trim().parse::<RangeAddr>() {
            Ok(area) => area,
            Err(e) => return Outcome::failed(e.to_string()),
        }
    };

    let cells = u64::from(block.row_count()).saturating_mul(u64::from(block.column_count()));
    if cells > MAX_SCANNED_CELLS {
        return Outcome::failed_with(
            t!("A removal reads at most {limit} cells; this block has {count}"),
            [
                ("limit", MAX_SCANNED_CELLS.to_string()),
                ("count", cells.to_string()),
            ],
        );
    }

    let compared = match parse_columns(&columns_spec, block) {
        Ok(columns) => columns,
        Err(reason) => return Outcome::failed(reason),
    };

    let first_row = if header {
        block.top_row().saturating_add(1)
    } else {
        block.top_row()
    };
    if first_row > block.bottom_row() {
        return Outcome::failed(t!("The block has no rows below its header"));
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
    if super::row_tools::intersects_array(sheet, block) {
        return Outcome::Unsupported {
            what: t!(
                "This block intersects an array result. Choose a block outside the array before reordering rows."
            ),
        };
    }

    // Read every row first. Deciding what to keep while writing would compare some rows against
    // rows that had already moved.
    let mut kept: Vec<(u32, Vec<Cell>)> = Vec::new();
    let mut seen: HashSet<Vec<String>> = HashSet::new();
    let mut removed = 0usize;

    for row in first_row..=block.bottom_row() {
        let mut key = Vec::with_capacity(compared.len());
        for column in &compared {
            let Ok(address) = CellAddr::new(row, *column) else {
                return Outcome::failed(t!("The block leaves the grid"));
            };
            key.push(key_of(sheet.cells.get(address).cached_value()));
        }
        if !seen.insert(key) {
            removed += 1;
            continue;
        }
        let mut line = Vec::with_capacity(block.column_count() as usize);
        for column in block.left_column()..=block.right_column() {
            let Ok(address) = CellAddr::new(row, column) else {
                return Outcome::failed(t!("The block leaves the grid"));
            };
            match sheet.cells.get(address).try_clone() {
                Ok(cell) => line.push(cell),
                Err(e) => return Outcome::failed(e.to_string()),
            }
        }
        kept.push((row, line));
    }

    if removed == 0 {
        // Nothing to do is not the same as having done something, and a user who ran this on a
        // clean column should be told it was already clean.
        // Reported in the same "removed/remaining" shape as a real removal, so automation
        // reads one format rather than two; the warning is what says it was already clean.
        return Outcome::DoneWithText {
            text: format!("0/{}", kept.len()),
            warnings: vec![outcome::Warning::about(
                t!("No repeated rows were found; every row is unique"),
                kept.len().to_string(),
            )],
        };
    }

    let remaining = kept.len();
    let mut updates: Vec<(CellAddr, Cell)> = Vec::new();
    let mut moved_formulas = 0usize;
    let mut permutation = std::collections::BTreeMap::new();

    for (offset, (from_row, line)) in kept.into_iter().enumerate() {
        let to_row = first_row.saturating_add(offset as u32);
        permutation.insert(from_row, to_row);
        let shift = i64::from(to_row) - i64::from(from_row);
        for (index, mut cell) in line.into_iter().enumerate() {
            let column = block.left_column().saturating_add(index as u32);
            let Ok(address) = CellAddr::new(to_row, column) else {
                return Outcome::failed(t!("The block leaves the grid"));
            };
            if shift != 0
                && let CellContent::Formula { source, .. } = &cell.content
            {
                moved_formulas += 1;
                if let Some(moved) = crate::calculation::shift_formula(source, shift, 0) {
                    cell.content = CellContent::Formula {
                        source: moved,
                        cached: Value::Blank,
                        dirty: true,
                    };
                }
            }
            updates.push((address, cell));
        }
    }

    // The rows the survivors vacated at the bottom of the block are emptied. Leaving the old
    // contents there would show the removed rows still sitting below the kept ones.
    let first_empty = first_row.saturating_add(remaining as u32);
    for row in first_empty..=block.bottom_row() {
        for column in block.left_column()..=block.right_column() {
            let Ok(address) = CellAddr::new(row, column) else {
                return Outcome::failed(t!("The block leaves the grid"));
            };
            updates.push((
                address,
                Cell {
                    content: CellContent::Value(Value::Blank),
                    style: sheet.cells.get(address).style,
                    attributes: None,
                },
            ));
        }
    }

    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(e) = sheet.cells.write_batch(updates) {
        return Outcome::failed(e.to_string());
    }
    if let Err(e) = super::row_tools::move_annotations(sheet, block, first_row, &permutation) {
        return Outcome::failed(e);
    }

    let mut warnings = vec![outcome::Warning::about(
        t!("Rows compared by letter case ignored and tone marks respected"),
        format!("{removed}/{remaining}"),
    )];
    if moved_formulas > 0 {
        // The moved formulas were adjusted; formulas *elsewhere* that pointed at the rows that
        // moved were not, because that is the workbook-wide rewrite pass, which is task 7.6 of
        // workbook-model-and-editing and does not exist yet. Saying so is the difference
        // between a known limit and a surprise.
        warnings.push(outcome::Warning::about(
            t!("Formulas in the moved rows were adjusted; formulas outside the block were not"),
            moved_formulas.to_string(),
        ));
    }
    Outcome::DoneWithText {
        text: format!("{removed}/{remaining}"),
        warnings,
    }
}

fn document(state: State) -> Enabled {
    if state.has_document {
        Enabled::Yes
    } else {
        Enabled::No {
            reason: t!("No workbook is open"),
        }
    }
}

/// Add `data.removeDuplicates` to a registry.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    registry.register(CommandSpec {
        id: CommandId::new("data.removeDuplicates").map_err(|e| RegistryError::InvalidAlias {
            reason: e.to_string(),
        })?,
        label: t!("Remove duplicates"),
        description: t!("Remove duplicates"),
        menu: None,
        shortcut: None,
        params: PARAMS,
        enabled: document,
        undo: Undo::Undoable,
        recording: Recording::Recordable,
        run: remove_duplicates,
    })
}
