//! That the interface changes the document only by executing a registered command.
//!
//! The repository-wide boundary check already refuses a `command_*` call outside a command
//! module. This is the other half, stated for the interface itself: of everything the shell asks
//! of its session, only registered command execution may change anything.

use std::{collections::BTreeSet, path::Path};

/// Session methods the interface is allowed to call, and why each is harmless.
const ALLOWED: [&str; 10] = [
    // Read-only: the active document's identifier (a `Copy` value), used to key per-document
    // view state and recovery; it cannot reach the document mutably.
    "active_id",
    // Read-only snapshot of copied cells, for the host clipboard text.
    "clipboard",
    // The one path that changes a document. Everything a control does arrives here.
    "execute",
    // The same registry validation/transaction path, targeting a background document for recovery.
    "execute_for",
    // Read-only: hands back a shared reference for drawing.
    "active_document",
    // Read-only document IDs/references, used to checkpoint every open workbook.
    "documents",
    // Read-only storage metadata for recovery offers; writes remain registered commands.
    "recovery_store",
    // Read-only: parameter schemas used to build dialogs for registered commands.
    "registry",
    // Read-only: the active locale, so the grid draws numbers under the conventions the
    // session chose rather than choosing again. Changing it goes through `data.setLocale`
    // like everything else.
    "locale",
    // Read-only: whether a drafting assistant is wired in, so the formula bar's AI button opens
    // the description field rather than the connect panel. Drafting itself goes through
    // `assist.formula.draft` and connecting through `assist.connect`.
    "has_assist_hook",
];

/// Every `session.<name>(` the interface source calls.
fn session_calls() -> BTreeSet<String> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = BTreeSet::new();
    let mut stack = vec![directory];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) => unreachable!("the crate's own sources must be readable: {e}"),
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let source = match std::fs::read_to_string(&path) {
                Ok(source) => source,
                Err(e) => unreachable!("{}: {e}", path.display()),
            };
            for (at, _) in source.match_indices("session.") {
                let rest = &source[at + "session.".len()..];
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if name.is_empty() || !rest[name.len()..].starts_with('(') {
                    continue;
                }
                found.insert(name);
            }
        }
    }
    found
}

#[test]
fn the_interface_changes_the_document_only_through_session_execute() {
    let calls = session_calls();
    assert!(
        calls.contains("execute"),
        "the interface does not execute a command at all, so this test would pass by finding \
         nothing to object to: {calls:?}",
    );
    let outside: Vec<&String> = calls
        .iter()
        .filter(|name| !ALLOWED.contains(&name.as_str()))
        .collect();
    assert!(
        outside.is_empty(),
        "the interface asks its session for something other than executing a command or reading \
         the active document; if one of these can change a document, a control is bypassing the \
         command layer and automation cannot do what the interface does: {outside:?}",
    );
}

/// Ways a colour can be written literally rather than taken from a token.
const COLOUR_LITERALS: [&str; 6] = [
    "Color32::from_rgb",
    "Color32::from_rgba",
    "Color32::from_gray",
    "Color32::WHITE",
    "Color32::BLACK",
    "Color32::RED",
];

#[test]
fn no_colour_is_written_outside_the_token_module() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut offenders = Vec::new();
    let mut scanned = 0usize;
    let mut stack = vec![directory];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) => unreachable!("the crate's own sources must be readable: {e}"),
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            // The token module is where the colours live, so it is the one place they are written.
            if path.file_name().and_then(|n| n.to_str()) == Some("theme.rs") {
                continue;
            }
            let source = match std::fs::read_to_string(&path) {
                Ok(source) => source,
                Err(e) => unreachable!("{}: {e}", path.display()),
            };
            scanned += 1;
            for (number, line) in source.lines().enumerate() {
                for literal in COLOUR_LITERALS {
                    if line.contains(literal) {
                        offenders.push(format!("{}:{} {literal}", path.display(), number + 1));
                    }
                }
            }
        }
    }
    assert!(
        scanned >= 5,
        "only {scanned} source file(s) were scanned, so this check covers almost nothing",
    );
    assert!(
        offenders.is_empty(),
        "a colour is written here instead of taken from the token module, so a theme cannot \
         change it: {offenders:?}",
    );
}
