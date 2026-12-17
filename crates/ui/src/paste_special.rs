//! The Paste Special dialog: choose what is pasted, an arithmetic operation, transpose and
//! skip-blanks, then run `edit.pasteSpecial` once.
//!
//! The source is VietCell's own copied cells when there are some. Text another application put
//! on the system clipboard arrives as a paste event after the dialog opens; it carries values
//! only, so every other variant is shown locked with the reason.

use vietcell_engine::cmd::{ParamValue, ParamValues};
use vietcell_i18n::{Catalogue, t};

/// Where the pasted content comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Source {
    /// Nothing is known yet: no copied cells, and no text from the system clipboard so far.
    Nothing,
    /// VietCell's copied cells.
    Copied,
    /// Text from another application.
    Text(String),
}

const WHAT: [&str; 9] = [
    "all",
    "values",
    "formulas",
    "formats",
    "numberFormats",
    "validation",
    "columnWidths",
    "allExceptBorders",
    "link",
];
const OPERATION: [&str; 5] = ["none", "add", "subtract", "multiply", "divide"];

fn what_label<'a>(cat: &'a Catalogue, what: &str) -> &'a str {
    match what {
        "values" => t!(cat, "Paste values"),
        "formulas" => t!(cat, "Paste formulas"),
        "formats" => t!(cat, "Paste formats"),
        "numberFormats" => t!(cat, "Paste number formats"),
        "validation" => t!(cat, "Paste validation"),
        "columnWidths" => t!(cat, "Paste column widths"),
        "allExceptBorders" => t!(cat, "Paste all except borders"),
        "link" => t!(cat, "Paste link"),
        _ => t!(cat, "Paste all"),
    }
}

fn operation_label<'a>(cat: &'a Catalogue, operation: &str) -> &'a str {
    match operation {
        "add" => t!(cat, "Add to the destination"),
        "subtract" => t!(cat, "Subtract from the destination"),
        "multiply" => t!(cat, "Multiply the destination"),
        "divide" => t!(cat, "Divide the destination"),
        _ => t!(cat, "No operation"),
    }
}

/// What the person decided.
pub enum Decision {
    Apply(ParamValues),
    Cancel,
}

#[derive(Debug, Clone)]
pub struct Dialog {
    source: Source,
    what: &'static str,
    operation: &'static str,
    transpose: bool,
    skip_blanks: bool,
}

impl Dialog {
    /// Open over VietCell's copied cells when `copied` is true; otherwise wait for text from the
    /// system clipboard.
    pub fn new(copied: bool) -> Self {
        Self {
            source: if copied {
                Source::Copied
            } else {
                Source::Nothing
            },
            what: "all",
            operation: "none",
            transpose: false,
            skip_blanks: false,
        }
    }

    /// Take text that arrived from the system clipboard. Text equal to VietCell's own copy is the
    /// copy itself; anything else came from another application.
    pub fn receive(&mut self, text: String, copied_text: Option<&str>) {
        let same = copied_text
            .is_some_and(|copied| copied.replace("\r\n", "\n") == text.replace("\r\n", "\n"));
        if same || text.is_empty() {
            return;
        }
        self.source = Source::Text(text);
        if !self.allowed(self.what) {
            self.what = "values";
        }
    }

    fn allowed(&self, what: &str) -> bool {
        match self.source {
            Source::Nothing => false,
            Source::Copied => true,
            Source::Text(_) => what == "values",
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, cat: &Catalogue) -> Option<Decision> {
        let mut decision = None;
        let modal = egui::Modal::new(egui::Id::unique("paste-special")).show(ctx, |ui| {
            ui.heading(t!(cat, "Paste Special"));
            let reason = t!(
                cat,
                "Text from another application has no formatting, formulas or column widths; only its values can be pasted"
            );
            match &self.source {
                Source::Nothing => {
                    ui.colored_label(
                        crate::theme::WARNING,
                        t!(cat, "There is nothing to paste yet; copy cells first"),
                    );
                }
                Source::Text(_) => {
                    ui.label(reason);
                }
                Source::Copied => {}
            }
            ui.separator();
            ui.columns(2, |columns| {
                if let [left, right] = columns {
                    left.label(t!(cat, "Paste"));
                    for what in WHAT {
                        let enabled = self.allowed(what);
                        let response = left
                            .add_enabled(
                                enabled,
                                egui::RadioButton::new(self.what == what, what_label(cat, what)),
                            )
                            .on_disabled_hover_text(reason);
                        if response.clicked() {
                            self.what = what;
                        }
                    }
                    right.label(t!(cat, "Operation"));
                    let operations = !matches!(self.source, Source::Nothing)
                        && matches!(self.what, "all" | "values" | "formulas");
                    for operation in OPERATION {
                        if right
                            .add_enabled(
                                operations,
                                egui::RadioButton::new(
                                    self.operation == operation,
                                    operation_label(cat, operation),
                                ),
                            )
                            .clicked()
                        {
                            self.operation = operation;
                        }
                    }
                }
            });
            ui.separator();
            let usable = !matches!(self.source, Source::Nothing);
            ui.add_enabled_ui(usable, |ui| {
                ui.checkbox(&mut self.skip_blanks, t!(cat, "Skip blanks"));
                ui.checkbox(&mut self.transpose, t!(cat, "Transpose"));
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(usable, egui::Button::new(t!(cat, "Apply")))
                    .clicked()
                {
                    decision = Some(Decision::Apply(self.params()));
                }
                if ui.button(t!(cat, "Cancel")).clicked() {
                    decision = Some(Decision::Cancel);
                }
            });
        });
        if decision.is_none() && modal.should_close() {
            decision = Some(Decision::Cancel);
        }
        decision
    }

    fn params(&self) -> ParamValues {
        let operation = if matches!(self.what, "all" | "values" | "formulas") {
            self.operation
        } else {
            "none"
        };
        let mut params = ParamValues::new()
            .with("what", ParamValue::Choice(self.what.to_owned()))
            .with("operation", ParamValue::Choice(operation.to_owned()))
            .with("transpose", ParamValue::Logical(self.transpose))
            .with("skipBlanks", ParamValue::Logical(self.skip_blanks));
        if let Source::Text(text) = &self.source {
            params = params.with("text", ParamValue::Text(text.clone()));
        }
        params
    }
}
