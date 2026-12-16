//! Wires `vietcell_assist` into the interface: the `FormulaDraftHook` the engine calls through,
//! the minimal connect panel, and the draft/consent presentation around the Tab trigger.
//!
//! `vietcell-ui` is the one place allowed to depend on both `vietcell-engine` and
//! `vietcell-assist` -- see `crates/engine/src/assist_hook.rs`'s doc comment for why neither of
//! those two may depend on the other. Nothing here does any networking of its own; it all goes
//! through `vietcell_assist::HttpProvider`.

pub mod connect;
pub mod draft;
pub mod hook;

use std::sync::{Arc, Mutex};

use vietcell_assist::Consent;
use vietcell_engine::Session;

/// Build the real assistant hook from whatever is on disk (off, if nothing has been configured
/// yet), install it on `session`, and hand back the same consent state the hook checks --
/// `Shell` needs it too, to show the disclosure before a request ever reaches the hook.
///
/// Called once, from `Shell::new`, before the shell is ever shown -- `Shell::from_session` (the
/// path every test uses) is left alone so a test can install its own fixture hook instead, or
/// none at all.
pub fn wire_real_hook(session: Session) -> (Session, Arc<Mutex<Consent>>) {
    let config = vietcell_assist::Config::fallback_path()
        .map(|path| vietcell_assist::Config::load_from(&path))
        .unwrap_or_default();
    let credential_path = vietcell_assist::credential::fallback_path();
    let consent = Arc::new(Mutex::new(Consent::default()));
    let hook = hook::AppFormulaDraftHook::new(config, credential_path, Arc::clone(&consent));
    (session.with_assist_hook(Arc::new(hook)), consent)
}
