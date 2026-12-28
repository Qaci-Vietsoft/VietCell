//! The sheet commands: add, rename, move, copy, delete, visibility and tab colour.
//!
//! A sheet is named rather than numbered in these parameters. The identifier the model uses is
//! internal and would mean nothing to a person typing a command or to an agent reading a
//! listing, whereas a name is what the tab says.

use super::*;
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    sheet::{SheetId, name::NameError, visibility::Visibility},
    workbook::WorkbookError,
};

fn failure(error: WorkbookError) -> Outcome {
    match error {
        WorkbookError::Name(NameError::Duplicate { name }) => {
            Outcome::failed_with(t!("A sheet named {name} already exists"), [("name", name)])
        }
        WorkbookError::Name(NameError::Reserved { character }) => Outcome::failed_with(
            t!("Sheet name contains reserved character {character}"),
            [("character", character.to_string())],
        ),
        WorkbookError::Name(NameError::TooLong { count, limit }) => Outcome::failed_with(
            t!("Sheet name has {count} characters; the limit is {limit}"),
            [("count", count.to_string()), ("limit", limit.to_string())],
        ),
        WorkbookError::Name(NameError::Empty) => {
            Outcome::failed(t!("A sheet name cannot be empty"))
        }
        WorkbookError::Name(NameError::EdgeApostrophe) => {
            Outcome::failed(t!("A sheet name cannot start or end with an apostrophe"))
        }
        WorkbookError::LastVisibleSheet => Outcome::failed(t!("Keep at least one visible sheet")),
        WorkbookError::InvalidPosition => {
            Outcome::failed(t!("The sheet position is outside this workbook"))
        }
        WorkbookError::MissingSheet(_) => Outcome::failed(t!("There is no sheet with that name")),
        WorkbookError::IdentifierExhausted => {
            Outcome::failed(t!("Sheet identifiers are exhausted"))
        }
    }
}

/// Structural commands update selection in the same undo step, so the shell never points to
/// a renamed, deleted or hidden sheet. Adding/copying focuses the new sheet.
fn finish(w: &mut dyn Workspace, preferred: Option<&str>, force: bool) -> Outcome {
    let Some(mut selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let current = (!force)
        .then(|| book.sheet_named(&selection.sheet))
        .flatten()
        .filter(|s| s.visibility() == Visibility::Visible);
    let target = current
        .or_else(|| {
            preferred
                .and_then(|name| book.sheet_named(name))
                .filter(|s| s.visibility() == Visibility::Visible)
        })
        .or_else(|| {
            book.sheets()
                .iter()
                .find(|s| s.visibility() == Visibility::Visible)
        });
    let Some(target) = target else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if selection.sheet != target.name() {
        selection.areas.clear();
    }
    selection.sheet = target.name().to_owned();
    match w.command_set_selection(selection) {
        Ok(()) => Outcome::Done,
        Err(reason) => Outcome::failed(reason),
    }
}

fn activate(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let name = match named(p, "sheet") {
        Ok(name) => name,
        Err(error) => return error,
    };
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    match book.sheet_named(&name) {
        Some(sheet) if sheet.visibility() == Visibility::Visible => finish(w, Some(&name), true),
        Some(_) => Outcome::failed(t!("Unhide the sheet before selecting it")),
        None => Outcome::failed(t!("There is no sheet with that name")),
    }
}

/// The workbook a command is acting on.
fn workbook(w: &mut dyn Workspace) -> Option<&mut Workbook> {
    w.command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
}

/// Find a sheet by the name a caller gave, or say it is not there.
///
/// The reason is a plain translation key, because the formatter translates it as one; the name
/// is not put into it. The caller supplied that name a moment ago, so repeating it buys less
/// than a message that reads properly in Vietnamese.
fn find(book: &Workbook, name: &str) -> Result<SheetId, Outcome> {
    book.sheet_named(name)
        .map(|s| s.id())
        .ok_or_else(|| Outcome::failed(t!("There is no sheet with that name")))
}

/// The name parameter every one of these commands takes.
fn named(p: &ValidatedParams, key: &str) -> Result<String, Outcome> {
    p.text(key)
        .map(|t| t.value().to_owned())
        .map_err(|e| Outcome::failed(e.to_string()))
}

fn add(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    // A protected workbook keeps its sheets: no adding, renaming, moving, copying,
    // deleting or hiding until the protection is removed.
    if let Some(book) = workbook(w)
        && let Err(outcome) = super::review_protect::check_workbook_structure(book)
    {
        return outcome;
    }
    let name = named(p, "name");
    let paper = w
        .locale()
        .map(|l| l.locale.default_paper.clone())
        .unwrap_or_else(|| "A4".to_owned());
    let Some(book) = workbook(w) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let name = match name {
        Ok(name) => name,
        Err(outcome) => return outcome,
    };
    match book.add_sheet(&name) {
        Ok(id) => {
            if let Some(sheet) = book.sheet_mut(id) {
                sheet.print = vietcell_model::print::PrintSettings::with_paper(&paper);
            }
            finish(w, Some(&name), true)
        }
        Err(e) => failure(e),
    }
}

fn rename(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    // A protected workbook keeps its sheets: no adding, renaming, moving, copying,
    // deleting or hiding until the protection is removed.
    if let Some(book) = workbook(w)
        && let Err(outcome) = super::review_protect::check_workbook_structure(book)
    {
        return outcome;
    }
    let (sheet, name) = match (named(p, "sheet"), named(p, "name")) {
        (Ok(sheet), Ok(name)) => (sheet, name),
        (Err(outcome), _) | (_, Err(outcome)) => return outcome,
    };
    let Some(book) = workbook(w) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let id = match find(book, &sheet) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    let old_name = book
        .sheet(id)
        .map(|s| s.name().to_owned())
        .unwrap_or_default();
    match book.rename_sheet(id, &name) {
        Ok(()) => {
            retarget_stored_objects(book, &old_name, &name);
            finish(w, Some(&name), false)
        }
        Err(e) => failure(e),
    }
}

/// Charts, sparklines, shapes, PivotTables and the other objects VietCell keeps in hidden
/// `_vc_*` names record their sheet by name; follow a rename so they stay on their sheet.
fn retarget_stored_objects(book: &mut Workbook, old: &str, new: &str) {
    fn walk(value: &mut serde_json::Value, old: &str, new: &str) -> bool {
        match value {
            serde_json::Value::Array(items) => {
                // Visit every element: a short-circuiting `any` would stop at the first match.
                let mut changed = false;
                for v in items.iter_mut() {
                    changed |= walk(v, old, new);
                }
                changed
            }
            serde_json::Value::Object(map) => {
                let mut changed = false;
                for (key, v) in map.iter_mut() {
                    let names_sheet =
                        key == "sheet" || key.ends_with("Sheet") || key.ends_with("_sheet");
                    if names_sheet && v.as_str() == Some(old) {
                        *v = serde_json::Value::String(new.to_owned());
                        changed = true;
                    } else {
                        changed |= walk(v, old, new);
                    }
                }
                changed
            }
            _ => false,
        }
    }
    if old.is_empty() || old == new {
        return;
    }
    for entry in book
        .names
        .iter_mut()
        .filter(|n| n.scope.is_none() && (n.name.starts_with("_vc_") || n.name.starts_with("_sc_")))
    {
        if let Ok(mut value) = serde_json::from_str::<serde_json::Value>(&entry.formula)
            && walk(&mut value, old, new)
            && let Ok(text) = serde_json::to_string(&value)
        {
            entry.formula = text;
        }
    }
}

fn move_to(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    // A protected workbook keeps its sheets: no adding, renaming, moving, copying,
    // deleting or hiding until the protection is removed.
    if let Some(book) = workbook(w)
        && let Err(outcome) = super::review_protect::check_workbook_structure(book)
    {
        return outcome;
    }
    let sheet = named(p, "sheet");
    let position = p.number("position").map(|n| n.value());
    let Some(book) = workbook(w) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let sheet = match sheet {
        Ok(sheet) => sheet,
        Err(outcome) => return outcome,
    };
    let position = match position {
        Ok(position) if position >= 1.0 && position.fract() == 0.0 => position,
        Ok(_) => return Outcome::failed(t!("A sheet position starts at 1")),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let id = match find(book, &sheet) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    // A person counts tabs from one; the model indexes from zero.
    let index = (position as usize).saturating_sub(1);
    match book.move_sheet(id, index) {
        Ok(()) => Outcome::Done,
        Err(e) => failure(e),
    }
}

fn copy(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    // A protected workbook keeps its sheets: no adding, renaming, moving, copying,
    // deleting or hiding until the protection is removed.
    if let Some(book) = workbook(w)
        && let Err(outcome) = super::review_protect::check_workbook_structure(book)
    {
        return outcome;
    }
    let (sheet, name) = match (named(p, "sheet"), named(p, "name")) {
        (Ok(sheet), Ok(name)) => (sheet, name),
        (Err(outcome), _) | (_, Err(outcome)) => return outcome,
    };
    let Some(book) = workbook(w) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let id = match find(book, &sheet) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    if book
        .names
        .len()
        .saturating_add(book.names.iter().filter(|n| n.scope == Some(id)).count())
        > 10_000
    {
        return Outcome::failed(t!("A workbook supports at most 10000 defined names"));
    }
    match book.copy_sheet(id, &name) {
        Ok(copy_id) => {
            let names: Vec<_> = book
                .names
                .iter()
                .filter(|n| n.scope == Some(id))
                .cloned()
                .map(|mut n| {
                    n.scope = Some(copy_id);
                    if let Ok(expr) = gridcraft_formula::parse_name(&n.formula) {
                        n.formula = gridcraft_formula::print(
                            &gridcraft_formula::adjust::rename_sheet(expr, &sheet, &name),
                        );
                    }
                    n
                })
                .collect();
            book.names.extend(names);
            finish(w, Some(&name), true)
        }
        Err(e) => failure(e),
    }
}

fn delete(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    // A protected workbook keeps its sheets: no adding, renaming, moving, copying,
    // deleting or hiding until the protection is removed.
    if let Some(book) = workbook(w)
        && let Err(outcome) = super::review_protect::check_workbook_structure(book)
    {
        return outcome;
    }
    let sheet = named(p, "sheet");
    let Some(book) = workbook(w) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let sheet = match sheet {
        Ok(sheet) => sheet,
        Err(outcome) => return outcome,
    };
    let id = match find(book, &sheet) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    match book.delete_sheet(id) {
        Ok(()) => finish(w, None, false),
        Err(e) => failure(e),
    }
}

fn visibility(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    // A protected workbook keeps its sheets: no adding, renaming, moving, copying,
    // deleting or hiding until the protection is removed.
    if let Some(book) = workbook(w)
        && let Err(outcome) = super::review_protect::check_workbook_structure(book)
    {
        return outcome;
    }
    let sheet = named(p, "sheet");
    let state = p
        .choice("state")
        .map(|c| c.value().to_owned())
        .map_err(|e| e.to_string());
    let Some(book) = workbook(w) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let sheet = match sheet {
        Ok(sheet) => sheet,
        Err(outcome) => return outcome,
    };
    let wanted = match state.as_deref() {
        Ok("visible") => Visibility::Visible,
        Ok("hidden") => Visibility::Hidden,
        Ok("veryHidden") => Visibility::VeryHidden,
        Ok(_) | Err(_) => return Outcome::failed(t!("That is not a sheet visibility")),
    };
    let id = match find(book, &sheet) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    match book.set_visibility(id, wanted) {
        Ok(()) => finish(w, None, false),
        Err(e) => failure(e),
    }
}

/// Parse `rrggbb` into the three bytes a tab colour is. An empty value clears it.
fn colour(text: &str) -> Option<Option<[u8; 3]>> {
    if text.is_empty() {
        return Some(None);
    }
    let text = text.strip_prefix('#').unwrap_or(text);
    if text.len() != 6 || !text.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = [0u8; 3];
    for (at, slot) in bytes.iter_mut().enumerate() {
        let pair = text.get(at * 2..at * 2 + 2)?;
        *slot = u8::from_str_radix(pair, 16).ok()?;
    }
    Some(Some(bytes))
}

fn tab_colour(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let (sheet, value) = match (named(p, "sheet"), named(p, "colour")) {
        (Ok(sheet), Ok(value)) => (sheet, value),
        (Err(outcome), _) | (_, Err(outcome)) => return outcome,
    };
    let Some(wanted) = colour(&value) else {
        return Outcome::failed(t!("A tab colour is six hexadecimal digits, as in 08774D"));
    };
    let Some(book) = workbook(w) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let id = match find(book, &sheet) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    match book.sheet_mut(id) {
        Some(sheet) => {
            sheet.tab_colour = wanted;
            Outcome::Done
        }
        None => Outcome::failed(t!("No worksheet is available")),
    }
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

const SHEET: ParamSpec = ParamSpec::required("sheet", ParamKind::Text, t!("Sheet name"));
const NAME: ParamSpec = ParamSpec::required("name", ParamKind::Text, t!("New sheet name"));

const ADD_PARAMS: &[ParamSpec] = &[NAME];
const RENAME_PARAMS: &[ParamSpec] = &[SHEET, NAME];
const MOVE_PARAMS: &[ParamSpec] = &[
    SHEET,
    ParamSpec::required(
        "position",
        ParamKind::Number,
        t!("Tab position, counting from 1"),
    ),
];
const COPY_PARAMS: &[ParamSpec] = &[SHEET, NAME];
const DELETE_PARAMS: &[ParamSpec] = &[SHEET];
const VISIBILITY_PARAMS: &[ParamSpec] = &[
    SHEET,
    ParamSpec::choice(
        "state",
        t!("Sheet visibility"),
        &["visible", "hidden", "veryHidden"],
        None,
    ),
];
const TAB_COLOUR_PARAMS: &[ParamSpec] = &[
    SHEET,
    ParamSpec::required("colour", ParamKind::Text, t!("Tab colour")),
];

/// Add the sheet commands to a registry.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
        Undo,
    );
    let entries: [Entry; 8] = [
        (
            "sheet.activate",
            t!("Select sheet"),
            DELETE_PARAMS,
            activate,
            Undo::ViewOnly,
        ),
        (
            "sheet.add",
            t!("Insert sheet"),
            ADD_PARAMS,
            add,
            Undo::Undoable,
        ),
        (
            "sheet.rename",
            t!("Rename sheet"),
            RENAME_PARAMS,
            rename,
            Undo::Undoable,
        ),
        (
            "sheet.move",
            t!("Move sheet"),
            MOVE_PARAMS,
            move_to,
            Undo::Undoable,
        ),
        (
            "sheet.copy",
            t!("Copy sheet"),
            COPY_PARAMS,
            copy,
            Undo::Undoable,
        ),
        (
            "sheet.delete",
            t!("Delete sheet"),
            DELETE_PARAMS,
            delete,
            Undo::Undoable,
        ),
        (
            "sheet.visibility",
            t!("Sheet visibility"),
            VISIBILITY_PARAMS,
            visibility,
            Undo::Undoable,
        ),
        (
            "sheet.tabColour",
            t!("Tab colour"),
            TAB_COLOUR_PARAMS,
            tab_colour,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_colour_is_six_hexadecimal_digits_and_an_empty_value_clears_it() {
        assert_eq!(colour("08774D"), Some(Some([0x08, 0x77, 0x4D])));
        assert_eq!(colour("#08774D"), Some(Some([0x08, 0x77, 0x4D])));
        assert_eq!(colour(""), Some(None), "an empty value clears the colour");
        assert_eq!(colour("08774"), None, "five digits is not a colour");
        assert_eq!(colour("08774Z"), None, "Z is not hexadecimal");
        assert_eq!(colour("rebeccapurple"), None, "a name is not a colour");
    }
}
