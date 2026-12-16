#![cfg(test)]
//! `assist.connect`, exercised through `Session::execute` like every other command.

use std::sync::Arc;
use vietcell_engine::{
    Session,
    assist_hook::{AssistConnectHook, ConnectError, ConnectRequest},
    cmd::{self, ParamValue, ParamValues},
};

#[derive(Debug)]
struct Fixed(Result<(), ConnectError>);

impl AssistConnectHook for Fixed {
    fn connect(&self, _request: &ConnectRequest) -> Result<(), ConnectError> {
        self.0.clone()
    }
}

fn session_with(hook: Option<Arc<dyn AssistConnectHook>>) -> Session {
    let session = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    match hook {
        Some(hook) => session.with_assist_connect_hook(hook),
        None => session,
    }
}

fn connect(session: &mut Session, provider: &str, api_key: &str) -> cmd::Outcome {
    session
        .execute(
            "assist.connect",
            ParamValues::new()
                .with("provider", ParamValue::Choice(provider.into()))
                .with("apiKey", ParamValue::Text(api_key.into())),
        )
        .outcome
}

fn vi_catalogue() -> vietcell_i18n::Catalogue {
    vietcell_i18n::Catalogue::vietnamese().expect("vietnamese catalogue must load")
}

/// The formatted (localized) text of a connect outcome, the way a caller actually reads a
/// `FailedWithContext`'s substituted message rather than its raw template and argument list.
fn formatted(session: &mut Session, provider: &str, api_key: &str) -> String {
    session
        .execute(
            "assist.connect",
            ParamValues::new()
                .with("provider", ParamValue::Choice(provider.into()))
                .with("apiKey", ParamValue::Text(api_key.into())),
        )
        .format(&vi_catalogue())
        .text
}

/// No hook configured is unsupported, not an error -- the same distinction
/// `assist.formula.draft` makes for an unconfigured assistant.
#[test]
fn connecting_without_a_configured_hook_is_unsupported_not_failed() {
    let mut session = session_with(None);
    let outcome = connect(&mut session, "anthropic", "sk-example");
    assert!(
        matches!(outcome, cmd::Outcome::Unsupported { .. }),
        "{outcome:?}",
    );
}

/// A blank key is refused before the hook is ever called -- no network request, no storage
/// attempt, for a key that could not possibly be real.
#[test]
fn a_blank_api_key_is_refused_before_the_hook_is_called() {
    #[derive(Debug)]
    struct Panicking;
    impl AssistConnectHook for Panicking {
        fn connect(&self, _request: &ConnectRequest) -> Result<(), ConnectError> {
            unreachable!("must not be called for a blank key");
        }
    }
    let mut session = session_with(Some(Arc::new(Panicking)));
    let outcome = connect(&mut session, "anthropic", "   ");
    assert!(
        matches!(outcome, cmd::Outcome::Failed { .. }),
        "{outcome:?}"
    );
}

/// A successful connection reports done, writes no cell and adds no undo step -- connecting the
/// assistant is a platform-configuration change, not a document edit.
#[test]
fn a_successful_connection_is_done_and_touches_no_document() {
    let mut session = session_with(Some(Arc::new(Fixed(Ok(())))));
    session.execute("file.new", ParamValues::new());
    let outcome = connect(&mut session, "anthropic", "sk-example-not-a-real-key");
    assert!(matches!(outcome, cmd::Outcome::Done), "{outcome:?}");
    let doc = session.active_document().expect("file.new opened one");
    assert!(!doc.is_modified(), "connecting must not touch the document");
    assert!(
        !doc.history().can_undo(),
        "connecting must add no undo step"
    );
}

/// A rejected credential is reported with the provider's own words, and the hook -- not this
/// command -- is what decides never to store or enable on that path.
#[test]
fn a_rejected_credential_is_reported_with_its_reason() {
    let mut session = session_with(Some(Arc::new(Fixed(Err(ConnectError::Invalid(
        "invalid api key".to_owned(),
    ))))));
    let text = formatted(&mut session, "anthropic", "sk-wrong");
    assert!(text.contains("invalid api key"), "{text:?}");
}

/// An unrecognised provider name is reported by name.
#[test]
fn an_unknown_provider_is_named_in_the_failure() {
    let mut session = session_with(Some(Arc::new(Fixed(Err(ConnectError::UnknownProvider(
        "mistral".to_owned(),
    ))))));
    let text = formatted(&mut session, "anthropic", "sk-example");
    assert!(text.contains("mistral"), "{text:?}");
}

/// A storage failure (no writable config directory, say) is reported rather than silently
/// treated as connected.
#[test]
fn a_storage_failure_is_reported_rather_than_silently_connected() {
    let mut session = session_with(Some(Arc::new(Fixed(Err(ConnectError::Storage(
        "permission denied".to_owned(),
    ))))));
    let text = formatted(&mut session, "anthropic", "sk-example");
    assert!(text.contains("permission denied"), "{text:?}");
}

/// No resolvable platform location at all is reported too, not just an I/O failure at a
/// location that was found.
#[test]
fn no_resolvable_storage_location_is_reported() {
    let mut session = session_with(Some(Arc::new(Fixed(Err(ConnectError::NoStorageLocation)))));
    let outcome = connect(&mut session, "anthropic", "sk-example");
    assert!(
        matches!(outcome, cmd::Outcome::Failed { .. }),
        "{outcome:?}"
    );
}
