//! The OpenAI-compatible chat-completions shape: what to send, and how to read the answer.
//!
//! The two halves that need no network live here and are tested here. The transport that would
//! carry them does **not** exist yet, and deliberately: an HTTP client with TLS pulls
//! `webpki-roots`, whose `CDLA-Permissive-2.0` is on neither list in `licences.toml`, and that
//! file's rule is to leave such a dependency out rather than quietly widen the policy. So there
//! is no [`crate::provider::Provider`] implementation in this module -- nothing here can be
//! mistaken for a working provider -- and wiring these two functions to a client is the whole
//! of the change that follows once the licence question is settled.

use crate::provider::Error;

/// The request body this provider's API expects.
pub fn request_body(model: &str, system: &str, user: &str) -> serde_json::Value {
    serde_json::json!({
        "model": model,
        "temperature": 0.0,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user },
        ],
    })
}

/// Pull the answer text out of a chat-completion response, or report what shape was missing.
///
/// # Errors
/// [`Error::Malformed`] when the response is not a chat completion carrying one message.
pub fn extract_text(response: &serde_json::Value) -> Result<String, Error> {
    response
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str())
        .map(str::to_owned)
        .ok_or_else(|| Error::Malformed(response.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The payload shape: the model and the two messages, and nothing else that would widen
    /// what a provider sees.
    #[test]
    fn the_request_body_carries_the_model_and_both_messages() {
        let body = request_body("gpt-4o-mini", "system text", "user text");
        assert_eq!(body["model"], "gpt-4o-mini");
        assert_eq!(body["messages"][0]["role"], "system");
        assert_eq!(body["messages"][0]["content"], "system text");
        assert_eq!(body["messages"][1]["role"], "user");
        assert_eq!(body["messages"][1]["content"], "user text");
        assert_eq!(
            body.as_object().map(|o| o.len()),
            Some(3),
            "model, temperature and messages: a fourth field would be something a provider \
             sees that nothing asked to send",
        );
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

    /// A malformed response fails without a panic and names what it could not find, rather than
    /// indexing into a shape that was not there.
    #[test]
    fn extracting_text_from_a_response_missing_the_shape_is_reported_not_panicked() {
        for malformed in [
            serde_json::json!({}),
            serde_json::json!({ "choices": [] }),
            serde_json::json!({ "choices": [{ "message": {} }] }),
            serde_json::json!({ "error": "rate limited" }),
            serde_json::json!({ "choices": [{ "message": { "content": 7 } }] }),
        ] {
            assert!(
                matches!(extract_text(&malformed), Err(Error::Malformed(_))),
                "{malformed:?}",
            );
        }
    }
}
