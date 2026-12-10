//! That the interface changes the document only by executing a registered command.
//!
//! The repository-wide boundary check already refuses a `command_*` call outside a command
//! module. This is the other half, stated for the interface itself: of everything the shell asks
//! of its session, only `execute` may change anything.

use std::{collections::BTreeSet, path::Path};

/// Session methods the interface is allowed to call, and why each is harmless.
const ALLOWED: [&str; 2] = [
    // The one path that changes a document. Everything a control does arrives here.
    "execute",
    // Read-only: hands back a shared reference for drawing.
    "active_document",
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
