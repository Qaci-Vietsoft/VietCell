//! One minimal request against a configured provider, so a pasted credential is proven live
//! before it is written to the credential store or the assistant is marked enabled.
//!
//! Reuses [`crate::provider::Provider`], so the connect wizard (`crates/ui/src/assist/
//! connect.rs`) validates through the exact same path a real formula draft would use -- no
//! separate "is this key shaped right" check that could pass while the real request still
//! fails.

use crate::provider::{Error, Provider};

/// Send the smallest request a provider's reachability and credential can be judged by. The
/// answer's content is not inspected -- only whether the provider accepted the request at all.
///
/// # Errors
/// Whatever [`Provider::complete`] returns: [`Error::Request`] for an unreachable provider or a
/// rejected credential, [`Error::Malformed`] for a response that is not the shape expected.
pub fn validate(provider: &dyn Provider) -> Result<(), Error> {
    provider
        .complete("Reply with exactly one word: OK.", "Say OK.")
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Fixed(Result<&'static str, &'static str>);
    impl Provider for Fixed {
        fn complete(&self, _system: &str, _user: &str) -> Result<String, Error> {
            self.0
                .map(str::to_owned)
                .map_err(|e| Error::Request(e.to_owned()))
        }
    }

    #[test]
    fn a_working_provider_validates() {
        let provider = Fixed(Ok("OK"));
        assert!(validate(&provider).is_ok());
    }

    #[test]
    fn a_rejected_credential_fails_validation_naming_the_reason() {
        let provider = Fixed(Err("invalid api key"));
        let error = validate(&provider).expect_err("a rejected credential must not validate");
        assert!(error.to_string().contains("invalid api key"), "{error}");
    }
}
