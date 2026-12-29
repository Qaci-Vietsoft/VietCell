//! Presenting a drafted formula, and the consent disclosure that gates asking for one.
//!
//! Two small overlays, both reached only from an explicit request in `shell.rs` (Tab after a
//! `=` description, or Enter in the formula bar's description mode):
//!
//! - [`show_disclosure`]: the "what will be sent, before it is sent" gate task 2.2's
//!   `Consent` state machine exists for. Shown once per session for the `Structure` category
//!   (headers, function names, defined names -- never a cell's own value), then not again
//!   unless something declines it.
//! - [`show_draft`]: the drafted formula itself, labelled as an unverified suggestion, with
//!   Accept, Edit (adjust it in the formula bar before entering it) and Reject.
//!
//! Range-outlining on the sheet (the spec's "a valid draft shows its references" scenario) is
//! **not** implemented here -- it would need the grid's rendering state to accept an
//! out-of-band highlight, which this slice does not add. Left as a follow-up; stated here and
//! in `tasks.md` rather than silently dropped.

use egui::RichText;
use vietcell_core::addr::CellAddr;
use vietcell_i18n::{Catalogue, t};

/// A formula drafted for one cell, awaiting Accept or Reject.
#[derive(Clone, Debug)]
pub struct DraftPopup {
    pub cell: CellAddr,
    /// What the user asked for, shown back so the draft can be judged against it.
    pub description: String,
    pub formula: String,
    /// The target cell already holds something, which accepting replaces.
    pub overwrites: bool,
}

/// What the user did with the draft popup, if anything this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftAction {
    Accept,
    /// Put the draft in the formula bar, uncommitted, to adjust before entering it.
    Edit,
    Reject,
}

/// A filled button for the one action a dialog expects, so it reads as the default.
fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(crate::theme::CARD).strong())
            .fill(crate::theme::PRIMARY)
            .min_size(egui::vec2(0.0, 30.0)),
    )
}

/// Draw the draft popup. Returns `Some` the frame the user accepts, edits or rejects it; the
/// caller runs `cell.set` on accept, hands the formula to the editor on edit, and drops the
/// popup on reject -- this function changes nothing itself.
///
/// A real modal, not a plain window: it dims and blocks the grid behind it, the same way every
/// other dialog in the shell does (`shell.rs`'s `assist-connect`, `spreadsheet-settings`, etc.),
/// so a click meant for the draft can never land on a cell underneath by accident. Enter
/// accepts, as the filled button says; Escape or a click on the backdrop rejects the draft --
/// the side that changes nothing, matching how dismissing any other dialog here leaves state
/// unchanged.
pub fn show_draft(ctx: &egui::Context, popup: &DraftPopup, cat: &Catalogue) -> Option<DraftAction> {
    let mut action = None;
    let modal = egui::Modal::new(egui::Id::unique("assist-draft-popup")).show(ctx, |ui| {
        ui.set_width(440.0);
        ui.heading(t!(cat, "Drafted formula"));
        ui.label(
            RichText::new(t!(cat, "For cell {cell}", cell = popup.cell.to_string()).text)
                .color(crate::theme::MUTED_TEXT),
        );
        if !popup.description.trim().is_empty() {
            ui.label(
                RichText::new(format!("“{}”", popup.description.trim()))
                    .italics()
                    .color(crate::theme::MUTED_TEXT),
            );
        }
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(crate::theme::MUTED)
            .stroke(egui::Stroke::new(1.0, crate::theme::BORDER))
            .corner_radius(6.0)
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(
                    egui::Label::new(
                        RichText::new(&popup.formula)
                            .monospace()
                            .size(15.0)
                            .color(crate::theme::TEXT),
                    )
                    .wrap_mode(egui::TextWrapMode::Wrap),
                );
            });
        ui.add_space(4.0);
        if popup.overwrites {
            ui.label(
                RichText::new(
                    t!(
                        cat,
                        "Cell {cell} already holds data; Accept will overwrite it.",
                        cell = popup.cell,
                    )
                    .text,
                )
                .color(crate::theme::ERROR),
            );
        }
        ui.label(
            RichText::new(t!(cat, "Unverified model output; review before accepting"))
                .small()
                .color(crate::theme::WARNING),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if primary_button(ui, t!(cat, "Accept draft")).clicked() {
                action = Some(DraftAction::Accept);
            }
            if ui.button(t!(cat, "Edit before inserting")).clicked() {
                action = Some(DraftAction::Edit);
            }
            if ui.button(t!(cat, "Reject draft")).clicked() {
                action = Some(DraftAction::Reject);
            }
        });
        if action.is_none() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            action = Some(DraftAction::Accept);
        }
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
                "Your description, the column headers nearby, VietCell's function names and this workbook's defined names and table names will be sent to {provider}.",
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
            description: "tổng A1 đến A10".to_owned(),
            formula: "=SUM(A1:A10)".to_owned(),
            overwrites: false,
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
