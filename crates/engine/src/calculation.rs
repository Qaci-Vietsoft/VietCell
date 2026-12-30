//! Calculation adapter over the pinned MIT GridCraft parser, functions and evaluator.
use gridcraft_core::{CellRef, Value as GValue};
use gridcraft_model::{Cell as GCell, Formula, Sheet as GSheet, Workbook as GBook};
use std::sync::Arc;
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    serial::DateSystem,
    value::{CellError, Value},
};
use vietcell_i18n::t;
use vietcell_model::{Workbook, cells::CellContent};

pub const MAX_FORMULAS: usize = 10_000;
pub const MAX_SPILLED_CELLS: usize = 100_000;
pub struct FunctionInfo {
    pub name: &'static str,
    pub signature: &'static str,
    /// A VietCell extension (`VN.` prefix) rather than a parity function. Counted apart, so
    /// neither the parity coverage nor the extension count inflates the other.
    pub extension: bool,
    /// The signature as a Vietnamese user writes it: parameters named in Vietnamese,
    /// separated by semicolons.
    pub signature_vi: String,
    /// What the function does, in Vietnamese (its category when it has no line of its own).
    pub description_vi: String,
}
impl FunctionInfo {
    /// The signature in the interface language's notation.
    pub fn shown_signature(&self) -> &str {
        if crate::function_help_vi::vietnamese() {
            &self.signature_vi
        } else {
            self.signature
        }
    }
}

pub fn functions() -> &'static [FunctionInfo] {
    static FUNCTIONS: std::sync::OnceLock<Vec<FunctionInfo>> = std::sync::OnceLock::new();
    FUNCTIONS.get_or_init(|| {
        let categories: std::collections::HashMap<&str, String> = gridcraft_functions::all()
            .iter()
            .map(|f| (f.name, format!("{:?}", f.category)))
            .collect();
        let mut entries: std::collections::BTreeMap<_, _> = gridcraft_functions::all()
            .iter()
            .map(|f| (f.name, f.signature))
            .collect();
        for &name in gridcraft_calc::SPECIAL_FUNCTIONS {
            let signature = crate::function_help_vi::special_signature(name).unwrap_or("");
            let entry = entries.entry(name).or_insert(signature);
            if entry.is_empty() {
                *entry = signature;
            }
        }
        // The Vietnamese extensions, resolved around the evaluator by `calc_vn`.
        for &(name, signature) in crate::calc_vn::CATALOGUE {
            entries.insert(name, signature);
        }
        entries
            .into_iter()
            .map(|(name, signature)| FunctionInfo {
                name,
                signature,
                extension: crate::calc_vn::CATALOGUE.iter().any(|(n, _)| *n == name),
                signature_vi: crate::function_help_vi::signature(signature),
                description_vi: crate::function_help_vi::description(name)
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        categories
                            .get(name)
                            .map(|c| crate::function_help_vi::category(c).to_owned())
                            .unwrap_or_default()
                    }),
            })
            .collect()
    })
}

/// The current local date and time as a 1900-system serial, for `NOW()` and `TODAY()`.
///
/// The evaluator's own clock is UTC; Excel reads the computer's local time, so a recalculation
/// hands it this instead (read once, so every cell sees the same instant). If the platform gives
/// no local offset, chrono's `Local` is UTC and the result is what the evaluator would have used.
pub fn local_now_serial() -> f64 {
    use chrono::Timelike;
    let now = chrono::Local::now().naive_local();
    let epoch = chrono::NaiveDate::from_ymd_opt(1899, 12, 30)
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .unwrap_or_default();
    let days = (now.date() - epoch.date()).num_days() as f64;
    let secs = f64::from(now.num_seconds_from_midnight()) + f64::from(now.nanosecond()) / 1e9;
    days + secs / 86_400.0
}

pub fn parse_entry(source: &str, vietnamese: bool) -> Result<String, String> {
    if source.chars().count() > gridcraft_formula::MAX_FORMULA_LEN || source.contains('\0') {
        return Err(t!("Formula length exceeds 8192 characters or contains NUL").into());
    }
    let locale = if vietnamese {
        gridcraft_formula::FormulaLocale::Pl
    } else {
        gridcraft_formula::FormulaLocale::En
    };
    // Use the comma-decimal/semicolon lexer, without translating function names.
    let tokens = gridcraft_formula::lexer::tokenize_locale(source, locale)
        .map_err(|e| format!("{} {}", t!("Invalid formula at position"), e.pos))?;
    let expr = gridcraft_formula::parse_tokens(tokens)
        .map_err(|e| format!("{} {}", t!("Invalid formula at position"), e.pos))?;
    Ok(gridcraft_formula::print(&expr))
}
pub fn display_formula(source: &str, vietnamese: bool) -> String {
    if !vietnamese {
        return format!("={source}");
    }
    let Ok(tokens) = gridcraft_formula::lexer::tokenize(source) else {
        return format!("={source}");
    };
    let mut out = String::from("=");
    let mut end = 0;
    // Inside an array constant the interchange comma separates columns and the semicolon rows;
    // vi-VN entry reads `\\` as the column separator and `;` as the row separator, so the
    // display must use those for the text to type back with the same meaning.
    let mut array_depth = 0usize;
    for token in tokens {
        out.push_str(source.get(end..token.start).unwrap_or_default());
        let text = source.get(token.start..token.end).unwrap_or_default();
        use gridcraft_formula::lexer::Tok;
        match token.tok {
            Tok::Number(_) => out.push_str(&text.replace('.', ",")),
            Tok::LBrace => {
                array_depth += 1;
                out.push_str(text);
            }
            Tok::RBrace => {
                array_depth = array_depth.saturating_sub(1);
                out.push_str(text);
            }
            Tok::Comma if array_depth > 0 => out.push('\\'),
            Tok::Comma => out.push(';'),
            Tok::Semicolon if array_depth > 0 => out.push(';'),
            Tok::Semicolon => out.push('\\'),
            _ => out.push_str(text),
        }
        end = token.end;
    }
    out.push_str(source.get(end..).unwrap_or_default());
    out
}
fn into_grid(value: &Value) -> GValue {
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
fn from_grid(value: &GValue) -> Value {
    match value {
        GValue::Empty => Value::Blank,
        GValue::Number(n) if n.is_finite() => Value::Number(*n),
        GValue::Number(_) => Value::Error(CellError::InvalidNumber),
        GValue::Text(s) => Value::text(s.as_ref()),
        GValue::Bool(b) => Value::Logical(*b),
        GValue::Error(gridcraft_core::CellError::Circ) => Value::Error(CellError::Uncomputable),
        GValue::Error(e) => Value::Error(CellError::read_interchange_text(e.as_str()).error()),
        GValue::Array(a) => a.data.first().map_or(Value::Blank, from_grid),
    }
}
/// `[@Col]` typed in a cell just outside a table (say the next column) names the table whose
/// rows hold that cell, as if the table were named: `Bang1[@Col]`. The evaluator only reads the
/// unnamed form inside a table, where it evaluated to #REF!. `None` when nothing changes.
fn beside_table(
    sheet: &vietcell_model::sheet::Sheet,
    at: CellAddr,
    source: &str,
) -> Option<String> {
    if !source.contains("[@") && !source.contains("#This Row") {
        return None;
    }
    if sheet.tables.iter().any(|t| t.contains(at)) {
        return None;
    }
    let table = sheet
        .tables
        .iter()
        .filter(|t| {
            t.body_range()
                .is_some_and(|b| (b.top_row()..=b.bottom_row()).contains(&at.row()))
        })
        .min_by_key(|t| {
            let (left, right) = (t.range.left_column(), t.range.right_column());
            if at.column() > right {
                at.column() - right
            } else {
                left.saturating_sub(at.column())
            }
        })?;
    let expr = gridcraft_formula::parse(source).ok()?;
    let mut changed = false;
    let expr = expr.map(&mut |x| match x {
        gridcraft_formula::Expr::Struct(mut st) if st.table.is_empty() => {
            st.table = table.name.clone();
            changed = true;
            gridcraft_formula::Expr::Struct(st)
        }
        other => other,
    });
    changed.then(|| format!("={}", gridcraft_formula::print(&expr)))
}

/// A VietCell table as the evaluator knows it: name, range, header/totals rows and columns.
fn grid_table(table: &vietcell_model::table::Table) -> gridcraft_model::Table {
    let corner = |row: u32, column: u32| CellRef::new(row - 1, column - 1);
    gridcraft_model::Table {
        id: table.id,
        name: table.name.clone(),
        range: gridcraft_core::RangeRef::new(
            corner(table.range.top_row(), table.range.left_column()),
            corner(table.range.bottom_row(), table.range.right_column()),
        ),
        header_row: table.header_row,
        totals_row: table.totals_row,
        columns: table
            .columns
            .iter()
            .map(|column| gridcraft_model::TableColumn {
                name: column.name.clone(),
                totals: gridcraft_model::TotalsFn::None,
                totals_label: column.totals_label.clone(),
                formula: None,
                unique_name: None,
                xml: None,
            })
            .collect(),
        style: String::new(),
        banded_rows: false,
        banded_cols: false,
        first_col: false,
        last_col: false,
        filter_button: false,
        filter: Vec::new(),
        table_type: None,
        connection_id: None,
    }
}

fn address(c: CellRef) -> Result<CellAddr, String> {
    CellAddr::new(c.row + 1, c.col + 1).map_err(|e| e.to_string())
}
pub fn recalculate(
    before: &Workbook,
    book: &mut Workbook,
    system: DateSystem,
    force: bool,
) -> Result<Vec<crate::cmd::outcome::Warning>, String> {
    // Child cells are derived content. A write may remove their anchor, but cannot
    // independently edit a child while its anchor formula remains.
    for old in before.sheets() {
        let Some(sheet) = book.sheet(old.id()) else {
            continue;
        };
        for (at, cell) in old.cells.iter() {
            if let CellContent::Spill { anchor, .. } = cell.content
                && matches!(sheet.cells.get(anchor).content, CellContent::Formula { .. })
                && sheet.cells.get(at).content != cell.content
            {
                return Err(t!("Edit the array formula anchor to change spilled cells").into());
            }
        }
    }
    let order: Vec<_> = before
        .sheets()
        .iter()
        .map(|s| s.name().to_owned())
        .collect();
    let changes: Vec<_> = before
        .sheets()
        .iter()
        .filter_map(|old| match book.sheet(old.id()) {
            Some(new) if old.name() != new.name() => {
                Some((old.name().to_owned(), Some(new.name().to_owned())))
            }
            None => Some((old.name().to_owned(), None)),
            _ => None,
        })
        .collect();
    if !changes.is_empty() {
        for name in &mut book.names {
            if let Ok(mut expr) = gridcraft_formula::parse_name(&name.formula) {
                for (old, new) in &changes {
                    expr = if let Some(new) = new {
                        gridcraft_formula::adjust::rename_sheet(expr, old, new)
                    } else {
                        gridcraft_formula::adjust::delete_sheet(expr, old, &order)
                    };
                }
                name.formula = gridcraft_formula::print(&expr);
            }
        }
        let ids: Vec<_> = book.sheets().iter().map(|s| s.id()).collect();
        for id in ids {
            let sheet = book.sheet_mut(id).ok_or(t!("No worksheet is available"))?;
            let mut updates = Vec::new();
            for (at, cell) in sheet.cells.iter() {
                if let CellContent::Formula { source, cached, .. } = &cell.content
                    && let Ok(mut expr) = gridcraft_formula::parse(source)
                {
                    for (old, new) in &changes {
                        expr = if let Some(new) = new {
                            gridcraft_formula::adjust::rename_sheet(expr, old, new)
                        } else {
                            gridcraft_formula::adjust::delete_sheet(expr, old, &order)
                        };
                    }
                    let mut cell = cell.try_clone().map_err(|e| e.to_string())?;
                    cell.content = CellContent::Formula {
                        source: gridcraft_formula::print(&expr),
                        cached: cached.clone(),
                        dirty: true,
                    };
                    updates.push((at, cell));
                }
            }
            sheet
                .cells
                .write_batch(updates)
                .map_err(|e| e.to_string())?;
        }
    }
    if book.manual_calculation && !force {
        let ids: Vec<_> = book.sheets().iter().map(|s| s.id()).collect();
        for id in ids {
            let sheet = book.sheet_mut(id).ok_or(t!("No worksheet is available"))?;
            let mut updates = Vec::new();
            for (at, cell) in sheet.cells.iter() {
                let content = match &cell.content {
                    CellContent::Formula { source, cached, .. } => Some(CellContent::Formula {
                        source: source.clone(),
                        cached: cached.clone(),
                        dirty: true,
                    }),
                    CellContent::Spill { anchor, .. }
                        if !matches!(
                            sheet.cells.get(*anchor).content,
                            CellContent::Formula { .. }
                        ) =>
                    {
                        Some(CellContent::default())
                    }
                    _ => None,
                };
                if let Some(content) = content {
                    let mut cell = cell.try_clone().map_err(|e| e.to_string())?;
                    cell.content = content;
                    updates.push((at, cell));
                }
            }
            sheet
                .cells
                .write_batch(updates)
                .map_err(|e| e.to_string())?;
            sheet.spill_ranges.retain(|at, _| {
                matches!(sheet.cells.get(*at).content, CellContent::Formula { .. })
            });
        }
        return Ok(vec![crate::cmd::outcome::Warning::plain(t!(
            "Manual calculation: press F9 to refresh results"
        ))]);
    }
    let mut shadow = GBook::new();
    shadow.sheets.clear();
    shadow.date_system = if system == DateSystem::Y1904 {
        gridcraft_core::DateSystem::D1904
    } else {
        gridcraft_core::DateSystem::D1900
    };
    let mut formulas = 0usize;
    let mut vn_formulas = Vec::new();
    for (sheet_index, sheet) in book.sheets().iter().enumerate() {
        let mut target = GSheet::new(sheet.name());
        for (at, cell) in sheet.cells.iter() {
            if matches!(cell.content, CellContent::Spill { .. }) {
                continue;
            }
            let mut output = GCell::value(into_grid(cell.cached_value()));
            if let CellContent::Formula { source, .. } = &cell.content {
                formulas += 1;
                if formulas > MAX_FORMULAS {
                    return Err(t!("Calculation exceeds 10000 formula cells").into());
                }
                let source = &beside_table(sheet, at, source).unwrap_or_else(|| source.clone());
                output.formula = Some(Arc::new(Formula::new(source)));
                if crate::calc_vn::mentions(source) {
                    vn_formulas.push((
                        sheet_index,
                        CellRef::new(at.row() - 1, at.column() - 1),
                        source.clone(),
                    ));
                }
            }
            target.set_cell(CellRef::new(at.row() - 1, at.column() - 1), output);
        }
        // The evaluator resolves `Table[Column]` and bare table names from the sheet's own
        // table list; without it every structured reference evaluated to #REF!.
        target.tables = sheet.tables.iter().map(grid_table).collect();
        shadow.sheets.push(Arc::new(target));
    }
    shadow.names = book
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
    // The upstream evaluator bounds recursion and work. A dedicated stack keeps its
    // deepest supported formula independent of the caller's GUI or test thread stack.
    let (shadow, circular) = std::thread::Builder::new()
        .name("vietcell-calculate".into())
        .stack_size(32 * 1024 * 1024)
        .spawn(move || {
            let mut calc = gridcraft_calc::Calc::new();
            calc.fixed_now = Some(local_now_serial());
            calc.recalc_all(&mut shadow);
            let sites = crate::calc_vn::sites(vn_formulas);
            crate::calc_vn::resolve(&mut shadow, &mut calc, &sites);
            (shadow, calc.circular)
        })
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|_| t!("Calculation could not finish").to_owned())?;
    let mut spilled = 0usize;
    let ids: Vec<_> = book.sheets().iter().map(|s| s.id()).collect();
    for (id, result) in ids.into_iter().zip(shadow.sheets.iter()) {
        let sheet = book.sheet_mut(id).ok_or(t!("No worksheet is available"))?;
        let mut updates = Vec::new();
        for (at, cell) in sheet.cells.iter() {
            let content = match &cell.content {
                CellContent::Spill { .. } => Some(CellContent::default()),
                CellContent::Formula { source, .. } => Some(CellContent::Formula {
                    source: source.clone(),
                    cached: from_grid(&result.value(CellRef::new(at.row() - 1, at.column() - 1))),
                    dirty: false,
                }),
                _ => None,
            };
            if let Some(content) = content {
                let mut cell = cell.try_clone().map_err(|e| e.to_string())?;
                cell.content = content;
                updates.push((at, cell));
            }
        }
        sheet
            .cells
            .write_batch(updates)
            .map_err(|e| e.to_string())?;
        sheet.spill_ranges.clear();
        for (anchor, range) in &result.spill_ranges {
            let anchor = address(*anchor)?;
            sheet.spill_ranges.insert(
                anchor,
                RangeAddr::new(address(range.start)?, address(range.end)?),
            );
        }
        let mut updates = Vec::new();
        for (at, value) in &result.spill {
            spilled += 1;
            if spilled > MAX_SPILLED_CELLS {
                return Err(t!("Calculation exceeds 100000 spilled cells").into());
            }
            let at = address(*at)?;
            let Some((&anchor, _)) = sheet
                .spill_ranges
                .iter()
                .find(|(_, range)| range.contains(at))
            else {
                continue;
            };
            let mut cell = sheet.cells.get(at).try_clone().map_err(|e| e.to_string())?;
            cell.content = CellContent::Spill {
                anchor,
                value: from_grid(value),
            };
            updates.push((at, cell));
        }
        sheet
            .cells
            .write_batch(updates)
            .map_err(|e| e.to_string())?;
    }
    Ok(circular
        .into_iter()
        .map(|(sheet, at)| {
            crate::cmd::outcome::Warning::about(
                t!("Circular reference"),
                format!(
                    "{}!{}",
                    book.sheets().get(sheet).map_or("", |s| s.name()),
                    at.a1()
                ),
            )
        })
        .collect())
}

/// Move a stored formula's relative references by `rows` and `columns`, as copying or filling
/// it does.
///
/// `None` when the formula cannot be read back, which leaves the caller to copy it unchanged
/// rather than to write a formula nobody parsed. A reference pushed off the grid comes back as
/// a reference error inside the formula, which is what the user sees in Excel too: the fill
/// happened, and the cell says the reference is broken.
pub fn shift_formula(source: &str, rows: i64, columns: i64) -> Option<String> {
    if rows == 0 && columns == 0 {
        return Some(source.to_owned());
    }
    if source.chars().count() > gridcraft_formula::MAX_FORMULA_LEN || source.contains('\0') {
        return None;
    }
    let tokens = gridcraft_formula::lexer::tokenize(source).ok()?;
    let expr = gridcraft_formula::parse_tokens(tokens).ok()?;
    let moved = gridcraft_formula::adjust::shift_relative(expr, rows, columns);
    Some(gridcraft_formula::print(&moved))
}
