//! Formula Auditing, Calculation Options, LAMBDA/LET helpers, and Vietnamese functions.
use super::*;
use crate::session::Selection;
use gridcraft_core::{CellRef, Value as GValue};
use gridcraft_formula::{
    Expr,
    ast::{RefKind, SheetSel},
};
use gridcraft_model::{Cell as GCell, Formula, Sheet as GSheet, Workbook as GBook};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr},
    serial::DateSystem,
    value::{CellError, Value},
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::CellContent,
    sheet::{Sheet, SheetId, name as sheet_name},
    workbook::DefinedName,
};

const MAX_EVAL_STEPS: usize = 32;
const MAX_TRACE_RANGE_CELLS: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq)]
struct TraceArrow {
    from_sheet: String,
    from_cell: CellAddr,
    to_sheet: String,
    to_cell: CellAddr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct WatchEntry {
    sheet_id: SheetId,
    sheet_name: String,
    cell: CellAddr,
}

#[derive(Clone, Debug)]
struct CalcOptions {
    iterative: bool,
    max_iterations: u32,
    max_change: f64,
}

impl Default for CalcOptions {
    fn default() -> Self {
        Self {
            iterative: false,
            max_iterations: 100,
            max_change: 0.001,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct DocAuditingState {
    precedent_arrows: Vec<TraceArrow>,
    dependent_arrows: Vec<TraceArrow>,
    show_formulas: BTreeMap<SheetId, bool>,
    watches: Vec<WatchEntry>,
    calc_options: CalcOptions,
}

thread_local! {
    static AUDITING_STATE: RefCell<BTreeMap<u64, DocAuditingState>> = const {
        RefCell::new(BTreeMap::new())
    };
}

/// Whether Show Formulas is on for a sheet of a document, for the grid to draw formulas in
/// place of their results.
pub fn formulas_shown(document: u64, sheet: SheetId) -> bool {
    AUDITING_STATE.with(|state| {
        state
            .borrow()
            .get(&document)
            .and_then(|doc| doc.show_formulas.get(&sheet).copied())
            .unwrap_or(false)
    })
}

fn doc_key(w: &dyn Workspace) -> u64 {
    w.document_id().map_or(0, |id| id.0)
}

fn with_doc_state<R>(w: &dyn Workspace, f: impl FnOnce(&mut DocAuditingState) -> R) -> R {
    let key = doc_key(w);
    AUDITING_STATE.with(|cell| {
        let mut map = cell.borrow_mut();
        let entry = map.entry(key).or_default();
        f(entry)
    })
}

fn active_workbook(w: &dyn Workspace) -> Result<&Workbook, Outcome> {
    w.content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
        .ok_or_else(|| Outcome::failed(t!("No workbook is open")))
}

fn active_workbook_mut(w: &mut dyn Workspace) -> Result<&mut Workbook, Outcome> {
    w.command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
        .ok_or_else(|| Outcome::failed(t!("No workbook is open")))
}

fn parse_optional_cell(
    selection: &Selection,
    p: &ValidatedParams,
    param: &str,
) -> Result<CellAddr, Outcome> {
    let raw = p.text(param).map(|v| v.value().trim()).unwrap_or("");
    if raw.is_empty() {
        return Ok(selection.active_cell);
    }
    raw.parse::<CellAddr>()
        .map_err(|e| Outcome::failed(e.to_string()))
}

fn parse_optional_bool(p: &ValidatedParams, param: &str) -> Option<bool> {
    p.text(param)
        .ok()
        .map(|v| v.value().trim())
        .filter(|s| !s.is_empty())
        .and_then(|s| match s.to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => Some(true),
            "false" | "0" | "no" | "off" => Some(false),
            _ => None,
        })
}

fn to_cell_addr(row0: u32, col0: u32) -> Option<CellAddr> {
    let row = row0.checked_add(1)?;
    let col = col0.checked_add(1)?;
    if row > MAX_ROW || col > MAX_COLUMN {
        return None;
    }
    CellAddr::new(row, col).ok()
}

fn format_target_ref(current_sheet: &str, target_sheet: &str, addr: CellAddr) -> String {
    if sheet_name::equal(current_sheet, target_sheet) {
        addr.to_a1()
    } else {
        format!(
            "{}!{}",
            gridcraft_formula::quote_sheet(target_sheet),
            addr.to_a1()
        )
    }
}

fn format_range_ref(current_sheet: &str, target_sheet: &str, range: RangeAddr) -> String {
    let body = if range.first() == range.second() {
        range.first().to_a1()
    } else {
        range.to_a1()
    };
    if sheet_name::equal(current_sheet, target_sheet) {
        body
    } else {
        format!("{}!{body}", gridcraft_formula::quote_sheet(target_sheet))
    }
}

fn resolve_sheet_names(book: &Workbook, formula_sheet: &str, sel: &SheetSel) -> Vec<String> {
    match sel {
        SheetSel::Current => vec![formula_sheet.to_owned()],
        SheetSel::Named(name) => {
            if let Some(sheet) = book.sheet_named(name) {
                vec![sheet.name().to_owned()]
            } else {
                vec![name.clone()]
            }
        }
        SheetSel::Span(start, end) => {
            let mut in_span = false;
            let mut out = Vec::new();
            for sheet in book.sheets() {
                let sname = sheet.name();
                if sheet_name::equal(sname, start) || sheet_name::equal(sname, end) {
                    out.push(sname.to_owned());
                    if !sheet_name::equal(start, end) {
                        in_span = !in_span;
                    }
                } else if in_span {
                    out.push(sname.to_owned());
                }
            }
            out
        }
    }
}

fn reference_hits_cell(
    book: &Workbook,
    formula_sheet: &str,
    reference: &gridcraft_formula::ast::Reference,
    target_sheet: &str,
    target_cell: CellAddr,
) -> bool {
    let sheets = resolve_sheet_names(book, formula_sheet, &reference.sheet);
    if !sheets.iter().any(|s| sheet_name::equal(s, target_sheet)) {
        return false;
    }
    let row0 = target_cell.row().saturating_sub(1);
    let col0 = target_cell.column().saturating_sub(1);
    match &reference.kind {
        RefKind::Cell(a) => a.row == row0 && a.col == col0,
        RefKind::Range(a, b) => {
            let r0 = a.row.min(b.row);
            let r1 = a.row.max(b.row);
            let c0 = a.col.min(b.col);
            let c1 = a.col.max(b.col);
            (r0..=r1).contains(&row0) && (c0..=c1).contains(&col0)
        }
        RefKind::Rows(r0, _, r1, _) => {
            let lo = (*r0).min(*r1);
            let hi = (*r0).max(*r1);
            (lo..=hi).contains(&row0)
        }
        RefKind::Cols(c0, _, c1, _) => {
            let lo = (*c0).min(*c1);
            let hi = (*c0).max(*c1);
            (lo..=hi).contains(&col0)
        }
    }
}

fn collect_precedents(
    book: &Workbook,
    sheet_name_str: &str,
    source: &str,
) -> (Vec<(String, CellAddr)>, Vec<String>) {
    let Ok(expr) = gridcraft_formula::parse(source) else {
        return (Vec::new(), Vec::new());
    };
    let mut cells = Vec::new();
    let mut labels = Vec::new();
    let mut seen_labels = BTreeSet::new();
    for reference in expr.references() {
        let target_sheets = resolve_sheet_names(book, sheet_name_str, &reference.sheet);
        for target_sheet in target_sheets {
            match &reference.kind {
                RefKind::Cell(a) => {
                    if let Some(addr) = to_cell_addr(a.row, a.col) {
                        let label = format_target_ref(sheet_name_str, &target_sheet, addr);
                        if seen_labels.insert(label.clone()) {
                            labels.push(label);
                        }
                        cells.push((target_sheet.clone(), addr));
                    }
                }
                RefKind::Range(a, b) => {
                    if let (Some(c1), Some(c2)) =
                        (to_cell_addr(a.row, a.col), to_cell_addr(b.row, b.col))
                    {
                        let range = RangeAddr::new(c1, c2);
                        let label = format_range_ref(sheet_name_str, &target_sheet, range);
                        if seen_labels.insert(label.clone()) {
                            labels.push(label);
                        }
                        let total = (range.row_count() as usize)
                            .saturating_mul(range.column_count() as usize);
                        if total <= MAX_TRACE_RANGE_CELLS {
                            for r in range.top_row()..=range.bottom_row() {
                                for c in range.left_column()..=range.right_column() {
                                    if let Ok(addr) = CellAddr::new(r, c) {
                                        cells.push((target_sheet.clone(), addr));
                                    }
                                }
                            }
                        } else {
                            cells.push((target_sheet.clone(), range.first()));
                        }
                    }
                }
                RefKind::Rows(r0, _, r1, _) => {
                    let lo = (*r0).min(*r1).saturating_add(1);
                    let hi = (*r0).max(*r1).saturating_add(1);
                    let label = if sheet_name::equal(sheet_name_str, &target_sheet) {
                        format!("{lo}:{hi}")
                    } else {
                        format!(
                            "{}!{lo}:{hi}",
                            gridcraft_formula::quote_sheet(&target_sheet)
                        )
                    };
                    if seen_labels.insert(label.clone()) {
                        labels.push(label);
                    }
                    if let Ok(addr) = CellAddr::new(lo.min(MAX_ROW), 1) {
                        cells.push((target_sheet.clone(), addr));
                    }
                }
                RefKind::Cols(c0, _, c1, _) => {
                    let lo = gridcraft_core::col_to_letters((*c0).min(*c1));
                    let hi = gridcraft_core::col_to_letters((*c0).max(*c1));
                    let label = if sheet_name::equal(sheet_name_str, &target_sheet) {
                        format!("{lo}:{hi}")
                    } else {
                        format!(
                            "{}!{lo}:{hi}",
                            gridcraft_formula::quote_sheet(&target_sheet)
                        )
                    };
                    if seen_labels.insert(label.clone()) {
                        labels.push(label);
                    }
                    if let Some(addr) = to_cell_addr(0, (*c0).min(*c1)) {
                        cells.push((target_sheet.clone(), addr));
                    }
                }
            }
        }
    }
    (cells, labels)
}

fn collect_dependents(
    book: &Workbook,
    target_sheet: &str,
    target_cell: CellAddr,
) -> Vec<(String, CellAddr)> {
    let mut deps = Vec::new();
    for sheet in book.sheets() {
        let sname = sheet.name();
        for (addr, cell) in sheet.cells.iter() {
            if let CellContent::Formula { source, .. } = &cell.content
                && let Ok(expr) = gridcraft_formula::parse(source)
                && expr
                    .references()
                    .into_iter()
                    .any(|r| reference_hits_cell(book, sname, r, target_sheet, target_cell))
            {
                deps.push((sname.to_owned(), addr));
            }
        }
    }
    deps
}

fn trace_precedents(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let target = match parse_optional_cell(&selection, p, "cell") {
        Ok(c) => c,
        Err(e) => return e,
    };
    let book = match active_workbook(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let source = match &sheet.cells.get(target).content {
        CellContent::Formula { source, .. } => source.as_str(),
        _ => return Outcome::done_with_text("Ô không có ô tiền lệ.", Vec::new()),
    };
    let (cells, labels) = collect_precedents(book, sheet.name(), source);
    if labels.is_empty() {
        return Outcome::done_with_text("Ô không có ô tiền lệ.", Vec::new());
    }
    let sheet_name_owned = sheet.name().to_owned();
    with_doc_state(w, |state| {
        for (from_sheet, from_cell) in &cells {
            let arrow = TraceArrow {
                from_sheet: from_sheet.clone(),
                from_cell: *from_cell,
                to_sheet: sheet_name_owned.clone(),
                to_cell: target,
            };
            if !state.precedent_arrows.contains(&arrow) {
                state.precedent_arrows.push(arrow);
            }
        }
    });
    Outcome::done_with_text(
        format!("Ô tiền lệ của {}: {}", target.to_a1(), labels.join(", ")),
        Vec::new(),
    )
}

fn trace_dependents(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let target = match parse_optional_cell(&selection, p, "cell") {
        Ok(c) => c,
        Err(e) => return e,
    };
    let book = match active_workbook(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let deps = collect_dependents(book, sheet.name(), target);
    if deps.is_empty() {
        return Outcome::done_with_text("Ô không có ô phụ thuộc.", Vec::new());
    }
    let labels: Vec<String> = deps
        .iter()
        .map(|(sname, addr)| format_target_ref(sheet.name(), sname, *addr))
        .collect();
    let sheet_name_owned = sheet.name().to_owned();
    with_doc_state(w, |state| {
        for (to_sheet, to_cell) in &deps {
            let arrow = TraceArrow {
                from_sheet: sheet_name_owned.clone(),
                from_cell: target,
                to_sheet: to_sheet.clone(),
                to_cell: *to_cell,
            };
            if !state.dependent_arrows.contains(&arrow) {
                state.dependent_arrows.push(arrow);
            }
        }
    });
    Outcome::done_with_text(
        format!("Ô phụ thuộc của {}: {}", target.to_a1(), labels.join(", ")),
        Vec::new(),
    )
}

fn trace_error(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let start = match parse_optional_cell(&selection, p, "cell") {
        Ok(c) => c,
        Err(e) => return e,
    };
    let book = match active_workbook(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let Some(start_sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Value::Error(start_err) = start_sheet.cells.get(start).cached_value() else {
        return Outcome::done_with_text("Ô không có lỗi.", Vec::new());
    };
    let mut visited = BTreeSet::new();
    let mut chain = Vec::new();
    let mut arrows = Vec::new();
    let mut current = (start_sheet.name().to_owned(), start);
    let mut root_err = *start_err;
    for _ in 0..64 {
        if !visited.insert((current.0.clone(), current.1)) {
            break;
        }
        chain.push(format_target_ref(start_sheet.name(), &current.0, current.1));
        let Some(cur_sheet) = book.sheet_named(&current.0) else {
            break;
        };
        let CellContent::Formula { source, .. } = &cur_sheet.cells.get(current.1).content else {
            break;
        };
        let (precs, _) = collect_precedents(book, &current.0, source);
        let next_err = precs.into_iter().find_map(|(psheet, pcell)| {
            let s = book.sheet_named(&psheet)?;
            if let Value::Error(e) = s.cells.get(pcell).cached_value() {
                Some((psheet, pcell, *e))
            } else {
                None
            }
        });
        let Some((psheet, pcell, perr)) = next_err else {
            break;
        };
        arrows.push(TraceArrow {
            from_sheet: psheet.clone(),
            from_cell: pcell,
            to_sheet: current.0.clone(),
            to_cell: current.1,
        });
        root_err = perr;
        current = (psheet, pcell);
    }
    with_doc_state(w, |state| {
        for arrow in arrows {
            if !state.precedent_arrows.contains(&arrow) {
                state.precedent_arrows.push(arrow);
            }
        }
    });
    Outcome::done_with_text(
        format!(
            "Truy vết lỗi ({}): {}",
            root_err.interchange_text(),
            chain.join(" <- ")
        ),
        Vec::new(),
    )
}

fn select_precedents(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let target = match parse_optional_cell(&selection, p, "cell") {
        Ok(c) => c,
        Err(e) => return e,
    };
    let book = match active_workbook(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let CellContent::Formula { source, .. } = &sheet.cells.get(target).content else {
        return Outcome::done_with_text("Ô không có ô tiền lệ.", Vec::new());
    };
    let (cells, labels) = collect_precedents(book, sheet.name(), source);
    let same_sheet: Vec<CellAddr> = cells
        .iter()
        .filter(|(s, _)| sheet_name::equal(s, &selection.sheet))
        .map(|(_, c)| *c)
        .collect();
    if let Some(first) = same_sheet.first().copied() {
        let mut next = Selection::new(selection.sheet.clone(), first);
        next.areas = same_sheet
            .into_iter()
            .map(|c| RangeAddr::new(c, c))
            .collect();
        if let Err(e) = w.command_set_selection(next) {
            return Outcome::failed(e);
        }
    }
    if labels.is_empty() {
        Outcome::done_with_text("Ô không có ô tiền lệ.", Vec::new())
    } else {
        Outcome::done_with_text(
            format!("Đã chọn ô tiền lệ: {}", labels.join(", ")),
            Vec::new(),
        )
    }
}

fn select_dependents(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let target = match parse_optional_cell(&selection, p, "cell") {
        Ok(c) => c,
        Err(e) => return e,
    };
    let book = match active_workbook(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let deps = collect_dependents(book, sheet.name(), target);
    if deps.is_empty() {
        return Outcome::done_with_text("Ô không có ô phụ thuộc.", Vec::new());
    }
    let labels: Vec<String> = deps
        .iter()
        .map(|(sname, addr)| format_target_ref(sheet.name(), sname, *addr))
        .collect();
    let same_sheet: Vec<CellAddr> = deps
        .iter()
        .filter(|(s, _)| sheet_name::equal(s, &selection.sheet))
        .map(|(_, c)| *c)
        .collect();
    if let Some(first) = same_sheet.first().copied() {
        let mut next = Selection::new(selection.sheet.clone(), first);
        next.areas = same_sheet
            .into_iter()
            .map(|c| RangeAddr::new(c, c))
            .collect();
        if let Err(e) = w.command_set_selection(next) {
            return Outcome::failed(e);
        }
    }
    Outcome::done_with_text(
        format!("Đã chọn ô phụ thuộc: {}", labels.join(", ")),
        Vec::new(),
    )
}

fn remove_arrows(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    with_doc_state(w, |state| {
        state.precedent_arrows.clear();
        state.dependent_arrows.clear();
    });
    Outcome::Done
}

fn show_formulas(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let vietnamese = w.locale().is_none_or(|l| l.tag() == "vi-VN");
    let explicit = parse_optional_bool(p, "enabled");
    let book = match active_workbook(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let sheet_id = sheet.id();
    let now_enabled = with_doc_state(w, |state| {
        let cur = state.show_formulas.get(&sheet_id).copied().unwrap_or(false);
        let next = explicit.unwrap_or(!cur);
        state.show_formulas.insert(sheet_id, next);
        next
    });
    if !now_enabled {
        return Outcome::done_with_text("Đã tắt chế độ hiển thị công thức.", Vec::new());
    }
    let mut lines = Vec::new();
    for (addr, cell) in sheet.cells.iter() {
        if let CellContent::Formula { source, .. } = &cell.content {
            let shown = crate::calculation::display_formula(source, vietnamese);
            lines.push(format!("{}: {shown}", addr.to_a1()));
        }
    }
    if lines.is_empty() {
        Outcome::done_with_text("Đã bật chế độ hiển thị công thức.", Vec::new())
    } else {
        Outcome::done_with_text(
            format!("Đã bật hiển thị công thức:\n{}", lines.join("\n")),
            Vec::new(),
        )
    }
}

const fn error_explanation_vi(err: CellError) -> &'static str {
    match err {
        CellError::DivisionByZero => "Công thức chia cho 0 hoặc ô trống.",
        CellError::BrokenReference => "Tham chiếu ô hoặc trang tính không còn hợp lệ.",
        CellError::UnknownName => "Tên hàm hoặc tên vùng không được nhận diện.",
        CellError::WrongType => "Kiểu dữ liệu hoặc đối số trong công thức không phù hợp.",
        CellError::NotAvailable => "Không tìm thấy giá trị phù hợp.",
        CellError::InvalidNumber => "Giá trị số không hợp lệ hoặc vượt quá giới hạn tính toán.",
        CellError::EmptyIntersection => "Hai vùng tham chiếu không có phần giao nhau.",
        CellError::BlockedSpill => "Vùng kết quả mảng bị cản bởi ô có dữ liệu.",
        CellError::Uncomputable => "Không thể tính toán công thức (có thể do tham chiếu vòng).",
        CellError::StillLoading => "Dữ liệu đang được tải.",
    }
}

fn error_checking(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let book = match active_workbook(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let mut findings = Vec::new();
    for (addr, cell) in sheet.cells.iter() {
        if let Value::Error(err) = cell.cached_value() {
            findings.push(format!(
                "{}: {} - {}",
                addr.to_a1(),
                err.interchange_text(),
                error_explanation_vi(*err)
            ));
        }
    }
    if findings.is_empty() {
        Outcome::done_with_text("Không tìm thấy lỗi.", Vec::new())
    } else {
        Outcome::done_with_text(findings.join("\n"), Vec::new())
    }
}

fn into_grid_value(value: &Value) -> GValue {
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

fn build_shadow_workbook(book: &Workbook, system: DateSystem) -> GBook {
    let mut shadow = GBook::new();
    shadow.sheets.clear();
    shadow.date_system = if system == DateSystem::Y1904 {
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
            let mut output = GCell::value(into_grid_value(cell.cached_value()));
            if let CellContent::Formula { source, .. } = &cell.content {
                output.formula = Some(Arc::new(Formula::new(source)));
            }
            target.set_cell(CellRef::new(at.row() - 1, at.column() - 1), output);
        }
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
    shadow
}

fn gvalue_to_expr(val: &GValue) -> Expr {
    match val {
        GValue::Empty => Expr::Number(0.0),
        GValue::Number(n) if n.is_finite() => Expr::Number(*n),
        GValue::Number(_) => Expr::Error(gridcraft_core::CellError::Num),
        GValue::Text(s) => Expr::Text(Arc::from(s.as_ref())),
        GValue::Bool(b) => Expr::Bool(*b),
        GValue::Error(e) => Expr::Error(*e),
        GValue::Array(a) => {
            let rows = (0..a.rows)
                .map(|r| {
                    (0..a.cols)
                        .map(|c| {
                            a.data
                                .get(r.saturating_mul(a.cols).saturating_add(c))
                                .map_or(Expr::Number(0.0), gvalue_to_expr)
                        })
                        .collect()
                })
                .collect();
            Expr::Array(rows)
        }
    }
}

const fn is_literal_expr(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Number(_) | Expr::Text(_) | Expr::Bool(_) | Expr::Error(_) | Expr::Array(_)
    )
}

fn unwrap_literal_paren(expr: Expr) -> Expr {
    match expr {
        Expr::Paren(inner) if is_literal_expr(&inner) => *inner,
        other => other,
    }
}

fn substitute_scalar_refs(
    expr: Expr,
    shadow: &GBook,
    sheet_idx: usize,
    at: CellRef,
) -> (Expr, bool) {
    let mut changed = false;
    let out = expr.map(&mut |node| match node {
        Expr::Ref(ref r) if matches!(r.kind, RefKind::Cell(_)) => {
            changed = true;
            let val = gridcraft_calc::evaluate_expr(shadow, sheet_idx, at, &node);
            gvalue_to_expr(&val)
        }
        other => other,
    });
    (out, changed)
}

fn reduce_one_step(expr: Expr, shadow: &GBook, sheet_idx: usize, at: CellRef) -> (Expr, bool) {
    match expr {
        Expr::Paren(inner) => {
            if is_literal_expr(&inner) {
                (*inner, true)
            } else {
                let (next, changed) = reduce_one_step(*inner, shadow, sheet_idx, at);
                if is_literal_expr(&next) {
                    (next, true)
                } else {
                    (Expr::Paren(Box::new(next)), changed)
                }
            }
        }
        Expr::Unary(op, inner) => {
            if is_literal_expr(&inner) {
                let node = Expr::Unary(op, inner);
                let val = gridcraft_calc::evaluate_expr(shadow, sheet_idx, at, &node);
                (gvalue_to_expr(&val), true)
            } else {
                let (next, changed) = reduce_one_step(*inner, shadow, sheet_idx, at);
                (
                    Expr::Unary(op, Box::new(unwrap_literal_paren(next))),
                    changed,
                )
            }
        }
        Expr::Binary(op, left, right) => {
            if is_literal_expr(&left) && is_literal_expr(&right) {
                let node = Expr::Binary(op, left, right);
                let val = gridcraft_calc::evaluate_expr(shadow, sheet_idx, at, &node);
                (gvalue_to_expr(&val), true)
            } else {
                let (next_l, changed_l) = reduce_one_step(*left, shadow, sheet_idx, at);
                if changed_l {
                    (
                        Expr::Binary(op, Box::new(unwrap_literal_paren(next_l)), right),
                        true,
                    )
                } else {
                    let (next_r, changed_r) = reduce_one_step(*right, shadow, sheet_idx, at);
                    (
                        Expr::Binary(
                            op,
                            Box::new(unwrap_literal_paren(next_l)),
                            Box::new(unwrap_literal_paren(next_r)),
                        ),
                        changed_r,
                    )
                }
            }
        }
        Expr::Call(name, args) => {
            let mut new_args = Vec::with_capacity(args.len());
            let mut reduced_child = false;
            for arg in args {
                if !reduced_child
                    && !is_literal_expr(&arg)
                    && !matches!(arg, Expr::Ref(_) | Expr::Missing)
                {
                    let (next, changed) = reduce_one_step(arg, shadow, sheet_idx, at);
                    reduced_child = changed;
                    new_args.push(unwrap_literal_paren(next));
                } else {
                    new_args.push(arg);
                }
            }
            if reduced_child {
                (Expr::Call(name, new_args), true)
            } else {
                let node = Expr::Call(name, new_args);
                let val = gridcraft_calc::evaluate_expr(shadow, sheet_idx, at, &node);
                (gvalue_to_expr(&val), true)
            }
        }
        Expr::Invoke(callee, args) => {
            let mut new_args = Vec::with_capacity(args.len());
            let mut reduced_child = false;
            for arg in args {
                if !reduced_child
                    && !is_literal_expr(&arg)
                    && !matches!(arg, Expr::Ref(_) | Expr::Missing)
                {
                    let (next, changed) = reduce_one_step(arg, shadow, sheet_idx, at);
                    reduced_child = changed;
                    new_args.push(unwrap_literal_paren(next));
                } else {
                    new_args.push(arg);
                }
            }
            if reduced_child {
                (Expr::Invoke(callee, new_args), true)
            } else {
                let node = Expr::Invoke(callee, new_args);
                let val = gridcraft_calc::evaluate_expr(shadow, sheet_idx, at, &node);
                (gvalue_to_expr(&val), true)
            }
        }
        Expr::Name(_) => {
            let val = gridcraft_calc::evaluate_expr(shadow, sheet_idx, at, &expr);
            (gvalue_to_expr(&val), true)
        }
        other => (other, false),
    }
}

fn evaluate_formula(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let vietnamese = w.locale().is_none_or(|l| l.tag() == "vi-VN");
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let target = match parse_optional_cell(&selection, p, "cell") {
        Ok(c) => c,
        Err(e) => return e,
    };
    let system = w.date_system().unwrap_or_default();
    let book = match active_workbook(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let Some(sheet_idx) = book
        .sheets()
        .iter()
        .position(|s| sheet_name::equal(s.name(), &selection.sheet))
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheets().get(sheet_idx) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let CellContent::Formula { source, .. } = &sheet.cells.get(target).content else {
        return Outcome::failed("Ô không chứa công thức.");
    };
    let Ok(mut expr) = gridcraft_formula::parse(source) else {
        return Outcome::failed(t!("Invalid formula at position"));
    };
    let shadow = build_shadow_workbook(book, system);
    let at = CellRef::new(target.row() - 1, target.column() - 1);
    let mut steps = vec![format!("={}", gridcraft_formula::print(&expr))];
    let (substituted, had_refs) = substitute_scalar_refs(expr, &shadow, sheet_idx, at);
    expr = substituted;
    if had_refs {
        steps.push(format!("={}", gridcraft_formula::print(&expr)));
    }
    for _ in 0..MAX_EVAL_STEPS {
        if is_literal_expr(&expr) {
            break;
        }
        let (next, changed) = reduce_one_step(expr, &shadow, sheet_idx, at);
        expr = next;
        if !changed {
            break;
        }
        let line = if is_literal_expr(&expr) {
            gridcraft_formula::print(&expr)
        } else {
            format!("={}", gridcraft_formula::print(&expr))
        };
        if steps.last() != Some(&line) {
            steps.push(line);
        }
    }
    // Shown in the user's notation: 6,4 and semicolons in Vietnamese, as the formula bar does.
    let shown: Vec<String> = steps
        .iter()
        .map(|line| match line.strip_prefix('=') {
            Some(body) => crate::calculation::display_formula(body, vietnamese),
            None => crate::calculation::display_formula(line, vietnamese)
                .trim_start_matches('=')
                .to_owned(),
        })
        .collect();
    Outcome::done_with_text(shown.join("\n"), Vec::new())
}

fn format_display_value(val: &Value) -> String {
    match val {
        Value::Blank => String::new(),
        Value::Number(n) => {
            if n.fract() == 0.0 && n.abs() < 1e15 {
                format!("{}", *n as i64)
            } else {
                n.to_string()
            }
        }
        Value::Text(s) => s.to_string(),
        Value::Logical(true) => "TRUE".to_owned(),
        Value::Logical(false) => "FALSE".to_owned(),
        Value::Error(e) => e.interchange_text().to_owned(),
    }
}

fn watch_window(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let action = p.choice("action").map(|c| c.value()).unwrap_or("list");
    let book = match active_workbook(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let sheet_param = p.text("sheet").map(|v| v.value().trim()).unwrap_or("");
    let target_sheet_name = if sheet_param.is_empty() {
        selection.sheet.as_str()
    } else {
        sheet_param
    };
    match action {
        "add" => {
            let Some(sheet) = book.sheet_named(target_sheet_name) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            let cell = match parse_optional_cell(&selection, p, "cell") {
                Ok(c) => c,
                Err(e) => return e,
            };
            let entry = WatchEntry {
                sheet_id: sheet.id(),
                sheet_name: sheet.name().to_owned(),
                cell,
            };
            with_doc_state(w, |state| {
                if !state
                    .watches
                    .iter()
                    .any(|e| e.sheet_id == entry.sheet_id && e.cell == entry.cell)
                {
                    state.watches.push(entry.clone());
                }
            });
            Outcome::done_with_text(
                format!(
                    "Đã thêm theo dõi: {}!{}",
                    gridcraft_formula::quote_sheet(sheet.name()),
                    cell.to_a1()
                ),
                Vec::new(),
            )
        }
        "remove" => {
            let Some(sheet) = book.sheet_named(target_sheet_name) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            let cell = match parse_optional_cell(&selection, p, "cell") {
                Ok(c) => c,
                Err(e) => return e,
            };
            let sid = sheet.id();
            with_doc_state(w, |state| {
                state
                    .watches
                    .retain(|e| !(e.sheet_id == sid && e.cell == cell));
            });
            Outcome::done_with_text(
                format!(
                    "Đã xóa theo dõi: {}!{}",
                    gridcraft_formula::quote_sheet(sheet.name()),
                    cell.to_a1()
                ),
                Vec::new(),
            )
        }
        "clear" => {
            with_doc_state(w, |state| state.watches.clear());
            Outcome::done_with_text("Đã xóa toàn bộ cửa sổ theo dõi.", Vec::new())
        }
        _ => {
            let entries: Vec<WatchEntry> = with_doc_state(w, |state| {
                state.watches.retain(|e| {
                    book.sheet(e.sheet_id)
                        .is_some_and(|s| sheet_name::equal(s.name(), &e.sheet_name))
                });
                state.watches.clone()
            });
            if entries.is_empty() {
                return Outcome::done_with_text("Cửa sổ theo dõi trống.", Vec::new());
            }
            let mut lines = Vec::new();
            for entry in entries {
                if let Some(sheet) = book.sheet(entry.sheet_id) {
                    let cell_data = sheet.cells.get(entry.cell);
                    let val_text = format_display_value(cell_data.cached_value());
                    let formula_part = match &cell_data.content {
                        CellContent::Formula { source, .. } => format!(" (={source})"),
                        _ => String::new(),
                    };
                    lines.push(format!(
                        "{}!{}: {}{}",
                        gridcraft_formula::quote_sheet(sheet.name()),
                        entry.cell.to_a1(),
                        val_text,
                        formula_part
                    ));
                }
            }
            Outcome::done_with_text(lines.join("\n"), Vec::new())
        }
    }
}

fn calculation_options(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let mode = p.choice("mode").map(|c| c.value()).unwrap_or("automatic");
    let iterative = parse_optional_bool(p, "iterative");
    let max_iter = p
        .number("maxIterations")
        .ok()
        .map(|v| v.value())
        .filter(|n| n.is_finite() && *n >= 1.0 && *n <= 32767.0)
        .map(|n| n.round() as u32);
    let max_change = p
        .number("maxChange")
        .ok()
        .map(|v| v.value())
        .filter(|n| n.is_finite() && *n > 0.0);

    let opts = with_doc_state(w, |state| {
        if let Some(it) = iterative {
            state.calc_options.iterative = it;
        }
        if let Some(mi) = max_iter {
            state.calc_options.max_iterations = mi;
        }
        if let Some(mc) = max_change {
            state.calc_options.max_change = mc;
        }
        state.calc_options.clone()
    });
    let book = match active_workbook_mut(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    book.manual_calculation = mode == "manual";
    Outcome::done_with_text(
        format!(
            "Chế độ tính: {}, Tính lặp: {} (tối đa {} lần, sai số {})",
            if book.manual_calculation {
                "Thủ công"
            } else {
                "Tự động"
            },
            if opts.iterative { "Bật" } else { "Tắt" },
            opts.max_iterations,
            opts.max_change
        ),
        Vec::new(),
    )
}

fn calculate_sheet(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let system = w.date_system().unwrap_or_default();
    let book = match active_workbook_mut(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let Some(sheet_idx) = book
        .sheets()
        .iter()
        .position(|s| sheet_name::equal(s.name(), &selection.sheet))
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let mut shadow = build_shadow_workbook(book, system);
    let Some(sheet_id) = book.sheets().get(sheet_idx).map(Sheet::id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    // Other sheets keep the values they have (as Excel's Shift+F9): their formulas become
    // constants, so the evaluator recalculates only this sheet, in dependency order.
    for (idx, target) in shadow.sheets.iter_mut().enumerate() {
        if idx == sheet_idx {
            continue;
        }
        let target = Arc::make_mut(target);
        let formulas: Vec<CellRef> = target
            .cells
            .iter()
            .filter(|(_, c)| c.formula.is_some())
            .map(|(at, _)| at)
            .collect();
        for at in formulas {
            if let Some(cell) = target.cell(at) {
                let constant = GCell::value(cell.value.clone());
                target.set_cell(at, constant);
            }
        }
    }
    // The evaluator bounds its own depth; a dedicated stack keeps a deep chain off the
    // caller's stack, as the full recalculation does.
    let shadow = match std::thread::Builder::new()
        .name("vietcell-calculate-sheet".into())
        .stack_size(32 * 1024 * 1024)
        .spawn(move || {
            let mut calc = gridcraft_calc::Calc::new();
            // NOW() and TODAY() read the local clock, as a full recalculation does.
            calc.fixed_now = Some(crate::calculation::local_now_serial());
            calc.recalc_all(&mut shadow);
            shadow
        })
        .map_err(|e| e.to_string())
        .and_then(|h| {
            h.join()
                .map_err(|_| t!("Calculation could not finish").to_owned())
        }) {
        Ok(shadow) => shadow,
        Err(e) => return Outcome::failed(e),
    };
    let Some(result) = shadow.sheets.get(sheet_idx) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let mut updates = Vec::new();
    if let Some(sheet) = book.sheet(sheet_id) {
        for (at, cell) in sheet.cells.iter() {
            if let CellContent::Formula { source, .. } = &cell.content {
                let val = result
                    .cell(CellRef::new(at.row() - 1, at.column() - 1))
                    .map_or(GValue::Empty, |c| c.value.clone());
                let mut updated = cell.clone();
                updated.content = CellContent::Formula {
                    source: source.clone(),
                    cached: from_grid_value(&val),
                    dirty: false,
                };
                updates.push((at, updated));
            }
        }
    }
    let Some(sheet_mut) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(e) = sheet_mut.cells.write_batch(updates) {
        return Outcome::failed(e.to_string());
    }
    // Other sheets keep their old results, so the manual-mode notice still applies.
    if book.manual_calculation {
        return Outcome::done_with(vec![crate::cmd::outcome::Warning::plain(t!(
            "Manual calculation: press F9 to refresh results"
        ))]);
    }
    Outcome::Done
}

fn list_names(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let book = match active_workbook(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    if book.names.is_empty() {
        return Outcome::done_with_text("Chưa có tên định nghĩa hoặc hàm LAMBDA nào.", Vec::new());
    }
    let lines: Vec<String> = book
        .names
        .iter()
        .map(|n| {
            let scope_label = n
                .scope
                .and_then(|sid| book.sheet(sid))
                .map_or("Workbook", |s| s.name());
            format!("{} [{}]: ={}", n.name, scope_label, n.formula)
        })
        .collect();
    Outcome::done_with_text(lines.join("\n"), Vec::new())
}

fn define_lambda(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let name = p
        .text("name")
        .map(|v| v.value().trim())
        .unwrap_or("")
        .to_owned();
    if name.is_empty() {
        return Outcome::failed(t!("Use a valid name, not a cell address or R1C1 reference"));
    }
    let params_raw = p.text("params").map(|v| v.value().trim()).unwrap_or("");
    let body_raw = p.text("body").map(|v| v.value().trim()).unwrap_or("");
    if body_raw.is_empty() {
        return Outcome::failed(t!("Invalid formula at position"));
    }
    let vi = w.locale().is_none_or(|l| l.tag() == "vi-VN");
    // The parameter list may be separated by the locale's list separator, by commas or by
    // spaces; the pieces are joined with the separator the formula is parsed with, which under
    // vi-VN is the semicolon (a comma there is the decimal mark).
    let separator = if vi { ";" } else { "," };
    let mut parts: Vec<&str> = params_raw
        .split(|c: char| c == ';' || c == ',' || c.is_whitespace())
        .filter(|p| !p.is_empty())
        .collect();
    parts.push(body_raw);
    let lambda_src = format!("LAMBDA({})", parts.join(separator));
    let canonical = match crate::calculation::parse_entry(&lambda_src, vi) {
        Ok(c) => c,
        Err(e) => return Outcome::failed(e),
    };
    let comment = p
        .text("comment")
        .map(|v| v.value().trim())
        .unwrap_or("")
        .to_owned();
    let replace = p.logical("replace").is_ok_and(|v| v.value());
    let book = match active_workbook_mut(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    if let Some(existing) = book
        .names
        .iter_mut()
        .find(|n| n.scope.is_none() && gridcraft_formula::same_name(&n.name, &name))
    {
        if !replace {
            return Outcome::failed(t!(
                "This name already exists; enable Replace definition to edit it"
            ));
        }
        existing.formula = canonical;
        existing.comment = comment;
    } else {
        book.names.push(DefinedName {
            name,
            scope: None,
            formula: canonical,
            comment,
            hidden: false,
        });
    }
    Outcome::Done
}

fn eval_let(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let formula_raw = p.text("formula").map(|v| v.value().trim()).unwrap_or("");
    let body = formula_raw.strip_prefix('=').unwrap_or(formula_raw);
    let vi = w.locale().is_none_or(|l| l.tag() == "vi-VN");
    let canonical = match crate::calculation::parse_entry(body, vi) {
        Ok(c) => c,
        Err(_) => match crate::calculation::parse_entry(body, !vi) {
            Ok(c) => c,
            Err(e) => return Outcome::failed(e),
        },
    };
    let Ok(expr) = gridcraft_formula::parse(&canonical) else {
        return Outcome::failed(t!("Invalid formula at position"));
    };
    let system = w.date_system().unwrap_or_default();
    let book = match active_workbook(w) {
        Ok(b) => b,
        Err(e) => return e,
    };
    let sheet_idx = book
        .sheets()
        .iter()
        .position(|s| sheet_name::equal(s.name(), &selection.sheet))
        .unwrap_or(0);
    let shadow = build_shadow_workbook(book, system);
    let at = CellRef::new(
        selection.active_cell.row() - 1,
        selection.active_cell.column() - 1,
    );
    let val = from_grid_value(&gridcraft_calc::evaluate_expr(
        &shadow, sheet_idx, at, &expr,
    ));
    Outcome::done_with_text(format_display_value(&val), Vec::new())
}

fn strip_vietnamese_diacritics(input: &str) -> String {
    input
        .chars()
        .map(|ch| match ch {
            'á' | 'à' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ấ' | 'ầ'
            | 'ẩ' | 'ẫ' | 'ậ' => 'a',
            'Á' | 'À' | 'Ả' | 'Ã' | 'Ạ' | 'Ă' | 'Ắ' | 'Ằ' | 'Ẳ' | 'Ẵ' | 'Ặ' | 'Â' | 'Ấ' | 'Ầ'
            | 'Ẩ' | 'Ẫ' | 'Ậ' => 'A',
            'đ' => 'd',
            'Đ' => 'D',
            'é' | 'è' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' => {
                'e'
            }
            'É' | 'È' | 'Ẻ' | 'Ẽ' | 'Ẹ' | 'Ê' | 'Ế' | 'Ề' | 'Ể' | 'Ễ' | 'Ệ' => {
                'E'
            }
            'í' | 'ì' | 'ỉ' | 'ĩ' | 'ị' => 'i',
            'Í' | 'Ì' | 'Ỉ' | 'Ĩ' | 'Ị' => 'I',
            'ó' | 'ò' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ớ' | 'ờ'
            | 'ở' | 'ỡ' | 'ợ' => 'o',
            'Ó' | 'Ò' | 'Ỏ' | 'Õ' | 'Ọ' | 'Ô' | 'Ố' | 'Ồ' | 'Ổ' | 'Ỗ' | 'Ộ' | 'Ơ' | 'Ớ' | 'Ờ'
            | 'Ở' | 'Ỡ' | 'Ợ' => 'O',
            'ú' | 'ù' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' => {
                'u'
            }
            'Ú' | 'Ù' | 'Ủ' | 'Ũ' | 'Ụ' | 'Ư' | 'Ứ' | 'Ừ' | 'Ử' | 'Ữ' | 'Ự' => {
                'U'
            }
            'ý' | 'ỳ' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
            'Ý' | 'Ỳ' | 'Ỷ' | 'Ỹ' | 'Ỵ' => 'Y',
            other => other,
        })
        .collect()
}

fn read_three_digits_vi(n: u64, full: bool) -> String {
    const DIGITS: [&str; 10] = [
        "không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín",
    ];
    let hundreds = (n / 100) as usize;
    let tens = ((n % 100) / 10) as usize;
    let ones = (n % 10) as usize;
    let mut parts = Vec::new();
    if full || hundreds > 0 {
        parts.push(DIGITS.get(hundreds).copied().unwrap_or(""));
        parts.push("trăm");
    }
    if tens == 0 && ones > 0 && (full || hundreds > 0) {
        parts.push("lẻ");
    } else if tens == 1 {
        parts.push("mười");
    } else if tens > 1 {
        parts.push(DIGITS.get(tens).copied().unwrap_or(""));
        parts.push("mươi");
    }
    if ones > 0 {
        if ones == 1 && tens > 1 {
            parts.push("mốt");
        } else if ones == 5 && tens >= 1 {
            parts.push("lăm");
        } else {
            parts.push(DIGITS.get(ones).copied().unwrap_or(""));
        }
    }
    parts.join(" ")
}

fn spell_number_vi(value: i64) -> String {
    if value == 0 {
        return "không".to_owned();
    }
    let negative = value < 0;
    let mut abs = value.unsigned_abs();
    const UNITS: [&str; 4] = ["", "nghìn", "triệu", "tỷ"];
    let mut groups = Vec::new();
    while abs > 0 {
        groups.push(abs % 1000);
        abs /= 1000;
    }
    let mut parts = Vec::new();
    if negative {
        parts.push("âm".to_owned());
    }
    for (idx, group) in groups.iter().enumerate().rev() {
        if *group == 0 {
            continue;
        }
        let full = idx + 1 < groups.len();
        parts.push(read_three_digits_vi(*group, full));
        if let Some(unit) = UNITS.get(idx % 4).copied().filter(|u| !u.is_empty()) {
            parts.push(unit.to_owned());
        }
    }
    parts.join(" ")
}

fn calc_vn_pit(taxable_income: f64) -> f64 {
    if taxable_income <= 0.0 || !taxable_income.is_finite() {
        return 0.0;
    }
    const BRACKETS: [(f64, f64); 7] = [
        (5_000_000.0, 0.05),
        (10_000_000.0, 0.10),
        (18_000_000.0, 0.15),
        (32_000_000.0, 0.20),
        (52_000_000.0, 0.25),
        (80_000_000.0, 0.30),
        (f64::INFINITY, 0.35),
    ];
    let mut prev = 0.0;
    let mut tax = 0.0;
    for (limit, rate) in BRACKETS {
        if taxable_income <= prev {
            break;
        }
        let slice = (taxable_income.min(limit) - prev).max(0.0);
        tax += slice * rate;
        prev = limit;
    }
    tax.round()
}

fn vn_function(_w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let func = p.choice("function").map(|c| c.value()).unwrap_or("list");
    let arg = p.text("input").map(|v| v.value().trim()).unwrap_or("");
    match func {
        "docso" => {
            let Ok(num) = arg.replace(['.', ',', ' '], "").parse::<i64>() else {
                return Outcome::failed("Giá trị số không hợp lệ cho DOCSO.");
            };
            Outcome::done_with_text(format!("{} đồng", spell_number_vi(num)), Vec::new())
        }
        "bodau" => Outcome::done_with_text(strip_vietnamese_diacritics(arg), Vec::new()),
        "tachten" => {
            let ten = arg.split_whitespace().last().unwrap_or("");
            Outcome::done_with_text(ten.to_owned(), Vec::new())
        }
        "tachho" => {
            let ho = arg.split_whitespace().next().unwrap_or("");
            Outcome::done_with_text(ho.to_owned(), Vec::new())
        }
        "thuetncn" => {
            let Ok(income) = arg.replace(['_', ' '], "").parse::<f64>() else {
                return Outcome::failed("Thu nhập tính thuế không hợp lệ.");
            };
            Outcome::done_with_text(format!("{}", calc_vn_pit(income) as i64), Vec::new())
        }
        _ => Outcome::done_with_text(
            [
                "DOCSO(số): Đọc số tiền bằng tiếng Việt",
                "BODAU(văn_bản): Loại bỏ dấu tiếng Việt",
                "TACHTEN(họ_tên): Tách tên từ họ và tên tiếng Việt",
                "TACHHO(họ_tên): Tách họ từ họ và tên tiếng Việt",
                "THUETNCN(thu_nhập_tính_thuế): Tính thuế TNCN 7 bậc Việt Nam",
            ]
            .join("\n"),
            Vec::new(),
        ),
    }
}

pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    const OPT_CELL: &[ParamSpec] = &[ParamSpec::optional(
        "cell",
        ParamKind::Text,
        t!("Cell address"),
        "",
    )];
    const SHOW_FORMULAS: &[ParamSpec] = &[ParamSpec::optional(
        "enabled",
        ParamKind::Text,
        t!("Whether to show"),
        "",
    )];
    const WATCH_WINDOW: &[ParamSpec] = &[
        ParamSpec::choice(
            "action",
            "Watch Window action",
            &["add", "remove", "list", "clear"],
            Some("list"),
        ),
        ParamSpec::optional("sheet", ParamKind::Text, t!("Worksheet name"), ""),
        ParamSpec::optional("cell", ParamKind::Text, t!("Cell address"), ""),
    ];
    const CALC_OPTIONS: &[ParamSpec] = &[
        ParamSpec::choice(
            "mode",
            t!("Calculation mode"),
            &["automatic", "manual", "auto_except_tables"],
            Some("automatic"),
        ),
        ParamSpec::optional("iterative", ParamKind::Text, "Iterative calculation", ""),
        ParamSpec::optional("maxIterations", ParamKind::Number, "Max iterations", "100"),
        ParamSpec::optional("maxChange", ParamKind::Number, "Max change", "0.001"),
    ];
    const DEFINE_LAMBDA: &[ParamSpec] = &[
        ParamSpec::required("name", ParamKind::Text, t!("Defined name")),
        ParamSpec::optional("params", ParamKind::Text, "LAMBDA parameters", ""),
        ParamSpec::required("body", ParamKind::Text, "LAMBDA body"),
        ParamSpec::optional("comment", ParamKind::Text, "Comment", ""),
        ParamSpec::optional(
            "replace",
            ParamKind::Logical,
            t!("Replace definition"),
            "false",
        ),
    ];
    const EVAL_LET: &[ParamSpec] = &[ParamSpec::required(
        "formula",
        ParamKind::Text,
        t!("Formula using the current locale"),
    )];
    const VN_FUNCTION: &[ParamSpec] = &[
        ParamSpec::choice(
            "function",
            "Vietnamese function",
            &["list", "docso", "bodau", "tachten", "tachho", "thuetncn"],
            Some("list"),
        ),
        ParamSpec::optional("input", ParamKind::Text, "Input value", ""),
    ];

    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::EnablementFn,
        Undo,
        spec::RunFn,
    );
    let specs: [Entry; 16] = [
        (
            "formulas.tracePrecedents",
            "Trace precedents",
            OPT_CELL,
            spec::needs_selection,
            Undo::ViewOnly,
            trace_precedents,
        ),
        (
            "formulas.traceDependents",
            "Trace dependents",
            OPT_CELL,
            spec::needs_selection,
            Undo::ViewOnly,
            trace_dependents,
        ),
        (
            "formulas.traceError",
            "Trace error",
            OPT_CELL,
            spec::needs_selection,
            Undo::ViewOnly,
            trace_error,
        ),
        (
            "formulas.selectPrecedents",
            "Select precedents",
            OPT_CELL,
            spec::needs_selection,
            Undo::ViewOnly,
            select_precedents,
        ),
        (
            "formulas.selectDependents",
            "Select dependents",
            OPT_CELL,
            spec::needs_selection,
            Undo::ViewOnly,
            select_dependents,
        ),
        (
            "formulas.removeArrows",
            "Remove arrows",
            &[],
            spec::needs_document,
            Undo::ViewOnly,
            remove_arrows,
        ),
        (
            "formulas.showFormulas",
            "Show formulas",
            SHOW_FORMULAS,
            spec::needs_document,
            Undo::ViewOnly,
            show_formulas,
        ),
        (
            "formulas.errorChecking",
            "Error checking",
            &[],
            spec::needs_document,
            Undo::ViewOnly,
            error_checking,
        ),
        (
            "formulas.evaluateFormula",
            "Evaluate formula",
            OPT_CELL,
            spec::needs_selection,
            Undo::ViewOnly,
            evaluate_formula,
        ),
        (
            "formulas.watchWindow",
            "Watch window",
            WATCH_WINDOW,
            spec::needs_document,
            Undo::ViewOnly,
            watch_window,
        ),
        (
            "formulas.calculationOptions",
            "Calculation options",
            CALC_OPTIONS,
            spec::needs_document,
            Undo::Undoable,
            calculation_options,
        ),
        (
            "formulas.calculateSheet",
            "Calculate sheet",
            &[],
            spec::needs_selection,
            Undo::Undoable,
            calculate_sheet,
        ),
        (
            "formulas.listNames",
            "List defined names",
            &[],
            spec::needs_document,
            Undo::ViewOnly,
            list_names,
        ),
        (
            "formulas.defineLambda",
            "Define LAMBDA function",
            DEFINE_LAMBDA,
            spec::needs_document,
            Undo::Undoable,
            define_lambda,
        ),
        (
            "formulas.evalLet",
            "Evaluate LET or LAMBDA expression",
            EVAL_LET,
            spec::needs_selection,
            Undo::ViewOnly,
            eval_let,
        ),
        (
            "formulas.vnFunction",
            "Vietnamese functions",
            VN_FUNCTION,
            spec::always,
            Undo::ViewOnly,
            vn_function,
        ),
    ];

    for (id, label, params, enabled, undo, run) in specs {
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

/// Answers conditional-formatting formula rules ("Use a formula to determine which cells to
/// format") for one sheet. Built once per paint from the workbook's stored values.
pub struct FormulaRuleEvaluator {
    shadow: GBook,
    sheet: usize,
}

impl FormulaRuleEvaluator {
    pub fn new(book: &Workbook, sheet_name: &str, system: DateSystem) -> Option<Self> {
        let sheet = book
            .sheets()
            .iter()
            .position(|s| sheet_name::equal(s.name(), sheet_name))?;
        Some(Self {
            shadow: build_shadow_workbook(book, system),
            sheet,
        })
    }

    /// Whether the rule's formula, moved from the rule's first cell to `at` by `rows` and
    /// `columns`, gives TRUE (or a non-zero number) there.
    pub fn holds(&self, source: &str, rows: i64, columns: i64, at: CellAddr) -> bool {
        let canonical = if gridcraft_formula::parse(source).is_ok() {
            source.to_owned()
        } else {
            match crate::calculation::parse_entry(source, true) {
                Ok(text) => text.trim_start_matches('=').to_owned(),
                Err(_) => return false,
            }
        };
        let Some(shifted) = crate::calculation::shift_formula(&canonical, rows, columns) else {
            return false;
        };
        let Ok(expr) = gridcraft_formula::parse(shifted.trim_start_matches('=')) else {
            return false;
        };
        let value = gridcraft_calc::evaluate_expr(
            &self.shadow,
            self.sheet,
            CellRef::new(at.row() - 1, at.column() - 1),
            &expr,
        );
        fn truthy(value: &GValue) -> bool {
            match value {
                GValue::Bool(b) => *b,
                GValue::Number(n) => *n != 0.0 && n.is_finite(),
                GValue::Array(a) => a.data.first().is_some_and(truthy),
                _ => false,
            }
        }
        truthy(&value)
    }
}
