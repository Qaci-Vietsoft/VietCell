//! Keeps `docs/interface-testing.md` honest about what this suite actually asserts.
//!
//! Both directions matter. A document that names a test which no longer exists misleads a
//! reader; a test the document never mentions means the "checked by hand" list is the thing that
//! is wrong, because a contributor reading it would skip something the suite already covers.

use std::{collections::BTreeSet, path::Path};

const DOC: &str = include_str!("../../../../docs/interface-testing.md");
const HAND_CHECKED: &str = "## Checked by hand";

/// Every `#[test]` function in this suite, by name.
fn test_functions() -> BTreeSet<String> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("it");
    let mut found = BTreeSet::new();
    let mut stack = vec![directory];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) => unreachable!("the suite's own directory must be readable: {e}"),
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
            let mut after_attribute = false;
            for line in source.lines() {
                let line = line.trim();
                if line == "#[test]" {
                    after_attribute = true;
                    continue;
                }
                if after_attribute {
                    if let Some(rest) = line.strip_prefix("fn ")
                        && let Some(name) = rest.split('(').next()
                    {
                        found.insert(name.to_owned());
                    }
                    after_attribute = false;
                }
            }
        }
    }
    found
}

/// The body of the hand-checked section.
fn hand_checked() -> &'static str {
    DOC.split(HAND_CHECKED).nth(1).unwrap_or_default()
}

#[test]
fn every_test_in_this_suite_is_named_in_the_document() {
    let tests = test_functions();
    assert!(
        tests.len() >= 7,
        "the extractor found {} tests, which is fewer than exist, so this comparison would be \
         checking almost nothing",
        tests.len(),
    );
    let undocumented: Vec<&String> = tests.iter().filter(|name| !DOC.contains(*name)).collect();
    assert!(
        undocumented.is_empty(),
        "docs/interface-testing.md never names these tests, so its hand-checked list may be \
         claiming a contributor must check something the suite already covers: {undocumented:?}",
    );
}

#[test]
fn nothing_listed_as_hand_checked_has_an_automated_test() {
    let section = hand_checked();
    assert!(
        section.contains('-'),
        "the hand-checked section is empty or was not found, so this test checks nothing",
    );
    let tests = test_functions();
    let covered: Vec<&String> = tests
        .iter()
        .filter(|name| section.contains(name.as_str()))
        .collect();
    assert!(
        covered.is_empty(),
        "these are listed as checked by hand yet have an automated test, so the document is \
         asking for work the suite already does: {covered:?}",
    );
}
