//! The real [`FormulaDraftHook`]: bridges `vietcell_engine::assist_hook` (layer-neutral, no
//! dependency on `vietcell-assist`) to the real provider logic in `vietcell-assist`.
//!
//! This is the one place in the application the two crates meet -- see `crates/engine/src/
//! assist_hook.rs`'s doc comment for why neither of them may depend on the other directly.

use std::sync::{Arc, Mutex};

use vietcell_assist::consent::{Consent, DataCategory};
use vietcell_assist::{Config, HttpProvider};
use vietcell_engine::assist_hook::{
    AssistConnectHook, ConnectError, ConnectRequest, DraftError, DraftRequest, FormulaDraftHook,
};

/// Holds *where* the assistant's configuration lives, not a snapshot of it: loaded fresh from
/// disk on every call, the same freshness discipline the credential already gets (see the
/// method body below) and `HttpProvider`'s own doc comment states for itself. That is what lets
/// connecting the assistant mid-session (`AppAssistConnectHook`, writing to this same path) take
/// effect on the very next request, with no running state to invalidate or refresh.
#[derive(Debug)]
pub struct AppFormulaDraftHook {
    config_path: Option<std::path::PathBuf>,
    credential_path: Option<std::path::PathBuf>,
    consent: Arc<Mutex<Consent>>,
}

impl AppFormulaDraftHook {
    pub fn new(
        config_path: Option<std::path::PathBuf>,
        credential_path: Option<std::path::PathBuf>,
        consent: Arc<Mutex<Consent>>,
    ) -> Self {
        Self {
            config_path,
            credential_path,
            consent,
        }
    }
}

impl FormulaDraftHook for AppFormulaDraftHook {
    fn draft(&self, request: &DraftRequest) -> Result<String, DraftError> {
        let config = self
            .config_path
            .as_deref()
            .map(Config::load_from)
            .unwrap_or_default();
        if !config.enabled() {
            return Err(DraftError::Disabled);
        }
        let credential = self
            .credential_path
            .as_deref()
            .and_then(|path| vietcell_assist::credential::read(path).ok().flatten())
            .filter(|key| !key.trim().is_empty());
        let Some(api_key) = credential else {
            return Err(DraftError::Disabled);
        };
        // Defensive invariant, not the real gate: the disclosure dialog is a UI-level check
        // that runs before this command is ever invoked (see the Tab-trigger wiring in
        // `shell.rs`), so reaching here with consent still unconfirmed should not normally
        // happen. This must still never silently proceed if it does.
        let needs_disclosure = self
            .consent
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .needs_disclosure(DataCategory::Structure);
        if needs_disclosure {
            return Err(DraftError::Disabled);
        }
        let provider = HttpProvider::new(
            config.provider(),
            config.endpoint(),
            config.model(),
            api_key,
        );
        let context = vietcell_assist::DraftContext {
            description: &request.description,
            vietnamese: request.vietnamese,
            functions: &request.functions,
            names: &request.names,
        };
        vietcell_assist::draft::draft_with_sheet(&context, &request.sheet, &provider)
            .map_err(|e| DraftError::Provider(e.to_string()))
    }
}

/// Validates a pasted credential live, then stores it and enables the assistant -- the real work
/// behind `assist.connect`, and the one place in the application `vietcell-ui` performs that
/// validate-then-persist sequence (`crates/ui/src/assist/connect.rs`'s panel asks for it through
/// the command rather than calling `vietcell-assist` itself, so the interface and a headless
/// caller go through the exact same path).
#[derive(Debug)]
pub struct AppAssistConnectHook {
    config_path: Option<std::path::PathBuf>,
    credential_path: Option<std::path::PathBuf>,
}

impl AppAssistConnectHook {
    pub fn new(
        config_path: Option<std::path::PathBuf>,
        credential_path: Option<std::path::PathBuf>,
    ) -> Self {
        Self {
            config_path,
            credential_path,
        }
    }

    fn parse_provider(name: &str) -> Result<vietcell_assist::ProviderKind, ConnectError> {
        match name {
            "openai" => Ok(vietcell_assist::ProviderKind::OpenAiCompatible),
            "anthropic" => Ok(vietcell_assist::ProviderKind::Anthropic),
            other => Err(ConnectError::UnknownProvider(other.to_owned())),
        }
    }
}

impl AssistConnectHook for AppAssistConnectHook {
    fn connect(&self, request: &ConnectRequest) -> Result<(), ConnectError> {
        let provider = Self::parse_provider(&request.provider)?;
        let credential_path = self
            .credential_path
            .as_deref()
            .ok_or(ConnectError::NoStorageLocation)?;
        let config_path = self
            .config_path
            .as_deref()
            .ok_or(ConnectError::NoStorageLocation)?;

        let http_provider = HttpProvider::new(
            provider,
            provider.default_endpoint(),
            provider.default_model(),
            request.api_key.clone(),
        );
        vietcell_assist::validate::validate(&http_provider)
            .map_err(|e| ConnectError::Invalid(e.to_string()))?;

        vietcell_assist::credential::store(credential_path, &request.api_key)
            .map_err(|e| ConnectError::Storage(e.to_string()))?;

        let mut config = Config::load_from(config_path);
        config.set_provider(provider);
        config.set_enabled(true);
        config
            .save_to(config_path)
            .map_err(|e| ConnectError::Storage(e.to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "vietcell-ui-hook-test-{name}-{}",
            std::process::id()
        ))
    }

    fn enabled_config_at(path: &std::path::Path) {
        let mut config = Config::default();
        config.set_enabled(true);
        config.save_to(path).unwrap();
    }

    /// With the assistant off, the hook refuses before touching the credential or the network.
    #[test]
    fn a_disabled_config_refuses_without_looking_at_credential_or_consent() {
        let hook = AppFormulaDraftHook::new(None, None, Arc::default());
        let request = DraftRequest {
            description: "tổng A1 và A2".to_owned(),
            vietnamese: true,
            functions: Vec::new(),
            names: Vec::new(),
            sheet: String::new(),
        };
        assert_eq!(hook.draft(&request), Err(DraftError::Disabled));
    }

    /// Enabled but with no credential path configured (so none can ever be read) still refuses.
    #[test]
    fn enabled_with_no_credential_still_refuses() {
        let config_path = scratch("enabled-no-credential");
        enabled_config_at(&config_path);
        let hook = AppFormulaDraftHook::new(Some(config_path.clone()), None, Arc::default());
        let request = DraftRequest {
            description: "x".to_owned(),
            vietnamese: false,
            functions: Vec::new(),
            names: Vec::new(),
            sheet: String::new(),
        };
        assert_eq!(hook.draft(&request), Err(DraftError::Disabled));
        let _ = std::fs::remove_file(&config_path);
    }

    /// Enabled, with a credential, but consent for `Structure` not yet confirmed: still
    /// refused, as the defensive invariant the doc comment describes.
    #[test]
    fn unconfirmed_consent_refuses_even_when_otherwise_ready() {
        let config_path = scratch("unconfirmed-consent-config");
        enabled_config_at(&config_path);
        let credential_path = scratch("unconfirmed-consent-credential");
        vietcell_assist::credential::store(&credential_path, "sk-example").unwrap();
        let hook = AppFormulaDraftHook::new(
            Some(config_path.clone()),
            Some(credential_path.clone()),
            Arc::default(),
        );
        let request = DraftRequest {
            description: "x".to_owned(),
            vietnamese: false,
            functions: Vec::new(),
            names: Vec::new(),
            sheet: String::new(),
        };
        assert_eq!(hook.draft(&request), Err(DraftError::Disabled));
        let _ = vietcell_assist::credential::clear(&credential_path);
        let _ = std::fs::remove_file(&config_path);
    }

    /// Once connected (config enabled, credential stored) and consent confirmed, the hook
    /// reaches far enough to ask the provider -- proven by a request that fails for a network
    /// reason rather than `Disabled`, since nothing here can reach a real network in a test.
    #[test]
    fn a_connected_and_consented_hook_reaches_the_provider() {
        let config_path = scratch("reaches-provider-config");
        enabled_config_at(&config_path);
        let credential_path = scratch("reaches-provider-credential");
        vietcell_assist::credential::store(&credential_path, "sk-example").unwrap();
        let consent = Arc::new(Mutex::new(Consent::default()));
        consent.lock().unwrap().confirm(DataCategory::Structure);
        let hook = AppFormulaDraftHook::new(
            Some(config_path.clone()),
            Some(credential_path.clone()),
            consent,
        );
        let request = DraftRequest {
            description: "x".to_owned(),
            vietnamese: false,
            functions: Vec::new(),
            names: Vec::new(),
            sheet: String::new(),
        };
        match hook.draft(&request) {
            Err(DraftError::Provider(_)) => {}
            other => unreachable!("expected a provider-reachability error, got {other:?}"),
        }
        let _ = vietcell_assist::credential::clear(&credential_path);
        let _ = std::fs::remove_file(&config_path);
    }

    #[test]
    fn connect_hook_rejects_an_unknown_provider_before_touching_any_file() {
        let config_path = scratch("connect-unknown-provider-config");
        let credential_path = scratch("connect-unknown-provider-credential");
        let _ = std::fs::remove_file(&config_path);
        let _ = std::fs::remove_file(&credential_path);
        let hook =
            AppAssistConnectHook::new(Some(config_path.clone()), Some(credential_path.clone()));
        let request = ConnectRequest {
            provider: "mistral".to_owned(),
            api_key: "sk-example".to_owned(),
        };
        assert_eq!(
            hook.connect(&request),
            Err(ConnectError::UnknownProvider("mistral".to_owned()))
        );
        assert!(!config_path.exists());
        assert!(!credential_path.exists());
    }

    #[test]
    fn connect_hook_reports_storage_when_no_paths_are_resolvable() {
        let hook = AppAssistConnectHook::new(None, None);
        let request = ConnectRequest {
            provider: "anthropic".to_owned(),
            api_key: "sk-example".to_owned(),
        };
        assert_eq!(hook.connect(&request), Err(ConnectError::NoStorageLocation));
    }
}
