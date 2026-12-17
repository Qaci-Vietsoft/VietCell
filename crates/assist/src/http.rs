//! The one real [`Provider`]: sends the shape [`crate::openai`] or [`crate::anthropic`] builds
//! over an actual HTTP connection, through `ureq` -- the networking dependency `layers.toml`
//! reserves for this crate alone.

use crate::config::Provider as ProviderKind;
use crate::provider::{Error, Provider};

/// An HTTP-backed provider: an endpoint, a model, and an API key, speaking whichever shape
/// `kind` names. Built fresh per request by the caller (never held across a config or
/// credential change), so there is nothing here that could answer with a stale key.
#[derive(Clone)]
pub struct HttpProvider {
    kind: ProviderKind,
    endpoint: String,
    model: String,
    api_key: String,
    timeout: std::time::Duration,
}

// Hand-written so a credential never reaches a derived `Debug` -- not even behind a `Mutex` or
// an error log that formats this struct by accident.
impl std::fmt::Debug for HttpProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpProvider")
            .field("kind", &self.kind)
            .field("endpoint", &self.endpoint)
            .field("model", &self.model)
            .field("api_key", &"<redacted>")
            .field("timeout", &self.timeout)
            .finish()
    }
}

impl HttpProvider {
    /// How long one whole request may take -- connecting, sending, and reading the answer --
    /// before it fails as a request error. Without a bound, a provider that accepts the
    /// connection and never answers would leave the assistant "thinking" forever, which the
    /// offline-and-failed-states requirement rules out.
    pub const DEFAULT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

    /// How long connecting alone may take; an unreachable host should fail well before the
    /// whole-request bound.
    pub const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

    pub fn new(
        kind: ProviderKind,
        endpoint: impl Into<String>,
        model: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            endpoint: endpoint.into(),
            model: model.into(),
            api_key: api_key.into(),
            timeout: Self::DEFAULT_TIMEOUT,
        }
    }

    /// The same provider with a different whole-request bound.
    #[must_use]
    pub fn with_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// The whole-request bound this provider uses.
    pub fn timeout(&self) -> std::time::Duration {
        self.timeout
    }

    fn agent(&self) -> ureq::Agent {
        ureq::AgentBuilder::new()
            .timeout_connect(Self::CONNECT_TIMEOUT.min(self.timeout))
            .timeout(self.timeout)
            .build()
    }
}

impl Provider for HttpProvider {
    fn complete(&self, system: &str, user: &str) -> Result<String, Error> {
        let agent = self.agent();
        let (request, response) = match self.kind {
            ProviderKind::OpenAiCompatible => {
                let body = crate::openai::request_body(&self.model, system, user);
                let response = agent
                    .post(&self.endpoint)
                    .set("Authorization", &format!("Bearer {}", self.api_key))
                    .send_json(body)
                    .map_err(|e| Error::Request(e.to_string()))?;
                let parsed: serde_json::Value = response
                    .into_json()
                    .map_err(|e| Error::Malformed(e.to_string()))?;
                (self.kind, parsed)
            }
            ProviderKind::Anthropic => {
                let body = crate::anthropic::request_body(
                    &self.model,
                    system,
                    user,
                    crate::anthropic::DEFAULT_MAX_TOKENS,
                );
                let response = agent
                    .post(&self.endpoint)
                    .set("x-api-key", &self.api_key)
                    .set("anthropic-version", "2023-06-01")
                    .send_json(body)
                    .map_err(|e| Error::Request(e.to_string()))?;
                let parsed: serde_json::Value = response
                    .into_json()
                    .map_err(|e| Error::Malformed(e.to_string()))?;
                (self.kind, parsed)
            }
        };
        match request {
            ProviderKind::OpenAiCompatible => crate::openai::extract_text(&response),
            ProviderKind::Anthropic => crate::anthropic::extract_text(&response),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A credential must never show up if this type is ever formatted with `{:?}` -- in a log
    /// line reached by accident, a panic message, anything.
    #[test]
    fn debug_formatting_never_shows_the_api_key() {
        let provider = HttpProvider::new(
            ProviderKind::OpenAiCompatible,
            "https://api.openai.com/v1/chat/completions",
            "gpt-4o-mini",
            "sk-super-secret-not-a-real-key",
        );
        let text = format!("{provider:?}");
        assert!(!text.contains("sk-super-secret-not-a-real-key"), "{text}");
        assert!(text.contains("redacted"), "{text}");
    }
}
