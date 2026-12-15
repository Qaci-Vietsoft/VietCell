//! Table, Design Tab, Slicer, and Timeline commands:
//! - `insert.table`
//! - `table.rename`, `table.resize`, `table.convertToRange`
//! - `table.headerRow`, `table.totalRow`, `table.bandedRows`, `table.bandedColumns`
//! - `table.firstColumn`, `table.lastColumn`, `table.style`, `table.totalFunction`
//! - `insert.slicer`, `table.insertSlicer`, `slicer.toggle`, `slicer.selectAll`, `slicer.clear`, `slicer.delete`
//! - `insert.timeline`, `timeline.setRange`, `timeline.clear`, `timeline.delete`
//!
//! Note: `home.formatAsTable` is registered in `cf_styles.rs` and must not be duplicated here.

use super::*;
use std::collections::{HashMap, HashSet};
use vietcell_core::{
    addr::{CellAddr, MAX_ROW, RangeAddr},
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::CellContent,
    sheet::{Sheet, SheetId},
    table::{Table, TableColumn, TableStyle},
};

const MAX_TABLE_CELLS: u64 = 50_000_000;

const INSERT_TABLE_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("range", ParamKind::Text, t!("Table range"), ""),
    ParamSpec::optional("header", ParamKind::Logical, t!("Table has header row"), "true"),
    ParamSpec::optional(
        "style",
        ParamKind::Text,
        t!("Table style name"),
        "TableStyleMedium2",
    ),
    ParamSpec::optional("name", ParamKind::Text, t!("Table name"), ""),
];

const TABLE_RENAME_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("table", ParamKind::Text, t!("Table name"), ""),
    ParamSpec::required("name", ParamKind::Text, t!("New table name")),
];

const TABLE_RESIZE_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("table", ParamKind::Text, t!("Table name"), ""),
    ParamSpec::required("range", ParamKind::Text, t!("New table range")),
];

const TABLE_TARGET_PARAMS: &[ParamSpec] = &[ParamSpec::optional(
    "table",
    ParamKind::Text,
    t!("Table name"),
    "",
)];

const TABLE_FLAG_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("table", ParamKind::Text, t!("Table name"), ""),
    ParamSpec::optional("enabled", ParamKind::Text, t!("Enable or toggle option"), ""),
];

const TABLE_STYLE_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("table", ParamKind::Text, t!("Table name"), ""),
    ParamSpec::required("style", ParamKind::Text, t!("Table style name")),
];

const TABLE_TOTAL_FN_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("table", ParamKind::Text, t!("Table name"), ""),
    ParamSpec::required("column", ParamKind::Text, t!("Column name")),
    ParamSpec::choice(
        "function",
        t!("Totals function"),
        &[
            "sum",
            "average",
            "count",
            "countNums",
            "max",
            "min",
            "stdDev",
            "var",
            "none",
        ],
        Some("sum"),
    ),
];

const INSERT_SLICER_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("table", ParamKind::Text, t!("Table name"), ""),
    ParamSpec::optional("column", ParamKind::Text, t!("Column name"), ""),
    ParamSpec::optional("at", ParamKind::Text, t!("Anchor cell"), ""),
];

const SLICER_TOGGLE_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("slicer", ParamKind::Text, t!("Slicer id"), ""),
    ParamSpec::required("value", ParamKind::Text, t!("Item value")),
    ParamSpec::optional("multi", ParamKind::Logical, t!("Multi-select"), "false"),
];

const SLICER_TARGET_PARAMS: &[ParamSpec] = &[ParamSpec::optional(
    "slicer",
    ParamKind::Text,
    t!("Slicer id"),
    "",
)];

const INSERT_TIMELINE_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("table", ParamKind::Text, t!("Table name"), ""),
    ParamSpec::optional("column", ParamKind::Text, t!("Date column name"), ""),
    ParamSpec::optional("at", ParamKind::Text, t!("Anchor cell"), ""),
];

const TIMELINE_RANGE_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("timeline", ParamKind::Text, t!("Timeline id"), ""),
    ParamSpec::optional("start", ParamKind::Text, t!("Start date"), ""),
    ParamSpec::optional("end", ParamKind::Text, t!("End date"), ""),
];

const TIMELINE_TARGET_PARAMS: &[ParamSpec] = &[ParamSpec::optional(
    "timeline",
    ParamKind::Text,
    t!("Timeline id"),
    "",
)];

fn ranges_intersect(a: RangeAddr, b: RangeAddr) -> bool {
    a.left_column() <= b.right_column()
        && a.right_column() >= b.left_column()
        && a.top_row() <= b.bottom_row()
        && a.bottom_row() >= b.top_row()
}

fn is_r1c1(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    if !upper.starts_with('R') {
        return false;
    }
    let Some(c_pos) = upper.find('C') else {
        return false;
    };
    let r_part = upper.get(1..c_pos).unwrap_or("");
    let c_part = upper.get(c_pos + 1..).unwrap_or("");
    (r_part.is_empty() || r_part.bytes().all(|b| b.is_ascii_digit()))
        && (c_part.is_empty() || c_part.bytes().all(|b| b.is_ascii_digit()))
}

fn valid_table_name(name: &str) -> bool {
    let char_count = name.chars().count();
    if char_count == 0 || char_count > 255 {
        return false;
    }
    let Some(first) = name.chars().next() else {
        return false;
    };
    if !(first.is_alphabetic() || first == '_' || first == '\\') {
        return false;
    }
    if name.parse::<CellAddr>().is_ok() || is_r1c1(name) {
        return false;
    }
    name.chars()
        .enumerate()
        .all(|(i, c)| c.is_alphanumeric() || c == '_' || c == '.' || (i == 0 && c == '\\'))
}

fn table_name_taken(book: &Workbook, name: &str, exclude: Option<(SheetId, usize)>) -> bool {
    let in_tables = book.sheets().iter().any(|sheet| {
        sheet.tables.iter().enumerate().any(|(idx, t)| {
            exclude != Some((sheet.id(), idx)) && t.name.eq_ignore_ascii_case(name)
        })
    });
    let in_names = book
        .names
        .iter()
        .any(|n| n.name.eq_ignore_ascii_case(name));
    in_tables || in_names
}

fn next_table_id(book: &Workbook) -> u32 {
    book.sheets()
        .iter()
        .flat_map(|s| s.tables.iter().map(|t| t.id))
        .max()
        .unwrap_or(0)
        .saturating_add(1)
}

fn find_table(
    selection: Option<&crate::session::Selection>,
    book: &Workbook,
    requested: &str,
) -> Result<(SheetId, usize), Outcome> {
    let trimmed = requested.trim();
    if !trimmed.is_empty() {
        for sheet in book.sheets() {
            if let Some(idx) = sheet
                .tables
                .iter()
                .position(|t| t.name.eq_ignore_ascii_case(trimmed))
            {
                return Ok((sheet.id(), idx));
            }
        }
        return Err(Outcome::failed_with(
            t!("No table named {name} exists."),
            [("name", trimmed.to_owned())],
        ));
    }
    let Some(selection) = selection else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    let Some(idx) = sheet
        .tables
        .iter()
        .position(|t| t.contains(selection.active_cell))
    else {
        return Err(Outcome::failed(t!(
            "Select a cell inside a table first, or pass a table name."
        )));
    };
    Ok((sheet.id(), idx))
}

fn build_columns(
    sheet: &mut Sheet,
    range: RangeAddr,
    header_row: bool,
    existing: Option<&[TableColumn]>,
    old_left_col: u32,
) -> Result<Vec<TableColumn>, Outcome> {
    let mut taken = HashSet::new();
    let mut next_suffix: HashMap<String, u32> = HashMap::new();
    let mut cols = Vec::with_capacity(range.column_count() as usize);

    for (idx, col) in (range.left_column()..=range.right_column()).enumerate() {
        let mut col_name = if header_row {
            let Ok(addr) = CellAddr::new(range.top_row(), col) else {
                return Err(Outcome::failed(t!("The block leaves the grid")));
            };
            let val = sheet.cells.get(addr).cached_value();
            if matches!(val, Value::Blank) {
                String::new()
            } else {
                vietcell_model::display::plain(val)
            }
        } else if let Some(prev) = existing
            && let Some(off) = col.checked_sub(old_left_col)
            && let Some(old_col) = prev.get(off as usize)
        {
            old_col.name.clone()
        } else {
            String::new()
        };

        if col_name.trim().is_empty() {
            col_name = format!("Cột{}", idx + 1);
        }
        let base = col_name.clone();
        let key = base.to_ascii_lowercase();
        let mut suffix = next_suffix.get(&key).copied().unwrap_or(2);
        while taken.contains(&col_name.to_ascii_lowercase()) {
            col_name = format!("{base}{suffix}");
            suffix += 1;
        }
        next_suffix.insert(key, suffix);
        taken.insert(col_name.to_ascii_lowercase());

        if header_row {
            let Ok(addr) = CellAddr::new(range.top_row(), col) else {
                return Err(Outcome::failed(t!("The block leaves the grid")));
            };
            let existing_cell = sheet.cells.get(addr);
            let already_same_text = matches!(
                existing_cell.content,
                CellContent::Value(Value::Text(ref s)) if s.as_str() == col_name
            );
            if !already_same_text {
                let mut cell = existing_cell
                    .try_clone()
                    .map_err(|e| Outcome::failed(e.to_string()))?;
                cell.content = CellContent::Value(Value::text(col_name.as_str()));
                sheet
                    .cells
                    .set(addr, cell)
                    .map_err(|e| Outcome::failed(e.to_string()))?;
            }
        }

        let prev_col = existing.and_then(|prev| {
            if header_row {
                prev.iter()
                    .find(|c| c.name.eq_ignore_ascii_case(&col_name))
            } else {
                col.checked_sub(old_left_col)
                    .and_then(|off| prev.get(off as usize))
            }
        });
        cols.push(TableColumn {
            id: (idx as u32).saturating_add(1),
            name: col_name,
            totals_formula: prev_col.and_then(|c| c.totals_formula.clone()),
            totals_label: prev_col.and_then(|c| c.totals_label.clone()),
        });
    }
    Ok(cols)
}

fn insert_table(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let style_name = p
        .text("style")
        .map_or("TableStyleMedium2", |t| t.value().trim())
        .to_owned();
    let style_name = if style_name.is_empty() {
        "TableStyleMedium2".to_owned()
    } else {
        style_name
    };
    if !super::cf_styles::is_known_table_style(&style_name) {
        return Outcome::failed_with(
            t!("Unknown table style \"{style}\"."),
            [("style", style_name)],
        );
    }

    let range_spec = p
        .text("range")
        .map_or(String::new(), |t| t.value().trim().to_owned());
    let header_row = p.logical("header").map(|b| b.value()).unwrap_or(true);
    let requested_name = p
        .text("name")
        .map_or(String::new(), |t| t.value().trim().to_owned());

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let target = if range_spec.is_empty() {
        match selection.areas.first() {
            Some(area) => *area,
            None => RangeAddr::new(selection.active_cell, selection.active_cell),
        }
    } else {
        match range_spec.parse::<RangeAddr>() {
            Ok(area) => area,
            Err(e) => return Outcome::failed(e.to_string()),
        }
    };
    if target.cell_count() > MAX_TABLE_CELLS {
        return Outcome::failed(t!("Selected range is too large for a table."));
    }

    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    {
        let Some(sheet) = book.sheet(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        if sheet.tables.iter().any(|t| ranges_intersect(t.range, target)) {
            return Outcome::failed(t!("Selection intersects another table."));
        }
        if sheet.merges.areas().any(|m| ranges_intersect(m, target)) {
            return Outcome::failed(t!("A table cannot overlap merged cells."));
        }
        if sheet
            .spill_ranges
            .values()
            .any(|sr| !sr.is_single_cell() && ranges_intersect(*sr, target))
        {
            return Outcome::failed(t!(
                "Multi-cell array formulas are not allowed in tables."
            ));
        }
    }

    let table_name = if requested_name.is_empty() {
        (1u32..)
            .map(|n| format!("Bang{n}"))
            .find(|cand| !table_name_taken(book, cand, None))
            .unwrap_or_else(|| "Bang".to_owned())
    } else {
        if !valid_table_name(&requested_name) {
            return Outcome::failed(t!("The table name is not valid."));
        }
        if table_name_taken(book, &requested_name, None) {
            return Outcome::failed(t!("Table name already exists."));
        }
        requested_name
    };

    let id = next_table_id(book);
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let columns = match build_columns(sheet, target, header_row, None, target.left_column()) {
        Ok(cols) => cols,
        Err(o) => return o,
    };
    sheet.tables.push(Table {
        id,
        name: table_name,
        range: target,
        header_row,
        totals_row: false,
        columns,
        style: TableStyle {
            name: style_name,
            show_first_column: false,
            show_last_column: false,
            show_row_stripes: true,
            show_column_stripes: false,
        },
    });
    Outcome::Done
}

fn table_rename(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let table_arg = p
        .text("table")
        .map_or(String::new(), |t| t.value().to_owned());
    let new_name = match p.text("name") {
        Ok(t) => t.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    if !valid_table_name(&new_name) {
        return Outcome::failed(t!("The table name is not valid."));
    }

    let selection = w.selection().cloned();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let (sheet_id, table_idx) = match find_table(selection.as_ref(), book, &table_arg) {
        Ok(pair) => pair,
        Err(o) => return o,
    };
    if table_name_taken(book, &new_name, Some((sheet_id, table_idx))) {
        return Outcome::failed(t!("Table name already exists."));
    }

    let old_name = match book
        .sheet(sheet_id)
        .and_then(|s| s.tables.get(table_idx))
        .map(|t| t.name.clone())
    {
        Some(n) => n,
        None => return Outcome::failed(t!("No worksheet is available")),
    };

    if let Some(sheet) = book.sheet_mut(sheet_id)
        && let Some(t) = sheet.tables.get_mut(table_idx)
    {
        t.name = new_name.clone();
    }

    // Rewrite structured references and bare table-name references across all sheets.
    let sheet_ids: Vec<SheetId> = book.sheets().iter().map(|s| s.id()).collect();
    for sid in sheet_ids {
        let shadowed = book
            .names
            .iter()
            .any(|n| n.name.eq_ignore_ascii_case(&old_name) && (n.scope.is_none() || n.scope == Some(sid)));
        let Some(sheet) = book.sheet_mut(sid) else {
            continue;
        };
        let mut updates = Vec::new();
        for (addr, cell) in sheet.cells.iter() {
            if let CellContent::Formula { source, .. } = &cell.content
                && let Ok(tokens) = gridcraft_formula::lexer::tokenize(source)
                && let Ok(expr) = gridcraft_formula::parse_tokens(tokens)
            {
                let mut changed = false;
                let rewritten = expr.map(&mut |node| match node {
                    gridcraft_formula::Expr::Struct(mut st)
                        if st.table.eq_ignore_ascii_case(&old_name) =>
                    {
                        st.table = new_name.clone();
                        changed = true;
                        gridcraft_formula::Expr::Struct(st)
                    }
                    gridcraft_formula::Expr::Name(n)
                        if !shadowed && n.eq_ignore_ascii_case(&old_name) =>
                    {
                        changed = true;
                        gridcraft_formula::Expr::Name(new_name.clone())
                    }
                    other => other,
                });
                if changed {
                    let mut cloned = match cell.try_clone() {
                        Ok(c) => c,
                        Err(e) => return Outcome::failed(e.to_string()),
                    };
                    cloned.content = CellContent::Formula {
                        source: gridcraft_formula::print(&rewritten),
                        cached: Value::Blank,
                        dirty: true,
                    };
                    updates.push((addr, cloned));
                }
            }
        }
        if let Err(e) = sheet.cells.write_batch(updates) {
            return Outcome::failed(e.to_string());
        }
    }
    Outcome::Done
}

fn resolve_struct_to_range(
    table: &Table,
    at_row: u32,
    same_sheet: bool,
    at_in_table: bool,
    st: &gridcraft_formula::StructRef,
) -> Result<RangeAddr, gridcraft_core::CellError> {
    use gridcraft_formula::StructItem;
    let body = table.body_range();
    let header_row = if table.header_row {
        Some(table.range.top_row())
    } else {
        None
    };
    let totals_row = if table.totals_row {
        Some(table.range.bottom_row())
    } else {
        None
    };

    let (top, bottom) = if st.specifiers.contains(&StructItem::ThisRow) {
        if !(same_sheet && at_in_table) {
            return Err(gridcraft_core::CellError::Value);
        }
        let Some(b) = body else {
            return Err(gridcraft_core::CellError::Ref);
        };
        if at_row < b.top_row() || at_row > b.bottom_row() {
            return Err(gridcraft_core::CellError::Value);
        }
        (at_row, at_row)
    } else if st.specifiers.contains(&StructItem::All) {
        (table.range.top_row(), table.range.bottom_row())
    } else if st.specifiers.contains(&StructItem::Headers) {
        let Some(hr) = header_row else {
            return Err(gridcraft_core::CellError::Ref);
        };
        if st.specifiers.contains(&StructItem::Data) {
            let b_bottom = body.map_or(hr, |b| b.bottom_row());
            (hr, b_bottom)
        } else {
            (hr, hr)
        }
    } else if st.specifiers.contains(&StructItem::Totals) {
        let Some(tr) = totals_row else {
            return Err(gridcraft_core::CellError::Ref);
        };
        if st.specifiers.contains(&StructItem::Data) {
            let b_top = body.map_or(tr, |b| b.top_row());
            (b_top, tr)
        } else {
            (tr, tr)
        }
    } else {
        let Some(b) = body else {
            return Err(gridcraft_core::CellError::Ref);
        };
        (b.top_row(), b.bottom_row())
    };

    let col_index = |name: &str| -> Option<u32> {
        table
            .columns
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(name))
            .map(|i| table.range.left_column() + i as u32)
    };

    let (left, right) = match (&st.col_start, &st.col_end) {
        (Some(c1), Some(c2)) => {
            let (Some(i1), Some(i2)) = (col_index(c1), col_index(c2)) else {
                return Err(gridcraft_core::CellError::Ref);
            };
            (i1.min(i2), i1.max(i2))
        }
        (Some(c1), None) => {
            let Some(i1) = col_index(c1) else {
                return Err(gridcraft_core::CellError::Ref);
            };
            (i1, i1)
        }
        (None, _) => (table.range.left_column(), table.range.right_column()),
    };

    let start = CellAddr::new(top, left).map_err(|_| gridcraft_core::CellError::Ref)?;
    let end = CellAddr::new(bottom, right).map_err(|_| gridcraft_core::CellError::Ref)?;
    Ok(RangeAddr::new(start, end))
}

fn table_convert_to_range(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let table_arg = p
        .text("table")
        .map_or(String::new(), |t| t.value().to_owned());

    let selection = w.selection().cloned();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let (t_sheet_id, table_idx) = match find_table(selection.as_ref(), book, &table_arg) {
        Ok(pair) => pair,
        Err(o) => return o,
    };
    let (table, t_sheet_name) = match book.sheet(t_sheet_id) {
        Some(s) => match s.tables.get(table_idx) {
            Some(t) => (t.clone(), s.name().to_owned()),
            None => return Outcome::failed(t!("No worksheet is available")),
        },
        None => return Outcome::failed(t!("No worksheet is available")),
    };

    let sheet_ids: Vec<SheetId> = book.sheets().iter().map(|s| s.id()).collect();
    for sid in sheet_ids {
        let shadowed = book
            .names
            .iter()
            .any(|n| n.name.eq_ignore_ascii_case(&table.name) && (n.scope.is_none() || n.scope == Some(sid)));
        let same_sheet = sid == t_sheet_id;
        let Some(sheet) = book.sheet_mut(sid) else {
            continue;
        };
        let mut updates = Vec::new();
        for (addr, cell) in sheet.cells.iter() {
            if let CellContent::Formula { source, .. } = &cell.content
                && let Ok(tokens) = gridcraft_formula::lexer::tokenize(source)
                && let Ok(expr) = gridcraft_formula::parse_tokens(tokens)
            {
                let mut changed = false;
                let make_ref = |range: RangeAddr, relative_row: bool| {
                    let sheet_sel = if same_sheet {
                        gridcraft_formula::SheetSel::Current
                    } else {
                        gridcraft_formula::SheetSel::Named(t_sheet_name.clone())
                    };
                    let anchor = |a: CellAddr| gridcraft_formula::Anchor {
                        row: a.row().saturating_sub(1),
                        col: a.column().saturating_sub(1),
                        row_abs: !relative_row,
                        col_abs: true,
                    };
                    let tl = CellAddr::new(range.top_row(), range.left_column())
                        .unwrap_or(addr);
                    let br = CellAddr::new(range.bottom_row(), range.right_column())
                        .unwrap_or(addr);
                    let kind = if range.is_single_cell() {
                        gridcraft_formula::RefKind::Cell(anchor(tl))
                    } else {
                        gridcraft_formula::RefKind::Range(anchor(tl), anchor(br))
                    };
                    gridcraft_formula::Expr::Ref(gridcraft_formula::Reference {
                        sheet: sheet_sel,
                        kind,
                    })
                };
                let rewritten = expr.map(&mut |node| match node {
                    gridcraft_formula::Expr::Struct(ref st)
                        if st.table.eq_ignore_ascii_case(&table.name)
                            || (st.table.is_empty() && same_sheet && table.contains(addr)) =>
                    {
                        changed = true;
                        let is_this_row = st
                            .specifiers
                            .contains(&gridcraft_formula::StructItem::ThisRow);
                        match resolve_struct_to_range(
                            &table,
                            addr.row(),
                            same_sheet,
                            table.contains(addr),
                            st,
                        ) {
                            Ok(r) => make_ref(r, is_this_row),
                            Err(e) => gridcraft_formula::Expr::Error(e),
                        }
                    }
                    gridcraft_formula::Expr::Name(ref n)
                        if !shadowed && n.eq_ignore_ascii_case(&table.name) =>
                    {
                        changed = true;
                        match table.body_range() {
                            Some(r) => make_ref(r, false),
                            None => gridcraft_formula::Expr::Error(gridcraft_core::CellError::Ref),
                        }
                    }
                    other => other,
                });
                if changed {
                    let mut cloned = match cell.try_clone() {
                        Ok(c) => c,
                        Err(e) => return Outcome::failed(e.to_string()),
                    };
                    cloned.content = CellContent::Formula {
                        source: gridcraft_formula::print(&rewritten),
                        cached: Value::Blank,
                        dirty: true,
                    };
                    updates.push((addr, cloned));
                }
            }
        }
        if let Err(e) = sheet.cells.write_batch(updates) {
            return Outcome::failed(e.to_string());
        }
    }

    if let Some(sheet) = book.sheet_mut(t_sheet_id)
        && table_idx < sheet.tables.len()
    {
        sheet.tables.remove(table_idx);
    }
    Outcome::Done
}

fn table_resize(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let table_arg = p
        .text("table")
        .map_or(String::new(), |t| t.value().to_owned());
    let new_range_str = match p.text("range") {
        Ok(t) => t.value().trim(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let new_range = match new_range_str.parse::<RangeAddr>() {
        Ok(r) => r,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    if new_range.cell_count() > MAX_TABLE_CELLS {
        return Outcome::failed(t!("Selected range is too large for a table."));
    }

    let selection = w.selection().cloned();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let (sheet_id, table_idx) = match find_table(selection.as_ref(), book, &table_arg) {
        Ok(pair) => pair,
        Err(o) => return o,
    };

    let (old_range, header_row, old_cols) = {
        let Some(sheet) = book.sheet(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        let Some(t) = sheet.tables.get(table_idx) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        if (t.header_row && new_range.top_row() != t.range.top_row())
            || !ranges_intersect(new_range, t.range)
        {
            return Outcome::failed(t!("The header row must remain in the table range."));
        }
        if sheet
            .tables
            .iter()
            .enumerate()
            .any(|(idx, other)| idx != table_idx && ranges_intersect(other.range, new_range))
        {
            return Outcome::failed(t!("Selection intersects another table."));
        }
        if sheet.merges.areas().any(|m| ranges_intersect(m, new_range)) {
            return Outcome::failed(t!("A table cannot overlap merged cells."));
        }
        if sheet
            .spill_ranges
            .values()
            .any(|sr| !sr.is_single_cell() && ranges_intersect(*sr, new_range))
        {
            return Outcome::failed(t!(
                "Multi-cell array formulas are not allowed in tables."
            ));
        }
        (t.range, t.header_row, t.columns.clone())
    };

    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let cols = match build_columns(
        sheet,
        new_range,
        header_row,
        Some(&old_cols),
        old_range.left_column(),
    ) {
        Ok(c) => c,
        Err(o) => return o,
    };
    if let Some(t) = sheet.tables.get_mut(table_idx) {
        t.range = new_range;
        t.columns = cols;
    }
    Outcome::Done
}

fn parse_optional_bool(raw: &str, current: bool) -> Result<bool, Outcome> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(!current);
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(Outcome::failed(t!("Expected true or false"))),
    }
}

fn write_totals_row(sheet: &mut Sheet, table: &Table) -> Result<(), Outcome> {
    if !table.totals_row {
        return Ok(());
    }
    let row = table.range.bottom_row();
    for (idx, col) in table.columns.iter().enumerate() {
        let Ok(addr) = CellAddr::new(row, table.range.left_column() + idx as u32) else {
            return Err(Outcome::failed(t!("The block leaves the grid")));
        };
        let mut cell = sheet
            .cells
            .get(addr)
            .try_clone()
            .map_err(|e| Outcome::failed(e.to_string()))?;
        if let Some(formula) = &col.totals_formula {
            let source = formula.strip_prefix('=').unwrap_or(formula).to_owned();
            cell.content = CellContent::Formula {
                source,
                cached: Value::Blank,
                dirty: true,
            };
        } else if let Some(label) = &col.totals_label {
            cell.content = CellContent::Value(Value::text(label.as_str()));
        } else {
            cell.content = CellContent::Value(Value::Blank);
        }
        sheet
            .cells
            .set(addr, cell)
            .map_err(|e| Outcome::failed(e.to_string()))?;
    }
    Ok(())
}

fn table_flag(w: &mut dyn Workspace, p: &ValidatedParams, flag: &str) -> Outcome {
    let table_arg = p
        .text("table")
        .map_or(String::new(), |t| t.value().to_owned());
    let enabled_arg = p
        .text("enabled")
        .map_or(String::new(), |t| t.value().to_owned());

    let selection = w.selection().cloned();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let (sheet_id, table_idx) = match find_table(selection.as_ref(), book, &table_arg) {
        Ok(pair) => pair,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    match flag {
        "header" => {
            let Some(t) = sheet.tables.get_mut(table_idx) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            let next = match parse_optional_bool(&enabled_arg, t.header_row) {
                Ok(v) => v,
                Err(o) => return o,
            };
            t.header_row = next;
        }
        "bandedRows" => {
            let Some(t) = sheet.tables.get_mut(table_idx) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            let next = match parse_optional_bool(&enabled_arg, t.style.show_row_stripes) {
                Ok(v) => v,
                Err(o) => return o,
            };
            t.style.show_row_stripes = next;
        }
        "bandedCols" => {
            let Some(t) = sheet.tables.get_mut(table_idx) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            let next = match parse_optional_bool(&enabled_arg, t.style.show_column_stripes) {
                Ok(v) => v,
                Err(o) => return o,
            };
            t.style.show_column_stripes = next;
        }
        "firstCol" => {
            let Some(t) = sheet.tables.get_mut(table_idx) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            let next = match parse_optional_bool(&enabled_arg, t.style.show_first_column) {
                Ok(v) => v,
                Err(o) => return o,
            };
            t.style.show_first_column = next;
        }
        "lastCol" => {
            let Some(t) = sheet.tables.get_mut(table_idx) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            let next = match parse_optional_bool(&enabled_arg, t.style.show_last_column) {
                Ok(v) => v,
                Err(o) => return o,
            };
            t.style.show_last_column = next;
        }
        "totals" => {
            let (cur, bottom, left, right) = match sheet.tables.get(table_idx) {
                Some(t) => (
                    t.totals_row,
                    t.range.bottom_row(),
                    t.range.left_column(),
                    t.range.right_column(),
                ),
                None => return Outcome::failed(t!("No worksheet is available")),
            };
            let next = match parse_optional_bool(&enabled_arg, cur) {
                Ok(v) => v,
                Err(o) => return o,
            };
            if next != cur {
                if next {
                    if bottom >= MAX_ROW {
                        return Outcome::failed(t!(
                            "There is no room below the table for the total row."
                        ));
                    }
                    let Some(t) = sheet.tables.get_mut(table_idx) else {
                        return Outcome::failed(t!("No worksheet is available"));
                    };
                    t.totals_row = true;
                    let Ok(new_end) = CellAddr::new(bottom + 1, right) else {
                        return Outcome::failed(t!("The block leaves the grid"));
                    };
                    let Ok(tl) = CellAddr::new(t.range.top_row(), t.range.left_column()) else {
                        return Outcome::failed(t!("The block leaves the grid"));
                    };
                    t.range = RangeAddr::new(tl, new_end);
                    let t_name = t.name.clone();
                    if let Some(first) = t.columns.first_mut()
                        && first.totals_label.is_none()
                        && first.totals_formula.is_none()
                    {
                        first.totals_label = Some("Tổng".to_owned());
                    }
                    if t.columns.len() > 1
                        && let Some(last) = t.columns.last_mut()
                        && last.totals_formula.is_none()
                    {
                        last.totals_formula =
                            Some(format!("SUBTOTAL(109,{}[{}])", t_name, last.name));
                    }
                    let snapshot = t.clone();
                    if let Err(o) = write_totals_row(sheet, &snapshot) {
                        return o;
                    }
                } else {
                    for col in left..=right {
                        if let Ok(addr) = CellAddr::new(bottom, col) {
                            let mut cell = match sheet.cells.get(addr).try_clone() {
                                Ok(c) => c,
                                Err(e) => return Outcome::failed(e.to_string()),
                            };
                            cell.content = CellContent::Value(Value::Blank);
                            if let Err(e) = sheet.cells.set(addr, cell) {
                                return Outcome::failed(e.to_string());
                            }
                        }
                    }
                    let Some(t) = sheet.tables.get_mut(table_idx) else {
                        return Outcome::failed(t!("No worksheet is available"));
                    };
                    t.totals_row = false;
                    let new_bottom = bottom.saturating_sub(1).max(t.range.top_row());
                    let Ok(new_end) = CellAddr::new(new_bottom, right) else {
                        return Outcome::failed(t!("The block leaves the grid"));
                    };
                    let Ok(tl) = CellAddr::new(t.range.top_row(), t.range.left_column()) else {
                        return Outcome::failed(t!("The block leaves the grid"));
                    };
                    t.range = RangeAddr::new(tl, new_end);
                }
            }
        }
        _ => {}
    }
    Outcome::Done
}

fn table_style(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let table_arg = p
        .text("table")
        .map_or(String::new(), |t| t.value().to_owned());
    let style = match p.text("style") {
        Ok(t) => t.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    if !super::cf_styles::is_known_table_style(&style) {
        return Outcome::failed_with(
            t!("Unknown table style \"{style}\"."),
            [("style", style)],
        );
    }
    let selection = w.selection().cloned();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let (sheet_id, table_idx) = match find_table(selection.as_ref(), book, &table_arg) {
        Ok(pair) => pair,
        Err(o) => return o,
    };
    if let Some(sheet) = book.sheet_mut(sheet_id)
        && let Some(t) = sheet.tables.get_mut(table_idx)
    {
        t.style.name = style;
    }
    Outcome::Done
}

fn table_total_function(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let table_arg = p
        .text("table")
        .map_or(String::new(), |t| t.value().to_owned());
    let column = match p.text("column") {
        Ok(t) => t.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let func = p.choice("function").map_or("sum", |c| c.value());
    let subtotal_code: Option<u32> = match func {
        "average" => Some(101),
        "countNums" => Some(102),
        "count" => Some(103),
        "max" => Some(104),
        "min" => Some(105),
        "stdDev" => Some(107),
        "sum" => Some(109),
        "var" => Some(110),
        "none" => None,
        _ => Some(109),
    };

    let selection = w.selection().cloned();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let (sheet_id, table_idx) = match find_table(selection.as_ref(), book, &table_arg) {
        Ok(pair) => pair,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(t) = sheet.tables.get_mut(table_idx) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let t_name = t.name.clone();
    let Some(col) = t
        .columns
        .iter_mut()
        .find(|c| c.name.eq_ignore_ascii_case(&column))
    else {
        return Outcome::failed_with(
            t!("Table has no column {column}."),
            [("column", column)],
        );
    };
    col.totals_formula = subtotal_code.map(|code| format!("SUBTOTAL({code},{t_name}[{}])", col.name));
    let snapshot = t.clone();
    if let Err(o) = write_totals_row(sheet, &snapshot) {
        return o;
    }
    Outcome::Done
}

fn unsupported_slicer_timeline(_w: &mut dyn Workspace, _p: &ValidatedParams) -> Outcome {
    Outcome::Unsupported {
        what: t!("Slicer and timeline objects are not yet supported in the worksheet model"),
    }
}

/// Register Table, Design Tab, Slicer, and Timeline commands.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::EnablementFn,
        Undo,
        spec::RunFn,
    );
    let entries: [Entry; 22] = [
        (
            "insert.table",
            t!("Insert table"),
            INSERT_TABLE_PARAMS,
            spec::needs_selection,
            Undo::Undoable,
            insert_table,
        ),
        (
            "table.rename",
            t!("Rename table"),
            TABLE_RENAME_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            table_rename,
        ),
        (
            "table.resize",
            t!("Resize table"),
            TABLE_RESIZE_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            table_resize,
        ),
        (
            "table.convertToRange",
            t!("Convert to range"),
            TABLE_TARGET_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            table_convert_to_range,
        ),
        (
            "table.headerRow",
            t!("Header row"),
            TABLE_FLAG_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            |w, p| table_flag(w, p, "header"),
        ),
        (
            "table.totalRow",
            t!("Total row"),
            TABLE_FLAG_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            |w, p| table_flag(w, p, "totals"),
        ),
        (
            "table.bandedRows",
            t!("Banded rows"),
            TABLE_FLAG_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            |w, p| table_flag(w, p, "bandedRows"),
        ),
        (
            "table.bandedColumns",
            t!("Banded columns"),
            TABLE_FLAG_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            |w, p| table_flag(w, p, "bandedCols"),
        ),
        (
            "table.firstColumn",
            t!("First column"),
            TABLE_FLAG_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            |w, p| table_flag(w, p, "firstCol"),
        ),
        (
            "table.lastColumn",
            t!("Last column"),
            TABLE_FLAG_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            |w, p| table_flag(w, p, "lastCol"),
        ),
        (
            "table.style",
            t!("Table style"),
            TABLE_STYLE_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            table_style,
        ),
        (
            "table.totalFunction",
            t!("Total function"),
            TABLE_TOTAL_FN_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            table_total_function,
        ),
        (
            "insert.slicer",
            t!("Insert slicer"),
            INSERT_SLICER_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            unsupported_slicer_timeline,
        ),
        (
            "table.insertSlicer",
            t!("Insert slicer"),
            INSERT_SLICER_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            unsupported_slicer_timeline,
        ),
        (
            "slicer.toggle",
            t!("Toggle slicer value"),
            SLICER_TOGGLE_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            unsupported_slicer_timeline,
        ),
        (
            "slicer.selectAll",
            t!("Clear slicer filter"),
            SLICER_TARGET_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            unsupported_slicer_timeline,
        ),
        (
            "slicer.clear",
            t!("Clear slicer filter"),
            SLICER_TARGET_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            unsupported_slicer_timeline,
        ),
        (
            "slicer.delete",
            t!("Delete slicer"),
            SLICER_TARGET_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            unsupported_slicer_timeline,
        ),
        (
            "insert.timeline",
            t!("Insert timeline"),
            INSERT_TIMELINE_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            unsupported_slicer_timeline,
        ),
        (
            "timeline.setRange",
            t!("Set timeline range"),
            TIMELINE_RANGE_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            unsupported_slicer_timeline,
        ),
        (
            "timeline.clear",
            t!("Clear timeline filter"),
            TIMELINE_TARGET_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            unsupported_slicer_timeline,
        ),
        (
            "timeline.delete",
            t!("Delete timeline"),
            TIMELINE_TARGET_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            unsupported_slicer_timeline,
        ),
    ];

    for (id, label, params, enabled, undo, run) in entries {
        registry.register(CommandSpec {
            id: CommandId::new(id).map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label,
            description: label,
            menu: None,
            shortcut: None,
            params,
            enabled,
            undo,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
