//! The seam between the engine and the assistant, without a dependency either way.
//!
//! `vietcell-engine` and `vietcell-assist` are declared at the same layer (`layers.toml`
//! groups them as "the session... and assistance over them"), so neither may depend on the
//! other -- a same-layer edge fails `cargo xtask layers` whichever direction it runs. The
//! command that drafts a formula still needs to reach the assistant's network-calling logic
//! somehow, and this is the somehow: a plain trait of plain data, owned by the engine, with no
//! type from `vietcell-assist` anywhere in it. The layer above both (`vietcell-cli`,
//! `vietcell-ui`) constructs the concrete assistant and hands it to [`crate::session::Session`]
//! as a trait object; the engine never names the crate that implements it.

use std::fmt;

/// What a formula-drafting request carries. Plain strings and pairs, not engine types, so this
/// module stays something `vietcell-assist` could implement against without depending on the
/// engine either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftRequest {
    /// What the person typed, in their own words.
    pub description: String,
    /// Whether the draft should read back in the vi-VN dialect (semicolons, comma decimals).
    pub vietnamese: bool,
    /// The function catalogue: name and signature, so the model is not drafting against
    /// functions it has only seen in training data of uncertain vintage.
    pub functions: Vec<(String, String)>,
    /// Defined names in the open workbook, so a description naming one can use it.
    pub names: Vec<String>,
    /// The sheet's layout in words: the target cell, the header row's column titles and the
    /// rows the data fills. Structure only -- never a data cell's value.
    pub sheet: String,
}

/// Why a draft could not be produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DraftError {
    /// The assistant is off, or no provider is configured.
    Disabled,
    /// The provider could not be reached, returned an error, or the credential was rejected.
    /// Carries the provider's own words; this module does not interpret them.
    Provider(String),
}

impl fmt::Display for DraftError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disabled => f.write_str("the AI assistant is not configured"),
            Self::Provider(reason) => write!(f, "the AI provider reported: {reason}"),
        }
    }
}

impl std::error::Error for DraftError {}

/// Drafts a formula from a natural-language description. The implementation is free to call a
/// network provider; this trait carries no opinion about that, which is the point of it living
/// here rather than in `vietcell-assist`.
pub trait FormulaDraftHook: fmt::Debug + Send + Sync {
    /// The model's raw answer -- unparsed, unvalidated. The caller (an engine command) is the
    /// one that checks it against the function registry before anyone sees it, per
    /// `ai-assistant`'s rule that a draft is parsed and checked before the user ever sees it.
    fn draft(&self, request: &DraftRequest) -> Result<String, DraftError>;
}

/// What a connect-the-assistant request carries: which provider and the credential to validate
/// and store for it. Plain strings, for the same reason [`DraftRequest`] is: nothing here names
/// a `vietcell-assist` type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectRequest {
    /// The provider's identifier as `vietcell-assist` parses it (e.g. `"openai"`,
    /// `"anthropic"`). An unrecognised value is the implementation's to reject.
    pub provider: String,
    pub api_key: String,
}

/// Why connecting the assistant failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectError {
    /// `provider` named something the implementation does not recognise.
    UnknownProvider(String),
    /// The key was rejected, or the provider could not be reached, while proving it live.
    Invalid(String),
    /// A platform location was resolved but could not be written to -- carries the raw I/O
    /// reason, not translated, same reasoning [`DraftError::Provider`] gives for its own.
    Storage(String),
    /// No platform location could be resolved at all (no config/credential directory found on
    /// this machine), so there is nowhere for a credential or configuration to be written. A
    /// fixed condition with fixed, translatable text -- unlike [`Self::Storage`], there is no
    /// raw I/O reason to carry.
    NoStorageLocation,
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownProvider(name) => write!(f, "unknown AI provider: {name}"),
            Self::Invalid(reason) => write!(f, "the provider rejected the key: {reason}"),
            Self::Storage(reason) => write!(f, "could not be saved: {reason}"),
            Self::NoStorageLocation => {
                write!(
                    f,
                    "no place to store configuration was found on this machine"
                )
            }
        }
    }
}

impl std::error::Error for ConnectError {}

/// Validates a pasted credential live, then stores it and enables the assistant. The
/// implementation is free to call a network provider to prove the key live before storing
/// anything; this trait carries no opinion about that, same as [`FormulaDraftHook`] above.
pub trait AssistConnectHook: fmt::Debug + Send + Sync {
    /// # Errors
    /// See [`ConnectError`]'s variants. A failed validation must leave no credential stored and
    /// the assistant not enabled.
    fn connect(&self, request: &ConnectRequest) -> Result<(), ConnectError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Fixed(&'static str);
    impl FormulaDraftHook for Fixed {
        fn draft(&self, _request: &DraftRequest) -> Result<String, DraftError> {
            Ok(self.0.to_owned())
        }
    }

    /// The trait is usable as a trait object, which is the whole point: `Session` holds
    /// `Option<Arc<dyn FormulaDraftHook>>`, not a generic parameter that would have to name
    /// the concrete type.
    #[test]
    fn the_hook_is_usable_as_a_trait_object() {
        let hook: std::sync::Arc<dyn FormulaDraftHook> = std::sync::Arc::new(Fixed("=SUM(A1:A2)"));
        let request = DraftRequest {
            description: "tổng A1 và A2".to_owned(),
            vietnamese: true,
            functions: Vec::new(),
            names: Vec::new(),
            sheet: String::new(),
        };
        assert_eq!(hook.draft(&request), Ok("=SUM(A1:A2)".to_owned()));
    }

    #[test]
    fn a_disabled_hook_names_itself_rather_than_a_provider_reason() {
        assert_eq!(
            DraftError::Disabled.to_string(),
            "the AI assistant is not configured",
        );
        assert!(
            DraftError::Provider("quota exceeded".to_owned())
                .to_string()
                .contains("quota exceeded"),
        );
    }

    #[derive(Debug)]
    struct FixedConnect(Result<(), ConnectError>);
    impl AssistConnectHook for FixedConnect {
        fn connect(&self, _request: &ConnectRequest) -> Result<(), ConnectError> {
            self.0.clone()
        }
    }

    /// Usable as a trait object, same reason as [`FormulaDraftHook`] above: `Session` holds
    /// `Option<Arc<dyn AssistConnectHook>>`, never a generic that would name the concrete type.
    #[test]
    fn the_connect_hook_is_usable_as_a_trait_object() {
        let hook: std::sync::Arc<dyn AssistConnectHook> = std::sync::Arc::new(FixedConnect(Ok(())));
        let request = ConnectRequest {
            provider: "anthropic".to_owned(),
            api_key: "sk-example".to_owned(),
        };
        assert_eq!(hook.connect(&request), Ok(()));
    }

    #[test]
    fn each_connect_error_names_its_own_reason() {
        assert!(
            ConnectError::UnknownProvider("mistral".to_owned())
                .to_string()
                .contains("mistral")
        );
        assert!(
            ConnectError::Invalid("invalid api key".to_owned())
                .to_string()
                .contains("invalid api key")
        );
        assert!(
            ConnectError::Storage("permission denied".to_owned())
                .to_string()
                .contains("permission denied")
        );
        assert!(
            !ConnectError::NoStorageLocation.to_string().is_empty(),
            "a fixed condition still has to say something",
        );
    }
}
