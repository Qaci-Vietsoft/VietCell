//! `edit.findAll` and `edit.replace`: searching and replacing, with the options that change
//! which Vietnamese spellings count as the same word.
//!
//! Two options here are not conveniences, they change the answer:
//!
//! **Accents.** `Hà Nội` and `Ha Noi` are the same name typed by two people, and a search that
//! only matched one of them would be useless to the first. So accent-insensitive matching is the
//! default, and turning it off is how someone asks for the exact spelling. The option is a
//! parameter of the search, never a mode: nothing else in the product changes when it is set,
//! which is what stops a dialog checkbox from quietly altering what a lookup function returns.
//!
//! **Formulas.** A cell showing `1.234.567` may hold `=SUM(A1:A9)`, and `SUM` is nowhere in
//! what it displays. Searching what is stored rather than what is shown is therefore a separate
//! question, and both are legitimate: someone auditing a sheet wants the formulas, someone
//! looking for a customer's name wants the displayed text.
//!
//! Replace writes once, through one batch, so replacing in two hundred cells is one undo step
//! rather than two hundred -- a person who replaces and changes their mind means the replace.

use super::*;
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    ord,
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{Workbook, cells::CellContent, display};

/// The most cells one replace may rewrite, refused before anything is written rather than
/// part-way through.
const MAX_REPLACED_CELLS: u64 = 200_000;

const SEARCH_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("query", ParamKind::Text, t!("Search text")),
    ParamSpec::optional(
        "range",
        ParamKind::Text,
        t!("Where to search; empty searches the whole sheet"),
        "",
    ),
    ParamSpec::optional(
        "ignoreAccents",
        ParamKind::Logical,
        t!("Ignore Vietnamese accents"),
        "false",
    ),
    ParamSpec::optional(
        "searchFormulas",
        ParamKind::Logical,
        t!("Search what cells store, not what they show"),
        "false",
    ),
];

const REPLACE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("query", ParamKind::Text, t!("Search text")),
    ParamSpec::required("replacement", ParamKind::Text, t!("Replacement text")),
    ParamSpec::optional(
        "range",
        ParamKind::Text,
        t!("Where to search; empty searches the whole sheet"),
        "",
    ),
    ParamSpec::optional(
        "ignoreAccents",
        ParamKind::Logical,
        t!("Ignore Vietnamese accents"),
        "false",
    ),
];

/// The text a search matches against in one cell: what it stores, or what it shows.
fn haystack(cell: &vietcell_model::cells::Cell, search_formulas: bool) -> String {
    match (&cell.content, search_formulas) {
        (CellContent::Formula { source, .. }, true) => format!("={source}"),
        _ => display::plain(cell.cached_value()),
    }
}

/// Resolve the range to search: the parameter, or the whole sheet when it is empty.
fn scope(requested: &str) -> Result<Option<RangeAddr>, String> {
    let trimmed = requested.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    trimmed
        .parse::<RangeAddr>()
        .map(Some)
        .map_err(|e| e.to_string())
}

fn inside(area: Option<RangeAddr>, address: CellAddr) -> bool {
    area.is_none_or(|area| area.contains(address))
}

fn find_all(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let query = p
        .text("query")
        .map_or(String::new(), |t| t.value().to_owned());
    let ignore = p.logical("ignoreAccents").is_ok_and(|b| b.value());
    let formulas = p.logical("searchFormulas").is_ok_and(|b| b.value());
    let requested = p
        .text("range")
        .map_or(String::new(), |t| t.value().to_owned());

    let needle = ord::search_key(&query, ignore);
    if needle.is_empty() || query.chars().count() > 32767 {
        return Outcome::failed(t!("Enter search text of up to 32767 characters"));
    }
    let area = match scope(&requested) {
        Ok(area) => area,
        Err(reason) => return Outcome::failed(reason),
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
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    let mut matches: Vec<CellAddr> = Vec::new();
    for (address, cell) in sheet.cells.iter() {
        if !inside(area, address) {
            continue;
        }
        if ord::search_key(&haystack(cell, formulas), ignore).contains(&needle) {
            matches.push(address);
        }
    }
    matches.sort_by_key(|a| (a.row(), a.column()));

    if matches.is_empty() {
        return Outcome::failed_with(t!("No cell matches {query}"), [("query", query)]);
    }
    // The addresses are the answer, so they are the text of the result rather than a count the
    // caller then has to go looking for.
    let listed: Vec<String> = matches.iter().take(100).map(|a| a.to_a1()).collect();
    let mut text = format!("{} {}", matches.len(), listed.join(" "));
    if matches.len() > listed.len() {
        text.push('…');
    }
    Outcome::done_with_text(text, Vec::new())
}

fn replace(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let query = p
        .text("query")
        .map_or(String::new(), |t| t.value().to_owned());
    let replacement = p
        .text("replacement")
        .map_or(String::new(), |t| t.value().to_owned());
    let ignore = p.logical("ignoreAccents").is_ok_and(|b| b.value());
    let requested = p
        .text("range")
        .map_or(String::new(), |t| t.value().to_owned());

    let needle = ord::search_key(&query, ignore);
    if needle.is_empty() || query.chars().count() > 32767 {
        return Outcome::failed(t!("Enter search text of up to 32767 characters"));
    }
    if replacement.chars().count() > 32767 {
        return Outcome::failed(t!("Enter search text of up to 32767 characters"));
    }
    let area = match scope(&requested) {
        Ok(area) => area,
        Err(reason) => return Outcome::failed(reason),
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
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    // Replace is deliberately narrower than search: it rewrites text cells only. A cell holding
    // a number or a formula has no text to substitute into -- replacing inside `=SUM(A1:A9)` or
    // inside a date's serial would change what the cell computes, not how it reads -- so those
    // are counted and reported rather than edited.
    let mut updates = Vec::new();
    let mut skipped_formulas = 0usize;
    let mut skipped_values = 0usize;
    for (address, cell) in sheet.cells.iter() {
        if !inside(area, address) {
            continue;
        }
        let shown = display::plain(cell.cached_value());
        if !ord::search_key(&shown, ignore).contains(&needle) {
            continue;
        }
        match (&cell.content, cell.cached_value()) {
            (CellContent::Formula { .. }, _) => {
                skipped_formulas = skipped_formulas.saturating_add(1);
            }
            (_, Value::Text(text)) => {
                let replaced = substitute(text, &query, &replacement, ignore);
                if replaced == *text {
                    continue;
                }
                let mut updated = match cell.try_clone() {
                    Ok(cell) => cell,
                    Err(e) => return Outcome::failed(e.to_string()),
                };
                updated.content = CellContent::Value(Value::text(&replaced));
                updates.push((address, updated));
            }
            _ => skipped_values = skipped_values.saturating_add(1),
        }
    }

    if u64::try_from(updates.len()).unwrap_or(u64::MAX) > MAX_REPLACED_CELLS {
        return Outcome::failed_with(
            t!("A replace rewrites at most {limit} cells; this one matched {count}"),
            [
                ("limit", MAX_REPLACED_CELLS.to_string()),
                ("count", updates.len().to_string()),
            ],
        );
    }

    let mut warnings = Vec::new();
    if skipped_formulas > 0 {
        warnings.push(outcome::Warning::about(
            t!("Formula cells matched what they display and were left alone"),
            skipped_formulas.to_string(),
        ));
    }
    if skipped_values > 0 {
        warnings.push(outcome::Warning::about(
            t!("Cells holding a number, a date or a logical value were left alone"),
            skipped_values.to_string(),
        ));
    }

    if updates.is_empty() {
        // Nothing was rewritten, and saying "done" would read as "replaced". The reason is
        // whichever it was: nothing matched, or what matched was not text.
        if warnings.is_empty() {
            return Outcome::failed_with(t!("No cell matches {query}"), [("query", query)]);
        }
        return Outcome::Partial {
            done: "0".to_owned(),
            not_done: (skipped_formulas.saturating_add(skipped_values)).to_string(),
            warnings,
        };
    }

    let replaced = updates.len();
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    // One batch, so however many cells changed it is one undo step.
    if let Err(e) = sheet.cells.write_batch(updates) {
        return Outcome::failed(e.to_string());
    }

    if skipped_formulas > 0 || skipped_values > 0 {
        return Outcome::Partial {
            done: replaced.to_string(),
            not_done: (skipped_formulas.saturating_add(skipped_values)).to_string(),
            warnings,
        };
    }
    Outcome::done_with_text(replaced.to_string(), warnings)
}

/// Replace every occurrence of `query` in `text`, matching the way the search matched.
///
/// With accents ignored, `Ha Noi` has to replace the `Hà Nội` that is actually in the cell, so
/// the match runs over search keys while the cut runs over the original string. The two are
/// kept in step by walking the original character by character and building its key as it goes
/// -- a key built from the whole string and then indexed into would be a different length from
/// the text it came from, and the cut would land in the wrong place.
fn substitute(text: &str, query: &str, replacement: &str, ignore: bool) -> String {
    let needle = ord::search_key(query, ignore);
    if needle.is_empty() {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    // The key each character contributes, so a match can be measured in characters of the
    // original rather than of the key.
    let keys: Vec<String> = chars
        .iter()
        .map(|c| ord::search_key(&c.to_string(), ignore))
        .collect();

    let mut out = String::with_capacity(text.len());
    let mut at = 0usize;
    while at < chars.len() {
        let mut built = String::new();
        let mut end = at;
        while end < chars.len() && built.len() < needle.len() {
            built.push_str(keys.get(end).map_or("", String::as_str));
            end = end.saturating_add(1);
        }
        if built == needle {
            out.push_str(replacement);
            at = end;
            continue;
        }
        if let Some(c) = chars.get(at) {
            out.push(*c);
        }
        at = at.saturating_add(1);
    }
    out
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

/// Add `edit.findAll` and `edit.replace` to a registry.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    for (id, label, params, run, undo) in [
        (
            "edit.findAll",
            t!("Find all"),
            SEARCH_PARAMS,
            find_all as spec::RunFn,
            Undo::ViewOnly,
        ),
        (
            "edit.replace",
            t!("Replace"),
            REPLACE_PARAMS,
            replace as spec::RunFn,
            Undo::Undoable,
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

    /// The substitution has to cut the original text, not its search key: the key for `Hà Nội`
    /// is shorter in bytes than the text, so a cut measured in key positions lands wrong.
    #[test]
    fn replacing_accent_insensitively_cuts_the_original_spelling() {
        assert_eq!(
            substitute("Hà Nội và Huế", "ha noi", "HN", true),
            "HN và Huế",
        );
        assert_eq!(
            substitute("Hà Nội", "hà nội", "HN", false),
            "HN",
            "and the exact spelling still matches when accents are not ignored",
        );
        assert_eq!(
            substitute("Hà Nội", "ha noi", "HN", false),
            "Hà Nội",
            "while an unaccented query must not match an accented cell in exact mode",
        );
    }

    /// Decomposed text is where the two measurements come apart. `à` written as `a` plus a
    /// combining grave is two characters contributing one character of search key, so a cut
    /// measured in key characters stops short and leaves the mark behind, attached to whatever
    /// the replacement starts with. Walking the original is what keeps them in step.
    #[test]
    fn a_decomposed_spelling_is_cut_whole_rather_than_leaving_its_marks_behind() {
        // "Hà Nội" with the tone marks written as separate combining characters.
        let decomposed = "Ha\u{0300} No\u{0302}\u{0323}i";
        let replaced = substitute(decomposed, "ha noi", "HN", true);
        assert_eq!(
            replaced,
            "HN",
            "every character of the match, marks included, has to go: {:?}",
            replaced.chars().collect::<Vec<_>>(),
        );
        assert!(
            !replaced
                .chars()
                .any(|c| c == '\u{0300}' || c == '\u{0323}' || c == '\u{0302}'),
            "a leftover combining mark would attach itself to the replacement: {:?}",
            replaced.chars().collect::<Vec<_>>(),
        );
    }

    #[test]
    fn every_occurrence_is_replaced_not_only_the_first() {
        assert_eq!(substitute("a-a-a", "a", "b", true), "b-b-b");
        assert_eq!(substitute("xxx", "xx", "y", true), "yx");
    }

    #[test]
    fn text_with_no_match_comes_back_unchanged() {
        assert_eq!(substitute("Đà Nẵng", "Huế", "x", true), "Đà Nẵng");
        assert_eq!(substitute("", "a", "b", true), "");
    }
}
