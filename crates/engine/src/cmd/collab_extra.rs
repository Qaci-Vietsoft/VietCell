//! Collaboration & extra commands:
//! - Analyze Data (`home.analyzeData`)
//! - Forecast Sheet (`analysis.forecastSheet`)
//! - Translate (`review.translate`)
//! - Import CSV with encoding selection (`file.importCsv`)
//! - Spreadsheet settings Locale / Time zone (`workbook.settings`)
//! - Version history (`history.versionSave`, `history.versionList`)
//! - Share / Co-edit lock range (`collab.share`, `collab.lockRange`)

use super::*;
use crate::cmd::charts::{load_json_name, store_json_name};
use crate::cmd::outcome::Warning;
use crate::locale;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    typed_input::EntryConventions,
    value::Value,
};
use vietcell_i18n::t;
use vietcell_io::text::{self as io_text, Encoding, TextOptions};
use vietcell_model::{
    Workbook,
    cells::{Cell, CellContent},
    sheet::Sheet,
};

const SETTINGS_NAME: &str = "_vc_settings";
const VERSIONS_NAME: &str = "_vc_versions";
const SHARING_NAME: &str = "_vc_sharing";
const LOCKS_NAME: &str = "_vc_locks";
const MAX_VERSIONS: usize = 50;
const MAX_CSV_BYTES: u64 = 50 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct WorkbookSettingsRecord {
    locale: String,
    timezone: String,
    recalculation: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct VersionEntry {
    id: u64,
    label: String,
    author: String,
    sheet_count: usize,
    cell_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct ShareEntry {
    user: String,
    role: String,
    link_access: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct RangeLockEntry {
    sheet: String,
    range: String,
    owner: String,
    reason: String,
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

fn parse_range_on_sheet(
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

fn collect_numbers(sheet: &Sheet, range: RangeAddr) -> Vec<f64> {
    let range = sheet.cells.within_used(range);
    let mut out = Vec::new();
    for r in range.top_row()..=range.bottom_row() {
        for c in range.left_column()..=range.right_column() {
            if let Ok(addr) = CellAddr::new(r, c)
                && let Value::Number(n) = sheet.cells.get(addr).cached_value()
                && n.is_finite()
            {
                out.push(*n);
            }
        }
    }
    out
}

fn set_cell_value(sheet: &mut Sheet, row: u32, col: u32, val: Value) -> Result<(), Outcome> {
    let addr = CellAddr::new(row, col).map_err(|e| Outcome::failed(e.to_string()))?;
    let cell = Cell {
        content: CellContent::Value(val),
        ..Cell::default()
    };
    sheet
        .cells
        .set(addr, cell)
        .map_err(|e| Outcome::failed(e.to_string()))?;
    Ok(())
}

/// A numeric column's simple descriptive stats, gathered in one pass for the Analyze Data
/// heuristic. Not the Descriptive Statistics tool (`analysis.describe`): this is a lighter,
/// always-on summary meant to read at a glance, not a statistics-package report.
struct ColumnStats {
    header: String,
    count: usize,
    sum: f64,
    min: f64,
    max: f64,
}

/// `home.analyzeData`: a fixed-rule heuristic over a data range's column shapes, in the spirit
/// of Google Sheets' Explore panel and Excel's Analyze Data, without calling out to an AI
/// provider. It scans which columns are numeric and which are text, summarises the numeric
/// ones, and suggests one chart shape and one PivotTable shape -- the same column-scan this
/// module's `pivot_recommend` already does, reused here with a chart suggestion added.
fn analyze_data(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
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

    let (sheet_name, range) = match parse_range_on_sheet(book, &selection.sheet, &raw_source) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_named(&sheet_name) else {
        return Outcome::failed("Không tìm thấy trang tính được chỉ định");
    };
    let range = sheet.cells.within_used(range);
    if range.row_count() < 2 {
        return Outcome::DoneWithWarnings {
            warnings: vec![Warning::plain(
                "Vùng dữ liệu cần ít nhất một hàng tiêu đề và một hàng dữ liệu",
            )],
        };
    }

    let header_row = range.top_row();
    let mut headers = Vec::new();
    for col in range.left_column()..=range.right_column() {
        let Ok(addr) = CellAddr::new(header_row, col) else {
            continue;
        };
        let text = match sheet.cells.get(addr).cached_value() {
            Value::Text(s) => s.to_string(),
            Value::Number(n) => format!("{n}"),
            _ => String::new(),
        };
        headers.push(if text.trim().is_empty() {
            format!("Cột {}", col - range.left_column() + 1)
        } else {
            text
        });
    }

    let mut numeric_cols: Vec<ColumnStats> = Vec::new();
    let mut text_cols: Vec<String> = Vec::new();
    let data_start = header_row.saturating_add(1);
    for (idx, header) in headers.iter().enumerate() {
        let col = range.left_column().saturating_add(idx as u32);
        let mut count = 0usize;
        let mut sum = 0.0;
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        let mut has_text = false;
        for row in data_start..=range.bottom_row() {
            let Ok(addr) = CellAddr::new(row, col) else {
                continue;
            };
            match sheet.cells.get(addr).cached_value() {
                Value::Number(n) if n.is_finite() => {
                    count += 1;
                    sum += n;
                    min = min.min(*n);
                    max = max.max(*n);
                }
                Value::Text(_) => has_text = true,
                _ => {}
            }
        }
        if count > 0 {
            numeric_cols.push(ColumnStats {
                header: header.clone(),
                count,
                sum,
                min,
                max,
            });
        } else if has_text {
            text_cols.push(header.clone());
        }
    }

    let Some(first_numeric) = numeric_cols.first() else {
        return Outcome::DoneWithWarnings {
            warnings: vec![Warning::plain("Không có cột số để phân tích")],
        };
    };

    let stats_text = numeric_cols
        .iter()
        .map(|c| {
            let avg = c.sum / (c.count as f64);
            format!(
                "{}: Tổng {}, TB {:.2}, Nhỏ nhất {}, Lớn nhất {}",
                c.header, c.sum, avg, c.min, c.max
            )
        })
        .collect::<Vec<_>>()
        .join(" · ");

    let chart_suggestion = if let (Some(first_text), 1) = (text_cols.first(), numeric_cols.len()) {
        format!("Biểu đồ cột ({} theo {})", first_numeric.header, first_text)
    } else if numeric_cols.len() >= 2 {
        format!(
            "Biểu đồ đường so sánh ({})",
            numeric_cols
                .iter()
                .map(|c| c.header.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )
    } else {
        format!("Biểu đồ cột ({})", first_numeric.header)
    };

    let pivot_suggestion = if let Some(row_col) = text_cols.first() {
        format!("Hàng = {}, Giá trị = {}:sum", row_col, first_numeric.header)
    } else {
        format!("Giá trị = {}:sum", first_numeric.header)
    };

    Outcome::DoneWithText {
        text: format!(
            "Thống kê: {stats_text}. Gợi ý biểu đồ: {chart_suggestion}. Gợi ý PivotTable: {pivot_suggestion}."
        ),
        warnings: Vec::new(),
    }
}

fn forecast_sheet(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let raw_values = match p.text("values") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let raw_timeline = p
        .text("timeline")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let periods_f = p.number("periods").map(|v| v.value()).unwrap_or(6.0);
    let confidence = p.number("confidence").map(|v| v.value()).unwrap_or(0.95);
    let season_f = p.number("seasonLength").map(|v| v.value()).unwrap_or(0.0);
    let target_name = p
        .text("sheet")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_else(|_| "Dự báo".to_owned());

    if !periods_f.is_finite() || periods_f < 1.0 || periods_f > 1000.0 {
        return Outcome::failed("Số kỳ dự báo phải từ 1 đến 1000");
    }
    if !confidence.is_finite() || confidence <= 0.0 || confidence >= 1.0 {
        return Outcome::failed("Độ tin cậy phải nằm trong khoảng (0, 1)");
    }
    if !season_f.is_finite() || season_f < 0.0 || season_f > 366.0 {
        return Outcome::failed("Chu kỳ mùa vụ phải từ 0 đến 366");
    }
    let periods = periods_f.round() as usize;
    // 0 means "no seasonality"; 1 would be a cycle of one point, which is the same as none.
    let season_length = season_f.round() as usize;
    let season_length = if season_length <= 1 { 0 } else { season_length };

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let (val_sheet_name, val_range) =
        match parse_range_on_sheet(book, &selection.sheet, &raw_values) {
            Ok(v) => v,
            Err(o) => return o,
        };
    let Some(val_sheet) = book.sheet_named(&val_sheet_name) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let ys = collect_numbers(val_sheet, val_range);
    if ys.len() < 2 {
        return Outcome::failed("Cần ít nhất 2 giá trị số để tạo bảng dự báo");
    }
    if season_length >= 2 && ys.len() < season_length.saturating_mul(2) {
        return Outcome::failed_with(
            "Chu kỳ mùa vụ {season} cần ít nhất {needed} giá trị; vùng này có {have}",
            [
                ("season", season_length.to_string()),
                ("needed", (season_length * 2).to_string()),
                ("have", ys.len().to_string()),
            ],
        );
    }

    let xs: Vec<f64> = if raw_timeline.trim().is_empty() {
        (1..=ys.len()).map(|i| i as f64).collect()
    } else {
        let (tl_sheet_name, tl_range) =
            match parse_range_on_sheet(book, &selection.sheet, &raw_timeline) {
                Ok(v) => v,
                Err(o) => return o,
            };
        let Some(tl_sheet) = book.sheet_named(&tl_sheet_name) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        let parsed = collect_numbers(tl_sheet, tl_range);
        if parsed.len() != ys.len() {
            return Outcome::failed("Vùng thời gian và vùng giá trị phải có cùng số phần tử");
        }
        parsed
    };

    let n = ys.len() as f64;
    let x_mean = xs.iter().sum::<f64>() / n;
    let y_mean = ys.iter().sum::<f64>() / n;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        let dx = x - x_mean;
        sxx += dx * dx;
        sxy += dx * (y - y_mean);
    }
    let slope = if sxx.abs() < f64::EPSILON {
        0.0
    } else {
        sxy / sxx
    };
    let intercept = y_mean - slope * x_mean;

    // Additive seasonal indices: average the detrended residual at each phase of the cycle,
    // then centre them around zero so the seasonal component never shifts the trend itself.
    let seasonal: Vec<f64> = if season_length >= 2 {
        let mut phases = vec![(0.0f64, 0usize); season_length];
        for (i, (&x, &y)) in xs.iter().zip(ys.iter()).enumerate() {
            if let Some((sum, count)) = phases.get_mut(i % season_length) {
                *sum += y - (intercept + slope * x);
                *count += 1;
            }
        }
        let mut idx: Vec<f64> = phases
            .iter()
            .map(|&(s, c)| if c > 0 { s / (c as f64) } else { 0.0 })
            .collect();
        let mean_idx = idx.iter().sum::<f64>() / (season_length as f64);
        for v in &mut idx {
            *v -= mean_idx;
        }
        idx
    } else {
        Vec::new()
    };
    let seasonal_at = |phase_index: usize| -> f64 {
        if seasonal.is_empty() {
            0.0
        } else {
            seasonal
                .get(phase_index % seasonal.len())
                .copied()
                .unwrap_or(0.0)
        }
    };

    let mut sse = 0.0;
    for (i, (&x, &y)) in xs.iter().zip(ys.iter()).enumerate() {
        let pred = intercept + slope * x + seasonal_at(i);
        let err = y - pred;
        sse += err * err;
    }
    let se = if ys.len() > 2 {
        (sse / ((ys.len() - 2) as f64)).sqrt()
    } else {
        0.0
    };
    let z = if confidence >= 0.99 {
        2.576
    } else if confidence >= 0.95 {
        1.96
    } else if confidence >= 0.90 {
        1.645
    } else {
        1.282
    };

    let step = if xs.len() >= 2 {
        let last = xs.last().copied().unwrap_or(n);
        let prev = xs
            .get(xs.len().saturating_sub(2))
            .copied()
            .unwrap_or(last - 1.0);
        let diff = last - prev;
        if diff.abs() < f64::EPSILON { 1.0 } else { diff }
    } else {
        1.0
    };

    let sheet_name = if target_name.is_empty() {
        "Dự báo".to_owned()
    } else {
        target_name
    };
    // Writing the forecast table into the sheet that holds the values would overwrite the
    // source data the forecast was computed from.
    if sheet_name == val_sheet_name {
        return Outcome::failed(
            "Trang dự báo phải khác trang chứa dữ liệu gốc; hãy đặt tên trang khác",
        );
    }
    let target_id = if let Some(existing) = book.sheet_named(&sheet_name) {
        existing.id()
    } else {
        match book.add_sheet(&sheet_name) {
            Ok(id) => id,
            Err(e) => return Outcome::failed(e.to_string()),
        }
    };
    let Some(out_sheet) = book.sheet_mut(target_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    let headers = [
        "Thời gian",
        "Giá trị gốc",
        "Dự báo",
        "Giới hạn dưới",
        "Giới hạn trên",
    ];
    for (idx, h) in headers.iter().enumerate() {
        if let Err(o) = set_cell_value(out_sheet, 1, (idx + 1) as u32, Value::text(*h)) {
            return o;
        }
    }

    for (i, (&x, &y)) in xs.iter().zip(ys.iter()).enumerate() {
        let row = (i + 2) as u32;
        if let Err(o) = set_cell_value(out_sheet, row, 1, Value::Number(x)) {
            return o;
        }
        if let Err(o) = set_cell_value(out_sheet, row, 2, Value::Number(y)) {
            return o;
        }
    }

    let last_x = xs.last().copied().unwrap_or(n);
    let last_y = ys.last().copied().unwrap_or(y_mean);
    let base_row = (ys.len() + 1) as u32;
    let _ = set_cell_value(out_sheet, base_row, 3, Value::Number(last_y));
    let _ = set_cell_value(out_sheet, base_row, 4, Value::Number(last_y));
    let _ = set_cell_value(out_sheet, base_row, 5, Value::Number(last_y));

    for k in 1..=periods {
        let x_next = last_x + (k as f64) * step;
        let y_hat = intercept + slope * x_next + seasonal_at(ys.len() - 1 + k);
        let leverage = if sxx.abs() < f64::EPSILON {
            1.0 + 1.0 / n
        } else {
            1.0 + 1.0 / n + ((x_next - x_mean).powi(2)) / sxx
        };
        let margin = z * se * leverage.sqrt();
        let row = (ys.len() + 1 + k) as u32;
        if let Err(o) = set_cell_value(out_sheet, row, 1, Value::Number(x_next)) {
            return o;
        }
        if let Err(o) = set_cell_value(out_sheet, row, 3, Value::Number(y_hat)) {
            return o;
        }
        if let Err(o) = set_cell_value(out_sheet, row, 4, Value::Number(y_hat - margin)) {
            return o;
        }
        if let Err(o) = set_cell_value(out_sheet, row, 5, Value::Number(y_hat + margin)) {
            return o;
        }
    }

    Outcome::Done
}

fn translate_phrase(input: &str, to_lang: &str) -> String {
    const VI_EN: &[(&str, &str)] = &[
        ("doanh thu", "Revenue"),
        ("chi phí", "Expense"),
        ("lợi nhuận", "Profit"),
        ("tổng cộng", "Total"),
        ("sản phẩm", "Product"),
        ("số lượng", "Quantity"),
        ("khách hàng", "Customer"),
        ("tháng", "Month"),
        ("năm", "Year"),
        ("ngày", "Date"),
        ("khu vực", "Region"),
        ("báo cáo", "Report"),
        ("dữ liệu", "Data"),
        ("dự báo", "Forecast"),
        ("ghi chú", "Note"),
        ("trang tính", "Worksheet"),
        ("sổ tính", "Workbook"),
        ("biểu đồ", "Chart"),
        ("bảng", "Table"),
    ];
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower = trimmed.to_lowercase();
    let target_en = !to_lang.eq_ignore_ascii_case("vi");
    for &(vi, en) in VI_EN {
        if target_en && lower == vi {
            return en.to_owned();
        }
        if !target_en && lower == en.to_lowercase() {
            return vi.to_owned();
        }
    }
    let words: Vec<String> = trimmed
        .split_whitespace()
        .map(|w| {
            let wl = w.to_lowercase();
            for &(vi, en) in VI_EN {
                if target_en && wl == vi {
                    return en.to_owned();
                }
                if !target_en && wl == en.to_lowercase() {
                    return vi.to_owned();
                }
            }
            w.to_owned()
        })
        .collect();
    words.join(" ")
}

fn translate_cmd(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let text_arg = p
        .text("text")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let range_arg = p
        .text("range")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let to_lang = p
        .text("to")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_else(|_| "en".to_owned());
    let dest_arg = p
        .text("destination")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();

    if text_arg.trim().is_empty() && range_arg.trim().is_empty() {
        return Outcome::failed("Cần nhập văn bản hoặc vùng dữ liệu để dịch");
    }

    if !text_arg.trim().is_empty() {
        let translated = translate_phrase(&text_arg, &to_lang);
        if !dest_arg.is_empty() {
            let dest_cell = match dest_arg.parse::<CellAddr>() {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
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
            let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            let Some(sheet) = book.sheet_mut(sheet_id) else {
                return Outcome::failed(t!("No worksheet is available"));
            };
            if let Err(o) = set_cell_value(
                sheet,
                dest_cell.row(),
                dest_cell.column(),
                Value::text(&translated),
            ) {
                return o;
            }
        }
        return Outcome::DoneWithText {
            text: translated,
            warnings: Vec::new(),
        };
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
    let (sheet_name, range) = match parse_range_on_sheet(book, &selection.sheet, &range_arg) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Some(src_sheet) = book.sheet_named(&sheet_name) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let range = src_sheet.cells.within_used(range);

    let mut translated_lines = Vec::new();
    let mut grid: Vec<(u32, u32, String)> = Vec::new();
    for r in range.top_row()..=range.bottom_row() {
        let mut row_items = Vec::new();
        for c in range.left_column()..=range.right_column() {
            if let Ok(addr) = CellAddr::new(r, c)
                && let Value::Text(s) = src_sheet.cells.get(addr).cached_value()
            {
                let tr = translate_phrase(s, &to_lang);
                row_items.push(tr.clone());
                grid.push((r - range.top_row(), c - range.left_column(), tr));
            }
        }
        if !row_items.is_empty() {
            translated_lines.push(row_items.join("\t"));
        }
    }

    if !dest_arg.is_empty() {
        let dest_cell = match dest_arg.parse::<CellAddr>() {
            Ok(c) => c,
            Err(e) => return Outcome::failed(e.to_string()),
        };
        let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        let Some(dst_sheet) = book.sheet_mut(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        for (dr, dc, txt) in grid {
            if let Err(o) = set_cell_value(
                dst_sheet,
                dest_cell.row().saturating_add(dr),
                dest_cell.column().saturating_add(dc),
                Value::text(&txt),
            ) {
                return o;
            }
        }
    }

    Outcome::DoneWithText {
        text: translated_lines.join("\n"),
        warnings: Vec::new(),
    }
}

fn parse_encoding(raw: &str) -> Result<Encoding, Outcome> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "auto" => Ok(Encoding::Auto),
        "utf-8" | "utf8" | "utf-8-bom" => Ok(Encoding::Utf8),
        "utf-16le" | "utf16le" => Ok(Encoding::Utf16Le),
        "utf-16be" | "utf16be" => Ok(Encoding::Utf16Be),
        "windows-1258" | "cp1258" | "1258" => Ok(Encoding::Windows1258),
        "tcvn3" | "abc" => Ok(Encoding::Tcvn3),
        "vni" => Ok(Encoding::Vni),
        _ => Err(Outcome::failed("Bảng mã ký tự CSV không được hỗ trợ")),
    }
}

fn import_csv(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let path = match p.text("path") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let enc_raw = p.text("encoding").map(|v| v.value()).unwrap_or("auto");
    let encoding = match parse_encoding(enc_raw) {
        Ok(e) => e,
        Err(o) => return o,
    };
    let delim_raw = p.text("delimiter").map(|v| v.value()).unwrap_or("");
    let delimiter = match delim_raw.trim() {
        "" => None,
        "," => Some(b','),
        ";" => Some(b';'),
        "\\t" | "\t" | "tab" => Some(b'\t'),
        "|" => Some(b'|'),
        other if other.len() == 1 => other.as_bytes().first().copied(),
        _ => return Outcome::failed("Ký tự phân cách CSV không hợp lệ"),
    };
    let target_sheet_name = p
        .text("sheet")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();

    let meta = match std::fs::metadata(&path) {
        Ok(m) => m,
        Err(_) => return Outcome::failed("Không thể mở tệp CSV"),
    };
    if meta.len() > MAX_CSV_BYTES {
        return Outcome::failed("Tệp CSV vượt quá giới hạn kích thước cho phép");
    }
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(_) => return Outcome::failed("Không thể đọc tệp CSV"),
    };

    let options = TextOptions {
        encoding,
        delimiter,
        all_text: false,
        text_columns: Vec::new(),
        column_types: BTreeMap::new(),
        conventions: EntryConventions::VIETNAMESE,
    };
    let imported = match io_text::read_with_details(&bytes, &options) {
        Ok(res) => res,
        Err(e) => return Outcome::failed(e.to_string()),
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

    let sheet_id = if target_sheet_name.is_empty() {
        let Some(id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        id
    } else if let Some(existing) = book.sheet_named(&target_sheet_name) {
        existing.id()
    } else {
        match book.add_sheet(&target_sheet_name) {
            Ok(id) => id,
            Err(e) => return Outcome::failed(e.to_string()),
        }
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    if let Some(file_sheet) = imported.read.workbook.sheets.first() {
        for file_cell in file_sheet.cells.iter() {
            let cell = Cell {
                content: CellContent::Value(file_cell.value.clone()),
                ..Cell::default()
            };
            if let Err(e) = sheet.cells.set(file_cell.address, cell) {
                return Outcome::failed(e.to_string());
            }
        }
    }

    Outcome::DoneWithText {
        text: format!(
            "Đã nhập CSV ({}) gồm {} dòng, {} cột",
            imported.encoding.label(),
            imported.source_rows,
            imported.source_columns
        ),
        warnings: Vec::new(),
    }
}

fn workbook_settings(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let locale_arg = p
        .text("locale")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    let tz_arg = p
        .text("timezone")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    let recalc_arg = p
        .text("recalculation")
        .map(|v| v.value().trim().to_ascii_lowercase())
        .unwrap_or_default();

    if supplied(p, "locale") && !locale_arg.is_empty() {
        if locale::definition(&locale_arg).is_none() {
            return Outcome::failed_with(
                t!("VietCell has no definition for the locale {locale}"),
                [("locale", locale_arg)],
            );
        }
        let sel = match locale::select(Some(&locale_arg), None) {
            Ok(s) => s,
            Err(e) => return Outcome::failed(e.to_string()),
        };
        if let Err(e) = w.command_set_locale(sel) {
            return Outcome::failed(e);
        }
    }

    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let mut records: Vec<WorkbookSettingsRecord> = load_json_name(book, SETTINGS_NAME);
    let mut current = records.pop().unwrap_or(WorkbookSettingsRecord {
        locale: "vi-VN".to_owned(),
        timezone: "Asia/Ho_Chi_Minh".to_owned(),
        recalculation: if book.manual_calculation {
            "manual".to_owned()
        } else {
            "auto".to_owned()
        },
    });

    if supplied(p, "locale") && !locale_arg.is_empty() {
        current.locale = locale_arg;
    }
    if supplied(p, "timezone") {
        if tz_arg.is_empty() {
            return Outcome::failed("Múi giờ không được để trống");
        }
        current.timezone = tz_arg;
    }
    if supplied(p, "recalculation") && !recalc_arg.is_empty() {
        match recalc_arg.as_str() {
            "auto" => {
                book.manual_calculation = false;
                current.recalculation = "auto".to_owned();
            }
            "manual" => {
                book.manual_calculation = true;
                current.recalculation = "manual".to_owned();
            }
            _ => return Outcome::failed("Chế độ tính toán lại không hợp lệ"),
        }
    }

    records.push(current.clone());
    if let Err(o) = store_json_name(book, SETTINGS_NAME, &records) {
        return o;
    }
    Outcome::DoneWithContext {
        message: t!("Locale: {locale}. Time zone: {timezone}. Recalculation: {recalculation}."),
        arguments: vec![
            ("locale", current.locale),
            ("timezone", current.timezone),
            ("recalculation", current.recalculation),
        ],
        warnings: Vec::new(),
    }
}

/// Workbook snapshots taken by Save version, kept for this session: document, version, book.
/// They are not written into the file, so a version saved before the file was reopened can
/// be listed but not restored.
#[allow(clippy::type_complexity)]
static VERSION_SNAPSHOTS: std::sync::Mutex<Vec<(u64, u64, std::sync::Arc<Workbook>)>> =
    std::sync::Mutex::new(Vec::new());

/// The hidden name holding the workbook's history key, which names its folder of snapshots.
const VERSION_KEY_NAME: &str = "_vc_vkey";

/// Where a workbook's version snapshots are kept between sessions.
fn version_dir(key: &str) -> Option<std::path::PathBuf> {
    let base = std::env::var_os(if cfg!(windows) {
        "LOCALAPPDATA"
    } else {
        "HOME"
    })
    .filter(|v| !v.is_empty())
    .map(std::path::PathBuf::from)?;
    let safe: String = key.chars().filter(char::is_ascii_alphanumeric).collect();
    (!safe.is_empty()).then(|| base.join("VietCell").join("versions").join(safe))
}

fn version_key(book: &Workbook) -> Option<String> {
    book.names
        .iter()
        .find(|n| n.scope.is_none() && n.name.eq_ignore_ascii_case(VERSION_KEY_NAME))
        .map(|n| n.formula.trim_matches('"').to_owned())
}

fn snapshot_file(book: &Workbook, id: u64) -> Option<std::path::PathBuf> {
    version_dir(&version_key(book)?).map(|d| d.join(format!("{id}.xlsx")))
}

/// The versions saved in a workbook, newest last: number, label, author, and whether this
/// session still holds its snapshot (so it can be restored).
pub fn version_entries(book: &Workbook, document: Option<u64>) -> Vec<(u64, String, String, bool)> {
    let held: Vec<u64> = VERSION_SNAPSHOTS.lock().map_or_else(
        |_| Vec::new(),
        |all| {
            all.iter()
                .filter(|(doc, _, _)| Some(*doc) == document)
                .map(|(_, id, _)| *id)
                .collect()
        },
    );
    load_json_name::<VersionEntry>(book, VERSIONS_NAME)
        .into_iter()
        .map(|v| {
            let kept =
                held.contains(&v.id) || snapshot_file(book, v.id).is_some_and(|p| p.is_file());
            (v.id, v.label, v.author, kept)
        })
        .collect()
}

fn version_restore(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let id = p.number("id").map(|n| n.value()).unwrap_or(0.0);
    if !(id >= 1.0 && id.fract() == 0.0) {
        return Outcome::failed("Hãy chọn số phiên bản cần khôi phục");
    }
    let id = id as u64;
    let Some(doc) = w.document_id().map(|d| d.0) else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let snapshot = VERSION_SNAPSHOTS.lock().ok().and_then(|all| {
        all.iter()
            .find(|(d, v, _)| *d == doc && *v == id)
            .map(|(_, _, book)| std::sync::Arc::clone(book))
    });
    // A version saved in an earlier session is read back from its file.
    let snapshot = snapshot.or_else(|| {
        let book = w.content()?.as_any().downcast_ref::<Workbook>()?;
        let bytes = std::fs::read(snapshot_file(book, id)?).ok()?;
        crate::cmd::file::book_from_xlsx(&bytes)
            .ok()
            .map(std::sync::Arc::new)
    });
    let Some(snapshot) = snapshot else {
        let listed = w
            .content()
            .and_then(|c| c.as_any().downcast_ref::<Workbook>())
            .is_some_and(|b| {
                load_json_name::<VersionEntry>(b, VERSIONS_NAME)
                    .iter()
                    .any(|v| v.id == id)
            });
        if !listed {
            return Outcome::failed(format!("Không có phiên bản #{id} trong lịch sử"));
        }
        return Outcome::failed(format!(
            "Không khôi phục được phiên bản #{id}: phiên bản này được lưu trong một phiên làm việc trước, chỉ còn tên trong lịch sử"
        ));
    };
    let selection = w.selection().cloned();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    // The history itself is kept as it is now, so later versions stay listed and the user
    // can go forward again.
    let versions: Vec<VersionEntry> = load_json_name(book, VERSIONS_NAME);
    let label = versions
        .iter()
        .find(|v| v.id == id)
        .map_or_else(|| format!("#{id}"), |v| v.label.clone());
    *book = (*snapshot).clone();
    if let Err(o) = store_json_name(book, VERSIONS_NAME, &versions) {
        return o;
    }
    let sheet_kept = selection
        .as_ref()
        .is_some_and(|s| book.sheet_named(&s.sheet).is_some());
    if !sheet_kept
        && let Some(first) = book.sheets().first().map(|s| s.name().to_owned())
        && let Ok(a1) = CellAddr::new(1, 1)
    {
        let _ = w.command_set_selection(crate::session::Selection::new(first, a1));
    }
    Outcome::done_with_text(
        format!(
            "Đã khôi phục phiên bản “{label}”. Bấm Hoàn tác (Ctrl+Z) để quay lại trạng thái trước."
        ),
        Vec::new(),
    )
}

fn version_save(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let label = p
        .text("label")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    let author = p
        .text("author")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    let system = w.date_system().unwrap_or_default();
    let document = w.document_id().map(|d| d.0);

    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let sheet_count = book.sheets().len();
    let cell_count: usize = book.sheets().iter().map(|s| s.cells.iter().count()).sum();
    let mut versions: Vec<VersionEntry> = load_json_name(book, VERSIONS_NAME);
    let next_id = versions
        .iter()
        .map(|v| v.id)
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    versions.push(VersionEntry {
        id: next_id,
        label: if label.is_empty() {
            format!("Phiên bản {next_id}")
        } else {
            label
        },
        author: if author.is_empty() {
            "Người dùng".to_owned()
        } else {
            author
        },
        sheet_count,
        cell_count,
    });
    if versions.len() > MAX_VERSIONS {
        let drain_count = versions.len().saturating_sub(MAX_VERSIONS);
        versions.drain(0..drain_count);
    }
    if let Err(o) = store_json_name(book, VERSIONS_NAME, &versions) {
        return o;
    }
    // The snapshot also goes to disk under the workbook's history key, so it can be restored
    // after the file is closed and opened again.
    if version_key(book).is_none() {
        let key = format!(
            "{:x}{:x}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos()),
            document.unwrap_or(0)
        );
        book.names
            .retain(|n| !n.name.eq_ignore_ascii_case(VERSION_KEY_NAME));
        book.names.push(vietcell_model::workbook::DefinedName {
            name: VERSION_KEY_NAME.to_owned(),
            scope: None,
            formula: format!("\"{key}\""),
            comment: String::new(),
            hidden: true,
        });
    }
    if let Some(path) = snapshot_file(book, next_id)
        && let Some(dir) = path.parent()
        && std::fs::create_dir_all(dir).is_ok()
        && let Ok(bytes) = crate::cmd::file::book_to_xlsx(book, system)
    {
        let _ = std::fs::write(&path, bytes);
    }
    let snapshot = std::sync::Arc::new(book.clone());
    if let Some(doc) = document
        && let Ok(mut all) = VERSION_SNAPSHOTS.lock()
    {
        all.push((doc, next_id, snapshot));
        let mine = all.iter().filter(|(d, _, _)| *d == doc).count();
        if mine > MAX_VERSIONS
            && let Some(oldest) = all.iter().position(|(d, _, _)| *d == doc)
        {
            all.remove(oldest);
        }
    }
    Outcome::Done
}

fn version_list(w: &mut dyn Workspace, _p: &ValidatedParams) -> Outcome {
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let versions: Vec<VersionEntry> = load_json_name(book, VERSIONS_NAME);
    if versions.is_empty() {
        return Outcome::DoneWithText {
            text: "Chưa có phiên bản nào được lưu".to_owned(),
            warnings: Vec::new(),
        };
    }
    let lines: Vec<String> = versions
        .iter()
        .map(|v| {
            format!(
                "#{} {} ({}) - {} trang, {} ô",
                v.id, v.label, v.author, v.sheet_count, v.cell_count
            )
        })
        .collect();
    Outcome::DoneWithText {
        text: lines.join("\n"),
        warnings: Vec::new(),
    }
}

fn collab_share(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let user = p
        .text("user")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    let role = p
        .choice("role")
        .map(|v| v.value().to_owned())
        .unwrap_or_else(|_| "viewer".to_owned());
    let link_access = p
        .choice("linkAccess")
        .map(|v| v.value().to_owned())
        .unwrap_or_else(|_| "restricted".to_owned());

    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let mut shares: Vec<ShareEntry> = load_json_name(book, SHARING_NAME);
    if user.is_empty() {
        shares.push(ShareEntry {
            user: "*".to_owned(),
            role,
            link_access,
        });
    } else if let Some(existing) = shares
        .iter_mut()
        .find(|s| s.user.eq_ignore_ascii_case(&user))
    {
        existing.role = role;
        existing.link_access = link_access;
    } else {
        shares.push(ShareEntry {
            user,
            role,
            link_access,
        });
    }
    if let Err(o) = store_json_name(book, SHARING_NAME, &shares) {
        return o;
    }
    Outcome::Done
}

fn collab_lock_range(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let raw_range = match p.text("range") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let owner = p
        .text("owner")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_else(|_| "Người dùng".to_owned());
    let owner = if owner.is_empty() {
        "Người dùng".to_owned()
    } else {
        owner
    };
    let mode = p.choice("mode").map(|v| v.value()).unwrap_or("lock");
    let reason = p
        .text("reason")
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

    let (sheet_name, range) = match parse_range_on_sheet(book, &selection.sheet, &raw_range) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let range_a1 = range.to_a1();
    let mut locks: Vec<RangeLockEntry> = load_json_name(book, LOCKS_NAME);

    if mode == "unlock" {
        let before = locks.len();
        locks.retain(|l| !(l.sheet.eq_ignore_ascii_case(&sheet_name) && l.range == range_a1));
        if locks.len() == before {
            return Outcome::failed("Không tìm thấy vùng khóa để mở khóa");
        }
    } else {
        if let Some(conflict) = locks
            .iter()
            .find(|l| l.sheet.eq_ignore_ascii_case(&sheet_name) && l.range == range_a1)
            && !conflict.owner.eq_ignore_ascii_case(&owner)
        {
            return Outcome::failed("Vùng này đang được khóa bởi người dùng khác");
        }
        locks.retain(|l| !(l.sheet.eq_ignore_ascii_case(&sheet_name) && l.range == range_a1));
        locks.push(RangeLockEntry {
            sheet: sheet_name,
            range: range_a1,
            owner,
            reason,
        });
    }

    if let Err(o) = store_json_name(book, LOCKS_NAME, &locks) {
        return o;
    }
    Outcome::Done
}

const ANALYZE_PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "source",
    ParamKind::Text,
    t!("Source data range"),
)];

const FORECAST_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("values", ParamKind::Text, t!("Values range")),
    ParamSpec::optional("timeline", ParamKind::Text, t!("Timeline range"), ""),
    ParamSpec::optional("periods", ParamKind::Number, t!("Forecast periods"), "6"),
    ParamSpec::optional(
        "confidence",
        ParamKind::Number,
        t!("Confidence level"),
        "0.95",
    ),
    ParamSpec::optional(
        "sheet",
        ParamKind::Text,
        t!("Forecast sheet name"),
        "Dự báo",
    ),
    ParamSpec::optional(
        "seasonLength",
        ParamKind::Number,
        t!("Seasonal cycle length (0 for none)"),
        "0",
    ),
];

const TRANSLATE_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("text", ParamKind::Text, t!("Text to translate"), ""),
    ParamSpec::optional("range", ParamKind::Text, t!("Range to translate"), ""),
    ParamSpec::optional("from", ParamKind::Text, t!("Source language"), "auto"),
    ParamSpec::optional("to", ParamKind::Text, t!("Target language"), "en"),
    ParamSpec::optional("destination", ParamKind::Text, t!("Destination cell"), ""),
];

const IMPORT_CSV_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("path", ParamKind::Text, t!("CSV file path")),
    ParamSpec::choice(
        "encoding",
        t!("Character encoding"),
        &[
            "auto",
            "utf-8",
            "utf-16le",
            "utf-16be",
            "windows-1258",
            "tcvn3",
            "vni",
        ],
        Some("auto"),
    ),
    ParamSpec::optional("delimiter", ParamKind::Text, t!("Delimiter"), ""),
    ParamSpec::optional("sheet", ParamKind::Text, t!("Target sheet name"), ""),
];

const SETTINGS_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("locale", ParamKind::Text, t!("Locale tag"), ""),
    ParamSpec::optional("timezone", ParamKind::Text, t!("Time zone"), ""),
    ParamSpec::optional(
        "recalculation",
        ParamKind::Text,
        t!("Recalculation mode"),
        "",
    ),
];

const VERSION_SAVE_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("label", ParamKind::Text, t!("Version label"), ""),
    ParamSpec::optional("author", ParamKind::Text, t!("Author"), ""),
];

const VERSION_RESTORE_PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "id",
    ParamKind::Number,
    t!("Version number"),
)];

const SHARE_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("user", ParamKind::Text, t!("User email or name"), ""),
    ParamSpec::choice(
        "role",
        t!("Access role"),
        &["viewer", "commenter", "editor"],
        Some("viewer"),
    ),
    ParamSpec::choice(
        "linkAccess",
        t!("Link access"),
        &["restricted", "anyoneWithLink"],
        Some("restricted"),
    ),
];

const LOCK_RANGE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("range", ParamKind::Text, t!("Range to lock")),
    ParamSpec::optional("owner", ParamKind::Text, t!("Lock owner"), ""),
    ParamSpec::choice("mode", t!("Lock mode"), &["lock", "unlock"], Some("lock")),
    ParamSpec::optional("reason", ParamKind::Text, t!("Lock reason"), ""),
];

/// Register collaboration, forecast, translate, CSV import, settings, and version history commands.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
        Undo,
    );
    let entries: [Entry; 10] = [
        (
            "home.analyzeData",
            t!("Analyze data"),
            ANALYZE_PARAMS,
            analyze_data,
            Undo::ViewOnly,
        ),
        (
            "analysis.forecastSheet",
            t!("Forecast sheet"),
            FORECAST_PARAMS,
            forecast_sheet,
            Undo::Undoable,
        ),
        (
            "review.translate",
            t!("Translate"),
            TRANSLATE_PARAMS,
            translate_cmd,
            Undo::Undoable,
        ),
        (
            "file.importCsv",
            t!("Import CSV"),
            IMPORT_CSV_PARAMS,
            import_csv,
            Undo::Undoable,
        ),
        (
            "workbook.settings",
            t!("Spreadsheet settings"),
            SETTINGS_PARAMS,
            workbook_settings,
            Undo::Undoable,
        ),
        (
            "history.versionSave",
            t!("Save version"),
            VERSION_SAVE_PARAMS,
            version_save,
            Undo::Undoable,
        ),
        (
            "history.versionList",
            t!("Version history"),
            &[],
            version_list,
            Undo::ViewOnly,
        ),
        (
            "history.versionRestore",
            t!("Restore version"),
            VERSION_RESTORE_PARAMS,
            version_restore,
            Undo::Undoable,
        ),
        (
            "collab.share",
            t!("Share workbook"),
            SHARE_PARAMS,
            collab_share,
            Undo::Undoable,
        ),
        (
            "collab.lockRange",
            t!("Lock range"),
            LOCK_RANGE_PARAMS,
            collab_lock_range,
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
