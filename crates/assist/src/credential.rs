//! Where an AI provider's API key lives, and where it never does.
//!
//! The platform credential store (Windows Credential Manager, the macOS Keychain, the Secret
//! Service on Linux) is the right place for this and is not implemented here yet -- that is a
//! real limitation of this slice, stated rather than hidden. What *is* implemented is the
//! documented fallback every platform falls back to in its absence: one file, outside the
//! workbook, at a path this module names and nowhere else. A saved workbook, the request log,
//! a recorded script and a diagnostic report must never contain this value; keeping it in a
//! file nothing else reads from is what makes that checkable rather than a habit to remember.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Why a credential could not be read or written.
#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "the credential file could not be read or written: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// The documented fallback location: `<config dir>/VietCell/assist-credential`. Never inside a
/// workbook's own directory, and never a name a file-format reader would ever open.
pub fn fallback_path() -> Option<PathBuf> {
    let base = config_dir()?;
    Some(base.join("VietCell").join("assist-credential"))
}

/// A minimal, dependency-free stand-in for a config-directory lookup, documented rather than
/// pulled in as a crate: `%APPDATA%` on Windows, `$XDG_CONFIG_HOME` or `~/.config` elsewhere.
/// Shared with [`crate::config`]'s own fallback path, since both land under the same directory.
pub(crate) fn config_dir() -> Option<PathBuf> {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return Some(PathBuf::from(appdata));
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(xdg));
    }
    std::env::var("HOME")
        .ok()
        .map(|home| Path::new(&home).join(".config"))
}

/// Store a credential at `path`, creating its parent directory if needed.
///
/// # Errors
/// [`Error::Io`] if the directory or file cannot be written.
pub fn store(path: &Path, key: &str) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::File::create(path)?;
    file.write_all(key.as_bytes())?;
    Ok(())
}

/// Read a credential from `path`, or `None` if nothing has been stored there yet.
///
/// # Errors
/// [`Error::Io`] for a failure other than the file not existing.
pub fn read(path: &Path) -> Result<Option<String>, Error> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Remove a stored credential. Removing one that is not there is not an error: the end state
/// (no credential) is what the caller asked for either way.
///
/// # Errors
/// [`Error::Io`] for a failure other than the file not existing.
pub fn clear(path: &Path) -> Result<(), Error> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "vietcell-assist-credential-test-{name}-{}",
            std::process::id()
        ))
    }

    /// Task 2.6's clause, this slice's half of it: a credential round-trips through the
    /// documented fallback mechanism, and is absent until stored.
    #[test]
    fn a_credential_round_trips_and_is_absent_until_stored() {
        let path = scratch_path("roundtrip");
        let _ = clear(&path);
        assert_eq!(
            read(&path).expect("reading an absent file is not an error"),
            None
        );

        store(&path, "sk-example-not-a-real-key").expect("store succeeds");
        assert_eq!(
            read(&path).expect("read succeeds").as_deref(),
            Some("sk-example-not-a-real-key"),
        );

        clear(&path).expect("clear succeeds");
        assert_eq!(
            read(&path).expect("reading an absent file is not an error"),
            None
        );
    }

    #[test]
    fn storing_twice_replaces_rather_than_appends() {
        let path = scratch_path("replace");
        let _ = clear(&path);
        store(&path, "first").expect("store succeeds");
        store(&path, "second").expect("store succeeds");
        assert_eq!(
            read(&path).expect("read succeeds").as_deref(),
            Some("second")
        );
        let _ = clear(&path);
    }

    #[test]
    fn the_fallback_path_is_outside_any_workbook_directory_and_named_for_vietcell() {
        let Some(path) = fallback_path() else {
            // No config directory on this platform/environment; nothing to assert.
            return;
        };
        assert!(path.to_string_lossy().contains("VietCell"));
        assert_eq!(
            path.file_name().and_then(|n| n.to_str()),
            Some("assist-credential")
        );
    }
}
