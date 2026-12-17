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

/// The connected provider, if the assistant is enabled and a credential is stored -- the same
/// two conditions `vietcell_assist::may_request` gates every request on, read from the same
/// files the real hooks use.
pub fn configured() -> Option<vietcell_assist::ProviderKind> {
    let config = vietcell_assist::Config::fallback_path()
        .map(|path| vietcell_assist::Config::load_from(&path))?;
    let credential = vietcell_assist::credential::fallback_path()
        .and_then(|path| vietcell_assist::credential::read(&path).ok().flatten());
    vietcell_assist::may_request(&config, credential.as_deref()).then(|| config.provider())
}

/// Build the real assistant hooks from whatever is on disk (off, if nothing has been configured
/// yet), install both on `session`, and hand back the consent state `Shell` needs too, to show
/// the disclosure before a draft request ever reaches its hook.
///
/// Called by `Shell::new` and `Shell::from_session_with_assistant`, before the shell is ever
/// shown -- `Shell::from_session` (the path every test uses) is left alone so a test can install
/// its own fixture hook instead, or none at all.
pub fn wire_real_hook(session: Session) -> (Session, Arc<Mutex<Consent>>) {
    let config_path = vietcell_assist::Config::fallback_path();
    let credential_path = vietcell_assist::credential::fallback_path();
    let consent = Arc::new(Mutex::new(Consent::default()));
    let draft_hook = hook::AppFormulaDraftHook::new(
        config_path.clone(),
        credential_path.clone(),
        Arc::clone(&consent),
    );
    let connect_hook = hook::AppAssistConnectHook::new(config_path, credential_path);
    let session = session
        .with_assist_hook(Arc::new(draft_hook))
        .with_assist_connect_hook(Arc::new(connect_hook));
    (session, consent)
}

/// Whether suggestions run by themselves when typing pauses, as saved on disk (on when
/// nothing has been saved).
pub fn auto_suggest() -> bool {
    vietcell_assist::Config::fallback_path()
        .map(|path| vietcell_assist::Config::load_from(&path).auto_suggest())
        .unwrap_or(true)
}

/// Save the auto-suggest choice, keeping the rest of the configuration as it is.
pub fn set_auto_suggest(on: bool) {
    if let Some(path) = vietcell_assist::Config::fallback_path() {
        let mut config = vietcell_assist::Config::load_from(&path);
        config.set_auto_suggest(on);
        let _ = config.save_to(&path);
    }
}
