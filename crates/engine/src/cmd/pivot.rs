//! PivotTable commands (`pivot.create`, `pivot.refresh`, `pivot.update`, `pivot.delete`,
//! `pivot.recommend`, `pivot.insertChart`).

use super::*;
use crate::cmd::charts::{CHARTS_NAME, ChartDef, load_json_name, store_json_name};
use crate::cmd::outcome::Warning;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    serial::DateSystem,
    style::StyleTable,
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::{Cell, CellContent},
    display::moment,
    sheet::Sheet,
};
use vietcell_numfmt::parse::datetime::{self, Field as DtField};

const PIVOTS_NAME: &str = "_vc_pivots";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum AggKind {
    Sum,
    Count,
    Avg,
    Min,
    Max,
}

impl AggKind {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "sum" => Some(Self::Sum),
            "count" => Some(Self::Count),
            "avg" | "average" => Some(Self::Avg),
            "min" => Some(Self::Min),
            "max" => Some(Self::Max),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Sum => "Tổng",
            Self::Count => "Đếm",
            Self::Avg => "Trung bình",
            Self::Min => "Nhỏ nhất",
            Self::Max => "Lớn nhất",
        }
    }
}

/// How a value field's aggregated numbers are transformed for display, Excel's "Show Values
/// As". Applied to the body cells only; row/column/grand totals keep the plain aggregate so a
/// reader can still see what the percentages or ranks are relative to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum ShowAs {
    #[default]
    None,
    PctOfGrandTotal,
    PctOfRowTotal,
    PctOfColumnTotal,
    RunningTotal,
    RankAsc,
    RankDesc,
}

impl ShowAs {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "none" => Some(Self::None),
            "pctoftotal" | "pct_of_total" | "%tong" | "%total" => Some(Self::PctOfGrandTotal),
            "pctofrow" | "pct_of_row" | "%hang" | "%row" => Some(Self::PctOfRowTotal),
            "pctofcolumn" | "pctofcol" | "pct_of_column" | "%cot" | "%column" => {
                Some(Self::PctOfColumnTotal)
            }
            "runningtotal" | "running_total" | "luyke" => Some(Self::RunningTotal),
            "rankasc" | "rank_asc" => Some(Self::RankAsc),
            "rankdesc" | "rank_desc" | "rank" => Some(Self::RankDesc),
            _ => None,
        }
    }

    fn label_suffix(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::PctOfGrandTotal => Some("% tổng"),
            Self::PctOfRowTotal => Some("% hàng"),
            Self::PctOfColumnTotal => Some("% cột"),
            Self::RunningTotal => Some("luỹ kế"),
            Self::RankAsc => Some("hạng tăng dần"),
            Self::RankDesc => Some("hạng giảm dần"),
        }
    }
}

/// How a row/column field groups its raw values, Excel's date grouping. Only applied to a
/// field whose source cells carry a date number format; a field that does not is read as-is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DateGroup {
    Year,
    Quarter,
    Month,
    Day,
}

impl DateGroup {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "year" | "nam" | "năm" => Some(Self::Year),
            "quarter" | "quy" | "quý" => Some(Self::Quarter),
            "month" | "thang" | "tháng" => Some(Self::Month),
            "day" | "ngay" | "ngày" => Some(Self::Day),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Year => "Năm",
            Self::Quarter => "Quý",
            Self::Month => "Tháng",
            Self::Day => "Ngày",
        }
    }
}

/// Split a row/column field entry into its field name and an optional date-grouping suffix
/// (`"Ngày phát hành:month"`). A colon followed by anything other than one of the four known
/// grouping words is not a suffix -- it is part of the field name, same as a field whose name
/// happens to contain a colon in `parse_value_specs`.
fn parse_group_field(raw: &str) -> (String, Option<DateGroup>) {
    if let Some((field, group_str)) = raw.rsplit_once(':')
        && let Some(group) = DateGroup::parse(group_str)
    {
        return (field.trim().to_owned(), Some(group));
    }
    (raw.trim().to_owned(), None)
}

/// Whether a number format code lays out a date (year/month/day), as opposed to a time-only or
/// non-temporal code. Only the first section is read: the positive-number section is what a
/// pivot source cell's own value is shown under.
fn is_date_format(code: &str) -> bool {
    let section = code.split(';').next().unwrap_or(code);
    datetime::parse(section)
        .iter()
        .any(|f| matches!(f, DtField::Year(_) | DtField::Month(_) | DtField::Day(_)))
}

/// The grouping key for one source cell: the plain `value_to_key` text unless the field asked
/// for date grouping and the cell's own style is a date format, in which case the key becomes
/// the year/quarter/month/day bucket instead of the literal value.
fn group_key(
    value: &Value,
    style_code: &str,
    date_system: DateSystem,
    group: Option<DateGroup>,
) -> String {
    let (Some(group), Value::Number(n)) = (group, value) else {
        return value_to_key(value);
    };
    if !is_date_format(style_code) {
        return value_to_key(value);
    }
    let Some(m) = moment(*n, date_system) else {
        return value_to_key(value);
    };
    match group {
        DateGroup::Year => format!("{}", m.year),
        DateGroup::Quarter => format!("{} Q{}", m.year, (m.month - 1) / 3 + 1),
        DateGroup::Month => format!("{}-{:02}", m.year, m.month),
        DateGroup::Day => format!("{:04}-{:02}-{:02}", m.year, m.month, m.day),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct ValueFieldSpec {
    field: String,
    agg: AggKind,
    #[serde(default)]
    show_as: ShowAs,
    /// When set, this entry is a calculated field: `field` is its own display name rather than a
    /// source column, and this formula is evaluated over the *other* value fields' aggregated
    /// results instead of over source records. `agg`/`show_as` are unused and kept at their
    /// defaults for a calculated field, so old saved pivots without this column still deserialize.
    #[serde(default)]
    formula: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct PivotDef {
    id: String,
    source_sheet: String,
    source_range: String,
    dest_sheet: String,
    dest_cell: String,
    rows: Vec<String>,
    columns: Vec<String>,
    values: Vec<ValueFieldSpec>,
    filters: Vec<String>,
    output_rows: u32,
    output_cols: u32,
    #[serde(default)]
    revision: u64,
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

fn supplied(p: &ValidatedParams, name: &str) -> bool {
    !p.defaults().iter().any(|d| d.name == name)
}

fn parse_sheet_range(
    book: &Workbook,
    default_sheet: &str,
    input: &str,
) -> Result<(String, RangeAddr), Outcome> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(Outcome::failed("Vùng dữ liệu nguồn không được để trống"));
    }
    if let Some((raw_sheet, raw_range)) = trimmed.split_once('!') {
        let sheet_name = raw_sheet.trim().trim_matches('\'');
        let Some(sheet) = book.sheet_named(sheet_name) else {
            return Err(Outcome::failed("Không tìm thấy vùng dữ liệu nguồn"));
        };
        let range = raw_range
            .trim()
            .parse::<RangeAddr>()
            .map_err(|_| Outcome::failed("Định dạng vùng dữ liệu không hợp lệ"))?;
        Ok((sheet.name().to_owned(), range))
    } else {
        let Some(sheet) = book.sheet_named(default_sheet) else {
            return Err(Outcome::failed(t!("No worksheet is available")));
        };
        let range = trimmed
            .parse::<RangeAddr>()
            .map_err(|_| Outcome::failed("Định dạng vùng dữ liệu không hợp lệ"))?;
        Ok((sheet.name().to_owned(), range))
    }
}

fn value_to_key(val: &Value) -> String {
    match val {
        Value::Blank => String::new(),
        Value::Number(n) => {
            if n.fract() == 0.0 && *n >= i64::MIN as f64 && *n <= i64::MAX as f64 {
                format!("{}", *n as i64)
            } else {
                format!("{n}")
            }
        }
        Value::Text(s) => s.to_string(),
        Value::Logical(b) => {
            if *b {
                "TRUE".to_owned()
            } else {
                "FALSE".to_owned()
            }
        }
        Value::Error(e) => format!("{e:?}"),
    }
}

fn read_headers(sheet: &Sheet, range: RangeAddr) -> Result<Vec<String>, Outcome> {
    let mut headers = Vec::new();
    let mut seen = HashSet::new();
    let header_row = range.top_row();
    for col in range.left_column()..=range.right_column() {
        let addr = CellAddr::new(header_row, col).map_err(|e| Outcome::failed(e.to_string()))?;
        let text = value_to_key(sheet.cells.get(addr).cached_value())
            .trim()
            .to_owned();
        if text.is_empty() || !seen.insert(text.to_lowercase()) {
            return Err(Outcome::failed("Hàng tiêu đề có ô trống hoặc trùng tên"));
        }
        headers.push(text);
    }
    Ok(headers)
}

fn parse_field_list(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn parse_value_specs(raw: &str) -> Result<Vec<ValueFieldSpec>, Outcome> {
    let mut out = Vec::new();
    for piece in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        // "Tên = biểu thức" is a calculated field: a formula over the other value fields'
        // aggregated results, Excel's "calculated field" distinct from the plain `field:agg:showas`
        // syntax below by the presence of `=`.
        if let Some((name, formula)) = piece.split_once('=') {
            let name = name.trim();
            let formula = formula.trim();
            if name.is_empty() || formula.is_empty() {
                return Err(Outcome::failed(
                    "Trường tính toán cần có tên và biểu thức, ví dụ \"Lợi nhuận=Doanh thu-Chi phí\"",
                ));
            }
            out.push(ValueFieldSpec {
                field: name.to_owned(),
                agg: AggKind::Sum,
                show_as: ShowAs::None,
                formula: Some(formula.to_owned()),
            });
            continue;
        }
        let mut parts = piece.splitn(3, ':');
        let field_name = parts.next().unwrap_or("").trim();
        if field_name.is_empty() {
            return Err(Outcome::failed("Tên trường giá trị không được để trống"));
        }
        let agg = match parts.next() {
            Some(agg_str) => match AggKind::parse(agg_str) {
                Some(agg) => agg,
                None => return Err(Outcome::failed("Hàm tổng hợp PivotTable không hợp lệ")),
            },
            None => AggKind::Sum,
        };
        let show_as = match parts.next() {
            Some(show_str) => match ShowAs::parse(show_str) {
                Some(show_as) => show_as,
                None => {
                    return Err(Outcome::failed(
                        "Kiểu hiển thị giá trị PivotTable không hợp lệ",
                    ));
                }
            },
            None => ShowAs::None,
        };
        out.push(ValueFieldSpec {
            field: field_name.to_owned(),
            agg,
            show_as,
            formula: None,
        });
    }
    if out.is_empty() {
        return Err(Outcome::failed(
            "Cần ít nhất một trường giá trị cho PivotTable",
        ));
    }
    if out.iter().all(|v| v.formula.is_some()) {
        return Err(Outcome::failed(
            "Cần ít nhất một trường giá trị không phải trường tính toán",
        ));
    }
    Ok(out)
}

/// A calculated field's formula, parsed once: numbers, the other value fields (by their position
/// among the *non-calculated* value fields, resolved at parse time) and `+ - * / ( )`, left-to-right
/// with the usual precedence and unary minus.
#[derive(Clone, Debug)]
enum CalcExpr {
    Num(f64),
    Field(usize),
    Neg(Box<CalcExpr>),
    Add(Box<CalcExpr>, Box<CalcExpr>),
    Sub(Box<CalcExpr>, Box<CalcExpr>),
    Mul(Box<CalcExpr>, Box<CalcExpr>),
    Div(Box<CalcExpr>, Box<CalcExpr>),
}

#[derive(Clone, Debug, PartialEq)]
enum CalcTok {
    Num(f64),
    Field(usize),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
}

/// Tokenize a calculated-field formula against the known non-calculated value field names,
/// matching the longest field name at each position so one field's name being a prefix of
/// another's never misreads it.
fn tokenize_calc_formula(formula: &str, field_names: &[String]) -> Result<Vec<CalcTok>, Outcome> {
    let mut order: Vec<usize> = (0..field_names.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(field_names.get(i).map_or(0, String::len)));
    let chars: Vec<char> = formula.chars().collect();
    let mut i = 0;
    let mut toks = Vec::new();
    while let Some(&c) = chars.get(i) {
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '+' => {
                toks.push(CalcTok::Plus);
                i += 1;
                continue;
            }
            '-' => {
                toks.push(CalcTok::Minus);
                i += 1;
                continue;
            }
            '*' => {
                toks.push(CalcTok::Star);
                i += 1;
                continue;
            }
            '/' => {
                toks.push(CalcTok::Slash);
                i += 1;
                continue;
            }
            '(' => {
                toks.push(CalcTok::LParen);
                i += 1;
                continue;
            }
            ')' => {
                toks.push(CalcTok::RParen);
                i += 1;
                continue;
            }
            _ => {}
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            while chars
                .get(i)
                .is_some_and(|&c| c.is_ascii_digit() || c == '.')
            {
                i += 1;
            }
            let text: String = chars.get(start..i).unwrap_or_default().iter().collect();
            let Ok(n) = text.parse::<f64>() else {
                return Err(Outcome::failed(format!(
                    "Số không hợp lệ trong công thức: {text}"
                )));
            };
            toks.push(CalcTok::Num(n));
            continue;
        }
        let rest: String = chars.get(i..).unwrap_or_default().iter().collect();
        let rest_lower = rest.to_lowercase();
        let matched = order.iter().find(|&&idx| {
            field_names
                .get(idx)
                .is_some_and(|name| rest_lower.starts_with(&name.to_lowercase()))
        });
        match matched {
            Some(&idx) => {
                let Some(name) = field_names.get(idx) else {
                    return Err(Outcome::failed(format!(
                        "Công thức trường tính toán tham chiếu tên không tồn tại gần: \"{rest}\""
                    )));
                };
                i += name.chars().count();
                toks.push(CalcTok::Field(idx));
            }
            None => {
                return Err(Outcome::failed(format!(
                    "Công thức trường tính toán tham chiếu tên không tồn tại gần: \"{rest}\""
                )));
            }
        }
    }
    Ok(toks)
}

struct CalcParser<'a> {
    toks: &'a [CalcTok],
    pos: usize,
}

impl<'a> CalcParser<'a> {
    fn peek(&self) -> Option<&CalcTok> {
        self.toks.get(self.pos)
    }

    fn expr(&mut self) -> Result<CalcExpr, Outcome> {
        let mut lhs = self.term()?;
        loop {
            match self.peek() {
                Some(CalcTok::Plus) => {
                    self.pos += 1;
                    lhs = CalcExpr::Add(Box::new(lhs), Box::new(self.term()?));
                }
                Some(CalcTok::Minus) => {
                    self.pos += 1;
                    lhs = CalcExpr::Sub(Box::new(lhs), Box::new(self.term()?));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn term(&mut self) -> Result<CalcExpr, Outcome> {
        let mut lhs = self.unary()?;
        loop {
            match self.peek() {
                Some(CalcTok::Star) => {
                    self.pos += 1;
                    lhs = CalcExpr::Mul(Box::new(lhs), Box::new(self.unary()?));
                }
                Some(CalcTok::Slash) => {
                    self.pos += 1;
                    lhs = CalcExpr::Div(Box::new(lhs), Box::new(self.unary()?));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn unary(&mut self) -> Result<CalcExpr, Outcome> {
        if matches!(self.peek(), Some(CalcTok::Minus)) {
            self.pos += 1;
            return Ok(CalcExpr::Neg(Box::new(self.unary()?)));
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<CalcExpr, Outcome> {
        match self.toks.get(self.pos).cloned() {
            Some(CalcTok::Num(n)) => {
                self.pos += 1;
                Ok(CalcExpr::Num(n))
            }
            Some(CalcTok::Field(idx)) => {
                self.pos += 1;
                Ok(CalcExpr::Field(idx))
            }
            Some(CalcTok::LParen) => {
                self.pos += 1;
                let inner = self.expr()?;
                if !matches!(self.peek(), Some(CalcTok::RParen)) {
                    return Err(Outcome::failed(
                        "Công thức trường tính toán thiếu dấu đóng ngoặc",
                    ));
                }
                self.pos += 1;
                Ok(inner)
            }
            _ => Err(Outcome::failed("Công thức trường tính toán không hợp lệ")),
        }
    }
}

fn parse_calc_formula(formula: &str, field_names: &[String]) -> Result<CalcExpr, Outcome> {
    let toks = tokenize_calc_formula(formula, field_names)?;
    if toks.is_empty() {
        return Err(Outcome::failed(
            "Công thức trường tính toán không được để trống",
        ));
    }
    let mut parser = CalcParser {
        toks: &toks,
        pos: 0,
    };
    let expr = parser.expr()?;
    if parser.pos != parser.toks.len() {
        return Err(Outcome::failed("Công thức trường tính toán không hợp lệ"));
    }
    Ok(expr)
}

/// `None` means a division by zero was reached, reported by the caller as `#DIV/0!` rather than
/// silently producing zero or infinity.
fn eval_calc(expr: &CalcExpr, vals: &[f64]) -> Option<f64> {
    match expr {
        CalcExpr::Num(n) => Some(*n),
        CalcExpr::Field(i) => vals.get(*i).copied(),
        CalcExpr::Neg(e) => eval_calc(e, vals).map(|v| -v),
        CalcExpr::Add(a, b) => Some(eval_calc(a, vals)? + eval_calc(b, vals)?),
        CalcExpr::Sub(a, b) => Some(eval_calc(a, vals)? - eval_calc(b, vals)?),
        CalcExpr::Mul(a, b) => Some(eval_calc(a, vals)? * eval_calc(b, vals)?),
        CalcExpr::Div(a, b) => {
            let bv = eval_calc(b, vals)?;
            if bv == 0.0 {
                None
            } else {
                Some(eval_calc(a, vals)? / bv)
            }
        }
    }
}

/// One filter field's allowed values, parsed from `"Field:Value1|Value2"`. A filter entry with
/// no `:` restricts nothing -- same as before this field did anything -- rather than failing,
/// so a pivot whose filter list only ever named fields keeps working unchanged.
struct FilterSpec {
    field: String,
    allowed: HashSet<String>,
}

fn parse_filter_specs(filters: &[String]) -> Vec<FilterSpec> {
    let mut out = Vec::new();
    for raw in filters {
        let Some((field, values)) = raw.split_once(':') else {
            continue;
        };
        let allowed: HashSet<String> = values
            .split('|')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .collect();
        if allowed.is_empty() {
            continue;
        }
        out.push(FilterSpec {
            field: field.trim().to_owned(),
            allowed,
        });
    }
    out
}

fn find_header_index(headers: &[String], name: &str) -> Option<usize> {
    headers
        .iter()
        .position(|h| h.eq_ignore_ascii_case(name.trim()))
}

#[derive(Clone, Debug, Default)]
struct Accumulator {
    sum: f64,
    count: usize,
    min: Option<f64>,
    max: Option<f64>,
}

impl Accumulator {
    fn push(&mut self, val: &Value) {
        match val {
            Value::Number(n) if n.is_finite() => {
                self.sum += *n;
                self.count += 1;
                self.min = Some(match self.min {
                    Some(m) => m.min(*n),
                    None => *n,
                });
                self.max = Some(match self.max {
                    Some(m) => m.max(*n),
                    None => *n,
                });
            }
            Value::Blank => {}
            _ => {
                self.count += 1;
            }
        }
    }

    fn finish(&self, agg: AggKind) -> Value {
        match agg {
            AggKind::Sum => Value::Number(self.sum),
            AggKind::Count => Value::Number(self.count as f64),
            AggKind::Avg => {
                if self.count == 0 {
                    Value::Number(0.0)
                } else {
                    Value::Number(self.sum / (self.count as f64))
                }
            }
            AggKind::Min => Value::Number(self.min.unwrap_or(0.0)),
            AggKind::Max => Value::Number(self.max.unwrap_or(0.0)),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn compute_pivot_grid(
    source_sheet: &Sheet,
    source_range: RangeAddr,
    rows: &[String],
    columns: &[String],
    values: &[ValueFieldSpec],
    filters: &[String],
    styles: &StyleTable,
    date_system: DateSystem,
) -> Result<Vec<Vec<Value>>, Outcome> {
    let headers = read_headers(source_sheet, source_range)?;
    let mut row_fields = Vec::with_capacity(rows.len());
    for r in rows {
        let (field, group) = parse_group_field(r);
        let Some(idx) = find_header_index(&headers, &field) else {
            return Err(Outcome::failed(
                "Không tìm thấy trường hàng trong dữ liệu nguồn",
            ));
        };
        row_fields.push((idx, field, group));
    }
    let mut col_fields = Vec::with_capacity(columns.len());
    for c in columns {
        let (field, group) = parse_group_field(c);
        let Some(idx) = find_header_index(&headers, &field) else {
            return Err(Outcome::failed(
                "Không tìm thấy trường cột trong dữ liệu nguồn",
            ));
        };
        col_fields.push((idx, field, group));
    }
    let source_specs: Vec<&ValueFieldSpec> =
        values.iter().filter(|v| v.formula.is_none()).collect();
    let calc_specs: Vec<&ValueFieldSpec> = values.iter().filter(|v| v.formula.is_some()).collect();
    let mut val_indices = Vec::with_capacity(source_specs.len());
    for v in &source_specs {
        let Some(idx) = find_header_index(&headers, &v.field) else {
            return Err(Outcome::failed(
                "Không tìm thấy trường giá trị trong dữ liệu nguồn",
            ));
        };
        val_indices.push((idx, v.agg, v.field.clone(), v.show_as));
    }
    // Calculated fields reference the *other*, non-calculated value fields by name, resolved to
    // their position in `val_indices`/`body` now so evaluation is a plain array lookup per cell.
    let source_field_names: Vec<String> = source_specs.iter().map(|v| v.field.clone()).collect();
    let mut calc_exprs: Vec<(String, CalcExpr)> = Vec::with_capacity(calc_specs.len());
    for v in &calc_specs {
        let formula = v.formula.as_deref().unwrap_or_default();
        let expr = parse_calc_formula(formula, &source_field_names)?;
        calc_exprs.push((v.field.clone(), expr));
    }
    // A filter on a field that is also grouped as a row or column keeps the row/column's
    // grouping: filtering "Ngày" to "2026-01" only makes sense against the same month buckets
    // the row axis groups by, not the raw per-day serial underneath them.
    let grouped_by_idx: std::collections::HashMap<usize, DateGroup> = row_fields
        .iter()
        .chain(col_fields.iter())
        .filter_map(|&(idx, _, group)| group.map(|g| (idx, g)))
        .collect();
    let mut filter_specs = Vec::with_capacity(filters.len());
    for fs in parse_filter_specs(filters) {
        let Some(idx) = find_header_index(&headers, &fs.field) else {
            return Err(Outcome::failed(
                "Không tìm thấy trường bộ lọc trong dữ liệu nguồn",
            ));
        };
        let group = grouped_by_idx.get(&idx).copied();
        filter_specs.push((idx, fs.allowed, group));
    }

    let row_indices: Vec<usize> = row_fields.iter().map(|&(idx, _, _)| idx).collect();
    let col_indices: Vec<usize> = col_fields.iter().map(|&(idx, _, _)| idx).collect();

    let mut row_key_order: Vec<Vec<String>> = Vec::new();
    let mut row_key_set: HashSet<Vec<String>> = HashSet::new();
    let mut col_key_order: Vec<Vec<String>> = Vec::new();
    let mut col_key_set: HashSet<Vec<String>> = HashSet::new();
    let mut cells_acc: BTreeMap<(Vec<String>, Vec<String>, usize), Accumulator> = BTreeMap::new();
    let mut row_totals: BTreeMap<(Vec<String>, usize), Accumulator> = BTreeMap::new();
    let mut col_totals: BTreeMap<(Vec<String>, usize), Accumulator> = BTreeMap::new();
    let mut grand_totals: Vec<Accumulator> = vec![Accumulator::default(); val_indices.len()];

    let data_start = source_range.top_row().saturating_add(1);
    'rows: for r in data_start..=source_range.bottom_row() {
        let mut row_vals = Vec::with_capacity(headers.len());
        let mut row_styles = Vec::with_capacity(headers.len());
        for c in source_range.left_column()..=source_range.right_column() {
            let addr = CellAddr::new(r, c).map_err(|e| Outcome::failed(e.to_string()))?;
            let cell = source_sheet.cells.get(addr);
            row_vals.push(cell.cached_value().clone());
            row_styles.push(styles.get(cell.style).num_fmt.as_str().to_owned());
        }

        for (idx, allowed, group) in &filter_specs {
            let key = row_vals
                .get(*idx)
                .zip(row_styles.get(*idx))
                .map(|(v, style)| group_key(v, style, date_system, *group))
                .unwrap_or_default();
            if !allowed.contains(&key) {
                continue 'rows;
            }
        }

        let mut r_key = Vec::with_capacity(row_fields.len());
        for &(idx, _, group) in &row_fields {
            let key = row_vals
                .get(idx)
                .zip(row_styles.get(idx))
                .map(|(v, style)| group_key(v, style, date_system, group))
                .unwrap_or_default();
            r_key.push(key);
        }
        if row_key_set.insert(r_key.clone()) {
            row_key_order.push(r_key.clone());
        }

        let mut c_key = Vec::with_capacity(col_fields.len());
        for &(idx, _, group) in &col_fields {
            let key = row_vals
                .get(idx)
                .zip(row_styles.get(idx))
                .map(|(v, style)| group_key(v, style, date_system, group))
                .unwrap_or_default();
            c_key.push(key);
        }
        if !col_indices.is_empty() && col_key_set.insert(c_key.clone()) {
            col_key_order.push(c_key.clone());
        }

        for (v_pos, &(v_idx, _, _, _)) in val_indices.iter().enumerate() {
            let Some(val) = row_vals.get(v_idx) else {
                continue;
            };
            cells_acc
                .entry((r_key.clone(), c_key.clone(), v_pos))
                .or_default()
                .push(val);
            row_totals
                .entry((r_key.clone(), v_pos))
                .or_default()
                .push(val);
            if !col_indices.is_empty() {
                col_totals
                    .entry((c_key.clone(), v_pos))
                    .or_default()
                    .push(val);
            }
            if let Some(gt) = grand_totals.get_mut(v_pos) {
                gt.push(val);
            }
        }
    }

    if col_indices.is_empty() {
        col_key_order.push(Vec::new());
    }
    if row_indices.is_empty() && row_key_order.is_empty() {
        row_key_order.push(Vec::new());
    }
    // Grouped keys are built so their text sorts chronologically; a field with no grouping at
    // all keeps the original first-seen order, same as before this change.
    if row_fields.iter().any(|&(_, _, g)| g.is_some()) {
        row_key_order.sort();
    }
    if col_fields.iter().any(|&(_, _, g)| g.is_some()) {
        col_key_order.sort();
    }

    fn as_f64(v: Value) -> f64 {
        match v {
            Value::Number(n) => n,
            _ => 0.0,
        }
    }
    fn pct(v: f64, total: f64) -> f64 {
        if total == 0.0 { 0.0 } else { v / total * 100.0 }
    }
    fn rank(vals: &[f64], desc: bool) -> Vec<f64> {
        let at = |i: usize| vals.get(i).copied().unwrap_or(0.0);
        let mut order: Vec<usize> = (0..vals.len()).collect();
        order.sort_by(|&a, &b| {
            if desc {
                at(b)
                    .partial_cmp(&at(a))
                    .unwrap_or(std::cmp::Ordering::Equal)
            } else {
                at(a)
                    .partial_cmp(&at(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            }
        });
        let mut out = vec![0.0; vals.len()];
        let mut current_rank = 1.0;
        let mut prev_val = 0.0;
        for (pos, &i) in order.iter().enumerate() {
            let v = at(i);
            if pos > 0 && (v - prev_val).abs() > f64::EPSILON {
                current_rank = (pos + 1) as f64;
            }
            prev_val = v;
            if let Some(slot) = out.get_mut(i) {
                *slot = current_rank;
            }
        }
        out
    }
    fn grid3_get<T: Copy + Default>(grid: &[Vec<Vec<T>>], r: usize, c: usize, v: usize) -> T {
        grid.get(r)
            .and_then(|row| row.get(c))
            .and_then(|cell| cell.get(v))
            .copied()
            .unwrap_or_default()
    }
    fn grid3_set<T>(grid: &mut [Vec<Vec<T>>], r: usize, c: usize, v: usize, value: T) {
        if let Some(slot) = grid
            .get_mut(r)
            .and_then(|row| row.get_mut(c))
            .and_then(|cell| cell.get_mut(v))
        {
            *slot = value;
        }
    }

    // Raw aggregated body, before any "show values as" transform -- row-major, then column,
    // then value field, so a transform can walk one value field down every row of one column.
    let mut body: Vec<Vec<Vec<f64>>> = row_key_order
        .iter()
        .map(|r_key| {
            col_key_order
                .iter()
                .map(|c_key| {
                    val_indices
                        .iter()
                        .enumerate()
                        .map(|(v_pos, &(_, agg, _, _))| {
                            cells_acc
                                .get(&(r_key.clone(), c_key.clone(), v_pos))
                                .map(|acc| as_f64(acc.finish(agg)))
                                .unwrap_or(0.0)
                        })
                        .collect()
                })
                .collect()
        })
        .collect();

    for (v_pos, &(_, agg, _, show_as)) in val_indices.iter().enumerate() {
        if matches!(show_as, ShowAs::None) {
            continue;
        }
        for (col_i, c_key) in col_key_order.iter().enumerate() {
            let column: Vec<f64> = (0..row_key_order.len())
                .map(|r_i| grid3_get(&body, r_i, col_i, v_pos))
                .collect();
            let transformed: Vec<f64> = match show_as {
                ShowAs::None => unreachable!(),
                ShowAs::PctOfGrandTotal => {
                    let gt = grand_totals
                        .get(v_pos)
                        .map(|a| as_f64(a.finish(agg)))
                        .unwrap_or(0.0);
                    column.iter().map(|v| pct(*v, gt)).collect()
                }
                ShowAs::PctOfRowTotal => row_key_order
                    .iter()
                    .zip(column.iter())
                    .map(|(r_key, v)| {
                        let rt = row_totals
                            .get(&(r_key.clone(), v_pos))
                            .map(|a| as_f64(a.finish(agg)))
                            .unwrap_or(0.0);
                        pct(*v, rt)
                    })
                    .collect(),
                ShowAs::PctOfColumnTotal => {
                    let ct = if col_indices.is_empty() {
                        grand_totals
                            .get(v_pos)
                            .map(|a| as_f64(a.finish(agg)))
                            .unwrap_or(0.0)
                    } else {
                        col_totals
                            .get(&(c_key.clone(), v_pos))
                            .map(|a| as_f64(a.finish(agg)))
                            .unwrap_or(0.0)
                    };
                    column.iter().map(|v| pct(*v, ct)).collect()
                }
                ShowAs::RunningTotal => {
                    let mut running = 0.0;
                    column
                        .iter()
                        .map(|v| {
                            running += v;
                            running
                        })
                        .collect()
                }
                ShowAs::RankAsc => rank(&column, false),
                ShowAs::RankDesc => rank(&column, true),
            };
            for (r_i, v) in transformed.into_iter().enumerate() {
                grid3_set(&mut body, r_i, col_i, v_pos, v);
            }
        }
    }

    fn calc_value(v: Option<f64>) -> Value {
        match v {
            Some(n) => Value::Number(n),
            None => Value::Error(vietcell_core::value::CellError::DivisionByZero),
        }
    }

    // Calculated fields are evaluated per body cell, over the other value fields' already
    // aggregated (and, if applicable, "show values as" transformed) results -- not over the
    // underlying records -- per the documented evaluation basis.
    let calc_body: Vec<Vec<Vec<Option<f64>>>> = body
        .iter()
        .map(|row| {
            row.iter()
                .map(|cell_vals| {
                    calc_exprs
                        .iter()
                        .map(|(_, e)| eval_calc(e, cell_vals))
                        .collect()
                })
                .collect()
        })
        .collect();
    let row_calc_totals: BTreeMap<(Vec<String>, usize), Option<f64>> = row_key_order
        .iter()
        .flat_map(|r_key| {
            let vals: Vec<f64> = (0..val_indices.len())
                .map(|v_pos| {
                    row_totals
                        .get(&(r_key.clone(), v_pos))
                        .zip(val_indices.get(v_pos))
                        .map(|(acc, &(_, agg, _, _))| as_f64(acc.finish(agg)))
                        .unwrap_or(0.0)
                })
                .collect();
            calc_exprs
                .iter()
                .enumerate()
                .map(move |(c_pos, (_, e))| ((r_key.clone(), c_pos), eval_calc(e, &vals)))
                .collect::<Vec<_>>()
        })
        .collect();
    let col_calc_totals: BTreeMap<(Vec<String>, usize), Option<f64>> = if col_indices.is_empty() {
        BTreeMap::new()
    } else {
        col_key_order
            .iter()
            .flat_map(|c_key| {
                let vals: Vec<f64> = (0..val_indices.len())
                    .map(|v_pos| {
                        col_totals
                            .get(&(c_key.clone(), v_pos))
                            .zip(val_indices.get(v_pos))
                            .map(|(acc, &(_, agg, _, _))| as_f64(acc.finish(agg)))
                            .unwrap_or(0.0)
                    })
                    .collect();
                calc_exprs
                    .iter()
                    .enumerate()
                    .map(move |(c_pos, (_, e))| ((c_key.clone(), c_pos), eval_calc(e, &vals)))
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    let grand_calc_totals: Vec<Option<f64>> = {
        let vals: Vec<f64> = (0..val_indices.len())
            .map(|v_pos| {
                grand_totals
                    .get(v_pos)
                    .zip(val_indices.get(v_pos))
                    .map(|(acc, &(_, agg, _, _))| as_f64(acc.finish(agg)))
                    .unwrap_or(0.0)
            })
            .collect();
        calc_exprs
            .iter()
            .map(|(_, e)| eval_calc(e, &vals))
            .collect()
    };

    let mut grid: Vec<Vec<Value>> = Vec::new();
    let row_label_cols = row_indices.len().max(1);

    // Header row
    let mut header_row: Vec<Value> = Vec::new();
    if row_fields.is_empty() {
        header_row.push(Value::text("Nhãn hàng"));
    } else {
        for &(_, ref field, group) in &row_fields {
            let label = match group {
                Some(g) => format!("{field} ({})", g.label()),
                None => field.clone(),
            };
            header_row.push(Value::text(label));
        }
    }
    for c_key in &col_key_order {
        let col_prefix = if c_key.is_empty() {
            String::new()
        } else {
            format!("{} - ", c_key.join(" / "))
        };
        for (_, agg, field_name, show_as) in &val_indices {
            let mut label = format!("{col_prefix}{} ({field_name})", agg.label());
            if let Some(suffix) = show_as.label_suffix() {
                label = format!("{label} - {suffix}");
            }
            header_row.push(Value::text(label));
        }
        for (calc_name, _) in &calc_exprs {
            header_row.push(Value::text(format!("{col_prefix}{calc_name}")));
        }
    }
    if !col_indices.is_empty() {
        for (_, agg, field_name, _) in &val_indices {
            header_row.push(Value::text(format!(
                "Tổng cộng – {} ({field_name})",
                agg.label()
            )));
        }
        for (calc_name, _) in &calc_exprs {
            header_row.push(Value::text(format!("Tổng {calc_name}")));
        }
    }
    grid.push(header_row);

    // Data rows
    for (r_i, r_key) in row_key_order.iter().enumerate() {
        let mut line = Vec::new();
        if row_indices.is_empty() {
            line.push(Value::text("Tất cả"));
        } else {
            for k in r_key {
                line.push(Value::text(k));
            }
        }
        for (col_i, _) in col_key_order.iter().enumerate() {
            for v_pos in 0..val_indices.len() {
                line.push(Value::Number(grid3_get(&body, r_i, col_i, v_pos)));
            }
            for c_pos in 0..calc_exprs.len() {
                line.push(calc_value(grid3_get(&calc_body, r_i, col_i, c_pos)));
            }
        }
        if !col_indices.is_empty() {
            for (v_pos, &(_, agg, _, _)) in val_indices.iter().enumerate() {
                let val = row_totals
                    .get(&(r_key.clone(), v_pos))
                    .map(|acc| acc.finish(agg))
                    .unwrap_or(Value::Number(0.0));
                line.push(val);
            }
            for c_pos in 0..calc_exprs.len() {
                let val = row_calc_totals
                    .get(&(r_key.clone(), c_pos))
                    .copied()
                    .unwrap_or(None);
                line.push(calc_value(val));
            }
        }
        grid.push(line);
    }

    // Grand total row
    let mut total_row = Vec::new();
    total_row.push(Value::text("Tổng cộng"));
    for _ in 1..row_label_cols {
        total_row.push(Value::Blank);
    }
    if col_indices.is_empty() {
        for (v_pos, &(_, agg, _, _)) in val_indices.iter().enumerate() {
            let val = grand_totals
                .get(v_pos)
                .map(|acc| acc.finish(agg))
                .unwrap_or(Value::Number(0.0));
            total_row.push(val);
        }
        for v in &grand_calc_totals {
            total_row.push(calc_value(*v));
        }
    } else {
        for c_key in &col_key_order {
            for (v_pos, &(_, agg, _, _)) in val_indices.iter().enumerate() {
                let val = col_totals
                    .get(&(c_key.clone(), v_pos))
                    .map(|acc| acc.finish(agg))
                    .unwrap_or(Value::Number(0.0));
                total_row.push(val);
            }
            for c_pos in 0..calc_exprs.len() {
                let val = col_calc_totals
                    .get(&(c_key.clone(), c_pos))
                    .copied()
                    .unwrap_or(None);
                total_row.push(calc_value(val));
            }
        }
        for (v_pos, &(_, agg, _, _)) in val_indices.iter().enumerate() {
            let val = grand_totals
                .get(v_pos)
                .map(|acc| acc.finish(agg))
                .unwrap_or(Value::Number(0.0));
            total_row.push(val);
        }
        for v in &grand_calc_totals {
            total_row.push(calc_value(*v));
        }
    }
    grid.push(total_row);

    Ok(grid)
}

fn check_dest_empty(sheet: &Sheet, dest: CellAddr, rows: u32, cols: u32) -> Result<(), Outcome> {
    for r_off in 0..rows {
        for c_off in 0..cols {
            let addr = CellAddr::new(
                dest.row().saturating_add(r_off),
                dest.column().saturating_add(c_off),
            )
            .map_err(|e| Outcome::failed(e.to_string()))?;
            if !matches!(sheet.cells.get(addr).cached_value(), Value::Blank) {
                return Err(Outcome::failed("Vùng đích đã có dữ liệu, không thể ghi đè"));
            }
        }
    }
    Ok(())
}

fn clear_rect(sheet: &mut Sheet, dest: CellAddr, rows: u32, cols: u32) -> Result<(), Outcome> {
    for r_off in 0..rows {
        for c_off in 0..cols {
            let addr = CellAddr::new(
                dest.row().saturating_add(r_off),
                dest.column().saturating_add(c_off),
            )
            .map_err(|e| Outcome::failed(e.to_string()))?;
            let mut cell = sheet
                .cells
                .get(addr)
                .try_clone()
                .map_err(|e| Outcome::failed(e.to_string()))?;
            cell.content = CellContent::Value(Value::Blank);
            sheet
                .cells
                .set(addr, cell)
                .map_err(|e| Outcome::failed(e.to_string()))?;
        }
    }
    Ok(())
}

fn write_grid(sheet: &mut Sheet, dest: CellAddr, grid: &[Vec<Value>]) -> Result<(), Outcome> {
    for (r_off, row_vals) in grid.iter().enumerate() {
        for (c_off, val) in row_vals.iter().enumerate() {
            let addr = CellAddr::new(
                dest.row().saturating_add(r_off as u32),
                dest.column().saturating_add(c_off as u32),
            )
            .map_err(|e| Outcome::failed(e.to_string()))?;
            let cell = Cell {
                content: CellContent::Value(val.clone()),
                ..Cell::default()
            };
            sheet
                .cells
                .set(addr, cell)
                .map_err(|e| Outcome::failed(e.to_string()))?;
        }
    }
    Ok(())
}

fn next_pivot_id(pivots: &[PivotDef]) -> String {
    let max_num = pivots
        .iter()
        .filter_map(|p| p.id.strip_prefix("pivot"))
        .filter_map(|s| s.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    format!("pivot{}", max_num.saturating_add(1))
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

fn pivot_create(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let raw_source = match p.text("source") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let dest_cell = match p.cell("destination") {
        Ok(v) => v.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let rows = parse_field_list(p.text("rows").map(|v| v.value()).unwrap_or(""));
    let columns = parse_field_list(p.text("columns").map(|v| v.value()).unwrap_or(""));
    let filters = parse_field_list(p.text("filters").map(|v| v.value()).unwrap_or(""));
    let values = match parse_value_specs(p.text("values").map(|v| v.value()).unwrap_or("")) {
        Ok(v) => v,
        Err(outcome) => return outcome,
    };

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let date_system = w.date_system().unwrap_or_default();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let (source_sheet_name, source_range) =
        match parse_sheet_range(book, &selection.sheet, &raw_source) {
            Ok(v) => v,
            Err(o) => return o,
        };
    let Some(source_sheet) = book.sheet_named(&source_sheet_name) else {
        return Outcome::failed("Không tìm thấy vùng dữ liệu nguồn");
    };
    let grid = match compute_pivot_grid(
        source_sheet,
        source_range,
        &rows,
        &columns,
        &values,
        &filters,
        &book.styles,
        date_system,
    ) {
        Ok(g) => g,
        Err(o) => return o,
    };
    let out_rows = grid.len() as u32;
    let out_cols = grid.first().map(|r| r.len() as u32).unwrap_or(0);

    let Some(dest_sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(dest_sheet_ro) = book.sheet(dest_sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(outcome) = check_dest_empty(dest_sheet_ro, dest_cell, out_rows, out_cols) {
        return outcome;
    }

    let Some(dest_sheet_mut) = book.sheet_mut(dest_sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(outcome) = write_grid(dest_sheet_mut, dest_cell, &grid) {
        return outcome;
    }

    let mut pivots: Vec<PivotDef> = load_json_name(book, PIVOTS_NAME);
    let id = next_pivot_id(&pivots);
    pivots.push(PivotDef {
        id,
        source_sheet: source_sheet_name,
        source_range: source_range.to_a1(),
        dest_sheet: selection.sheet,
        dest_cell: dest_cell.to_a1(),
        rows,
        columns,
        values,
        filters,
        output_rows: out_rows,
        output_cols: out_cols,
        revision: 1,
    });
    if let Err(outcome) = store_json_name(book, PIVOTS_NAME, &pivots) {
        return outcome;
    }
    Outcome::Done
}

fn pivot_refresh(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let id = match p.text("id") {
        Ok(v) => v.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let date_system = w.date_system().unwrap_or_default();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let mut pivots: Vec<PivotDef> = load_json_name(book, PIVOTS_NAME);
    let Some(pos) = pivots.iter().position(|pv| pv.id == id) else {
        return Outcome::failed("Không tìm thấy PivotTable");
    };
    let Some(mut pivot) = pivots.get(pos).cloned() else {
        return Outcome::failed("Không tìm thấy PivotTable");
    };

    let Some(source_sheet) = book.sheet_named(&pivot.source_sheet) else {
        return Outcome::failed("Không tìm thấy vùng dữ liệu nguồn");
    };
    let source_range = match pivot.source_range.parse::<RangeAddr>() {
        Ok(r) => r,
        Err(_) => return Outcome::failed("Không tìm thấy vùng dữ liệu nguồn"),
    };
    let grid = match compute_pivot_grid(
        source_sheet,
        source_range,
        &pivot.rows,
        &pivot.columns,
        &pivot.values,
        &pivot.filters,
        &book.styles,
        date_system,
    ) {
        Ok(g) => g,
        Err(o) => return o,
    };
    let dest_cell = match pivot.dest_cell.parse::<CellAddr>() {
        Ok(c) => c,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let Some(dest_sheet_id) = book.sheet_named(&pivot.dest_sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(dest_sheet_mut) = book.sheet_mut(dest_sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(outcome) = clear_rect(
        dest_sheet_mut,
        dest_cell,
        pivot.output_rows,
        pivot.output_cols,
    ) {
        return outcome;
    }
    if let Err(outcome) = write_grid(dest_sheet_mut, dest_cell, &grid) {
        return outcome;
    }

    let out_rows = grid.len() as u32;
    let out_cols = grid.first().map(|r| r.len() as u32).unwrap_or(0);
    pivot.output_rows = out_rows;
    pivot.output_cols = out_cols;
    pivot.revision = pivot.revision.saturating_add(1);
    if let Some(slot) = pivots.get_mut(pos) {
        *slot = pivot.clone();
    }
    if let Err(outcome) = store_json_name(book, PIVOTS_NAME, &pivots) {
        return outcome;
    }

    // Update any linked PivotCharts.
    let mut charts: Vec<ChartDef> = load_json_name(book, CHARTS_NAME);
    let mut charts_changed = false;
    if let Ok(end_cell) = CellAddr::new(
        dest_cell.row().saturating_add(out_rows.saturating_sub(1)),
        dest_cell
            .column()
            .saturating_add(out_cols.saturating_sub(1)),
    ) {
        let new_range = RangeAddr::new(dest_cell, end_cell).to_a1();
        for ch in &mut charts {
            if ch.pivot_id == id {
                ch.range = new_range.clone();
                ch.revision = ch.revision.saturating_add(1);
                charts_changed = true;
            }
        }
    }
    if charts_changed && let Err(outcome) = store_json_name(book, CHARTS_NAME, &charts) {
        return outcome;
    }

    Outcome::Done
}

fn pivot_update(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let id = match p.text("id") {
        Ok(v) => v.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let date_system = w.date_system().unwrap_or_default();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let mut pivots: Vec<PivotDef> = load_json_name(book, PIVOTS_NAME);
    let Some(pos) = pivots.iter().position(|pv| pv.id == id) else {
        return Outcome::failed("Không tìm thấy PivotTable");
    };
    let Some(mut pivot) = pivots.get(pos).cloned() else {
        return Outcome::failed("Không tìm thấy PivotTable");
    };

    if supplied(p, "rows")
        && let Ok(v) = p.text("rows")
    {
        pivot.rows = parse_field_list(v.value());
    }
    if supplied(p, "columns")
        && let Ok(v) = p.text("columns")
    {
        pivot.columns = parse_field_list(v.value());
    }
    if supplied(p, "filters")
        && let Ok(v) = p.text("filters")
    {
        pivot.filters = parse_field_list(v.value());
    }
    if supplied(p, "values")
        && let Ok(v) = p.text("values")
    {
        pivot.values = match parse_value_specs(v.value()) {
            Ok(vs) => vs,
            Err(o) => return o,
        };
    }

    let Some(source_sheet) = book.sheet_named(&pivot.source_sheet) else {
        return Outcome::failed("Không tìm thấy vùng dữ liệu nguồn");
    };
    let source_range = match pivot.source_range.parse::<RangeAddr>() {
        Ok(r) => r,
        Err(_) => return Outcome::failed("Không tìm thấy vùng dữ liệu nguồn"),
    };
    let grid = match compute_pivot_grid(
        source_sheet,
        source_range,
        &pivot.rows,
        &pivot.columns,
        &pivot.values,
        &pivot.filters,
        &book.styles,
        date_system,
    ) {
        Ok(g) => g,
        Err(o) => return o,
    };
    let dest_cell = match pivot.dest_cell.parse::<CellAddr>() {
        Ok(c) => c,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let Some(dest_sheet_id) = book.sheet_named(&pivot.dest_sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(dest_sheet_mut) = book.sheet_mut(dest_sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(outcome) = clear_rect(
        dest_sheet_mut,
        dest_cell,
        pivot.output_rows,
        pivot.output_cols,
    ) {
        return outcome;
    }
    if let Err(outcome) = write_grid(dest_sheet_mut, dest_cell, &grid) {
        return outcome;
    }

    pivot.output_rows = grid.len() as u32;
    pivot.output_cols = grid.first().map(|r| r.len() as u32).unwrap_or(0);
    pivot.revision = pivot.revision.saturating_add(1);
    if let Some(slot) = pivots.get_mut(pos) {
        *slot = pivot;
    }
    if let Err(outcome) = store_json_name(book, PIVOTS_NAME, &pivots) {
        return outcome;
    }
    Outcome::Done
}

fn pivot_delete(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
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

    let mut pivots: Vec<PivotDef> = load_json_name(book, PIVOTS_NAME);
    let Some(pos) = pivots.iter().position(|pv| pv.id == id) else {
        return Outcome::failed("Không tìm thấy PivotTable");
    };
    let removed = pivots.remove(pos);
    if let Ok(dest_cell) = removed.dest_cell.parse::<CellAddr>()
        && let Some(dest_sheet_id) = book.sheet_named(&removed.dest_sheet).map(|s| s.id())
        && let Some(dest_sheet_mut) = book.sheet_mut(dest_sheet_id)
    {
        let _ = clear_rect(
            dest_sheet_mut,
            dest_cell,
            removed.output_rows,
            removed.output_cols,
        );
    }
    if let Err(outcome) = store_json_name(book, PIVOTS_NAME, &pivots) {
        return outcome;
    }
    Outcome::Done
}

fn pivot_recommend(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let raw_source = match p.text("source") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let (source_sheet_name, source_range) =
        match parse_sheet_range(book, &selection.sheet, &raw_source) {
            Ok(v) => v,
            Err(o) => return o,
        };
    let Some(sheet) = book.sheet_named(&source_sheet_name) else {
        return Outcome::failed("Không tìm thấy vùng dữ liệu nguồn");
    };
    let headers = match read_headers(sheet, source_range) {
        Ok(h) => h,
        Err(o) => return o,
    };

    let mut text_cols = Vec::new();
    let mut num_cols = Vec::new();
    let data_start = source_range.top_row().saturating_add(1);
    for (idx, header) in headers.iter().enumerate() {
        let col = source_range.left_column().saturating_add(idx as u32);
        let mut has_num = false;
        let mut has_text = false;
        let mut has_date = false;
        for row in data_start..=source_range.bottom_row() {
            if let Ok(addr) = CellAddr::new(row, col) {
                let cell = sheet.cells.get(addr);
                match cell.cached_value() {
                    Value::Number(_) => {
                        has_num = true;
                        // A date or time column is a label to group by, not an amount to sum.
                        let code = book
                            .styles
                            .get(cell.style)
                            .num_fmt
                            .as_str()
                            .to_ascii_lowercase();
                        if code != "general"
                            && (code.contains('d') || code.contains('y') || code.contains('h'))
                        {
                            has_date = true;
                        }
                    }
                    Value::Text(_) => has_text = true,
                    _ => {}
                }
            }
        }
        if has_date {
            continue;
        }
        if has_num {
            num_cols.push(header.clone());
        } else if has_text {
            text_cols.push(header.clone());
        }
    }

    // The right-most amount, as in a typical table whose figures follow its labels.
    let Some(val_col) = num_cols.last() else {
        return Outcome::DoneWithWarnings {
            warnings: vec![Warning::plain("Không có cột số để gợi ý tổng hợp")],
        };
    };
    let (row_col, row_reason) = match text_cols.first() {
        Some(col) => (
            col.as_str(),
            format!("\"{col}\" là cột dạng văn bản nên phù hợp làm nhãn phân loại theo hàng"),
        ),
        None => {
            let col = headers.first().map(String::as_str).unwrap_or("Hàng");
            (
                col,
                format!("không có cột văn bản nào, nên dùng cột đầu tiên \"{col}\" làm nhãn hàng"),
            )
        }
    };
    let val_reason = if num_cols.len() > 1 {
        format!(
            "\"{val_col}\" là cột số cuối cùng trong {} cột số tìm thấy, nên được tổng hợp bằng SUM",
            num_cols.len()
        )
    } else {
        format!("\"{val_col}\" là cột số duy nhất tìm thấy, nên được tổng hợp bằng SUM")
    };

    Outcome::DoneWithText {
        text: format!(
            "Gợi ý PivotTable: Hàng = {row_col}, Giá trị = {val_col}:sum. Giải thích: {row_reason}; {val_reason}."
        ),
        warnings: Vec::new(),
    }
}

fn pivot_insert_chart(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let id = match p.text("id") {
        Ok(v) => v.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let chart_type = p
        .text("type")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_else(|_| "column".to_owned());
    let title = p
        .text("title")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let anchor = p
        .text("anchor")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();

    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let pivots: Vec<PivotDef> = load_json_name(book, PIVOTS_NAME);
    let Some(pivot) = pivots.iter().find(|pv| pv.id == id) else {
        return Outcome::failed("Không tìm thấy PivotTable");
    };
    let dest_cell = match pivot.dest_cell.parse::<CellAddr>() {
        Ok(c) => c,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let end_cell = match CellAddr::new(
        dest_cell
            .row()
            .saturating_add(pivot.output_rows.saturating_sub(1)),
        dest_cell
            .column()
            .saturating_add(pivot.output_cols.saturating_sub(1)),
    ) {
        Ok(c) => c,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let range_a1 = RangeAddr::new(dest_cell, end_cell).to_a1();

    let mut charts: Vec<ChartDef> = load_json_name(book, CHARTS_NAME);
    let chart_id = next_chart_id(&charts);
    let default_anchor = book.sheet_named(&pivot.dest_sheet).map_or_else(
        || "J1".to_owned(),
        |sheet| {
            crate::cmd::charts::free_anchor(sheet, RangeAddr::new(dest_cell, end_cell), &charts)
        },
    );
    charts.push(ChartDef {
        id: chart_id,
        sheet: pivot.dest_sheet.clone(),
        range: range_a1,
        chart_type,
        title,
        anchor: if anchor.trim().is_empty() {
            default_anchor
        } else {
            anchor
        },
        pivot_id: id,
        series_count: pivot.values.len().max(1),
        revision: 1,
        axis_min: None,
        axis_max: None,
        error_bar: None,
    });
    if let Err(outcome) = store_json_name(book, CHARTS_NAME, &charts) {
        return outcome;
    }
    Outcome::Done
}

const PIVOT_CREATE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("source", ParamKind::Text, t!("Source data range")),
    ParamSpec::required("destination", ParamKind::Cell, t!("Destination cell")),
    ParamSpec::optional("rows", ParamKind::Text, t!("Row fields"), ""),
    ParamSpec::optional("columns", ParamKind::Text, t!("Column fields"), ""),
    ParamSpec::required("values", ParamKind::Text, t!("Value fields")),
    ParamSpec::optional("filters", ParamKind::Text, t!("Filter fields"), ""),
];

const PIVOT_ID_PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "id",
    ParamKind::Text,
    t!("PivotTable ID"),
)];

const PIVOT_UPDATE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("id", ParamKind::Text, t!("PivotTable ID")),
    ParamSpec::optional("rows", ParamKind::Text, t!("Row fields"), ""),
    ParamSpec::optional("columns", ParamKind::Text, t!("Column fields"), ""),
    ParamSpec::optional("values", ParamKind::Text, t!("Value fields"), ""),
    ParamSpec::optional("filters", ParamKind::Text, t!("Filter fields"), ""),
];

const PIVOT_RECOMMEND_PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "source",
    ParamKind::Text,
    t!("Source data range"),
)];

const PIVOT_CHART_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("id", ParamKind::Text, t!("PivotTable ID")),
    ParamSpec::optional("type", ParamKind::Text, t!("Chart type"), "column"),
    ParamSpec::optional("title", ParamKind::Text, t!("Chart title"), ""),
    ParamSpec::optional("anchor", ParamKind::Text, t!("Anchor cell"), ""),
];

/// Register PivotTable commands.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
        Undo,
    );
    let entries: [Entry; 6] = [
        (
            "pivot.create",
            t!("Create PivotTable"),
            PIVOT_CREATE_PARAMS,
            pivot_create,
            Undo::Undoable,
        ),
        (
            "pivot.refresh",
            t!("Refresh PivotTable"),
            PIVOT_ID_PARAMS,
            pivot_refresh,
            Undo::Undoable,
        ),
        (
            "pivot.update",
            t!("Update PivotTable"),
            PIVOT_UPDATE_PARAMS,
            pivot_update,
            Undo::Undoable,
        ),
        (
            "pivot.delete",
            t!("Delete PivotTable"),
            PIVOT_ID_PARAMS,
            pivot_delete,
            Undo::Undoable,
        ),
        (
            "pivot.recommend",
            t!("Recommended PivotTables"),
            PIVOT_RECOMMEND_PARAMS,
            pivot_recommend,
            Undo::ViewOnly,
        ),
        (
            "pivot.insertChart",
            t!("Insert PivotChart"),
            PIVOT_CHART_PARAMS,
            pivot_insert_chart,
            Undo::Undoable,
        ),
    ];
    for (id, label, params, run, undo) in entries {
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
            undo,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
