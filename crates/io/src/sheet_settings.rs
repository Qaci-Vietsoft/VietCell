//! Data validation, the sheet view and outline levels of an XLSX worksheet.
//!
//! The reader never fails a whole file over one of these settings: an entry it cannot
//! interpret is skipped and reported with the sheet and the range or line it covered. The
//! writer reports every rule it cannot express in the format instead of dropping it.
use crate::array_metadata::attrs;
use crate::{
    Error, FileErrorStyle, FileOutline, FileOutlineLine, FileSheetView, FileValidation,
    FileValidationRule, Warning, WarningKind,
};
use quick_xml::{Reader, events::Event};
use std::collections::BTreeMap;
use vietcell_core::addr::{CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr, a1::column_letters};
use vietcell_i18n::t;

/// The deepest outline level the file format can store.
pub(crate) const MAX_OUTLINE_LEVEL: u8 = 7;
/// Rules on one sheet, the most Excel accepts.
const MAX_VALIDATIONS: usize = 65_534;
/// Outline entries on one sheet, the same budget as the other axis metadata.
pub(crate) const MAX_OUTLINE_LINES: usize = 100_000;
/// Excel's limits on the text of a rule.
const TITLE_LIMIT: usize = 32;
const MESSAGE_LIMIT: usize = 255;
const LIST_LIMIT: usize = 255;

pub(crate) const UNREADABLE_RULE: &str =
    t!("A data validation rule could not be read and was skipped");
pub(crate) const UNREADABLE_OUTLINE: &str =
    t!("An outline level could not be read and was ignored");
pub(crate) const UNWRITABLE_RULE: &str =
    t!("A data validation rule cannot be stored in XLSX and was not saved");
pub(crate) const SHORTENED_MESSAGE: &str =
    t!("A data validation message was shortened to the XLSX length limit");

fn bad(e: impl std::fmt::Display) -> Error {
    Error::Corrupt(e.to_string())
}

/// What one worksheet part says about validation, its view and its outline.
#[derive(Default)]
pub(crate) struct Settings {
    pub validations: Vec<FileValidation>,
    pub view: FileSheetView,
    pub outline: FileOutline,
}

/// A flag attribute, with the schema default when it is absent or unrecognised.
fn flag(a: &BTreeMap<String, String>, key: &str, default: bool) -> bool {
    match a.get(key).map(String::as_str) {
        Some("1" | "true") => true,
        Some("0" | "false") => false,
        _ => default,
    }
}

fn located(sheet: &str, what: &str) -> String {
    if what.is_empty() {
        sheet.to_owned()
    } else {
        format!("{sheet}!{what}")
    }
}

fn warn(warnings: &mut Vec<Warning>, kind: WarningKind, key: &'static str, location: String) {
    warnings.push(Warning {
        location,
        kind,
        detail_key: key,
    });
}

/// An outline level attribute: `Ok(0)` when absent, `Err` when it is not a level 0..=7.
fn outline_level(a: &BTreeMap<String, String>) -> Result<u8, ()> {
    match a.get("outlineLevel") {
        None => Ok(0),
        Some(text) => match text.trim().parse::<u8>() {
            Ok(level) if level <= MAX_OUTLINE_LEVEL => Ok(level),
            _ => Err(()),
        },
    }
}

fn column_span(first: u32, last: u32) -> String {
    let a = column_letters(first).unwrap_or_default();
    let b = column_letters(last).unwrap_or_default();
    format!("{a}:{b}")
}

/// A rule whose formulas are still being read.
struct Pending {
    attrs: BTreeMap<String, String>,
    formula1: Option<String>,
    formula2: Option<String>,
    sqref: Option<String>,
}

fn text_of(
    reader: &mut Reader<&[u8]>,
    tag: &quick_xml::events::BytesStart<'_>,
) -> Result<String, Error> {
    let text = reader.read_text(tag.name()).map_err(bad)?;
    Ok(quick_xml::escape::unescape(&text)
        .map_err(bad)?
        .into_owned())
}

pub(crate) fn read(
    content: &str,
    sheet: &str,
    warnings: &mut Vec<Warning>,
) -> Result<Settings, Error> {
    let mut out = Settings::default();
    let mut reader = Reader::from_str(content);
    let mut views = 0usize;
    let mut in_first_view = false;
    let mut pending: Option<Pending> = None;
    let mut next_row = 1u32;
    loop {
        let event = reader.read_event().map_err(bad)?;
        let (tag, start) = match event {
            Event::Start(tag) => (tag, true),
            Event::Empty(tag) => (tag, false),
            Event::End(tag) => {
                match tag.local_name().as_ref() {
                    "sheetView" => in_first_view = false,
                    "dataValidation" => {
                        if let Some(rule) = pending.take() {
                            finish(rule, sheet, &mut out.validations, warnings)?;
                        }
                    }
                    _ => {}
                }
                continue;
            }
            Event::Eof => break,
            _ => continue,
        };
        let name = tag.local_name();
        match name.as_ref() {
            "outlinePr" => {
                let a = attrs(&tag)?;
                out.outline.summary_below = flag(&a, "summaryBelow", true);
                out.outline.summary_right = flag(&a, "summaryRight", true);
            }
            "sheetView" => {
                views += 1;
                if views == 1 {
                    let a = attrs(&tag)?;
                    out.view.gridlines = flag(&a, "showGridLines", true);
                    out.view.headings = flag(&a, "showRowColHeaders", true);
                    if let Some(zoom) = a
                        .get("zoomScale")
                        .and_then(|z| z.trim().parse::<u16>().ok())
                        .filter(|z| (10..=400).contains(z))
                    {
                        out.view.zoom = zoom;
                    }
                    in_first_view = start;
                }
            }
            "pane" if in_first_view => {
                let a = attrs(&tag)?;
                (out.view.frozen_rows, out.view.frozen_cols) = pane(&a);
            }
            "row" => {
                let a = attrs(&tag)?;
                let index = match a.get("r") {
                    Some(r) => match r.trim().parse::<u32>() {
                        Ok(n) if (1..=MAX_ROW).contains(&n) => n,
                        _ => continue,
                    },
                    None => next_row,
                };
                next_row = index.saturating_add(1);
                let level = match outline_level(&a) {
                    Ok(level) => level,
                    Err(()) => {
                        warn(
                            warnings,
                            WarningKind::Unreadable,
                            UNREADABLE_OUTLINE,
                            located(sheet, &format!("{index}:{index}")),
                        );
                        0
                    }
                };
                let collapsed = flag(&a, "collapsed", false);
                if level > 0 || collapsed {
                    out.outline.rows.push(FileOutlineLine {
                        index,
                        level,
                        collapsed,
                    });
                }
            }
            "col" => {
                let a = attrs(&tag)?;
                let bound = |key: &str| {
                    a.get(key)
                        .and_then(|s| s.trim().parse::<u32>().ok())
                        .filter(|n| (1..=MAX_COLUMN).contains(n))
                };
                let (Some(first), Some(last)) = (bound("min"), bound("max")) else {
                    continue;
                };
                if first > last {
                    continue;
                }
                let level = match outline_level(&a) {
                    Ok(level) => level,
                    Err(()) => {
                        warn(
                            warnings,
                            WarningKind::Unreadable,
                            UNREADABLE_OUTLINE,
                            located(sheet, &column_span(first, last)),
                        );
                        0
                    }
                };
                let collapsed = flag(&a, "collapsed", false);
                if level > 0 || collapsed {
                    for index in first..=last {
                        out.outline.columns.push(FileOutlineLine {
                            index,
                            level,
                            collapsed,
                        });
                        if out.outline.columns.len() > MAX_OUTLINE_LINES {
                            break;
                        }
                    }
                }
            }
            "dataValidation" => {
                let rule = Pending {
                    attrs: attrs(&tag)?,
                    formula1: None,
                    formula2: None,
                    sqref: None,
                };
                if start {
                    pending = Some(rule);
                } else {
                    finish(rule, sheet, &mut out.validations, warnings)?;
                }
            }
            "formula1" | "formula2" | "sqref" if pending.is_some() => {
                let text = if start {
                    text_of(&mut reader, &tag)?
                } else {
                    String::new()
                };
                if let Some(rule) = pending.as_mut() {
                    match name.as_ref() {
                        "formula1" => rule.formula1 = Some(text),
                        "formula2" => rule.formula2 = Some(text),
                        _ => rule.sqref = Some(text),
                    }
                }
            }
            _ => {}
        }
        if out.outline.rows.len() + out.outline.columns.len() > MAX_OUTLINE_LINES {
            return Err(Error::Limit("100000 outline entries per sheet"));
        }
    }
    Ok(out)
}

/// Frozen rows and columns from a `<pane>`. A frozen pane counts lines; a split pane measures
/// twips, so its position is taken from the first cell of the lower-right pane.
fn pane(a: &BTreeMap<String, String>) -> (u32, u32) {
    let split = |key: &str| {
        a.get(key)
            .and_then(|s| s.trim().parse::<f64>().ok())
            .filter(|n| n.is_finite() && *n > 0.0)
    };
    let (x, y) = (split("xSplit"), split("ySplit"));
    let frozen = matches!(
        a.get("state").map(String::as_str),
        Some("frozen" | "frozenSplit")
    );
    if frozen {
        let lines = |n: Option<f64>, limit: u32| {
            n.map(|n| n.round())
                .filter(|n| *n < f64::from(limit))
                .map_or(0, |n| n as u32)
        };
        return (lines(y, MAX_ROW), lines(x, MAX_COLUMN));
    }
    let Some(top_left) = a
        .get("topLeftCell")
        .and_then(|s| s.trim().replace('$', "").parse::<CellAddr>().ok())
    else {
        return (0, 0);
    };
    (
        if y.is_some() { top_left.row() - 1 } else { 0 },
        if x.is_some() {
            top_left.column() - 1
        } else {
            0
        },
    )
}

/// Turns a rule read from the file into a [`FileValidation`], or skips it with a warning.
fn finish(
    rule: Pending,
    sheet: &str,
    out: &mut Vec<FileValidation>,
    warnings: &mut Vec<Warning>,
) -> Result<(), Error> {
    let sqref = rule
        .attrs
        .get("sqref")
        .cloned()
        .or(rule.sqref.clone())
        .unwrap_or_default();
    let sqref = sqref.split_whitespace().collect::<Vec<_>>().join(" ");
    match interpret(&rule, &sqref) {
        Some(validation) => {
            if out.len() >= MAX_VALIDATIONS {
                return Err(Error::Limit("65534 data validation rules per sheet"));
            }
            out.push(validation);
        }
        None => warn(
            warnings,
            WarningKind::Unreadable,
            UNREADABLE_RULE,
            located(sheet, &sqref),
        ),
    }
    Ok(())
}

fn number(text: Option<&String>) -> Option<f64> {
    let text = text?.trim();
    let text = text.strip_prefix('=').unwrap_or(text).trim();
    text.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// Inclusive bounds from an operator and its operands, when the model can hold them.
/// `whole` says the values are integers, so strict comparisons have an exact inclusive form.
fn bounds(rule: &Pending, whole: bool) -> Option<(Option<f64>, Option<f64>)> {
    if rule.formula1.as_ref().is_none_or(|f| f.trim().is_empty()) && rule.formula2.is_none() {
        // No operand at all: VietCell writes an unbounded rule this way.
        return Some((None, None));
    }
    let first = number(rule.formula1.as_ref())?;
    match rule.attrs.get("operator").map_or("between", String::as_str) {
        "between" => Some((Some(first), Some(number(rule.formula2.as_ref())?))),
        "equal" => Some((Some(first), Some(first))),
        "greaterThanOrEqual" => Some((Some(first), None)),
        "lessThanOrEqual" => Some((None, Some(first))),
        "greaterThan" if whole => Some((Some(first.floor() + 1.0), None)),
        "lessThan" if whole => Some((None, Some(first.ceil() - 1.0))),
        _ => None,
    }
}

fn length(n: Option<f64>) -> Option<Option<u32>> {
    match n {
        None => Some(None),
        Some(n) if n >= 0.0 && n.fract() == 0.0 && n <= f64::from(u32::MAX) => Some(Some(n as u32)),
        Some(_) => None,
    }
}

/// A list formula: a quoted, comma-separated list, or a range on the same sheet.
fn list(text: &str) -> Option<FileValidationRule> {
    let text = text.trim();
    if let Some(inner) = text
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
    {
        let inner = inner.replace("\"\"", "\"");
        return Some(FileValidationRule::List(
            inner.split(',').map(str::to_owned).collect(),
        ));
    }
    let text = text.strip_prefix('=').unwrap_or(text);
    if text.contains('!') {
        return None;
    }
    text.replace('$', "")
        .parse::<RangeAddr>()
        .ok()
        .map(FileValidationRule::Range)
}

fn interpret(rule: &Pending, sqref: &str) -> Option<FileValidation> {
    let ranges = sqref
        .split(' ')
        .filter(|s| !s.is_empty())
        .map(|s| s.replace('$', "").parse::<RangeAddr>().ok())
        .collect::<Option<Vec<_>>>()?;
    if ranges.is_empty() {
        return None;
    }
    let a = &rule.attrs;
    let kind = match a.get("type").map_or("none", String::as_str) {
        "list" => list(rule.formula1.as_deref()?)?,
        "custom" => {
            let formula = rule.formula1.as_deref()?.trim();
            let formula = formula.strip_prefix('=').unwrap_or(formula);
            if formula.is_empty() {
                return None;
            }
            FileValidationRule::Custom(formula.to_owned())
        }
        "whole" => {
            let (min, max) = bounds(rule, true)?;
            FileValidationRule::Whole { min, max }
        }
        "decimal" => {
            let (min, max) = bounds(rule, false)?;
            FileValidationRule::Decimal { min, max }
        }
        "date" => {
            let (min, max) = bounds(rule, false)?;
            FileValidationRule::Date { min, max }
        }
        "time" => {
            let (min, max) = bounds(rule, false)?;
            FileValidationRule::Time { min, max }
        }
        "textLength" => {
            let (min, max) = bounds(rule, true)?;
            FileValidationRule::TextLength {
                min: length(min)?,
                max: length(max)?,
            }
        }
        // `none` (a prompt without a rule) and unknown types have no VietCell form.
        _ => return None,
    };
    let text = |key: &str| a.get(key).cloned().unwrap_or_default();
    // Excel accepts any entry when the error alert is off; information is the closest style
    // that never refuses a value.
    let error_style = if !flag(a, "showErrorMessage", false) {
        FileErrorStyle::Information
    } else {
        match a.get("errorStyle").map(String::as_str) {
            Some("warning") => FileErrorStyle::Warning,
            Some("information") => FileErrorStyle::Information,
            _ => FileErrorStyle::Stop,
        }
    };
    Some(FileValidation {
        ranges,
        rule: kind,
        error_style,
        error_title: text("errorTitle"),
        error_message: text("error"),
        show_input: flag(a, "showInputMessage", false),
        input_title: text("promptTitle"),
        input_message: text("prompt"),
        // `showDropDown="1"` hides the in-cell arrow.
        show_dropdown: !flag(a, "showDropDown", false),
    })
}

/// A bound written as a formula operand.
fn operand(n: f64) -> String {
    n.to_string()
}

fn absolute(range: RangeAddr) -> Result<String, Error> {
    let cell = |row: u32, column: u32| -> Result<String, Error> {
        Ok(format!("${}${row}", column_letters(column).map_err(bad)?))
    };
    let first = cell(range.top_row(), range.left_column())?;
    if range.is_single_cell() {
        return Ok(first);
    }
    Ok(format!(
        "{first}:{}",
        cell(range.bottom_row(), range.right_column())?
    ))
}

/// Operator and operands for inclusive bounds; no operator when the rule is unbounded.
fn operands(min: Option<String>, max: Option<String>) -> (Option<&'static str>, Vec<String>) {
    match (min, max) {
        (Some(a), Some(b)) => (Some("between"), vec![a, b]),
        (Some(a), None) => (Some("greaterThanOrEqual"), vec![a]),
        (None, Some(b)) => (Some("lessThanOrEqual"), vec![b]),
        (None, None) => (None, Vec::new()),
    }
}

fn shortened(text: &str, limit: usize, location: &str, warnings: &mut Vec<Warning>) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    if !warnings
        .iter()
        .any(|w| w.detail_key == SHORTENED_MESSAGE && w.location == location)
    {
        warn(
            warnings,
            WarningKind::Loss,
            SHORTENED_MESSAGE,
            location.to_owned(),
        );
    }
    text.chars().take(limit).collect()
}

/// The `<dataValidations>` element for a sheet, empty when it has no rule the format can hold.
/// Every rule left out or shortened is reported in `warnings`.
pub(crate) fn validations_xml(
    sheet: &str,
    rules: &[FileValidation],
    warnings: &mut Vec<Warning>,
) -> Result<Vec<u8>, Error> {
    use quick_xml::{
        Writer,
        events::{BytesEnd, BytesStart, BytesText},
    };
    if rules.len() > MAX_VALIDATIONS {
        return Err(Error::Limit("65534 data validation rules per sheet"));
    }
    let mut written = Vec::new();
    for rule in rules {
        // `sqref` takes plain references; anchors mean nothing for the cells a rule covers.
        let sqref = rule
            .ranges
            .iter()
            .map(|r| r.to_a1().replace('$', ""))
            .collect::<Vec<_>>()
            .join(" ");
        let location = located(sheet, &sqref);
        let bound = |n: Option<f64>| -> Result<Option<String>, ()> {
            match n {
                Some(n) if !n.is_finite() => Err(()),
                other => Ok(other.map(operand)),
            }
        };
        let shape: Result<(&str, Option<&str>, Vec<String>), ()> = match &rule.rule {
            FileValidationRule::List(items) => {
                let joined = items.join(",");
                if items.is_empty()
                    || items.iter().any(|i| i.contains(','))
                    || joined.chars().count() > LIST_LIMIT
                {
                    Err(())
                } else {
                    Ok((
                        "list",
                        None,
                        vec![format!("\"{}\"", joined.replace('"', "\"\""))],
                    ))
                }
            }
            FileValidationRule::Range(source) => Ok(("list", None, vec![absolute(*source)?])),
            FileValidationRule::Custom(formula) => {
                let formula = formula.strip_prefix('=').unwrap_or(formula);
                if formula.trim().is_empty() {
                    Err(())
                } else {
                    Ok(("custom", None, vec![formula.to_owned()]))
                }
            }
            FileValidationRule::Whole { min, max }
            | FileValidationRule::Decimal { min, max }
            | FileValidationRule::Date { min, max }
            | FileValidationRule::Time { min, max } => {
                let kind = match &rule.rule {
                    FileValidationRule::Whole { .. } => "whole",
                    FileValidationRule::Decimal { .. } => "decimal",
                    FileValidationRule::Date { .. } => "date",
                    _ => "time",
                };
                bound(*min).and_then(|a| {
                    bound(*max).map(|b| {
                        let (op, formulas) = operands(a, b);
                        (kind, op, formulas)
                    })
                })
            }
            FileValidationRule::TextLength { min, max } => {
                let (op, formulas) =
                    operands(min.map(|n| n.to_string()), max.map(|n| n.to_string()));
                Ok(("textLength", op, formulas))
            }
        };
        let (Ok((kind, operator, formulas)), false) = (shape, rule.ranges.is_empty()) else {
            warn(
                warnings,
                WarningKind::Loss,
                UNWRITABLE_RULE,
                location.clone(),
            );
            continue;
        };
        let mut tag = BytesStart::new("dataValidation");
        tag.push_attribute(("type", kind));
        match rule.error_style {
            FileErrorStyle::Stop => {}
            FileErrorStyle::Warning => tag.push_attribute(("errorStyle", "warning")),
            FileErrorStyle::Information => tag.push_attribute(("errorStyle", "information")),
        }
        if let Some(operator) = operator {
            tag.push_attribute(("operator", operator));
        }
        tag.push_attribute(("allowBlank", "1"));
        if !rule.show_dropdown {
            // The attribute's name says the opposite of what it does: "1" hides the arrow.
            tag.push_attribute(("showDropDown", "1"));
        }
        if rule.show_input {
            tag.push_attribute(("showInputMessage", "1"));
        }
        tag.push_attribute(("showErrorMessage", "1"));
        for (key, value, limit) in [
            ("errorTitle", &rule.error_title, TITLE_LIMIT),
            ("error", &rule.error_message, MESSAGE_LIMIT),
            ("promptTitle", &rule.input_title, TITLE_LIMIT),
            ("prompt", &rule.input_message, MESSAGE_LIMIT),
        ] {
            if !value.is_empty() {
                let value = shortened(value, limit, &location, warnings);
                tag.push_attribute((key, value.as_str()));
            }
        }
        tag.push_attribute(("sqref", sqref.as_str()));
        written.push((tag, formulas));
    }
    if written.is_empty() {
        return Ok(Vec::new());
    }
    let mut xml = Writer::new(Vec::new());
    let mut list = BytesStart::new("dataValidations");
    list.push_attribute(("count", written.len().to_string().as_str()));
    xml.write_event(Event::Start(list)).map_err(bad)?;
    for (tag, formulas) in written {
        if formulas.is_empty() {
            xml.write_event(Event::Empty(tag)).map_err(bad)?;
            continue;
        }
        xml.write_event(Event::Start(tag)).map_err(bad)?;
        for (name, formula) in ["formula1", "formula2"].into_iter().zip(&formulas) {
            xml.write_event(Event::Start(BytesStart::new(name)))
                .map_err(bad)?;
            xml.write_event(Event::Text(BytesText::new(formula)))
                .map_err(bad)?;
            xml.write_event(Event::End(BytesEnd::new(name)))
                .map_err(bad)?;
        }
        xml.write_event(Event::End(BytesEnd::new("dataValidation")))
            .map_err(bad)?;
    }
    xml.write_event(Event::End(BytesEnd::new("dataValidations")))
        .map_err(bad)?;
    Ok(xml.into_inner())
}

/// Worksheet elements that follow `<dataValidations>` in the schema's fixed order.
pub(crate) fn follows_validations(local_name: &str) -> bool {
    matches!(
        local_name,
        "hyperlinks"
            | "printOptions"
            | "pageMargins"
            | "pageSetup"
            | "headerFooter"
            | "rowBreaks"
            | "colBreaks"
            | "customProperties"
            | "cellWatches"
            | "ignoredErrors"
            | "smartTags"
            | "drawing"
            | "legacyDrawing"
            | "legacyDrawingHF"
            | "drawingHF"
            | "picture"
            | "oleObjects"
            | "controls"
            | "webPublishItems"
            | "tableParts"
            | "extLst"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(inner: &str) -> String {
        format!("<worksheet>{inner}</worksheet>")
    }

    #[test]
    fn a_split_pane_uses_the_first_cell_of_the_lower_right_pane() {
        let mut warnings = Vec::new();
        let read = read(
            &sheet(
                r#"<sheetViews><sheetView workbookViewId="0"><pane xSplit="2400" ySplit="1800" topLeftCell="C5" state="split"/></sheetView></sheetViews>"#,
            ),
            "S",
            &mut warnings,
        )
        .unwrap();
        assert_eq!((read.view.frozen_rows, read.view.frozen_cols), (4, 2));
        assert!(warnings.is_empty());
    }

    #[test]
    fn written_rules_read_back_unchanged() {
        let rules = vec![
            FileValidation {
                ranges: vec!["A1:A4".parse().unwrap(), "C2".parse().unwrap()],
                rule: FileValidationRule::List(vec!["a \"b\"".into(), "c".into()]),
                error_style: FileErrorStyle::Warning,
                error_title: "T".into(),
                error_message: "M".into(),
                show_input: true,
                input_title: "I".into(),
                input_message: "P".into(),
                show_dropdown: false,
            },
            FileValidation {
                ranges: vec!["B1:B4".parse().unwrap()],
                rule: FileValidationRule::Whole {
                    min: None,
                    max: Some(10.0),
                },
                error_style: FileErrorStyle::Stop,
                error_title: String::new(),
                error_message: String::new(),
                show_input: false,
                input_title: String::new(),
                input_message: String::new(),
                show_dropdown: true,
            },
            FileValidation {
                ranges: vec!["D1".parse().unwrap()],
                rule: FileValidationRule::TextLength {
                    min: None,
                    max: None,
                },
                error_style: FileErrorStyle::Information,
                error_title: String::new(),
                error_message: String::new(),
                show_input: false,
                input_title: String::new(),
                input_message: String::new(),
                show_dropdown: true,
            },
            FileValidation {
                ranges: vec!["E1:E9".parse().unwrap()],
                rule: FileValidationRule::Range("G1:G3".parse().unwrap()),
                error_style: FileErrorStyle::Stop,
                error_title: String::new(),
                error_message: String::new(),
                show_input: false,
                input_title: String::new(),
                input_message: String::new(),
                show_dropdown: true,
            },
        ];
        let mut losses = Vec::new();
        let xml = validations_xml("S", &rules, &mut losses).unwrap();
        assert!(losses.is_empty());
        let mut warnings = Vec::new();
        let back = read(
            &sheet(std::str::from_utf8(&xml).unwrap()),
            "S",
            &mut warnings,
        )
        .unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(back.validations, rules);
    }

    #[test]
    fn a_rule_the_format_cannot_hold_is_reported_as_loss() {
        let rule = FileValidation {
            ranges: vec!["A1".parse().unwrap()],
            rule: FileValidationRule::List(vec!["1,5".into(), "2".into()]),
            error_style: FileErrorStyle::Stop,
            error_title: "x".repeat(40),
            error_message: String::new(),
            show_input: false,
            input_title: String::new(),
            input_message: String::new(),
            show_dropdown: true,
        };
        let mut losses = Vec::new();
        let xml = validations_xml("Trang", &[rule], &mut losses).unwrap();
        assert!(xml.is_empty());
        assert_eq!(losses.len(), 1);
        assert_eq!(losses[0].detail_key, UNWRITABLE_RULE);
        assert_eq!(losses[0].location, "Trang!A1");
    }
}
