//! What executing a command produced.
//!
//! Five outcomes, and the reason there are five rather than two is the rule that nothing partial
//! or unsupported may be presented as success. A boolean cannot carry "it worked for some of the
//! range", and a `Result` cannot carry "we do not implement that yet" without calling it an
//! error, which it is not — the command understood the request perfectly and declined it.
//!
//! [`CommandOutcome::format`] is the shared presentation contract for GUI, CLI and agents.

use core::fmt;

use vietcell_core::addr::RangeAddr;
use vietcell_i18n::{Catalogue, t};

use super::params::{AppliedDefault, ParamError};
use super::spec::ParamSpec;

/// A request for the interface to collect parameters, not an engine-owned dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiRequest {
    Dialog {
        command: String,
        title: &'static str,
        params: Vec<ParamSpec>,
    },
}

/// Which deprecated identifier this invocation used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliasUse {
    pub retired: String,
    pub current: String,
}

/// One result, with the execution metadata shared by every client.
#[derive(Clone, Debug, PartialEq)]
pub struct CommandOutcome {
    pub outcome: Outcome,
    pub ui_request: Option<UiRequest>,
    pub defaults: Vec<AppliedDefault>,
    pub alias: Option<AliasUse>,
    pub diagnostic: Option<Diagnostic>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Diagnostic {
    Parameter(ParamError),
    UnknownCommand(String),
    PanickedCommand(String),
}

/// Machine status is never translated; visible explanations always are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormattedOutcome {
    pub status: &'static str,
    pub text: String,
    pub warnings: Vec<String>,
    pub is_success: bool,
    pub exit_code: i32,
    pub dialog_title: Option<String>,
}

impl From<Outcome> for CommandOutcome {
    fn from(outcome: Outcome) -> Self {
        Self {
            outcome,
            ui_request: None,
            defaults: Vec::new(),
            alias: None,
            diagnostic: None,
        }
    }
}

impl CommandOutcome {
    pub fn failed(reason: impl Into<String>) -> Self {
        Outcome::failed(reason).into()
    }
    pub fn parameter_error(error: ParamError) -> Self {
        let mut result = Self::failed(error.to_string());
        result.diagnostic = Some(Diagnostic::Parameter(error));
        result
    }
    pub fn unknown_command(id: &str) -> Self {
        let mut result = Self::failed(format!("Unknown command: {id}"));
        result.diagnostic = Some(Diagnostic::UnknownCommand(id.to_owned()));
        result
    }
    pub fn panicked_command(id: &str) -> Self {
        let mut result = Self::failed(format!("Command panicked: {id}"));
        result.diagnostic = Some(Diagnostic::PanickedCommand(id.to_owned()));
        result
    }

    pub fn format(&self, catalogue: &Catalogue) -> FormattedOutcome {
        let text = match &self.outcome {
            Outcome::Done => t!(catalogue, "Completed").to_owned(),
            Outcome::DoneWithWarnings { .. } => t!(catalogue, "Completed with warnings").to_owned(),
            Outcome::DoneWithText { text, .. } => text.clone(),
            Outcome::DoneWithContext {
                message, arguments, ..
            } => {
                let mut values = vietcell_i18n::Arguments::new();
                for (name, value) in arguments {
                    values = values.with(*name, value);
                }
                catalogue.translate_formatted(message, &values).text
            }
            Outcome::Partial { done, not_done, .. } => {
                t!(
                    catalogue,
                    "Partially completed: {done}. Not completed: {not_done}",
                    done = done,
                    not_done = not_done
                )
                .text
            }
            Outcome::Unsupported { what } => {
                t!(
                    catalogue,
                    "Not supported: {reason}",
                    reason = catalogue.translate(what)
                )
                .text
            }
            Outcome::Failed { reason } => {
                t!(
                    catalogue,
                    "Failed: {reason}",
                    reason = catalogue.translate(reason)
                )
                .text
            }
            Outcome::FailedWithContext { reason, arguments }
            | Outcome::FileFailed {
                reason, arguments, ..
            } => {
                let mut values = vietcell_i18n::Arguments::new();
                for (name, value) in arguments {
                    values = values.with(*name, value);
                }
                let reason = catalogue.translate_formatted(reason, &values).text;
                t!(catalogue, "Failed: {reason}", reason = reason).text
            }
        };
        let text = match &self.diagnostic {
            Some(Diagnostic::Parameter(error)) => error.format(catalogue),
            Some(Diagnostic::UnknownCommand(id)) => {
                t!(catalogue, "Unknown command: {command}", command = id).text
            }
            Some(Diagnostic::PanickedCommand(id)) => {
                t!(
                    catalogue,
                    "Command {command} failed unexpectedly; its changes were rolled back",
                    command = id
                )
                .text
            }
            None => text,
        };
        let waiting = self.ui_request.is_some();
        let text = if waiting {
            t!(catalogue, "Input is required before this command can run").to_owned()
        } else {
            text
        };
        let mut warnings: Vec<String> = self
            .outcome
            .warnings()
            .iter()
            .map(|warning| {
                let message = catalogue.translate(warning.message);
                match &warning.about {
                    Some(about) if !about.trim().is_empty() => {
                        t!(
                            catalogue,
                            "{message}: {about}",
                            message = message,
                            about = about
                        )
                        .text
                    }
                    _ => message.to_owned(),
                }
            })
            .collect();
        for default in &self.defaults {
            warnings.push(
                t!(
                    catalogue,
                    "Default applied: {name} = {value}",
                    name = &default.name,
                    value = default.value.interchange_text()
                )
                .text,
            );
        }
        if let Some(alias) = &self.alias {
            warnings.push(
                t!(
                    catalogue,
                    "Deprecated command {retired}; used {current}",
                    retired = &alias.retired,
                    current = &alias.current
                )
                .text,
            );
        }
        FormattedOutcome {
            status: if waiting {
                "input-required"
            } else {
                self.outcome.kind()
            },
            text,
            warnings,
            is_success: !waiting && self.outcome.is_complete(),
            exit_code: if waiting {
                2
            } else if let Outcome::FileFailed { kind, .. } = &self.outcome {
                kind.exit_code()
            } else if self.outcome.is_complete() {
                0
            } else {
                1
            },
            dialog_title: self.ui_request.as_ref().map(|request| match request {
                UiRequest::Dialog { title, .. } => catalogue.translate(title).to_owned(),
            }),
        }
    }
}

/// Something worth telling the user that did not stop the command.
///
/// `message` is the English text, which is its translation key. `about` names what it concerns —
/// a range, a sheet — and is **not** translated, because a cell reference reads the same in every
/// language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warning {
    pub message: &'static str,
    pub about: Option<String>,
}

impl Warning {
    /// A warning about nothing in particular.
    pub const fn plain(message: &'static str) -> Self {
        Self {
            message,
            about: None,
        }
    }

    /// A warning about a named thing.
    pub fn about(message: &'static str, about: impl Into<String>) -> Self {
        Self {
            message,
            about: Some(about.into()),
        }
    }

    /// A warning about a range, which is the commonest case.
    pub fn about_range(message: &'static str, range: RangeAddr) -> Self {
        Self::about(message, range.to_a1())
    }
}

/// What executing a command produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It did what was asked.
    Done,
    /// It did what was asked, and there is something the user should know.
    DoneWithWarnings { warnings: Vec<Warning> },
    /// It did what was asked, and the answer is text for the caller to read rather than a
    /// change applied to the document -- drafting a formula from a description is this:
    /// nothing is written until a separate command accepts the draft.
    DoneWithText {
        text: String,
        warnings: Vec<Warning>,
    },
    /// A successful report localized at presentation, without translating its user data.
    DoneWithContext {
        message: &'static str,
        arguments: Vec<(&'static str, String)>,
        warnings: Vec<Warning>,
    },
    /// It did part of what was asked. `done` and `not_done` say which part, so the user can see
    /// what is left rather than guessing from the result.
    Partial {
        done: String,
        not_done: String,
        warnings: Vec<Warning>,
    },
    /// VietCell understood the request and does not implement it. Not an error: nothing went
    /// wrong, and nothing was half-applied.
    Unsupported { what: &'static str },
    /// It could not run, or ran and failed. The document is unchanged.
    Failed { reason: String },
    /// The same failure kind, with a translation template and untranslated user data.
    FailedWithContext {
        reason: &'static str,
        arguments: Vec<(&'static str, String)>,
    },
    /// File failures keep their machine classification across translation and clients.
    FileFailed {
        kind: FileFailure,
        reason: &'static str,
        arguments: Vec<(&'static str, String)>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileFailure {
    Corrupt,
    Unsupported,
    Encrypted,
}
impl FileFailure {
    pub const fn exit_code(self) -> i32 {
        match self {
            Self::Corrupt => 3,
            Self::Unsupported => 4,
            Self::Encrypted => 5,
        }
    }
}

impl Outcome {
    /// Whether the command did everything that was asked.
    ///
    /// `false` for partial, unsupported and failed alike. This is the question a caller should
    /// ask; asking "is it Done" would treat `DoneWithWarnings` as a failure and asking "is it not
    /// Failed" would treat `Unsupported` as a success.
    pub const fn is_complete(&self) -> bool {
        matches!(
            self,
            Self::Done
                | Self::DoneWithWarnings { .. }
                | Self::DoneWithText { .. }
                | Self::DoneWithContext { .. }
        )
    }

    /// Whether anything at all changed. A partial outcome changed something; the rest did not,
    /// except a plain success. Text carries no change: it is an answer, not an edit.
    pub const fn changed_something(&self) -> bool {
        matches!(
            self,
            Self::Done | Self::DoneWithWarnings { .. } | Self::Partial { .. }
        )
    }

    /// A stable name for the outcome, which an automation client reads and which is the same in
    /// every locale.
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::DoneWithWarnings { .. } => "done-with-warnings",
            Self::DoneWithText { .. } | Self::DoneWithContext { .. } => "done-with-text",
            Self::Partial { .. } => "partial",
            Self::Unsupported { .. } => "unsupported",
            Self::Failed { .. } | Self::FailedWithContext { .. } | Self::FileFailed { .. } => {
                "failed"
            }
        }
    }

    /// The warnings it carries, if any.
    pub fn warnings(&self) -> &[Warning] {
        match self {
            Self::DoneWithWarnings { warnings }
            | Self::DoneWithText { warnings, .. }
            | Self::DoneWithContext { warnings, .. }
            | Self::Partial { warnings, .. } => warnings,
            Self::Done
            | Self::Unsupported { .. }
            | Self::Failed { .. }
            | Self::FileFailed { .. }
            | Self::FailedWithContext { .. } => &[],
        }
    }

    /// A success carrying warnings, or a plain success when there are none.
    pub fn done_with(warnings: Vec<Warning>) -> Self {
        if warnings.is_empty() {
            Self::Done
        } else {
            Self::DoneWithWarnings { warnings }
        }
    }

    /// A success whose answer is text the caller reads, with whatever warnings go with it (an
    /// "unverified" caveat, most often).
    pub fn done_with_text(text: impl Into<String>, warnings: Vec<Warning>) -> Self {
        Self::DoneWithText {
            text: text.into(),
            warnings,
        }
    }

    /// A failure with a reason.
    pub fn failed(reason: impl Into<String>) -> Self {
        Self::Failed {
            reason: reason.into(),
        }
    }
    pub fn failed_with<const N: usize>(
        reason: &'static str,
        arguments: [(&'static str, String); N],
    ) -> Self {
        Self::FailedWithContext {
            reason,
            arguments: arguments.into_iter().collect(),
        }
    }
}

impl fmt::Display for Outcome {
    /// The stable kind, for a log. What a person reads is built by the formatter from the
    /// structured fields and translated.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.kind())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_outcome() -> Vec<Outcome> {
        vec![
            Outcome::Done,
            Outcome::DoneWithWarnings {
                warnings: vec![Warning::plain("Some formatting was not preserved")],
            },
            Outcome::DoneWithText {
                text: "=SUM(A1:A10)".to_owned(),
                warnings: vec![Warning::plain("Unverified model output")],
            },
            Outcome::Partial {
                done: "12 cells".to_owned(),
                not_done: "3 locked cells".to_owned(),
                warnings: Vec::new(),
            },
            Outcome::Unsupported {
                what: "Array formulas are not implemented yet",
            },
            Outcome::Failed {
                reason: "No workbook is open".to_owned(),
            },
        ]
    }

    #[test]
    fn there_are_six_outcomes_and_each_has_a_stable_name() {
        let outcomes = every_outcome();
        assert_eq!(outcomes.len(), 6);
        let names: Vec<&str> = outcomes.iter().map(Outcome::kind).collect();
        assert_eq!(
            names,
            vec![
                "done",
                "done-with-warnings",
                "done-with-text",
                "partial",
                "unsupported",
                "failed",
            ],
        );
        for name in &names {
            assert!(
                name.is_ascii(),
                "an automation client reads `{name}` in every locale",
            );
        }
    }

    #[test]
    fn only_a_completed_command_reports_as_complete() {
        assert!(Outcome::Done.is_complete());
        assert!(
            Outcome::done_with(vec![Warning::plain("something")]).is_complete(),
            "a warning does not make a success a failure",
        );
        for outcome in [
            Outcome::Partial {
                done: "a".to_owned(),
                not_done: "b".to_owned(),
                warnings: Vec::new(),
            },
            Outcome::Unsupported { what: "something" },
            Outcome::failed("something"),
        ] {
            assert!(
                !outcome.is_complete(),
                "{} must not report as complete",
                outcome.kind(),
            );
        }
    }

    #[test]
    fn unsupported_is_not_a_failure_and_not_a_success() {
        let unsupported = Outcome::Unsupported {
            what: "Array formulas are not implemented yet",
        };
        assert!(!unsupported.is_complete(), "nothing was done");
        assert!(
            !unsupported.changed_something(),
            "and nothing was half-applied",
        );
        assert_ne!(
            unsupported.kind(),
            Outcome::failed("x").kind(),
            "the command understood the request and declined it; nothing went wrong",
        );
    }

    #[test]
    fn a_partial_outcome_says_what_was_done_and_what_was_not() {
        let partial = Outcome::Partial {
            done: "12 cells".to_owned(),
            not_done: "3 locked cells".to_owned(),
            warnings: Vec::new(),
        };
        let Outcome::Partial { done, not_done, .. } = &partial else {
            unreachable!("it is partial");
        };
        assert!(!done.is_empty() && !not_done.is_empty());
        assert!(
            partial.changed_something(),
            "something was applied, which is what makes it partial rather than failed",
        );
    }

    #[test]
    fn warnings_are_carried_only_where_they_belong() {
        for outcome in every_outcome() {
            let count = outcome.warnings().len();
            match outcome.kind() {
                "done-with-warnings" => assert_eq!(count, 1),
                _ => assert!(count <= 1, "{} reported {count} warnings", outcome.kind(),),
            }
        }
        assert_eq!(Outcome::Done.warnings().len(), 0);
        assert_eq!(Outcome::failed("x").warnings().len(), 0);
    }

    #[test]
    fn a_success_with_no_warnings_is_a_plain_success() {
        assert_eq!(
            Outcome::done_with(Vec::new()),
            Outcome::Done,
            "an empty warning list should not make a caller show a warning area",
        );
    }

    #[test]
    fn a_warnings_subject_is_not_translated_while_its_message_is() {
        let warning = Warning::about("Could not widen", "B2:D4");
        assert_eq!(
            warning.about.as_deref(),
            Some("B2:D4"),
            "a cell reference reads the same in every language",
        );
        assert!(
            warning.message.is_ascii(),
            "the message is English source text, which is its translation key",
        );
    }

    #[test]
    fn a_warning_about_a_range_quotes_it_in_a1_notation() {
        let range = match "B2:D4".parse::<RangeAddr>() {
            Ok(range) => range,
            Err(e) => unreachable!("B2:D4 must parse: {e}"),
        };
        let warning = Warning::about_range("Could not widen", range);
        assert_eq!(warning.about.as_deref(), Some("B2:D4"));
    }
}
