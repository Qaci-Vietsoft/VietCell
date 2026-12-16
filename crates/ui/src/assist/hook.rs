//! The real [`FormulaDraftHook`]: bridges `vietcell_engine::assist_hook` (layer-neutral, no
//! dependency on `vietcell-assist`) to the real provider logic in `vietcell-assist`.
//!
//! This is the one place in the application the two crates meet -- see `crates/engine/src/
//! assist_hook.rs`'s doc comment for why neither of them may depend on the other directly.

use std::sync::{Arc, Mutex};

use vietcell_assist::consent::{Consent, DataCategory};
use vietcell_assist::{Config, HttpProvider};
use vietcell_engine::assist_hook::{DraftError, DraftRequest, FormulaDraftHook};

/// Holds the assistant's configuration (read once, at session start -- `vietcell-ui`'s own
/// settings surface is what changes it, which it does by replacing the file this was loaded
/// from and, in a later pass, the running config along with it); fetches the credential fresh
/// from the platform fallback on every call rather than caching it, so a credential rotated or
/// cleared mid-session is picked up the next request -- the same discipline `HttpProvider`'s own
/// doc comment states for itself.
#[derive(Debug)]
pub struct AppFormulaDraftHook {
    config: Config,
    credential_path: Option<std::path::PathBuf>,
    consent: Arc<Mutex<Consent>>,
}

impl AppFormulaDraftHook {
    pub fn new(
        config: Config,
        credential_path: Option<std::path::PathBuf>,
        consent: Arc<Mutex<Consent>>,
    ) -> Self {
        Self {
            config,
            credential_path,
            consent,
        }
    }
}

impl FormulaDraftHook for AppFormulaDraftHook {
    fn draft(&self, request: &DraftRequest) -> Result<String, DraftError> {
        if !self.config.enabled() {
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
            self.config.provider(),
            self.config.endpoint(),
            self.config.model(),
            api_key,
        );
        let context = vietcell_assist::DraftContext {
            description: &request.description,
            vietnamese: request.vietnamese,
            functions: &request.functions,
            names: &request.names,
        };
        vietcell_assist::draft::draft(&context, &provider)
            .map_err(|e| DraftError::Provider(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With the assistant off, the hook refuses before touching the credential or the network.
    #[test]
    fn a_disabled_config_refuses_without_looking_at_credential_or_consent() {
        let hook = AppFormulaDraftHook::new(Config::default(), None, Arc::default());
        let request = DraftRequest {
            description: "tổng A1 và A2".to_owned(),
            vietnamese: true,
            functions: Vec::new(),
            names: Vec::new(),
        };
        assert_eq!(hook.draft(&request), Err(DraftError::Disabled));
    }

    /// Enabled but with no credential path configured (so none can ever be read) still refuses.
    #[test]
    fn enabled_with_no_credential_still_refuses() {
        let mut config = Config::default();
        config.set_enabled(true);
        let hook = AppFormulaDraftHook::new(config, None, Arc::default());
        let request = DraftRequest {
            description: "x".to_owned(),
            vietnamese: false,
            functions: Vec::new(),
            names: Vec::new(),
        };
        assert_eq!(hook.draft(&request), Err(DraftError::Disabled));
    }

    /// Enabled, with a credential, but consent for `Structure` not yet confirmed: still
    /// refused, as the defensive invariant the doc comment describes.
    #[test]
    fn unconfirmed_consent_refuses_even_when_otherwise_ready() {
        let mut config = Config::default();
        config.set_enabled(true);
        let path = std::env::temp_dir().join(format!(
            "vietcell-ui-hook-test-{}",
            std::process::id()
        ));
        vietcell_assist::credential::store(&path, "sk-example").unwrap();
        let hook = AppFormulaDraftHook::new(config, Some(path.clone()), Arc::default());
        let request = DraftRequest {
            description: "x".to_owned(),
            vietnamese: false,
            functions: Vec::new(),
            names: Vec::new(),
        };
        assert_eq!(hook.draft(&request), Err(DraftError::Disabled));
        let _ = vietcell_assist::credential::clear(&path);
    }
}
