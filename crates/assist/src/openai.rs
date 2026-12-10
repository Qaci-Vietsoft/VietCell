//! An OpenAI-compatible chat-completions provider, over a blocking `ureq` request.
//!
//! Request and response shapes are pure functions, separate from the one line that actually
//! calls the network, so what can be tested without a real provider is tested without one: the
//! request this builds, and how a response or an error maps to [`crate::provider::Error`].

use crate::provider::{Error, Provider};

#[derive(Debug)]
pub struct OpenAiCompatible {
    endpoint: String,
    api_key: String,
    model: String,
}

impl OpenAiCompatible {
    pub fn new(
        endpoint: impl Into<String>,
        api_key: impl Into<String>,
        model: impl Into<String>,
    ) -> Self {
        Self {
            endpoint: endpoint.into(),
            api_key: api_key.into(),
            model: model.into(),
        }
    }
}

/// The request body, as this provider's own API expects it. A free function so a test can
/// inspect it without a network stack.
fn request_body(model: &str, system: &str, user: &str) -> serde_json::Value {
    serde_json::json!({
        "model": model,
        "temperature": 0.0,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user },
        ],
    })
}

/// Pull the answer text out of a chat-completion response, or report what shape it was missing.
fn extract_text(response: &serde_json::Value) -> Result<String, Error> {
    response
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_str())
        .map(str::to_owned)
        .ok_or_else(|| Error::Malformed(response.to_string()))
}

impl Provider for OpenAiCompatible {
    fn complete(&self, system: &str, user: &str) -> Result<String, Error> {
        let body = request_body(&self.model, system, user);
        let response = ureq::post(&self.endpoint)
            .set("Authorization", &format!("Bearer {}", self.api_key))
            .set("Content-Type", "application/json")
            .send_json(body)
            .map_err(|e| Error::Request(e.to_string()))?;
        let json: serde_json::Value = response
            .into_json()
            .map_err(|e| Error::Malformed(e.to_string()))?;
        extract_text(&json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Task 2.4's shape half: the request carries exactly the model and the two messages, and
    /// nothing else that would widen what a provider sees.
    #[test]
    fn the_request_body_carries_the_model_and_both_messages() {
        let body = request_body("gpt-4o-mini", "system text", "user text");
        assert_eq!(body["model"], "gpt-4o-mini");
        assert_eq!(body["messages"][0]["role"], "system");
        assert_eq!(body["messages"][0]["content"], "system text");
        assert_eq!(body["messages"][1]["role"], "user");
        assert_eq!(body["messages"][1]["content"], "user text");
    }

    #[test]
    fn extracting_text_from_a_well_shaped_response_succeeds() {
        let response = serde_json::json!({
            "choices": [{ "message": { "content": "=SUM(A1:A2)" } }],
        });
        assert_eq!(
            extract_text(&response).expect("shape matches"),
            "=SUM(A1:A2)"
        );
    }

    /// Task 2.9's clause: a malformed response fails without a panic and names what it could
    /// not find, rather than indexing into a shape that was not there.
    #[test]
    fn extracting_text_from_a_response_missing_the_shape_is_reported_not_panicked() {
        for malformed in [
            serde_json::json!({}),
            serde_json::json!({ "choices": [] }),
            serde_json::json!({ "choices": [{ "message": {} }] }),
            serde_json::json!({ "error": "rate limited" }),
        ] {
            assert!(
                matches!(extract_text(&malformed), Err(Error::Malformed(_))),
                "{malformed:?}",
            );
        }
    }
}
