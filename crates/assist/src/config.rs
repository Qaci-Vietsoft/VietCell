//! Whether the assistant may be used at all, and which provider answers when it is.
//!
//! Off in a fresh profile. Nothing in this crate makes a request unless [`Config::enabled`] is
//! `true` *and* a credential is present -- both, not either, so a provider configured once and
//! then turned off stays off, and turning the assistant on with no credential yet set still
//! makes no request.

/// Which provider's API the assistant speaks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Provider {
    /// The OpenAI-compatible chat-completions shape, which most hosted providers speak
    /// (OpenAI itself, and others that chose compatibility deliberately).
    #[default]
    OpenAiCompatible,
}

impl Provider {
    pub const fn label(self) -> &'static str {
        match self {
            Self::OpenAiCompatible => "OpenAI-compatible",
        }
    }
}

/// The assistant's configuration. Holds no credential -- that is [`crate::credential`]'s job,
/// kept separate so a saved workbook or a diagnostic report built from this struct alone can
/// never carry one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    enabled: bool,
    provider: Provider,
    /// The API base URL. A documented default per provider, overridable for a self-hosted or
    /// enterprise endpoint speaking the same shape.
    endpoint: String,
    model: String,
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
}
