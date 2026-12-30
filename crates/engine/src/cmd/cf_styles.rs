//! Conditional formatting, cell styles, and Format as Table commands
//! (`home.conditionalFormat`, `home.manageRules`, `home.clearRules`,
//! `home.cellStyle`, `home.newCellStyle`, `home.formatAsTable`),
//! adapted from GridCraft (`4e8fe95d`) under MIT.

use super::*;
use std::collections::{BTreeSet, HashMap, HashSet};
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    ord::search_key,
    style::{
        BorderLine, BorderStyle, Borders, Color, Fill, NumFmt, PatternType, Style, Theme, Underline,
    },
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cf::{
        Effect, Rule, RuleKind, Rules,
        kinds::{Compare, Kind, Period, TextMatch},
        visual::{
            Bound, ColorScale, ColorScalePoint, DataBar, IconSet, IconSetKind, IconThreshold,
        },
    },
    sheet::Sheet,
    table::{Table, TableColumn, TableStyle},
};

const MAX_STYLE_CELLS: u64 = 100_000;
const MAX_TABLE_CELLS: u64 = 50_000_000;
const ACCOUNTING_FMT: &str = "_(\"$\"* #,##0.00_);_(\"$\"* \\(#,##0.00\\);_(\"$\"* \"-\"??_);_(@_)";
const COMMA_FMT: &str = "_(* #,##0.00_);_(* \\(#,##0.00\\);_(* \"-\"??_);_(@_)";

const CF_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("kind", ParamKind::Text, t!("Rule kind")),
    ParamSpec::optional("value", ParamKind::Text, t!("Rule value"), ""),
    ParamSpec::optional("formula", ParamKind::Text, t!("Rule formula"), ""),
    ParamSpec::optional("second", ParamKind::Text, t!("Second rule value"), ""),
    ParamSpec::optional("operator", ParamKind::Text, t!("Comparison operator"), ""),
    ParamSpec::optional("stops", ParamKind::Text, t!("Color scale stops"), ""),
    ParamSpec::optional("fill", ParamKind::Text, t!("Fill colour"), ""),
    ParamSpec::optional("fontColor", ParamKind::Text, t!("Font colour"), ""),
    ParamSpec::optional("preset", ParamKind::Text, t!("Style preset"), ""),
    ParamSpec::optional("bold", ParamKind::Logical, t!("Bold"), "false"),
    ParamSpec::optional("italic", ParamKind::Logical, t!("Italic"), "false"),
    ParamSpec::optional("strike", ParamKind::Logical, t!("Strikethrough"), "false"),
    ParamSpec::optional("underline", ParamKind::Text, t!("Underline"), ""),
    ParamSpec::optional(
        "stopIfTrue",
        ParamKind::Logical,
        t!("Stop if true"),
        "false",
    ),
    ParamSpec::optional("range", ParamKind::Text, t!("Target range"), ""),
    ParamSpec::optional("color", ParamKind::Text, t!("Data bar colour"), ""),
    ParamSpec::optional("iconSet", ParamKind::Text, t!("Icon set"), ""),
    ParamSpec::optional("bottom", ParamKind::Logical, t!("Bottom rank"), "false"),
    ParamSpec::optional("percent", ParamKind::Logical, t!("Percent rank"), "false"),
    ParamSpec::optional("below", ParamKind::Logical, t!("Below average"), "false"),
    ParamSpec::optional(
        "inclusive",
        ParamKind::Logical,
        t!("Inclusive average"),
        "false",
    ),
    ParamSpec::optional("period", ParamKind::Text, t!("Date period"), ""),
    ParamSpec::optional(
        "reverse",
        ParamKind::Logical,
        t!("Reverse icon order"),
        "false",
    ),
    ParamSpec::optional(
        "showValue",
        ParamKind::Logical,
        t!("Show cell value"),
        "true",
    ),
];

const MANAGE_RULES_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional(
        "action",
        ParamKind::Text,
        t!("Rule management action"),
        "list",
    ),
    ParamSpec::optional("index", ParamKind::Text, t!("Rule index"), ""),
    ParamSpec::optional("to", ParamKind::Text, t!("Target rule position"), ""),
    ParamSpec::optional("kind", ParamKind::Text, t!("Rule kind"), ""),
    ParamSpec::optional("value", ParamKind::Text, t!("Rule value"), ""),
    ParamSpec::optional("formula", ParamKind::Text, t!("Rule formula"), ""),
    ParamSpec::optional("second", ParamKind::Text, t!("Second rule value"), ""),
    ParamSpec::optional("operator", ParamKind::Text, t!("Comparison operator"), ""),
    ParamSpec::optional("stops", ParamKind::Text, t!("Color scale stops"), ""),
    ParamSpec::optional("fill", ParamKind::Text, t!("Fill colour"), ""),
    ParamSpec::optional("fontColor", ParamKind::Text, t!("Font colour"), ""),
    ParamSpec::optional("preset", ParamKind::Text, t!("Style preset"), ""),
    ParamSpec::optional("bold", ParamKind::Logical, t!("Bold"), "false"),
    ParamSpec::optional("italic", ParamKind::Logical, t!("Italic"), "false"),
    ParamSpec::optional("strike", ParamKind::Logical, t!("Strikethrough"), "false"),
    ParamSpec::optional("underline", ParamKind::Text, t!("Underline"), ""),
    ParamSpec::optional(
        "stopIfTrue",
        ParamKind::Logical,
        t!("Stop if true"),
        "false",
    ),
    ParamSpec::optional("range", ParamKind::Text, t!("Target range"), ""),
    ParamSpec::optional("color", ParamKind::Text, t!("Data bar colour"), ""),
    ParamSpec::optional("iconSet", ParamKind::Text, t!("Icon set"), ""),
    ParamSpec::optional("bottom", ParamKind::Logical, t!("Bottom rank"), "false"),
    ParamSpec::optional("percent", ParamKind::Logical, t!("Percent rank"), "false"),
    ParamSpec::optional("below", ParamKind::Logical, t!("Below average"), "false"),
    ParamSpec::optional(
        "inclusive",
        ParamKind::Logical,
        t!("Inclusive average"),
        "false",
    ),
    ParamSpec::optional("period", ParamKind::Text, t!("Date period"), ""),
    ParamSpec::optional(
        "reverse",
        ParamKind::Logical,
        t!("Reverse icon order"),
        "false",
    ),
    ParamSpec::optional(
        "showValue",
        ParamKind::Logical,
        t!("Show cell value"),
        "true",
    ),
];

const CLEAR_RULES_PARAMS: &[ParamSpec] = &[
    ParamSpec::choice(
        "scope",
        t!("Clear scope"),
        &["selection", "sheet"],
        Some("selection"),
    ),
    ParamSpec::optional("range", ParamKind::Text, t!("Target range"), ""),
];

const CELL_STYLE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("name", ParamKind::Text, t!("Cell style name")),
    ParamSpec::optional("range", ParamKind::Text, t!("Target range"), ""),
];

const NEW_CELL_STYLE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("name", ParamKind::Text, t!("Cell style name")),
    ParamSpec::optional("source", ParamKind::Text, t!("Source cell"), ""),
];

const FORMAT_AS_TABLE_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional(
        "style",
        ParamKind::Text,
        t!("Table style name"),
        "TableStyleMedium2",
    ),
    ParamSpec::optional("range", ParamKind::Text, t!("Table range"), ""),
    ParamSpec::optional(
        "header",
        ParamKind::Logical,
        t!("Table has header row"),
        "true",
    ),
    ParamSpec::optional("name", ParamKind::Text, t!("Table name"), ""),
];

/// Built-in cell style names in gallery display order.
pub const CELL_STYLE_NAMES: &[&str] = &[
    "Normal",
    "Bad",
    "Good",
    "Neutral",
    "Calculation",
    "Check Cell",
    "Explanatory Text",
    "Input",
    "Linked Cell",
    "Note",
    "Output",
    "Warning Text",
    "Heading 1",
    "Heading 2",
    "Heading 3",
    "Heading 4",
    "Title",
    "Total",
    "20% - Accent1",
    "20% - Accent2",
    "20% - Accent3",
    "20% - Accent4",
    "20% - Accent5",
    "20% - Accent6",
    "40% - Accent1",
    "40% - Accent2",
    "40% - Accent3",
    "40% - Accent4",
    "40% - Accent5",
    "40% - Accent6",
    "60% - Accent1",
    "60% - Accent2",
    "60% - Accent3",
    "60% - Accent4",
    "60% - Accent5",
    "60% - Accent6",
    "Accent1",
    "Accent2",
    "Accent3",
    "Accent4",
    "Accent5",
    "Accent6",
    "Comma",
    "Comma [0]",
    "Currency",
    "Currency [0]",
    "Percent",
];

/// Resolve a built-in cell style by its canonical English name.
pub fn builtin_cell_style(name: &str, theme: &Theme) -> Option<Style> {
    let mut s = Style::default();
    let accent = |i: u8, tint: i16| Color::Theme(i, tint);
    match name {
        "Normal" => {}
        "Good" => {
            s.fill = Fill::solid(Color::rgb(0xC6, 0xEF, 0xCE));
            s.font.color = Color::rgb(0x00, 0x61, 0x00);
        }
        "Bad" => {
            s.fill = Fill::solid(Color::rgb(0xFF, 0xC7, 0xCE));
            s.font.color = Color::rgb(0x9C, 0x00, 0x06);
        }
        "Neutral" => {
            s.fill = Fill::solid(Color::rgb(0xFF, 0xEB, 0x9C));
            s.font.color = Color::rgb(0x9C, 0x57, 0x00);
        }
        "Calculation" => {
            s.fill = Fill::solid(Color::rgb(0xF2, 0xF2, 0xF2));
            s.font.color = Color::rgb(0xFA, 0x7D, 0x00);
            s.font.bold = true;
            let l = BorderLine {
                style: BorderStyle::Thin,
                color: Color::rgb(0x7F, 0x7F, 0x7F),
            };
            s.borders = Borders {
                left: l,
                right: l,
                top: l,
                bottom: l,
                ..Default::default()
            };
        }
        "Check Cell" => {
            s.fill = Fill::solid(Color::rgb(0xA5, 0xA5, 0xA5));
            s.font.color = Color::rgb(0xFF, 0xFF, 0xFF);
            s.font.bold = true;
            let l = BorderLine {
                style: BorderStyle::Double,
                color: Color::rgb(0x3F, 0x3F, 0x3F),
            };
            s.borders = Borders {
                left: l,
                right: l,
                top: l,
                bottom: l,
                ..Default::default()
            };
        }
        "Explanatory Text" => {
            s.font.italic = true;
            s.font.color = Color::rgb(0x7F, 0x7F, 0x7F);
        }
        "Input" => {
            s.fill = Fill::solid(Color::rgb(0xFF, 0xCC, 0x99));
            s.font.color = Color::rgb(0x3F, 0x3F, 0x76);
            let l = BorderLine {
                style: BorderStyle::Thin,
                color: Color::rgb(0x7F, 0x7F, 0x7F),
            };
            s.borders = Borders {
                left: l,
                right: l,
                top: l,
                bottom: l,
                ..Default::default()
            };
        }
        "Linked Cell" => {
            s.font.color = Color::rgb(0xFA, 0x7D, 0x00);
            s.borders.bottom = BorderLine {
                style: BorderStyle::Double,
                color: Color::rgb(0xFF, 0x80, 0x01),
            };
        }
        "Note" => {
            s.fill = Fill::solid(Color::rgb(0xFF, 0xFF, 0xCC));
            let l = BorderLine {
                style: BorderStyle::Thin,
                color: Color::rgb(0xB2, 0xB2, 0xB2),
            };
            s.borders = Borders {
                left: l,
                right: l,
                top: l,
                bottom: l,
                ..Default::default()
            };
        }
        "Output" => {
            s.fill = Fill::solid(Color::rgb(0xF2, 0xF2, 0xF2));
            s.font.color = Color::rgb(0x3F, 0x3F, 0x3F);
            s.font.bold = true;
            let l = BorderLine {
                style: BorderStyle::Thin,
                color: Color::rgb(0x3F, 0x3F, 0x3F),
            };
            s.borders = Borders {
                left: l,
                right: l,
                top: l,
                bottom: l,
                ..Default::default()
            };
        }
        "Warning Text" => s.font.color = Color::rgb(0xFF, 0x00, 0x00),
        "Title" => {
            s.font.size = 18.0;
            s.font.color = Color::Theme(3, 0);
            s.font.name = theme.major_font.clone();
        }
        "Heading 1" => {
            s.font.size = 15.0;
            s.font.bold = true;
            s.font.color = Color::Theme(3, 0);
            s.borders.bottom = BorderLine {
                style: BorderStyle::Thick,
                color: accent(4, 0),
            };
        }
        "Heading 2" => {
            s.font.size = 13.0;
            s.font.bold = true;
            s.font.color = Color::Theme(3, 0);
            s.borders.bottom = BorderLine {
                style: BorderStyle::Thick,
                color: accent(4, 500),
            };
        }
        "Heading 3" => {
            s.font.bold = true;
            s.font.color = Color::Theme(3, 0);
            s.borders.bottom = BorderLine {
                style: BorderStyle::Medium,
                color: accent(4, 400),
            };
        }
        "Heading 4" => {
            s.font.bold = true;
            s.font.color = Color::Theme(3, 0);
        }
        "Total" => {
            s.font.bold = true;
            s.borders.top = BorderLine {
                style: BorderStyle::Thin,
                color: accent(4, 0),
            };
            s.borders.bottom = BorderLine {
                style: BorderStyle::Double,
                color: accent(4, 0),
            };
        }
        "Currency" => s.num_fmt = NumFmt::new(ACCOUNTING_FMT),
        "Comma" => s.num_fmt = NumFmt::new(COMMA_FMT),
        "Percent" => s.num_fmt = NumFmt::new("0%"),
        "Currency [0]" => {
            s.num_fmt = NumFmt::new("_(\"$\"* #,##0_);_(\"$\"* \\(#,##0\\);_(\"$\"* \"-\"_);_(@_)");
        }
        "Comma [0]" => {
            s.num_fmt = NumFmt::new("_(* #,##0_);_(* \\(#,##0\\);_(* \"-\"_);_(@_)");
        }
        other => {
            let (pct, rest) = match other.split_once("% - ") {
                Some((p, r)) => (Some(p.parse::<i16>().ok()?), r),
                None => (None, other),
            };
            let idx: u8 = rest.strip_prefix("Accent")?.parse().ok()?;
            if !(1..=6).contains(&idx) {
                return None;
            }
            match pct {
                None => {
                    s.fill = Fill::solid(accent(3 + idx, 0));
                    s.font.color = Color::Theme(0, 0);
                }
                Some(p) => {
                    s.fill = Fill::solid(accent(3 + idx, (1000 - p * 10).clamp(0, 1000)));
                    s.font.color = if p >= 60 {
                        Color::Theme(0, 0)
                    } else {
                        Color::Theme(1, 0)
                    };
                }
            }
        }
    }
    Some(s)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TableStyleTier {
    Light,
    Medium,
    Dark,
}

fn parse_table_style_name(name: &str) -> Option<(TableStyleTier, u8)> {
    if let Some(n) = name.strip_prefix("TableStyleLight") {
        let num = n.parse::<u8>().ok()?;
        (1..=21)
            .contains(&num)
            .then_some((TableStyleTier::Light, num))
    } else if let Some(n) = name.strip_prefix("TableStyleMedium") {
        let num = n.parse::<u8>().ok()?;
        (1..=28)
            .contains(&num)
            .then_some((TableStyleTier::Medium, num))
    } else if let Some(n) = name.strip_prefix("TableStyleDark") {
        let num = n.parse::<u8>().ok()?;
        (1..=11)
            .contains(&num)
            .then_some((TableStyleTier::Dark, num))
    } else {
        None
    }
}

/// Whether `name` is one of `TableStyleLight1..21`, `TableStyleMedium1..28`, or `TableStyleDark1..11`.
pub fn is_known_table_style(name: &str) -> bool {
    parse_table_style_name(name).is_some()
}

fn table_accent_theme_slot(tier: TableStyleTier, index: u8) -> u8 {
    let offset = match tier {
        TableStyleTier::Light => (index.saturating_sub(1)) % 7,
        TableStyleTier::Medium => (index.saturating_sub(1)) % 7,
        TableStyleTier::Dark => (index.saturating_sub(1)) % 7,
    };
    match offset {
        0 => 1,     // dk1 / neutral
        n => 3 + n, // Accent1..Accent6 (slots 4..=9)
    }
}

/// Resolve the display style for a cell inside `table` without overwriting attributes
/// explicitly set on `cell_style`.
pub fn table_cell_style(table: &Table, addr: CellAddr, cell_style: &Style) -> Style {
    let mut out = cell_style.clone();
    if !table.contains(addr) {
        return out;
    }
    let (tier, index) =
        parse_table_style_name(&table.style.name).unwrap_or((TableStyleTier::Medium, 2));
    let theme_slot = table_accent_theme_slot(tier, index);

    let is_header = table.header_row && addr.row() == table.range.top_row();
    let is_totals = table.totals_row && addr.row() == table.range.bottom_row();
    let is_first_col = table.style.show_first_column && addr.column() == table.range.left_column();
    let is_last_col = table.style.show_last_column && addr.column() == table.range.right_column();

    let (default_fill, default_font_color, default_bold, default_border) = if is_header {
        match tier {
            TableStyleTier::Light => (
                Fill::default(),
                Color::Theme(theme_slot, 0),
                true,
                Some(BorderLine {
                    style: BorderStyle::Medium,
                    color: Color::Theme(theme_slot, 0),
                }),
            ),
            TableStyleTier::Medium => (
                Fill::solid(Color::Theme(theme_slot, 0)),
                Color::Theme(0, 0),
                true,
                None,
            ),
            TableStyleTier::Dark => (
                Fill::solid(Color::Theme(1, 0)),
                Color::Theme(0, 0),
                true,
                None,
            ),
        }
    } else if is_totals {
        (
            Fill::default(),
            Color::Auto,
            true,
            Some(BorderLine {
                style: BorderStyle::Double,
                color: Color::Theme(theme_slot, 0),
            }),
        )
    } else {
        let data_row_offset = addr
            .row()
            .saturating_sub(table.range.top_row() + u32::from(table.header_row));
        let data_col_offset = addr.column().saturating_sub(table.range.left_column());
        let row_band = table.style.show_row_stripes && data_row_offset.is_multiple_of(2);
        let col_band = table.style.show_column_stripes && data_col_offset.is_multiple_of(2);
        let banded = row_band || col_band;
        let band_fill = if banded {
            let tint = match tier {
                TableStyleTier::Light => 850,
                TableStyleTier::Medium => 800,
                TableStyleTier::Dark => 600,
            };
            Fill::solid(Color::Theme(theme_slot, tint))
        } else if tier == TableStyleTier::Dark {
            Fill::solid(Color::Theme(theme_slot, 800))
        } else {
            Fill::default()
        };
        (band_fill, Color::Auto, is_first_col || is_last_col, None)
    };

    if out.fill.pattern == PatternType::None && default_fill.pattern != PatternType::None {
        out.fill = default_fill;
    }
    if out.font.color == Color::Auto && default_font_color != Color::Auto {
        out.font.color = default_font_color;
    }
    if !out.font.bold && default_bold {
        out.font.bold = true;
    }
    if let Some(border) = default_border
        && out.borders.bottom.is_none()
    {
        out.borders.bottom = border;
    }
    out
}

fn is_supplied(p: &ValidatedParams, name: &str) -> bool {
    !p.defaults().iter().any(|d| d.name == name)
}

fn text_arg(p: &ValidatedParams, name: &str) -> String {
    p.text(name)
        .map(|v| v.value().to_owned())
        .unwrap_or_default()
}

fn first_non_empty(p: &ValidatedParams, names: &[&str]) -> String {
    for name in names {
        if is_supplied(p, name) {
            let v = text_arg(p, name);
            if !v.is_empty() {
                return v;
            }
        }
    }
    for name in names {
        let v = text_arg(p, name);
        if !v.is_empty() {
            return v;
        }
    }
    String::new()
}

fn parse_ranges(w: &dyn Workspace, raw: &str) -> Result<Vec<RangeAddr>, Outcome> {
    let Some(selection) = w.selection() else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(if selection.areas.is_empty() {
            vec![RangeAddr::single(selection.active_cell)]
        } else {
            selection.areas.clone()
        });
    }
    let mut out = Vec::new();
    for piece in trimmed.split(',') {
        let part = piece.trim();
        if part.is_empty() {
            continue;
        }
        let area = part.parse::<RangeAddr>().map_err(|e| {
            Outcome::failed_with(t!("Invalid range: {detail}"), [("detail", e.to_string())])
        })?;
        out.push(area);
    }
    if out.is_empty() {
        return Err(Outcome::failed(t!("Select at least one cell")));
    }
    Ok(out)
}

fn ranges_intersect(a: RangeAddr, b: RangeAddr) -> bool {
    a.top_row() <= b.bottom_row()
        && a.bottom_row() >= b.top_row()
        && a.left_column() <= b.right_column()
        && a.right_column() >= b.left_column()
}

fn range_contains(outer: RangeAddr, inner: RangeAddr) -> bool {
    inner.top_row() >= outer.top_row()
        && inner.bottom_row() <= outer.bottom_row()
        && inner.left_column() >= outer.left_column()
        && inner.right_column() <= outer.right_column()
}

fn parse_hex_color(raw: &str) -> Result<Color, Outcome> {
    Color::from_hex(raw).ok_or_else(|| Outcome::failed(t!("Enter a six-digit hexadecimal colour")))
}

fn apply_preset(effect: &mut Effect, name: &str) {
    match name {
        "redText" => effect.font_colour = Some(Color::rgb(0x9C, 0x00, 0x06)),
        "yellowFill" | "yellowFillDarkYellowText" => {
            effect.fill = Some(Color::rgb(0xFF, 0xEB, 0x9C));
            effect.font_colour = Some(Color::rgb(0x9C, 0x57, 0x00));
        }
        "greenFill" | "greenFillDarkGreenText" => {
            effect.fill = Some(Color::rgb(0xC6, 0xEF, 0xCE));
            effect.font_colour = Some(Color::rgb(0x00, 0x61, 0x00));
        }
        "lightRedFill" => effect.fill = Some(Color::rgb(0xFF, 0xC7, 0xCE)),
        "redBorder" => {
            let line = BorderLine {
                style: BorderStyle::Thin,
                color: Color::rgb(0xC0, 0x00, 0x00),
            };
            effect.borders = Some(Borders {
                left: line,
                right: line,
                top: line,
                bottom: line,
                ..Default::default()
            });
        }
        _ => {
            effect.fill = Some(Color::rgb(0xFF, 0xC7, 0xCE));
            effect.font_colour = Some(Color::rgb(0x9C, 0x00, 0x06));
        }
    }
}

fn validate_cf_formula(raw: &str) -> Result<String, Outcome> {
    let stripped = raw.strip_prefix('=').unwrap_or(raw);
    if stripped.trim().is_empty() {
        return Err(Outcome::failed(t!(
            "Conditional formatting formula cannot be empty."
        )));
    }
    let en_ok = gridcraft_formula::parse(stripped).is_ok();
    let vi_ok = crate::calculation::parse_entry(stripped, true).is_ok();
    if !en_ok && !vi_ok {
        return Err(Outcome::failed_with(
            t!("Invalid conditional formatting formula: {formula}."),
            [("formula", raw.to_owned())],
        ));
    }
    Ok(stripped.to_owned())
}

fn parse_compare_operator(name: &str) -> Option<Compare> {
    match name {
        "greater" | "greaterThan" => Some(Compare::Greater),
        "greaterOrEqual" | "greaterThanOrEqual" => Some(Compare::GreaterOrEqual),
        "less" | "lessThan" => Some(Compare::Less),
        "lessOrEqual" | "lessThanOrEqual" => Some(Compare::LessOrEqual),
        "equal" | "equals" => Some(Compare::Equal),
        "notEqual" => Some(Compare::NotEqual),
        "between" => Some(Compare::Between),
        "notBetween" => Some(Compare::NotBetween),
        _ => None,
    }
}

fn parse_cf_operand(raw: &str) -> Value {
    let trimmed = raw.trim();
    if let Ok(n) = trimmed.parse::<f64>()
        && n.is_finite()
    {
        return Value::Number(n);
    }
    Value::text(raw)
}

fn parse_period(raw: &str) -> Option<Period> {
    match raw.trim() {
        "yesterday" => Some(Period::Yesterday),
        "today" | "" => Some(Period::Today),
        "tomorrow" => Some(Period::Tomorrow),
        "last7Days" | "lastSevenDays" => Some(Period::LastSevenDays),
        "lastWeek" => Some(Period::LastWeek),
        "thisWeek" => Some(Period::ThisWeek),
        "nextWeek" => Some(Period::NextWeek),
        "lastMonth" => Some(Period::LastMonth),
        "thisMonth" => Some(Period::ThisMonth),
        "nextMonth" => Some(Period::NextMonth),
        _ => None,
    }
}

fn parse_icon_set_kind(raw: &str) -> IconSetKind {
    match raw.trim() {
        "3Arrows" | "ThreeArrows" => IconSetKind::ThreeArrows,
        "3Flags" | "ThreeFlags" => IconSetKind::ThreeFlags,
        "4TrafficLights" | "FourTrafficLights" => IconSetKind::FourTrafficLights,
        "4Arrows" | "FourArrows" => IconSetKind::FourArrows,
        "5Arrows" | "FiveArrows" => IconSetKind::FiveArrows,
        "5Ratings" | "FiveRatings" => IconSetKind::FiveRatings,
        "5Quarters" | "FiveQuarters" => IconSetKind::FiveQuarters,
        _ => IconSetKind::ThreeTrafficLights,
    }
}

fn default_icon_thresholds(kind: IconSetKind) -> Vec<IconThreshold> {
    match kind.count() {
        3 => vec![
            IconThreshold {
                bound: Bound::Percent(33.0),
                inclusive: true,
            },
            IconThreshold {
                bound: Bound::Percent(67.0),
                inclusive: true,
            },
        ],
        4 => vec![
            IconThreshold {
                bound: Bound::Percent(25.0),
                inclusive: true,
            },
            IconThreshold {
                bound: Bound::Percent(50.0),
                inclusive: true,
            },
            IconThreshold {
                bound: Bound::Percent(75.0),
                inclusive: true,
            },
        ],
        _ => vec![
            IconThreshold {
                bound: Bound::Percent(20.0),
                inclusive: true,
            },
            IconThreshold {
                bound: Bound::Percent(40.0),
                inclusive: true,
            },
            IconThreshold {
                bound: Bound::Percent(60.0),
                inclusive: true,
            },
            IconThreshold {
                bound: Bound::Percent(80.0),
                inclusive: true,
            },
        ],
    }
}

fn parse_bound_token(token: &str) -> Result<(Bound, Option<Color>), Outcome> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return Err(Outcome::failed(t!("Color scale stop cannot be empty.")));
    }
    let (body, color) = match trimmed.rsplit_once('@') {
        Some((head, hex)) => (head.trim(), Some(parse_hex_color(hex)?)),
        None => (trimmed, None),
    };

    if body.eq_ignore_ascii_case("min") || body.eq_ignore_ascii_case("autoMin") {
        return Ok((Bound::AutoMin, color));
    }
    if body.eq_ignore_ascii_case("max") || body.eq_ignore_ascii_case("autoMax") {
        return Ok((Bound::AutoMax, color));
    }
    let Some((kind_part, val_part)) = body.split_once(':') else {
        return Err(Outcome::failed_with(
            t!(r#"Unknown color scale stop "{stop}"."#),
            [("stop", trimmed.to_owned())],
        ));
    };
    let kind_part = kind_part.trim();
    let val_part = val_part.trim();
    match kind_part {
        "number" | "num" => {
            let n = val_part
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| {
                    Outcome::failed_with(
                        t!(r#"Color scale stop "{stop}" must have a valid number."#),
                        [("stop", trimmed.to_owned())],
                    )
                })?;
            Ok((Bound::Number(n), color))
        }
        "percent" => {
            let n = val_part
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| {
                    Outcome::failed_with(
                        t!(r#"Color scale stop "{stop}" must have a valid number."#),
                        [("stop", trimmed.to_owned())],
                    )
                })?;
            Ok((Bound::Percent(n.clamp(0.0, 100.0)), color))
        }
        "percentile" => {
            let n = val_part
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| {
                    Outcome::failed_with(
                        t!(r#"Color scale stop "{stop}" must have a valid number."#),
                        [("stop", trimmed.to_owned())],
                    )
                })?;
            Ok((Bound::Percentile(n.clamp(0.0, 100.0)), color))
        }
        "formula" => {
            let expr = validate_cf_formula(val_part)?;
            Ok((Bound::Formula(expr), color))
        }
        _ => Err(Outcome::failed_with(
            t!(r#"Unknown color scale stop "{stop}"."#),
            [("stop", trimmed.to_owned())],
        )),
    }
}

fn parse_color_scale(stops_raw: &str) -> Result<ColorScale, Outcome> {
    let trimmed = stops_raw.trim();
    if trimmed.is_empty() {
        return Ok(ColorScale::three_point());
    }
    let parts: Vec<&str> = if trimmed.contains(',') {
        trimmed.split(',').collect()
    } else {
        trimmed.split(';').collect()
    };
    if parts.len() != 2 && parts.len() != 3 {
        return Err(Outcome::failed(t!("A color scale requires 2 or 3 stops.")));
    }
    let defaults: &[Color] = if parts.len() == 2 {
        &[Color::Rgb(0xF8696B), Color::Rgb(0x63BE7B)]
    } else {
        &[
            Color::Rgb(0xF8696B),
            Color::Rgb(0xFFEB84),
            Color::Rgb(0x63BE7B),
        ]
    };
    let mut points = Vec::with_capacity(parts.len());
    for (idx, part) in parts.into_iter().enumerate() {
        let (bound, opt_color) = parse_bound_token(part)?;
        let fallback = defaults.get(idx).copied().unwrap_or(Color::Rgb(0xFFFFFF));
        points.push(ColorScalePoint {
            bound,
            color: opt_color.unwrap_or(fallback),
        });
    }
    let scale = ColorScale { points };
    if !scale.is_valid() {
        return Err(Outcome::failed(t!("A color scale requires 2 or 3 stops.")));
    }
    Ok(scale)
}

fn build_effect(
    p: &ValidatedParams,
    base: Option<&Effect>,
    is_visual: bool,
) -> Result<Effect, Outcome> {
    let mut effect = base.cloned().unwrap_or_default();
    let mut any_style_given = false;

    let preset = text_arg(p, "preset");
    if !preset.trim().is_empty() {
        apply_preset(&mut effect, preset.trim());
        any_style_given = true;
    }

    if is_supplied(p, "fill") {
        let fill = text_arg(p, "fill");
        let trimmed = fill.trim();
        if !trimmed.is_empty() {
            any_style_given = true;
            if trimmed.eq_ignore_ascii_case("none") || trimmed.eq_ignore_ascii_case("auto") {
                effect.fill = None;
            } else {
                effect.fill = Some(parse_hex_color(trimmed)?);
            }
        }
    }

    if is_supplied(p, "fontColor") {
        let fc = text_arg(p, "fontColor");
        let trimmed = fc.trim();
        if !trimmed.is_empty() {
            any_style_given = true;
            if trimmed.eq_ignore_ascii_case("auto") {
                effect.font_colour = Some(Color::Auto);
            } else {
                effect.font_colour = Some(parse_hex_color(trimmed)?);
            }
        }
    }

    if is_supplied(p, "bold")
        && let Ok(val) = p.logical("bold")
    {
        effect.bold = Some(val.value());
        any_style_given = true;
    }
    if is_supplied(p, "italic")
        && let Ok(val) = p.logical("italic")
    {
        effect.italic = Some(val.value());
        any_style_given = true;
    }
    if is_supplied(p, "strike")
        && let Ok(val) = p.logical("strike")
    {
        effect.strike = Some(val.value());
        any_style_given = true;
    }

    if is_supplied(p, "underline") {
        let ul = text_arg(p, "underline");
        let trimmed = ul.trim();
        if !trimmed.is_empty() {
            any_style_given = true;
            effect.underline = Some(match trimmed.to_ascii_lowercase().as_str() {
                "single" | "true" => Underline::Single,
                "double" => Underline::Double,
                "none" | "false" => Underline::None,
                _ => {
                    return Err(Outcome::failed_with(
                        t!(r#"Unknown underline style "{style}"."#),
                        [("style", trimmed.to_owned())],
                    ));
                }
            });
        }
    }

    if base.is_none() && !is_visual && !any_style_given {
        apply_preset(&mut effect, "lightRedFillDarkRedText");
    }

    Ok(effect)
}

fn build_rule_kind(p: &ValidatedParams, kind_str: &str) -> Result<RuleKind, Outcome> {
    match kind_str {
        "containsText" | "contains" | "notContainsText" | "notContains" | "beginsWith"
        | "endsWith" | "equalsText" => {
            let mode = match kind_str {
                "notContainsText" | "notContains" => TextMatch::NotContains,
                "beginsWith" => TextMatch::BeginsWith,
                "endsWith" => TextMatch::EndsWith,
                "equalsText" => TextMatch::Equals,
                _ => TextMatch::Contains,
            };
            let needle = first_non_empty(p, &["value", "formula"]);
            if needle.is_empty() {
                return Err(Outcome::failed(t!(
                    "Conditional formatting text cannot be empty."
                )));
            }
            Ok(RuleKind::Condition(Kind::Text { mode, needle }))
        }
        "cellIs" | "greaterThan" | "greater" | "greaterOrEqual" | "greaterThanOrEqual"
        | "lessThan" | "less" | "lessOrEqual" | "lessThanOrEqual" | "equal" | "equals"
        | "notEqual" | "between" | "notBetween" => {
            let op = if kind_str == "cellIs" {
                let raw_op = text_arg(p, "operator");
                let op_name = if raw_op.trim().is_empty() {
                    "greaterThan"
                } else {
                    raw_op.trim()
                };
                parse_compare_operator(op_name).ok_or_else(|| {
                    Outcome::failed_with(
                        t!(r#"Unknown conditional formatting operator "{operator}"."#),
                        [("operator", op_name.to_owned())],
                    )
                })?
            } else {
                parse_compare_operator(kind_str).ok_or_else(|| {
                    Outcome::failed_with(
                        t!(r#"Unknown conditional formatting operator "{operator}"."#),
                        [("operator", kind_str.to_owned())],
                    )
                })?
            };
            let first_raw = first_non_empty(p, &["value", "formula"]);
            if first_raw.trim().is_empty() {
                return Err(Outcome::failed(t!(
                    "Conditional formatting comparison value cannot be empty."
                )));
            }
            let first = parse_cf_operand(&first_raw);
            let second = if op.needs_two_operands() {
                let second_raw = text_arg(p, "second");
                if second_raw.trim().is_empty() {
                    return Err(Outcome::failed(t!(
                        "A between rule requires two comparison values."
                    )));
                }
                Some(parse_cf_operand(&second_raw))
            } else {
                None
            };
            Ok(RuleKind::Condition(Kind::Comparison { op, first, second }))
        }
        "formula" | "expression" => {
            let raw = if is_supplied(p, "formula") {
                text_arg(p, "formula")
            } else {
                text_arg(p, "value")
            };
            let source = validate_cf_formula(&raw)?;
            Ok(RuleKind::Condition(Kind::Formula { source }))
        }
        "blanks" | "blank" => Ok(RuleKind::Condition(Kind::Blank { blank: true })),
        "noBlanks" | "notBlank" => Ok(RuleKind::Condition(Kind::Blank { blank: false })),
        "errors" | "error" => Ok(RuleKind::Condition(Kind::Error { error: true })),
        "noErrors" | "notError" => Ok(RuleKind::Condition(Kind::Error { error: false })),
        "duplicate" | "duplicates" => Ok(RuleKind::Condition(Kind::Duplicate { duplicate: true })),
        "unique" => Ok(RuleKind::Condition(Kind::Duplicate { duplicate: false })),
        "timePeriod" | "datePeriod" => {
            let raw = first_non_empty(p, &["period", "value"]);
            let period = parse_period(&raw).ok_or_else(|| {
                Outcome::failed_with(
                    t!(r#"Unknown conditional formatting date period "{period}"."#),
                    [("period", raw)],
                )
            })?;
            Ok(RuleKind::Condition(Kind::DatePeriod(period)))
        }
        "top10" | "top" | "bottom" | "rank" => {
            let bottom = kind_str == "bottom" || p.logical("bottom").is_ok_and(|v| v.value());
            let percent = p.logical("percent").is_ok_and(|v| v.value());
            let raw_count = first_non_empty(p, &["value", "formula"]);
            let count = if raw_count.trim().is_empty() {
                10
            } else {
                raw_count.trim().parse::<u32>().map_err(|_| {
                    Outcome::failed(t!("Top or bottom rank must be a positive whole number."))
                })?
            };
            if count == 0 {
                return Err(Outcome::failed(t!(
                    "Top or bottom rank must be a positive whole number."
                )));
            }
            if percent && count > 100 {
                return Err(Outcome::failed(t!(
                    "Rank percentage must be between 1 and 100."
                )));
            }
            Ok(RuleKind::Condition(Kind::Rank {
                from_top: !bottom,
                count,
                percent,
            }))
        }
        "aboveAverage" | "belowAverage" | "average" => {
            let below = kind_str == "belowAverage" || p.logical("below").is_ok_and(|v| v.value());
            let inclusive = p.logical("inclusive").is_ok_and(|v| v.value());
            Ok(RuleKind::Condition(Kind::Average {
                above: !below,
                inclusive,
            }))
        }
        "colorScale" => {
            let scale = parse_color_scale(&text_arg(p, "stops"))?;
            Ok(RuleKind::ColorScale(scale))
        }
        "dataBar" => {
            let mut bar = DataBar::default();
            let color_raw = text_arg(p, "color");
            if !color_raw.trim().is_empty() {
                bar.fill_color = parse_hex_color(color_raw.trim())?;
            }
            let stops_raw = text_arg(p, "stops");
            if !stops_raw.trim().is_empty() {
                let parts: Vec<&str> = stops_raw.trim().split(',').collect();
                if parts.len() != 2 {
                    return Err(Outcome::failed(t!(
                        "A data bar requires exactly 2 boundary stops."
                    )));
                }
                if let (Some(first), Some(second)) = (parts.first(), parts.get(1)) {
                    bar.min = parse_bound_token(first)?.0;
                    bar.max = parse_bound_token(second)?.0;
                }
            }
            Ok(RuleKind::DataBar(bar))
        }
        "iconSet" => {
            let set_raw = first_non_empty(p, &["iconSet", "value"]);
            let kind = parse_icon_set_kind(&set_raw);
            let reverse = p.logical("reverse").is_ok_and(|v| v.value());
            let show_value = p.logical("showValue").map(|v| v.value()).unwrap_or(true);
            Ok(RuleKind::IconSet(IconSet {
                kind,
                thresholds: default_icon_thresholds(kind),
                reverse,
                show_value,
            }))
        }
        other => Err(Outcome::failed_with(
            t!(r#"Unknown conditional formatting rule kind "{kind}"."#),
            [("kind", other.to_owned())],
        )),
    }
}

fn active_sheet_mut(
    w: &mut dyn Workspace,
) -> Result<(&mut Workbook, vietcell_model::sheet::SheetId), Outcome> {
    let Some(selection) = w.selection().cloned() else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(Sheet::id) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    Ok((book, sheet_id))
}

fn conditional_format(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let ranges = match parse_ranges(w, &text_arg(p, "range")) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let kind_str = text_arg(p, "kind");
    let kind_str = kind_str.trim();
    if kind_str.is_empty() {
        return Outcome::failed(t!("Conditional formatting rule kind cannot be empty."));
    }
    let rule_kind = match build_rule_kind(p, kind_str) {
        Ok(k) => k,
        Err(o) => return o,
    };
    let is_visual = !matches!(rule_kind, RuleKind::Condition(_));
    let effect = match build_effect(p, None, is_visual) {
        Ok(e) => e,
        Err(o) => return o,
    };
    let stop_if_true = p.logical("stopIfTrue").is_ok_and(|v| v.value());

    let (book, sheet_id) = match active_sheet_mut(w) {
        Ok(pair) => pair,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    sheet.cf_rules.add(Rule {
        ranges,
        kind: rule_kind,
        effect,
        stop_if_true,
    });
    Outcome::Done
}

fn parse_rule_index(raw: &str, len: usize) -> Result<usize, Outcome> {
    let trimmed = raw.trim();
    let idx = trimmed.parse::<usize>().ok().filter(|&i| i < len);
    idx.ok_or_else(|| {
        Outcome::failed_with(
            t!("No formatting rule at position {index}."),
            [("index", trimmed.to_owned())],
        )
    })
}

fn describe_rule(idx: usize, rule: &Rule) -> String {
    let ranges: Vec<String> = rule.ranges.iter().map(|r| r.to_a1()).collect();
    let kind_label = match &rule.kind {
        RuleKind::Condition(k) => match k {
            Kind::Comparison { .. } => "comparison",
            Kind::Text { .. } => "text",
            Kind::Blank { .. } => "blank",
            Kind::Error { .. } => "error",
            Kind::DatePeriod(_) => "datePeriod",
            Kind::Rank { .. } => "rank",
            Kind::Average { .. } => "average",
            Kind::Duplicate { .. } => "duplicate",
            Kind::Formula { .. } => "formula",
        },
        RuleKind::DataBar(_) => "dataBar",
        RuleKind::ColorScale(_) => "colorScale",
        RuleKind::IconSet(_) => "iconSet",
    };
    format!("{idx}: {kind_label} ({})", ranges.join(","))
}

fn manage_rules(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let action = text_arg(p, "action");
    let action = action.trim();
    if action.is_empty() || action == "list" {
        let Some(selection) = w.selection() else {
            return Outcome::failed(t!("No workbook is open"));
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
        let lines: Vec<String> = sheet
            .cf_rules
            .iter()
            .map(|(i, r)| describe_rule(i, r))
            .collect();
        return Outcome::done_with_text(lines.join("\n"), Vec::new());
    }

    let raw_index = text_arg(p, "index");
    let raw_to = text_arg(p, "to");
    let explicit_ranges = if is_supplied(p, "range") && !text_arg(p, "range").trim().is_empty() {
        match parse_ranges(w, &text_arg(p, "range")) {
            Ok(r) => Some(r),
            Err(o) => return o,
        }
    } else {
        None
    };

    let (book, sheet_id) = match active_sheet_mut(w) {
        Ok(pair) => pair,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    let len = sheet.cf_rules.len();
    let idx = match parse_rule_index(&raw_index, len) {
        Ok(i) => i,
        Err(o) => return o,
    };

    match action {
        "moveUp" => {
            let target = if raw_to.trim().is_empty() {
                idx.saturating_sub(1)
            } else {
                match parse_rule_index(&raw_to, len) {
                    Ok(t) => t,
                    Err(o) => return o,
                }
            };
            if let Err(e) = sheet.cf_rules.move_rule(idx, target) {
                return Outcome::failed(e.to_string());
            }
        }
        "moveDown" => {
            let target = if raw_to.trim().is_empty() {
                (idx + 1).min(len.saturating_sub(1))
            } else {
                match parse_rule_index(&raw_to, len) {
                    Ok(t) => t,
                    Err(o) => return o,
                }
            };
            if let Err(e) = sheet.cf_rules.move_rule(idx, target) {
                return Outcome::failed(e.to_string());
            }
        }
        "move" => {
            let target = match parse_rule_index(&raw_to, len) {
                Ok(t) => t,
                Err(o) => return o,
            };
            if let Err(e) = sheet.cf_rules.move_rule(idx, target) {
                return Outcome::failed(e.to_string());
            }
        }
        "delete" | "remove" => {
            sheet.cf_rules.remove(idx);
        }
        "edit" | "stopIfTrue" => {
            let Some(existing) = sheet.cf_rules.get(idx).cloned() else {
                return Outcome::failed_with(
                    t!("No formatting rule at position {index}."),
                    [("index", raw_index)],
                );
            };
            let new_kind = if is_supplied(p, "kind") && !text_arg(p, "kind").trim().is_empty() {
                match build_rule_kind(p, text_arg(p, "kind").trim()) {
                    Ok(k) => k,
                    Err(o) => return o,
                }
            } else {
                existing.kind
            };
            let is_visual = !matches!(new_kind, RuleKind::Condition(_));
            let new_effect = match build_effect(p, Some(&existing.effect), is_visual) {
                Ok(e) => e,
                Err(o) => return o,
            };
            let stop_if_true = if is_supplied(p, "stopIfTrue") {
                p.logical("stopIfTrue")
                    .map(|v| v.value())
                    .unwrap_or(existing.stop_if_true)
            } else {
                existing.stop_if_true
            };
            let ranges = explicit_ranges.unwrap_or(existing.ranges);
            let updated = Rule {
                ranges,
                kind: new_kind,
                effect: new_effect,
                stop_if_true,
            };
            sheet.cf_rules.remove(idx);
            let appended = sheet.cf_rules.add(updated);
            if let Err(e) = sheet.cf_rules.move_rule(appended, idx) {
                return Outcome::failed(e.to_string());
            }
        }
        other => {
            return Outcome::failed_with(
                t!(r#"Unknown rule management action "{action}"."#),
                [("action", other.to_owned())],
            );
        }
    }

    Outcome::Done
}

fn clear_rules(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let scope = p.choice("scope").map(|c| c.value()).unwrap_or("selection");
    let target_ranges = if scope == "selection" {
        match parse_ranges(w, &text_arg(p, "range")) {
            Ok(r) => r,
            Err(o) => return o,
        }
    } else {
        Vec::new()
    };

    let (book, sheet_id) = match active_sheet_mut(w) {
        Ok(pair) => pair,
        Err(o) => return o,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    if scope == "sheet" {
        sheet.cf_rules = Rules::default();
        return Outcome::Done;
    }

    let mut kept = Rules::default();
    let existing: Vec<Rule> = sheet.cf_rules.iter().map(|(_, r)| r.clone()).collect();
    for mut rule in existing {
        let before_origin = rule.ranges.first().copied();
        rule.ranges
            .retain(|r| !target_ranges.iter().any(|sel| ranges_intersect(*sel, *r)));
        if rule.ranges.is_empty() {
            continue;
        }
        if let (Some(from), Some(to)) = (before_origin, rule.ranges.first().copied())
            && from != to
            && let RuleKind::Condition(Kind::Formula { ref mut source }) = rule.kind
        {
            let d_row = i64::from(to.top_row()) - i64::from(from.top_row());
            let d_col = i64::from(to.left_column()) - i64::from(from.left_column());
            if let Some(shifted) = crate::calculation::shift_formula(source, d_row, d_col) {
                *source = shifted;
            }
        }
        kept.add(rule);
    }
    sheet.cf_rules = kept;
    Outcome::Done
}

fn collect_cells(areas: &[RangeAddr]) -> Result<Vec<CellAddr>, Outcome> {
    let mut total: u64 = 0;
    for area in areas {
        total = total.saturating_add(area.cell_count());
        if total > MAX_STYLE_CELLS {
            return Err(Outcome::failed(t!(
                "Select at most 100000 cells for this operation"
            )));
        }
    }
    let mut cells = BTreeSet::new();
    for area in areas {
        for row in area.top_row()..=area.bottom_row() {
            for col in area.left_column()..=area.right_column() {
                let addr = CellAddr::new(row, col).map_err(|e| Outcome::failed(e.to_string()))?;
                cells.insert(addr);
            }
        }
    }
    Ok(cells.into_iter().collect())
}

fn find_custom_style<'a>(book: &'a Workbook, name: &str) -> Option<&'a Style> {
    let needle = search_key(name, false);
    book.cell_styles
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name) || search_key(n, false) == needle)
        .map(|(_, s)| s)
}

fn cell_style(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let name = text_arg(p, "name");
    let areas = match parse_ranges(w, &text_arg(p, "range")) {
        Ok(a) => a,
        Err(o) => return o,
    };
    let addresses = match collect_cells(&areas) {
        Ok(c) => c,
        Err(o) => return o,
    };

    let (book, sheet_id) = match active_sheet_mut(w) {
        Ok(pair) => pair,
        Err(o) => return o,
    };

    let template = find_custom_style(book, &name)
        .cloned()
        .or_else(|| builtin_cell_style(&name, &book.theme));
    let Some(template) = template else {
        return Outcome::failed_with(
            t!(r#"Cell style "{name}" was not found."#),
            [("name", name)],
        );
    };

    let only_fmt = matches!(
        name.as_str(),
        "Comma" | "Comma [0]" | "Currency" | "Currency [0]" | "Percent"
    );

    let mut updates = Vec::with_capacity(addresses.len());
    {
        let Some(sheet) = book.sheet(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        for addr in addresses {
            let cell = match sheet.cells.get(addr).try_clone() {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            updates.push((addr, cell));
        }
    }

    let mut mapped = HashMap::new();
    for (_, cell) in &mut updates {
        let new_id = if let Some(&id) = mapped.get(&cell.style) {
            id
        } else {
            let mut st = book.styles.get(cell.style).clone();
            if only_fmt {
                st.num_fmt = template.num_fmt.clone();
            } else {
                let keep_fmt = st.num_fmt.clone();
                st = template.clone();
                if template.num_fmt.as_str() == "General" {
                    st.num_fmt = keep_fmt;
                }
            }
            let id = book.styles.intern(st);
            mapped.insert(cell.style, id);
            id
        };
        cell.style = new_id;
    }

    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    match sheet.cells.write_batch(updates) {
        Ok(_) => Outcome::Done,
        Err(e) => Outcome::failed(e.to_string()),
    }
}

fn new_cell_style(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let name = text_arg(p, "name");
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Outcome::failed(t!("Enter a non-empty cell style name."));
    }
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let source_raw = text_arg(p, "source");
    let source_addr = if source_raw.trim().is_empty() {
        selection.active_cell
    } else {
        match source_raw.trim().parse::<CellAddr>() {
            Ok(addr) => addr,
            Err(e) => {
                return Outcome::failed_with(
                    t!("Invalid source cell: {detail}"),
                    [("detail", e.to_string())],
                );
            }
        }
    };

    let (book, sheet_id) = match active_sheet_mut(w) {
        Ok(pair) => pair,
        Err(o) => return o,
    };
    let style = {
        let Some(sheet) = book.sheet(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        let id = sheet.cells.get(source_addr).style;
        book.styles.get(id).clone()
    };

    let needle = search_key(trimmed_name, false);
    if let Some((_, existing)) = book
        .cell_styles
        .iter_mut()
        .find(|(n, _)| n.eq_ignore_ascii_case(trimmed_name) || search_key(n, false) == needle)
    {
        *existing = style;
    } else {
        book.cell_styles.push((trimmed_name.to_owned(), style));
    }
    Outcome::Done
}

fn valid_table_name(name: &str) -> bool {
    let count = name.chars().count();
    (1..=255).contains(&count)
        && name.starts_with(|c: char| c.is_alphabetic() || c == '_' || c == '\\')
        && name.parse::<CellAddr>().is_err()
        && name
            .chars()
            .enumerate()
            .all(|(i, c)| c.is_alphanumeric() || c == '_' || c == '.' || (i == 0 && c == '\\'))
}

fn table_name_taken(book: &Workbook, name: &str) -> bool {
    let in_tables = book
        .sheets()
        .iter()
        .any(|s| s.tables.iter().any(|t| t.name.eq_ignore_ascii_case(name)));
    let in_names = book.names.iter().any(|n| n.name.eq_ignore_ascii_case(name));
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

fn format_as_table(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let style_name = text_arg(p, "style").trim().to_owned();
    if style_name.is_empty() || !is_known_table_style(&style_name) {
        return Outcome::failed_with(
            t!(r#"Unknown table style "{style}"."#),
            [("style", style_name)],
        );
    }

    let areas = match parse_ranges(w, &text_arg(p, "range")) {
        Ok(a) => a,
        Err(o) => return o,
    };
    let Some(target) = areas.first().copied() else {
        return Outcome::failed(t!("Select at least one cell"));
    };

    let header_row = p.logical("header").map(|v| v.value()).unwrap_or(true);
    let requested_name = text_arg(p, "name").trim().to_owned();

    let (book, sheet_id) = match active_sheet_mut(w) {
        Ok(pair) => pair,
        Err(o) => return o,
    };

    // If the selection is inside an existing table, restyle that table.
    let inside_idx = book.sheet(sheet_id).and_then(|s| {
        s.tables
            .iter()
            .position(|t| range_contains(t.range, target))
    });
    if let Some(idx) = inside_idx {
        let Some(sheet) = book.sheet_mut(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        if let Some(table) = sheet.tables.get_mut(idx) {
            table.style.name = style_name;
        }
        return Outcome::Done;
    }

    // Otherwise verify no overlap and no multi-cell spill intersection, then create a table.
    {
        let Some(sheet) = book.sheet(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        if sheet
            .tables
            .iter()
            .any(|t| ranges_intersect(t.range, target))
        {
            return Outcome::failed(t!("A new table cannot overlap an existing table."));
        }
        if sheet
            .spill_ranges
            .values()
            .any(|sr| !sr.is_single_cell() && ranges_intersect(*sr, target))
        {
            return Outcome::failed(t!("Multi-cell array formulas are not allowed in tables."));
        }
    }

    if target.cell_count() > MAX_TABLE_CELLS {
        return Outcome::failed(t!("Selected range is too large for a table."));
    }

    let table_name = if requested_name.is_empty() {
        (1u32..)
            .map(|n| format!("Bang{n}"))
            .find(|candidate| !table_name_taken(book, candidate))
            .unwrap_or_else(|| "Bang".to_owned())
    } else {
        if !valid_table_name(&requested_name) {
            return Outcome::failed(t!("The table name is not valid."));
        }
        if table_name_taken(book, &requested_name) {
            return Outcome::failed(t!("A table or name with that name already exists."));
        }
        requested_name
    };

    let id = next_table_id(book);

    let columns = {
        let Some(sheet) = book.sheet(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        let mut taken = HashSet::new();
        let mut next_suffix: HashMap<String, u32> = HashMap::new();
        let mut cols = Vec::new();
        for (idx, col) in (target.left_column()..=target.right_column()).enumerate() {
            let mut col_name = CellAddr::new(target.top_row(), col)
                .ok()
                .map(|addr| vietcell_model::display::plain(sheet.cells.get(addr).cached_value()))
                .unwrap_or_default();
            if col_name.trim().is_empty() {
                col_name = format!("Column{}", idx + 1);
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
            cols.push(TableColumn {
                id: (idx as u32).saturating_add(1),
                name: col_name,
                totals_formula: None,
                totals_label: None,
            });
        }
        cols
    };

    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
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

pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::EnablementFn,
        spec::RunFn,
    );
    let entries: [Entry; 6] = [
        (
            "home.conditionalFormat",
            t!("Conditional formatting"),
            CF_PARAMS,
            spec::needs_selection,
            conditional_format,
        ),
        (
            "home.manageRules",
            t!("Manage rules"),
            MANAGE_RULES_PARAMS,
            spec::needs_document,
            manage_rules,
        ),
        (
            "home.clearRules",
            t!("Clear rules"),
            CLEAR_RULES_PARAMS,
            spec::needs_document,
            clear_rules,
        ),
        (
            "home.cellStyle",
            t!("Cell styles"),
            CELL_STYLE_PARAMS,
            spec::needs_selection,
            cell_style,
        ),
        (
            "home.newCellStyle",
            t!("New cell style"),
            NEW_CELL_STYLE_PARAMS,
            spec::needs_selection,
            new_cell_style,
        ),
        (
            "home.formatAsTable",
            t!("Format table"),
            FORMAT_AS_TABLE_PARAMS,
            spec::needs_selection,
            format_as_table,
        ),
    ];
    for (id, label, params, enabled, run) in entries {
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
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
