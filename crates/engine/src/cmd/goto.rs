//! Go To and Go To Special: move the selection to a reference or a defined name, or select the
//! cells of one kind. Both only change the selection; the document is never touched.
use super::*;
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr, sheet_ref::Reference},
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{Workbook, cells::CellContent, sheet::visibility::Visibility};

/// More areas than this is not a selection anyone can act on; refuse rather than build it.
const MAX_AREAS: usize = 10_000;
/// The most positions a blanks search looks at, after clamping to the used range.
const MAX_SCANNED: u64 = 4_000_000;

fn book(w: &dyn Workspace) -> Option<&Workbook> {
    w.content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
}

/// Read `text` as a defined name (sheet-scoped names of the active sheet first) or as a
/// reference, possibly qualified with its sheet. Returns the sheet name and the range.
fn resolve(book: &Workbook, active: &str, text: &str) -> Option<(String, RangeAddr)> {
    let active_id = book.sheet_named(active).map(|s| s.id());
    let wanted = text.to_lowercase();
    let defined = book
        .names
        .iter()
        .filter(|n| n.name.to_lowercase() == wanted)
        .filter(|n| n.scope.is_none() || n.scope == active_id)
        .max_by_key(|n| n.scope.is_some());
    let source = match defined {
        Some(n) => n.formula.trim().trim_start_matches('=').trim().to_owned(),
        None => text.to_owned(),
    };
    let reference = Reference::parse(&source).ok()?;
    let sheet = reference
        .sheets()
        .map_or_else(|| active.to_owned(), |s| s.first().as_str().to_owned());
    // A name's definition is usually absolute (`$B$2`); a selection is plain addresses.
    let r = reference.range();
    let plain = RangeAddr::new(
        CellAddr::new(r.top_row(), r.left_column()).ok()?,
        CellAddr::new(r.bottom_row(), r.right_column()).ok()?,
    );
    Some((sheet, plain))
}

fn go_to(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let target = p
        .text("reference")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    if target.is_empty() {
        return Outcome::failed(t!("Type a cell, a range or a defined name to go to"));
    }
    let Some(mut selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = book(w) else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some((sheet, range)) = resolve(book, &selection.sheet, &target) else {
        return Outcome::failed(t!(
            "That is not a cell reference or a defined name in this workbook"
        ));
    };
    match book.sheet_named(&sheet) {
        None => return Outcome::failed(t!("There is no sheet with that name")),
        Some(s) if s.visibility() != Visibility::Visible => {
            return Outcome::failed(t!("Unhide the sheet before selecting it"));
        }
        Some(_) => {}
    }
    selection.sheet = sheet;
    selection.active_cell = range.first();
    selection.areas = vec![range];
    match w.command_set_selection(selection) {
        Ok(()) => Outcome::Done,
        Err(e) => Outcome::failed(e),
    }
}

/// Whether the cell holds anything at all (a value, a formula or a spilled result).
fn occupied(sheet: &vietcell_model::sheet::Sheet, at: CellAddr) -> bool {
    match &sheet.cells.get(at).content {
        CellContent::Value(v) => !matches!(v, Value::Blank),
        CellContent::Formula { .. } | CellContent::Spill { .. } => true,
    }
}

/// The block of touching data around `at`, bounded by empty rows and columns (diagonal
/// neighbours count, as in Excel).
pub(crate) fn current_region(sheet: &vietcell_model::sheet::Sheet, at: CellAddr) -> RangeAddr {
    let (mut top, mut left, mut bottom, mut right) = (at.row(), at.column(), at.row(), at.column());
    let any = |r0: u32, c0: u32, r1: u32, c1: u32| -> bool {
        (r0..=r1).any(|r| (c0..=c1).any(|c| CellAddr::new(r, c).is_ok_and(|a| occupied(sheet, a))))
    };
    // Each pass looks one row or column beyond the current block; the block only grows, and
    // never past the used range, so the loop ends.
    let Some(used) = sheet.cells.used_range() else {
        return RangeAddr::single(at);
    };
    loop {
        let (t, l) = (top.saturating_sub(1).max(1), left.saturating_sub(1).max(1));
        let (b, r) = (
            bottom.saturating_add(1).min(MAX_ROW),
            right.saturating_add(1).min(MAX_COLUMN),
        );
        let mut grown = false;
        if top > used.top.max(1) && any(t, l, t, r) {
            top -= 1;
            grown = true;
        }
        if bottom < used.bottom && any(b, l, b, r) {
            bottom += 1;
            grown = true;
        }
        if left > used.left.max(1) && any(t, l, b, l) {
            left -= 1;
            grown = true;
        }
        if right < used.right && any(t, r, b, r) {
            right += 1;
            grown = true;
        }
        if !grown {
            break;
        }
    }
    match (CellAddr::new(top, left), CellAddr::new(bottom, right)) {
        (Ok(a), Ok(b)) => RangeAddr::new(a, b),
        _ => RangeAddr::single(at),
    }
}

/// Turn matching cells (row-major, sorted) into areas: runs along a row, then runs of rows with
/// the same column span.
fn areas(mut cells: Vec<CellAddr>) -> Vec<RangeAddr> {
    cells.sort_by_key(|c| (c.row(), c.column()));
    cells.dedup();
    let mut runs: Vec<(u32, u32, u32)> = Vec::new(); // (row, first column, last column)
    for c in cells {
        match runs.last_mut() {
            Some((row, _, last)) if *row == c.row() && *last + 1 == c.column() => *last += 1,
            _ => runs.push((c.row(), c.column(), c.column())),
        }
    }
    // Merge a run into an open block whose span matches and which ends on the row above.
    let mut blocks: Vec<(u32, u32, u32, u32)> = Vec::new(); // (top, bottom, left, right)
    for (row, left, right) in runs {
        if let Some(block) = blocks
            .iter_mut()
            .rev()
            .take_while(|b| b.1 + 1 >= row)
            .find(|b| b.1 + 1 == row && b.2 == left && b.3 == right)
        {
            block.1 = row;
        } else {
            blocks.push((row, row, left, right));
        }
    }
    blocks
        .into_iter()
        .filter_map(
            |(t, b, l, r)| match (CellAddr::new(t, l), CellAddr::new(b, r)) {
                (Ok(a), Ok(z)) => Some(RangeAddr::new(a, z)),
                _ => None,
            },
        )
        .collect()
}

/// The part of `range` inside the used range, so a whole-column or whole-sheet selection only
/// looks where there is data.
fn clamp(range: RangeAddr, used: vietcell_model::cells::UsedRange) -> Option<RangeAddr> {
    let top = range.top_row().max(used.top);
    let left = range.left_column().max(used.left);
    let bottom = range.bottom_row().min(used.bottom);
    let right = range.right_column().min(used.right);
    if top > bottom || left > right {
        return None;
    }
    Some(RangeAddr::new(
        CellAddr::new(top, left).ok()?,
        CellAddr::new(bottom, right).ok()?,
    ))
}

fn go_to_special(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let kind = match p.choice("kind") {
        Ok(k) => k.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let Some(mut selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = book(w) else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let used = sheet.cells.used_range();
    let found: Vec<RangeAddr> = match kind.as_str() {
        "lastCell" => {
            let at = used
                .and_then(|u| CellAddr::new(u.bottom.max(1), u.right.max(1)).ok())
                .or_else(|| CellAddr::new(1, 1).ok());
            at.map(RangeAddr::single).into_iter().collect()
        }
        "currentRegion" => vec![current_region(sheet, selection.active_cell)],
        _ => {
            // One cell selected means "the whole sheet", as in Excel.
            let single = match selection.areas.as_slice() {
                [] => true,
                [one] => one.cell_count() == 1,
                _ => false,
            };
            let scope: Vec<RangeAddr> = if single {
                match used.and_then(|u| {
                    Some(RangeAddr::new(
                        CellAddr::new(u.top.max(1), u.left.max(1)).ok()?,
                        CellAddr::new(u.bottom.max(1), u.right.max(1)).ok()?,
                    ))
                }) {
                    Some(r) => vec![r],
                    None => Vec::new(),
                }
            } else {
                selection.areas.clone()
            };
            let scope: Vec<RangeAddr> = match used {
                Some(u) => scope.into_iter().filter_map(|r| clamp(r, u)).collect(),
                None => Vec::new(),
            };
            let mut matched = Vec::new();
            if kind == "blanks" {
                let total: u64 = scope.iter().map(|r| r.cell_count()).sum();
                if total > MAX_SCANNED {
                    return Outcome::failed(t!("Select a smaller range for this search"));
                }
                for r in &scope {
                    for row in r.top_row()..=r.bottom_row() {
                        for col in r.left_column()..=r.right_column() {
                            if let Ok(at) = CellAddr::new(row, col)
                                && used.is_some()
                                && !occupied(sheet, at)
                            {
                                matched.push(at);
                            }
                        }
                    }
                }
            } else if kind == "notes" {
                matched.extend(
                    sheet
                        .notes
                        .keys()
                        .filter(|at| scope.iter().any(|r| r.contains(**at))),
                );
            } else {
                for (at, cell) in sheet.cells.iter() {
                    if !scope.iter().any(|r| r.contains(at)) {
                        continue;
                    }
                    let hit = match (&cell.content, kind.as_str()) {
                        (CellContent::Value(v), "constants") => !matches!(v, Value::Blank),
                        (CellContent::Formula { .. } | CellContent::Spill { .. }, "formulas") => {
                            true
                        }
                        (_, "errors") => matches!(cell.cached_value(), Value::Error(_)),
                        _ => false,
                    };
                    if hit {
                        matched.push(at);
                    }
                }
            }
            areas(matched)
        }
    };
    if found.is_empty() {
        return Outcome::failed(t!("No cells were found"));
    }
    if found.len() > MAX_AREAS {
        return Outcome::failed(t!(
            "Too many separate areas to select; select a smaller range"
        ));
    }
    let text = found
        .iter()
        .map(|r| {
            if r.cell_count() == 1 {
                r.first().to_a1()
            } else {
                r.to_a1()
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    let Some(first) = found.first().copied() else {
        return Outcome::failed(t!("No cells were found"));
    };
    selection.active_cell = if kind == "currentRegion" && first.contains(selection.active_cell) {
        selection.active_cell
    } else {
        first.first()
    };
    selection.areas = found;
    match w.command_set_selection(selection) {
        Ok(()) => Outcome::DoneWithText {
            text,
            warnings: Vec::new(),
        },
        Err(e) => Outcome::failed(e),
    }
}

pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    const GO_TO: &[ParamSpec] = &[ParamSpec::required(
        "reference",
        ParamKind::Text,
        t!("Cell, range or defined name"),
    )];
    const GO_TO_SPECIAL: &[ParamSpec] = &[ParamSpec::choice(
        "kind",
        t!("Cells to select"),
        &[
            "blanks",
            "constants",
            "formulas",
            "errors",
            "notes",
            "currentRegion",
            "lastCell",
        ],
        Some("blanks"),
    )];
    for (id, label, params, run) in [
        ("edit.goTo", t!("Go To"), GO_TO, go_to as spec::RunFn),
        (
            "edit.goToSpecial",
            t!("Go To Special"),
            GO_TO_SPECIAL,
            go_to_special,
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
            undo: Undo::ViewOnly,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
