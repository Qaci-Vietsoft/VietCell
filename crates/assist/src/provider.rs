//! What any AI provider must do: take a system and a user message, return text.
//!
//! One method, deliberately. Everything provider-specific -- the request shape, the response
//! shape, the auth header -- lives behind it, which is what lets [`crate::draft`] stay provider-
//! agnostic and what lets a test inject a fixed answer instead of making a real request.

use std::fmt;

/// Why a provider could not answer.
#[derive(Debug)]
pub enum Error {
    /// The request could not be sent or the provider returned a non-success status. Carries
    /// the provider's own words where it had any.
    Request(String),
    /// A response came back that was not the shape expected -- missing the field a chat
    /// completion is supposed to carry.
    Malformed(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Request(reason) => write!(f, "the request failed: {reason}"),
            Self::Malformed(reason) => write!(f, "the response could not be read: {reason}"),
        }
    }
}

impl std::error::Error for Error {}

/// An AI provider that turns a prompt into text.
pub trait Provider: fmt::Debug + Send + Sync {
    /// # Errors
    /// [`Error::Request`] when the provider is unreachable or refuses the request,
    /// [`Error::Malformed`] when its answer is not the shape expected.
    fn complete(&self, system: &str, user: &str) -> Result<String, Error>;
}
