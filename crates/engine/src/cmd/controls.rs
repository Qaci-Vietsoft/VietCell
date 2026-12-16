//! Checkbox cell controls (`insert.checkbox`, `cell.toggleCheckbox`) and list dropdown
//! validation (`data.validation`), adapted from GridCraft (`4e8fe95d`) under MIT.
use super::*;
use crate::cmd::outcome::Warning;
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    style::{HAlign, NumFmt},
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::CellContent,
    sheet::Sheet,
    validation::{ErrorStyle, Validation, ValidationKind, ValidationMessage},
};

const MAX_CHECKBOX_CELLS: u64 = 100_000;

const CHECKBOX_PARAMS: &[ParamSpec] = &[ParamSpec::optional(
    "range",
    ParamKind::Text,
    t!("Ranges to format as checkboxes; empty uses the selection"),
    "",
)];

const TOGGLE_PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "cell",
    ParamKind::Cell,
    t!("Checkbox cell to toggle"),
)];

const VALIDATION_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional(
        "range",
        ParamKind::Text,
        t!("Ranges to validate; empty uses the selection"),
        "",
    ),
    ParamSpec::choice(
        "kind",
        t!("Validation rule kind"),
        &[
            "list", "any", "clear", "integer", "decimal", "date", "time", "length", "custom",
        ],
        Some("list"),
    ),
    ParamSpec::optional(
        "items",
        ParamKind::Text,
        t!("Comma-separated list items or cell range"),
        "",
    ),
    ParamSpec::optional(
        "min",
        ParamKind::Text,
        t!("Lower bound (integer, decimal, date, time or length rules)"),
        "",
    ),
    ParamSpec::optional(
        "max",
        ParamKind::Text,
        t!("Upper bound (integer, decimal, date, time or length rules)"),
        "",
    ),
    ParamSpec::optional(
        "formula",
        ParamKind::Text,
        t!("Formula a custom rule must evaluate as true"),
        "",
    ),
    ParamSpec::choice(
        "mode",
        t!("Action on invalid entry"),
        &["stop", "warning", "info"],
        Some("stop"),
    ),
];

/// Reads an optional numeric bound (`min`/`max`), accepting a plain number, a date or a time in
/// the Vietnamese locale's conventions. Blank means "no bound".
fn parse_bound(p: &ValidatedParams, name: &str) -> Result<Option<f64>, Outcome> {
    let text = p.text(name).map(|v| v.value().trim()).unwrap_or("");
    if text.is_empty() {
        return Ok(None);
    }
    match vietcell_core::typed_input::resolve(
        text,
        vietcell_core::typed_input::EntryConventions::VIETNAMESE,
    ) {
        vietcell_core::typed_input::TypedEntry::Value {
            value: Value::Number(n),
            ..
        } => Ok(Some(n)),
        _ => Err(Outcome::failed_with(
            t!("{bound} is not a valid number: {text}"),
            [("bound", name.to_owned()), ("text", text.to_owned())],
        )),
    }
}

/// Reads an optional integer bound (`min`/`max`) for a text-length rule.
fn parse_length_bound(p: &ValidatedParams, name: &str) -> Result<Option<u32>, Outcome> {
    let text = p.text(name).map(|v| v.value().trim()).unwrap_or("");
    if text.is_empty() {
        return Ok(None);
    }
    text.parse::<u32>().map(Some).map_err(|_| {
        Outcome::failed_with(
            t!("{bound} is not a valid whole number: {text}"),
            [("bound", name.to_owned()), ("text", text.to_owned())],
        )
    })
}

/// Whether a cell is styled as a checkbox (`num_fmt == "checkbox"`).
pub fn is_checkbox_cell(book: &Workbook, sheet: &Sheet, addr: CellAddr) -> bool {
    let style_id = sheet.cells.get(addr).style;
    book.styles.get(style_id).num_fmt.as_str() == "checkbox"
}

fn target_areas(w: &dyn Workspace, p: &ValidatedParams) -> Result<Vec<RangeAddr>, Outcome> {
    let Some(selection) = w.selection() else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let text = p.text("range").map(|v| v.value().trim()).unwrap_or("");
    if text.is_empty() {
        return Ok(if selection.areas.is_empty() {
            vec![RangeAddr::single(selection.active_cell)]
        } else {
            selection.areas.clone()
        });
    }
    let mut areas = Vec::new();
    for piece in text.split(',') {
        let trimmed = piece.trim();
        if trimmed.is_empty() {
            continue;
        }
        let area = trimmed.parse::<RangeAddr>().map_err(|e| {
            Outcome::failed_with(t!("Invalid range: {detail}"), [("detail", e.to_string())])
        })?;
        areas.push(area);
    }
    if areas.is_empty() {
        return Err(Outcome::failed(t!("Select at least one cell")));
    }
    Ok(areas)
}

/// Resolve the allowed items for a list/range validation rule on `sheet`.
pub fn list_items(sheet: &Sheet, rule: &Validation) -> Vec<String> {
    match &rule.kind {
        ValidationKind::List { items } => items.clone(),
        ValidationKind::Range { source } => {
            let mut out = Vec::new();
            for row in source.top_row()..=source.bottom_row() {
                for col in source.left_column()..=source.right_column() {
                    if let Ok(addr) = CellAddr::new(row, col) {
                        let val = sheet.cells.get(addr).cached_value();
                        if !matches!(val, Value::Blank) {
                            out.push(vietcell_model::display::plain(val));
                        }
                    }
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// Whether `n` falls within an optional `[min, max]` range (either end may be absent).
fn in_bounds(n: f64, min: Option<f64>, max: Option<f64>) -> bool {
    min.is_none_or(|m| n >= m) && max.is_none_or(|m| n <= m)
}

/// Check whether `value` satisfies any Stop-level validation rule on `sheet` at `addr`.
/// Checks a write against every validation rule covering the cell, one of three ways
/// depending on each rule's error style: `Stop` refuses the write outright; `Warning` and
/// `Information` both let it through but say so, distinguished only by wording -- this engine
/// has no interactive confirm step to put between them, so the distinction Excel draws with a
/// Yes/No dialog versus an OK-only one collapses to different static text here.
pub fn check_cell_write(
    sheet: &Sheet,
    addr: CellAddr,
    value: &Value,
) -> Result<Vec<Warning>, Outcome> {
    if matches!(value, Value::Blank) {
        return Ok(Vec::new());
    }
    let text = vietcell_model::display::plain(value);
    let mut warnings = Vec::new();
    for rule in &sheet.validations {
        if !rule.covers(addr) {
            continue;
        }
        let allowed = match &rule.kind {
            ValidationKind::List { .. } | ValidationKind::Range { .. } => {
                let items = list_items(sheet, rule);
                items.iter().any(|item| item == &text)
            }
            ValidationKind::Integer { min, max } => match value {
                Value::Number(n) if n.fract() == 0.0 => in_bounds(*n, *min, *max),
                _ => false,
            },
            ValidationKind::Decimal { min, max } => match value {
                Value::Number(n) => in_bounds(*n, *min, *max),
                _ => false,
            },
            ValidationKind::Date { min, max } | ValidationKind::Time { min, max } => match value {
                Value::Number(n) => in_bounds(*n, *min, *max),
                _ => false,
            },
            ValidationKind::Length { min, max } => {
                let len = text.chars().count() as u32;
                min.is_none_or(|m| len >= m) && max.is_none_or(|m| len <= m)
            }
            // Custom-formula rules need the formula evaluator, which this cell-level check does
            // not have access to; not yet enforced.
            ValidationKind::Custom { .. } => true,
        };
        if allowed {
            continue;
        }
        if rule.blocks_on_stop() {
            let msg = if rule.message.authored && !rule.message.body.is_empty() {
                rule.message.body.clone()
            } else {
                t!("Value is not allowed by the validation rule").to_owned()
            };
            return Err(Outcome::failed(msg));
        }
        let about = if rule.message.authored && !rule.message.body.is_empty() {
            format!("{} ({})", addr.to_a1(), rule.message.body)
        } else {
            addr.to_a1()
        };
        let message = match rule.error_style {
            ErrorStyle::Information => {
                t!("Value does not match the data validation rule, shown for information")
            }
            _ => t!("Value does not match the data validation rule, but was kept"),
        };
        warnings.push(Warning::about(message, about));
    }
    Ok(warnings)
}

fn insert_checkbox(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let areas = match target_areas(w, p) {
        Ok(a) => a,
        Err(o) => return o,
    };
    let mut total: u64 = 0;
    for area in &areas {
        let rows = u64::from(area.bottom_row() - area.top_row() + 1);
        let cols = u64::from(area.right_column() - area.left_column() + 1);
        total = total.saturating_add(rows.saturating_mul(cols));
        if total > MAX_CHECKBOX_CELLS {
            return Outcome::failed(t!("Select at most 100000 cells for this operation"));
        }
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
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let mut updates = Vec::new();
    {
        let Some(sheet) = book.sheet(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        for area in &areas {
            for row in area.top_row()..=area.bottom_row() {
                for col in area.left_column()..=area.right_column() {
                    let Ok(addr) = CellAddr::new(row, col) else {
                        continue;
                    };
                    let mut cell = match sheet.cells.get(addr).try_clone() {
                        Ok(c) => c,
                        Err(e) => return Outcome::failed(e.to_string()),
                    };
                    if matches!(cell.content, CellContent::Value(Value::Blank)) {
                        cell.content = CellContent::Value(Value::Logical(false));
                    }
                    updates.push((addr, cell));
                }
            }
        }
    }
    for (_, cell) in &mut updates {
        cell.style = book.styles.derive(cell.style, |style| {
            style.num_fmt = NumFmt::new("checkbox");
            style.align.h = HAlign::Center;
        });
    }
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(e) = sheet.cells.write_batch(updates) {
        return Outcome::failed(e.to_string());
    }
    Outcome::Done
}

fn toggle_checkbox(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let addr = p
        .cell("cell")
        .map(|c| c.value())
        .unwrap_or(selection.active_cell);
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let is_cb = book
        .sheet(sheet_id)
        .is_some_and(|s| is_checkbox_cell(book, s, addr));
    if !is_cb {
        return Outcome::failed(t!("The selected cell is not a checkbox"));
    }
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let mut cell = match sheet.cells.get(addr).try_clone() {
        Ok(c) => c,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    match &cell.content {
        CellContent::Formula { .. } => {
            return Outcome::failed(t!("Cannot toggle a formula checkbox cell"));
        }
        CellContent::Value(Value::Logical(b)) => {
            cell.content = CellContent::Value(Value::Logical(!b));
        }
        CellContent::Value(Value::Blank) => {
            cell.content = CellContent::Value(Value::Logical(true));
        }
        _ => {
            return Outcome::failed(t!("The selected cell is not a checkbox"));
        }
    }
    if let Err(e) = sheet.cells.set(addr, cell) {
        return Outcome::failed(e.to_string());
    }
    Outcome::Done
}

fn set_validation(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let areas = match target_areas(w, p) {
        Ok(a) => a,
        Err(o) => return o,
    };
    let kind = p.choice("kind").map(|c| c.value()).unwrap_or("list");
    let items_text = p.text("items").map(|v| v.value().trim()).unwrap_or("");
    let mode = p.choice("mode").map(|c| c.value()).unwrap_or("stop");
    let error_style = match mode {
        "warning" => ErrorStyle::Warning,
        "info" => ErrorStyle::Information,
        _ => ErrorStyle::Stop,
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

    if kind == "clear" || kind == "any" {
        sheet
            .validations
            .retain(|v| !v.ranges.iter().any(|r| areas.contains(r)));
        return Outcome::Done;
    }

    let validation_kind = match kind {
        "integer" | "decimal" => {
            let min = match parse_bound(p, "min") {
                Ok(v) => v,
                Err(o) => return o,
            };
            let max = match parse_bound(p, "max") {
                Ok(v) => v,
                Err(o) => return o,
            };
            if kind == "integer" {
                ValidationKind::Integer { min, max }
            } else {
                ValidationKind::Decimal { min, max }
            }
        }
        "date" => {
            let min = match parse_bound(p, "min") {
                Ok(v) => v,
                Err(o) => return o,
            };
            let max = match parse_bound(p, "max") {
                Ok(v) => v,
                Err(o) => return o,
            };
            ValidationKind::Date { min, max }
        }
        "time" => {
            let min = match parse_bound(p, "min") {
                Ok(v) => v,
                Err(o) => return o,
            };
            let max = match parse_bound(p, "max") {
                Ok(v) => v,
                Err(o) => return o,
            };
            ValidationKind::Time { min, max }
        }
        "length" => {
            let min = match parse_length_bound(p, "min") {
                Ok(v) => v,
                Err(o) => return o,
            };
            let max = match parse_length_bound(p, "max") {
                Ok(v) => v,
                Err(o) => return o,
            };
            ValidationKind::Length { min, max }
        }
        "custom" => {
            let formula = p
                .text("formula")
                .map(|v| v.value().trim().to_owned())
                .unwrap_or_default();
            if formula.is_empty() {
                return Outcome::failed(t!("Enter a formula for the custom rule"));
            }
            ValidationKind::Custom { formula }
        }
        _ if items_text.starts_with('=') => {
            let raw = items_text.trim_start_matches('=').trim();
            let Ok(source) = raw.parse::<RangeAddr>() else {
                return Outcome::failed(t!("Enter a valid list or cell range"));
            };
            ValidationKind::Range { source }
        }
        _ => {
            let items: Vec<String> = items_text
                .split(',')
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .collect();
            if items.is_empty() {
                return Outcome::failed(t!("Enter at least one list item"));
            }
            ValidationKind::List { items }
        }
    };

    sheet
        .validations
        .retain(|v| !v.ranges.iter().any(|r| areas.contains(r)));
    sheet.validations.push(Validation {
        ranges: areas,
        kind: validation_kind,
        error_style,
        message: ValidationMessage::default(),
        show_dropdown: true,
        show_input_message: false,
        input_title: String::new(),
        input_body: String::new(),
    });
    Outcome::Done
}

pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
    );
    let entries: [Entry; 3] = [
        (
            "insert.checkbox",
            t!("Checkbox"),
            CHECKBOX_PARAMS,
            insert_checkbox,
        ),
        (
            "cell.toggleCheckbox",
            t!("Toggle checkbox"),
            TOGGLE_PARAMS,
            toggle_checkbox,
        ),
        (
            "data.validation",
            t!("Data validation"),
            VALIDATION_PARAMS,
            set_validation,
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
            enabled: spec::needs_document,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
