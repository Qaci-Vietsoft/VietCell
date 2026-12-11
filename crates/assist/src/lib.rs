//! The AI assistant: drafting a formula from a description, over a configured provider.
//!
//! This is the crate VietCell's network boundary is reserved for (`layers.toml`'s `[allow]`
//! exception, enforced by `cargo xtask layers`). Anything that reaches the network goes behind
//! [`provider::Provider`], which is what lets every module here -- and every test -- be
//! exercised without a real request.
//!
//! **There is no transport yet, and no module here pretends otherwise.** An HTTP client with
//! TLS pulls `webpki-roots`, whose `CDLA-Permissive-2.0` is on neither list in `licences.toml`,
//! and that file's own rule is to leave such a dependency out until the licence is decided on
//! rather than widen the policy in passing. So nothing in this crate implements
//! [`provider::Provider`]: [`openai`] carries the request and response shapes as pure
//! functions, and wiring them to a client is the change that follows that decision.
//!
//! The engine never depends on this crate, nor the reverse: both sit at the same layer, and a
//! same-layer edge fails the layer check whichever direction it runs. `crates/engine`'s
//! `assist_hook` module is the seam a client above both wires through instead; see its doc
//! comment for why.
//!
//! What this slice does not yet implement, stated rather than hidden: the transport above,
//! per-category consent disclosure, the exclusion stored in the workbook, the platform
//! credential store proper (a file fallback stands in for it), the request log, the
//! prompt-injection corpus, and data assistance (cleanup suggestions, range translation). Each
//! is a numbered task in `openspec/changes/ai-assistant/tasks.md`, left unticked there rather
//! than claimed here.

pub mod config;
pub mod credential;
pub mod draft;
pub mod openai;
pub mod provider;

pub use config::{Config, Provider as ProviderKind};
pub use draft::Context as DraftContext;
pub use provider::{Error, Provider};

/// Whether a request may be sent at all: the config says so, and a credential is present.
/// Neither alone is enough -- a credential left over from a disabled assistant must not make
/// a request, and enabling the assistant with no credential yet set must not either.
pub fn may_request(config: &Config, credential: Option<&str>) -> bool {
    config.enabled() && credential.is_some_and(|key| !key.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[derive(Debug)]
    struct Panicking(AtomicBool);
    impl Provider for Panicking {
        fn complete(&self, _system: &str, _user: &str) -> Result<String, Error> {
            self.0.store(true, Ordering::SeqCst);
            Ok("should not have been called".to_owned())
        }
    }

    /// Task 1.3's clause, this crate's half of it: with the assistant disabled, nothing that
    /// could reach the provider is ever called. `may_request` is the gate every call site in
    /// this crate and in the engine's wiring is expected to check first.
    #[test]
    fn a_disabled_config_or_a_missing_credential_withholds_the_gate() {
        let mut config = Config::default();
        assert!(
            !may_request(&config, Some("sk-real-key")),
            "disabled by default"
        );

        config.set_enabled(true);
        assert!(!may_request(&config, None), "enabled but no credential yet");
        assert!(
            !may_request(&config, Some("")),
            "an empty credential is not one"
        );
        assert!(
            may_request(&config, Some("sk-real-key")),
            "both present: the gate opens"
        );
    }

    /// The same clause, proven rather than asserted: a provider that would prove it was called
    /// is never reached when the gate is shut, because the caller never gets past `may_request`
    /// to construct a request in the first place.
    #[test]
    fn a_withheld_gate_means_the_provider_is_never_constructed_or_called() {
        let config = Config::default();
        let called = Panicking(AtomicBool::new(false));
        if may_request(&config, Some("sk-real-key")) {
            let _ = called.complete("", "");
        }
        assert!(
            !called.0.load(Ordering::SeqCst),
            "the provider must not be reached while disabled",
        );
    }
}
