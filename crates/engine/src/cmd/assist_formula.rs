//! `assist.formula.draft`: a formula suggested from a Vietnamese description, never written.
//!
//! This command changes nothing. It asks the configured assistant for a formula, checks the
//! answer before anyone sees it -- it must parse, and every function name in it must be one the
//! registry actually has -- and returns the checked text for the caller to read. Accepting a
//! draft is a separate act: the caller runs `cell.set` itself with the text this command
//! returned, which is what keeps drafting free of undo history and keeps an automation client
//! from applying a suggestion by asking for one.

use super::*;
use crate::assist_hook::DraftRequest;
use vietcell_i18n::t;

const PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "description",
    ParamKind::Text,
    t!("Describe the formula in your own words"),
)];

fn always(_state: State) -> Enabled {
    Enabled::Yes
}

fn draft(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let description = match p.text("description") {
        Ok(text) => text.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let Some(hook) = w.assist_hook().cloned() else {
        return Outcome::Unsupported {
            what: t!("The AI assistant is not configured"),
        };
    };
    let vietnamese = w
        .locale()
        .is_some_and(|selection| selection.locale.language().to_string().starts_with("vi"));
    let names = workbook_names(w);
    let sheet = match (
        w.selection().cloned(),
        w.content()
            .and_then(|c| c.as_any().downcast_ref::<vietcell_model::Workbook>()),
    ) {
        (Some(selection), Some(book)) => sheet_layout(book, &selection),
        _ => String::new(),
    };

    let request = DraftRequest {
        description,
        vietnamese,
        functions: crate::calculation::functions()
            .iter()
            .map(|f| (f.name.to_owned(), f.signature.to_owned()))
            .collect(),
        names: names.clone(),
        sheet,
    };

    let raw = match hook.draft(&request) {
        Ok(text) => text,
        Err(e) => return Outcome::failed(e.to_string()),
    };

    match finish_draft(&raw, &names, vietnamese) {
        Ok(displayed) => Outcome::done_with_text(
            displayed,
            vec![outcome::Warning::plain(
                "Unverified model output; review before accepting",
            )],
        ),
        Err(reason) => Outcome::failed(reason),
    }
}

/// A draft request ready to send off the interface thread: the hook to call, the request, and
/// what [`finish_draft`] needs to check the answer. Built from the session as it is now, so
/// the request describes the cell and sheet the user is looking at.
#[derive(Clone, Debug)]
pub struct PreparedDraft {
    pub hook: std::sync::Arc<dyn crate::assist_hook::FormulaDraftHook>,
    pub request: DraftRequest,
    pub names: Vec<String>,
}

/// Compose the same request `assist.formula.draft` sends, without sending it, so a client can
/// make the (slow, network) call on a background thread and keep its interface responsive.
/// `None` when no hook is installed or no workbook is open.
pub fn prepare_draft(session: &crate::Session, description: &str) -> Option<PreparedDraft> {
    let hook = session.assist_hook_arc()?;
    let document = session.active_document()?;
    let book = document
        .content()
        .as_any()
        .downcast_ref::<vietcell_model::Workbook>()?;
    let vietnamese = session
        .locale()
        .is_some_and(|selection| selection.locale.language().to_string().starts_with("vi"));
    let names = names_of(book);
    Some(PreparedDraft {
        hook,
        request: DraftRequest {
            description: description.to_owned(),
            vietnamese,
            functions: crate::calculation::functions()
                .iter()
                .map(|f| (f.name.to_owned(), f.signature.to_owned()))
                .collect(),
            names: names.clone(),
            sheet: sheet_layout(book, document.selection()),
        },
        names,
    })
}

/// Check a model's raw answer exactly as `assist.formula.draft` does and render it for the
/// user's locale, or say in plain words why it cannot be offered.
///
/// # Errors
/// The reason the answer is not one usable formula.
pub fn finish_draft(raw: &str, names: &[String], vietnamese: bool) -> Result<String, String> {
    validate(raw, names)
        .map(|canonical| crate::calculation::display_formula(&canonical, vietnamese))
        .map_err(|reason| format!("{} ({reason})", t!("No usable formula was drafted")))
}

/// The names a draft may refer to: the workbook's visible defined names and its tables.
/// The target cell and the sheet's table layout, in words, for the model: which column holds
/// what (from the header row) and which rows hold data. Header titles are structure, the same
/// category the consent disclosure names; no data cell's value is included.
fn sheet_layout(book: &vietcell_model::Workbook, selection: &crate::session::Selection) -> String {
    use vietcell_core::addr::a1::column_letters;
    use vietcell_core::value::Value;
    use vietcell_model::cells::CellContent;
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return String::new();
    };
    let target = selection.active_cell;
    let mut out = format!(
        "The formula will be entered in cell {} on sheet \"{}\".\n",
        target.to_a1(),
        selection.sheet
    );
    let Some(used) = sheet.cells.used_range() else {
        out.push_str("The sheet is empty.\n");
        return out;
    };
    let text_of = |row: u32, col: u32| -> Option<String> {
        let addr = vietcell_core::addr::CellAddr::new(row, col).ok()?;
        match &sheet.cells.get(addr).content {
            CellContent::Value(Value::Text(t)) => {
                let t = t.trim();
                (!t.is_empty()).then(|| t.chars().take(40).collect())
            }
            _ => None,
        }
    };
    // The header row: the first used row with text in at least half its filled columns.
    // A header needs data under it: a lone row of text is content, not titles.
    let header = (used.top..used.bottom.min(used.top + 6)).find(|&row| {
        let cols = used.left..=used.right.min(used.left + 59);
        let texts = cols.clone().filter(|&c| text_of(row, c).is_some()).count();
        let filled = cols
            .filter(|&c| {
                vietcell_core::addr::CellAddr::new(row, c).is_ok_and(|a| {
                    !matches!(sheet.cells.get(a).content, CellContent::Value(Value::Blank))
                })
            })
            .count();
        texts > 0 && texts * 2 >= filled
    });
    let Some(header) = header else {
        out.push_str(&format!(
            "The sheet's data spans rows {} to {}, columns {} to {}, without a header row.\n",
            used.top,
            used.bottom,
            column_letters(used.left).unwrap_or_default(),
            column_letters(used.right).unwrap_or_default()
        ));
        return out;
    };
    // The data ends at the last row that fills at least half the titled columns, so a total
    // row underneath (often the very formula being drafted next to) is not counted as data.
    let titled: Vec<u32> = (used.left..=used.right.min(used.left + 59))
        .filter(|&c| text_of(header, c).is_some())
        .collect();
    let filled_in = |row: u32| {
        titled
            .iter()
            .filter(|&&c| {
                vietcell_core::addr::CellAddr::new(row, c).is_ok_and(|a| {
                    !matches!(sheet.cells.get(a).content, CellContent::Value(Value::Blank))
                })
            })
            .count()
    };
    let first = header + 1;
    let last = (first..=used.bottom.max(first))
        .rev()
        .find(|&row| filled_in(row) * 2 >= titled.len().max(1))
        .unwrap_or(first);
    out.push_str(&format!(
        "The data table has its headers in row {header} and data in rows {first} to {last}:\n"
    ));
    for col in used.left..=used.right.min(used.left + 59) {
        if let Some(title) = text_of(header, col) {
            out.push_str(&format!(
                "- Column {}: \"{}\"\n",
                column_letters(col).unwrap_or_default(),
                title.replace('"', "'")
            ));
        }
    }
    let row = target.row();
    if (first..=last).contains(&row) {
        out.push_str(&format!(
            "The target cell is on data row {row}: a per-row result should use that row's cells \
             (for example H{row}), so it can be filled down.\n"
        ));
    } else {
        out.push_str(
            "The target cell is outside the data rows: a summary should cover the whole data \
             range of the relevant column.\n",
        );
    }
    out.push_str("Refer to columns by the letters above. Never refer to the target cell itself.\n");
    out
}

fn workbook_names(w: &mut dyn Workspace) -> Vec<String> {
    w.command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<vietcell_model::Workbook>())
        .map(|book| names_of(book))
        .unwrap_or_default()
}

fn names_of(book: &vietcell_model::Workbook) -> Vec<String> {
    let mut names: Vec<String> = book
        .names
        .iter()
        .filter(|n| !n.hidden && !n.name.starts_with("_xlnm."))
        .map(|n| n.name.clone())
        .collect();
    names.extend(
        book.sheets()
            .iter()
            .flat_map(|sheet| sheet.tables.iter().map(|t| t.name.clone())),
    );
    names.sort();
    names.dedup();
    names
}

/// Parse the model's raw answer and check every function name it calls against the registry,
/// and every other name it uses against the workbook.
///
/// A formula that parses but calls a function the registry does not have is the specific bad
/// outcome this exists to catch: confident-looking, and unusable the moment someone tries it.
/// The same goes for a name the workbook does not define, which is also how a reference past
/// the last row or column reads to the parser (`XFE1` is a name, not a cell), and for an answer
/// of more than one line, which would otherwise be joined into one formula with whatever the
/// model added after it.
///
/// Tried as en-US first, the dialect virtually every model's training data uses, and as vi-VN
/// only if that fails: asking the model itself to get a dialect's separator right would be one
/// more way a correct formula gets refused for a typographic reason, which parsing is not the
/// place to be strict about.
fn validate(raw: &str, names: &[String]) -> Result<String, String> {
    // One formula may be laid out over several lines (a long LET), but a second line that
    // starts its own formula is a second answer, and joining it on would read as a comparison.
    let mut lines = raw.lines().map(str::trim).filter(|l| !l.is_empty());
    let first = lines.next().unwrap_or_default();
    let rest: Vec<&str> = lines.collect();
    if rest.iter().any(|l| l.starts_with('=')) {
        return Err(t!("The answer was more than one formula").to_owned());
    }
    let joined = std::iter::once(first)
        .chain(rest)
        .collect::<Vec<_>>()
        .join(" ");
    let trimmed = joined.trim();
    // A leading `=` is how a person would type it; the parser wants the expression alone.
    let body = trimmed.strip_prefix('=').unwrap_or(trimmed);
    let canonical = match crate::calculation::parse_entry(body, false) {
        Ok(canonical) => canonical,
        Err(en_error) => crate::calculation::parse_entry(body, true).map_err(|_| en_error)?,
    };

    let tokens = gridcraft_formula::lexer::tokenize(&canonical)
        .map_err(|e| format!("{} {}", t!("Invalid formula at position"), e.pos))?;
    let known: std::collections::BTreeSet<&str> = crate::calculation::functions()
        .iter()
        .map(|f| f.name)
        .collect();
    for token in tokens {
        if let gridcraft_formula::lexer::Tok::Func(name) = token.tok
            && !known.contains(name.to_uppercase().as_str())
        {
            return Err(format!(
                "{}: {name}",
                t!("The drafted formula calls a function VietCell does not have")
            ));
        }
    }

    let expr = gridcraft_formula::parser::parse(&canonical)
        .map_err(|_| t!("No usable formula was drafted").to_owned())?;
    let mut bound: Vec<String> = Vec::new();
    let mut used: Vec<String> = Vec::new();
    expr.walk(&mut |e| match e {
        gridcraft_formula::ast::Expr::Call(function, args) => {
            let parameters: Vec<&gridcraft_formula::ast::Expr> = match function.as_str() {
                // LET(name1, value1, name2, value2, ..., result)
                "LET" => args
                    .iter()
                    .take(args.len().saturating_sub(1))
                    .step_by(2)
                    .collect(),
                // LAMBDA(param1, param2, ..., body)
                "LAMBDA" => args.iter().take(args.len().saturating_sub(1)).collect(),
                _ => Vec::new(),
            };
            for p in parameters {
                if let gridcraft_formula::ast::Expr::Name(n) = p {
                    bound.push(n.to_uppercase());
                }
            }
        }
        gridcraft_formula::ast::Expr::Name(n) => used.push(n.clone()),
        _ => {}
    });
    for name in used {
        let upper = name.to_uppercase();
        let defined = names.iter().any(|n| n.to_uppercase() == upper);
        if defined || bound.contains(&upper) {
            continue;
        }
        if looks_like_cell(&name) {
            return Err(format!(
                "{}: {name}",
                t!("The drafted formula refers outside the grid")
            ));
        }
        return Err(format!(
            "{}: {name}",
            t!("The drafted formula uses a name this workbook does not define")
        ));
    }
    Ok(canonical)
}

/// Letters then digits, like a cell reference -- which, reaching this point as a name, means
/// one past the grid's last column or row.
fn looks_like_cell(name: &str) -> bool {
    let bare = name.replace('$', "");
    let letters = bare.chars().take_while(char::is_ascii_alphabetic).count();
    letters > 0 && letters < bare.len() && bare.chars().skip(letters).all(|c| c.is_ascii_digit())
}

/// Add `assist.formula.draft` to a registry.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    registry.register(CommandSpec {
        id: CommandId::new("assist.formula.draft").map_err(|e| RegistryError::InvalidAlias {
            reason: e.to_string(),
        })?,
        label: t!("Draft a formula from a description"),
        description: t!("Draft a formula from a description"),
        menu: None,
        shortcut: None,
        params: PARAMS,
        enabled: always,
        // The whole point: a draft writes nothing, so there is no undo step to carry.
        undo: Undo::ViewOnly,
        recording: Recording::Recordable,
        run: draft,
    })?;
    Ok(())
}

// Exercised end to end in `crates/engine/tests/assist_formula.rs`, through `Session::execute`
// -- the real entry point every caller uses -- rather than by calling `draft` directly, which
// would need a `Context` this module has no business constructing by hand.
