//! A minimal connect panel: pick a provider, paste a key, validate before anything is saved.
//!
//! This is **not** yet the guided three-click wizard `design.md`'s "The provider is connected
//! through a guided key wizard" decision describes in full. There is no browser deep-link to
//! the provider's key-creation page here, and the framing is a plain form rather than the
//! three-step narrative task 2.11 asks for. What this is: honest and functional -- a provider
//! picker, a password-masked paste field, and one button that runs the exact same validating
//! request `crates/assist/src/validate.rs` defines before writing anything, reporting success
//! or failure in Vietnamese. The deep-link button and the fully guided framing are follow-up
//! work for task 2.11, tracked there rather than claimed here.

use vietcell_assist::config::Provider as ProviderKind;
use vietcell_assist::{Config, HttpProvider};
use vietcell_i18n::{Catalogue, t};

/// What the panel is doing right now: idle, or showing the result of the last attempt.
#[derive(Debug, Default)]
pub struct ConnectPanel {
    provider: ProviderKind,
    key_input: String,
    status: Option<Result<(), String>>,
}

impl ConnectPanel {
    /// Draw the panel. `config_path` and `credential_path` are where a successful connect
    /// writes to; passing `None` for either (no config directory resolvable on this platform)
    /// means connecting cannot persist, which is reported rather than silently discarded.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        cat: &Catalogue,
        config_path: Option<&std::path::Path>,
        credential_path: Option<&std::path::Path>,
    ) -> bool {
        let mut connected = false;
        ui.heading(t!(cat, "Connect the AI assistant"));
        ui.label(t!(cat, "Choose a provider and paste an API key for it. Nothing is sent until the key is validated."));
        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.provider,
                ProviderKind::OpenAiCompatible,
                ProviderKind::OpenAiCompatible.label(),
            );
            ui.selectable_value(
                &mut self.provider,
                ProviderKind::Anthropic,
                ProviderKind::Anthropic.label(),
            );
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.key_input)
                .password(true)
                .hint_text(t!(cat, "Paste your API key"))
                .id(egui::Id::unique("assist-connect-key")),
        );
        if ui.button(t!(cat, "Connect")).clicked() {
            let outcome = self.try_connect(cat, config_path, credential_path);
            connected = outcome.is_ok();
            self.status = Some(outcome);
        }
        match &self.status {
            Some(Ok(())) => {
                ui.colored_label(
                    crate::theme::SUCCESS,
                    t!(cat, "Connected. The assistant is now enabled."),
                );
            }
            Some(Err(reason)) => {
                ui.colored_label(crate::theme::ERROR, reason.as_str());
            }
            None => {}
        }
        connected
    }

    fn try_connect(
        &mut self,
        cat: &Catalogue,
        config_path: Option<&std::path::Path>,
        credential_path: Option<&std::path::Path>,
    ) -> Result<(), String> {
        let key = self.key_input.trim().to_owned();
        if key.is_empty() {
            return Err(t!(cat, "Paste an API key before connecting.").to_owned());
        }
        let Some(credential_path) = credential_path else {
            return Err(t!(cat, "No place to store credentials was found on this machine.")
                .to_owned());
        };
        let Some(config_path) = config_path else {
            return Err(
                t!(cat, "No place to store configuration was found on this machine.").to_owned(),
            );
        };
        let provider = HttpProvider::new(
            self.provider,
            self.provider.default_endpoint(),
            self.provider.default_model(),
            key.clone(),
        );
        vietcell_assist::validate::validate(&provider)
            .map_err(|e| t!(cat, "Connection failed: {reason}", reason = e.to_string()).text)?;
        vietcell_assist::credential::store(credential_path, &key).map_err(|e| {
            t!(
                cat,
                "The credential could not be stored: {reason}",
                reason = e.to_string()
            )
            .text
        })?;
        let mut config = Config::load_from(config_path);
        config.set_provider(self.provider);
        config.set_enabled(true);
        config.save_to(config_path).map_err(|e| {
            t!(
                cat,
                "The configuration could not be saved: {reason}",
                reason = e.to_string()
            )
            .text
        })?;
        self.key_input.clear();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "vietcell-ui-connect-test-{name}-{}",
            std::process::id()
        ))
    }

    /// An empty key is refused before anything is attempted -- no provider, no file write.
    #[test]
    fn an_empty_key_is_refused() {
        let cat = Catalogue::vietnamese().unwrap();
        let mut panel = ConnectPanel::default();
        let config_path = scratch("config-empty");
        let credential_path = scratch("credential-empty");
        let result = panel.try_connect(&cat, Some(&config_path), Some(&credential_path));
        assert!(result.is_err());
        assert!(!config_path.exists());
        assert!(!credential_path.exists());
    }

    /// With nowhere to persist to, connecting is refused rather than silently discarded.
    #[test]
    fn missing_paths_are_reported_rather_than_silently_discarded() {
        let cat = Catalogue::vietnamese().unwrap();
        let mut panel = ConnectPanel {
            key_input: "sk-example".to_owned(),
            ..ConnectPanel::default()
        };
        let result = panel.try_connect(&cat, None, None);
        assert!(result.is_err());
    }
}
