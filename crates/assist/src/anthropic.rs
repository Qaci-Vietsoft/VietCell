//! Anthropic's Messages API shape: what to send, and how to read the answer.
//!
//! Pure functions, tested without a network, the same discipline as [`crate::openai`]. The two
//! shapes differ in several ways a chat-completions caller would get wrong by assuming
//! OpenAI's: the system prompt is its own top-level field rather than a message with a role, a
//! token budget is required rather than optional, and the answer text sits under `content`, a
//! list of typed blocks, rather than under `choices[0].message.content`.

use crate::provider::Error;

/// A conservative default: long enough for any formula VietCell would draft, short enough that
/// a malformed or rambling answer cannot run away with the quota.
pub const DEFAULT_MAX_TOKENS: u32 = 256;

/// The request body Anthropic's Messages API expects. `max_tokens` is not optional on this
/// API -- a request without it is rejected before the model ever sees it -- so there is no
/// default buried in this function; the caller states one.
pub fn request_body(model: &str, system: &str, user: &str, max_tokens: u32) -> serde_json::Value {
    serde_json::json!({
        "model": model,
        "max_tokens": max_tokens,
        "system": system,
        "messages": [
            { "role": "user", "content": user },
        ],
    })
}

/// Pull the answer text out of a Messages response, or report what shape was missing.
///
/// # Errors
/// [`Error::Malformed`] when the response is not a messages reply carrying a text block.
pub fn extract_text(response: &serde_json::Value) -> Result<String, Error> {
    response
        .get("content")
        .and_then(|content| content.as_array())
        .and_then(|blocks| {
            blocks
                .iter()
                .find(|block| block.get("type").and_then(|t| t.as_str()) == Some("text"))
        })
        .and_then(|block| block.get("text"))
        .and_then(|text| text.as_str())
        .map(str::to_owned)
        .ok_or_else(|| Error::Malformed(response.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The payload shape: model, the required token budget, the system field (not a message),
    /// and the one user message -- a fifth field would be something the provider sees that
    /// nothing asked to send.
    #[test]
    fn the_request_body_carries_model_budget_system_and_one_message() {
        let body = request_body("claude-3-5-haiku-20241022", "system text", "user text", 256);
        assert_eq!(body["model"], "claude-3-5-haiku-20241022");
        assert_eq!(body["max_tokens"], 256);
        assert_eq!(body["system"], "system text");
        assert_eq!(body["messages"][0]["role"], "user");
        assert_eq!(body["messages"][0]["content"], "user text");
        assert_eq!(
            body.as_object().map(|o| o.len()),
            Some(4),
            "model, max_tokens, system and messages: nothing wider",
        );
    }

    #[test]
    fn extracting_text_from_a_well_shaped_response_succeeds() {
        let response = serde_json::json!({
            "content": [{ "type": "text", "text": "=SUM(A1:A2)" }],
        });
        assert_eq!(
            extract_text(&response).expect("shape matches"),
            "=SUM(A1:A2)"
        );
    }

    /// A response may carry a non-text block (a tool-use block, say) before the text one; the
    /// first text block is what answers, not necessarily the first block.
    #[test]
    fn a_text_block_after_a_non_text_block_is_still_found() {
        let response = serde_json::json!({
            "content": [
                { "type": "tool_use", "id": "x", "name": "y", "input": {} },
                { "type": "text", "text": "=AVERAGE(B1:B3)" },
            ],
        });
        assert_eq!(
            extract_text(&response).expect("the text block is found"),
            "=AVERAGE(B1:B3)"
        );
    }

    #[test]
    fn extracting_text_from_a_response_missing_the_shape_is_reported_not_panicked() {
        for malformed in [
            serde_json::json!({}),
            serde_json::json!({ "content": [] }),
            serde_json::json!({ "content": [{ "type": "tool_use" }] }),
            serde_json::json!({ "error": { "message": "overloaded" } }),
            serde_json::json!({ "content": [{ "type": "text", "text": 7 }] }),
        ] {
            assert!(
                matches!(extract_text(&malformed), Err(Error::Malformed(_))),
                "{malformed:?}",
            );
        }
    }
}
