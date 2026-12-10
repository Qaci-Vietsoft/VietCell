//! The two forms of output: one for a person, one for a program.
//!
//! Both are built from the same `FormattedOutcome`, so neither can say something the other does
//! not. In particular a warning appears in both: dropping one because a format has no obvious
//! place for it is the failure this module exists to prevent.

use crate::json;
use vietcell_engine::cmd::{CommandOutcome, registry::Listing};
use vietcell_i18n::Catalogue;

/// Which form to print.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Lines for a person to read.
    Human,
    /// One JSON value, for a program.
    Machine,
}

/// What a command produced, in the chosen form.
pub fn outcome(reported: &CommandOutcome, catalogue: &Catalogue, form: Form) -> String {
    let formatted = reported.format(catalogue);
    match form {
        Form::Human => {
            let mut lines = vec![formatted.text.clone()];
            // Prefixed so a warning cannot be mistaken for the result line.
            lines.extend(formatted.warnings.iter().map(|w| format!("  ! {w}")));
            lines.join("\n")
        }
        Form::Machine => json::object(&[
            ("status", json::string(formatted.status)),
            ("text", json::string(&formatted.text)),
            ("success", formatted.is_success.to_string()),
            (
                "warnings",
                json::array(
                    &formatted
                        .warnings
                        .iter()
                        .map(|w| json::string(w))
                        .collect::<Vec<String>>(),
                ),
            ),
        ]),
    }
}

/// The exit code a shell should see for an outcome.
pub fn exit_code(reported: &CommandOutcome, catalogue: &Catalogue) -> i32 {
    reported.format(catalogue).exit_code
}

/// Every command the registry holds, in the chosen form.
pub fn listing(listings: &[Listing], form: Form) -> String {
    match form {
        Form::Human => listings
            .iter()
            .map(|entry| {
                let params: Vec<String> = entry
                    .params
                    .iter()
                    .map(|p| {
                        if p.required {
                            format!("{}=<{}>", p.name, p.kind)
                        } else {
                            format!("[{}=<{}>]", p.name, p.kind)
                        }
                    })
                    .collect();
                format!("{:<20} {} {}", entry.id, entry.label, params.join(" "))
                    .trim_end()
                    .to_owned()
            })
            .collect::<Vec<String>>()
            .join("\n"),
        Form::Machine => json::array(
            &listings
                .iter()
                .map(|entry| {
                    json::object(&[
                        ("id", json::string(&entry.id)),
                        ("label", json::string(&entry.label)),
                        ("undoable", entry.undoable.to_string()),
                        (
                            "params",
                            json::array(
                                &entry
                                    .params
                                    .iter()
                                    .map(|p| {
                                        json::object(&[
                                            ("name", json::string(&p.name)),
                                            ("kind", json::string(&p.kind)),
                                            ("required", p.required.to_string()),
                                        ])
                                    })
                                    .collect::<Vec<String>>(),
                            ),
                        ),
                    ])
                })
                .collect::<Vec<String>>(),
        ),
    }
}
