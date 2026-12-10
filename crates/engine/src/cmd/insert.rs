use super::*;
use vietcell_core::{
    style::{Color, Underline},
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::{CellAttributes, CellContent},
};
fn hyperlink(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let target = match p.text("url") {
        Ok(p) => p.value().trim(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    if target.len() > 2048
        || target.chars().any(char::is_control)
        || !(["https://", "http://", "mailto:"]
            .iter()
            .any(|scheme| target.starts_with(scheme)))
    {
        return Outcome::failed(t!(
            "Enter an http, https or mailto link with at most 2048 characters"
        ));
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
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let id = sheet.id();
    let address = selection.active_cell;
    let mut cell = match sheet.cells.get(address).try_clone() {
        Ok(c) => c,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let label = p.text("label").map(|p| p.value()).unwrap_or_default();
    if label.chars().count() > 32767 {
        return Outcome::failed(t!("Link text must have at most 32767 characters"));
    }
    if !label.is_empty() {
        if matches!(cell.content, CellContent::Formula { .. }) {
            return Outcome::Unsupported {
                what: t!("replacing a formula with hyperlink display text"),
            };
        }
        cell.content = CellContent::Value(Value::text(label));
    } else if matches!(cell.cached_value(), Value::Blank) {
        cell.content = CellContent::Value(Value::text(target));
    }
    cell.style = book.styles.derive(cell.style, |style| {
        style.font.underline = Underline::Single;
        style.font.color = Color::Rgb(0x4338ca);
    });
    let mut attributes = cell.attributes.unwrap_or_default();
    attributes.hyperlink = Some((u64::from(address.row()) << 16) | u64::from(address.column()));
    cell.attributes = Some(attributes);
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(e) = sheet.cells.set(address, cell) {
        return Outcome::failed(e.to_string());
    }
    sheet.hyperlinks.insert(address, target.to_owned());
    Outcome::Done
}
fn remove(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let id = sheet.id();
    let address = selection.active_cell;
    if !sheet.hyperlinks.contains_key(&address) {
        return Outcome::Done;
    }
    let mut cell = match sheet.cells.get(address).try_clone() {
        Ok(c) => c,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    if let Some(attributes) = cell.attributes.as_mut() {
        attributes.hyperlink = None;
        if attributes == &CellAttributes::default() {
            cell.attributes = None;
        }
    }
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(e) = sheet.cells.set(address, cell) {
        return Outcome::failed(e.to_string());
    }
    sheet.hyperlinks.remove(&address);
    Outcome::Done
}
fn symbol(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let input = p.text("symbol").map(|v| v.value()).unwrap_or_default();
    let mut chars = input.chars();
    let Some(ch) = chars
        .next()
        .filter(|ch| !ch.is_control() && !ch.is_whitespace())
    else {
        return Outcome::failed(t!("Choose a single printable symbol"));
    };
    if chars.next().is_some() {
        return Outcome::failed(t!("Choose a single printable symbol"));
    }
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|content| content.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let address = selection.active_cell;
    let mut cell = match sheet.cells.get(address).try_clone() {
        Ok(cell) => cell,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    match &mut cell.content {
        CellContent::Value(Value::Blank) => {
            cell.content = CellContent::Value(Value::text(ch.to_string()))
        }
        CellContent::Value(Value::Text(s)) if s.chars().count() < 32767 => s.push(ch),
        CellContent::Value(Value::Text(_)) => {
            return Outcome::failed(t!("Cell text is limited to 32767 characters"));
        }
        _ => return Outcome::failed(t!("Select an empty or text cell to insert a symbol")),
    }
    match sheet.cells.set(address, cell) {
        Ok(_) => Outcome::Done,
        Err(e) => Outcome::failed(e.to_string()),
    }
}
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    const SYMBOL: &[ParamSpec] = &[ParamSpec::required(
        "symbol",
        ParamKind::Text,
        t!("Symbol character"),
    )];
    const PARAMS: &[ParamSpec] = &[
        ParamSpec::required("url", ParamKind::Text, t!("Link address")),
        ParamSpec::optional("label", ParamKind::Text, t!("Link text"), ""),
    ];
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
    );
    let entries: [Entry; 3] = [
        ("insert.symbol", t!("Insert symbol"), SYMBOL, symbol),
        ("insert.hyperlink", t!("Link"), PARAMS, hyperlink),
        ("insert.removeHyperlink", t!("Remove link"), &[], remove),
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
            enabled: spec::needs_selection,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
