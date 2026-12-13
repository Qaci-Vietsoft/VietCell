//! Original bounded package seeds. Expected outcomes are checked before mutation campaigns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expected {
    Opens,
    Error,
    WarningOrError,
}
#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub name: &'static str,
    pub bytes: &'static [u8],
    pub expected: Expected,
}
pub fn cases() -> Vec<Case> {
    use Expected::*;
    vec![
        Case {
            name: "strict.xlsx",
            bytes: include_bytes!("../tests/corpus/namespaces/strict.xlsx"),
            expected: Opens,
        },
        Case {
            name: "transitional.xlsx",
            bytes: include_bytes!("../tests/corpus/namespaces/transitional.xlsx"),
            expected: Opens,
        },
        Case {
            name: "truncated-package.xlsx",
            bytes: include_bytes!("corpus/truncated-package.xlsx"),
            expected: Error,
        },
        Case {
            name: "cyclic-relationships.xlsx",
            bytes: include_bytes!("corpus/cyclic-relationships.xlsx"),
            expected: Error,
        },
        Case {
            name: "mislabelled-workbook.xlsx",
            bytes: include_bytes!("corpus/mislabelled-workbook.xlsx"),
            expected: Error,
        },
        Case {
            name: "enormous-attribute.xlsx",
            bytes: include_bytes!("corpus/enormous-attribute.xlsx"),
            expected: WarningOrError,
        },
        Case {
            name: "enormous-declaration.xlsx",
            bytes: include_bytes!("corpus/enormous-declaration.xlsx"),
            expected: Opens,
        },
        Case {
            name: "enormous-real-rectangle.xlsx",
            bytes: include_bytes!("corpus/enormous-real-rectangle.xlsx"),
            expected: Error,
        },
        Case {
            name: "deep-xml.xlsx",
            bytes: include_bytes!("corpus/deep-xml.xlsx"),
            expected: Error,
        },
        Case {
            name: "recursive-entities.xlsx",
            bytes: include_bytes!("corpus/recursive-entities.xlsx"),
            expected: Error,
        },
        Case {
            name: "shared-text-expansion.xlsx",
            bytes: include_bytes!("corpus/shared-text-expansion.xlsx"),
            expected: Error,
        },
        Case {
            name: "shared-formula-expansion.xlsx",
            bytes: include_bytes!("corpus/shared-formula-expansion.xlsx"),
            expected: Error,
        },
        Case {
            name: "truncated-xml.xlsx",
            bytes: include_bytes!("corpus/truncated-xml.xlsx"),
            expected: Error,
        },
    ]
}
pub fn check(case: Case) {
    let result = vietcell_io::read_package(case.bytes);
    match case.expected {
        Expected::Error => assert!(result.is_err(), "{} must be refused", case.name),
        Expected::Opens => {
            let read = result.unwrap_or_else(|e| panic!("{}: {e}", case.name));
            assert!(!read.workbook.sheets.is_empty());
            assert!(
                read.workbook
                    .sheets
                    .iter()
                    .map(|s| s.cells.len())
                    .sum::<usize>()
                    < 100,
                "{} allocated from declared dimensions",
                case.name
            );
        }
        Expected::WarningOrError => {
            if let Ok(read) = result {
                assert!(!read.warnings.is_empty(), "{} opened silently", case.name);
            }
        }
    }
}
