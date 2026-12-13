//! The headless side of VietCell: the whole command registry, by identifier.
//!
//! There is nothing spreadsheet-specific here. The program lists what the registry holds and
//! executes what it is asked for, so a command that lands in the engine is usable from here
//! without this crate changing. That is what makes "every feature works without the interface"
//! checkable rather than aspirational.
//!
//! Every message a person reads goes through the catalogue, which is why the functions that can
//! refuse something take one. A command line is a user surface like any other.

pub mod json;
#[path = "../../native_print.rs"]
mod native_print;
pub mod output;

use vietcell_core::addr::{CellAddr, RangeAddr};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamKind, ParamValue, ParamValues, State, registry::Listing},
};
use vietcell_i18n::{Catalogue, t};

/// Something the caller got wrong, as a message naming what. Already translated.
#[derive(Debug, PartialEq, Eq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A session over the workbook registry, with one empty workbook open, as the interface starts.
pub fn open() -> Result<(Session, Catalogue), Error> {
    let registry = cmd::workbook::registry().map_err(|e| Error(e.to_string()))?;
    let mut session =
        native_print::install(Session::new(registry).map_err(|e| Error(e.to_string()))?);
    session.execute("file.new", ParamValues::new());
    let catalogue = Catalogue::vietnamese().map_err(|e| Error(e.to_string()))?;
    Ok((session, catalogue))
}

/// Everything the registry holds, in the session's current state.
pub fn commands(session: &Session, catalogue: &Catalogue) -> Vec<Listing> {
    session.registry().list(catalogue, state(session))
}

/// The enablement state the registry asks about.
fn state(session: &Session) -> State {
    match session.active_document() {
        Some(document) => State {
            has_document: true,
            selected_cells: document.selection().selected_cells(),
            can_undo: document.history().can_undo(),
            can_redo: document.history().can_redo(),
            modified: document.is_modified(),
        },
        None => State::default(),
    }
}

/// Turn one `name=value` argument into a parameter value of the kind the command declares.
pub fn parse_param(
    session: &Session,
    catalogue: &Catalogue,
    id: &str,
    argument: &str,
) -> Result<(String, ParamValue), Error> {
    let Some((name, text)) = argument.split_once('=') else {
        return Err(Error(
            t!(
                catalogue,
                "{argument} is not name=value",
                argument = argument
            )
            .text,
        ));
    };
    let Some(spec) = session.registry().find(id) else {
        return Err(Error(
            t!(catalogue, "There is no command {id}", id = id).text,
        ));
    };
    let Some(declared) = spec.params.iter().find(|p| p.name == name) else {
        return Err(Error(
            t!(
                catalogue,
                "Command {id} has no parameter {name}",
                id = id,
                name = name
            )
            .text,
        ));
    };
    let value = match declared.kind {
        ParamKind::Number => match text.parse() {
            Ok(number) => ParamValue::Number(number),
            Err(_) => {
                return Err(Error(
                    t!(
                        catalogue,
                        "{name} wants a number, and {text} is not one",
                        name = name,
                        text = text
                    )
                    .text,
                ));
            }
        },
        ParamKind::Text => ParamValue::Text(text.to_owned()),
        ParamKind::Logical => match text {
            "true" | "TRUE" | "1" => ParamValue::Logical(true),
            "false" | "FALSE" | "0" => ParamValue::Logical(false),
            other => {
                return Err(Error(
                    t!(
                        catalogue,
                        "{name} wants true or false, and {text} is neither",
                        name = name,
                        text = other
                    )
                    .text,
                ));
            }
        },
        ParamKind::Cell => match text.parse::<CellAddr>() {
            Ok(cell) => ParamValue::Cell(cell),
            Err(e) => {
                return Err(Error(
                    t!(
                        catalogue,
                        "{name} wants a cell address: {reason}",
                        name = name,
                        reason = &e.to_string()
                    )
                    .text,
                ));
            }
        },
        ParamKind::Range => match text.parse::<RangeAddr>() {
            Ok(range) => ParamValue::Range(range),
            Err(e) => {
                return Err(Error(
                    t!(
                        catalogue,
                        "{name} wants a range: {reason}",
                        name = name,
                        reason = &e.to_string()
                    )
                    .text,
                ));
            }
        },
        ParamKind::Choice => ParamValue::Choice(text.to_owned()),
    };
    Ok((name.to_owned(), value))
}

/// Execute one command by identifier, with `name=value` arguments.
///
/// An unknown identifier is refused here, naming it, rather than handed to the session: the
/// caller mistyped and deserves to be told which word was wrong.
pub fn run(
    session: &mut Session,
    catalogue: &Catalogue,
    id: &str,
    arguments: &[String],
) -> Result<CommandOutcome, Error> {
    if session.registry().find(id).is_none() {
        return Err(Error(
            t!(catalogue, "There is no command {id}", id = id).text,
        ));
    }
    let mut params = ParamValues::new();
    for argument in arguments {
        let (name, value) = parse_param(session, catalogue, id, argument)?;
        params = params.with(name, value);
    }
    Ok(session.execute(id, params))
}

/// Execute a sequence, one command per line, in one session.
///
/// Blank lines and lines starting with `#` are skipped, so a sequence can be commented. A line
/// that fails stops the sequence: a later command in a script usually assumes the earlier ones
/// happened.
pub fn script(
    session: &mut Session,
    catalogue: &Catalogue,
    lines: &str,
) -> Result<Vec<CommandOutcome>, Error> {
    let mut out = Vec::new();
    for line in lines.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = script_words(line)
            .map_err(|()| Error(t!(catalogue, "Unclosed quoted argument in script").to_owned()))?
            .into_iter();
        let Some(id) = words.next() else { continue };
        let arguments: Vec<String> = words.collect();
        let outcome = run(session, catalogue, &id, &arguments)?;
        let stop = !outcome.outcome.is_complete();
        out.push(outcome);
        if stop {
            break;
        }
    }
    Ok(out)
}

// Quotes can surround a whole argument or just its value. Backslashes in Windows paths are
// literal, except before a matching quote inside quoted text.
fn script_words(line: &str) -> Result<Vec<String>, ()> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quote = None;
    let mut started = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(q) if c == '\\' && chars.peek().is_some_and(|next| *next == q) => {
                if let Some(next) = chars.next() {
                    word.push(next);
                }
            }
            Some(_) => word.push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                started = true;
            }
            None if c.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            None => {
                word.push(c);
                started = true;
            }
        }
    }
    if quote.is_some() {
        return Err(());
    }
    if started {
        words.push(word);
    }
    Ok(words)
}
