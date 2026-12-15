//! User-controlled author name, used in annotation comments.
//!
//! The author name lives in session preferences, never in the workbook file.  A workbook
//! carries what was written at the time; the session knows who is writing now.

/// The author preference.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuthorPrefs {
    /// Display name used in new comment threads.
    pub name: String,
}

impl AuthorPrefs {
    /// Whether a non-empty author name has been configured.
    pub fn is_set(&self) -> bool {
        !self.name.is_empty()
    }
}
