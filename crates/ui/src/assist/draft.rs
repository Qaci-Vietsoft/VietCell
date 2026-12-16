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
pub fn show_draft(ctx: &egui::Context, popup: &DraftPopup, cat: &Catalogue) -> Option<DraftAction> {
    let mut action = None;
    egui::Window::new(t!(cat, "Drafted formula"))
        .id(egui::Id::unique("assist-draft-popup"))
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(t!(
                    cat,
                    "Unverified model output; review before accepting"
                ))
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
pub fn show_disclosure(
    ctx: &egui::Context,
    provider_label: &str,
    cat: &Catalogue,
) -> Option<ConsentAction> {
    let mut action = None;
    egui::Window::new(t!(cat, "Send to the AI assistant?"))
        .id(egui::Id::unique("assist-consent-disclosure"))
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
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
    action
}
