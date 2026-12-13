//! Notes never interpret their text or modify cell values, styles or formulas.
use super::*;
use vietcell_i18n::t;
use vietcell_model::Workbook;

fn xml_text(text: &str) -> bool {
    text.chars().all(|c| {
        matches!(c, '\t' | '\n' | '\r') || (c >= ' ' && c != '\u{fffe}' && c != '\u{ffff}')
    })
}

fn supplied(p: &ValidatedParams, name: &str) -> bool {
    !p.defaults().iter().any(|d| d.name == name)
}

fn integer(p: &ValidatedParams, name: &str, min: i32, max: i32) -> Result<Option<i32>, Outcome> {
    let text = p
        .text(name)
        .map_err(|e| Outcome::failed(e.to_string()))?
        .value();
    if text.is_empty() {
        return Ok(None);
    }
    text.parse::<i32>().ok().filter(|v| (min..=max).contains(v)).map(Some)
        .ok_or_else(|| Outcome::failed(t!("Note size must be 32 to 2048 pixels and position offsets must be -1000 to 1000 cells")))
}

fn note(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let text = match p.text("text") {
        Ok(v) => v.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let author = p.text("author").map(|v| v.value()).unwrap_or_default();
    if text.chars().count() > 32767
        || author.chars().count() > 255
        || !xml_text(text)
        || !xml_text(author)
    {
        return Outcome::failed(t!(
            "Notes allow 32767 text characters and 255 author characters, without invalid control characters"
        ));
    }
    let sizes = [
        integer(p, "width", 32, 2048),
        integer(p, "height", 32, 2048),
        integer(p, "columnOffset", -1000, 1000),
        integer(p, "rowOffset", -1000, 1000),
    ];
    let mut values = [None; 4];
    for (slot, value) in values.iter_mut().zip(sizes) {
        match value {
            Ok(value) => *slot = value,
            Err(error) => return error,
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
    let Some(id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if !sheet.notes.contains_key(&selection.active_cell) && sheet.notes.len() >= 100_000 {
        return Outcome::failed(t!("A worksheet supports at most 100000 notes"));
    }
    let mut note = sheet
        .notes
        .get(&selection.active_cell)
        .cloned()
        .unwrap_or_default();
    note.text = text.to_owned();
    if supplied(p, "author") {
        note.author = author.to_owned();
    }
    if supplied(p, "visible") {
        note.visible = p.logical("visible").is_ok_and(|v| v.value());
    }
    let geometry = &mut note.box_geometry;
    let [width, height, column, row] = values;
    if let Some(width) = width {
        geometry.width_px = width as u32;
    }
    if let Some(height) = height {
        geometry.height_px = height as u32;
    }
    if let Some(col) = column {
        geometry.from.col = col;
    }
    if let Some(row) = row {
        geometry.from.row = row;
    }
    if values.iter().any(Option::is_some) {
        geometry.to.col = geometry
            .from
            .col
            .saturating_add(((geometry.from.col_px + geometry.width_px) / 64) as i32);
        geometry.to.col_px = (geometry.from.col_px + geometry.width_px) % 64;
        geometry.to.row = geometry
            .from
            .row
            .saturating_add(((geometry.from.row_px + geometry.height_px) / 20) as i32);
        geometry.to.row_px = (geometry.from.row_px + geometry.height_px) % 20;
    }
    sheet.notes.insert(selection.active_cell, note);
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
    let Some(id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    sheet.notes.remove(&selection.active_cell);
    Outcome::Done
}

pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    const PARAMS: &[ParamSpec] = &[
        ParamSpec::required("text", ParamKind::Text, t!("Note text")),
        ParamSpec::optional("author", ParamKind::Text, t!("Note author"), ""),
        ParamSpec::optional("width", ParamKind::Text, t!("Note width (pixels)"), ""),
        ParamSpec::optional("height", ParamKind::Text, t!("Note height (pixels)"), ""),
        ParamSpec::optional(
            "columnOffset",
            ParamKind::Text,
            t!("Note column offset"),
            "",
        ),
        ParamSpec::optional("rowOffset", ParamKind::Text, t!("Note row offset"), ""),
        ParamSpec::optional("visible", ParamKind::Logical, t!("Show note"), "false"),
    ];
    for (id, label, params, run) in [
        ("insert.note", t!("Edit note"), PARAMS, note as spec::RunFn),
        (
            "insert.removeNote",
            t!("Delete note"),
            &[][..],
            remove as spec::RunFn,
        ),
    ] {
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
