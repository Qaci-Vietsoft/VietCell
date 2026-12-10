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

    let request = DraftRequest {
        description,
        vietnamese,
        functions: crate::calculation::functions()
            .iter()
            .map(|f| (f.name.to_owned(), f.signature.to_owned()))
            .collect(),
        names: Vec::new(),
    };

    let raw = match hook.draft(&request) {
        Ok(text) => text,
        Err(e) => return Outcome::failed(e.to_string()),
    };

    match validate(&raw) {
        Ok(canonical) => {
            let displayed = crate::calculation::display_formula(&canonical, vietnamese);
            Outcome::done_with_text(
                displayed,
                vec![outcome::Warning::plain(
                    "Unverified model output; review before accepting",
                )],
            )
        }
        Err(reason) => Outcome::failed(format!(
            "{} ({reason})",
            t!("No usable formula was drafted")
        )),
    }
}

/// Parse the model's raw answer and check every function name it calls against the registry.
///
/// A formula that parses but calls a function the registry does not have is the specific bad
/// outcome this exists to catch: confident-looking, and unusable the moment someone tries it.
///
/// Tried as en-US first, the dialect virtually every model's training data uses, and as vi-VN
/// only if that fails: asking the model itself to get a dialect's separator right would be one
/// more way a correct formula gets refused for a typographic reason, which parsing is not the
/// place to be strict about.
fn validate(raw: &str) -> Result<String, String> {
    // A leading `=` is how a person would type it; the parser wants the expression alone.
    let body = raw.trim().strip_prefix('=').unwrap_or(raw.trim());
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
    Ok(canonical)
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
