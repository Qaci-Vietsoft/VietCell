//! `cargo xtask lints` — fails when a guarded lint is silenced instead of the code being fixed.
//!
//! The specification requires that lints detecting panicking constructs "SHALL be denied rather
//! than suppressed", with a scenario that a change silencing one "fails and names the
//! suppression". Denying them in the workspace manifest is not enough on its own: a local
//! `#[allow(clippy::unwrap_used)]` or an edit to the lint table would quietly undo it. This
//! check closes both routes.
//!
//! `unsafe_code` is listed too, even though `forbid` already makes a local `allow` a compile
//! error. The value here is the second route: an edit lowering `forbid` to `deny` in the
//! manifest would compile, and would make every local exemption work again.
//!
//! Scanning is textual, so it tracks comments and string literals to avoid reporting an
//! attribute that only appears inside one. What it cannot see is an attribute assembled by a
//! macro; nothing in the workspace does that, and `cargo xtask layers` would not catch it
//! either.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

/// Why the check could not run, as opposed to a violation it found.
#[derive(Debug)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl Error {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

/// The lints that may not be suppressed, and the weakest level the manifest may set them to.
/// `forbid` is stronger than `deny`, so a manifest setting `forbid` where `deny` is required
/// passes.
const GUARDED: &[(&str, &str)] = &[
    ("unsafe_code", "forbid"),
    ("clippy::unwrap_used", "deny"),
    ("clippy::expect_used", "deny"),
    ("clippy::panic", "deny"),
    ("clippy::indexing_slicing", "deny"),
];

/// How strict a lint level is. Only the ordering matters.
fn strength(level: &str) -> Option<u8> {
    match level {
        "allow" => Some(0),
        "warn" => Some(1),
        "deny" => Some(2),
        "forbid" => Some(3),
        _ => None,
    }
}

/// Something the check found wrong.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Violation {
    /// An attribute in the sources silences a guarded lint.
    Suppressed {
        file: String,
        line: usize,
        lint: String,
        attribute: String,
    },
    /// The manifest no longer sets a guarded lint strictly enough.
    Weakened {
        lint: String,
        required: String,
        found: String,
    },
    /// The manifest does not mention a guarded lint at all.
    Missing { lint: String, required: String },
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Suppressed {
                file,
                line,
                lint,
                attribute,
            } => write!(
                f,
                "{file}:{line} silences `{lint}` with `{attribute}`; \
                 fix the code the lint reports instead of suppressing it",
            ),
            Self::Weakened {
                lint,
                required,
                found,
            } => write!(
                f,
                "the workspace lint table sets `{lint}` to `{found}`, which is weaker than the \
                 required `{required}`; restoring it is not optional",
            ),
            Self::Missing { lint, required } => write!(
                f,
                "the workspace lint table does not set `{lint}`, which must be `{required}`",
            ),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Scanning sources
// ---------------------------------------------------------------------------------------------

/// One attribute found in a source file, with the line it starts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribute {
    pub line: usize,
    /// The attribute as written, including the leading `#[` or `#![`.
    pub text: String,
}

/// Find every attribute in a Rust source file, skipping comments and string literals.
///
/// Returns attributes as written, so the message can quote what it found.
pub fn attributes(source: &str) -> Vec<Attribute> {
    let chars: Vec<char> = source.chars().collect();
    let mut found = Vec::new();
    let mut at = 0usize;
    let mut line = 1usize;
    let mut block_depth = 0usize;

    while at < chars.len() {
        let c = chars.get(at).copied().unwrap_or('\0');
        let next = chars.get(at + 1).copied();

        if c == '\n' {
            line += 1;
            at += 1;
            continue;
        }

        if block_depth > 0 {
            if c == '/' && next == Some('*') {
                block_depth += 1;
                at += 2;
            } else if c == '*' && next == Some('/') {
                block_depth -= 1;
                at += 2;
            } else {
                at += 1;
            }
            continue;
        }

        // Comments.
        if c == '/' && next == Some('/') {
            while at < chars.len() && chars.get(at).copied() != Some('\n') {
                at += 1;
            }
            continue;
        }
        if c == '/' && next == Some('*') {
            block_depth = 1;
            at += 2;
            continue;
        }

        // Raw strings: r"..", r#".."#, with any number of hashes.
        if c == 'r'
            && matches!(next, Some('"') | Some('#'))
            && let Some(after) = skip_raw_string(&chars, at, &mut line)
        {
            at = after;
            continue;
        }

        // Ordinary strings and character literals.
        if c == '"' {
            at = skip_quoted(&chars, at + 1, '"', &mut line);
            continue;
        }
        if c == '\'' {
            // Could be a lifetime (`'a`) rather than a literal; a lifetime has no closing quote
            // on the same token, and `skip_quoted` stopping at the newline handles that safely.
            at = skip_quoted(&chars, at + 1, '\'', &mut line);
            continue;
        }

        // An attribute: `#[` or `#![`.
        if c == '#' {
            let opens_at = match next {
                Some('[') => Some(at + 1),
                Some('!') if chars.get(at + 2).copied() == Some('[') => Some(at + 2),
                _ => None,
            };
            if let Some(bracket) = opens_at
                && let Some(end) = match_bracket(&chars, bracket)
            {
                let text: String = chars.get(at..=end).unwrap_or(&[]).iter().collect();
                let newlines = text.matches('\n').count();
                found.push(Attribute {
                    line,
                    text: collapse(&text),
                });
                line += newlines;
                at = end + 1;
                continue;
            }
        }

        at += 1;
    }

    found
}

/// Advance past a raw string starting at `at`, returning the index after it.
fn skip_raw_string(chars: &[char], at: usize, line: &mut usize) -> Option<usize> {
    let mut hashes = 0usize;
    let mut cursor = at + 1;
    while chars.get(cursor).copied() == Some('#') {
        hashes += 1;
        cursor += 1;
    }
    if chars.get(cursor).copied() != Some('"') {
        return None;
    }
    cursor += 1;
    let closing: String = std::iter::once('"')
        .chain(std::iter::repeat_n('#', hashes))
        .collect();
    let closing: Vec<char> = closing.chars().collect();

    while cursor < chars.len() {
        if chars.get(cursor).copied() == Some('\n') {
            *line += 1;
        }
        if chars.get(cursor..cursor + closing.len()) == Some(closing.as_slice()) {
            return Some(cursor + closing.len());
        }
        cursor += 1;
    }
    Some(chars.len())
}

/// Advance past a quoted run starting at `at`, honouring backslash escapes. Stops at a newline
/// so an unterminated literal cannot swallow the rest of the file.
fn skip_quoted(chars: &[char], at: usize, quote: char, line: &mut usize) -> usize {
    let mut cursor = at;
    while cursor < chars.len() {
        match chars.get(cursor).copied() {
            Some('\\') => cursor += 2,
            Some('\n') => {
                *line += 1;
                return cursor + 1;
            }
            Some(c) if c == quote => return cursor + 1,
            Some(_) => cursor += 1,
            None => break,
        }
    }
    chars.len()
}

/// Given the index of a `[`, return the index of its matching `]`.
fn match_bracket(chars: &[char], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut cursor = open;
    while cursor < chars.len() {
        match chars.get(cursor).copied() {
            Some('[') => depth += 1,
            Some(']') => {
                depth -= 1;
                if depth == 0 {
                    return Some(cursor);
                }
            }
            _ => {}
        }
        cursor += 1;
    }
    None
}

/// Squash an attribute's internal whitespace so a multi-line one reads on one line.
fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<&str>>().join(" ")
}

/// Which guarded lints an attribute silences, if any.
///
/// Both `allow` and `expect` silence a lint; `expect` additionally warns when the lint would
/// not have fired, which does not make it an acceptable way to keep panicking code.
pub fn silenced(attribute: &str) -> Vec<String> {
    let mut out = Vec::new();
    let silencing = ["allow", "expect"]
        .into_iter()
        .any(|keyword| contains_call(attribute, keyword));
    if !silencing {
        return out;
    }
    for &(lint, _) in GUARDED {
        // `clippy::panic` may be written bare inside a `clippy::` group, and `unwrap_used`
        // likewise; match the tail so both spellings are caught.
        let tail = lint.rsplit("::").next().unwrap_or(lint);
        if contains_word(attribute, lint) || contains_word(attribute, tail) {
            out.push(lint.to_owned());
        }
    }
    out
}

/// Whether `text` contains `keyword` immediately followed by `(`, so `allow(..)` matches but a
/// lint named `allow_something` does not.
fn contains_call(text: &str, keyword: &str) -> bool {
    text.match_indices(keyword).any(|(index, _)| {
        let before_is_boundary = index
            .checked_sub(1)
            .and_then(|i| text.get(i..index))
            .and_then(|s| s.chars().next())
            .is_none_or(|c| !c.is_alphanumeric() && c != '_');
        let after = text.get(index + keyword.len()..).unwrap_or("").trim_start();
        before_is_boundary && after.starts_with('(')
    })
}

/// Whether `text` contains `word` as a whole identifier rather than as a substring.
fn contains_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(index, _)| {
        let before_ok = index
            .checked_sub(1)
            .and_then(|i| text.get(i..index))
            .and_then(|s| s.chars().next())
            .is_none_or(|c| !c.is_alphanumeric() && c != '_');
        let after_ok = text
            .get(index + word.len()..)
            .and_then(|s| s.chars().next())
            .is_none_or(|c| !c.is_alphanumeric() && c != '_' && c != ':');
        before_ok && after_ok
    })
}

// ---------------------------------------------------------------------------------------------
// The check
// ---------------------------------------------------------------------------------------------

/// The lint levels the workspace manifest declares, as `lint name -> level`.
pub type Declared = BTreeMap<String, String>;

/// Check the declared lint levels and the scanned sources.
///
/// `sources` maps a display path to that file's contents.
pub fn check(declared: &Declared, sources: &BTreeMap<String, String>) -> Vec<Violation> {
    let mut found = Vec::new();

    for &(lint, required) in GUARDED {
        match declared.get(lint) {
            None => found.push(Violation::Missing {
                lint: lint.to_owned(),
                required: required.to_owned(),
            }),
            Some(level) => {
                let weak = match (strength(level), strength(required)) {
                    (Some(have), Some(need)) => have < need,
                    // An unrecognised level is not demonstrably strong enough.
                    _ => true,
                };
                if weak {
                    found.push(Violation::Weakened {
                        lint: lint.to_owned(),
                        required: required.to_owned(),
                        found: level.clone(),
                    });
                }
            }
        }
    }

    for (path, source) in sources {
        for attribute in attributes(source) {
            for lint in silenced(&attribute.text) {
                found.push(Violation::Suppressed {
                    file: path.clone(),
                    line: attribute.line,
                    lint,
                    attribute: attribute.text.clone(),
                });
            }
        }
    }

    found.sort();
    found.dedup();
    found
}

// ---------------------------------------------------------------------------------------------
// Reading the repository
// ---------------------------------------------------------------------------------------------

/// Read the guarded lint levels out of the workspace manifest's lint tables.
pub fn declared_levels(cargo_toml: &str) -> Result<Declared, Error> {
    let value: toml::Value =
        toml::from_str(cargo_toml).map_err(|e| Error::new(format!("Cargo.toml: {e}")))?;

    let mut out = Declared::new();
    let lints = value
        .get("workspace")
        .and_then(|w| w.get("lints"))
        .ok_or_else(|| Error::new("Cargo.toml has no [workspace.lints] table"))?;

    for (group, prefix) in [("rust", ""), ("clippy", "clippy::")] {
        let Some(table) = lints.get(group).and_then(|t| t.as_table()) else {
            continue;
        };
        for (name, setting) in table {
            // A level is either a bare string or a table with a `level` key.
            let level = setting.as_str().map(str::to_owned).or_else(|| {
                setting
                    .get("level")
                    .and_then(|l| l.as_str())
                    .map(str::to_owned)
            });
            if let Some(level) = level {
                out.insert(format!("{prefix}{name}"), level);
            }
        }
    }
    Ok(out)
}

/// Every `.rs` file in the repository, excluding build output.
fn rust_sources(root: &Path) -> Result<BTreeMap<String, String>, Error> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) => return Err(Error::new(format!("could not read {}: {e}", dir.display()))),
        };
        for entry in entries {
            let entry =
                entry.map_err(|e| Error::new(format!("could not read {}: {e}", dir.display())))?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                if matches!(name.as_str(), "target" | ".git" | "plan" | "node_modules") {
                    continue;
                }
                stack.push(path);
            } else if name.ends_with(".rs") {
                let text = std::fs::read_to_string(&path)
                    .map_err(|e| Error::new(format!("could not read {}: {e}", path.display())))?;
                let display = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(display, text);
            }
        }
    }
    Ok(out)
}

/// Run the check against the repository. Returns the number of violations.
pub fn run(root: &Path) -> Result<usize, Error> {
    let manifest: PathBuf = root.join("Cargo.toml");
    let text = std::fs::read_to_string(&manifest)
        .map_err(|e| Error::new(format!("could not read {}: {e}", manifest.display())))?;
    let declared = declared_levels(&text)?;
    let sources = rust_sources(root)?;

    println!(
        "lints: {} guarded lint(s), {} source file(s) scanned",
        GUARDED.len(),
        sources.len(),
    );

    let violations = check(&declared, &sources);
    if violations.is_empty() {
        println!("lints: OK");
        return Ok(0);
    }

    eprintln!("\nlints: {} violation(s)", violations.len());
    for violation in &violations {
        eprintln!("  - {violation}");
    }
    Ok(violations.len())
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn good_levels() -> Declared {
        GUARDED
            .iter()
            .map(|&(lint, level)| (lint.to_owned(), level.to_owned()))
            .collect()
    }

    fn sources(path: &str, text: &str) -> BTreeMap<String, String> {
        [(path.to_owned(), text.to_owned())].into_iter().collect()
    }

    #[test]
    fn a_clean_repository_has_no_violations() {
        let clean = "fn main() {\n    println!(\"hello\");\n}\n";
        assert_eq!(
            check(&good_levels(), &sources("src/main.rs", clean)),
            vec![]
        );
    }

    #[test]
    fn an_allow_attribute_on_a_guarded_lint_is_named_with_its_file_and_line() {
        let text = "fn a() {}\n\n#[allow(clippy::unwrap_used)]\nfn b() {}\n";
        let found = check(&good_levels(), &sources("crates/core/src/lib.rs", text));
        let Some(Violation::Suppressed {
            file,
            line,
            lint,
            attribute,
        }) = found.first()
        else {
            unreachable!("expected a suppression, got {found:?}");
        };
        assert_eq!(file, "crates/core/src/lib.rs");
        assert_eq!(*line, 3, "the line the attribute is on");
        assert_eq!(lint, "clippy::unwrap_used");
        assert_eq!(attribute, "#[allow(clippy::unwrap_used)]");
    }

    #[test]
    fn an_expect_attribute_silences_just_as_much_as_allow() {
        let text = "#[expect(clippy::panic)]\nfn b() {}\n";
        assert!(
            matches!(
                check(&good_levels(), &sources("a.rs", text)).first(),
                Some(Violation::Suppressed { lint, .. }) if lint == "clippy::panic"
            ),
            "expect suppresses the lint too; it only adds a warning when unused",
        );
    }

    #[test]
    fn an_inner_attribute_is_caught() {
        let text = "#![allow(unsafe_code)]\nfn main() {}\n";
        assert!(
            !check(&good_levels(), &sources("a.rs", text)).is_empty(),
            "a crate-level allow is the most damaging form, not an exempt one",
        );
    }

    #[test]
    fn a_grouped_attribute_catches_the_guarded_member() {
        let text = "#[allow(dead_code, clippy::indexing_slicing, unused_mut)]\nfn b() {}\n";
        let found = check(&good_levels(), &sources("a.rs", text));
        assert_eq!(
            found.len(),
            1,
            "only the guarded lint is reported: {found:?}"
        );
        assert!(
            matches!(found.first(), Some(Violation::Suppressed { lint, .. })
                     if lint == "clippy::indexing_slicing"),
            "{found:?}",
        );
    }

    #[test]
    fn a_multi_line_attribute_is_caught_and_quoted_on_one_line() {
        let text = "#[allow(\n    clippy::panic,\n)]\nfn b() {}\n";
        let found = check(&good_levels(), &sources("a.rs", text));
        let Some(Violation::Suppressed {
            attribute, line, ..
        }) = found.first()
        else {
            unreachable!("expected a suppression, got {found:?}");
        };
        assert_eq!(*line, 1);
        assert_eq!(attribute, "#[allow( clippy::panic, )]");
    }

    #[test]
    fn an_allow_of_an_unguarded_lint_is_fine() {
        let text = "#[allow(dead_code)]\nfn b() {}\n";
        assert_eq!(
            check(&good_levels(), &sources("a.rs", text)),
            vec![],
            "this check guards four panic lints and unsafe_code, not every lint",
        );
    }

    #[test]
    fn an_attribute_inside_a_comment_is_not_reported() {
        for text in [
            "// #[allow(clippy::panic)]\nfn b() {}\n",
            "/* #[allow(clippy::panic)] */\nfn b() {}\n",
            "/* outer /* nested #[allow(clippy::panic)] */ still inside */\nfn b() {}\n",
            "//! The module docs mention `#[allow(unsafe_code)]` as forbidden.\nfn b() {}\n",
        ] {
            assert_eq!(
                check(&good_levels(), &sources("a.rs", text)),
                vec![],
                "a mention is not a suppression: {text}",
            );
        }
    }

    #[test]
    fn an_attribute_inside_a_string_is_not_reported() {
        for text in [
            "const S: &str = \"#[allow(clippy::panic)]\";\n",
            "const S: &str = r\"#[allow(clippy::panic)]\";\n",
            "const S: &str = r#\"#[allow(clippy::panic)]\"#;\n",
            "const S: &str = \"he said \\\"#[allow(clippy::panic)]\\\"\";\n",
        ] {
            assert_eq!(
                check(&good_levels(), &sources("a.rs", text)),
                vec![],
                "a fixture or message is not a suppression: {text}",
            );
        }
    }

    #[test]
    fn a_lifetime_does_not_derail_the_scan() {
        let text = "struct S<'a>(&'a str);\n#[allow(clippy::panic)]\nfn b() {}\n";
        assert!(
            !check(&good_levels(), &sources("a.rs", text)).is_empty(),
            "the single quote in a lifetime must not hide what follows",
        );
    }

    #[test]
    fn an_expect_call_in_ordinary_code_is_not_an_attribute() {
        let text = "fn b(o: Option<u8>) -> u8 {\n    o.expect(\"present\")\n}\n";
        assert_eq!(
            check(&good_levels(), &sources("a.rs", text)),
            vec![],
            "`.expect(..)` is a method call, not an `expect` attribute",
        );
    }

    #[test]
    fn a_weakened_lint_level_is_reported_with_both_levels() {
        let mut levels = good_levels();
        levels.insert("clippy::panic".to_owned(), "warn".to_owned());
        let found = check(&levels, &BTreeMap::new());
        assert_eq!(
            found,
            vec![Violation::Weakened {
                lint: "clippy::panic".to_owned(),
                required: "deny".to_owned(),
                found: "warn".to_owned(),
            }],
        );
        let message = found.first().expect("one violation").to_string();
        for needle in ["clippy::panic", "warn", "deny"] {
            assert!(message.contains(needle), "{message} must name {needle}");
        }
    }

    #[test]
    fn forbid_satisfies_a_requirement_of_deny() {
        let mut levels = good_levels();
        levels.insert("clippy::panic".to_owned(), "forbid".to_owned());
        assert_eq!(
            check(&levels, &BTreeMap::new()),
            vec![],
            "stricter than required is not a violation",
        );
    }

    #[test]
    fn deny_does_not_satisfy_a_requirement_of_forbid() {
        let mut levels = good_levels();
        levels.insert("unsafe_code".to_owned(), "deny".to_owned());
        assert!(
            matches!(
                check(&levels, &BTreeMap::new()).first(),
                Some(Violation::Weakened { lint, .. }) if lint == "unsafe_code"
            ),
            "deny would let a local allow through, which is the whole point of forbid",
        );
    }

    #[test]
    fn a_lint_dropped_from_the_table_is_reported_as_missing() {
        let mut levels = good_levels();
        levels.remove("clippy::unwrap_used");
        assert!(
            check(&levels, &BTreeMap::new()).contains(&Violation::Missing {
                lint: "clippy::unwrap_used".to_owned(),
                required: "deny".to_owned(),
            }),
            "deleting the row is the easiest way to silence a lint, so it must fail too",
        );
    }

    #[test]
    fn levels_are_read_from_both_lint_tables_and_from_the_table_form() {
        let declared = declared_levels(
            "\
[workspace]
members = []

[workspace.lints.rust]
unsafe_code = \"forbid\"

[workspace.lints.clippy]
unwrap_used = \"deny\"
expect_used = { level = \"deny\", priority = -1 }
",
        )
        .expect("the manifest parses");

        assert_eq!(
            declared.get("unsafe_code").map(String::as_str),
            Some("forbid")
        );
        assert_eq!(
            declared.get("clippy::unwrap_used").map(String::as_str),
            Some("deny"),
            "clippy lints are keyed with their prefix",
        );
        assert_eq!(
            declared.get("clippy::expect_used").map(String::as_str),
            Some("deny"),
            "the table form carries the level under a `level` key",
        );
    }

    #[test]
    fn a_manifest_with_no_lint_table_is_an_error_not_a_panic() {
        let error = declared_levels("[workspace]\nmembers = []\n")
            .expect_err("a workspace with no lint table cannot be checked");
        assert!(error.to_string().contains("workspace.lints"), "{error}");
    }

    #[test]
    fn the_real_workspace_manifest_satisfies_every_guarded_lint() {
        let manifest = include_str!("../../Cargo.toml");
        let declared = declared_levels(manifest).expect("the real manifest parses");
        assert_eq!(
            check(&declared, &BTreeMap::new()),
            vec![],
            "the committed manifest must declare every guarded lint strictly enough",
        );
    }
}
