//! Close decisions are explicit, independent of the toolkit and of actual file I/O.

use vietcell_i18n::t;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseDecision {
    Cancel,
    Discard,
}

pub const DISCARD_REQUIRED: &str =
    t!("Unsaved changes require an explicit discard or cancel decision");

impl super::Session {
    /// Interface-only close entry: dirty documents request a decision; execution never blocks.
    pub fn request_close(&mut self, id: super::DocumentId) -> crate::cmd::CommandOutcome {
        use crate::cmd::{CommandOutcome, ParamValues, UiRequest};
        let Some(document) = self.document(id) else {
            return CommandOutcome::failed(t!("The requested document is not open"));
        };
        if !document.is_modified() {
            return self.execute_for(id, "document.close", ParamValues::new());
        }
        let Some(spec) = self.registry().find("document.close") else {
            return CommandOutcome::failed(t!("The close command is unavailable"));
        };
        let mut result = CommandOutcome::failed(DISCARD_REQUIRED);
        result.ui_request = Some(UiRequest::Dialog {
            command: "document.close".to_owned(),
            title: t!("Discard unsaved changes?"),
            params: spec.params.to_vec(),
        });
        result
    }
}
