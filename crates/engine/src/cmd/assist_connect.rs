//! `assist.connect`: validate a pasted AI provider credential live, then store it and enable
//! the assistant.
//!
//! The actual validating, storing and enabling happens behind `AssistConnectHook` -- the engine
//! cannot call `vietcell-assist` directly (`crates/engine/src/assist_hook.rs`'s doc comment
//! explains why both sit at the same layer). This command exists so connecting is a real,
//! registered, headless-reachable capability -- an agent or the command line can paste a key
//! exactly the way the interface's connect panel does -- rather than a UI-only side effect that
//! `cargo xtask reachability` could never demonstrate outside the interface.

use super::*;
use crate::assist_hook::{ConnectError, ConnectRequest};
use vietcell_i18n::t;

const PARAMS: &[ParamSpec] = &[
    ParamSpec::choice(
        "provider",
        t!("AI provider"),
        &["openai", "anthropic"],
        None,
    ),
    ParamSpec::required("apiKey", ParamKind::Text, t!("API key")),
];

fn always(_state: State) -> Enabled {
    Enabled::Yes
}

fn connect(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let provider = match p.choice("provider") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let api_key = match p.text("apiKey") {
        Ok(v) => v.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    if api_key.is_empty() {
        return Outcome::failed(t!("Paste an API key before connecting."));
    }
    let Some(hook) = w.assist_connect_hook().cloned() else {
        return Outcome::Unsupported {
            what: t!("The AI assistant is not configured"),
        };
    };
    let request = ConnectRequest { provider, api_key };
    match hook.connect(&request) {
        Ok(()) => Outcome::Done,
        Err(ConnectError::UnknownProvider(name)) => Outcome::failed_with(
            t!("{provider} is not a supported AI provider"),
            [("provider", name)],
        ),
        Err(ConnectError::Invalid(reason)) => Outcome::failed_with(
            t!("Connection failed: {reason}"),
            [("reason", reason)],
        ),
        Err(ConnectError::Storage(reason)) => Outcome::failed_with(
            t!("The credential could not be stored: {reason}"),
            [("reason", reason)],
        ),
        Err(ConnectError::NoStorageLocation) => {
            Outcome::failed(t!("No place to store configuration was found on this machine."))
        }
    }
}

/// Add `assist.connect` to a registry.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    registry.register(CommandSpec {
        id: CommandId::new("assist.connect").map_err(|e| RegistryError::InvalidAlias {
            reason: e.to_string(),
        })?,
        label: t!("Connect the AI assistant"),
        description: t!("Connect the AI assistant"),
        menu: None,
        shortcut: None,
        params: PARAMS,
        enabled: always,
        // Nothing in the open workbook changes: the credential and the enabled flag live
        // outside any document, in the platform configuration, same reasoning `data.setLocale`
        // gives for being `ViewOnly`.
        undo: Undo::ViewOnly,
        recording: Recording::Recordable,
        run: connect,
    })?;
    Ok(())
}

// Exercised end to end in `crates/engine/tests/assist_connect.rs`, through `Session::execute`
// with a fixture `AssistConnectHook`, the same discipline `assist_formula.rs`'s own trailing
// comment describes for its sibling command.
