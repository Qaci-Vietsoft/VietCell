//! Whether the assistant may be used at all, and which provider answers when it is.
//!
//! Off in a fresh profile. Nothing in this crate makes a request unless [`Config::enabled`] is
//! `true` *and* a credential is present -- both, not either, so a provider configured once and
//! then turned off stays off, and turning the assistant on with no credential yet set still
//! makes no request.

/// Which provider's API the assistant speaks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Provider {
    /// The OpenAI-compatible chat-completions shape, which most hosted providers speak
    /// (OpenAI itself, and others that chose compatibility deliberately).
    #[default]
    OpenAiCompatible,
    /// Anthropic's Messages API (Claude).
    Anthropic,
}

impl Provider {
    pub const fn label(self) -> &'static str {
        match self {
            Self::OpenAiCompatible => "OpenAI-compatible",
            Self::Anthropic => "Anthropic (Claude)",
        }
    }

    /// The documented default endpoint for this provider, used when switching to it for the
    /// first time -- never applied over an endpoint the person already set.
    pub const fn default_endpoint(self) -> &'static str {
        match self {
            Self::OpenAiCompatible => "https://api.openai.com/v1/chat/completions",
            Self::Anthropic => "https://api.anthropic.com/v1/messages",
        }
    }

    /// The documented default model for this provider.
    pub const fn default_model(self) -> &'static str {
        match self {
            Self::OpenAiCompatible => "gpt-4o-mini",
            Self::Anthropic => "claude-3-5-haiku-20241022",
        }
    }
}

/// The assistant's configuration. Holds no credential -- that is [`crate::credential`]'s job,
/// kept separate so a saved workbook or a diagnostic report built from this struct alone can
/// never carry one.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Config {
    enabled: bool,
    provider: Provider,
    /// The API base URL. A documented default per provider, overridable for a self-hosted or
    /// enterprise endpoint speaking the same shape.
    endpoint: String,
    model: String,
    /// Whether the formula bar's description field asks for a draft by itself once the person
    /// stops typing (after the session's consent is given), rather than only on Enter.
    #[serde(default = "default_auto_suggest")]
    auto_suggest: bool,
}

const fn default_auto_suggest() -> bool {
    true
}

impl Default for Config {
    /// Off, OpenAI-compatible, the documented default endpoint and model -- a person who turns
    /// the assistant on without changing anything gets a config that still has to clear the
    /// credential check before it can send a request.
    fn default() -> Self {
        Self {
            enabled: false,
            provider: Provider::OpenAiCompatible,
            endpoint: "https://api.openai.com/v1/chat/completions".to_owned(),
            model: "gpt-4o-mini".to_owned(),
            auto_suggest: true,
        }
    }
}

impl Config {
    pub fn enabled(&self) -> bool {
        self.enabled
    }
    pub fn provider(&self) -> Provider {
        self.provider
    }
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }
    pub fn model(&self) -> &str {
        &self.model
    }
    pub fn auto_suggest(&self) -> bool {
        self.auto_suggest
    }
    pub fn set_auto_suggest(&mut self, on: bool) {
        self.auto_suggest = on;
    }

    /// Turn the assistant on or off. Takes effect immediately; it is read fresh before every
    /// request, never cached past the moment of use.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
    pub fn set_provider(&mut self, provider: Provider) {
        self.provider = provider;
    }
    /// # Errors
    /// An empty endpoint is refused: a cleared endpoint would silently fall through to no
    /// request looking like a configuration rather than like one.
    pub fn set_endpoint(&mut self, endpoint: impl Into<String>) -> Result<(), &'static str> {
        let endpoint = endpoint.into();
        if endpoint.trim().is_empty() {
            return Err("an endpoint cannot be empty");
        }
        self.endpoint = endpoint;
        Ok(())
    }
    pub fn set_model(&mut self, model: impl Into<String>) -> Result<(), &'static str> {
        let model = model.into();
        if model.trim().is_empty() {
            return Err("a model name cannot be empty");
        }
        self.model = model;
        Ok(())
    }

    /// The documented fallback location for the non-secret config: `<config
    /// dir>/VietCell/assist-config.json`, beside [`crate::credential::fallback_path`] but never
    /// the same file, since this one has no reason to stay out of a diagnostic report the way a
    /// credential does.
    pub fn fallback_path() -> Option<std::path::PathBuf> {
        let base = crate::credential::config_dir()?;
        Some(base.join("VietCell").join("assist-config.json"))
    }

    /// Read a config from `path`, or the default if nothing has been stored there yet, or the
    /// default if what is there cannot be read -- a corrupt config file must never stop the
    /// application from starting.
    pub fn load_from(path: &std::path::Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// # Errors
    /// An I/O failure writing the file. The config carries no credential, so there is nothing
    /// here that needs the credential file's stricter handling.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_owned());
        std::fs::write(path, json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Task 2.1's clause: off in a fresh profile.
    #[test]
    fn a_fresh_config_is_disabled() {
        assert!(!Config::default().enabled());
    }

    #[test]
    fn enabling_and_disabling_takes_effect_immediately() {
        let mut config = Config::default();
        config.set_enabled(true);
        assert!(config.enabled());
        config.set_enabled(false);
        assert!(!config.enabled());
    }

    #[test]
    fn an_empty_endpoint_or_model_is_refused_rather_than_silently_cleared() {
        let mut config = Config::default();
        let endpoint_before = config.endpoint().to_owned();
        assert!(config.set_endpoint("  ").is_err());
        assert_eq!(
            config.endpoint(),
            endpoint_before,
            "the old value must stand"
        );

        let model_before = config.model().to_owned();
        assert!(config.set_model("").is_err());
        assert_eq!(config.model(), model_before);
    }

    #[test]
    fn a_real_endpoint_and_model_are_accepted() {
        let mut config = Config::default();
        config
            .set_endpoint("https://internal.example/v1/chat/completions")
            .expect("a real endpoint is accepted");
        assert_eq!(
            config.endpoint(),
            "https://internal.example/v1/chat/completions"
        );
        config
            .set_model("gpt-4o")
            .expect("a real model is accepted");
        assert_eq!(config.model(), "gpt-4o");
    }

    fn scratch_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "vietcell-assist-config-test-{name}-{}.json",
            std::process::id()
        ))
    }

    #[test]
    fn a_config_round_trips_through_save_and_load() {
        let path = scratch_path("roundtrip");
        let _ = std::fs::remove_file(&path);

        let mut config = Config::default();
        config.set_enabled(true);
        config.set_provider(Provider::Anthropic);
        config.set_model("claude-3-5-haiku-20241022").unwrap();
        config.save_to(&path).expect("save succeeds");

        let loaded = Config::load_from(&path);
        assert_eq!(loaded, config);

        let _ = std::fs::remove_file(&path);
    }

    /// A fresh profile, and a profile whose file is missing or corrupt, both load as the
    /// default -- disabled -- rather than failing to start.
    #[test]
    fn loading_an_absent_or_corrupt_file_falls_back_to_the_default() {
        let absent = scratch_path("absent");
        let _ = std::fs::remove_file(&absent);
        assert_eq!(Config::load_from(&absent), Config::default());

        let corrupt = scratch_path("corrupt");
        std::fs::write(&corrupt, "not json").unwrap();
        assert_eq!(Config::load_from(&corrupt), Config::default());
        let _ = std::fs::remove_file(&corrupt);
    }

    #[test]
    fn the_config_fallback_path_is_named_for_vietcell_and_distinct_from_the_credential_file() {
        let Some(path) = Config::fallback_path() else {
            return;
        };
        assert!(path.to_string_lossy().contains("VietCell"));
        assert_ne!(
            path.file_name(),
            crate::credential::fallback_path()
                .as_ref()
                .and_then(|p| p.file_name()),
        );
    }

    #[test]
    fn switching_provider_exposes_that_providers_documented_defaults() {
        assert_eq!(
            Provider::Anthropic.default_endpoint(),
            "https://api.anthropic.com/v1/messages"
        );
        assert_ne!(
            Provider::OpenAiCompatible.default_model(),
            Provider::Anthropic.default_model()
        );
    }
}
