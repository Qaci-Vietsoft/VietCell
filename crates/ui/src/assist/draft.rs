//! Presenting a drafted formula, and the consent disclosure that gates asking for one.
//!
//! Two small overlays, both reached only from the Tab trigger in `shell.rs`:
//!
//! - [`show_disclosure`]: the "what will be sent, before it is sent" gate task 2.2's
//!   `Consent` state machine exists for. Shown once per session for the `Structure` category
//!   (headers, function names, defined names -- never a cell's own value), then not again
//!   unless something declines it.
//! - [`show_draft`]: the drafted formula itself, labelled as an unverified suggestion, with
//!   Accept and Reject.
//!
//! Range-outlining on the sheet (the spec's "a valid draft shows its references" scenario) is
//! **not** implemented here -- it would need the grid's rendering state to accept an
//! out-of-band highlight, which this slice does not add. Left as a follow-up; stated here and
//! in `tasks.md` rather than silently dropped.

use egui::{Color32, RichText};
use vietcell_core::addr::CellAddr;
use vietcell_i18n::{Catalogue, t};

/// A formula drafted for one cell, awaiting Accept or Reject.
#[derive(Clone, Debug)]
pub struct DraftPopup {
    pub cell: CellAddr,
    pub formula: String,
}

/// What the user did with the draft popup, if anything this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftAction {
    Accept,
    Reject,
}

/// Draw the draft popup. Returns `Some` the frame the user accepts or rejects it; the caller is
/// responsible for running `cell.set` on accept and for simply dropping the popup on reject --
/// this function changes nothing itself.
///
/// A real modal, not a plain window: it dims and blocks the grid behind it, the same way every
/// other dialog in the shell does (`shell.rs`'s `assist-connect`, `spreadsheet-settings`, etc.),
/// so a click meant for the draft can never land on a cell underneath by accident. Escape or a
/// click on the backdrop rejects the draft -- the side that changes nothing, matching how
/// dismissing any other dialog here leaves state unchanged.
pub fn show_draft(ctx: &egui::Context, popup: &DraftPopup, cat: &Catalogue) -> Option<DraftAction> {
    let mut action = None;
    let modal = egui::Modal::new(egui::Id::unique("assist-draft-popup")).show(ctx, |ui| {
        ui.heading(t!(cat, "Drafted formula"));
        ui.label(
            RichText::new(t!(cat, "Unverified model output; review before accepting"))
                .color(Color32::from_rgb(138, 75, 8)),
        );
        ui.add(
            egui::Label::new(RichText::new(&popup.formula).monospace().strong())
                .wrap_mode(egui::TextWrapMode::Extend),
        );
        ui.horizontal(|ui| {
            if ui.button(t!(cat, "Accept draft")).clicked() {
                action = Some(DraftAction::Accept);
            }
            if ui.button(t!(cat, "Reject draft")).clicked() {
                action = Some(DraftAction::Reject);
            }
        });
    });
    if action.is_none() && modal.should_close() {
        action = Some(DraftAction::Reject);
    }
    action
}

/// What the user did at the consent disclosure, if anything this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsentAction {
    Confirm,
    Decline,
}

/// Draw the first-request disclosure: which provider the request goes to, and what it
/// describes being sent. Shown before the very first `assist.formula.draft` call of a session,
/// and again if the category is ever declined.
///
/// A real modal for the same reason [`show_draft`] is: it must block the grid behind it so
/// nothing else can happen while the user decides, and Escape or a backdrop click declines --
/// the side that sends nothing, matching "nothing is sent until you confirm" even when the user
/// dismisses the dialog without clicking either button.
pub fn show_disclosure(
    ctx: &egui::Context,
    provider_label: &str,
    cat: &Catalogue,
) -> Option<ConsentAction> {
    let mut action = None;
    let modal = egui::Modal::new(egui::Id::unique("assist-consent-disclosure")).show(ctx, |ui| {
        ui.heading(t!(cat, "Send to the AI assistant?"));
        ui.label(
            t!(
                cat,
                "Your description, the column headers nearby, VietCell's function names and this workbook's defined names will be sent to {provider}.",
                provider = provider_label
            )
            .text,
        );
        ui.label(t!(
            cat,
            "No cell value is sent. Nothing is sent until you confirm."
        ));
        ui.horizontal(|ui| {
            if ui.button(t!(cat, "Send")).clicked() {
                action = Some(ConsentAction::Confirm);
            }
            if ui.button(t!(cat, "Cancel")).clicked() {
                action = Some(ConsentAction::Decline);
            }
        });
    });
    if action.is_none() && modal.should_close() {
        action = Some(ConsentAction::Decline);
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cat() -> Catalogue {
        match Catalogue::vietnamese() {
            Ok(c) => c,
            Err(e) => unreachable!("vietnamese catalogue must load: {e}"),
        }
    }

    fn install_fonts_once(ctx: &egui::Context, installed: &mut bool) {
        if !*installed {
            crate::fonts::install(ctx);
            *installed = true;
        }
    }

    /// Escape on the draft popup rejects it -- the side that changes nothing, the same as
    /// clicking "Reject draft".
    #[test]
    fn escape_rejects_the_draft_popup() {
        let cat = cat();
        let popup = DraftPopup {
            cell: "A1".parse().unwrap(),
            formula: "=SUM(A1:A10)".to_owned(),
        };
        let action = std::rc::Rc::new(std::cell::Cell::new(None));
        let action_write = action.clone();
        let mut installed = false;
        let mut harness = egui_kittest::Harness::new_ui(move |ui| {
            install_fonts_once(ui.ctx(), &mut installed);
            if let Some(a) = show_draft(ui.ctx(), &popup, &cat) {
                action_write.set(Some(a));
            }
        });
        harness.run();
        assert_eq!(action.get(), None, "nothing happens before any input");

        harness.key_press(egui::Key::Escape);
        harness.run();
        assert_eq!(
            action.get(),
            Some(DraftAction::Reject),
            "Escape must reject, the same side as clicking \"Reject draft\""
        );
    }

    /// Escape on the consent disclosure declines it -- "nothing is sent until you confirm"
    /// must hold even when the dialog is dismissed without clicking either button.
    #[test]
    fn escape_declines_the_consent_disclosure() {
        let cat = cat();
        let action = std::rc::Rc::new(std::cell::Cell::new(None));
        let action_write = action.clone();
        let mut installed = false;
        let mut harness = egui_kittest::Harness::new_ui(move |ui| {
            install_fonts_once(ui.ctx(), &mut installed);
            if let Some(a) = show_disclosure(ui.ctx(), "OpenAI", &cat) {
                action_write.set(Some(a));
            }
        });
        harness.run();
        assert_eq!(action.get(), None, "nothing happens before any input");

        harness.key_press(egui::Key::Escape);
        harness.run();
        assert_eq!(
            action.get(),
            Some(ConsentAction::Decline),
            "Escape must decline, matching \"nothing is sent until you confirm\""
        );
    }
}
