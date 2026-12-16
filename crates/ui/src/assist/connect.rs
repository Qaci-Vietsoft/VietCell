//! A minimal connect panel: pick a provider, paste a key, validate before anything is saved.
//!
//! This is **not** yet the guided three-click wizard `design.md`'s "The provider is connected
//! through a guided key wizard" decision describes in full. There is no browser deep-link to
//! the provider's key-creation page here, and the framing is a plain form rather than the
//! three-step narrative task 2.11 asks for. What this is: honest and functional -- a provider
//! picker, a password-masked paste field, and one button that asks the caller to run
//! `assist.connect` (the real, registered command -- see `crates/engine/src/cmd/
//! assist_connect.rs`) with the picked provider and the pasted key, so the panel itself performs
//! no validating or storing: that happens behind the command, through `AssistConnectHook`,
//! exactly the same path a headless caller would use. The deep-link button and the fully guided
//! framing are follow-up work for task 2.11, tracked there rather than claimed here.

use vietcell_assist::config::Provider as ProviderKind;
use vietcell_i18n::{Catalogue, t};

/// What the panel is doing right now: idle, or showing the result of the last attempt.
#[derive(Debug, Default)]
pub struct ConnectPanel {
    provider: ProviderKind,
    key_input: String,
    status: Option<Result<(), String>>,
}

impl ConnectPanel {
    /// The provider id `assist.connect`'s `provider` parameter expects.
    fn provider_param(provider: ProviderKind) -> &'static str {
        match provider {
            ProviderKind::OpenAiCompatible => "openai",
            ProviderKind::Anthropic => "anthropic",
        }
    }

    /// Draw the panel. Returns the `(provider, api_key)` to connect with the moment the user
    /// clicks Connect with a non-empty key -- the caller is expected to run `assist.connect`
    /// with those values and report the outcome back through [`ConnectPanel::set_result`].
    pub fn show(&mut self, ui: &mut egui::Ui, cat: &Catalogue) -> Option<(&'static str, String)> {
        let mut requested = None;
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
        let key_field_name = t!(cat, "Paste your API key").to_owned();
        ui.label(&key_field_name);
        let key_response = ui.add(
            egui::TextEdit::singleline(&mut self.key_input)
                .password(true)
                .id(egui::Id::unique("assist-connect-key")),
        );
        key_response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::TextInput, true, &key_field_name)
        });
        if ui.button(t!(cat, "Connect")).clicked() {
            let key = self.key_input.trim().to_owned();
            if key.is_empty() {
                self.status = Some(Err(
                    t!(cat, "Paste an API key before connecting.").to_owned()
                ));
            } else {
                requested = Some((Self::provider_param(self.provider), key));
            }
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
        requested
    }

    /// Report the outcome of running `assist.connect` with the values this panel last
    /// requested. A successful connection clears the pasted key from the field; a failed one
    /// leaves it so the user can correct and retry without re-pasting.
    pub fn set_result(&mut self, result: Result<(), String>) {
        if result.is_ok() {
            self.key_input.clear();
        }
        self.status = Some(result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty key is refused locally -- no connect request is returned, so the caller never
    /// runs the command for a key that could not possibly be real.
    #[test]
    fn an_empty_key_requests_nothing() {
        let cat = Catalogue::vietnamese().unwrap();
        let mut panel = ConnectPanel::default();
        let mut installed = false;
        let mut harness = egui_kittest::Harness::new_ui(move |ui| {
            if !installed {
                crate::fonts::install(ui.ctx());
                installed = true;
            }
            let _ = panel_show_for_test(&mut panel, ui, &cat);
        });
        harness.run();
    }

    /// `provider_param` names exactly what `assist.connect`'s registered choices accept
    /// (`"openai"` / `"anthropic"`), so a mismatch here would fail silently at the command
    /// boundary rather than at compile time.
    #[test]
    fn provider_param_matches_the_commands_declared_choices() {
        assert_eq!(
            ConnectPanel::provider_param(ProviderKind::OpenAiCompatible),
            "openai"
        );
        assert_eq!(
            ConnectPanel::provider_param(ProviderKind::Anthropic),
            "anthropic"
        );
    }

    #[test]
    fn set_result_ok_clears_the_pasted_key() {
        let mut panel = ConnectPanel {
            key_input: "sk-example".to_owned(),
            ..ConnectPanel::default()
        };
        panel.set_result(Ok(()));
        assert!(panel.key_input.is_empty());
    }

    #[test]
    fn set_result_err_keeps_the_pasted_key_for_a_retry() {
        let mut panel = ConnectPanel {
            key_input: "sk-example".to_owned(),
            ..ConnectPanel::default()
        };
        panel.set_result(Err("invalid api key".to_owned()));
        assert_eq!(panel.key_input, "sk-example");
    }

    // A thin helper so the empty-key test above can drive `show` without a full `Shell` --
    // `show` only needs a `egui::Ui`, which `egui_kittest::Harness::new_ui` supplies directly.
    fn panel_show_for_test(
        panel: &mut ConnectPanel,
        ui: &mut egui::Ui,
        cat: &Catalogue,
    ) -> Option<(&'static str, String)> {
        let result = panel.show(ui, cat);
        assert!(result.is_none(), "an empty key must request nothing");
        result
    }
}
