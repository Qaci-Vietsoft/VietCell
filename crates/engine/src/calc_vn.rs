//! The Vietnamese extension functions (`VN.WORDS`, `VN.NAME`, `VN.LUNAR`, `VN.SOLAR`) inside a
//! recalculation.
//!
//! The pinned evaluator has no extension point for functions a host adds, so these are resolved
//! around it rather than inside it: after an ordinary pass, every `VN.` call in a formula has
//! its arguments evaluated in that cell's context, the call is replaced in the evaluator's copy
//! of the formula by the literal it computes, and the workbook is recalculated again so cells
//! that depend on the result see it. The workbook's own formula text is never touched -- only
//! the evaluator's shadow copy is -- so the cell still reads `=VN.WORDS(A1)` and saves that way.
//!
//! The passes repeat until nothing changes (a chain of `VN.` results feeding each other), up to
//! [`MAX_PASSES`]. A `VN.` call whose argument names a LET or LAMBDA parameter cannot be
//! evaluated outside that scope and gives `#VALUE!`: that is the documented limit of resolving
//! the calls around the evaluator rather than inside it.

use gridcraft_core::{CellError as GError, CellRef, Value as GValue};
use gridcraft_formula::ast::Expr;
use gridcraft_model::{Formula, Workbook as GBook};
use std::sync::Arc;
use vietcell_core::serial::{self, DateSystem, SerialDate};
use vietcell_functions::vn::{lunar, name, words};

/// How many resolve-and-recalculate rounds at most.
pub const MAX_PASSES: usize = 8;

/// The catalogue entries: name and the signature shown in completion and help.
pub const CATALOGUE: &[(&str, &str)] = &[
    (
        "VN.WORDS",
        "VN.WORDS(number, [currency], [closing], [lowercase])",
    ),
    ("VN.NAME", "VN.NAME(full_name, [part])"),
    ("VN.LUNAR", "VN.LUNAR(date, [part])"),
    ("VN.SOLAR", "VN.SOLAR(day, month, year, [leap])"),
];

fn is_vn(name: &str) -> bool {
    CATALOGUE.iter().any(|(n, _)| *n == name)
}

/// Whether a formula's text could call one of these functions -- a cheap filter, so a workbook
/// that uses none of them pays nothing.
pub fn mentions(source: &str) -> bool {
    source.to_ascii_uppercase().contains("VN.")
}

/// A formula cell that calls one of these functions: where it is and its original tree.
pub struct Site {
    pub sheet: usize,
    pub at: CellRef,
    pub expr: Expr,
}

/// The parsed sites among `(sheet, cell, source)` triples. Sources that do not parse, or parse
/// without a `VN.` call, are left to the evaluator alone.
pub fn sites(formulas: Vec<(usize, CellRef, String)>) -> Vec<Site> {
    formulas
        .into_iter()
        .filter_map(|(sheet, at, source)| {
            let expr =
                gridcraft_formula::parse(source.strip_prefix('=').unwrap_or(&source)).ok()?;
            let mut found = false;
            expr.walk(&mut |e| {
                if let Expr::Call(n, _) = e
                    && is_vn(n)
                {
                    found = true;
                }
            });
            found.then_some(Site { sheet, at, expr })
        })
        .collect()
}

/// Resolve every site, recalculating between rounds until the results settle.
pub fn resolve(shadow: &mut GBook, calc: &mut gridcraft_calc::Calc, sites: &[Site]) {
    if sites.is_empty() {
        return;
    }
    let system = if shadow.date_system == gridcraft_core::DateSystem::D1904 {
        DateSystem::Y1904
    } else {
        DateSystem::Y1900
    };
    for _ in 0..MAX_PASSES {
        let mut changed = false;
        for site in sites {
            let rewritten = substitute(&site.expr, shadow, site.sheet, site.at, system);
            let text = gridcraft_formula::print(&rewritten);
            let Some(sheet) = shadow.sheets.get_mut(site.sheet) else {
                continue;
            };
            let Some(cell) = sheet.cell(site.at) else {
                continue;
            };
            if cell.formula.as_ref().is_some_and(|f| f.text == text) {
                continue;
            }
            let mut cell = cell.clone();
            cell.formula = Some(Arc::new(Formula::from_expr(rewritten)));
            Arc::make_mut(sheet).set_cell(site.at, cell);
            changed = true;
        }
        if !changed {
            break;
        }
        calc.recalc_all(shadow);
    }
}

/// `expr` with every `VN.` call replaced by its result, innermost first.
fn substitute(expr: &Expr, book: &GBook, sheet: usize, at: CellRef, system: DateSystem) -> Expr {
    let rebuild = |e: &Expr| substitute(e, book, sheet, at, system);
    match expr {
        Expr::Call(n, args) => {
            let args: Vec<Expr> = args.iter().map(rebuild).collect();
            if is_vn(n) {
                let values: Vec<GValue> = args
                    .iter()
                    .map(|a| match a {
                        Expr::Missing => GValue::Empty,
                        a => gridcraft_calc::evaluate_expr(book, sheet, at, a),
                    })
                    .collect();
                literal(&lift(n, &values, system))
            } else {
                Expr::Call(n.clone(), args)
            }
        }
        Expr::Invoke(f, args) => {
            Expr::Invoke(Box::new(rebuild(f)), args.iter().map(rebuild).collect())
        }
        Expr::Unary(op, e) => Expr::Unary(*op, Box::new(rebuild(e))),
        Expr::Binary(op, a, b) => Expr::Binary(*op, Box::new(rebuild(a)), Box::new(rebuild(b))),
        Expr::Paren(e) => Expr::Paren(Box::new(rebuild(e))),
        Expr::Array(rows) => Expr::Array(
            rows.iter()
                .map(|r| r.iter().map(rebuild).collect())
                .collect(),
        ),
        other => other.clone(),
    }
}

/// A value as a formula literal.
fn literal(value: &GValue) -> Expr {
    match value {
        GValue::Empty => Expr::Text(Arc::from("")),
        GValue::Number(n) if *n < 0.0 => Expr::Unary(
            gridcraft_formula::ast::UnOp::Neg,
            Box::new(Expr::Number(-n)),
        ),
        GValue::Number(n) => Expr::Number(*n),
        GValue::Text(t) => Expr::Text(t.clone()),
        GValue::Bool(b) => Expr::Bool(*b),
        GValue::Error(e) => Expr::Error(*e),
        GValue::Array(a) => Expr::Array(
            (0..a.rows)
                .map(|r| {
                    (0..a.cols)
                        .map(|c| literal(&a.get(r, c).cloned().unwrap_or(GValue::Empty)))
                        .collect()
                })
                .collect(),
        ),
    }
}

/// Apply a function, lifting it over an array in its first argument (the spec's "array
/// lifting": a range of numbers gives an array of readings in the same shape).
fn lift(function: &str, args: &[GValue], system: DateSystem) -> GValue {
    if let Some(GValue::Array(a)) = args.first() {
        let data: Vec<GValue> = a
            .data
            .iter()
            .map(|v| {
                let mut each = args.to_vec();
                if let Some(first) = each.first_mut() {
                    *first = v.clone();
                }
                apply(function, &each, system)
            })
            .collect();
        return gridcraft_core::Array::new(a.rows, a.cols, data)
            .map_or(GValue::Error(GError::Value), |array| {
                GValue::Array(Arc::new(array))
            });
    }
    apply(function, args, system)
}

fn apply(function: &str, args: &[GValue], system: DateSystem) -> GValue {
    if let Some(GValue::Error(e)) = args.iter().find(|a| matches!(a, GValue::Error(_))) {
        return GValue::Error(*e);
    }
    let result = match function {
        "VN.WORDS" => vn_words(args),
        "VN.NAME" => vn_name(args),
        "VN.LUNAR" => vn_lunar(args, system),
        "VN.SOLAR" => vn_solar(args, system),
        _ => Err(GError::Name),
    };
    result.unwrap_or_else(GValue::Error)
}

fn arg(args: &[GValue], i: usize) -> Option<&GValue> {
    args.get(i).filter(|v| !matches!(v, GValue::Empty))
}

fn number(v: &GValue) -> Result<f64, GError> {
    match v {
        GValue::Number(n) => Ok(*n),
        GValue::Bool(b) => Ok(f64::from(u8::from(*b))),
        GValue::Text(t) => t
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .map_err(|_| GError::Value),
        GValue::Empty => Ok(0.0),
        _ => Err(GError::Value),
    }
}

fn truth(v: Option<&GValue>) -> Result<bool, GError> {
    match v {
        None => Ok(false),
        Some(GValue::Bool(b)) => Ok(*b),
        Some(GValue::Number(n)) => Ok(*n != 0.0),
        Some(GValue::Text(t)) => match t.trim().to_lowercase().as_str() {
            "true" | "đúng" | "1" | "có" => Ok(true),
            "false" | "sai" | "0" | "không" | "" => Ok(false),
            _ => Err(GError::Value),
        },
        Some(_) => Err(GError::Value),
    }
}

fn text(v: &GValue) -> String {
    match v {
        GValue::Text(t) => t.to_string(),
        GValue::Number(n) => gridcraft_core::number_to_text(*n),
        GValue::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_owned(),
        _ => String::new(),
    }
}

/// `VN.WORDS(number, [currency], [closing], [lowercase])`.
fn vn_words(args: &[GValue]) -> Result<GValue, GError> {
    let value = number(args.first().ok_or(GError::Value)?)?;
    let currency = arg(args, 1).map(text);
    let mut options = words::Options {
        closing: truth(arg(args, 2))?,
        ..words::Options::default()
    };
    if truth(arg(args, 3))? {
        options.capitalize = words::options::Capitalize::None;
    }
    if let Some(c) = currency.as_deref() {
        options = options.with_currency(c);
    }
    match words::words(value, &options) {
        Ok(reading) => Ok(GValue::text(reading)),
        Err(words::bounds::WordsError::NotANumber | words::bounds::WordsError::TooLarge { .. }) => {
            Err(GError::Num)
        }
        Err(words::bounds::WordsError::NegativeRefused) => Err(GError::Num),
    }
}

/// `VN.NAME(full_name, [part])` -- part is family/họ (1), middle/đệm (2) or given/tên (3);
/// the given name when omitted.
fn vn_name(args: &[GValue]) -> Result<GValue, GError> {
    let full = text(args.first().ok_or(GError::Value)?);
    let split = name::name(&full).parts;
    let part = match arg(args, 1) {
        None => 3,
        Some(GValue::Number(n)) => *n as i64,
        Some(v) => match text(v).trim().to_lowercase().as_str() {
            "family" | "họ" | "ho" => 1,
            "middle" | "đệm" | "dem" | "tên đệm" | "ten dem" | "lót" => 2,
            "given" | "tên" | "ten" => 3,
            _ => return Err(GError::Value),
        },
    };
    match part {
        1 => Ok(GValue::text(split.family)),
        2 => Ok(GValue::text(split.middle)),
        3 => Ok(GValue::text(split.given)),
        _ => Err(GError::Value),
    }
}

fn ymd(serial_number: f64, system: DateSystem) -> Result<(i64, i64, i64), GError> {
    use chrono::Datelike;
    let date =
        serial::date_from_serial(serial_number.floor() as i64, system).map_err(|_| GError::Num)?;
    match date {
        SerialDate::Date(d) => Ok((
            i64::from(d.day()),
            i64::from(d.month()),
            i64::from(d.year()),
        )),
        _ => Err(GError::Num),
    }
}

/// `VN.LUNAR(date, [part])` -- part is day (1), month (2), year (3) or leap (4); the written
/// lunar date when omitted.
fn vn_lunar(args: &[GValue], system: DateSystem) -> Result<GValue, GError> {
    let (d, m, y) = ymd(number(args.first().ok_or(GError::Value)?)?, system)?;
    let date = lunar::solar_to_lunar(d, m, y).map_err(|_| GError::Num)?;
    let part = match arg(args, 1) {
        None => 0,
        Some(GValue::Number(n)) => *n as i64,
        Some(v) => match text(v).trim().to_lowercase().as_str() {
            "day" | "ngày" | "ngay" => 1,
            "month" | "tháng" | "thang" => 2,
            "year" | "năm" | "nam" => 3,
            "leap" | "nhuận" | "nhuan" => 4,
            _ => return Err(GError::Value),
        },
    };
    match part {
        0 => Ok(GValue::text(lunar::written(date))),
        1 => Ok(GValue::Number(date.day as f64)),
        2 => Ok(GValue::Number(date.month as f64)),
        3 => Ok(GValue::Number(date.year as f64)),
        4 => Ok(GValue::Bool(date.leap)),
        _ => Err(GError::Value),
    }
}

/// `VN.SOLAR(day, month, year, [leap])` -- the calendar date serial of a lunar date.
fn vn_solar(args: &[GValue], system: DateSystem) -> Result<GValue, GError> {
    let whole = |i: usize| -> Result<i64, GError> {
        let n = number(args.get(i).ok_or(GError::Value)?)?;
        if n.fract() != 0.0 {
            Err(GError::Num)
        } else {
            Ok(n as i64)
        }
    };
    let date = lunar::LunarDate {
        day: whole(0)?,
        month: whole(1)?,
        year: whole(2)?,
        leap: truth(arg(args, 3))?,
    };
    let (d, m, y) = lunar::lunar_to_solar(date).map_err(|_| GError::Num)?;
    let naive = chrono::NaiveDate::from_ymd_opt(
        i32::try_from(y).map_err(|_| GError::Num)?,
        u32::try_from(m).map_err(|_| GError::Num)?,
        u32::try_from(d).map_err(|_| GError::Num)?,
    )
    .ok_or(GError::Num)?;
    let serial_number = serial::serial_from_date(naive, system).map_err(|_| GError::Num)?;
    Ok(GValue::Number(serial_number as f64))
}
