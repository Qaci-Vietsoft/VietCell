//! `cargo xtask i18n-report` — translation coverage, and a check that nothing a person reads
//! was written as a literal.
//!
//! Two halves, with different scopes, and the difference matters.
//!
//! **Coverage** is workspace-wide. A `t!` anywhere declares a translatable string, so every
//! crate is scanned for keys and every catalogue under `crates/i18n/locales/` is measured
//! against them. Missing keys are listed, not counted, because a count tells a translator
//! nothing.
//!
//! **The hard-coded-literal check** applies only to crates at or above the interface layer. Below
//! it, a string literal is usually an interchange contract — an error's text, a function name,
//! `A1` notation — and translating one would be a defect rather than an improvement. Scoping the
//! check by layer is what keeps it from flagging exactly the strings that must not be
//! translated.
//!
//! # What "looks like something a person reads" means
//!
//! A heuristic, stated so it can be argued with: a literal is suspect when it holds at least two
//! words made of letters. `"Sheet already exists"` is suspect; `"a1"`, `"#REF!"`, `"{:>8}"` and
//! `"utf-8"` are not. The rule errs towards silence rather than towards noise, because a check
//! that cries wolf gets an allow-list, and an allow-list is where this sort of rule goes to die.
//!
//! It will need tightening when there is an interface to tighten it against. Until a crate
//! that presents text to a person exists, the check reports **skipped** with that reason rather
//! than passing on an empty scope.
//!
//! # Test code is not scanned
//!
//! A `#[cfg(test)]` module is skipped by both halves. Its `t!` calls are fixtures, and demanding
//! Vietnamese for them would make the catalogue a list of test strings; its prose literals are
//! assertion messages, which no user reads. The first draft scanned them and reported two of
//! this crate's own fixtures as strings needing translation.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

/// Why the report could not be produced, as opposed to something it found.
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

/// A translatable string, and where it was declared.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub text: String,
    pub file: String,
    pub line: usize,
}

/// A literal in an interface crate that looks like something a person reads.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Suspect {
    pub text: String,
    pub file: String,
    pub line: usize,
}

impl fmt::Display for Suspect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{} presents \"{}\" without the translation system; wrap it in `t!`",
            self.file, self.line, self.text,
        )
    }
}

/// A run of source text and whether it is code, so literals inside comments are not read as
/// literals.
struct Scanner<'a> {
    chars: Vec<char>,
    at: usize,
    line: usize,
    source: &'a str,
}

impl<'a> Scanner<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            chars: source.chars().collect(),
            at: 0,
            line: 1,
            source,
        }
    }

    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.at + ahead).copied()
    }

    /// Skip a line comment, a block comment, or neither. Returns whether anything was skipped.
    fn skip_comment(&mut self) -> bool {
        if self.peek(0) == Some('/') && self.peek(1) == Some('/') {
            while self.at < self.chars.len() && self.peek(0) != Some('\n') {
                self.at += 1;
            }
            return true;
        }
        if self.peek(0) == Some('/') && self.peek(1) == Some('*') {
            self.at += 2;
            let mut depth = 1usize;
            while self.at < self.chars.len() && depth > 0 {
                if self.peek(0) == Some('\n') {
                    self.line += 1;
                }
                if self.peek(0) == Some('/') && self.peek(1) == Some('*') {
                    depth += 1;
                    self.at += 2;
                } else if self.peek(0) == Some('*') && self.peek(1) == Some('/') {
                    depth -= 1;
                    self.at += 2;
                } else {
                    self.at += 1;
                }
            }
            return true;
        }
        false
    }

    /// Read a string literal starting at the opening quote, returning its contents.
    ///
    /// Handles raw strings with any number of hashes. Returns `None` when there is no literal
    /// here.
    fn take_string(&mut self) -> Option<String> {
        // A raw string: `r`, some hashes, then a quote.
        if self.peek(0) == Some('r') {
            let mut hashes = 0usize;
            while self.peek(1 + hashes) == Some('#') {
                hashes += 1;
            }
            if self.peek(1 + hashes) == Some('"') {
                self.at += 2 + hashes;
                let closing: Vec<char> = std::iter::once('"')
                    .chain(std::iter::repeat_n('#', hashes))
                    .collect();
                let mut out = String::new();
                while self.at < self.chars.len() {
                    if self.chars.get(self.at..self.at + closing.len()) == Some(closing.as_slice())
                    {
                        self.at += closing.len();
                        return Some(out);
                    }
                    if self.peek(0) == Some('\n') {
                        self.line += 1;
                    }
                    out.push(self.peek(0).unwrap_or('\0'));
                    self.at += 1;
                }
                return Some(out);
            }
            return None;
        }

        if self.peek(0) != Some('"') {
            return None;
        }
        self.at += 1;
        let mut out = String::new();
        while self.at < self.chars.len() {
            match self.peek(0) {
                Some('\\') => {
                    // Keep the escape's meaning simple: a backslash and whatever follows are one
                    // unit, and what they denote does not change whether the literal is prose.
                    out.push('\\');
                    if let Some(next) = self.peek(1) {
                        out.push(next);
                    }
                    self.at += 2;
                }
                Some('"') => {
                    self.at += 1;
                    return Some(out);
                }
                Some('\n') => {
                    self.line += 1;
                    out.push('\n');
                    self.at += 1;
                }
                Some(c) => {
                    out.push(c);
                    self.at += 1;
                }
                None => break,
            }
        }
        Some(out)
    }

    /// How many characters a character literal at the cursor occupies, or `None` when the quote
    /// starts a lifetime instead.
    ///
    /// `'a'`, `'\n'`, `'\''` and `'\u{1}'` are literals; the `'a` in `&'a str` is a lifetime.
    /// The distinction matters because a literal quote character, as in `push('"')`, would
    /// otherwise leave the scanner believing a string had opened, and it would then read code as
    /// prose until the next quote.
    fn char_literal_length(&self) -> Option<usize> {
        if self.peek(0) != Some('\'') {
            return None;
        }
        if self.peek(1) == Some('\\') {
            // An escape of unknown length: walk to the closing quote, stepping over escaped pairs.
            let mut at = 1usize;
            while let Some(ch) = self.peek(at) {
                match ch {
                    '\\' => at += 2,
                    '\'' => return Some(at + 1),
                    _ => at += 1,
                }
            }
            return None;
        }
        // One character between quotes, which may itself be a quote.
        if self.peek(1).is_some() && self.peek(2) == Some('\'') {
            return Some(3);
        }
        None
    }

    /// Skip a `#[cfg(test)]` item entirely. Returns whether anything was skipped.
    ///
    /// The attribute may decorate a module or a single function; either way the next braced
    /// block is the item's body, so matching braces from there skips exactly it.
    fn skip_test_item(&mut self) -> bool {
        const MARKER: &str = "#[cfg(test)]";
        let marker: Vec<char> = MARKER.chars().collect();
        if self.chars.get(self.at..self.at + marker.len()) != Some(marker.as_slice()) {
            return false;
        }
        self.at += marker.len();

        // Walk to the body's opening brace, counting lines on the way.
        while self.at < self.chars.len() && self.peek(0) != Some('{') {
            if self.peek(0) == Some('\n') {
                self.line += 1;
            }
            // A `;` means the attribute decorated something with no body, such as a `use`.
            if self.peek(0) == Some(';') {
                self.at += 1;
                return true;
            }
            self.at += 1;
        }

        let mut depth = 0usize;
        while self.at < self.chars.len() {
            match self.peek(0) {
                Some('\n') => self.line += 1,
                Some('{') => depth += 1,
                Some('}') => {
                    depth -= 1;
                    if depth == 0 {
                        self.at += 1;
                        return true;
                    }
                }
                _ => {}
            }
            self.at += 1;
        }
        true
    }

    /// Whether a `t!(` call starts at the cursor. Advances past it when it does.
    ///
    /// The key is the macro's *second* argument, not the text right after `t!(` -- the first
    /// is the catalogue. So the scan has to know it is inside the call, which means tracking
    /// the span rather than looking backwards from a literal. An earlier draft looked three
    /// characters back from the quote and found nothing, because what is there is `t, `.
    fn take_macro_open(&mut self) -> bool {
        if self.peek(0) != Some('t') || self.peek(1) != Some('!') {
            return false;
        }
        // `t` must not be the tail of a longer identifier such as `format!`.
        let preceding = self
            .at
            .checked_sub(1)
            .and_then(|i| self.chars.get(i))
            .copied();
        if preceding.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            return false;
        }
        // Allow whitespace between `t!` and its opening bracket.
        let mut ahead = 2usize;
        while matches!(self.peek(ahead), Some(c) if c.is_whitespace()) {
            ahead += 1;
        }
        if self.peek(ahead) != Some('(') {
            return false;
        }
        self.at += ahead + 1;
        true
    }

    fn source(&self) -> &'a str {
        self.source
    }
}

/// Every translatable key a source file declares, and every literal that is not one.
///
/// Returns `(keys, literals)`. A literal is reported with its line; whether it is suspect is a
/// separate decision, so the scan stays factual.
pub fn scan_source(file: &str, source: &str) -> (Vec<Key>, Vec<Suspect>) {
    let mut keys = Vec::new();
    let mut literals = Vec::new();
    let mut scanner = Scanner::new(source);

    // Bracket nesting, and the call spans we are inside. A span records the depth it opened at
    // and whether its key has been seen, so the first literal in a call is the key and any
    // later one -- a substituted value written inline -- is neither a key nor a suspect.
    let mut depth = 0usize;
    let mut spans: Vec<(usize, bool)> = Vec::new();

    while scanner.at < scanner.chars.len() {
        if scanner.peek(0) == Some('\n') {
            scanner.line += 1;
            scanner.at += 1;
            continue;
        }
        if scanner.skip_comment() {
            continue;
        }
        if scanner.peek(0) == Some('\'') {
            // A character literal or a lifetime. Neither holds prose, but a character literal
            // must be stepped over whole: see `char_literal_length`.
            scanner.at += scanner.char_literal_length().unwrap_or(1);
            continue;
        }
        // Test code is fixtures and assertion messages, neither of which a user reads.
        if scanner.skip_test_item() {
            continue;
        }

        let line = scanner.line;
        if scanner.take_macro_open() {
            spans.push((depth, false));
            depth += 1;
            continue;
        }
        if let Some(text) = scanner.take_string() {
            match spans.last_mut() {
                Some((_, key_taken)) if !*key_taken => {
                    *key_taken = true;
                    keys.push(Key {
                        text,
                        file: file.to_owned(),
                        line,
                    });
                }
                // A later literal inside the same call is a substituted value, not a label.
                Some(_) => {}
                None => literals.push(Suspect {
                    text,
                    file: file.to_owned(),
                    line,
                }),
            }
            continue;
        }

        match scanner.peek(0) {
            Some('(') | Some('[') | Some('{') => depth += 1,
            Some(')') | Some(']') | Some('}') => {
                depth = depth.saturating_sub(1);
                // Leaving the bracket the call opened at closes the span.
                if spans
                    .last()
                    .is_some_and(|&(opened_at, _)| depth == opened_at)
                {
                    spans.pop();
                }
            }
            _ => {}
        }
        scanner.at += 1;
    }

    let _ = scanner.source();
    (keys, literals)
}

/// Reserved mutation-capability identifiers in production code. Reuses the source scanner so
/// comments, raw/escaped strings and cfg(test) items cannot create false call sites.
pub(crate) fn mutation_identifiers(source: &str) -> Vec<(usize, String)> {
    let mut scanner = Scanner::new(source);
    let mut found = Vec::new();
    while scanner.at < scanner.chars.len() {
        if scanner.skip_comment() || scanner.skip_test_item() {
            continue;
        }
        if scanner.take_string().is_some() {
            continue;
        }
        if scanner
            .peek(0)
            .is_some_and(|c| c.is_alphabetic() || c == '_')
        {
            let line = scanner.line;
            let mut word = String::new();
            while let Some(c) = scanner.peek(0) {
                if !c.is_alphanumeric() && c != '_' {
                    break;
                }
                word.push(c);
                scanner.at += 1;
            }
            if word.starts_with("command_") {
                found.push((line, word));
            }
        } else {
            if scanner.peek(0) == Some('\n') {
                scanner.line += 1;
            }
            scanner.at += 1;
        }
    }
    found
}

/// Whether a literal looks like something a person reads.
///
/// Two or more words of letters. Deliberately quiet: a check that flags format specifiers and
/// identifiers gets an allow-list, and the allow-list then carries the real answer.
pub fn looks_like_prose(text: &str) -> bool {
    let words = text
        .split_whitespace()
        .filter(|word| {
            let letters = word.chars().filter(|c| c.is_alphabetic()).count();
            letters >= 2
        })
        .count();
    words >= 2
}

/// What the report found.
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub catalogue_defects: Vec<String>,
    /// Every translatable key, by text, with the places it is declared.
    pub keys: BTreeMap<String, Vec<Key>>,
    /// Per language, the keys it does not translate.
    pub missing: BTreeMap<String, Vec<String>>,
    /// Per language, entries for strings the sources no longer declare.
    pub unused: BTreeMap<String, Vec<String>>,
    /// Literals in interface crates that look like prose.
    pub suspects: Vec<Suspect>,
    /// How many crates the literal check looked at.
    pub interface_crates: usize,
}

impl Report {
    /// How many distinct strings are translatable.
    pub fn key_count(&self) -> usize {
        self.keys.len()
    }

    /// Translated out of total for a language, as a percentage.
    pub fn percent(&self, language: &str) -> u32 {
        let total = self.key_count();
        if total == 0 {
            return 100;
        }
        let missing = self.missing.get(language).map_or(0, Vec::len);
        let translated = total.saturating_sub(missing);
        u32::try_from(translated.saturating_mul(100) / total).unwrap_or(0)
    }

    /// Whether anything needs fixing.
    pub fn is_clean(&self) -> bool {
        self.catalogue_defects.is_empty()
            && self.suspects.is_empty()
            && self.missing.values().all(Vec::is_empty)
    }
}

/// Measure catalogues against keys.
///
/// `catalogues` maps a language tag to the English strings it translates.
pub fn measure(
    keys: &BTreeMap<String, Vec<Key>>,
    catalogues: &BTreeMap<String, BTreeSet<String>>,
) -> (BTreeMap<String, Vec<String>>, BTreeMap<String, Vec<String>>) {
    let mut missing = BTreeMap::new();
    let mut unused = BTreeMap::new();

    for (language, translated) in catalogues {
        let mut absent: Vec<String> = keys
            .keys()
            .filter(|k| !translated.contains(k.as_str()))
            .cloned()
            .collect();
        absent.sort();
        missing.insert(language.clone(), absent);

        let mut extra: Vec<String> = translated
            .iter()
            .filter(|t| !keys.contains_key(t.as_str()))
            .cloned()
            .collect();
        extra.sort();
        unused.insert(language.clone(), extra);
    }
    (missing, unused)
}

/// Collect the report from the repository.
fn collect(root: &Path) -> Result<Report, Error> {
    let plan_text = std::fs::read_to_string(root.join("layers.toml"))
        .map_err(|e| Error::new(format!("could not read layers.toml: {e}")))?;
    let plan = crate::layers::Plan::from_toml(&plan_text).map_err(|e| Error::new(e.to_string()))?;

    let mut report = Report::default();

    for (path, source) in rust_sources(root)? {
        let (keys, literals) = scan_source(&path, &source);
        for key in keys {
            report.keys.entry(key.text.clone()).or_default().push(key);
        }

        // The literal check applies only at or above the interface layer.
        if let Some(crate_name) = crate_of(&path)
            && plan.is_user_facing(&crate_name)
        {
            report.interface_crates += 1;
            report
                .suspects
                .extend(literals.into_iter().filter(|s| looks_like_prose(&s.text)));
        }
    }
    report.suspects.sort();
    report.suspects.dedup();

    let (catalogues, defects) = load_catalogues(root)?;
    report.catalogue_defects = defects;
    let (missing, unused) = measure(&report.keys, &catalogues);
    report.missing = missing;
    require_shipping_catalogue(&mut report, &catalogues);
    report.unused = unused;

    if report.keys.is_empty() && catalogues.is_empty() && report.interface_crates == 0 {
        return Err(Error::new(
            "nothing to report: no `t!` call site outside test code, no catalogue \
             under crates/i18n/locales/, and no crate that presents text to a person",
        ));
    }
    Ok(report)
}

/// Which crate a repository-relative path belongs to, by its manifest directory name.
fn crate_of(path: &str) -> Option<String> {
    let mut parts = path.split('/');
    match parts.next()? {
        "crates" => parts.next().map(|name| format!("vietcell-{name}")),
        "apps" => parts.next().map(str::to_owned),
        "xtask" => Some("xtask".to_owned()),
        _ => None,
    }
}

/// Every `.rs` file in the repository, as `(relative path, contents)`.
fn rust_sources(root: &Path) -> Result<Vec<(String, String)>, Error> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir)
            .map_err(|e| Error::new(format!("could not read {}: {e}", dir.display())))?;
        for entry in entries {
            let entry =
                entry.map_err(|e| Error::new(format!("could not read {}: {e}", dir.display())))?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                // `tests` and `benches` hold code that checks the product rather than code that
                // presents text to a person, so they are out of scope for both halves of this
                // check: a `t!` there is not a shipped string, and an assertion message is not
                // interface prose. Inside `src`, the same exclusion is done per item by
                // `skip_test_item`; a whole directory cannot be, because an integration test
                // file carries no `#[cfg(test)]` of its own.
                if matches!(
                    name.as_str(),
                    "target" | ".git" | "plan" | "node_modules" | "tests" | "benches"
                ) {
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
                out.push((display, text));
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Where catalogues live, relative to the repository root.
///
/// Named rather than spelled inline, so the documentation's claim about the directory can be
/// compared against the code instead of against another copy of the string.
pub fn i18n_locales_path() -> std::path::PathBuf {
    Path::new("crates").join("i18n").join("locales")
}

/// The catalogues under `crates/i18n/locales/`, as language tag to translated keys.
type Catalogues = BTreeMap<String, BTreeSet<String>>;
fn require_shipping_catalogue(report: &mut Report, catalogues: &Catalogues) {
    if !report.keys.is_empty() && !catalogues.contains_key("vi-VN") {
        report
            .missing
            .insert("vi-VN".to_owned(), report.keys.keys().cloned().collect());
    }
}
/// Whether a file under `locales/` describes a locale's conventions rather than its
/// translations. Its stem ends in `.locale`, because the file is `<tag>.locale.toml`.
fn is_conventions_file(stem: &str) -> bool {
    stem.ends_with(".locale")
}

fn load_catalogues(root: &Path) -> Result<(Catalogues, Vec<String>), Error> {
    let dir = root.join(i18n_locales_path());
    if !dir.is_dir() {
        return Ok((BTreeMap::new(), Vec::new()));
    }

    let mut out = BTreeMap::new();
    let mut defects = Vec::new();
    let entries = std::fs::read_dir(&dir)
        .map_err(|e| Error::new(format!("could not read {}: {e}", dir.display())))?;
    for entry in entries {
        let entry =
            entry.map_err(|e| Error::new(format!("could not read {}: {e}", dir.display())))?;
        let path = entry.path();
        let Some(stem) = path.file_stem().map(|s| s.to_string_lossy().to_string()) else {
            continue;
        };
        if path.extension().map(|e| e.to_string_lossy().to_string()) != Some("toml".to_owned()) {
            continue;
        }
        // `vi-VN.locale.toml` holds the locale's conventions -- separators, month names, group
        // sizes -- not translations. It lives in the same directory because it describes the
        // same language, but it is a different shape: parsing it as a catalogue of string pairs
        // fails on the first list or number, and counting its keys as translated strings would
        // report a coverage this catalogue does not have.
        if is_conventions_file(&stem) {
            continue;
        }
        let text = std::fs::read_to_string(&path)
            .map_err(|e| Error::new(format!("could not read {}: {e}", path.display())))?;
        let parsed: BTreeMap<String, String> =
            toml::from_str(&text).map_err(|e| Error::new(format!("{}: {e}", path.display())))?;
        for defect in placeholder_defects(&parsed) {
            defects.push(format!("{stem}: {defect}"));
        }
        for defect in lost_character_defects(&parsed) {
            defects.push(format!("{stem}: {defect}"));
        }
        let translated = parsed
            .into_iter()
            .filter(|(_, value)| !value.trim().is_empty())
            .map(|(key, _)| key)
            .collect();
        out.insert(stem, translated);
    }
    Ok((out, defects))
}

/// Translations whose characters did not survive the trip into the file.
///
/// A translation is written in its own language, so a bare `?` in one whose English source has
/// none is almost always a letter that an encoding step could not represent: the whole of
/// "Sổ tính" arriving as "S? t?nh". Nothing else in this check can see it, because the key
/// comparison reads only the left-hand side of each entry and never looks at a translation.
///
/// A question mark the English asks too is left alone, so "Discard unsaved changes?" keeps its
/// Vietnamese question mark.
fn lost_character_defects(entries: &BTreeMap<String, String>) -> Vec<String> {
    let mut defects = Vec::new();
    for (key, translation) in entries {
        if key.contains('?') || !translation.contains('?') {
            continue;
        }
        defects.push(format!(
            "{key:?} is translated as {translation:?}, which contains `?` where the \n             English does not; a character was almost certainly lost to an encoding step",
        ));
    }
    defects
}

fn placeholder_defects(entries: &BTreeMap<String, String>) -> Vec<String> {
    let mut defects = Vec::new();
    for (key, translation) in entries {
        if translation.trim().is_empty() {
            continue;
        }
        if let Err(error) = vietcell_i18n::format::validate_translation(key, translation) {
            defects.push(format!("{key:?}: {error}"));
        }
    }
    defects
}

/// Produce the report. Returns the number of problems found.
pub fn print_keys(root: &Path) -> Result<usize, Error> {
    let keys: Vec<String> = collect(root)?.keys.into_keys().collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&keys).map_err(|e| Error::new(e.to_string()))?
    );
    Ok(0)
}

#[cfg(test)]
mod declaration_checks {
    use super::*;
    #[test]
    fn declarations_and_runtime_lookups_both_reach_shipping_coverage() {
        let source =
            r#"const LABEL: &str = t!("Close document"); let label = t!(catalogue, "Undo");"#;
        let (keys, _) = scan_source("cmd/close.rs", source);
        assert_eq!(
            keys.iter().map(|k| k.text.as_str()).collect::<Vec<_>>(),
            ["Close document", "Undo"]
        );
        let mut report = Report::default();
        for key in keys {
            report.keys.entry(key.text.clone()).or_default().push(key);
        }
        require_shipping_catalogue(&mut report, &BTreeMap::new());
        assert!(
            !report.is_clean(),
            "real source keys cannot pass with zero catalogues"
        );
        assert_eq!(report.missing.get("vi-VN").map(Vec::len), Some(2));
    }
    #[test]
    fn catalogue_gate_reports_omitted_misnamed_and_malformed_placeholders() {
        for translation in ["Đã xong", "Đã xoá {conut}", "Đã xoá {count"] {
            let errors = placeholder_defects(&BTreeMap::from([(
                "Deleted {count}".to_owned(),
                translation.to_owned(),
            )]));
            assert_eq!(errors.len(), 1, "{translation}");
            assert!(errors[0].contains("Deleted {count}"));
        }
        assert!(
            placeholder_defects(&BTreeMap::from([(
                "{count} {sheet}".to_owned(),
                "{sheet}: {count} ({count})".to_owned()
            )]))
            .is_empty()
        );
    }
}

/// Produce the report. Returns the number of problems found.
pub fn run(root: &Path) -> Result<usize, Error> {
    let report = collect(root)?;

    println!(
        "i18n: {} translatable string(s), {} catalogue(s), {} interface source file(s) checked",
        report.key_count(),
        report.missing.len(),
        report.interface_crates,
    );
    for language in report.missing.keys() {
        let missing = report.missing.get(language).map_or(0, Vec::len);
        println!(
            "  {language:<8} {:>3}%  {} missing",
            report.percent(language),
            missing,
        );
    }

    let mut problems = report.catalogue_defects.len();
    for defect in &report.catalogue_defects {
        eprintln!("i18n: {defect}");
    }

    for (language, missing) in &report.missing {
        if missing.is_empty() {
            continue;
        }
        problems += missing.len();
        eprintln!("\n{language} is missing {} string(s):", missing.len());
        for text in missing {
            eprintln!("  - \"{text}\"");
        }
    }

    for (language, unused) in &report.unused {
        if unused.is_empty() {
            continue;
        }
        // Not a failure: usually a string whose English wording changed, which is worth seeing
        // but does not block anything.
        println!(
            "\n{language} has {} entr(ies) for strings the sources no longer declare:",
            unused.len(),
        );
        for text in unused {
            println!("  - \"{text}\"");
        }
    }

    if !report.suspects.is_empty() {
        problems += report.suspects.len();
        eprintln!(
            "\n{} hard-coded user-facing string(s):",
            report.suspects.len()
        );
        for suspect in &report.suspects {
            eprintln!("  - {suspect}");
        }
    }

    if report.is_clean() {
        println!("i18n: OK");
    }
    Ok(problems)
}

/// Tests that keep `docs/localization.md` honest.
///
/// The document tells a contributor which commands to run and which strings are never
/// translated. A command it names that xtask does not accept would send someone to a dead end,
/// and an interchange exclusion it lists that the code does not honour would be a promise
/// nobody keeps.
#[cfg(test)]
mod localization_doc {
    const DOC: &str = include_str!("../../docs/localization.md");
    const MAIN: &str = include_str!("main.rs");
    const USAGE_PREFIX: &str = "cargo xtask ";

    /// Every `cargo xtask ...` invocation the document gives, as `(subcommand, flags)`.
    fn invocations() -> Vec<(String, Vec<String>)> {
        let mut found = Vec::new();
        for line in DOC.lines() {
            let trimmed = line.trim();
            let Some(rest) = trimmed.strip_prefix(USAGE_PREFIX) else {
                continue;
            };
            let mut words = rest.split_whitespace().map(str::to_owned);
            let Some(subcommand) = words.next() else {
                continue;
            };
            found.push((subcommand, words.collect()));
        }
        found
    }

    #[test]
    fn the_document_names_at_least_the_commands_it_is_about() {
        let named: Vec<String> = invocations().into_iter().map(|(name, _)| name).collect();
        assert!(
            named.iter().any(|n| n == "i18n-report"),
            "the document must tell a contributor how to run the translation report: {named:?}",
        );
        assert!(
            named.iter().any(|n| n == "ci"),
            "and that it runs inside the single check command: {named:?}",
        );
    }

    #[test]
    fn every_command_the_document_gives_is_one_xtask_accepts() {
        for (subcommand, _) in invocations() {
            let dispatched = format!("\"{subcommand}\" =>");
            assert!(
                MAIN.contains(&dispatched),
                "docs/localization.md tells a contributor to run `cargo xtask {subcommand}`, \
                 which main.rs does not dispatch",
            );
        }
    }

    #[test]
    fn every_flag_the_document_gives_is_one_the_command_reads() {
        for (subcommand, flags) in invocations() {
            for flag in flags {
                if !flag.starts_with("--") {
                    continue;
                }
                assert!(
                    MAIN.contains(&format!("\"{flag}\"")),
                    "docs/localization.md gives `cargo xtask {subcommand} {flag}`, but no \
                     command reads {flag}",
                );
            }
        }
    }

    #[test]
    fn the_document_lists_the_interchange_exclusions_the_code_honours() {
        // Each of these is something the code genuinely never translates. A document that
        // listed one the code did translate would be describing a rule nobody follows.
        let exclusions = [
            ("#REF!", "an error value's text"),
            ("#DIV/0!", "another error value's text"),
            ("R1C1", "address notation"),
            ("TRUE", "the logical literals"),
            ("FALSE", "the logical literals"),
            ("home.bold", "a command identifier"),
        ];
        for (needle, what) in exclusions {
            assert!(
                DOC.contains(needle),
                "the document must name {what} as never translated; `{needle}` is missing",
            );
        }
    }

    #[test]
    fn the_document_states_the_prose_heuristic_the_check_uses() {
        // If the rule in the document and the rule in the code drift apart, a contributor
        // cannot predict what will be flagged. Checked as the examples rather than the wording.
        for quiet in ["a1", "#REF!", "{:>8}", "utf-8", "SUM"] {
            assert!(
                DOC.contains(quiet),
                "the document must show `{quiet}` as an example the check stays quiet about",
            );
            assert!(
                !super::looks_like_prose(quiet),
                "`{quiet}` is given as quiet in the document, so the check must not flag it",
            );
        }
        assert!(
            super::looks_like_prose("Sheet already exists"),
            "and the document's flagged example must actually be flagged",
        );
    }

    #[test]
    fn the_document_says_where_catalogues_live_and_the_code_looks_there() {
        assert!(
            DOC.contains("crates/i18n/locales/"),
            "a contributor adding a language needs the directory named",
        );
        assert!(
            super::i18n_locales_path().ends_with("locales"),
            "and the code must look in the directory the document names",
        );
    }

    #[test]
    fn a_conventions_file_is_not_read_as_a_catalogue() {
        // `<tag>.locale.toml` describes separators and month names, not translations. Reading
        // it as a catalogue fails on its first list, which is how this was found: the whole
        // i18n check skipped, and `--no-skips` turned that into a failure.
        assert!(super::is_conventions_file("vi-VN.locale"));
        assert!(super::is_conventions_file("en-US.locale"));
        assert!(!super::is_conventions_file("vi-VN"));
        assert!(!super::is_conventions_file("en-US"));

        // And one really is there, or the skip guards nothing.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(super::i18n_locales_path());
        let names: Vec<String> = std::fs::read_dir(&dir)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().to_string())
                    .collect()
            })
            .unwrap_or_default();
        assert!(
            names.iter().any(|name| name.ends_with(".locale.toml")),
            "no conventions file is present, so this skip is dead code: {names:?}",
        );
        assert!(
            names.iter().any(|name| name == "vi-VN.toml"),
            "and the catalogue it must not be confused with is gone: {names:?}",
        );
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_translation_that_lost_its_characters_is_reported_and_a_real_question_is_not() {
        use std::collections::BTreeMap;
        let entries: BTreeMap<String, String> = [
            // What the corruption looks like: every diacritic replaced by a question mark.
            ("Workbook", "S? t?nh"),
            // A question the English asks too, which must keep its Vietnamese question mark.
            ("Discard unsaved changes?", "Bỏ các thay đổi chưa lưu?"),
            // Sound Vietnamese, diacritics intact.
            ("Ready", "Sẵn sàng"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect();

        let defects = super::lost_character_defects(&entries);
        assert_eq!(defects.len(), 1, "{defects:?}");
        assert!(
            defects[0].contains("Workbook"),
            "the report must name the entry it is talking about: {defects:?}",
        );
    }

    use super::*;

    fn keys_of(source: &str) -> Vec<String> {
        scan_source("a.rs", source)
            .0
            .into_iter()
            .map(|k| k.text)
            .collect()
    }

    fn prose_in(source: &str) -> Vec<Suspect> {
        scan_source("crates/ui/src/shell.rs", source)
            .1
            .into_iter()
            .filter(|s| looks_like_prose(&s.text))
            .collect()
    }

    #[test]
    fn a_translation_macros_key_is_extracted_with_its_location() {
        let source = "fn f() {\n    let _ = t!(cat, \"Sheet already exists\");\n}\n";
        let (keys, _) = scan_source("crates/ui/src/shell.rs", source);
        assert_eq!(keys.len(), 1);
        let key = keys.first().unwrap_or_else(|| unreachable!("one key"));
        assert_eq!(key.text, "Sheet already exists");
        assert_eq!(key.file, "crates/ui/src/shell.rs");
        assert_eq!(key.line, 2, "the line the macro is on");
    }

    #[test]
    fn several_keys_are_extracted_in_order() {
        let source = "t!(c, \"One\");\nt!(c, \"Two\");\nt!(c, \"Three\");\n";
        assert_eq!(keys_of(source), vec!["One", "Two", "Three"]);
    }

    #[test]
    fn a_macro_whose_name_merely_ends_in_t_is_not_the_translation_macro() {
        // `format!` ends in `t`, which a careless scan reads as `t!`.
        for source in [
            "format!(\"Sheet already exists\");",
            "print!(\"Sheet already exists\");",
            "assert!(\"Sheet already exists\");",
            "concat!(\"Sheet already exists\");",
        ] {
            assert_eq!(
                keys_of(source),
                Vec::<String>::new(),
                "`{source}` declares no translatable string",
            );
        }
        assert_eq!(keys_of("t!(c, \"Yes\");"), vec!["Yes"]);
    }

    #[test]
    fn a_key_in_a_comment_is_not_a_key() {
        for source in [
            "// t!(c, \"Commented out\");",
            "/* t!(c, \"Commented out\"); */",
            "/// Use `t!(c, \"Commented out\")` for this.",
            "/* outer /* nested t!(c, \"Commented out\") */ still inside */",
        ] {
            assert_eq!(
                keys_of(source),
                Vec::<String>::new(),
                "`{source}` is a mention, not a call",
            );
        }
    }

    #[test]
    fn a_raw_string_key_is_extracted() {
        assert_eq!(keys_of("t!(c, r\"Raw key\");"), vec!["Raw key"]);
        assert_eq!(
            keys_of("t!(c, r#\"Raw \"quoted\" key\"#);"),
            vec!["Raw \"quoted\" key"]
        );
    }

    #[test]
    fn a_hard_coded_label_is_flagged_with_its_string_and_its_location() {
        let source = "fn draw() {\n    button.set_label(\"Sheet already exists\");\n}\n";
        let found = prose_in(source);
        assert_eq!(found.len(), 1, "{found:?}");
        let suspect = found.first().unwrap_or_else(|| unreachable!("one suspect"));
        assert_eq!(suspect.text, "Sheet already exists");
        assert_eq!(suspect.file, "crates/ui/src/shell.rs");
        assert_eq!(suspect.line, 2);

        let message = suspect.to_string();
        for needle in ["Sheet already exists", "crates/ui/src/shell.rs", "2", "t!"] {
            assert!(
                message.contains(needle),
                "the report must name {needle}: {message}",
            );
        }
    }

    #[test]
    fn a_label_that_went_through_the_macro_is_not_flagged() {
        let source = "button.set_label(t!(cat, \"Sheet already exists\"));";
        assert_eq!(prose_in(source), Vec::new());
    }

    #[test]
    fn identifiers_formats_and_interchange_text_are_not_mistaken_for_prose() {
        // The heuristic errs towards silence. These are the strings that would make the check
        // noisy enough to be switched off.
        for text in [
            "a1",
            "A1",
            "#REF!",
            "#GETTING_DATA",
            "utf-8",
            "{:>8}",
            "{}",
            "vi-VN",
            "/",
            "",
            " ",
            "SUM",
            "sheet_name",
            "x",
            "1.234,56",
        ] {
            assert!(
                !looks_like_prose(text),
                "`{text}` is not prose and must not be flagged",
            );
        }
    }

    #[test]
    fn two_or_more_words_of_letters_is_prose() {
        for text in [
            "Sheet already exists",
            "Save as",
            "Đã xoá dòng",
            "Cannot open",
            "no such sheet",
        ] {
            assert!(looks_like_prose(text), "`{text}` is prose");
        }
    }

    #[test]
    fn coverage_counts_and_names_what_is_missing() {
        let mut keys: BTreeMap<String, Vec<Key>> = BTreeMap::new();
        for text in ["Save", "Open", "Close"] {
            keys.insert(text.to_owned(), Vec::new());
        }
        let mut catalogues = BTreeMap::new();
        catalogues.insert(
            "vi-VN".to_owned(),
            ["Save".to_owned(), "Gone".to_owned()]
                .into_iter()
                .collect::<BTreeSet<String>>(),
        );

        let (missing, unused) = measure(&keys, &catalogues);
        assert_eq!(
            missing.get("vi-VN").cloned().unwrap_or_default(),
            vec!["Close".to_owned(), "Open".to_owned()],
            "named, not counted: a count tells a translator nothing",
        );
        assert_eq!(
            unused.get("vi-VN").cloned().unwrap_or_default(),
            vec!["Gone".to_owned()],
        );

        let report = Report {
            keys,
            missing,
            unused,
            ..Report::default()
        };
        assert_eq!(report.key_count(), 3);
        assert_eq!(report.percent("vi-VN"), 33);
        assert!(!report.is_clean());
    }

    #[test]
    fn a_complete_catalogue_reports_a_hundred_percent_and_clean() {
        let mut keys: BTreeMap<String, Vec<Key>> = BTreeMap::new();
        keys.insert("Save".to_owned(), Vec::new());
        let mut catalogues = BTreeMap::new();
        catalogues.insert(
            "vi-VN".to_owned(),
            ["Save".to_owned()]
                .into_iter()
                .collect::<BTreeSet<String>>(),
        );
        let (missing, unused) = measure(&keys, &catalogues);
        let report = Report {
            keys,
            missing,
            unused,
            ..Report::default()
        };
        assert_eq!(report.percent("vi-VN"), 100);
        assert!(report.is_clean());
    }

    #[test]
    fn a_report_over_no_keys_is_a_hundred_percent_rather_than_undefined() {
        let report = Report::default();
        assert_eq!(report.percent("vi-VN"), 100);
        assert_eq!(report.key_count(), 0);
    }

    #[test]
    fn a_path_is_mapped_to_the_crate_it_belongs_to() {
        assert_eq!(
            crate_of("crates/ui/src/shell.rs").as_deref(),
            Some("vietcell-ui"),
        );
        assert_eq!(
            crate_of("crates/core/src/addr.rs").as_deref(),
            Some("vietcell-core"),
        );
        assert_eq!(
            crate_of("apps/vietcell/src/main.rs").as_deref(),
            Some("vietcell"),
        );
        assert_eq!(crate_of("xtask/src/i18n.rs").as_deref(), Some("xtask"));
        assert_eq!(crate_of("README.md"), None);
    }

    #[test]
    fn a_test_module_is_not_scanned_by_either_half() {
        let source = concat!(
            "fn draw() {\n",
            "    button.set_label(t!(cat, \"Real label\"));\n",
            "}\n",
            "\n",
            "#[cfg(test)]\n",
            "mod tests {\n",
            "    #[test]\n",
            "    fn a_fixture() {\n",
            "        let _ = t!(cat, \"Fixture string\");\n",
            "        assert!(false, \"this assertion message is not a label\");\n",
            "    }\n",
            "}\n",
        );
        let (keys, literals) = scan_source("crates/ui/src/shell.rs", source);
        assert_eq!(
            keys.iter().map(|k| k.text.as_str()).collect::<Vec<&str>>(),
            vec!["Real label"],
            "a fixture's `t!` is not a string needing translation",
        );
        assert!(
            !literals
                .iter()
                .any(|l| l.text.contains("assertion message")),
            "an assertion message is not a label: {literals:?}",
        );
    }

    #[test]
    fn a_test_attribute_on_a_single_function_is_skipped_too() {
        let source = concat!(
            "#[cfg(test)]\n",
            "fn helper() {\n",
            "    let _ = t!(cat, \"Only in tests\");\n",
            "}\n",
            "\n",
            "fn shipped() {\n",
            "    let _ = t!(cat, \"Shipped\");\n",
            "}\n",
        );
        assert_eq!(keys_of(source), vec!["Shipped"]);
    }

    #[test]
    fn code_after_a_test_module_is_still_scanned() {
        // The skip must end at the module's closing brace: not early, and not swallowing the
        // rest of the file.
        let source = concat!(
            "#[cfg(test)]\n",
            "mod tests {\n",
            "    fn nested() {\n",
            "        if true {\n",
            "            let _ = t!(cat, \"Inside\");\n",
            "        }\n",
            "    }\n",
            "}\n",
            "\n",
            "fn after() {\n",
            "    let _ = t!(cat, \"After\");\n",
            "}\n",
        );
        assert_eq!(
            keys_of(source),
            vec!["After"],
            "nested braces must not end the skip early or late",
        );
    }

    #[test]
    fn hostile_source_text_is_scanned_without_panicking() {
        let cases: Vec<String> = vec![
            String::new(),
            "\"".to_owned(),
            "\"unterminated".to_owned(),
            "r\"unterminated".to_owned(),
            "r#\"unterminated".to_owned(),
            "t!(".to_owned(),
            "t!(c,".to_owned(),
            "t!(c, \"".to_owned(),
            "/*".to_owned(),
            "/* /*".to_owned(),
            "//".to_owned(),
            "'".to_owned(),
            "'a".to_owned(),
            "\\\"".to_owned(),
            "\"\\\"\"".to_owned(),
            "\u{0}".to_owned(),
            "t!".repeat(10_000),
            "\"".repeat(10_000),
            format!("t!(c, \"{}\");", "a".repeat(40_000)),
            format!("/*{}", "*".repeat(40_000)),
        ];
        let mut extracted = 0usize;
        for source in cases {
            // Returning at all is the verification.
            let (keys, literals) = scan_source("a.rs", &source);
            extracted += keys.len();
            for item in &literals {
                assert_eq!(item.file, "a.rs");
                assert!(item.line >= 1, "a line number is one-based");
            }
        }
        assert!(
            extracted > 0,
            "no key was extracted from any case, so the extracting branch never ran",
        );
    }
}
