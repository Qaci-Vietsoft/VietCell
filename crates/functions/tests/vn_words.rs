//! Reference cases for the Vietnamese reading of a number, each recording where its reading
//! comes from.
//!
//! A case with no recorded basis is worth very little: nobody can tell later whether the
//! expected text is the convention or somebody's guess, and the test then protects the guess.
//! So every case carries a [`Source`], and [`corpus_lint`] refuses the table if one does not.
//!
//! ## What is cited here, and what is not
//!
//! The sources below are the requirement this crate implements and the rule table in the
//! implementation -- both checkable inside this repository. What is **not** here is a citation
//! of a Vietnamese published authority: a grammar, or the ministry circular that governs
//! invoice wording. Those need someone who can hold the document open to record a page, so the
//! task that asks for them stays open and this table says plainly what backing it does have.
//! The readings themselves are the conventional ones, which is why they are here; the point of
//! being explicit is that nobody later mistakes a rule reference for a published citation.

use vietcell_functions::vn::words::{self, Capitalize, Options, irregular, options};

/// Where a case's expected reading comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// A scenario in `openspec/changes/vietnamese-language-features/specs/calc/
    /// vietnamese-functions/spec.md`, named by its heading.
    Requirement { scenario: &'static str },
    /// One of the irregular rules the implementation declares, by its `Rule::name`.
    Rule { rule: &'static str },
}

impl Source {
    /// Whether this source actually says something. A citation with no text is no citation.
    fn recorded(&self) -> bool {
        match self {
            Self::Requirement { scenario } => !scenario.trim().is_empty(),
            Self::Rule { rule } => {
                !rule.trim().is_empty() && irregular::RULES.iter().any(|r| r.name == *rule)
            }
        }
    }
}

struct Case {
    value: f64,
    expected: &'static str,
    source: Source,
}

const CASES: &[Case] = &[
    Case {
        value: 21.0,
        expected: "hai mươi mốt",
        source: Source::Rule {
            rule: "unit after a ten",
        },
    },
    Case {
        value: 15.0,
        expected: "mười lăm",
        source: Source::Rule {
            rule: "five after a ten",
        },
    },
    Case {
        value: 105.0,
        expected: "một trăm lẻ năm",
        source: Source::Rule {
            rule: "zero-tens filler",
        },
    },
    Case {
        value: 10.0,
        expected: "mười",
        source: Source::Rule {
            rule: "tens contraction",
        },
    },
    Case {
        value: 11.0,
        expected: "mười một",
        source: Source::Rule {
            rule: "unit after a ten",
        },
    },
    Case {
        value: 25.0,
        expected: "hai mươi lăm",
        source: Source::Rule {
            rule: "five after a ten",
        },
    },
    Case {
        value: 101.0,
        expected: "một trăm lẻ một",
        source: Source::Rule {
            rule: "zero-tens filler",
        },
    },
    Case {
        value: 1_005.0,
        expected: "một nghìn không trăm lẻ năm",
        source: Source::Requirement {
            scenario: "Grouping words scale correctly",
        },
    },
    Case {
        value: 1_000_000.0,
        expected: "một triệu",
        source: Source::Requirement {
            scenario: "Grouping words scale correctly",
        },
    },
    Case {
        value: 1_234_567.0,
        expected: "một triệu hai trăm ba mươi bốn nghìn năm trăm sáu mươi bảy",
        source: Source::Requirement {
            scenario: "Grouping words scale correctly",
        },
    },
    Case {
        value: 3_204_015_006.0,
        expected: "ba tỷ hai trăm lẻ bốn triệu không trăm mười lăm nghìn không trăm lẻ sáu",
        source: Source::Requirement {
            scenario: "Grouping words scale correctly",
        },
    },
    Case {
        value: 1.5,
        expected: "một phẩy năm",
        source: Source::Requirement {
            scenario: "A decimal fraction is handled as documented",
        },
    },
    Case {
        value: 0.0,
        expected: "không",
        source: Source::Requirement {
            scenario: "Irregular unit forms are produced",
        },
    },
];

/// The lint: a table where any case has no recorded source is not a reference table.
fn corpus_lint(cases: &[Case]) -> Result<(), String> {
    for case in cases {
        if !case.source.recorded() {
            return Err(format!(
                "the case for {} has no recorded source: {:?}",
                case.value, case.source,
            ));
        }
    }
    Ok(())
}

#[test]
fn every_reference_case_reads_as_recorded() {
    let plain = Options::plain();
    for case in CASES {
        let text = words::words(case.value, &plain)
            .unwrap_or_else(|e| panic!("{} should be readable: {e}", case.value));
        assert_eq!(
            text, case.expected,
            "{} read as {text}, expected {} ({:?})",
            case.value, case.expected, case.source,
        );
    }
}

#[test]
fn the_corpus_lint_passes_for_the_table_and_fails_for_an_unsourced_case() {
    corpus_lint(CASES).expect("every case records its source");

    let unsourced = [Case {
        value: 7.0,
        expected: "bảy",
        source: Source::Requirement { scenario: "" },
    }];
    let error = corpus_lint(&unsourced).expect_err("an empty citation is not a source");
    assert!(error.contains('7'), "the lint names the case: {error}");

    // A rule name that no rule answers to is not a source either, or a citation could be
    // satisfied by any text at all.
    let invented = [Case {
        value: 7.0,
        expected: "bảy",
        source: Source::Rule {
            rule: "the seven rule",
        },
    }];
    corpus_lint(&invented).expect_err("a rule that does not exist is not a source");
}

/// Every rule the implementation declares is exercised by at least one case, so a rule cannot
/// be added without a reading that shows what it does.
#[test]
fn every_irregular_rule_has_a_case_behind_it() {
    for rule in irregular::RULES {
        let covered = CASES.iter().any(|c| match c.source {
            Source::Rule { rule: named } => named == rule.name,
            _ => false,
        });
        assert!(covered, "no case cites the {} rule", rule.name);
    }
}

/// The invoice line the function exists for, end to end through the options.
#[test]
fn an_invoice_amount_reads_with_the_currency_and_the_closing_word() {
    let text = words::words(1_250_000.0, &Options::invoice()).expect("a readable amount");
    assert_eq!(text, "Một triệu hai trăm năm mươi nghìn đồng chẵn");

    let without = words::words(
        1_250_000.0,
        &Options {
            capitalize: Capitalize::None,
            currency: Some(options::DONG),
            closing: false,
            allow_negative: false,
        },
    )
    .expect("a readable amount");
    assert_eq!(without, "một triệu hai trăm năm mươi nghìn đồng");
}
