//! Conditional formatting rules carried through a saved file.
//!
//! The rules are written as JSON into a hidden workbook name, `_vc_cf`, the same way charts,
//! sparklines and pictures are kept, and read back into each sheet's rules when the file is
//! opened. One entry per rule: the sheet it belongs to, its ranges, what it tests and what it
//! does to a matching cell.

use serde_json::{Value as Json, json};
use vietcell_core::{
    addr::RangeAddr,
    style::{Color, NumFmt, Underline},
    value::Value,
};
use vietcell_model::{
    Workbook,
    cf::{
        Effect, Rule, RuleKind, Rules,
        kinds::{Compare, Kind, Period, TextMatch},
        visual::{
            Bound, ColorScale, ColorScalePoint, DataBar, IconSet, IconSetKind, IconThreshold,
        },
    },
};

/// The hidden name the rules travel in.
pub const NAME: &str = "_vc_cf";

/// Every sheet's rules as one JSON array, or `None` when no sheet has a rule.
pub fn encode(book: &Workbook) -> Option<String> {
    let mut all = Vec::new();
    for sheet in book.sheets() {
        for (_, rule) in sheet.cf_rules.iter() {
            all.push(json!({
                "sheet": sheet.name(),
                "ranges": rule.ranges.iter().map(|r| r.to_a1()).collect::<Vec<_>>(),
                "kind": kind(&rule.kind),
                "effect": effect(&rule.effect),
                "stop": rule.stop_if_true,
            }));
        }
    }
    (!all.is_empty()).then(|| Json::Array(all).to_string())
}

/// Put the rules stored in `text` back on the sheets they name. Entries for a sheet that no
/// longer exists, or that cannot be read, are skipped.
pub fn decode(book: &mut Workbook, text: &str) {
    let Ok(Json::Array(entries)) = serde_json::from_str::<Json>(text) else {
        return;
    };
    let mut by_sheet: Vec<(String, Rules)> = Vec::new();
    for entry in entries {
        let Some(sheet) = entry.get("sheet").and_then(Json::as_str) else {
            continue;
        };
        let ranges: Vec<RangeAddr> = entry
            .get("ranges")
            .and_then(Json::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(Json::as_str)
                    .filter_map(|a1| a1.parse().ok())
                    .collect()
            })
            .unwrap_or_default();
        let Some(rule_kind) = entry.get("kind").and_then(read_kind) else {
            continue;
        };
        if ranges.is_empty() {
            continue;
        }
        let rule = Rule {
            ranges,
            kind: rule_kind,
            effect: entry.get("effect").map(read_effect).unwrap_or_default(),
            stop_if_true: entry.get("stop").and_then(Json::as_bool).unwrap_or(false),
        };
        match by_sheet.iter_mut().find(|(name, _)| name == sheet) {
            Some((_, rules)) => {
                rules.add(rule);
            }
            None => {
                let mut rules = Rules::default();
                rules.add(rule);
                by_sheet.push((sheet.to_owned(), rules));
            }
        }
    }
    for (name, rules) in by_sheet {
        let Some(id) = book.sheet_named(&name).map(|s| s.id()) else {
            continue;
        };
        if let Some(sheet) = book.sheet_mut(id) {
            sheet.cf_rules = rules;
        }
    }
}

fn colour(c: &Color) -> Json {
    match c {
        Color::Auto => json!("auto"),
        Color::Rgb(rgb) => json!(format!("#{rgb:06X}")),
        Color::Theme(index, tint) => json!({"theme": index, "tint": tint}),
    }
}

fn read_colour(v: &Json) -> Option<Color> {
    if let Some(text) = v.as_str() {
        if text == "auto" {
            return Some(Color::Auto);
        }
        return u32::from_str_radix(text.trim_start_matches('#'), 16)
            .ok()
            .map(Color::Rgb);
    }
    let index = u8::try_from(v.get("theme")?.as_u64()?).ok()?;
    let tint = i16::try_from(v.get("tint").and_then(Json::as_i64).unwrap_or(0)).ok()?;
    Some(Color::Theme(index, tint))
}

fn value(v: &Value) -> Json {
    match v {
        Value::Number(n) => json!({"n": n}),
        Value::Text(t) => json!({"t": t.as_str()}),
        Value::Logical(b) => json!({"b": b}),
        _ => Json::Null,
    }
}

fn read_value(v: &Json) -> Value {
    if let Some(n) = v.get("n").and_then(Json::as_f64) {
        Value::Number(n)
    } else if let Some(t) = v.get("t").and_then(Json::as_str) {
        Value::text(t)
    } else if let Some(b) = v.get("b").and_then(Json::as_bool) {
        Value::Logical(b)
    } else {
        Value::Blank
    }
}

fn bound(b: &Bound) -> Json {
    match b {
        Bound::AutoMin => json!({"auto": "min"}),
        Bound::AutoMax => json!({"auto": "max"}),
        Bound::Number(n) => json!({"number": n}),
        Bound::Percentile(n) => json!({"percentile": n}),
        Bound::Percent(n) => json!({"percent": n}),
        Bound::Formula(f) => json!({"formula": f}),
    }
}

fn read_bound(v: &Json) -> Option<Bound> {
    if let Some(auto) = v.get("auto").and_then(Json::as_str) {
        return Some(if auto == "min" {
            Bound::AutoMin
        } else {
            Bound::AutoMax
        });
    }
    if let Some(n) = v.get("number").and_then(Json::as_f64) {
        return Some(Bound::Number(n));
    }
    if let Some(n) = v.get("percentile").and_then(Json::as_f64) {
        return Some(Bound::Percentile(n));
    }
    if let Some(n) = v.get("percent").and_then(Json::as_f64) {
        return Some(Bound::Percent(n));
    }
    v.get("formula")
        .and_then(Json::as_str)
        .map(|f| Bound::Formula(f.to_owned()))
}

const COMPARES: [(Compare, &str); 8] = [
    (Compare::Greater, "greater"),
    (Compare::GreaterOrEqual, "greaterOrEqual"),
    (Compare::Less, "less"),
    (Compare::LessOrEqual, "lessOrEqual"),
    (Compare::Equal, "equal"),
    (Compare::NotEqual, "notEqual"),
    (Compare::Between, "between"),
    (Compare::NotBetween, "notBetween"),
];
const TEXTS: [(TextMatch, &str); 5] = [
    (TextMatch::Contains, "contains"),
    (TextMatch::NotContains, "notContains"),
    (TextMatch::BeginsWith, "beginsWith"),
    (TextMatch::EndsWith, "endsWith"),
    (TextMatch::Equals, "equals"),
];
const PERIODS: [(Period, &str); 10] = [
    (Period::Yesterday, "yesterday"),
    (Period::Today, "today"),
    (Period::Tomorrow, "tomorrow"),
    (Period::LastSevenDays, "last7Days"),
    (Period::LastWeek, "lastWeek"),
    (Period::ThisWeek, "thisWeek"),
    (Period::NextWeek, "nextWeek"),
    (Period::LastMonth, "lastMonth"),
    (Period::ThisMonth, "thisMonth"),
    (Period::NextMonth, "nextMonth"),
];
const ICONS: [(IconSetKind, &str); 8] = [
    (IconSetKind::ThreeTrafficLights, "3TrafficLights"),
    (IconSetKind::ThreeArrows, "3Arrows"),
    (IconSetKind::ThreeFlags, "3Flags"),
    (IconSetKind::FourTrafficLights, "4TrafficLights"),
    (IconSetKind::FourArrows, "4Arrows"),
    (IconSetKind::FiveArrows, "5Arrows"),
    (IconSetKind::FiveRatings, "5Rating"),
    (IconSetKind::FiveQuarters, "5Quarters"),
];

fn name_of<T: PartialEq + Copy>(table: &[(T, &'static str)], item: T) -> &'static str {
    table
        .iter()
        .find(|(t, _)| *t == item)
        .map_or("", |(_, name)| name)
}

fn item_of<T: Copy>(table: &[(T, &'static str)], name: Option<&str>) -> Option<T> {
    let name = name?;
    table.iter().find(|(_, n)| *n == name).map(|(t, _)| *t)
}

fn kind(k: &RuleKind) -> Json {
    match k {
        RuleKind::Condition(condition) => match condition {
            Kind::Comparison { op, first, second } => json!({
                "type": "compare",
                "op": name_of(&COMPARES, *op),
                "first": value(first),
                "second": second.as_ref().map(value),
            }),
            Kind::Text { mode, needle } => {
                json!({"type": "text", "mode": name_of(&TEXTS, *mode), "needle": needle})
            }
            Kind::Blank { blank } => json!({"type": "blank", "blank": blank}),
            Kind::Error { error } => json!({"type": "error", "error": error}),
            Kind::DatePeriod(period) => {
                json!({"type": "date", "period": name_of(&PERIODS, *period)})
            }
            Kind::Rank {
                from_top,
                count,
                percent,
            } => json!({"type": "rank", "top": from_top, "count": count, "percent": percent}),
            Kind::Average { above, inclusive } => {
                json!({"type": "average", "above": above, "inclusive": inclusive})
            }
            Kind::Duplicate { duplicate } => json!({"type": "duplicate", "duplicate": duplicate}),
            Kind::Formula { source } => json!({"type": "formula", "source": source}),
        },
        RuleKind::DataBar(bar) => json!({
            "type": "dataBar",
            "min": bound(&bar.min),
            "max": bound(&bar.max),
            "fill": colour(&bar.fill_color),
            "negative": colour(&bar.negative_color),
            "negativeAxis": bar.show_negative_axis,
            "axis": colour(&bar.axis_color),
            "border": bar.border_color.as_ref().map(colour),
            "ltr": bar.direction_ltr,
        }),
        RuleKind::ColorScale(scale) => json!({
            "type": "colorScale",
            "points": scale.points.iter().map(|p| json!({"bound": bound(&p.bound), "color": colour(&p.color)})).collect::<Vec<_>>(),
        }),
        RuleKind::IconSet(set) => json!({
            "type": "iconSet",
            "set": name_of(&ICONS, set.kind),
            "thresholds": set.thresholds.iter().map(|t| json!({"bound": bound(&t.bound), "inclusive": t.inclusive})).collect::<Vec<_>>(),
            "reverse": set.reverse,
            "showValue": set.show_value,
        }),
    }
}

fn read_kind(v: &Json) -> Option<RuleKind> {
    let flag = |key: &str| v.get(key).and_then(Json::as_bool).unwrap_or(false);
    let text = |key: &str| v.get(key).and_then(Json::as_str);
    let condition = match text("type")? {
        "compare" => Kind::Comparison {
            op: item_of(&COMPARES, text("op"))?,
            first: v.get("first").map(read_value).unwrap_or(Value::Blank),
            second: v.get("second").filter(|s| !s.is_null()).map(read_value),
        },
        "text" => Kind::Text {
            mode: item_of(&TEXTS, text("mode"))?,
            needle: text("needle").unwrap_or_default().to_owned(),
        },
        "blank" => Kind::Blank {
            blank: flag("blank"),
        },
        "error" => Kind::Error {
            error: flag("error"),
        },
        "date" => Kind::DatePeriod(item_of(&PERIODS, text("period"))?),
        "rank" => Kind::Rank {
            from_top: flag("top"),
            count: u32::try_from(v.get("count").and_then(Json::as_u64).unwrap_or(10)).ok()?,
            percent: flag("percent"),
        },
        "average" => Kind::Average {
            above: flag("above"),
            inclusive: flag("inclusive"),
        },
        "duplicate" => Kind::Duplicate {
            duplicate: flag("duplicate"),
        },
        "formula" => Kind::Formula {
            source: text("source")?.to_owned(),
        },
        "dataBar" => {
            let defaults = DataBar::default();
            return Some(RuleKind::DataBar(DataBar {
                min: v.get("min").and_then(read_bound).unwrap_or(Bound::AutoMin),
                max: v.get("max").and_then(read_bound).unwrap_or(Bound::AutoMax),
                fill_color: v
                    .get("fill")
                    .and_then(read_colour)
                    .unwrap_or(defaults.fill_color),
                negative_color: v
                    .get("negative")
                    .and_then(read_colour)
                    .unwrap_or(defaults.negative_color),
                show_negative_axis: flag("negativeAxis"),
                axis_color: v
                    .get("axis")
                    .and_then(read_colour)
                    .unwrap_or(defaults.axis_color),
                border_color: v.get("border").and_then(read_colour),
                direction_ltr: v.get("ltr").and_then(Json::as_bool).unwrap_or(true),
            }));
        }
        "colorScale" => {
            let points = v
                .get("points")?
                .as_array()?
                .iter()
                .filter_map(|p| {
                    Some(ColorScalePoint {
                        bound: read_bound(p.get("bound")?)?,
                        color: read_colour(p.get("color")?)?,
                    })
                })
                .collect();
            let scale = ColorScale { points };
            return scale.is_valid().then_some(RuleKind::ColorScale(scale));
        }
        "iconSet" => {
            let thresholds = v
                .get("thresholds")?
                .as_array()?
                .iter()
                .filter_map(|t| {
                    Some(IconThreshold {
                        bound: read_bound(t.get("bound")?)?,
                        inclusive: t.get("inclusive").and_then(Json::as_bool).unwrap_or(true),
                    })
                })
                .collect();
            return Some(RuleKind::IconSet(IconSet {
                kind: item_of(&ICONS, text("set"))?,
                thresholds,
                reverse: flag("reverse"),
                show_value: v.get("showValue").and_then(Json::as_bool).unwrap_or(true),
            }));
        }
        _ => return None,
    };
    Some(RuleKind::Condition(condition))
}

fn effect(e: &Effect) -> Json {
    let underline = e.underline.map(|u| match u {
        Underline::None => "none",
        Underline::Single => "single",
        Underline::Double => "double",
        Underline::SingleAccounting => "singleAccounting",
        Underline::DoubleAccounting => "doubleAccounting",
    });
    json!({
        "fill": e.fill.as_ref().map(colour),
        "font": e.font_colour.as_ref().map(colour),
        "bold": e.bold,
        "italic": e.italic,
        "strike": e.strike,
        "underline": underline,
        "numFmt": e.num_fmt.as_ref().map(|f| f.0.to_string()),
    })
}

fn read_effect(v: &Json) -> Effect {
    let flag = |key: &str| v.get(key).and_then(Json::as_bool);
    Effect {
        fill: v.get("fill").and_then(read_colour),
        font_colour: v.get("font").and_then(read_colour),
        bold: flag("bold"),
        italic: flag("italic"),
        strike: flag("strike"),
        underline: v.get("underline").and_then(Json::as_str).map(|u| match u {
            "single" => Underline::Single,
            "double" => Underline::Double,
            "singleAccounting" => Underline::SingleAccounting,
            "doubleAccounting" => Underline::DoubleAccounting,
            _ => Underline::None,
        }),
        borders: None,
        num_fmt: v
            .get("numFmt")
            .and_then(Json::as_str)
            .map(|code| NumFmt(std::sync::Arc::from(code))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_survive_encoding_and_decoding() {
        let mut book = Workbook::default();
        let id = book.sheets()[0].id();
        let rule = |kind, fill| Rule {
            ranges: vec!["A2:H16".parse().unwrap()],
            kind,
            effect: Effect {
                fill: Some(Color::Rgb(fill)),
                bold: Some(true),
                ..Effect::default()
            },
            stop_if_true: false,
        };
        let sheet = book.sheet_mut(id).unwrap();
        sheet.cf_rules.add(rule(
            RuleKind::Condition(Kind::Formula {
                source: "$H2>=7".to_owned(),
            }),
            0xC6EFCE,
        ));
        sheet.cf_rules.add(rule(
            RuleKind::Condition(Kind::Comparison {
                op: Compare::Between,
                first: Value::Number(1.0),
                second: Some(Value::Number(5.0)),
            }),
            0xFFC7CE,
        ));
        sheet
            .cf_rules
            .add(rule(RuleKind::ColorScale(ColorScale::three_point()), 0));
        let expected = sheet.cf_rules.clone();
        let text = encode(&book).unwrap();
        book.sheet_mut(id).unwrap().cf_rules = Rules::default();
        decode(&mut book, &text);
        assert_eq!(book.sheet(id).unwrap().cf_rules, expected);
    }

    #[test]
    fn a_book_without_rules_writes_nothing() {
        assert!(encode(&Workbook::default()).is_none());
    }
}

/// A sheet's rules in the form Excel stores them, colours resolved against the theme. Rules
/// Excel has no equivalent for (date periods) are left to the `_vc_cf` copy.
pub fn file_rules(
    sheet: &vietcell_model::sheet::Sheet,
    theme: &vietcell_core::style::Theme,
) -> Vec<vietcell_io::FileConditional> {
    use vietcell_io::{FileCfOp, FileCfTest, FileConditional};
    let rgb = |c: &Color| c.resolve(theme);
    let text_of = |v: &Value| match v {
        Value::Number(n) => n.to_string(),
        Value::Text(t) => t.to_string(),
        Value::Logical(b) => {
            if *b {
                "TRUE".to_owned()
            } else {
                "FALSE".to_owned()
            }
        }
        _ => String::new(),
    };
    let mut out = Vec::new();
    for (_, rule) in sheet.cf_rules.iter() {
        let test = match &rule.kind {
            RuleKind::Condition(k) => match k {
                Kind::Comparison { op, first, second } => FileCfTest::Cell {
                    op: match op {
                        Compare::Greater => FileCfOp::Greater,
                        Compare::GreaterOrEqual => FileCfOp::GreaterOrEqual,
                        Compare::Less => FileCfOp::Less,
                        Compare::LessOrEqual => FileCfOp::LessOrEqual,
                        Compare::Equal => FileCfOp::Equal,
                        Compare::NotEqual => FileCfOp::NotEqual,
                        Compare::Between => FileCfOp::Between,
                        Compare::NotBetween => FileCfOp::NotBetween,
                    },
                    first: text_of(first),
                    second: second.as_ref().map(text_of),
                },
                Kind::Text { mode, needle } => match mode {
                    TextMatch::Equals => FileCfTest::Cell {
                        op: FileCfOp::Equal,
                        first: needle.clone(),
                        second: None,
                    },
                    TextMatch::Contains => FileCfTest::Text {
                        mode: 0,
                        needle: needle.clone(),
                    },
                    TextMatch::NotContains => FileCfTest::Text {
                        mode: 1,
                        needle: needle.clone(),
                    },
                    TextMatch::BeginsWith => FileCfTest::Text {
                        mode: 2,
                        needle: needle.clone(),
                    },
                    TextMatch::EndsWith => FileCfTest::Text {
                        mode: 3,
                        needle: needle.clone(),
                    },
                },
                Kind::Blank { blank } => FileCfTest::Blank(*blank),
                Kind::Error { error } => FileCfTest::Error(*error),
                Kind::Rank {
                    from_top,
                    count,
                    percent,
                } => FileCfTest::Top {
                    top: *from_top,
                    count: *count,
                    percent: *percent,
                },
                Kind::Average { above, inclusive } => FileCfTest::Average {
                    above: *above,
                    inclusive: *inclusive,
                },
                Kind::Duplicate { duplicate } => FileCfTest::Duplicate(*duplicate),
                Kind::Formula { source } => {
                    // Excel stores rule formulas in its own notation (commas, dot decimals).
                    let body = source.trim_start_matches('=');
                    let canonical = crate::calculation::parse_entry(body, false)
                        .or_else(|_| crate::calculation::parse_entry(body, true))
                        .unwrap_or_else(|_| body.to_owned());
                    FileCfTest::Formula(canonical)
                }
                _ => continue,
            },
            RuleKind::ColorScale(scale) => {
                FileCfTest::ColorScale(scale.points.iter().filter_map(|p| rgb(&p.color)).collect())
            }
            RuleKind::DataBar(bar) => {
                FileCfTest::DataBar(rgb(&bar.fill_color).unwrap_or([99, 142, 198]))
            }
            RuleKind::IconSet(set) => FileCfTest::IconSet {
                count: set.kind.count(),
                arrows: matches!(
                    set.kind,
                    IconSetKind::ThreeArrows | IconSetKind::FourArrows | IconSetKind::FiveArrows
                ),
                reverse: set.reverse,
            },
        };
        out.push(FileConditional {
            ranges: rule.ranges.clone(),
            test,
            fill: rule.effect.fill.as_ref().and_then(rgb),
            font: rule.effect.font_colour.as_ref().and_then(rgb),
            bold: rule.effect.bold == Some(true),
            italic: rule.effect.italic == Some(true),
            stop: rule.stop_if_true,
        });
    }
    out
}
