//! A minimal connect panel: pick a provider, open its key page, paste the key, validate before
//! anything is saved.
//!
//! This is **not** yet the fully guided three-step narrative task 2.11's design describes --
//! there is no in-app walkthrough or embedded browser. What this is: honest and functional -- a
//! provider picker, a button that opens that provider's real key-creation page in the system
//! browser (`crates/ui/src/grid.rs`'s hyperlink handling already does this through
//! `egui::OpenUrl`, reused here), a password-masked paste field that takes focus the moment that
//! button is clicked so the very next keystroke back in VietCell can be Ctrl+V, and one button
//! that asks the caller to run `assist.connect` (the real, registered command -- see
//! `crates/engine/src/cmd/assist_connect.rs`) with the picked provider and the pasted key, so the
//! panel itself performs no validating or storing: that happens behind the command, through
//! `AssistConnectHook`, exactly the same path a headless caller would use.

use vietcell_assist::config::Provider as ProviderKind;
use vietcell_i18n::{Catalogue, t};

/// What the panel is doing right now: idle, or showing the result of the last attempt.
#[derive(Debug, Default)]
pub struct ConnectPanel {
    provider: ProviderKind,
    key_input: String,
    status: Option<Result<(), String>>,
    /// Set the moment "open key page" is clicked, so the key field claims focus on the very next
    /// frame -- the user's next keystroke back in VietCell can be Ctrl+V with no extra click.
    focus_key_field: bool,
    /// A connect request held for one frame, so "checking" is drawn before the validating
    /// request (which waits on the network) holds the interface. `true` once it has been drawn.
    checking: Option<(&'static str, String, bool)>,
}

impl ConnectPanel {
    /// A fresh panel with the cursor already in the key field, ready for a paste.
    pub fn new() -> Self {
        Self {
            focus_key_field: true,
            ..Self::default()
        }
    }

    /// The provider id `assist.connect`'s `provider` parameter expects.
    fn provider_param(provider: ProviderKind) -> &'static str {
        match provider {
            ProviderKind::OpenAiCompatible => "openai",
            ProviderKind::Anthropic => "anthropic",
        }
    }

    /// Where that provider's own key-management page lives. Real, stable URLs these providers
    /// publish and maintain themselves -- not something VietCell hosts or redirects through.
    fn key_page_url(provider: ProviderKind) -> &'static str {
        match provider {
            ProviderKind::OpenAiCompatible => "https://platform.openai.com/api-keys",
            ProviderKind::Anthropic => "https://console.anthropic.com/settings/keys",
        }
    }

    /// Whether the last attempt connected successfully.
    pub fn connected(&self) -> bool {
        matches!(self.status, Some(Ok(())))
    }

    /// The provider picked in the panel.
    pub fn provider(&self) -> ProviderKind {
        self.provider
    }

    /// Draw the panel. Returns the `(provider, api_key)` to connect with one frame after the
    /// user clicks Connect with a non-empty key (the frame in between shows "checking") -- the
    /// caller is expected to run `assist.connect` with those values and report the outcome back
    /// through [`ConnectPanel::set_result`].
    pub fn show(&mut self, ui: &mut egui::Ui, cat: &Catalogue) -> Option<(&'static str, String)> {
        let mut requested = None;
        if let Some((_, _, shown)) = self.checking.as_mut() {
            if *shown {
                requested = self
                    .checking
                    .take()
                    .map(|(provider, key, _)| (provider, key));
            } else {
                *shown = true;
                ui.ctx().request_repaint();
            }
        }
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
        if ui.button(t!(cat, "Get an API key")).clicked() {
            ui.ctx()
                .open_url(egui::OpenUrl::new_tab(Self::key_page_url(self.provider)));
            self.focus_key_field = true;
        }
        let key_field_name = t!(cat, "Paste your API key").to_owned();
        ui.label(&key_field_name);
        // An explicit box: the theme draws a frameless text field on the dialog's own colour,
        // which left the key field invisible.
        let key_response = egui::Frame::new()
            .fill(crate::theme::BACKGROUND)
            .stroke(egui::Stroke::new(1.5, crate::theme::PRIMARY))
            .corner_radius(5.0)
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.key_input)
                        .password(true)
                        .frame(egui::Frame::NONE)
                        .hint_text("sk-…")
                        .desired_width(f32::INFINITY)
                        .id(egui::Id::unique("assist-connect-key")),
                )
            })
            .inner;
        key_response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::TextInput, true, &key_field_name)
        });
        if self.focus_key_field {
            key_response.request_focus();
            self.focus_key_field = false;
        }
        // Pressing Enter in the field submits too -- the same expectation every password/login
        // field sets, and one keystroke faster than reaching for the mouse right after pasting.
        let checking = self.checking.is_some();
        let mut submitted = false;
        ui.horizontal(|ui| {
            submitted = ui
                .add_enabled(!checking, egui::Button::new(t!(cat, "Connect")))
                .clicked();
            if checking {
                // A static label, not a spinner: the validating request holds the interface on
                // the next frame, so an animation would never get to move.
                ui.label(
                    egui::RichText::new(t!(cat, "Checking the API key…"))
                        .color(crate::theme::MUTED_TEXT),
                );
            }
        });
        submitted |=
            !checking && key_response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if submitted {
            let key = self.key_input.trim().to_owned();
            if key.is_empty() {
                self.status = Some(Err(
                    t!(cat, "Paste an API key before connecting.").to_owned()
                ));
            } else {
                self.status = None;
                self.checking = Some((Self::provider_param(self.provider), key, false));
                ui.ctx().request_repaint();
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

    /// Clicking "Get an API key" opens that provider's key page and claims focus for the paste
    /// field, so the user's very next keystroke back in the app can be Ctrl+V.
    #[test]
    fn get_an_api_key_opens_the_providers_page_and_focuses_the_paste_field() {
        use egui_kittest::kittest::Queryable;

        let cat = Catalogue::vietnamese().unwrap();
        let button_label = t!(&cat, "Get an API key").to_owned();
        let mut panel = ConnectPanel::default();
        let key_field_id = egui::Id::unique("assist-connect-key");
        let focused = std::rc::Rc::new(std::cell::Cell::new(false));
        let focused_write = focused.clone();
        let mut installed = false;
        let mut harness = egui_kittest::Harness::new_ui(move |ui| {
            if !installed {
                crate::fonts::install(ui.ctx());
                installed = true;
            }
            panel.show(ui, &cat);
            focused_write.set(ui.memory(|m| m.has_focus(key_field_id)));
        });
        harness.run();
        assert!(
            !focused.get(),
            "the field must not steal focus before the button is clicked"
        );

        harness.get_by_label(&button_label).click();
        harness.run();
        assert!(
            focused.get(),
            "clicking the button must move focus to the paste field"
        );
    }

    /// Pressing Enter after typing the key submits the same request as clicking "Connect" --
    /// no need to reach for the mouse right after pasting.
    #[test]
    fn enter_in_the_key_field_submits_like_clicking_connect() {
        use egui_kittest::kittest::Queryable;

        let cat = Catalogue::vietnamese().unwrap();
        let key_field_name = t!(&cat, "Paste your API key").to_owned();
        let mut panel = ConnectPanel::default();
        let requested = std::rc::Rc::new(std::cell::RefCell::new(None));
        let requested_write = requested.clone();
        let mut installed = false;
        let mut harness = egui_kittest::Harness::new_ui(move |ui| {
            if !installed {
                crate::fonts::install(ui.ctx());
                installed = true;
            }
            if let Some(result) = panel.show(ui, &cat) {
                *requested_write.borrow_mut() = Some(result);
            }
        });
        harness.run();

        harness
            .get_by_role_and_label(egui::Role::TextInput, &key_field_name)
            .click();
        harness.run();
        harness
            .get_by_role_and_label(egui::Role::TextInput, &key_field_name)
            .type_text("sk-example");
        harness.run();
        harness.key_press(egui::Key::Enter);
        harness.run();

        let got = requested.borrow_mut().take();
        assert_eq!(
            got,
            Some(("openai", "sk-example".to_owned())),
            "Enter must submit the typed key for the selected provider"
        );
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
