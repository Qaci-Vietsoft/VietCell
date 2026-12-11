#![cfg(test)]
//! `assist.formula.draft`, exercised through `Session::execute` like every other command.

use std::sync::Arc;
use vietcell_engine::{
    Session,
    assist_hook::{DraftError, DraftRequest, FormulaDraftHook},
    cmd::{self, ParamValue, ParamValues},
};

#[derive(Debug)]
struct Fixed(Result<&'static str, &'static str>);

impl FormulaDraftHook for Fixed {
    fn draft(&self, _request: &DraftRequest) -> Result<String, DraftError> {
        self.0
            .map(str::to_owned)
            .map_err(|e| DraftError::Provider(e.to_owned()))
    }
}

fn session_with(hook: Option<Arc<dyn FormulaDraftHook>>) -> Session {
    let session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    match hook {
        Some(hook) => session.with_assist_hook(hook),
        None => session,
    }
}

fn draft(session: &mut Session, description: &str) -> cmd::Outcome {
    session
        .execute(
            "assist.formula.draft",
            ParamValues::new().with("description", ParamValue::Text(description.into())),
        )
        .outcome
}

/// Task 3.3's first clause: no assistant configured is unsupported, not an error.
#[test]
fn drafting_without_a_configured_assistant_is_unsupported_not_failed() {
    let mut session = session_with(None);
    let outcome = draft(&mut session, "tổng A1 và A2");
    assert!(
        matches!(outcome, cmd::Outcome::Unsupported { .. }),
        "an unconfigured assistant is nothing going wrong, not an error: {outcome:?}",
    );
}

/// Task 3.2's first clause: unparseable model output is "no usable formula", not a suggestion
/// with a defect.
#[test]
fn a_syntactically_broken_draft_is_reported_as_no_usable_formula() {
    let mut session = session_with(Some(Arc::new(Fixed(Ok("=SUM(")))));
    let outcome = draft(&mut session, "tổng");
    assert!(
        matches!(&outcome, cmd::Outcome::Failed { reason } if reason.contains("No usable formula")),
        "{outcome:?}",
    );
}

/// Task 3.2's second clause: a drafted formula calling a function the registry does not have
/// is reported by name rather than offered.
#[test]
fn a_draft_calling_an_invented_function_is_named_and_refused() {
    let mut session = session_with(Some(Arc::new(Fixed(Ok("=TONGTIEN(A1:A2)")))));
    let outcome = draft(&mut session, "tổng");
    assert!(
        matches!(&outcome, cmd::Outcome::Failed { reason } if reason.contains("TONGTIEN")),
        "{outcome:?}",
    );
}

/// Task 3.3's second clause: a valid draft comes back as text, with no document mutation and
/// no undo step -- there is nothing to undo because nothing was done.
#[test]
fn a_valid_draft_is_returned_as_text_and_writes_nothing() {
    let mut session = session_with(Some(Arc::new(Fixed(Ok("=SUM(A1:A2)")))));
    session.execute("file.new", ParamValues::new());
    let outcome = draft(&mut session, "tổng A1 và A2");
    match outcome {
        cmd::Outcome::DoneWithText { text, warnings } => {
            assert!(text.contains("SUM"), "{text:?}");
            assert!(
                !warnings.is_empty(),
                "a drafted formula must carry the unverified caveat",
            );
        }
        other => unreachable!("expected a drafted text, got {other:?}"),
    }
    let doc = session.active_document().expect("file.new opened one");
    assert!(!doc.is_modified(), "drafting must not touch the document");
    assert!(!doc.history().can_undo(), "drafting must add no undo step");
}

/// The vi-VN dialect: a request made while the vi-VN locale is active asks the hook for a
/// Vietnamese-dialect draft and shows the accepted formula in that dialect.
#[test]
fn the_active_locale_decides_the_drafts_dialect() {
    #[derive(Debug)]
    struct Echo;
    impl FormulaDraftHook for Echo {
        fn draft(&self, request: &DraftRequest) -> Result<String, DraftError> {
            assert!(request.vietnamese, "vi-VN is the documented default locale");
            // The model answers in the standard, comma-separated dialect its training data
            // overwhelmingly uses; the engine re-renders the accepted dialect for display.
            Ok("=SUM(A1,A2)".to_owned())
        }
    }
    let mut session = session_with(Some(Arc::new(Echo)));
    let outcome = draft(&mut session, "tổng A1 và A2");
    match outcome {
        cmd::Outcome::DoneWithText { text, .. } => {
            assert!(
                text.contains(';'),
                "vi-VN separates arguments with a semicolon: {text:?}"
            );
        }
        other => unreachable!("expected a drafted text, got {other:?}"),
    }
}
