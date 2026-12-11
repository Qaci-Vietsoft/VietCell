//! Checks that `docs/vietnamese-functions.md` says what the code does.
//!
//! A document describing a prefix, a rule or a limit that the code no longer uses is worse than
//! no document: a reader trusts it. These tests fail when the two disagree, so the document is
//! updated in the change that moves the code.

const DOC: &str = include_str!("../../../docs/vietnamese-functions.md");

/// Task 1.5: the documented prefix is the constant, not a copy of it that drifted.
#[test]
fn the_documented_prefix_is_the_one_the_registry_enforces() {
    let prefix = vietcell_functions::spec::EXTENSION_PREFIX;
    assert!(
        DOC.contains(&format!("`{prefix}`")),
        "the document must show the prefix {prefix} the registry uses",
    );
    assert!(
        DOC.contains(&format!("{prefix}WORDS")),
        "the document must name the function as it is registered",
    );
}

/// Task 2.6: every irregular rule the document lists is a rule the code declares, by name and
/// by the word it produces.
#[test]
fn every_irregular_rule_in_the_document_is_a_rule_the_code_declares() {
    for rule in vietcell_functions::vn::words::irregular::RULES {
        assert!(
            DOC.contains(rule.name),
            "the document does not describe the {} rule",
            rule.name,
        );
        assert!(
            DOC.contains(rule.word),
            "the document does not show the word {} that the {} rule produces",
            rule.word,
            rule.name,
        );
    }
}

/// The two documented numbers are the ones the code uses. A document naming a different limit
/// would send somebody looking for a bug that is not there.
#[test]
fn the_documented_limits_are_the_constants() {
    use vietcell_functions::vn::words::bounds::{FRACTION_DIGITS, MAGNITUDE_LIMIT};

    // Written with thousands separators in prose, as a reader reads it.
    let grouped = {
        let digits = format!("{MAGNITUDE_LIMIT:.0}");
        let mut out = String::new();
        let bytes: Vec<char> = digits.chars().collect();
        for (index, ch) in bytes.iter().enumerate() {
            if index > 0 && (bytes.len() - index).is_multiple_of(3) {
                out.push(',');
            }
            out.push(*ch);
        }
        out
    };
    assert!(
        DOC.contains(&grouped),
        "the document must name the magnitude limit {grouped}",
    );
    assert!(
        DOC.contains("Four decimal places") && FRACTION_DIGITS == 4,
        "the document and the code must agree on how many decimal places are read",
    );
}

/// The document must keep saying that the portability behaviour is not built, for as long as it
/// is not built. When task 1.4 lands, this test is what tells whoever lands it to rewrite that
/// section rather than leave a stale warning.
#[test]
fn the_unbuilt_portability_behaviour_is_marked_as_unbuilt() {
    assert!(
        DOC.contains("Status: not implemented yet"),
        "the portability section describes behaviour that does not exist and must say so",
    );
}
