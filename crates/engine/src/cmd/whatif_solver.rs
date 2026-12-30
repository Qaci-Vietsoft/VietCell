//! What-If analysis (`whatif.goalSeek`, `whatif.dataTable`, `whatif.scenarioSave`,
//! `whatif.scenarioApply`, `whatif.scenarioDelete`), optimization (`solver.run`), descriptive
//! statistics (`analysis.describe`), consolidation (`data.consolidate`), and table relationships
//! (`data.relationship`), adapted from GridCraft (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`)
//! under MIT.

use super::*;
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value as GValue};
use gridcraft_model::{Cell as GCell, Formula, Sheet as GSheet, Workbook as GBook};
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr},
    serial::DateSystem,
    typed_input::{self, EntryConventions, TypedEntry},
    value::{CellError, Value},
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::CellContent,
    sheet::{Sheet, SheetId},
    table::Table,
    workbook::DefinedName,
};

const MAX_TABLE_CELLS: u64 = 100_000;
const MAX_SCENARIO_CELLS: usize = 32;
const MAX_SCENARIOS: usize = 1000;
const MAX_DESCRIBE_CELLS: u64 = 1_000_000;
const MAX_CONSOLIDATE_CELLS: u64 = 5_000_000;
const MAX_CONSOLIDATE_SOURCES: usize = 255;

const SCENARIO_NAME: &str = "_sc_scenarios";
const RELATIONSHIP_NAME: &str = "_vc_relationships";

const MAX_VARS: usize = 200;
const MAX_CONSTRAINTS: usize = 1000;
const DEFAULT_EVALS: u64 = 20_000;
const MAX_EVALS: u64 = 200_000;
const LP_WORK: u64 = 2_000_000_000;
const MAX_NODES_LP: usize = 10_000;
const MAX_NODES_NLP: usize = 200;
const MIN_POPULATION: usize = 10;
const MAX_POPULATION: usize = 1000;
const PRECISION: f64 = 1e-6;
const EPS: f64 = 1e-9;

fn document(state: State) -> Enabled {
    if state.has_document {
        Enabled::Yes
    } else {
        Enabled::No {
            reason: t!("No workbook is open"),
        }
    }
}

fn has_default(p: &ValidatedParams, name: &str) -> bool {
    p.defaults().iter().any(|d| d.name == name)
}

fn active_book(
    w: &dyn Workspace,
) -> Result<(&Workbook, crate::session::Selection, SheetId), Outcome> {
    let Some(selection) = w.selection().cloned() else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    Ok((book, selection, sheet_id))
}

fn active_book_mut(
    w: &mut dyn Workspace,
) -> Result<(&mut Workbook, crate::session::Selection, SheetId), Outcome> {
    let Some(selection) = w.selection().cloned() else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    Ok((book, selection, sheet_id))
}

fn to_grid_cell(addr: CellAddr) -> CellRef {
    CellRef::new(addr.row() - 1, addr.column() - 1)
}

fn to_grid_value(value: &Value) -> GValue {
    match value {
        Value::Blank => GValue::Empty,
        Value::Number(n) => GValue::Number(*n),
        Value::Text(s) => GValue::text(s.as_str()),
        Value::Logical(b) => GValue::Bool(*b),
        Value::Error(e) => GValue::Error(
            gridcraft_core::CellError::parse(e.interchange_text())
                .unwrap_or(gridcraft_core::CellError::Value),
        ),
    }
}

fn from_grid_value(value: &GValue) -> Value {
    match value {
        GValue::Empty => Value::Blank,
        GValue::Number(n) if n.is_finite() => Value::Number(*n),
        GValue::Number(_) => Value::Error(CellError::InvalidNumber),
        GValue::Text(s) => Value::text(s.as_ref()),
        GValue::Bool(b) => Value::Logical(*b),
        GValue::Error(gridcraft_core::CellError::Circ) => Value::Error(CellError::Uncomputable),
        GValue::Error(e) => Value::Error(CellError::read_interchange_text(e.as_str()).error()),
        GValue::Array(a) => a.data.first().map_or(Value::Blank, from_grid_value),
    }
}

fn grid_as_num(v: &GValue) -> f64 {
    match v {
        GValue::Number(n) => *n,
        GValue::Empty => 0.0,
        GValue::Bool(b) => f64::from(u8::from(*b)),
        _ => f64::NAN,
    }
}

fn set_cell_value(sheet: &mut Sheet, addr: CellAddr, value: Value) -> Result<(), Outcome> {
    let mut cell = sheet
        .cells
        .get(addr)
        .try_clone()
        .map_err(|e| Outcome::failed(e.to_string()))?;
    cell.content = CellContent::Value(value);
    sheet
        .cells
        .set(addr, cell)
        .map_err(|e| Outcome::failed(e.to_string()))?;
    Ok(())
}

fn set_cell_formula(sheet: &mut Sheet, addr: CellAddr, source: String) -> Result<(), Outcome> {
    let mut cell = sheet
        .cells
        .get(addr)
        .try_clone()
        .map_err(|e| Outcome::failed(e.to_string()))?;
    cell.content = CellContent::Formula {
        source,
        cached: Value::Blank,
        dirty: true,
    };
    sheet
        .cells
        .set(addr, cell)
        .map_err(|e| Outcome::failed(e.to_string()))?;
    Ok(())
}

fn parse_number_flexible(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let has_dot = trimmed.contains('.');
    let has_comma = trimmed.contains(',');
    if has_dot && !has_comma {
        return trimmed.parse::<f64>().ok().filter(|v| v.is_finite());
    }
    if !has_dot
        && !has_comma
        && let Ok(n) = trimmed.parse::<f64>()
        && n.is_finite()
    {
        return Some(n);
    }
    if let TypedEntry::Value {
        value: Value::Number(n),
        ..
    } = typed_input::resolve(trimmed, EntryConventions::VIETNAMESE)
        && n.is_finite()
    {
        return Some(n);
    }
    if let TypedEntry::Value {
        value: Value::Number(n),
        ..
    } = typed_input::resolve(trimmed, EntryConventions::default())
        && n.is_finite()
    {
        return Some(n);
    }
    None
}

fn split_sheet_prefix(text: &str) -> Result<(Option<String>, &str), Outcome> {
    let trimmed = text.trim();
    if let Some(rest) = trimmed.strip_prefix('\'') {
        let bytes = rest.as_bytes();
        let mut i = 0usize;
        let mut name = String::new();
        while let Some(&b) = bytes.get(i) {
            if b == b'\'' {
                if bytes.get(i + 1) == Some(&b'\'') {
                    name.push('\'');
                    i += 2;
                    continue;
                }
                let after = rest.get(i + 1..).unwrap_or("");
                if let Some(body) = after.strip_prefix('!') {
                    return Ok((Some(name), body.trim()));
                }
                return Err(Outcome::failed_with(
                    t!("Invalid sheet reference: {text}"),
                    [("text", trimmed.to_owned())],
                ));
            }
            let ch = rest
                .get(i..)
                .and_then(|s| s.chars().next())
                .ok_or_else(|| Outcome::failed(t!("Invalid sheet reference")))?;
            name.push(ch);
            i += ch.len_utf8();
        }
        return Err(Outcome::failed_with(
            t!("Invalid sheet reference: {text}"),
            [("text", trimmed.to_owned())],
        ));
    }
    if let Some((sheet, body)) = trimmed.split_once('!') {
        return Ok((Some(sheet.trim().to_owned()), body.trim()));
    }
    Ok((None, trimmed))
}

fn resolve_sheet_idx(
    book: &Workbook,
    name: Option<&str>,
    default_idx: usize,
) -> Result<usize, Outcome> {
    match name {
        Some(n) => book
            .sheets()
            .iter()
            .position(|s| vietcell_model::sheet::name::equal(s.name(), n))
            .ok_or_else(|| Outcome::failed(t!("There is no sheet with that name"))),
        None => Ok(default_idx),
    }
}

fn parse_sheet_range(
    book: &Workbook,
    default_idx: usize,
    text: &str,
) -> Result<(usize, RangeAddr), Outcome> {
    let (sheet_name, body) = split_sheet_prefix(text)?;
    let si = resolve_sheet_idx(book, sheet_name.as_deref(), default_idx)?;
    let range = body.parse::<RangeAddr>().map_err(|e| {
        Outcome::failed_with(t!("Invalid range: {detail}"), [("detail", e.to_string())])
    })?;
    Ok((si, range))
}

fn split_areas(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut quoted = false;
    let mut start = 0usize;
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while let Some(&b) = bytes.get(i) {
        if b == b'\'' {
            quoted = !quoted;
        } else if !quoted && (b == b',' || b == b';') {
            if let Some(slice) = text.get(start..i) {
                parts.push(slice);
            }
            start = i + 1;
        }
        i += 1;
    }
    if let Some(tail) = text.get(start..) {
        parts.push(tail);
    }
    parts
}

fn parse_cell_list(
    book: &Workbook,
    default_idx: usize,
    text: &str,
    cap: usize,
) -> Result<(usize, Vec<CellAddr>), Outcome> {
    let mut chosen_sheet = None;
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for raw in split_areas(text) {
        let part = raw.trim();
        if part.is_empty() {
            continue;
        }
        let (si, range) = parse_sheet_range(book, default_idx, part)?;
        if *chosen_sheet.get_or_insert(si) != si {
            return Err(Outcome::failed(t!(
                "All referenced cells must be on the same worksheet"
            )));
        }
        let cells = u64::from(range.row_count()).saturating_mul(u64::from(range.column_count()));
        if cells > cap as u64 || out.len() + cells as usize > cap {
            return Err(Outcome::failed_with(
                t!("Too many cells referenced (maximum {limit})"),
                [("limit", cap.to_string())],
            ));
        }
        for row in range.top_row()..=range.bottom_row() {
            for col in range.left_column()..=range.right_column() {
                if let Ok(addr) = CellAddr::new(row, col)
                    && seen.insert(addr)
                {
                    out.push(addr);
                }
            }
        }
    }
    if out.is_empty() {
        return Err(Outcome::failed(t!("Select at least one cell")));
    }
    Ok((chosen_sheet.unwrap_or(default_idx), out))
}

// ---------------------------------------------------------------- trial calc

struct Trial {
    base: GBook,
    calc: Calc,
}

impl Trial {
    fn new(book: &Workbook, date_system: DateSystem) -> Self {
        let mut base = GBook::new();
        base.sheets.clear();
        base.date_system = if date_system == DateSystem::Y1904 {
            gridcraft_core::DateSystem::D1904
        } else {
            gridcraft_core::DateSystem::D1900
        };
        for sheet in book.sheets() {
            let mut target = GSheet::new(sheet.name());
            for (at, cell) in sheet.cells.iter() {
                if matches!(cell.content, CellContent::Spill { .. }) {
                    continue;
                }
                let mut output = GCell::value(to_grid_value(cell.cached_value()));
                if let CellContent::Formula { source, .. } = &cell.content {
                    output.formula = Some(Arc::new(Formula::new(source)));
                }
                target.set_cell(to_grid_cell(at), output);
            }
            base.sheets.push(Arc::new(target));
        }
        base.names = book
            .names
            .iter()
            .map(|n| gridcraft_model::DefinedName {
                name: n.name.clone(),
                scope: n
                    .scope
                    .and_then(|id| book.sheets().iter().position(|s| s.id() == id)),
                formula: n.formula.clone(),
                comment: n.comment.clone(),
                hidden: n.hidden,
            })
            .collect();
        let mut calc = Calc::new();
        calc.recalc_all(&mut base);
        Self { base, calc }
    }

    fn run(
        &mut self,
        sets: &[(usize, CellRef, GValue)],
        reads: &[(usize, CellRef)],
    ) -> Vec<GValue> {
        let mut wb = self.base.clone();
        let mut keys = Vec::with_capacity(sets.len());
        for (si, c, v) in sets {
            if let Some(sh) = wb.sheet_mut(*si) {
                let style = sh.style_id(*c);
                sh.set_cell(
                    *c,
                    GCell {
                        value: v.clone(),
                        formula: None,
                        style,
                        py: None,
                    },
                );
                keys.push((*si, *c));
            }
        }
        self.calc.cells_changed(&mut wb, &keys);
        reads
            .iter()
            .map(|(si, c)| wb.sheet(*si).map(|s| s.value(*c)).unwrap_or_default())
            .collect()
    }
}

// ---------------------------------------------------------------- goal seek

#[derive(Clone, Copy, Debug, PartialEq)]
struct SeekResult {
    x: f64,
    fx: f64,
    iterations: u32,
    converged: bool,
}

fn seek(x0: f64, f: &mut dyn FnMut(f64) -> f64, max_iter: u32, tol: f64) -> SeekResult {
    let tol = if tol.is_finite() && tol > 0.0 {
        tol
    } else {
        0.001
    };
    let max_iter = max_iter.clamp(1, 10_000);
    let x0 = if x0.is_finite() { x0 } else { 0.0 };
    let f0 = f(x0);
    let mut best = (x0, f0);
    let consider = |best: &mut (f64, f64), x: f64, fx: f64| {
        if fx.is_finite() && (!best.1.is_finite() || fx.abs() < best.1.abs()) {
            *best = (x, fx);
        }
    };
    let done = |best: &(f64, f64), it: u32| SeekResult {
        x: best.0,
        fx: best.1,
        iterations: it,
        converged: best.1.is_finite() && best.1.abs() <= tol,
    };
    if f0.is_finite() && f0.abs() <= tol {
        return done(&best, 0);
    }
    let step0 = if x0 == 0.0 { 0.01 } else { x0.abs() * 0.01 };
    let (mut xa, mut fa) = (x0, f0);
    let mut xb = x0 + step0;
    let mut fb = f(xb);
    let mut it = 1u32;
    consider(&mut best, xb, fb);
    let mut bracket: Option<(f64, f64, f64, f64)> = None;
    let mut slow = 0u32;
    while it < max_iter {
        if fb.is_finite() && fb.abs() <= tol {
            break;
        }
        if bracket.is_none() && fa.is_finite() && fb.is_finite() && (fa < 0.0) != (fb < 0.0) {
            bracket = Some((xa, fa, xb, fb));
        }
        let secant = if fa.is_finite() && fb.is_finite() && fb != fa {
            xb - fb * (xb - xa) / (fb - fa)
        } else {
            f64::NAN
        };
        let next = match bracket {
            Some((lo, _, hi, _)) => {
                let (a, b) = (lo.min(hi), lo.max(hi));
                if slow >= 2 || !(secant > a && secant < b) {
                    (lo + hi) / 2.0
                } else {
                    secant
                }
            }
            None => {
                let span = (xb - xa).abs().max(f64::MIN_POSITIVE);
                if !fb.is_finite() {
                    (xa + xb) / 2.0
                } else if !secant.is_finite() {
                    xb + 2.0 * (xb - xa)
                } else if (secant - xb).abs() > 100.0 * span + 1.0 {
                    xb + (secant - xb).signum() * (100.0 * span + 1.0)
                } else {
                    secant
                }
            }
        };
        if !next.is_finite() {
            break;
        }
        let fnext = f(next);
        it += 1;
        consider(&mut best, next, fnext);
        if let Some((lo, flo, hi, fhi)) = bracket {
            let width = (hi - lo).abs();
            if fnext.is_finite() {
                bracket = Some(if (fnext < 0.0) == (flo < 0.0) {
                    (next, fnext, hi, fhi)
                } else {
                    (lo, flo, next, fnext)
                });
            } else {
                bracket = Some(if flo.abs() < fhi.abs() {
                    (lo, flo, next, fhi)
                } else {
                    (next, flo, hi, fhi)
                });
            }
            if let Some((l, _, h, _)) = bracket {
                let nw = (h - l).abs();
                slow = if nw > width * 0.5 { slow + 1 } else { 0 };
                if nw <= f64::EPSILON * (1.0 + l.abs().max(h.abs())) {
                    break;
                }
            }
        }
        xa = xb;
        fa = fb;
        xb = next;
        fb = fnext;
    }
    done(&best, it)
}

fn goal_seek(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let target_cell = match p.cell("targetCell") {
        Ok(c) => c.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let target_value = match p.number("targetValue") {
        Ok(n) => n.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let changing_cell = match p.cell("changingCell") {
        Ok(c) => c.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let date_system = w.date_system().unwrap_or_default();
    let (book, selection, sheet_id) = match active_book(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet_idx) = book
        .sheets()
        .iter()
        .position(|s| vietcell_model::sheet::name::equal(s.name(), &selection.sheet))
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if !matches!(
        sheet.cells.get(target_cell).content,
        CellContent::Formula { .. }
    ) {
        return Outcome::failed(t!("The target cell must contain a formula"));
    }
    if matches!(
        sheet.cells.get(changing_cell).content,
        CellContent::Formula { .. } | CellContent::Spill { .. }
    ) {
        return Outcome::failed(t!("The changing cell must contain a constant value"));
    }
    let x0 = match sheet.cells.get(changing_cell).cached_value() {
        Value::Number(n) => *n,
        Value::Logical(b) => f64::from(u8::from(*b)),
        _ => 0.0,
    };
    let mut trial = Trial::new(book, date_system);
    let chg_ref = to_grid_cell(changing_cell);
    let tgt_ref = to_grid_cell(target_cell);
    let mut f = |x: f64| -> f64 {
        trial
            .run(
                &[(sheet_idx, chg_ref, GValue::number(x))],
                &[(sheet_idx, tgt_ref)],
            )
            .first()
            .and_then(GValue::as_f64)
            .map(|v| v - target_value)
            .unwrap_or(f64::NAN)
    };
    let result = seek(x0, &mut f, 200, 1e-6);
    if !result.converged || !result.x.is_finite() {
        return Outcome::failed(t!("Goal Seek could not find a solution"));
    }
    let (book, _, sheet_id) = match active_book_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(o) = set_cell_value(sheet, changing_cell, Value::Number(result.x)) {
        return o;
    }
    Outcome::DoneWithContext {
        message: t!("Goal Seek converged to {value} in {iterations} iterations"),
        arguments: vec![
            ("value", result.x.to_string()),
            ("iterations", result.iterations.to_string()),
        ],
        warnings: Vec::new(),
    }
}

// ---------------------------------------------------------------- data table

fn data_table(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let range = match p.range("range") {
        Ok(r) => r.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let row_in = if has_default(p, "rowInput") {
        None
    } else {
        p.cell("rowInput").ok().map(|c| c.value())
    };
    let col_in = if has_default(p, "columnInput") {
        None
    } else {
        p.cell("columnInput").ok().map(|c| c.value())
    };
    if row_in.is_none() && col_in.is_none() {
        return Outcome::failed(t!("Specify at least one input cell for the data table"));
    }
    if range.row_count() < 2 || range.column_count() < 2 {
        return Outcome::failed(t!(
            "Data table range must have at least 2 rows and 2 columns"
        ));
    }
    let body_cells =
        u64::from(range.row_count() - 1).saturating_mul(u64::from(range.column_count() - 1));
    if body_cells > MAX_TABLE_CELLS {
        return Outcome::failed_with(
            t!("Data table exceeds the limit of {limit} cells"),
            [("limit", MAX_TABLE_CELLS.to_string())],
        );
    }
    for input in [row_in, col_in].into_iter().flatten() {
        if range.contains(input) {
            return Outcome::failed(t!("Input cell cannot be inside the data table range"));
        }
    }
    let date_system = w.date_system().unwrap_or_default();
    let (book, selection, sheet_id) = match active_book(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet_idx) = book
        .sheets()
        .iter()
        .position(|s| vietcell_model::sheet::name::equal(s.name(), &selection.sheet))
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let (r0, c0) = (range.top_row(), range.left_column());
    let (r1, c1) = (range.bottom_row(), range.right_column());
    let mut trial = Trial::new(book, date_system);
    let mut out: Vec<(CellAddr, Value)> = Vec::with_capacity(body_cells as usize);
    match (row_in, col_in) {
        (None, Some(ic)) => {
            let ic_ref = to_grid_cell(ic);
            let mut reads = Vec::new();
            for col in c0 + 1..=c1 {
                if let Ok(addr) = CellAddr::new(r0, col) {
                    reads.push((sheet_idx, to_grid_cell(addr)));
                }
            }
            for row in r0 + 1..=r1 {
                let Ok(in_addr) = CellAddr::new(row, c0) else {
                    continue;
                };
                let val = to_grid_value(sheet.cells.get(in_addr).cached_value());
                let vals = trial.run(&[(sheet_idx, ic_ref, val)], &reads);
                for (k, gv) in vals.into_iter().enumerate() {
                    if let Ok(dest) = CellAddr::new(row, c0 + 1 + k as u32) {
                        out.push((dest, from_grid_value(&gv)));
                    }
                }
            }
        }
        (Some(ic), None) => {
            let ic_ref = to_grid_cell(ic);
            let mut reads = Vec::new();
            for row in r0 + 1..=r1 {
                if let Ok(addr) = CellAddr::new(row, c0) {
                    reads.push((sheet_idx, to_grid_cell(addr)));
                }
            }
            for col in c0 + 1..=c1 {
                let Ok(in_addr) = CellAddr::new(r0, col) else {
                    continue;
                };
                let val = to_grid_value(sheet.cells.get(in_addr).cached_value());
                let vals = trial.run(&[(sheet_idx, ic_ref, val)], &reads);
                for (k, gv) in vals.into_iter().enumerate() {
                    if let Ok(dest) = CellAddr::new(r0 + 1 + k as u32, col) {
                        out.push((dest, from_grid_value(&gv)));
                    }
                }
            }
        }
        (Some(rc), Some(cc)) => {
            let rc_ref = to_grid_cell(rc);
            let cc_ref = to_grid_cell(cc);
            let Ok(corner) = CellAddr::new(r0, c0) else {
                return Outcome::failed(t!("Invalid range"));
            };
            let reads = [(sheet_idx, to_grid_cell(corner))];
            for row in r0 + 1..=r1 {
                let Ok(col_in_addr) = CellAddr::new(row, c0) else {
                    continue;
                };
                let cv = to_grid_value(sheet.cells.get(col_in_addr).cached_value());
                for col in c0 + 1..=c1 {
                    let Ok(row_in_addr) = CellAddr::new(r0, col) else {
                        continue;
                    };
                    let rv = to_grid_value(sheet.cells.get(row_in_addr).cached_value());
                    let vals = trial.run(
                        &[(sheet_idx, rc_ref, rv), (sheet_idx, cc_ref, cv.clone())],
                        &reads,
                    );
                    let res = vals.first().map_or(Value::Blank, from_grid_value);
                    if let Ok(dest) = CellAddr::new(row, col) {
                        out.push((dest, res));
                    }
                }
            }
        }
        (None, None) => {
            return Outcome::failed(t!("Specify at least one input cell for the data table"));
        }
    }
    let (book, _, sheet_id) = match active_book_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    for (addr, value) in out {
        if let Err(o) = set_cell_value(sheet, addr, value) {
            return o;
        }
    }
    Outcome::Done
}

// ---------------------------------------------------------------- scenarios

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Scenario {
    name: String,
    sheet: String,
    cells: Vec<String>,
    values: Vec<Json>,
    #[serde(default)]
    comment: String,
}

fn string_literals(f: &str) -> String {
    let mut out = String::new();
    let mut it = f.chars().peekable();
    let mut in_str = false;
    while let Some(c) = it.next() {
        if !in_str {
            if c == '"' {
                in_str = true;
            }
            continue;
        }
        if c == '"' {
            if it.peek() == Some(&'"') {
                it.next();
                out.push('"');
            } else {
                in_str = false;
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn store_json_name(wb: &mut Workbook, name: &str, json_text: Option<&str>, comment: &str) {
    wb.names
        .retain(|n| !(n.scope.is_none() && n.name.eq_ignore_ascii_case(name)));
    let Some(text) = json_text else {
        return;
    };
    let formula = text
        .chars()
        .collect::<Vec<char>>()
        .chunks(250)
        .map(|chunk| {
            format!(
                "\"{}\"",
                chunk.iter().collect::<String>().replace('"', "\"\"")
            )
        })
        .collect::<Vec<_>>()
        .join("&");
    wb.names.push(DefinedName {
        name: name.to_owned(),
        scope: None,
        formula: if formula.is_empty() {
            "\"[]\"".to_owned()
        } else {
            formula
        },
        comment: comment.to_owned(),
        hidden: true,
    });
}

fn load_scenarios(wb: &Workbook) -> Vec<Scenario> {
    let Some(n) = wb
        .names
        .iter()
        .find(|n| n.scope.is_none() && n.name.eq_ignore_ascii_case(SCENARIO_NAME))
    else {
        return Vec::new();
    };
    serde_json::from_str(&string_literals(&n.formula)).unwrap_or_default()
}

fn store_scenarios(wb: &mut Workbook, list: &[Scenario]) {
    if list.is_empty() {
        store_json_name(wb, SCENARIO_NAME, None, "");
        return;
    }
    let text = serde_json::to_string(list).unwrap_or_else(|_| "[]".to_owned());
    store_json_name(
        wb,
        SCENARIO_NAME,
        Some(&text),
        "VietCell Scenario Manager data",
    );
}

fn value_to_json(v: &Value) -> Json {
    match v {
        Value::Blank => Json::Null,
        Value::Number(n) => json!(n),
        Value::Logical(b) => json!(b),
        Value::Text(s) => json!(s.as_str()),
        Value::Error(e) => json!(e.interchange_text()),
    }
}

fn json_to_value(v: &Json) -> Value {
    match v {
        Json::Null => Value::Blank,
        Json::Bool(b) => Value::Logical(*b),
        Json::Number(n) => n.as_f64().map_or(Value::Blank, Value::Number),
        Json::String(s) => {
            if s.is_empty() {
                Value::Blank
            } else if let Some(n) = parse_number_flexible(s) {
                Value::Number(n)
            } else {
                Value::text(s.as_str())
            }
        }
        other => Value::text(other.to_string()),
    }
}

fn parse_scenario_value_list(text: &str, count: usize) -> Result<Vec<Json>, Outcome> {
    let raw_parts: Vec<&str> = if text.contains(';') {
        text.split(';').collect()
    } else if count > 1 && text.contains(',') {
        text.split(',').collect()
    } else {
        vec![text]
    };
    if raw_parts.len() != count {
        return Err(Outcome::failed(t!(
            "The number of values must match the number of changing cells"
        )));
    }
    let mut out = Vec::with_capacity(count);
    for item in raw_parts {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            out.push(Json::Null);
        } else if trimmed.eq_ignore_ascii_case("true") {
            out.push(Json::Bool(true));
        } else if trimmed.eq_ignore_ascii_case("false") {
            out.push(Json::Bool(false));
        } else if let Some(n) = parse_number_flexible(trimmed) {
            out.push(json!(n));
        } else {
            out.push(Json::String(trimmed.to_owned()));
        }
    }
    Ok(out)
}

fn scenario_save(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let name = p
        .text("name")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    if name.is_empty() {
        return Outcome::failed(t!("Scenario name cannot be empty"));
    }
    if name.chars().count() > 255 {
        return Outcome::failed(t!("Scenario name cannot exceed 255 characters"));
    }
    let cells_text = p.text("cells").map(|v| v.value()).unwrap_or_default();
    let values_text = p
        .text("values")
        .map(|v| v.value().trim())
        .unwrap_or_default();
    let comment = p
        .text("comment")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let replace = p.logical("replace").is_ok_and(|v| v.value());

    let (book, selection, sheet_id) = match active_book(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(default_idx) = book
        .sheets()
        .iter()
        .position(|s| vietcell_model::sheet::name::equal(s.name(), &selection.sheet))
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let (si, cells) = match parse_cell_list(book, default_idx, cells_text, MAX_SCENARIO_CELLS) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(target_sheet) = book.sheets().get(si) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let sheet_name = target_sheet.name().to_owned();
    let values = if values_text.is_empty() {
        cells
            .iter()
            .map(|c| value_to_json(target_sheet.cells.get(*c).cached_value()))
            .collect()
    } else {
        match parse_scenario_value_list(values_text, cells.len()) {
            Ok(v) => v,
            Err(o) => return o,
        }
    };
    let cell_names: Vec<String> = cells.iter().map(|c| c.to_a1()).collect();
    let sc = Scenario {
        name: name.clone(),
        sheet: sheet_name.clone(),
        cells: cell_names,
        values,
        comment,
    };

    let _ = sheet_id;
    let mut list = load_scenarios(book);
    if let Some(pos) = list.iter().position(|x| {
        x.name.eq_ignore_ascii_case(&name) && x.sheet.eq_ignore_ascii_case(&sheet_name)
    }) {
        if !replace {
            return Outcome::failed(t!("Scenario name already exists"));
        }
        if let Some(slot) = list.get_mut(pos) {
            *slot = sc;
        }
    } else {
        if list.len() >= MAX_SCENARIOS {
            return Outcome::failed_with(
                t!("A workbook supports at most {limit} scenarios"),
                [("limit", MAX_SCENARIOS.to_string())],
            );
        }
        list.push(sc);
    }

    let (book_mut, _, _) = match active_book_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    store_scenarios(book_mut, &list);
    Outcome::Done
}

fn find_scenario(
    wb: &Workbook,
    active_sheet: &str,
    name: &str,
) -> Result<(Vec<Scenario>, usize), Outcome> {
    let trimmed = name.trim();
    let list = load_scenarios(wb);
    let idx = list
        .iter()
        .position(|x| {
            x.name.eq_ignore_ascii_case(trimmed) && x.sheet.eq_ignore_ascii_case(active_sheet)
        })
        .or_else(|| {
            list.iter()
                .position(|x| x.name.eq_ignore_ascii_case(trimmed))
        })
        .ok_or_else(|| Outcome::failed(t!("Scenario not found")))?;
    Ok((list, idx))
}

fn scenario_apply(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let name = p.text("name").map(|v| v.value()).unwrap_or_default();
    let (book, selection, _) = match active_book(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let (list, idx) = match find_scenario(book, &selection.sheet, name) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sc) = list.get(idx).cloned() else {
        return Outcome::failed(t!("Scenario not found"));
    };
    let Some(target_id) = book.sheet_named(&sc.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("The scenario's worksheet no longer exists"));
    };
    let mut writes = Vec::with_capacity(sc.cells.len());
    for (addr_text, val_json) in sc.cells.iter().zip(&sc.values) {
        let addr = match addr_text.parse::<CellAddr>() {
            Ok(a) => a,
            Err(e) => return Outcome::failed(e.to_string()),
        };
        writes.push((addr, json_to_value(val_json)));
    }
    let (book_mut, _, _) = match active_book_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book_mut.sheet_mut(target_id) else {
        return Outcome::failed(t!("The scenario's worksheet no longer exists"));
    };
    for (addr, value) in writes {
        if let Err(o) = set_cell_value(sheet, addr, value) {
            return o;
        }
    }
    Outcome::Done
}

fn scenario_delete(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let name = p.text("name").map(|v| v.value()).unwrap_or_default();
    let (book, selection, _) = match active_book(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let (mut list, idx) = match find_scenario(book, &selection.sheet, name) {
        Ok(v) => v,
        Err(o) => return o,
    };
    list.remove(idx);
    let (book_mut, _, _) = match active_book_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    store_scenarios(book_mut, &list);
    Outcome::Done
}

// ---------------------------------------------------------------- solver

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rel {
    Le,
    Eq,
    Ge,
    Int,
    Bin,
}

impl Rel {
    fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "<=" | "≤" | "=<" | "le" => Some(Self::Le),
            ">=" | "≥" | "=>" | "ge" => Some(Self::Ge),
            "=" | "==" | "eq" => Some(Self::Eq),
            "int" | "integer" => Some(Self::Int),
            "bin" | "binary" => Some(Self::Bin),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
enum Rhs {
    None,
    Const(f64),
    Cells(Vec<CellAddr>),
}

#[derive(Clone, Debug)]
struct Constraint {
    lhs: Vec<CellAddr>,
    rel: Rel,
    rhs: Rhs,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Goal {
    Max,
    Min,
    Value(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SolverMethod {
    Auto,
    Simplex,
    Grg,
    Evolutionary,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sense {
    Le,
    Ge,
    Eq,
}

#[derive(Clone, Debug)]
struct SolverRow {
    lhs: CellRef,
    sense: Sense,
    rhs: Option<CellRef>,
    rhs_const: f64,
}

#[derive(Clone, Debug)]
enum LpOutcome {
    Solved(Vec<f64>, f64, bool),
    Infeasible,
    Unbounded,
    Limit,
}

struct SolverModel {
    sheet_idx: usize,
    objective: CellAddr,
    goal: Goal,
    vars: Vec<CellAddr>,
    cons: Vec<Constraint>,
    non_negative: bool,
    method: SolverMethod,
    max_evals: u64,
    time_limit: Option<Duration>,
}

fn split_unquoted<'a>(t: &'a str, pat: &str) -> Option<(&'a str, &'a str)> {
    let mut quoted = false;
    for (i, c) in t.char_indices() {
        if c == '\'' {
            quoted = !quoted;
        } else if !quoted && t.get(i..).is_some_and(|rest| rest.starts_with(pat)) {
            return Some((t.get(..i)?, t.get(i.saturating_add(pat.len())..)?));
        }
    }
    None
}

fn split_constraint(t: &str) -> Option<(String, Rel, String)> {
    for op in ["<=", ">=", "=<", "=>", "≤", "≥", "=="] {
        if let Some((a, b)) = split_unquoted(t, op) {
            return Some((a.trim().to_owned(), Rel::parse(op)?, b.trim().to_owned()));
        }
    }
    if let Some((a, b)) = split_unquoted(t, "=") {
        return Some((a.trim().to_owned(), Rel::Eq, b.trim().to_owned()));
    }
    let lower = t.trim().to_ascii_lowercase();
    for (suffix, rel) in [
        ("integer", Rel::Int),
        ("binary", Rel::Bin),
        ("int", Rel::Int),
        ("bin", Rel::Bin),
    ] {
        if let Some(a) = lower.strip_suffix(suffix) {
            let a_trimmed = a.trim();
            return Some((
                t.trim().get(..a_trimmed.len())?.trim().to_owned(),
                rel,
                String::new(),
            ));
        }
    }
    None
}

fn parse_solver_model(
    book: &Workbook,
    active_idx: usize,
    p: &ValidatedParams,
) -> Result<SolverModel, Outcome> {
    let objective = p
        .cell("objective")
        .map(|c| c.value())
        .map_err(|e| Outcome::failed(e.to_string()))?;
    let Some(sh) = book.sheets().get(active_idx) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    if !matches!(sh.cells.get(objective).content, CellContent::Formula { .. }) {
        return Err(Outcome::failed(t!(
            "The objective cell must contain a formula"
        )));
    }
    let goal_str = p
        .text("goal")
        .map(|v| v.value().trim().to_ascii_lowercase())
        .unwrap_or_else(|_| "max".to_owned());
    let goal = match goal_str.as_str() {
        "max" | "maximize" | "maximum" => Goal::Max,
        "min" | "minimize" | "minimum" => Goal::Min,
        "value" | "valueof" | "value of" => {
            let target = p
                .number("value")
                .map(|v| v.value())
                .map_err(|e| Outcome::failed(e.to_string()))?;
            Goal::Value(target)
        }
        _ => return Err(Outcome::failed(t!("Solver goal must be max, min or value"))),
    };

    let vars_text = p.text("variables").map(|v| v.value()).unwrap_or_default();
    let (vsi, vars) = parse_cell_list(book, active_idx, vars_text, MAX_VARS)?;
    if vsi != active_idx {
        return Err(Outcome::failed(t!(
            "All referenced cells must be on the same worksheet"
        )));
    }
    if vars.iter().any(|c| {
        matches!(
            sh.cells.get(*c).content,
            CellContent::Formula { .. } | CellContent::Spill { .. }
        )
    }) {
        return Err(Outcome::failed(t!(
            "Variable cells must contain constant values"
        )));
    }

    let mut cons = Vec::new();
    let mut scalar = 0usize;
    let cons_text = p.text("constraints").map(|v| v.value()).unwrap_or_default();
    for raw in cons_text.split([';', '\n']) {
        let item = raw.trim();
        if item.is_empty() {
            continue;
        }
        if cons.len() >= MAX_CONSTRAINTS {
            return Err(Outcome::failed_with(
                t!("Too many constraints (maximum {limit})"),
                [("limit", MAX_CONSTRAINTS.to_string())],
            ));
        }
        let (lhs_text, rel, rhs_text) = split_constraint(item).ok_or_else(|| {
            Outcome::failed_with(
                t!("Invalid constraint syntax: {constraint}"),
                [("constraint", item.to_owned())],
            )
        })?;
        let (lsi, lhs) = parse_cell_list(book, active_idx, &lhs_text, MAX_CONSTRAINTS)?;
        if lsi != active_idx {
            return Err(Outcome::failed(t!(
                "Constraint cells must be on the objective cell's worksheet"
            )));
        }
        scalar = scalar.saturating_add(lhs.len());
        if scalar > MAX_CONSTRAINTS {
            return Err(Outcome::failed_with(
                t!("Too many constraints (maximum {limit})"),
                [("limit", MAX_CONSTRAINTS.to_string())],
            ));
        }
        if matches!(rel, Rel::Int | Rel::Bin) && lhs.iter().any(|c| !vars.contains(c)) {
            return Err(Outcome::failed(t!(
                "Integer and binary constraints must apply to variable cells"
            )));
        }
        let rhs = match rel {
            Rel::Int | Rel::Bin => Rhs::None,
            _ => {
                let rhs_clean = rhs_text.trim().trim_start_matches('=').trim();
                if let Some(n) = parse_number_flexible(rhs_clean) {
                    Rhs::Const(n)
                } else {
                    let (rsi, cells) =
                        parse_cell_list(book, active_idx, rhs_clean, MAX_CONSTRAINTS)?;
                    if rsi != active_idx {
                        return Err(Outcome::failed(t!(
                            "Constraint cells must be on the objective cell's worksheet"
                        )));
                    }
                    if cells.len() != 1 && cells.len() != lhs.len() {
                        return Err(Outcome::failed(t!(
                            "Both sides of a constraint must have the same size or a single-cell right side"
                        )));
                    }
                    Rhs::Cells(cells)
                }
            }
        };
        cons.push(Constraint { lhs, rel, rhs });
    }

    let non_negative = p.logical("nonNegative").map(|v| v.value()).unwrap_or(true);
    let method_str = p
        .text("method")
        .map(|v| {
            v.value()
                .trim()
                .to_ascii_lowercase()
                .replace([' ', '_', '-'], "")
        })
        .unwrap_or_else(|_| "auto".to_owned());
    let method = match method_str.as_str() {
        "" | "auto" => SolverMethod::Auto,
        "grg" | "grgnonlinear" | "nonlinear" => SolverMethod::Grg,
        "simplex" | "simplexlp" | "lp" | "linear" => SolverMethod::Simplex,
        "evolutionary" | "evo" | "genetic" => SolverMethod::Evolutionary,
        _ => return Err(Outcome::failed(t!("Unknown solver method"))),
    };

    let max_evals = p
        .number("maxIterations")
        .ok()
        .map(|v| v.value())
        .filter(|v| v.is_finite() && *v >= 1.0)
        .map_or(DEFAULT_EVALS, |v| (v as u64).min(MAX_EVALS));

    let time_limit = p
        .number("timeLimitMs")
        .ok()
        .map(|v| v.value())
        .filter(|v| v.is_finite())
        .map(|ms| {
            if ms <= 0.0 {
                Duration::ZERO
            } else {
                Duration::from_secs_f64(ms / 1000.0)
            }
        });

    Ok(SolverModel {
        sheet_idx: active_idx,
        objective,
        goal,
        vars,
        cons,
        non_negative,
        method,
        max_evals,
        time_limit,
    })
}

struct SolverProblem {
    lo: Vec<f64>,
    hi: Vec<f64>,
    integer: Vec<bool>,
    rows: Vec<SolverRow>,
}

fn build_solver_problem(m: &SolverModel) -> SolverProblem {
    let n = m.vars.len();
    let mut lo = vec![f64::NEG_INFINITY; n];
    let mut hi = vec![f64::INFINITY; n];
    let mut has_lower = vec![false; n];
    let mut integer = vec![false; n];
    let mut rows = Vec::new();
    let var_index = |c: &CellAddr| m.vars.iter().position(|v| v == c);
    for c in &m.cons {
        for (k, cell) in c.lhs.iter().enumerate() {
            let j = var_index(cell);
            match c.rel {
                Rel::Int | Rel::Bin => {
                    if let Some(j) = j {
                        if let Some(b) = integer.get_mut(j) {
                            *b = true;
                        }
                        if c.rel == Rel::Bin
                            && let (Some(l), Some(h), Some(hl)) =
                                (lo.get_mut(j), hi.get_mut(j), has_lower.get_mut(j))
                        {
                            *l = l.max(0.0);
                            *h = h.min(1.0);
                            *hl = true;
                        }
                    }
                }
                rel => {
                    let sense = match rel {
                        Rel::Le => Sense::Le,
                        Rel::Ge => Sense::Ge,
                        _ => Sense::Eq,
                    };
                    let (rhs, rhs_const) = match &c.rhs {
                        Rhs::Const(v) => (None, *v),
                        Rhs::Cells(cells) => (
                            cells
                                .get(k)
                                .or_else(|| cells.first())
                                .copied()
                                .map(to_grid_cell),
                            0.0,
                        ),
                        Rhs::None => (None, 0.0),
                    };
                    match (j, rhs) {
                        (Some(j), None) => {
                            if let (Some(l), Some(h), Some(hl)) =
                                (lo.get_mut(j), hi.get_mut(j), has_lower.get_mut(j))
                            {
                                if sense != Sense::Ge {
                                    *h = h.min(rhs_const);
                                }
                                if sense != Sense::Le {
                                    *l = l.max(rhs_const);
                                    *hl = true;
                                }
                            }
                        }
                        _ => rows.push(SolverRow {
                            lhs: to_grid_cell(*cell),
                            sense,
                            rhs,
                            rhs_const,
                        }),
                    }
                }
            }
        }
    }
    if m.non_negative {
        for (l, hl) in lo.iter_mut().zip(&has_lower) {
            if !hl {
                *l = l.max(0.0);
            }
        }
    }
    SolverProblem {
        lo,
        hi,
        integer,
        rows,
    }
}

#[derive(Clone, Debug)]
struct Point {
    f: f64,
    g: Vec<f64>,
}

struct Evaluator {
    trial: Trial,
    sheet_idx: usize,
    vars: Vec<CellRef>,
    objective: CellRef,
    rows: Vec<SolverRow>,
    evals: u64,
    budget: u64,
    #[cfg(not(target_arch = "wasm32"))]
    deadline: Option<std::time::Instant>,
    timed_out: bool,
}

impl Evaluator {
    fn exhausted(&mut self) -> bool {
        if self.evals >= self.budget {
            return true;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(deadline) = self.deadline
            && std::time::Instant::now() >= deadline
        {
            self.timed_out = true;
            return true;
        }
        false
    }

    fn eval(&mut self, x: &[f64]) -> Option<Point> {
        if self.exhausted() {
            return None;
        }
        self.evals += 1;
        let sets: Vec<(usize, CellRef, GValue)> = self
            .vars
            .iter()
            .zip(x)
            .map(|(c, v)| (self.sheet_idx, *c, GValue::number(*v)))
            .collect();
        let mut reads = Vec::with_capacity(1 + 2 * self.rows.len());
        reads.push((self.sheet_idx, self.objective));
        for r in &self.rows {
            reads.push((self.sheet_idx, r.lhs));
            if let Some(c) = r.rhs {
                reads.push((self.sheet_idx, c));
            }
        }
        let vals = self.trial.run(&sets, &reads);
        let mut it = vals.iter().map(grid_as_num);
        let f = it.next().unwrap_or(f64::NAN);
        let mut g = Vec::with_capacity(self.rows.len());
        for r in &self.rows {
            let l = it.next().unwrap_or(f64::NAN);
            let rv = if r.rhs.is_some() {
                it.next().unwrap_or(f64::NAN)
            } else {
                r.rhs_const
            };
            g.push(l - rv);
        }
        Some(Point { f, g })
    }
}

type BoundRow = (Vec<(usize, f64)>, Sense, f64);
type LpRow = (Vec<f64>, Sense, f64);
type Linearized = ((Vec<f64>, f64), Vec<(Vec<f64>, f64)>);

struct VarMapEntry {
    var: usize,
    sign: f64,
}

struct VariableMap {
    columns: Vec<VarMapEntry>,
    offset: Vec<f64>,
    bound_rows: Vec<BoundRow>,
}

struct Tableau {
    rows: Vec<Vec<f64>>,
    basis: Vec<usize>,
    width: usize,
    decision_cols: usize,
    slack_cols: usize,
    artificial_cols: usize,
}

fn map_variables(n: usize, lo: &[f64], hi: &[f64]) -> VariableMap {
    let mut columns = Vec::new();
    let mut offset = vec![0.0; n];
    let mut bound_rows = Vec::new();
    for j in 0..n {
        let lower = lo.get(j).copied().unwrap_or(f64::NEG_INFINITY);
        let upper = hi.get(j).copied().unwrap_or(f64::INFINITY);
        if lower.is_finite() {
            if let Some(value) = offset.get_mut(j) {
                *value = lower;
            }
            columns.push(VarMapEntry { var: j, sign: 1.0 });
            if upper.is_finite() {
                bound_rows.push((vec![(columns.len() - 1, 1.0)], Sense::Le, upper - lower));
            }
        } else if upper.is_finite() {
            if let Some(value) = offset.get_mut(j) {
                *value = upper;
            }
            columns.push(VarMapEntry { var: j, sign: -1.0 });
        } else {
            columns.push(VarMapEntry { var: j, sign: 1.0 });
            columns.push(VarMapEntry { var: j, sign: -1.0 });
        }
    }
    VariableMap {
        columns,
        offset,
        bound_rows,
    }
}

fn normalize_rows(
    rows: &[(Vec<f64>, Sense, f64)],
    bound_rows: Vec<BoundRow>,
    columns: &[VarMapEntry],
    offset: &[f64],
) -> Vec<LpRow> {
    let width = columns.len();
    let mut transformed = Vec::with_capacity(rows.len() + bound_rows.len());
    for (coefficients, sense, rhs) in rows {
        let mut row = vec![0.0; width];
        for (index, mapping) in columns.iter().enumerate() {
            if let Some(value) = row.get_mut(index) {
                *value = coefficients.get(mapping.var).copied().unwrap_or(0.0) * mapping.sign;
            }
        }
        let shift: f64 = coefficients
            .iter()
            .zip(offset)
            .map(|(coefficient, base)| coefficient * base)
            .sum();
        transformed.push((row, *sense, rhs - shift));
    }
    for (entries, sense, rhs) in bound_rows {
        let mut row = vec![0.0; width];
        for (index, value) in entries {
            if let Some(slot) = row.get_mut(index) {
                *slot = value;
            }
        }
        transformed.push((row, sense, rhs));
    }
    transformed
        .into_iter()
        .map(|(row, sense, rhs)| {
            if rhs < 0.0 {
                let flipped_sense = match sense {
                    Sense::Le => Sense::Ge,
                    Sense::Ge => Sense::Le,
                    Sense::Eq => Sense::Eq,
                };
                (row.iter().map(|v| -v).collect(), flipped_sense, -rhs)
            } else {
                (row, sense, rhs)
            }
        })
        .collect()
}

fn build_tableau(
    normalized: &[(Vec<f64>, Sense, f64)],
    decision_cols: usize,
    slack_cols: usize,
    artificial_cols: usize,
) -> Tableau {
    let width = decision_cols + slack_cols + artificial_cols;
    let mut rows = Vec::with_capacity(normalized.len());
    let mut basis = vec![0usize; normalized.len()];
    let (mut slack, mut artificial) = (decision_cols, decision_cols + slack_cols);
    for (i, (coefficients, sense, rhs)) in normalized.iter().enumerate() {
        let mut row = vec![0.0; width + 1];
        for (value, coefficient) in row.iter_mut().zip(coefficients) {
            *value = *coefficient;
        }
        let basic = match sense {
            Sense::Le => {
                if let Some(value) = row.get_mut(slack) {
                    *value = 1.0;
                }
                let basic = slack;
                slack += 1;
                basic
            }
            Sense::Ge => {
                if let Some(value) = row.get_mut(slack) {
                    *value = -1.0;
                }
                slack += 1;
                if let Some(value) = row.get_mut(artificial) {
                    *value = 1.0;
                }
                let basic = artificial;
                artificial += 1;
                basic
            }
            Sense::Eq => {
                if let Some(value) = row.get_mut(artificial) {
                    *value = 1.0;
                }
                let basic = artificial;
                artificial += 1;
                basic
            }
        };
        if let Some(value) = row.get_mut(width) {
            *value = *rhs;
        }
        if let Some(slot) = basis.get_mut(i) {
            *slot = basic;
        }
        rows.push(row);
    }
    Tableau {
        rows,
        basis,
        width,
        decision_cols,
        slack_cols,
        artificial_cols,
    }
}

fn pivot(t: &mut [Vec<f64>], obj: &mut [f64], r: usize, j: usize) {
    let Some(prow) = t.get_mut(r) else {
        return;
    };
    let pv = prow.get(j).copied().unwrap_or(0.0);
    if pv == 0.0 {
        return;
    }
    for v in prow.iter_mut() {
        *v /= pv;
    }
    let prow = prow.clone();
    for (i, row) in t.iter_mut().enumerate() {
        if i == r {
            continue;
        }
        let f = row.get(j).copied().unwrap_or(0.0);
        if f != 0.0 {
            for (v, p) in row.iter_mut().zip(&prow) {
                *v -= f * p;
            }
        }
    }
    let f = obj.get(j).copied().unwrap_or(0.0);
    if f != 0.0 {
        for (v, p) in obj.iter_mut().zip(&prow) {
            *v -= f * p;
        }
    }
}

enum SimplexStep {
    Optimal,
    Unbounded,
    Limit,
}

fn simplex(
    t: &mut [Vec<f64>],
    basis: &mut [usize],
    obj: &mut [f64],
    allowed: &[bool],
    budget: &mut u64,
) -> SimplexStep {
    let n = obj.len().saturating_sub(1);
    let cost = (t.len() as u64 + 1).saturating_mul(n as u64 + 1).max(1);
    let mut stalled = 0u32;
    loop {
        if *budget < cost {
            return SimplexStep::Limit;
        }
        *budget -= cost;
        let bland = stalled > 50;
        let mut enter = None;
        let mut best = -EPS;
        for (j, d) in obj.iter().take(n).enumerate() {
            if !allowed.get(j).copied().unwrap_or(false) || *d >= -EPS {
                continue;
            }
            if bland {
                enter = Some(j);
                break;
            }
            if *d < best {
                best = *d;
                enter = Some(j);
            }
        }
        let Some(j) = enter else {
            return SimplexStep::Optimal;
        };
        let mut leave: Option<(usize, f64)> = None;
        for (i, row) in t.iter().enumerate() {
            let a = row.get(j).copied().unwrap_or(0.0);
            if a <= EPS {
                continue;
            }
            let ratio = row.get(n).copied().unwrap_or(0.0) / a;
            let better = match leave {
                None => true,
                Some((li, lr)) => {
                    ratio < lr - 1e-12 || (ratio <= lr + 1e-12 && basis.get(i) < basis.get(li))
                }
            };
            if better {
                leave = Some((i, ratio));
            }
        }
        let Some((r, ratio)) = leave else {
            return SimplexStep::Unbounded;
        };
        stalled = if ratio <= EPS { stalled + 1 } else { 0 };
        pivot(t, obj, r, j);
        if let Some(b) = basis.get_mut(r) {
            *b = j;
        }
    }
}

fn phase_one(
    tableau: &mut Tableau,
    normalized: &[(Vec<f64>, Sense, f64)],
    budget: &mut u64,
) -> Result<(), LpOutcome> {
    if tableau.artificial_cols == 0 {
        return Ok(());
    }
    let mut objective = vec![0.0; tableau.width + 1];
    for column in tableau.decision_cols + tableau.slack_cols..tableau.width {
        if let Some(value) = objective.get_mut(column) {
            *value = 1.0;
        }
    }
    for (i, row) in tableau.rows.iter().enumerate() {
        if tableau
            .basis
            .get(i)
            .is_some_and(|basic| *basic >= tableau.decision_cols + tableau.slack_cols)
        {
            for (value, coefficient) in objective.iter_mut().zip(row) {
                *value -= coefficient;
            }
        }
    }
    let all = vec![true; tableau.width];
    if matches!(
        simplex(
            &mut tableau.rows,
            &mut tableau.basis,
            &mut objective,
            &all,
            budget
        ),
        SimplexStep::Limit
    ) {
        return Err(LpOutcome::Limit);
    }
    let scale = normalized
        .iter()
        .map(|row| row.2.abs())
        .fold(1.0f64, f64::max);
    if -objective.get(tableau.width).copied().unwrap_or(0.0) > 1e-7 * scale {
        return Err(LpOutcome::Infeasible);
    }
    for i in 0..tableau.rows.len() {
        if tableau
            .basis
            .get(i)
            .is_none_or(|basic| *basic < tableau.decision_cols + tableau.slack_cols)
        {
            continue;
        }
        let pivot_col = tableau.rows.get(i).and_then(|row| {
            (0..tableau.decision_cols + tableau.slack_cols)
                .find(|&column| row.get(column).is_some_and(|value| value.abs() > EPS))
        });
        if let Some(column) = pivot_col {
            pivot(&mut tableau.rows, &mut objective, i, column);
            if let Some(basic) = tableau.basis.get_mut(i) {
                *basic = column;
            }
        }
    }
    Ok(())
}

fn solve_lp(
    c: &[f64],
    rows: &[(Vec<f64>, Sense, f64)],
    lo: &[f64],
    hi: &[f64],
    budget: &mut u64,
) -> LpOutcome {
    if lo.iter().zip(hi).any(|(l, h)| l > h) {
        return LpOutcome::Infeasible;
    }
    let mapping = map_variables(c.len(), lo, hi);
    let VariableMap {
        columns: cols,
        offset,
        bound_rows: extra,
    } = mapping;
    let ny = cols.len();
    let normalized = normalize_rows(rows, extra, &cols, &offset);
    let n_slack = normalized.iter().filter(|row| row.1 != Sense::Eq).count();
    let n_art = normalized.iter().filter(|row| row.1 != Sense::Le).count();
    let mut tableau = build_tableau(&normalized, ny, n_slack, n_art);
    if let Err(outcome) = phase_one(&mut tableau, &normalized, budget) {
        return outcome;
    }
    let Tableau {
        rows: mut t,
        mut basis,
        width,
        decision_cols: ny,
        slack_cols: n_slack,
        ..
    } = tableau;
    let is_art = |column: usize| column >= ny + n_slack && column < width;
    let mut cost = vec![0.0; width + 1];
    for (k, mp) in cols.iter().enumerate() {
        if let Some(v) = cost.get_mut(k) {
            *v = c.get(mp.var).copied().unwrap_or(0.0) * mp.sign;
        }
    }
    let mut obj = cost.clone();
    for (i, row) in t.iter().enumerate() {
        let cb = basis
            .get(i)
            .and_then(|b| cost.get(*b))
            .copied()
            .unwrap_or(0.0);
        if cb != 0.0 {
            for (v, x) in obj.iter_mut().zip(row) {
                *v -= cb * x;
            }
        }
    }
    let allowed: Vec<bool> = (0..width).map(|j| !is_art(j)).collect();
    match simplex(&mut t, &mut basis, &mut obj, &allowed, budget) {
        SimplexStep::Limit => return LpOutcome::Limit,
        SimplexStep::Unbounded => return LpOutcome::Unbounded,
        SimplexStep::Optimal => {}
    }
    let mut y = vec![0.0; width];
    for (i, row) in t.iter().enumerate() {
        if let (Some(b), Some(v)) = (basis.get(i), row.get(width))
            && let Some(e) = y.get_mut(*b)
        {
            *e = *v;
        }
    }
    let mut x = offset;
    for (k, mp) in cols.iter().enumerate() {
        if let Some(e) = x.get_mut(mp.var) {
            *e += mp.sign * y.get(k).copied().unwrap_or(0.0);
        }
    }
    let val: f64 = c.iter().zip(&x).map(|(a, b)| a * b).sum();
    LpOutcome::Solved(x, val, true)
}

fn branch_and_bound(
    lo: &[f64],
    hi: &[f64],
    integer: &[bool],
    max_nodes: usize,
    gap: f64,
    fixed: f64,
    relax: &mut dyn FnMut(&[f64], &[f64]) -> LpOutcome,
) -> LpOutcome {
    let mut stack: Vec<(Vec<f64>, Vec<f64>)> = vec![(lo.to_vec(), hi.to_vec())];
    let mut best: Option<(Vec<f64>, f64)> = None;
    let mut nodes = 0usize;
    let mut limited = false;
    let mut root = true;
    while let Some((l, h)) = stack.pop() {
        if nodes >= max_nodes {
            limited = true;
            break;
        }
        nodes += 1;
        let out = relax(&l, &h);
        let was_root = std::mem::replace(&mut root, false);
        let (x, obj, converged) = match out {
            LpOutcome::Solved(x, obj, c) => (x, obj, c),
            LpOutcome::Unbounded if was_root => return LpOutcome::Unbounded,
            LpOutcome::Limit => {
                limited = true;
                break;
            }
            _ => continue,
        };
        if !converged {
            limited = true;
        }
        if let Some((_, b)) = &best
            && obj >= b - gap * b.abs().max(1e-12) - 1e-9 * (1.0 + b.abs().min((b - fixed).abs()))
        {
            continue;
        }
        let frac = x
            .iter()
            .zip(integer)
            .enumerate()
            .filter(|(_, (_, int))| **int)
            .map(|(j, (v, _))| (j, (v - v.round()).abs()))
            .filter(|(_, f)| *f > 1e-6)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        match frac {
            None => {
                let snapped: Vec<f64> = x
                    .iter()
                    .zip(integer)
                    .map(|(v, int)| if *int { v.round() } else { *v })
                    .collect();
                best = Some((snapped, obj));
            }
            Some((j, _)) => {
                let v = x.get(j).copied().unwrap_or(0.0);
                let (mut down_h, mut up_l) = (h.clone(), l.clone());
                if let Some(e) = down_h.get_mut(j) {
                    *e = e.min(v.floor());
                }
                if let Some(e) = up_l.get_mut(j) {
                    *e = e.max(v.ceil());
                }
                if v - v.floor() < 0.5 {
                    stack.push((up_l, h));
                    stack.push((l, down_h));
                } else {
                    stack.push((l, down_h));
                    stack.push((up_l, h));
                }
            }
        }
    }
    match best {
        Some((x, obj)) => LpOutcome::Solved(x, obj, !limited),
        None if limited => LpOutcome::Limit,
        None => LpOutcome::Infeasible,
    }
}

fn linearize(ev: &mut Evaluator, x0: &[f64]) -> Result<Linearized, &'static str> {
    let n = x0.len();
    let p0 = ev.eval(x0).ok_or("budget")?;
    if !p0.f.is_finite() || p0.g.iter().any(|v| !v.is_finite()) {
        return Err("error");
    }
    let mut cf = vec![0.0; n];
    let mut ga = vec![vec![0.0; n]; p0.g.len()];
    for j in 0..n {
        let mut x = x0.to_vec();
        if let Some(v) = x.get_mut(j) {
            *v += 1.0;
        }
        let p = ev.eval(&x).ok_or("budget")?;
        if let Some(v) = cf.get_mut(j) {
            *v = p.f - p0.f;
        }
        for (row, (gi, g0)) in ga.iter_mut().zip(p.g.iter().zip(&p0.g)) {
            if let Some(v) = row.get_mut(j) {
                *v = gi - g0;
            }
        }
    }
    let dot = |a: &[f64], x: &[f64]| a.iter().zip(x).map(|(p, q)| p * q).sum::<f64>();
    let f_const = p0.f - dot(&cf, x0);
    let rows: Vec<(Vec<f64>, f64)> = ga
        .into_iter()
        .zip(&p0.g)
        .map(|(a, g0)| (a.clone(), g0 - dot(&a, x0)))
        .collect();
    let xt: Vec<f64> = x0
        .iter()
        .enumerate()
        .map(|(j, v)| {
            v + if j % 2 == 0 {
                1.7 + 0.3 * (j % 5) as f64
            } else {
                -0.6 - 0.2 * (j % 3) as f64
            }
        })
        .collect();
    let pt = ev.eval(&xt).ok_or("budget")?;
    let close = |actual: f64, pred: f64, terms: f64| {
        actual.is_finite() && (actual - pred).abs() <= 1e-6 * (1.0 + actual.abs() + terms)
    };
    let terms = |a: &[f64]| a.iter().zip(&xt).map(|(p, q)| (p * q).abs()).sum::<f64>();
    if !close(pt.f, f_const + dot(&cf, &xt), terms(&cf)) {
        return Err("nonlinear");
    }
    for ((a, k), g) in rows.iter().zip(&pt.g) {
        if !close(*g, k + dot(a, &xt), terms(a)) {
            return Err("nonlinear");
        }
    }
    Ok(((cf, f_const), rows))
}

struct SimplexProgram {
    c: Vec<f64>,
    obj_offset: f64,
    rows: Vec<LpRow>,
    work: u64,
}

fn simplex_program(
    ev: &mut Evaluator,
    goal: Goal,
    x0: &[f64],
) -> Result<SimplexProgram, &'static str> {
    let ((cf, f_const), lin) = linearize(ev, x0)?;
    let mut rows: Vec<LpRow> = lin
        .iter()
        .zip(&ev.rows)
        .map(|((a, k), r)| (a.clone(), r.sense, -k))
        .collect();
    let c = match goal {
        Goal::Max => cf.iter().map(|v| -v).collect(),
        Goal::Min => cf.clone(),
        Goal::Value(v) => {
            rows.push((cf.clone(), Sense::Eq, v - f_const));
            vec![0.0; cf.len()]
        }
    };
    let obj_offset = match goal {
        Goal::Max => -f_const,
        Goal::Min => f_const,
        Goal::Value(_) => 0.0,
    };
    let size = (rows.len() as u64 + 2 * x0.len() as u64 + 1)
        * (4 * x0.len() as u64 + 2 * rows.len() as u64 + 1);
    Ok(SimplexProgram {
        c,
        obj_offset,
        rows,
        work: LP_WORK.max(size),
    })
}

fn aug(phi: f64, cons: &[f64], senses: &[Sense], lam: &[f64], mu: f64) -> f64 {
    let mut v = phi;
    for ((c, s), l) in cons.iter().zip(senses).zip(lam) {
        v += match s {
            Sense::Eq => l * c + 0.5 * mu * c * c,
            _ => {
                let t = (l + mu * c).max(0.0);
                (t * t - l * l) / (2.0 * mu)
            }
        };
    }
    v
}

fn shape(p: &Point, rows: &[SolverRow], goal: Goal) -> (f64, Vec<f64>) {
    let phi = match goal {
        Goal::Max => -p.f,
        Goal::Min => p.f,
        Goal::Value(v) => (p.f - v) * (p.f - v),
    };
    let cons =
        p.g.iter()
            .zip(rows)
            .map(|(g, r)| if r.sense == Sense::Ge { -g } else { *g })
            .collect();
    (phi, cons)
}

fn violation(cons: &[f64], senses: &[Sense]) -> f64 {
    cons.iter()
        .zip(senses)
        .map(|(c, s)| if *s == Sense::Eq { c.abs() } else { c.max(0.0) })
        .fold(0.0, f64::max)
}

fn project(x: &mut [f64], lo: &[f64], hi: &[f64]) {
    for ((v, l), h) in x.iter_mut().zip(lo).zip(hi) {
        if *v < *l {
            *v = *l;
        }
        if *v > *h {
            *v = *h;
        }
    }
}

fn nlp(ev: &mut Evaluator, x0: &[f64], lo: &[f64], hi: &[f64], goal: Goal) -> LpOutcome {
    let n = x0.len();
    let rows = ev.rows.clone();
    let senses: Vec<Sense> = rows.iter().map(|r| r.sense).collect();
    let mut x = x0.to_vec();
    project(&mut x, lo, hi);
    let mut lam = vec![0.0; rows.len()];
    let mut mu = 10.0;
    let Some(p) = ev.eval(&x) else {
        return LpOutcome::Limit;
    };
    let (mut phi, mut cons) = shape(&p, &rows, goal);
    if !phi.is_finite() {
        return LpOutcome::Infeasible;
    }
    let phi0 = phi;
    let mut prev_viol = violation(&cons, &senses);
    let mut converged = false;
    let mut out_of_budget = false;
    let mut carried: Option<f64> = None;
    for _outer in 0..40 {
        let lval = |phi: f64, cons: &[f64], lam: &[f64], mu: f64| aug(phi, cons, &senses, lam, mu);
        let grad = |ev: &mut Evaluator, x: &[f64], lam: &[f64], mu: f64| -> Option<Vec<f64>> {
            let mut gr = vec![0.0; n];
            for j in 0..n {
                let xj = x.get(j).copied().unwrap_or(0.0);
                let h = 1e-6 * xj.abs().max(1.0);
                let (l, u) = (
                    lo.get(j).copied().unwrap_or(f64::NEG_INFINITY),
                    hi.get(j).copied().unwrap_or(f64::INFINITY),
                );
                let (a, b) = (
                    if xj - h >= l { xj - h } else { xj },
                    if xj + h <= u { xj + h } else { xj },
                );
                if b <= a {
                    continue;
                }
                let mut xa = x.to_vec();
                let mut xb = x.to_vec();
                if let Some(v) = xa.get_mut(j) {
                    *v = a;
                }
                if let Some(v) = xb.get_mut(j) {
                    *v = b;
                }
                let (pa, ca) = shape(&ev.eval(&xa)?, &rows, goal);
                let (pb, cb) = shape(&ev.eval(&xb)?, &rows, goal);
                let d = (lval(pb, &cb, lam, mu) - lval(pa, &ca, lam, mu)) / (b - a);
                if let Some(v) = gr.get_mut(j) {
                    *v = if d.is_finite() { d } else { 0.0 };
                }
            }
            Some(gr)
        };
        let mut l_cur = lval(phi, &cons, &lam, mu);
        let Some(mut g) = grad(ev, &x, &lam, mu) else {
            out_of_budget = true;
            break;
        };
        let gnorm = g.iter().map(|v| v.abs()).fold(0.0, f64::max);
        let mut alpha = carried.unwrap_or(if gnorm > 0.0 { 1.0 / gnorm } else { 1.0 });
        let mut inner_done = false;
        let mut quiet = 0;
        for _inner in 0..500 {
            let mut accepted = None;
            let mut a = alpha;
            for _ in 0..40 {
                let mut xn: Vec<f64> = x.iter().zip(&g).map(|(v, d)| v - a * d).collect();
                project(&mut xn, lo, hi);
                let Some(pn) = ev.eval(&xn) else {
                    break;
                };
                let (phn, cn) = shape(&pn, &rows, goal);
                let ln = lval(phn, &cn, &lam, mu);
                let decrease: f64 = g
                    .iter()
                    .zip(x.iter().zip(&xn))
                    .map(|(d, (u, v))| d * (u - v))
                    .sum();
                if ln.is_finite() && ln <= l_cur - 1e-4 * decrease {
                    accepted = Some((xn, phn, cn, ln));
                    break;
                }
                a *= 0.25;
            }
            if ev.exhausted() {
                out_of_budget = true;
            }
            let Some((xn, phn, cn, ln)) = accepted else {
                inner_done = true;
                break;
            };
            if phn.abs() > 1e15 * (1.0 + phi0.abs())
                || xn
                    .iter()
                    .zip(x0)
                    .any(|(v, s)| v.abs() > 1e15 * (1.0 + s.abs()))
            {
                return LpOutcome::Unbounded;
            }
            let s: Vec<f64> = xn.iter().zip(&x).map(|(a, b)| a - b).collect();
            let step = s.iter().map(|v| v.abs()).fold(0.0, f64::max);
            let xmax = xn.iter().map(|v| v.abs()).fold(1.0, f64::max);
            let small = step <= 1e-10 * xmax || (l_cur - ln).abs() <= 1e-13 * (1.0 + l_cur.abs());
            quiet = if small { quiet + 1 } else { 0 };
            x = xn;
            phi = phn;
            cons = cn;
            l_cur = ln;
            if quiet >= 3 {
                inner_done = true;
                break;
            }
            let Some(gn) = grad(ev, &x, &lam, mu) else {
                out_of_budget = true;
                break;
            };
            let yv: Vec<f64> = gn.iter().zip(&g).map(|(a, b)| a - b).collect();
            let sy: f64 = s.iter().zip(&yv).map(|(a, b)| a * b).sum();
            let ss: f64 = s.iter().map(|v| v * v).sum();
            alpha = if sy > 0.0 {
                (ss / sy).clamp(1e-12, 1e12)
            } else {
                (a * 4.0).min(1e12)
            };
            g = gn;
            if g.iter().all(|v| *v == 0.0) {
                inner_done = true;
                break;
            }
        }
        carried = Some(alpha);
        if out_of_budget {
            break;
        }
        let viol = violation(&cons, &senses);
        let scale = rows.iter().map(|r| r.rhs_const.abs()).fold(1.0, f64::max);
        if viol <= PRECISION * scale && inner_done {
            converged = true;
            if rows.is_empty() {
                break;
            }
        }
        for ((l, c), s) in lam.iter_mut().zip(&cons).zip(&senses) {
            *l = match s {
                Sense::Eq => *l + mu * c,
                _ => (*l + mu * c).max(0.0),
            };
        }
        if viol > 0.25 * prev_viol {
            mu = (mu * 10.0).min(1e10);
        }
        if converged && viol <= PRECISION * scale * 1e-2 {
            break;
        }
        prev_viol = viol;
        converged = false;
    }
    let viol = violation(&cons, &senses);
    let scale = rows.iter().map(|r| r.rhs_const.abs()).fold(1.0, f64::max);
    if viol > PRECISION * scale * 10.0 {
        return if out_of_budget {
            LpOutcome::Limit
        } else {
            LpOutcome::Infeasible
        };
    }
    LpOutcome::Solved(
        x,
        phi,
        (converged || viol <= PRECISION * scale) && !out_of_budget,
    )
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x2545_F491_4F6C_DD1D)
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn uniform(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn between(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.uniform()
    }
    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            usize::try_from(self.next() % n as u64).unwrap_or(0)
        }
    }
    fn normal(&mut self) -> f64 {
        let u = self.uniform().max(f64::MIN_POSITIVE);
        (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * self.uniform()).cos()
    }
}

#[derive(Clone, Debug)]
struct EvoMember {
    x: Vec<f64>,
    phi: f64,
    viol: f64,
}

impl EvoMember {
    fn better(&self, o: &Self, tol: f64) -> bool {
        match (self.viol <= tol, o.viol <= tol) {
            (true, false) => true,
            (false, true) => false,
            (true, true) => self.phi < o.phi,
            (false, false) => self.viol < o.viol,
        }
    }
}

fn evolutionary(
    ev: &mut Evaluator,
    x0: &[f64],
    lo: &[f64],
    hi: &[f64],
    integer: &[bool],
    goal: Goal,
) -> LpOutcome {
    let rows = ev.rows.clone();
    let senses: Vec<Sense> = rows.iter().map(|r| r.sense).collect();
    let scale = rows.iter().map(|r| r.rhs_const.abs()).fold(1.0, f64::max);
    let tol = PRECISION * scale;
    let mut start = x0.to_vec();
    project(&mut start, lo, hi);
    let blo: Vec<f64> = lo
        .iter()
        .zip(&start)
        .map(|(l, s)| if l.is_finite() { *l } else { s - 100.0 })
        .collect();
    let bhi: Vec<f64> = hi
        .iter()
        .zip(&start)
        .map(|(h, s)| if h.is_finite() { *h } else { s + 100.0 })
        .collect();
    let no_integer = blo
        .iter()
        .zip(&bhi)
        .zip(integer)
        .any(|((l, h), int)| *int && l.ceil() > h.floor());
    if blo.iter().zip(&bhi).any(|(l, h)| l > h) || no_integer {
        return LpOutcome::Infeasible;
    }
    let span: Vec<f64> = blo
        .iter()
        .zip(&bhi)
        .map(|(l, h)| (h - l).max(1e-9))
        .collect();
    let repair = |x: &mut [f64]| {
        for (j, v) in x.iter_mut().enumerate() {
            let (l, h) = (
                blo.get(j).copied().unwrap_or(0.0),
                bhi.get(j).copied().unwrap_or(0.0),
            );
            *v = if v.is_finite() { v.clamp(l, h) } else { l };
            if integer.get(j).copied().unwrap_or(false) {
                *v = v.round().clamp(l.ceil(), h.floor());
            }
        }
    };
    let score = |ev: &mut Evaluator, x: Vec<f64>| -> Option<EvoMember> {
        let p = ev.eval(&x)?;
        let (phi, cons) = shape(&p, &rows, goal);
        let viol = violation(&cons, &senses);
        let phi = if phi.is_finite() { phi } else { f64::INFINITY };
        let viol = if viol.is_finite() && cons.iter().all(|c| c.is_finite()) {
            viol
        } else {
            f64::INFINITY
        };
        Some(EvoMember { x, phi, viol })
    };
    let mut rng = Rng::new(0);
    let size = 100usize.clamp(MIN_POPULATION, MAX_POPULATION);
    let mut pop: Vec<EvoMember> = Vec::with_capacity(size);
    repair(&mut start);
    let mut next_x = Some(start);
    while pop.len() < size {
        let x = next_x.take().unwrap_or_else(|| {
            let mut x: Vec<f64> = blo
                .iter()
                .zip(&bhi)
                .map(|(l, h)| rng.between(*l, *h))
                .collect();
            repair(&mut x);
            x
        });
        match score(ev, x) {
            Some(m) => pop.push(m),
            None => break,
        }
    }
    let mut best: Option<EvoMember> = None;
    for m in &pop {
        if best.as_ref().is_none_or(|b| m.better(b, tol)) {
            best = Some(m.clone());
        }
    }
    let mut last_improved = 0u64;
    let mut generation = 0u64;
    let mut converged = false;
    'search: while pop.len() == size {
        let Some(b) = best.clone() else { break };
        let close = pop
            .iter()
            .filter(|m| m.viol <= tol && (m.phi - b.phi).abs() <= 1e-4 * b.phi.abs().max(1.0))
            .count();
        if b.viol <= tol && generation >= 5 && close * 100 >= size * 99 {
            converged = true;
            break;
        }
        if generation.saturating_sub(last_improved) >= 50 {
            converged = true;
            break;
        }
        let mut next = Vec::with_capacity(size);
        next.push(b.clone());
        while next.len() < size {
            let mut parent = || {
                let (i, k) = (rng.below(size), rng.below(size));
                match (pop.get(i), pop.get(k)) {
                    (Some(p), Some(q)) => Some(if q.better(p, tol) {
                        q.x.clone()
                    } else {
                        p.x.clone()
                    }),
                    _ => None,
                }
            };
            let (Some(pa), Some(pb)) = (parent(), parent()) else {
                break 'search;
            };
            let mut x: Vec<f64> = pa
                .iter()
                .zip(&pb)
                .zip(&span)
                .map(|((a, c), w)| {
                    let mut v = a + rng.between(-0.25, 1.25) * (c - a);
                    if rng.uniform() < 0.075 {
                        v += 0.1 * w * rng.normal();
                    }
                    v
                })
                .collect();
            repair(&mut x);
            match score(ev, x) {
                Some(m) => next.push(m),
                None => break 'search,
            }
        }
        generation += 1;
        for m in &next {
            let Some(cur) = &best else { continue };
            if m.better(cur, tol) {
                let improved = cur.viol > tol || cur.phi - m.phi > 1e-9 * cur.phi.abs().max(1.0);
                best = Some(m.clone());
                if improved {
                    last_improved = generation;
                }
            }
        }
        pop = next;
    }
    match best {
        Some(b) if b.viol <= tol => LpOutcome::Solved(b.x, b.phi, converged),
        Some(_) if ev.exhausted() => LpOutcome::Limit,
        Some(_) => LpOutcome::Infeasible,
        None => LpOutcome::Limit,
    }
}

fn solver_run(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let date_system = w.date_system().unwrap_or_default();
    let (book, selection, sheet_id) = match active_book(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet_idx) = book
        .sheets()
        .iter()
        .position(|s| vietcell_model::sheet::name::equal(s.name(), &selection.sheet))
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let model = match parse_solver_model(book, sheet_idx, p) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let prob = build_solver_problem(&model);
    if prob.lo.iter().zip(&prob.hi).any(|(l, h)| l > h) {
        return Outcome::failed(t!("Constraints conflict, no feasible solution"));
    }
    let Some(sh) = book.sheet(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let x0: Vec<f64> = model
        .vars
        .iter()
        .map(|c| match sh.cells.get(*c).cached_value() {
            Value::Number(n) if n.is_finite() => *n,
            Value::Logical(b) => f64::from(u8::from(*b)),
            _ => 0.0,
        })
        .collect();

    #[cfg(not(target_arch = "wasm32"))]
    let deadline = model.time_limit.map(|d| std::time::Instant::now() + d);

    let mut ev = Evaluator {
        trial: Trial::new(book, date_system),
        sheet_idx: model.sheet_idx,
        vars: model.vars.iter().copied().map(to_grid_cell).collect(),
        objective: to_grid_cell(model.objective),
        rows: prob.rows,
        evals: 0,
        budget: model.max_evals,
        #[cfg(not(target_arch = "wasm32"))]
        deadline,
        timed_out: false,
    };

    let any_int = prob.integer.iter().any(|b| *b);
    let mut not_linear = false;
    let mut used_method = "GRG Nonlinear";

    let outcome = match model.method {
        SolverMethod::Simplex => match simplex_program(&mut ev, model.goal, &x0) {
            Err("nonlinear") | Err("error") => {
                not_linear = true;
                LpOutcome::Infeasible
            }
            Err(_) => LpOutcome::Limit,
            Ok(SimplexProgram {
                c,
                obj_offset,
                rows,
                mut work,
            }) => {
                used_method = "Simplex LP";
                let mut relax = |l: &[f64], h: &[f64]| match solve_lp(&c, &rows, l, h, &mut work) {
                    LpOutcome::Solved(x, val, converged) => {
                        LpOutcome::Solved(x, val + obj_offset, converged)
                    }
                    other => other,
                };
                let fixed = obj_offset
                    + c.iter()
                        .zip(prob.lo.iter().zip(&prob.hi))
                        .filter(|(_, (l, h))| l == h)
                        .map(|(c, (l, _))| c * l)
                        .sum::<f64>();
                if any_int {
                    branch_and_bound(
                        &prob.lo,
                        &prob.hi,
                        &prob.integer,
                        MAX_NODES_LP,
                        0.0,
                        fixed,
                        &mut relax,
                    )
                } else {
                    relax(&prob.lo, &prob.hi)
                }
            }
        },
        SolverMethod::Auto => match simplex_program(&mut ev, model.goal, &x0) {
            Ok(SimplexProgram {
                c,
                obj_offset,
                rows,
                mut work,
            }) => {
                used_method = "Simplex LP";
                let mut relax = |l: &[f64], h: &[f64]| match solve_lp(&c, &rows, l, h, &mut work) {
                    LpOutcome::Solved(x, val, converged) => {
                        LpOutcome::Solved(x, val + obj_offset, converged)
                    }
                    other => other,
                };
                let fixed = obj_offset
                    + c.iter()
                        .zip(prob.lo.iter().zip(&prob.hi))
                        .filter(|(_, (l, h))| l == h)
                        .map(|(c, (l, _))| c * l)
                        .sum::<f64>();
                if any_int {
                    branch_and_bound(
                        &prob.lo,
                        &prob.hi,
                        &prob.integer,
                        MAX_NODES_LP,
                        0.0,
                        fixed,
                        &mut relax,
                    )
                } else {
                    relax(&prob.lo, &prob.hi)
                }
            }
            Err("budget") => LpOutcome::Limit,
            Err(_) if ev.timed_out => LpOutcome::Limit,
            Err(_) => {
                used_method = "GRG Nonlinear";
                if any_int {
                    let mut relax = |l: &[f64], h: &[f64]| {
                        let mut start = x0.clone();
                        project(&mut start, l, h);
                        nlp(&mut ev, &start, l, h, model.goal)
                    };
                    branch_and_bound(
                        &prob.lo,
                        &prob.hi,
                        &prob.integer,
                        MAX_NODES_NLP,
                        0.0,
                        0.0,
                        &mut relax,
                    )
                } else {
                    nlp(&mut ev, &x0, &prob.lo, &prob.hi, model.goal)
                }
            }
        },
        SolverMethod::Grg => {
            used_method = "GRG Nonlinear";
            if any_int {
                let mut relax = |l: &[f64], h: &[f64]| {
                    let mut start = x0.clone();
                    project(&mut start, l, h);
                    nlp(&mut ev, &start, l, h, model.goal)
                };
                branch_and_bound(
                    &prob.lo,
                    &prob.hi,
                    &prob.integer,
                    MAX_NODES_NLP,
                    0.0,
                    0.0,
                    &mut relax,
                )
            } else {
                nlp(&mut ev, &x0, &prob.lo, &prob.hi, model.goal)
            }
        }
        SolverMethod::Evolutionary => {
            used_method = "Evolutionary";
            evolutionary(&mut ev, &x0, &prob.lo, &prob.hi, &prob.integer, model.goal)
        }
    };

    if not_linear {
        return Outcome::failed(t!("Model is not linear for Simplex LP"));
    }
    if ev.timed_out {
        return Outcome::failed(t!("Solver reached time limit"));
    }

    match outcome {
        LpOutcome::Solved(solution, _, true) => {
            let evals = ev.evals;
            let (book_mut, _, sheet_id) = match active_book_mut(w) {
                Ok(v) => v,
                Err(o) => return o,
            };
            let Some(sheet) = book_mut.sheet_mut(sheet_id) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            for (addr, val) in model.vars.iter().zip(&solution) {
                if let Err(o) = set_cell_value(sheet, *addr, Value::Number(*val)) {
                    return o;
                }
            }
            let message = if used_method == "Simplex LP" {
                t!("Solver status: optimal ({method}, {evaluations} evaluations)")
            } else {
                t!("Solver status: converged ({method}, {evaluations} evaluations)")
            };
            Outcome::DoneWithContext {
                message,
                arguments: vec![
                    ("method", used_method.to_owned()),
                    ("evaluations", evals.to_string()),
                ],
                warnings: Vec::new(),
            }
        }
        LpOutcome::Solved(_, _, false) | LpOutcome::Limit => {
            Outcome::failed(t!("Solver reached iteration limit"))
        }
        LpOutcome::Infeasible => Outcome::failed(t!("Constraints conflict, no feasible solution")),
        LpOutcome::Unbounded => Outcome::failed(t!("Objective is unbounded")),
    }
}

// ---------------------------------------------------------------- descriptive statistics

fn analysis_describe(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let range = match p.range("range") {
        Ok(r) => r.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let total_cells = u64::from(range.row_count()).saturating_mul(u64::from(range.column_count()));
    if total_cells > MAX_DESCRIBE_CELLS {
        return Outcome::failed_with(
            t!("Input range exceeds the limit of {limit} cells"),
            [("limit", MAX_DESCRIBE_CELLS.to_string())],
        );
    }
    let labels = p.logical("labels").is_ok_and(|v| v.value());
    let explicit_dest = if has_default(p, "destination") {
        None
    } else {
        p.cell("destination").ok().map(|c| c.value())
    };
    let (book, _, sheet_id) = match active_book(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let dest = match explicit_dest {
        Some(c) => c,
        None => {
            let col = range.right_column().saturating_add(2).min(MAX_COLUMN);
            match CellAddr::new(range.top_row(), col) {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            }
        }
    };

    let data_start_row = range.top_row() + u32::from(labels);
    let mut columns: Vec<(String, Vec<f64>)> = Vec::new();
    for (offset, col) in (range.left_column()..=range.right_column()).enumerate() {
        let mut nums = Vec::new();
        if data_start_row <= range.bottom_row() {
            for row in data_start_row..=range.bottom_row() {
                if let Ok(addr) = CellAddr::new(row, col)
                    && let Value::Number(n) = sheet.cells.get(addr).cached_value()
                    && n.is_finite()
                {
                    nums.push(*n);
                }
            }
        }
        if nums.is_empty() {
            continue;
        }
        let header = if labels
            && let Ok(h_addr) = CellAddr::new(range.top_row(), col)
            && !matches!(sheet.cells.get(h_addr).cached_value(), Value::Blank)
        {
            vietcell_model::display::plain(sheet.cells.get(h_addr).cached_value())
        } else {
            format!("Cột {}", offset + 1)
        };
        columns.push((header, nums));
    }

    if columns.is_empty() {
        return Outcome::failed(t!("Range contains no numeric values"));
    }

    let needed_cols = u64::from(dest.column()) + (columns.len() as u64) * 2 - 1;
    let needed_rows = u64::from(dest.row()) + 5;
    if needed_cols > u64::from(MAX_COLUMN) || needed_rows > u64::from(MAX_ROW) {
        return Outcome::failed(t!("Descriptive statistics output exceeds worksheet bounds"));
    }

    let mut writes: Vec<(CellAddr, Value)> = Vec::new();
    for (idx, (header, nums)) in columns.iter().enumerate() {
        let col_l = dest.column() + (idx as u32) * 2;
        let col_v = col_l + 1;
        let count = nums.len() as f64;
        let sum: f64 = nums.iter().sum();
        let mean = sum / count;
        let min = nums.iter().copied().fold(f64::INFINITY, f64::min);
        let max = nums.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let std_dev = if nums.len() < 2 {
            Value::Error(CellError::DivisionByZero)
        } else {
            let ss: f64 = nums.iter().map(|v| (v - mean) * (v - mean)).sum();
            Value::Number((ss / (count - 1.0)).sqrt())
        };
        let rows_data = [
            (0u32, header.as_str(), Value::Blank),
            (1u32, "Số lượng", Value::Number(count)),
            (2u32, "Trung bình", Value::Number(mean)),
            (3u32, "Độ lệch chuẩn mẫu", std_dev),
            (4u32, "Nhỏ nhất", Value::Number(min)),
            (5u32, "Lớn nhất", Value::Number(max)),
        ];
        for (r_off, label, val) in rows_data {
            if let Ok(a_label) = CellAddr::new(dest.row() + r_off, col_l) {
                writes.push((a_label, Value::text(label)));
            }
            if !matches!(val, Value::Blank)
                && let Ok(a_val) = CellAddr::new(dest.row() + r_off, col_v)
            {
                writes.push((a_val, val));
            }
        }
    }

    let (book_mut, _, sheet_id) = match active_book_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book_mut.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    for (addr, value) in writes {
        if let Err(o) = set_cell_value(sheet, addr, value) {
            return o;
        }
    }
    Outcome::Done
}

// ---------------------------------------------------------------- consolidate

#[derive(Clone, Copy, Debug, Default)]
struct Agg {
    count: u64,
    nums: u64,
    sum: f64,
    product: f64,
    min: f64,
    max: f64,
    error: Option<CellError>,
}

impl Agg {
    fn add(&mut self, v: &Value) {
        if matches!(v, Value::Blank) {
            return;
        }
        self.count += 1;
        match v {
            Value::Number(n) => {
                if self.nums == 0 {
                    self.min = *n;
                    self.max = *n;
                    self.product = 1.0;
                }
                self.nums += 1;
                self.sum += n;
                self.product *= n;
                self.min = self.min.min(*n);
                self.max = self.max.max(*n);
            }
            Value::Error(e) if self.error.is_none() => self.error = Some(*e),
            _ => {}
        }
    }

    fn result(&self, func: &str) -> Value {
        if func == "count" {
            return Value::Number(self.count as f64);
        }
        if matches!(func, "countNums" | "countnums") {
            return Value::Number(self.nums as f64);
        }
        if let Some(e) = self.error {
            return Value::Error(e);
        }
        match func {
            "average" => {
                if self.nums == 0 {
                    Value::Error(CellError::DivisionByZero)
                } else {
                    Value::Number(self.sum / self.nums as f64)
                }
            }
            "max" => Value::Number(if self.nums == 0 { 0.0 } else { self.max }),
            "min" => Value::Number(if self.nums == 0 { 0.0 } else { self.min }),
            "product" => Value::Number(if self.nums == 0 { 0.0 } else { self.product }),
            _ => Value::Number(self.sum),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum ConsolidateKey {
    Pos(u32),
    Label(String),
}

fn consolidate_formula_name(func: &str) -> &'static str {
    match func {
        "count" => "COUNTA",
        "countNums" | "countnums" => "COUNT",
        "average" => "AVERAGE",
        "max" => "MAX",
        "min" => "MIN",
        "product" => "PRODUCT",
        _ => "SUM",
    }
}

fn data_consolidate(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let sources_text = p.text("sources").map(|v| v.value()).unwrap_or_default();
    let srcs: Vec<String> = sources_text
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    if srcs.is_empty() {
        return Outcome::failed(t!("No source ranges selected to consolidate"));
    }
    if srcs.len() > MAX_CONSOLIDATE_SOURCES {
        return Outcome::failed_with(
            t!("Too many source ranges (maximum {limit})"),
            [("limit", MAX_CONSOLIDATE_SOURCES.to_string())],
        );
    }

    let func = p
        .text("function")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_else(|_| "sum".to_owned());
    let func_str = if func.is_empty() {
        "sum"
    } else {
        func.as_str()
    };
    if ![
        "sum",
        "count",
        "countNums",
        "countnums",
        "average",
        "max",
        "min",
        "product",
    ]
    .contains(&func_str)
    {
        return Outcome::failed(t!("Unknown consolidation function"));
    }

    let by_labels = p.logical("byLabels").is_ok_and(|v| v.value());
    // A stated topRow/leftColumn decides whether that edge holds labels, even with byLabels;
    // an edge whose option is not stated follows byLabels.
    let edge = |name: &str| {
        if has_default(p, name) {
            by_labels
        } else {
            p.logical(name).is_ok_and(|v| v.value())
        }
    };
    // byLabels with no edge chosen still means both: the dialog always submits both edge boxes,
    // so ticking only "Consolidate by labels" arrives as topRow=false leftColumn=false.
    let (top, left) = match (edge("topRow"), edge("leftColumn")) {
        (false, false) if by_labels => (true, true),
        edges => edges,
    };
    // COUNTA counts text; every other function expects numbers and leaves text out.
    let counts_text = func_str == "count";
    let create_links = p.logical("createLinks").is_ok_and(|v| v.value());

    let (book, selection, dest_sheet_id) = match active_book(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(dest_idx) = book
        .sheets()
        .iter()
        .position(|s| vietcell_model::sheet::name::equal(s.name(), &selection.sheet))
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let dest = if has_default(p, "destination") {
        selection.active_cell
    } else {
        match p.cell("destination") {
            Ok(c) => c.value(),
            Err(e) => return Outcome::failed(e.to_string()),
        }
    };

    let mut row_keys: Vec<ConsolidateKey> = Vec::new();
    let mut col_keys: Vec<ConsolidateKey> = Vec::new();
    let mut row_index: HashMap<ConsolidateKey, usize> = HashMap::new();
    let mut col_index: HashMap<ConsolidateKey, usize> = HashMap::new();
    let mut row_label: HashMap<ConsolidateKey, String> = HashMap::new();
    let mut col_label: HashMap<ConsolidateKey, String> = HashMap::new();
    let mut aggs: HashMap<(usize, usize), Agg> = HashMap::new();
    let mut linked_refs: HashMap<(usize, usize), Vec<(usize, CellAddr)>> = HashMap::new();
    let mut total: u64 = 0;
    // For each label (column labels `true`, row labels `false`), the sources it appears in, to
    // report labels missing from some sources.
    let mut label_sources: HashMap<(bool, ConsolidateKey), (String, HashSet<usize>)> =
        HashMap::new();
    let mut used_sources = 0usize;
    let mut skipped_text: Vec<String> = Vec::new();

    let index_of = |keys: &mut Vec<ConsolidateKey>,
                    index: &mut HashMap<ConsolidateKey, usize>,
                    k: ConsolidateKey| {
        *index.entry(k).or_insert_with_key(|k| {
            keys.push(k.clone());
            keys.len() - 1
        })
    };

    for src in &srcs {
        let (si, r) = match parse_sheet_range(book, dest_idx, src) {
            Ok(v) => v,
            Err(o) => return o,
        };
        let count = u64::from(r.row_count()).saturating_mul(u64::from(r.column_count()));
        total = total.saturating_add(count);
        if total > MAX_CONSOLIDATE_CELLS {
            return Outcome::failed(t!("Consolidation sources exceed the maximum cell limit"));
        }
        if si == dest_idx && r.contains(dest) {
            return Outcome::failed(t!("A source reference overlaps the destination"));
        }
        let Some(sh) = book.sheets().get(si) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        let r0 = r.top_row() + u32::from(top);
        let c0 = r.left_column() + u32::from(left);
        if r0 > r.bottom_row() || c0 > r.right_column() {
            continue;
        }
        let source_no = used_sources;
        used_sources += 1;
        let label_at = |row: u32, col: u32| -> String {
            CellAddr::new(row, col)
                .ok()
                .map(|a| {
                    vietcell_model::display::plain(sh.cells.get(a).cached_value())
                        .trim()
                        .to_owned()
                })
                .unwrap_or_default()
        };
        let mut cols: Vec<(u32, usize)> = Vec::new();
        for col in c0..=r.right_column() {
            let k = if top {
                let l = label_at(r.top_row(), col);
                if l.is_empty() {
                    continue;
                }
                let k = ConsolidateKey::Label(l.to_lowercase());
                label_sources
                    .entry((true, k.clone()))
                    .or_insert_with(|| (l.clone(), HashSet::new()))
                    .1
                    .insert(source_no);
                col_label.entry(k.clone()).or_insert(l);
                k
            } else {
                ConsolidateKey::Pos(col - c0)
            };
            cols.push((col, index_of(&mut col_keys, &mut col_index, k)));
        }
        for row in r0..=r.bottom_row() {
            let k = if left {
                let l = label_at(row, r.left_column());
                if l.is_empty() {
                    continue;
                }
                let k = ConsolidateKey::Label(l.to_lowercase());
                label_sources
                    .entry((false, k.clone()))
                    .or_insert_with(|| (l.clone(), HashSet::new()))
                    .1
                    .insert(source_no);
                row_label.entry(k.clone()).or_insert(l);
                k
            } else {
                ConsolidateKey::Pos(row - r0)
            };
            let ri = index_of(&mut row_keys, &mut row_index, k);
            for (col, ci) in &cols {
                if let Ok(addr) = CellAddr::new(row, *col) {
                    let val = sh.cells.get(addr).cached_value();
                    if create_links {
                        linked_refs.entry((ri, *ci)).or_default().push((si, addr));
                    }
                    // Text in a value cell is left out of the result and reported, not coerced
                    // to 0; a cell that only ever receives text stays empty.
                    if !counts_text && matches!(val, Value::Text(_)) {
                        let at = addr.to_a1();
                        skipped_text.push(if si == dest_idx {
                            at
                        } else {
                            format!("{}!{at}", gridcraft_formula::quote_sheet(sh.name()))
                        });
                        continue;
                    }
                    aggs.entry((ri, *ci)).or_default().add(val);
                }
            }
        }
    }

    let out_r0 = dest.row() + u32::from(top);
    let out_c0 = dest.column() + u32::from(left);
    if u64::from(out_r0) + row_keys.len() as u64 - 1 > u64::from(MAX_ROW)
        || u64::from(out_c0) + col_keys.len() as u64 - 1 > u64::from(MAX_COLUMN)
    {
        return Outcome::failed(t!("Consolidated data does not fit within the worksheet"));
    }

    enum OutputItem {
        Val(Value),
        Formula(String),
    }

    let mut writes: Vec<(CellAddr, OutputItem)> = Vec::new();
    if top {
        for (ci, k) in col_keys.iter().enumerate() {
            if let Ok(addr) = CellAddr::new(dest.row(), out_c0 + ci as u32) {
                let text = col_label.get(k).cloned().unwrap_or_default();
                writes.push((addr, OutputItem::Val(Value::text(text))));
            }
        }
    }
    if left {
        for (ri, k) in row_keys.iter().enumerate() {
            if let Ok(addr) = CellAddr::new(out_r0 + ri as u32, dest.column()) {
                let text = row_label.get(k).cloned().unwrap_or_default();
                writes.push((addr, OutputItem::Val(Value::text(text))));
            }
        }
    }

    let sheet_names: Vec<String> = book.sheets().iter().map(|s| s.name().to_owned()).collect();
    let fn_name = consolidate_formula_name(func_str);
    for ri in 0..row_keys.len() {
        for ci in 0..col_keys.len() {
            let Ok(addr) = CellAddr::new(out_r0 + ri as u32, out_c0 + ci as u32) else {
                continue;
            };
            if create_links {
                let refs = linked_refs.get(&(ri, ci)).map(Vec::as_slice).unwrap_or(&[]);
                if !refs.is_empty() {
                    let arg_strs: Vec<String> = refs
                        .iter()
                        .map(|(si, a)| {
                            if *si == dest_idx {
                                a.to_a1()
                            } else {
                                let name = sheet_names.get(*si).map(String::as_str).unwrap_or("");
                                format!("{}!{}", gridcraft_formula::quote_sheet(name), a.to_a1())
                            }
                        })
                        .collect();
                    writes.push((
                        addr,
                        OutputItem::Formula(format!("{fn_name}({})", arg_strs.join(","))),
                    ));
                }
            } else {
                let v = aggs
                    .get(&(ri, ci))
                    .map(|a| {
                        if a.count == 0 {
                            Value::Blank
                        } else {
                            a.result(func_str)
                        }
                    })
                    .unwrap_or(Value::Blank);
                if !matches!(v, Value::Blank) {
                    writes.push((addr, OutputItem::Val(v)));
                }
            }
        }
    }

    let (book_mut, _, _) = match active_book_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book_mut.sheet_mut(dest_sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    for (addr, item) in writes {
        match item {
            OutputItem::Val(v) => {
                if let Err(o) = set_cell_value(sheet, addr, v) {
                    return o;
                }
            }
            OutputItem::Formula(src) => {
                if let Err(o) = set_cell_formula(sheet, addr, src) {
                    return o;
                }
            }
        }
    }
    let mut partial: Vec<String> = label_sources
        .into_values()
        .filter(|(_, seen)| seen.len() < used_sources)
        .map(|(label, _)| label)
        .collect();
    partial.sort();
    partial.dedup();
    let mut warnings: Vec<outcome::Warning> = partial
        .iter()
        .take(MAX_CONSOLIDATE_REPORTED)
        .map(|l| outcome::Warning::about(t!("This label appears in only some sources"), l.clone()))
        .collect();
    warnings.extend(
        skipped_text
            .iter()
            .take(MAX_CONSOLIDATE_REPORTED)
            .map(|at| {
                outcome::Warning::about(
                    t!("Non-numeric cell left out of the consolidation"),
                    at.clone(),
                )
            }),
    );
    match (partial.is_empty(), skipped_text.is_empty()) {
        (true, true) => Outcome::Done,
        (false, _) => Outcome::DoneWithContext {
            message: t!("Consolidated; some labels appear in only some sources: {labels}"),
            arguments: vec![("labels", consolidate_report_list(&partial))],
            warnings,
        },
        (true, false) => Outcome::DoneWithContext {
            message: t!("Consolidated; non-numeric cells were left out: {cells}"),
            arguments: vec![("cells", consolidate_report_list(&skipped_text))],
            warnings,
        },
    }
}

/// Most labels or cells a consolidation names individually in its report.
const MAX_CONSOLIDATE_REPORTED: usize = 20;

/// Joins the first [`MAX_CONSOLIDATE_REPORTED`] items and counts the rest as `… (+n)`.
fn consolidate_report_list(items: &[String]) -> String {
    let mut text = items
        .iter()
        .take(MAX_CONSOLIDATE_REPORTED)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if items.len() > MAX_CONSOLIDATE_REPORTED {
        text.push_str(&format!(
            ", … (+{})",
            items.len() - MAX_CONSOLIDATE_REPORTED
        ));
    }
    text
}

// ---------------------------------------------------------------- relationships

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct TableRelationship {
    from_table: String,
    from_column: String,
    to_table: String,
    to_column: String,
}

fn load_relationships(wb: &Workbook) -> Vec<TableRelationship> {
    let Some(n) = wb
        .names
        .iter()
        .find(|n| n.scope.is_none() && n.name.eq_ignore_ascii_case(RELATIONSHIP_NAME))
    else {
        return Vec::new();
    };
    serde_json::from_str(&string_literals(&n.formula)).unwrap_or_default()
}

fn store_relationships(wb: &mut Workbook, list: &[TableRelationship]) {
    if list.is_empty() {
        store_json_name(wb, RELATIONSHIP_NAME, None, "");
        return;
    }
    let text = serde_json::to_string(list).unwrap_or_else(|_| "[]".to_owned());
    store_json_name(
        wb,
        RELATIONSHIP_NAME,
        Some(&text),
        "VietCell Table Relationships",
    );
}

fn parse_table_column_ref(text: &str) -> Result<(&str, &str), Outcome> {
    let trimmed = text.trim();
    let Some(open) = trimmed.find('[') else {
        return Err(Outcome::failed(t!(
            "Use Table[Column] syntax for table columns"
        )));
    };
    let Some(rest) = trimmed.strip_suffix(']') else {
        return Err(Outcome::failed(t!(
            "Use Table[Column] syntax for table columns"
        )));
    };
    let table_name = trimmed.get(..open).map(str::trim).unwrap_or("");
    let col_name = rest.get(open + 1..).map(str::trim).unwrap_or("");
    if table_name.is_empty() || col_name.is_empty() {
        return Err(Outcome::failed(t!(
            "Use Table[Column] syntax for table columns"
        )));
    }
    Ok((table_name, col_name))
}

fn find_table_column<'a>(
    book: &'a Workbook,
    table_name: &str,
    col_name: &str,
) -> Result<(&'a Sheet, &'a Table, u32), Outcome> {
    for sheet in book.sheets() {
        let Some(table) = sheet
            .tables
            .iter()
            .find(|tbl| tbl.name == table_name)
            .or_else(|| {
                sheet
                    .tables
                    .iter()
                    .find(|tbl| tbl.name.eq_ignore_ascii_case(table_name))
            })
        else {
            continue;
        };
        let col_idx = table
            .columns
            .iter()
            .position(|c| c.name == col_name)
            .or_else(|| {
                table
                    .columns
                    .iter()
                    .position(|c| c.name.eq_ignore_ascii_case(col_name))
            })
            .or_else(|| {
                if !table.header_row {
                    return None;
                }
                (table.range.left_column()..=table.range.right_column()).position(|col| {
                    CellAddr::new(table.range.top_row(), col)
                        .ok()
                        .map(|a| vietcell_model::display::plain(sheet.cells.get(a).cached_value()))
                        .is_some_and(|h| h.trim().eq_ignore_ascii_case(col_name))
                })
            });
        let Some(offset) = col_idx else {
            return Err(Outcome::failed(t!(
                "Referenced column was not found in the table"
            )));
        };
        let col_num = table.range.left_column() + offset as u32;
        return Ok((sheet, table, col_num));
    }
    Err(Outcome::failed(t!("Referenced table was not found")))
}

fn data_relationship(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let from_text = p.text("from").map(|v| v.value()).unwrap_or_default();
    let to_text = p.text("to").map(|v| v.value()).unwrap_or_default();
    let (from_table_name, from_col_name) = match parse_table_column_ref(from_text) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let (to_table_name, to_col_name) = match parse_table_column_ref(to_text) {
        Ok(v) => v,
        Err(o) => return o,
    };

    let (book, _, _) = match active_book(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let (from_sheet, from_table, _) = match find_table_column(book, from_table_name, from_col_name)
    {
        Ok(v) => v,
        Err(o) => return o,
    };
    let (to_sheet, to_table, to_col_num) = match find_table_column(book, to_table_name, to_col_name)
    {
        Ok(v) => v,
        Err(o) => return o,
    };
    let _ = from_sheet;
    if from_table.name.eq_ignore_ascii_case(&to_table.name) {
        return Outcome::failed(t!("Cannot create a relationship from a table to itself"));
    }

    if let Some(body) = to_table.body_range() {
        let mut seen = HashSet::new();
        for row in body.top_row()..=body.bottom_row() {
            if let Ok(addr) = CellAddr::new(row, to_col_num) {
                let key = vietcell_model::display::plain(to_sheet.cells.get(addr).cached_value());
                if !seen.insert(key) {
                    return Outcome::failed(t!(
                        "The one-side key column must contain unique values"
                    ));
                }
            }
        }
    }

    let rel = TableRelationship {
        from_table: from_table.name.clone(),
        from_column: from_col_name.to_owned(),
        to_table: to_table.name.clone(),
        to_column: to_col_name.to_owned(),
    };
    let mut list = load_relationships(book);
    if list.iter().any(|existing| {
        existing.from_table.eq_ignore_ascii_case(&rel.from_table)
            && existing.from_column.eq_ignore_ascii_case(&rel.from_column)
            && existing.to_table.eq_ignore_ascii_case(&rel.to_table)
            && existing.to_column.eq_ignore_ascii_case(&rel.to_column)
    }) {
        return Outcome::failed(t!("This relationship already exists"));
    }
    list.push(rel);

    let (book_mut, _, _) = match active_book_mut(w) {
        Ok(v) => v,
        Err(o) => return o,
    };
    store_relationships(book_mut, &list);
    Outcome::Done
}

// ---------------------------------------------------------------- registry

const GOAL_SEEK_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("targetCell", ParamKind::Cell, t!("Target formula cell")),
    ParamSpec::required("targetValue", ParamKind::Number, t!("Target value")),
    ParamSpec::required("changingCell", ParamKind::Cell, t!("Changing input cell")),
];

const DATA_TABLE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("range", ParamKind::Range, t!("Data table range")),
    ParamSpec::optional("rowInput", ParamKind::Cell, t!("Row input cell"), "A1"),
    ParamSpec::optional(
        "columnInput",
        ParamKind::Cell,
        t!("Column input cell"),
        "A1",
    ),
];

const SCENARIO_SAVE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("name", ParamKind::Text, t!("Scenario name")),
    ParamSpec::required("cells", ParamKind::Text, t!("Changing cells")),
    ParamSpec::optional("values", ParamKind::Text, t!("Scenario values"), ""),
    ParamSpec::optional("comment", ParamKind::Text, t!("Scenario comment"), ""),
    ParamSpec::optional(
        "replace",
        ParamKind::Logical,
        t!("Replace existing scenario"),
        "false",
    ),
];

const SCENARIO_NAME_PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "name",
    ParamKind::Text,
    t!("Scenario name"),
)];

const SOLVER_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("objective", ParamKind::Cell, t!("Objective cell")),
    ParamSpec::optional("goal", ParamKind::Text, t!("Optimization goal"), "max"),
    ParamSpec::optional("value", ParamKind::Number, t!("Target value"), "0"),
    ParamSpec::required("variables", ParamKind::Text, t!("Decision variable cells")),
    ParamSpec::optional("constraints", ParamKind::Text, t!("Solver constraints"), ""),
    ParamSpec::optional("method", ParamKind::Text, t!("Solving method"), "auto"),
    ParamSpec::optional(
        "nonNegative",
        ParamKind::Logical,
        t!("Make unconstrained variables non-negative"),
        "true",
    ),
    ParamSpec::optional(
        "maxIterations",
        ParamKind::Number,
        t!("Maximum iterations"),
        "20000",
    ),
    ParamSpec::optional(
        "timeLimitMs",
        ParamKind::Number,
        t!("Time limit in milliseconds"),
        "30000",
    ),
];

const DESCRIBE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("range", ParamKind::Range, t!("Input numeric range")),
    ParamSpec::optional(
        "destination",
        ParamKind::Cell,
        t!("Output top-left cell"),
        "A1",
    ),
    ParamSpec::optional(
        "labels",
        ParamKind::Logical,
        t!("First row contains labels"),
        "false",
    ),
];

const CONSOLIDATE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("sources", ParamKind::Text, t!("Source ranges")),
    ParamSpec::optional("destination", ParamKind::Cell, t!("Destination cell"), "A1"),
    ParamSpec::optional("function", ParamKind::Text, t!("Summary function"), "sum"),
    ParamSpec::optional(
        "byLabels",
        ParamKind::Logical,
        t!("Consolidate by labels"),
        "false",
    ),
    ParamSpec::optional(
        "topRow",
        ParamKind::Logical,
        t!("Use top row labels"),
        "false",
    ),
    ParamSpec::optional(
        "leftColumn",
        ParamKind::Logical,
        t!("Use left column labels"),
        "false",
    ),
    ParamSpec::optional(
        "createLinks",
        ParamKind::Logical,
        t!("Create links to source data"),
        "false",
    ),
];

const RELATIONSHIP_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("from", ParamKind::Text, t!("Foreign key table column")),
    ParamSpec::required("to", ParamKind::Text, t!("Primary key table column")),
];

pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
    );
    let entries: [Entry; 9] = [
        (
            "whatif.goalSeek",
            t!("Goal Seek"),
            GOAL_SEEK_PARAMS,
            goal_seek,
        ),
        (
            "whatif.dataTable",
            t!("Data Table"),
            DATA_TABLE_PARAMS,
            data_table,
        ),
        (
            "whatif.scenarioSave",
            t!("Save Scenario"),
            SCENARIO_SAVE_PARAMS,
            scenario_save,
        ),
        (
            "whatif.scenarioApply",
            t!("Apply Scenario"),
            SCENARIO_NAME_PARAMS,
            scenario_apply,
        ),
        (
            "whatif.scenarioDelete",
            t!("Delete Scenario"),
            SCENARIO_NAME_PARAMS,
            scenario_delete,
        ),
        ("solver.run", t!("Solver"), SOLVER_PARAMS, solver_run),
        (
            "analysis.describe",
            t!("Descriptive Statistics"),
            DESCRIBE_PARAMS,
            analysis_describe,
        ),
        (
            "data.consolidate",
            t!("Consolidate"),
            CONSOLIDATE_PARAMS,
            data_consolidate,
        ),
        (
            "data.relationship",
            t!("Create Relationship"),
            RELATIONSHIP_PARAMS,
            data_relationship,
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
            enabled: document,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
