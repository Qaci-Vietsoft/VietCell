//! Chart (`chart.insert`, `chart.update`, `chart.delete`) and sparkline (`sparkline.insert`,
//! `sparkline.clear`) commands.

use super::*;
use crate::cmd::outcome::Warning;
use serde::{Deserialize, Serialize};
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{Workbook, sheet::Sheet, workbook::DefinedName};

pub(crate) const CHARTS_NAME: &str = "_vc_charts";
const SPARKLINES_NAME: &str = "_vc_sparklines";
const MAX_FORMULA_CHARS: usize = 8000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartDef {
    pub id: String,
    pub sheet: String,
    pub range: String,
    pub chart_type: String,
    pub title: String,
    pub anchor: String,
    #[serde(default)]
    pub pivot_id: String,
    #[serde(default)]
    pub series_count: usize,
    #[serde(default)]
    pub revision: u64,
    /// The value axis's manual minimum, as text (`Value` has no `Eq`, and this type derives
    /// one). `None` keeps the automatic 0-to-data-max scale.
    #[serde(default)]
    pub axis_min: Option<String>,
    /// The value axis's manual maximum, same representation as `axis_min`.
    #[serde(default)]
    pub axis_max: Option<String>,
    /// A fixed error-bar magnitude applied to every point, in the chart's own units. `None`
    /// draws no error bars.
    #[serde(default)]
    pub error_bar: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SparklineGroup {
    pub id: String,
    pub sheet: String,
    pub source: String,
    pub destination: String,
    pub kind: String,
}

pub fn charts_for_sheet(book: &Workbook, sheet_name: &str) -> Vec<ChartDef> {
    load_json_name::<ChartDef>(book, CHARTS_NAME)
        .into_iter()
        .filter(|c| c.sheet == sheet_name)
        .collect()
}

pub fn sparklines_for_sheet(book: &Workbook, sheet_name: &str) -> Vec<SparklineGroup> {
    load_json_name::<SparklineGroup>(book, SPARKLINES_NAME)
        .into_iter()
        .filter(|s| s.sheet == sheet_name)
        .collect()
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

/// Where a new chart goes when no anchor is given: two columns right of the sheet's data, at
/// the top of the charted range, below any chart already standing there -- so it covers
/// neither the figures nor another chart.
pub(crate) fn free_anchor(sheet: &Sheet, range: RangeAddr, charts: &[ChartDef]) -> String {
    // A chart card is about 300 x 185 points: five default columns, ten default rows.
    const ROWS_PER_CHART: u32 = 10;
    let column = sheet
        .cells
        .used_range()
        .map_or(range.right_column(), |used| {
            used.right.max(range.right_column())
        })
        .saturating_add(2)
        .min(vietcell_core::addr::MAX_COLUMN);
    let mut row = range.top_row().max(1);
    let taken: Vec<CellAddr> = charts
        .iter()
        .filter(|c| c.sheet == sheet.name())
        .filter_map(|c| c.anchor.parse::<CellAddr>().ok())
        .collect();
    while taken.iter().any(|a| {
        a.column().abs_diff(column) < 5
            && a.row() < row + ROWS_PER_CHART
            && row < a.row() + ROWS_PER_CHART
    }) && row < vietcell_core::addr::MAX_ROW - ROWS_PER_CHART
    {
        row += ROWS_PER_CHART + 1;
    }
    CellAddr::new(row, column).map_or_else(|_| "J1".to_owned(), CellAddr::to_a1)
}

pub(crate) fn load_json_name<T: for<'de> Deserialize<'de>>(book: &Workbook, key: &str) -> Vec<T> {
    let Some(entry) = book
        .names
        .iter()
        .find(|n| n.scope.is_none() && n.name.eq_ignore_ascii_case(key))
    else {
        return Vec::new();
    };
    serde_json::from_str(&entry.formula).unwrap_or_default()
}

pub(crate) fn store_json_name<T: Serialize>(
    book: &mut Workbook,
    key: &str,
    items: &[T],
) -> Result<(), Outcome> {
    let json = serde_json::to_string(items).map_err(|e| Outcome::failed(e.to_string()))?;
    if json.chars().count() > MAX_FORMULA_CHARS {
        return Err(Outcome::failed(
            "Dữ liệu lưu trữ vượt quá giới hạn cho phép",
        ));
    }
    if let Some(existing) = book
        .names
        .iter_mut()
        .find(|n| n.scope.is_none() && n.name.eq_ignore_ascii_case(key))
    {
        existing.formula = json;
        existing.hidden = true;
    } else {
        book.names.push(DefinedName {
            name: key.to_owned(),
            scope: None,
            formula: json,
            comment: String::new(),
            hidden: true,
        });
    }
    Ok(())
}

fn parse_sheet_range(
    book: &Workbook,
    default_sheet: &str,
    input: &str,
) -> Result<(String, RangeAddr), Outcome> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(Outcome::failed("Vùng dữ liệu không được để trống"));
    }
    if let Some((raw_sheet, raw_range)) = trimmed.split_once('!') {
        let sheet_name = raw_sheet.trim().trim_matches('\'');
        let Some(sheet) = book.sheet_named(sheet_name) else {
            return Err(Outcome::failed("Không tìm thấy trang tính được chỉ định"));
        };
        let range = parse_cell_or_range(raw_range.trim())?;
        Ok((sheet.name().to_owned(), range))
    } else {
        let Some(sheet) = book.sheet_named(default_sheet) else {
            return Err(Outcome::failed(t!("No worksheet is available")));
        };
        let range = parse_cell_or_range(trimmed)?;
        Ok((sheet.name().to_owned(), range))
    }
}

fn parse_cell_or_range(text: &str) -> Result<RangeAddr, Outcome> {
    if let Ok(range) = text.parse::<RangeAddr>() {
        return Ok(range);
    }
    if let Ok(cell) = text.parse::<CellAddr>() {
        return Ok(RangeAddr::single(cell));
    }
    Err(Outcome::failed("Định dạng vùng dữ liệu không hợp lệ"))
}

fn normalize_chart_type(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "column" | "col" => Some("column"),
        "bar" => Some("bar"),
        "line" => Some("line"),
        "pie" => Some("pie"),
        "combo" => Some("combo"),
        "scatter" => Some("scatter"),
        "area" => Some("area"),
        "doughnut" | "donut" => Some("doughnut"),
        "radar" => Some("radar"),
        "waterfall" => Some("waterfall"),
        _ => None,
    }
}

fn normalize_sparkline_kind(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "line" => Some("line"),
        "column" => Some("column"),
        "winloss" | "win-loss" | "win_loss" => Some("winloss"),
        _ => None,
    }
}

fn count_numeric_columns(sheet: &Sheet, range: RangeAddr) -> usize {
    let range = sheet.cells.within_used(range);
    let mut numeric_cols = 0usize;
    for col in range.left_column()..=range.right_column() {
        let mut has_num = false;
        for row in range.top_row()..=range.bottom_row() {
            if let Ok(addr) = CellAddr::new(row, col)
                && matches!(sheet.cells.get(addr).cached_value(), Value::Number(_))
            {
                has_num = true;
                break;
            }
        }
        if has_num {
            numeric_cols += 1;
        }
    }
    numeric_cols
}

fn next_chart_id(charts: &[ChartDef]) -> String {
    let max_num = charts
        .iter()
        .filter_map(|c| c.id.strip_prefix("chart"))
        .filter_map(|s| s.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    format!("chart{}", max_num.saturating_add(1))
}

fn next_sparkline_id(groups: &[SparklineGroup]) -> String {
    let max_num = groups
        .iter()
        .filter_map(|g| g.id.strip_prefix("spark"))
        .filter_map(|s| s.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    format!("spark{}", max_num.saturating_add(1))
}

fn ranges_overlap(a: RangeAddr, b: RangeAddr) -> bool {
    a.top_row() <= b.bottom_row()
        && a.bottom_row() >= b.top_row()
        && a.left_column() <= b.right_column()
        && a.right_column() >= b.left_column()
}

fn chart_insert(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let raw_range = match p.text("range") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let raw_type = p.text("type").map(|v| v.value()).unwrap_or("column");
    let Some(chart_type) = normalize_chart_type(raw_type) else {
        return Outcome::failed("Loại biểu đồ không được hỗ trợ");
    };
    let title = p
        .text("title")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let anchor = p
        .text("anchor")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let pivot_id = p
        .text("pivotId")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let (sheet_name, range) = match parse_sheet_range(book, &selection.sheet, &raw_range) {
        Ok(parsed) => parsed,
        Err(outcome) => return outcome,
    };
    let Some(sheet) = book.sheet_named(&sheet_name) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let numeric_cols = count_numeric_columns(sheet, range);
    if numeric_cols == 0 {
        return Outcome::failed("Vùng dữ liệu không có giá trị số để vẽ biểu đồ");
    }

    let mut charts: Vec<ChartDef> = load_json_name(book, CHARTS_NAME);
    let id = next_chart_id(&charts);
    let effective_series = if chart_type == "pie" { 1 } else { numeric_cols };
    charts.push(ChartDef {
        id,
        sheet: sheet_name,
        range: range.to_a1(),
        chart_type: chart_type.to_owned(),
        title,
        anchor: if anchor.trim().is_empty() {
            free_anchor(sheet, range, &charts)
        } else {
            anchor
        },
        pivot_id,
        series_count: effective_series,
        revision: 1,
        axis_min: None,
        axis_max: None,
        error_bar: None,
    });
    if let Err(outcome) = store_json_name(book, CHARTS_NAME, &charts) {
        return outcome;
    }

    if chart_type == "pie" && numeric_cols > 1 {
        return Outcome::DoneWithWarnings {
            warnings: vec![Warning::plain("Biểu đồ tròn chỉ dùng một chuỗi dữ liệu")],
        };
    }
    Outcome::Done
}

fn chart_update(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let id = match p.text("id") {
        Ok(v) => v.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let raw_range = p
        .text("range")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    let raw_type = p
        .text("type")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    let title = p
        .text("title")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let anchor = p
        .text("anchor")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    let title_supplied = !p.defaults().iter().any(|d| d.name == "title");
    let supplied = |name: &str| !p.defaults().iter().any(|d| d.name == name);
    let axis_min_raw = p
        .text("axisMin")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    let axis_max_raw = p
        .text("axisMax")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    let error_bar_raw = p
        .text("errorBar")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    for (name, raw) in [
        ("axisMin", &axis_min_raw),
        ("axisMax", &axis_max_raw),
        ("errorBar", &error_bar_raw),
    ] {
        if !raw.is_empty() && raw.parse::<f64>().is_err() {
            return Outcome::failed_with(
                t!("{param} must be a number, or blank"),
                [("param", name.to_owned())],
            );
        }
    }
    if !axis_min_raw.is_empty()
        && !axis_max_raw.is_empty()
        && axis_min_raw.parse::<f64>().unwrap_or(0.0) >= axis_max_raw.parse::<f64>().unwrap_or(0.0)
    {
        return Outcome::failed("Giá trị trục nhỏ nhất phải nhỏ hơn giá trị trục lớn nhất");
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

    let mut charts: Vec<ChartDef> = load_json_name(book, CHARTS_NAME);
    let Some(pos) = charts.iter().position(|c| c.id == id) else {
        return Outcome::failed("Không tìm thấy biểu đồ");
    };

    let mut updated = match charts.get(pos).cloned() {
        Some(c) => c,
        None => return Outcome::failed("Không tìm thấy biểu đồ"),
    };

    if !raw_type.is_empty() {
        let Some(ct) = normalize_chart_type(&raw_type) else {
            return Outcome::failed("Loại biểu đồ không được hỗ trợ");
        };
        updated.chart_type = ct.to_owned();
    }

    if !raw_range.is_empty() {
        let (sheet_name, range) = match parse_sheet_range(book, &updated.sheet, &raw_range) {
            Ok(parsed) => parsed,
            Err(outcome) => return outcome,
        };
        let Some(sheet) = book.sheet_named(&sheet_name) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        let numeric_cols = count_numeric_columns(sheet, range);
        if numeric_cols == 0 {
            return Outcome::failed("Vùng dữ liệu không có giá trị số để vẽ biểu đồ");
        }
        updated.sheet = sheet_name;
        updated.range = range.to_a1();
        updated.series_count = if updated.chart_type == "pie" {
            1
        } else {
            numeric_cols
        };
    }

    if title_supplied {
        updated.title = title;
    }
    if !anchor.is_empty() {
        updated.anchor = anchor;
    }
    if supplied("axisMin") {
        updated.axis_min = (!axis_min_raw.is_empty()).then_some(axis_min_raw);
    }
    if supplied("axisMax") {
        updated.axis_max = (!axis_max_raw.is_empty()).then_some(axis_max_raw);
    }
    if supplied("errorBar") {
        updated.error_bar = (!error_bar_raw.is_empty()).then_some(error_bar_raw);
    }
    let _ = selection;
    updated.revision = updated.revision.saturating_add(1);

    if let Some(slot) = charts.get_mut(pos) {
        *slot = updated;
    }
    if let Err(outcome) = store_json_name(book, CHARTS_NAME, &charts) {
        return outcome;
    }
    Outcome::Done
}

fn chart_delete(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let id = match p.text("id") {
        Ok(v) => v.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let mut charts: Vec<ChartDef> = load_json_name(book, CHARTS_NAME);
    let before_len = charts.len();
    charts.retain(|c| c.id != id);
    if charts.len() == before_len {
        return Outcome::failed("Không tìm thấy biểu đồ");
    }
    if let Err(outcome) = store_json_name(book, CHARTS_NAME, &charts) {
        return outcome;
    }
    Outcome::Done
}

fn sparkline_insert(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let raw_source = match p.text("source") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let raw_dest = match p.text("destination") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let raw_kind = p.text("kind").map(|v| v.value()).unwrap_or("line");
    let Some(kind) = normalize_sparkline_kind(raw_kind) else {
        return Outcome::failed("Loại biểu đồ ô (sparkline) không được hỗ trợ");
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

    let (src_sheet, src_range) = match parse_sheet_range(book, &selection.sheet, &raw_source) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let (dst_sheet, dst_range) = match parse_sheet_range(book, &selection.sheet, &raw_dest) {
        Ok(v) => v,
        Err(o) => return o,
    };

    let src_rows = src_range.bottom_row() - src_range.top_row() + 1;
    let dst_rows = dst_range.bottom_row() - dst_range.top_row() + 1;
    let dst_cols = dst_range.right_column() - dst_range.left_column() + 1;
    if dst_cols != 1 || dst_rows != src_rows {
        return Outcome::failed("Vùng đích không khớp với số dòng của vùng dữ liệu");
    }
    if src_sheet.eq_ignore_ascii_case(&dst_sheet) && ranges_overlap(src_range, dst_range) {
        return Outcome::failed("Vùng đích không được trùng với vùng dữ liệu nguồn");
    }

    let mut groups: Vec<SparklineGroup> = load_json_name(book, SPARKLINES_NAME);
    let id = next_sparkline_id(&groups);
    groups.push(SparklineGroup {
        id,
        sheet: dst_sheet,
        source: src_range.to_a1(),
        destination: dst_range.to_a1(),
        kind: kind.to_owned(),
    });
    if let Err(outcome) = store_json_name(book, SPARKLINES_NAME, &groups) {
        return outcome;
    }
    Outcome::Done
}

fn sparkline_clear(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let raw_range = match p.text("range") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book_ro) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let (target_sheet, clear_range) = match parse_sheet_range(book_ro, &selection.sheet, &raw_range)
    {
        Ok(v) => v,
        Err(o) => return o,
    };
    let groups: Vec<SparklineGroup> = load_json_name(book_ro, SPARKLINES_NAME);
    let has_match = groups.iter().any(|g| {
        g.sheet.eq_ignore_ascii_case(&target_sheet)
            && parse_cell_or_range(&g.destination).is_ok_and(|r| ranges_overlap(r, clear_range))
    });
    if !has_match {
        // No sparkline in range: do not mutate workbook so no undo step is pushed.
        return Outcome::Done;
    }

    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let mut groups: Vec<SparklineGroup> = load_json_name(book, SPARKLINES_NAME);
    groups.retain(|g| {
        !(g.sheet.eq_ignore_ascii_case(&target_sheet)
            && parse_cell_or_range(&g.destination).is_ok_and(|r| ranges_overlap(r, clear_range)))
    });
    if let Err(outcome) = store_json_name(book, SPARKLINES_NAME, &groups) {
        return outcome;
    }
    Outcome::Done
}

const CHART_INSERT_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("range", ParamKind::Text, t!("Data range")),
    ParamSpec::optional("type", ParamKind::Text, t!("Chart type"), "column"),
    ParamSpec::optional("title", ParamKind::Text, t!("Chart title"), ""),
    ParamSpec::optional("anchor", ParamKind::Text, t!("Anchor cell"), ""),
    ParamSpec::optional("pivotId", ParamKind::Text, t!("Source PivotTable ID"), ""),
];

const CHART_UPDATE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("id", ParamKind::Text, t!("Chart ID")),
    ParamSpec::optional("range", ParamKind::Text, t!("Data range"), ""),
    ParamSpec::optional("type", ParamKind::Text, t!("Chart type"), ""),
    ParamSpec::optional("title", ParamKind::Text, t!("Chart title"), ""),
    ParamSpec::optional("anchor", ParamKind::Text, t!("Anchor cell"), ""),
    ParamSpec::optional(
        "axisMin",
        ParamKind::Text,
        t!("Manual axis minimum (blank for automatic)"),
        "",
    ),
    ParamSpec::optional(
        "axisMax",
        ParamKind::Text,
        t!("Manual axis maximum (blank for automatic)"),
        "",
    ),
    ParamSpec::optional(
        "errorBar",
        ParamKind::Text,
        t!("Fixed error bar value (blank for none)"),
        "",
    ),
];

const CHART_ID_PARAMS: &[ParamSpec] = &[ParamSpec::required("id", ParamKind::Text, t!("Chart ID"))];

const SPARKLINE_INSERT_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("source", ParamKind::Text, t!("Source data range")),
    ParamSpec::required("destination", ParamKind::Text, t!("Destination range")),
    ParamSpec::optional("kind", ParamKind::Text, t!("Sparkline kind"), "line"),
];

const SPARKLINE_CLEAR_PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "range",
    ParamKind::Text,
    t!("Range to clear sparklines from"),
)];

/// Register chart and sparkline commands.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
    );
    let entries: [Entry; 5] = [
        (
            "chart.insert",
            t!("Insert chart"),
            CHART_INSERT_PARAMS,
            chart_insert,
        ),
        (
            "chart.update",
            t!("Update chart"),
            CHART_UPDATE_PARAMS,
            chart_update,
        ),
        (
            "chart.delete",
            t!("Delete chart"),
            CHART_ID_PARAMS,
            chart_delete,
        ),
        (
            "sparkline.insert",
            t!("Insert sparkline"),
            SPARKLINE_INSERT_PARAMS,
            sparkline_insert,
        ),
        (
            "sparkline.clear",
            t!("Clear sparkline"),
            SPARKLINE_CLEAR_PARAMS,
            sparkline_clear,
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
