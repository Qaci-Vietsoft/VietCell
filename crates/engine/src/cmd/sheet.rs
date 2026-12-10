//! The sheet commands: add, rename, move, copy, delete, visibility and tab colour.
//!
//! A sheet is named rather than numbered in these parameters. The identifier the model uses is
//! internal and would mean nothing to a person typing a command or to an agent reading a
//! listing, whereas a name is what the tab says.

use super::*;
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    sheet::{SheetId, visibility::Visibility},
};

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
    let name = named(p, "name");
    let Some(book) = workbook(w) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let name = match name {
        Ok(name) => name,
        Err(outcome) => return outcome,
    };
    match book.add_sheet(&name) {
        Ok(_) => Outcome::Done,
        Err(e) => Outcome::failed(e.to_string()),
    }
}

fn rename(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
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
    match book.rename_sheet(id, &name) {
        Ok(()) => Outcome::Done,
        Err(e) => Outcome::failed(e.to_string()),
    }
}

fn move_to(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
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
        Ok(position) if position >= 1.0 => position,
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
        Err(e) => Outcome::failed(e.to_string()),
    }
}

fn copy(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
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
    match book.copy_sheet(id, &name) {
        Ok(_) => Outcome::Done,
        Err(e) => Outcome::failed(e.to_string()),
    }
}

fn delete(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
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
        Ok(()) => Outcome::Done,
        Err(e) => Outcome::failed(e.to_string()),
    }
}

fn visibility(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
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
        Ok(()) => Outcome::Done,
        Err(e) => Outcome::failed(e.to_string()),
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
const NAME: ParamSpec = ParamSpec::required("name", ParamKind::Text, t!("Sheet name"));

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
    let entries: [Entry; 7] = [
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
