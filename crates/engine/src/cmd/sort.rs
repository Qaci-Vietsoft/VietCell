//! `data.sort`: reorder a block's rows by one or more keys, in the locale's own alphabet.
//!
//! Two things make a spreadsheet sort different from sorting a list.
//!
//! **A row is a unit.** Sorting one column of a wider block and leaving the rest where it is
//! turns a table into unrelated columns, and nothing in the file records that it happened. So a
//! one-column selection inside a wider block is not sorted silently: the command says the block
//! is wider and asks, and a caller that declines gets the narrow sort *with the effect reported*
//! rather than quietly.
//!
//! **Which alphabet is a question with a wrong answer.** `Đinh` sorts after `Dương` under
//! Vietnamese order and before it under code-point order, and either is a plausible-looking
//! answer the user cannot check by eye. So the collation used is reported with the result, and
//! when the text contains characters the Vietnamese table does not cover -- decomposed forms,
//! other scripts -- that is reported too, instead of presenting an approximate order as the
//! alphabetical one.

use super::*;
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    ord::{self, CodePointCollation, Collation, VietnameseCollation},
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::{Cell, CellContent},
};

/// Rows of this many cells are the most one sort may move, so a mistaken whole-sheet selection
/// is refused before it rewrites a million cells rather than part-way through.
const MAX_SORTED_CELLS: u64 = 200_000;

const PARAMS: &[ParamSpec] = &[
    ParamSpec::required(
        "keys",
        ParamKind::Text,
        t!("Sort keys, as column letters with a direction: B:asc,C:desc"),
    ),
    ParamSpec::optional(
        "range",
        ParamKind::Text,
        t!("The block to sort; empty sorts the selection"),
        "",
    ),
    ParamSpec::choice(
        "expand",
        t!("What to do when the selection is one column of a wider block"),
        &["ask", "yes", "no"],
        Some("ask"),
    ),
    ParamSpec::optional(
        "headerRow",
        ParamKind::Logical,
        t!("Keep the first row where it is, as a header"),
        "false",
    ),
];

/// One sort key: which column, and which way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Key {
    column: u32,
    ascending: bool,
}

/// Read `B:asc,C:desc` into keys. A direction may be omitted and then ascends.
///
/// Column letters rather than offsets into the range, because that is what a person reading the
/// sheet sees; a key outside the sorted block is refused by name rather than clamped, since a
/// clamp would sort by a column nobody named.
fn parse_keys(text: &str, block: RangeAddr) -> Result<Vec<Key>, String> {
    let mut keys = Vec::new();
    for part in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (letters, direction) = match part.split_once(':') {
            Some((letters, direction)) => (letters.trim(), direction.trim()),
            None => (part, "asc"),
        };
        let ascending = match direction.to_ascii_lowercase().as_str() {
            "asc" => true,
            "desc" => false,
            other => {
                return Err(format!(
                    "{}: {other}",
                    t!("A sort direction is asc or desc")
                ));
            }
        };
        // A column letter is parsed by parsing a cell in its first row, which is the one place
        // the A1 reader lives; re-implementing the letter arithmetic here would be a second
        // copy of it to keep in agreement.
        let probe = format!("{letters}1");
        let column = probe
            .parse::<CellAddr>()
            .map(|cell| cell.column())
            .map_err(|_| format!("{}: {letters}", t!("Not a column letter")))?;
        if column < block.left_column() || column > block.right_column() {
            return Err(format!(
                "{}: {letters}",
                t!("A sort key must be a column inside the sorted block")
            ));
        }
        keys.push(Key { column, ascending });
    }
    if keys.is_empty() {
        return Err(t!("Name at least one column to sort by").to_owned());
    }
    Ok(keys)
}

/// Whether a one-column block has data beside it on the same rows, which makes it part of
/// something wider.
fn sits_inside_wider_block(sheet: &vietcell_model::sheet::Sheet, block: RangeAddr) -> bool {
    if block.left_column() != block.right_column() {
        return false;
    }
    let column = block.left_column();
    let neighbours = [column.checked_sub(1), column.checked_add(1)];
    neighbours.into_iter().flatten().any(|beside| {
        (block.top_row()..=block.bottom_row()).any(|row| {
            CellAddr::new(row, beside)
                .is_ok_and(|address| *sheet.cells.get(address).cached_value() != Value::Blank)
        })
    })
}

/// Widen a one-column block to the run of columns with data beside it on those rows.
fn widen(sheet: &vietcell_model::sheet::Sheet, block: RangeAddr) -> RangeAddr {
    let occupied = |column: u32| {
        (block.top_row()..=block.bottom_row()).any(|row| {
            CellAddr::new(row, column)
                .is_ok_and(|address| *sheet.cells.get(address).cached_value() != Value::Blank)
        })
    };
    let mut left = block.left_column();
    while let Some(next) = left.checked_sub(1).filter(|c| *c >= 1 && occupied(*c)) {
        left = next;
    }
    let mut right = block.right_column();
    while let Some(next) = right.checked_add(1).filter(|c| occupied(*c)) {
        right = next;
    }
    match (
        CellAddr::new(block.top_row(), left),
        CellAddr::new(block.bottom_row(), right),
    ) {
        (Ok(from), Ok(to)) => RangeAddr::new(from, to),
        _ => block,
    }
}

fn sort(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let keys_text = match p.text("keys") {
        Ok(text) => text.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let expand = p.choice("expand").map_or("ask", |c| c.value()).to_owned();
    let header = p.logical("headerRow").is_ok_and(|b| b.value());
    let requested = p
        .text("range")
        .map_or(String::new(), |t| t.value().to_owned());

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    // vi-VN is the documented default, so an absent locale sorts the Vietnamese way rather than
    // by code point: the wrong default here is the one a Vietnamese user cannot see is wrong.
    let vietnamese = w
        .locale()
        .is_none_or(|selection| selection.locale.language().to_string().starts_with("vi"));
    let locale_tag = w
        .locale()
        .map_or_else(|| "vi-VN".to_owned(), |s| s.locale.language().to_string());

    let block = if requested.trim().is_empty() {
        match selection.areas.first() {
            Some(area) => *area,
            None => return Outcome::failed(t!("Select the block to sort")),
        }
    } else {
        match requested.trim().parse::<RangeAddr>() {
            Ok(area) => area,
            Err(e) => return Outcome::failed(e.to_string()),
        }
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

    // Decide the block before reading a single value: widening changes which cells move, and
    // deciding it half-way through would sort some columns by one block and some by another.
    let mut warnings = Vec::new();
    // One cell chosen: sort the data region around it, as Excel's quick sort does.
    let block = if block.is_single_cell() {
        let start = CellAddr::new(block.top_row(), block.left_column());
        start.map_or(block, |at| super::goto::current_region(sheet, at))
    } else {
        block
    };
    let wider = sits_inside_wider_block(sheet, block);
    let block = match (wider, expand.as_str()) {
        (true, "ask") => {
            return Outcome::failed(t!(
                "This column is part of a wider block. Sort the whole block with expand=yes, or sort the column alone with expand=no."
            ));
        }
        (true, "yes") => widen(sheet, block),
        (true, _) => {
            warnings.push(outcome::Warning::about_range(
                t!(
                    "Only this column was sorted, so its cells no longer line up with the rest of their rows"
                ),
                block,
            ));
            block
        }
        (false, _) => block,
    };

    let cells = u64::from(block.row_count()).saturating_mul(u64::from(block.column_count()));
    if cells > MAX_SORTED_CELLS {
        return Outcome::failed_with(
            t!("A sort moves at most {limit} cells; this block has {count}"),
            [
                ("limit", MAX_SORTED_CELLS.to_string()),
                ("count", cells.to_string()),
            ],
        );
    }

    let keys = match parse_keys(&keys_text, block) {
        Ok(keys) => keys,
        Err(reason) => return Outcome::failed(reason),
    };

    let first_sorted_row = if header {
        block.top_row().saturating_add(1)
    } else {
        block.top_row()
    };
    if first_sorted_row > block.bottom_row() {
        return Outcome::done_with(warnings);
    }
    if super::row_tools::intersects_array(sheet, block) {
        return Outcome::Unsupported {
            what: t!(
                "This block intersects an array result. Choose a block outside the array before reordering rows."
            ),
        };
    }

    // Each row travels whole: its cells, in the block's column order, move together.
    let mut rows: Vec<(u32, Vec<Cell>)> = Vec::new();
    let mut unhandled_by_collation = false;
    for row in first_sorted_row..=block.bottom_row() {
        let mut line = Vec::with_capacity(block.column_count() as usize);
        for column in block.left_column()..=block.right_column() {
            let Ok(address) = CellAddr::new(row, column) else {
                return Outcome::failed(t!("The sorted block leaves the grid"));
            };
            match sheet.cells.get(address).try_clone() {
                Ok(cell) => {
                    if vietnamese
                        && let Value::Text(text) = cell.cached_value()
                        && !VietnameseCollation::handles(text)
                    {
                        unhandled_by_collation = true;
                    }
                    line.push(cell);
                }
                Err(e) => return Outcome::failed(e.to_string()),
            }
        }
        rows.push((row, line));
    }

    let collation: &dyn Collation = if vietnamese {
        &VietnameseCollation
    } else {
        &CodePointCollation
    };
    let at = |line: &[Cell], column: u32| -> Value {
        let offset = column.saturating_sub(block.left_column()) as usize;
        line.get(offset)
            .map_or(Value::Blank, |cell| cell.cached_value().clone())
    };
    // `sort_by` is stable, so rows equal on every key keep the order they were read in: a sort
    // that reshuffled ties would move rows the keys said nothing about.
    rows.sort_by(|(_, a), (_, b)| {
        for key in &keys {
            let ordering = ord::compare(&at(a, key.column), &at(b, key.column), collation);
            let ordering = if key.ascending {
                ordering
            } else {
                ordering.reverse()
            };
            if ordering != std::cmp::Ordering::Equal {
                return ordering;
            }
        }
        std::cmp::Ordering::Equal
    });

    let mut updates = Vec::with_capacity(rows.len().saturating_mul(block.column_count() as usize));
    let mut permutation = std::collections::BTreeMap::new();
    let mut moved_formulas = 0usize;
    for (offset, (from_row, line)) in rows.into_iter().enumerate() {
        let row = first_sorted_row.saturating_add(offset as u32);
        permutation.insert(from_row, row);
        for (index, mut cell) in line.into_iter().enumerate() {
            let column = block.left_column().saturating_add(index as u32);
            let Ok(address) = CellAddr::new(row, column) else {
                return Outcome::failed(t!("The sorted block leaves the grid"));
            };
            if row != from_row
                && let CellContent::Formula { source, .. } = &cell.content
            {
                let shift = i64::from(row) - i64::from(from_row);
                let Some(source) = crate::calculation::shift_formula(source, shift, 0) else {
                    return Outcome::failed(t!(
                        "A moved formula could not be adjusted; the original block was kept"
                    ));
                };
                cell.content = CellContent::Formula {
                    source,
                    cached: Value::Blank,
                    dirty: true,
                };
                moved_formulas += 1;
            }
            updates.push((address, cell));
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
    if let Err(e) = super::row_tools::move_annotations(sheet, block, first_sorted_row, &permutation)
    {
        return Outcome::failed(e);
    }
    if moved_formulas > 0 {
        warnings.push(outcome::Warning::about(
            t!("Formulas in the moved rows were adjusted; formulas outside the block were not"),
            moved_formulas.to_string(),
        ));
    }

    // Which alphabet was used is part of the result, not a detail: the same rows under another
    // collation come out in another order, and nobody can tell by looking which they got.
    warnings.push(outcome::Warning::about(
        t!("Sorted in the alphabetical order of this locale"),
        locale_tag,
    ));
    if unhandled_by_collation {
        warnings.push(outcome::Warning::plain(t!(
            "Some text is outside the Vietnamese alphabet table and was ordered by character code"
        )));
    }
    Outcome::done_with(warnings)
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

/// Add `data.sort` to a registry.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    registry.register(CommandSpec {
        id: CommandId::new("data.sort").map_err(|e| RegistryError::InvalidAlias {
            reason: e.to_string(),
        })?,
        label: t!("Sort"),
        description: t!("Sort"),
        menu: None,
        shortcut: None,
        params: PARAMS,
        enabled: document,
        undo: Undo::Undoable,
        recording: Recording::Recordable,
        run: sort,
    })?;
    Ok(())
}
