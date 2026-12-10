//! Defined-name commands. Name validation is adapted from pinned GridCraft MIT source.
//! Copyright (c) 2026 ArtCraft Team and the GridCraft contributors.
use super::*;
use vietcell_core::addr::CellAddr;
use vietcell_i18n::t;
use vietcell_model::{Workbook, sheet::SheetId, workbook::DefinedName};

// Selected validation from GridCraft engine/src/cmd/formulas.rs, without its UI/session.
fn valid_name(n: &str) -> bool {
    let mut chars = n.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_alphabetic() || first == '_' || first == '\\') {
        return false;
    }
    let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    let mut rest = n;
    if let Some(r) = rest.strip_prefix(['R', 'r']) {
        rest = r.get(digits(r)..).unwrap_or("");
    }
    if let Some(c) = rest.strip_prefix(['C', 'c']) {
        rest = c.get(digits(c)..).unwrap_or("");
    }
    !rest.is_empty()
        && n.chars().count() <= 255
        && !n.to_ascii_lowercase().starts_with("_xlnm.")
        && n.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '\\'))
        && matches!(
            gridcraft_formula::parse(n),
            Ok(gridcraft_formula::Expr::Name(_))
        )
}
fn scope(book: &Workbook, p: &ValidatedParams) -> Result<Option<SheetId>, Outcome> {
    let text = p.text("scope").map(|v| v.value()).unwrap_or_default();
    if text.is_empty() {
        return Ok(None);
    }
    book.sheet_named(text)
        .map(|s| Some(s.id()))
        .ok_or_else(|| Outcome::failed(t!("The defined name scope is invalid")))
}
fn absolute(at: CellAddr) -> String {
    format!(
        "${}${}",
        gridcraft_core::col_to_letters(at.column() - 1),
        at.row()
    )
}
fn define(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let name = p
        .text("name")
        .map(|v| v.value())
        .unwrap_or_default()
        .to_owned();
    if !valid_name(&name) {
        return Outcome::failed(t!("Use a valid name, not a cell address or R1C1 reference"));
    }
    let text = p.text("definition").map(|v| v.value()).unwrap_or_default();
    let formula = if text.is_empty() {
        if selection.areas.len() > 1 {
            return Outcome::failed(t!("Select one rectangular range for this name"));
        }
        let (first, last) = selection
            .areas
            .first()
            .map_or((selection.active_cell, selection.active_cell), |r| {
                (r.first(), r.second())
            });
        format!(
            "{}!{}:{}",
            gridcraft_formula::quote_sheet(&selection.sheet),
            absolute(first),
            absolute(last)
        )
    } else {
        let vi = w.locale().is_none_or(|l| l.tag() == "vi-VN");
        match crate::calculation::parse_entry(text.trim_start_matches('='), vi) {
            Ok(s) => s,
            Err(e) => return Outcome::failed(e),
        }
    };
    if let Ok(expr) = gridcraft_formula::parse_name(&formula)
        && gridcraft_formula::adjust::has_relative_refs(&expr)
    {
        return Outcome::failed(t!(
            "Use absolute references such as $A$1 in a name definition"
        ));
    }
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let scope = match scope(book, p) {
        Ok(s) => s,
        Err(e) => return e,
    };
    let existing = book
        .names
        .iter()
        .position(|n| n.scope == scope && gridcraft_formula::same_name(&n.name, &name));
    if let Some(index) = existing {
        if !p.logical("replace").is_ok_and(|v| v.value()) {
            return Outcome::failed(t!(
                "This name already exists; enable Replace definition to edit it"
            ));
        }
        if let Some(n) = book.names.get_mut(index) {
            n.formula = formula;
        }
    } else {
        if book.names.len() >= 10_000 {
            return Outcome::failed(t!("A workbook supports at most 10000 defined names"));
        }
        book.names.push(DefinedName {
            name,
            scope,
            formula,
            comment: String::new(),
            hidden: false,
        });
    }
    Outcome::Done
}
fn delete(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let name = p.text("name").map(|v| v.value()).unwrap_or_default();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let scope = match scope(book, p) {
        Ok(s) => s,
        Err(e) => return e,
    };
    let previous = book.names.len();
    book.names
        .retain(|n| n.scope != scope || !gridcraft_formula::same_name(&n.name, name));
    if previous == book.names.len() {
        return Outcome::failed(t!("The defined name was not found in this scope"));
    }
    Outcome::Done
}
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    const DEFINE: &[ParamSpec] = &[
        ParamSpec::required("name", ParamKind::Text, t!("Defined name")),
        ParamSpec::optional("scope", ParamKind::Text, t!("Name scope"), ""),
        ParamSpec::optional(
            "definition",
            ParamKind::Text,
            t!("Definition, blank for selected cells"),
            "",
        ),
        ParamSpec::optional(
            "replace",
            ParamKind::Logical,
            t!("Replace definition"),
            "false",
        ),
    ];
    const DELETE: &[ParamSpec] = &[
        ParamSpec::required("name", ParamKind::Text, t!("Defined name")),
        ParamSpec::optional("scope", ParamKind::Text, t!("Name scope"), ""),
    ];
    for (id, label, params, run) in [
        (
            "formula.defineName",
            t!("Defined names"),
            DEFINE,
            define as spec::RunFn,
        ),
        (
            "formula.deleteName",
            t!("Delete defined name"),
            DELETE,
            delete,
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
