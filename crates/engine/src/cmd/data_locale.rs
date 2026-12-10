//! `data.setLocale`: change how values are shown, never what they are.
//!
//! The locale decides separators, date order and currency placement. It decides nothing about
//! the numbers underneath, so this command writes no undo step: undoing after it would have to
//! swallow the edit before it, and a person who changed a separator and then pressed undo means
//! the edit, not the separator.
//!
//! A tag VietCell has no definition for is refused rather than substituted. The substitution in
//! `locale::select` is for a locale nobody chose -- the one the operating system reports at
//! startup -- where falling back is better than refusing to start. Here somebody typed it, and
//! answering a request for Czech with Vietnamese while reporting success would be a lie about
//! what happened.

use super::*;
use crate::locale;
use vietcell_i18n::t;

fn set_locale(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let tag = match p.text("locale") {
        Ok(text) => text.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    if locale::definition(&tag).is_none() {
        return Outcome::failed_with(
            t!("VietCell has no definition for the locale {locale}"),
            [("locale", tag)],
        );
    }
    let selection = match locale::select(Some(&tag), None) {
        Ok(selection) => selection,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    match w.command_set_locale(selection) {
        Ok(()) => Outcome::Done,
        Err(reason) => Outcome::failed(reason),
    }
}

/// Always available. A locale is session state, so there is nothing to have open first.
fn always(_state: State) -> Enabled {
    Enabled::Yes
}

const PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "locale",
    ParamKind::Text,
    t!("Locale tag, such as vi-VN"),
)];

/// Add the locale command to a registry.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    registry.register(CommandSpec {
        id: CommandId::new("data.setLocale").map_err(|e| RegistryError::InvalidAlias {
            reason: e.to_string(),
        })?,
        label: t!("Set locale"),
        description: t!("Set locale"),
        menu: None,
        shortcut: None,
        params: PARAMS,
        enabled: always,
        // The whole point: no undo step.
        undo: Undo::ViewOnly,
        recording: Recording::Recordable,
        run: set_locale,
    })?;
    Ok(())
}
