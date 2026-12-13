//! Native paths stay native; the filesystem decides case sensitivity and length support.
use super::*;
use std::io::ErrorKind;

fn shown(path: &Path) -> String {
    let path = path.to_string_lossy();
    let mut shown = String::new();
    for c in path.chars().take(1024) {
        if c.is_control() {
            shown.extend(c.escape_debug());
        } else {
            shown.push(c);
        }
    }
    if path.chars().nth(1024).is_some() {
        shown.push('…');
    }
    shown
}
#[cfg(any(windows, test))]
fn invalid_windows_name(name: &std::ffi::OsStr) -> bool {
    let bytes = name.as_encoded_bytes();
    if bytes.iter().any(|b| *b < 32 || b"<>:\"|?*".contains(b))
        || matches!(bytes.last(), Some(b'.' | b' '))
    {
        return true;
    }
    let Some(name) = name.to_str() else {
        return false;
    };
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ((stem.starts_with("COM") || stem.starts_with("LPT"))
        && stem.len() == 4
        && stem
            .as_bytes()
            .get(3)
            .is_some_and(|b| (b'1'..=b'9').contains(b)))
}
pub(super) fn validate(path: &Path) -> Result<(), Outcome> {
    let reason = if path.as_os_str().as_encoded_bytes().contains(&0) {
        Some(t!("File path contains a NUL character: {path}"))
    } else if path.file_name().is_none() {
        Some(t!("Choose a file name instead of a directory: {path}"))
    } else {
        #[cfg(windows)]
        {
            if path.components().any(
                |c| matches!(c,std::path::Component::Normal(name) if invalid_windows_name(name)),
            ) {
                return Err(Outcome::failed_with(
                    t!("The file name is invalid on this platform: {path}"),
                    [("path", shown(path))],
                ));
            }
        }
        None
    };
    match reason {
        Some(reason) => Err(Outcome::failed_with(reason, [("path", shown(path))])),
        None => Ok(()),
    }
}
pub(super) fn failure(path: &Path, error: std::io::Error) -> Outcome {
    let reason = match error.kind() {
        ErrorKind::InvalidFilename => {
            t!("The file name is invalid or exceeds the filesystem limit: {path}")
        }
        ErrorKind::InvalidInput => t!("File path is invalid for this platform: {path}"),
        ErrorKind::NotFound => t!("File or parent directory does not exist: {path}"),
        ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => {
            t!("Permission denied or read-only path: {path}")
        }
        ErrorKind::IsADirectory | ErrorKind::NotADirectory => {
            t!("A file or directory component has the wrong type: {path}")
        }
        _ => {
            return Outcome::failed_with(
                t!("File operation failed for {path}: {detail}"),
                [("path", shown(path)), ("detail", error.to_string())],
            );
        }
    };
    Outcome::failed_with(reason, [("path", shown(path))])
}
/// The target must resolve already, and its requested spelling must be absent from the actual
/// directory listing. This handles case-sensitive directories on Windows and folded Unix mounts.
pub(super) fn case_collision(path: &Path) -> std::io::Result<Option<PathBuf>> {
    match fs::metadata(path) {
        Ok(_) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    }
    let Some(name) = path.file_name() else {
        return Ok(None);
    };
    let Some(text) = name.to_str() else {
        return Ok(None);
    };
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let folded = text.to_lowercase();
    let mut candidate = None;
    for entry in fs::read_dir(parent)? {
        let entry = entry?;
        if entry.file_name() == name {
            return Ok(None);
        }
        if entry
            .file_name()
            .to_str()
            .is_some_and(|n| n.to_lowercase() == folded)
        {
            candidate = Some(entry.path());
        }
    }
    Ok(candidate)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_filename_rules_allow_vietnamese_and_refuse_devices_and_illegal_components() {
        for name in [
            "CON.xlsx",
            "prn",
            "NUL.txt",
            "com1.data",
            "LPT9.xlsx",
            "bad?.xlsx",
            "tail.",
            "tail ",
            "tab\t.xlsx",
        ] {
            assert!(invalid_windows_name(std::ffi::OsStr::new(name)), "{name}");
        }
        for name in [
            "Điểm Nguyễn Thị Ánh.xlsx",
            "COM10.xlsx",
            "Console.xlsx",
            "LPT0.xlsx",
        ] {
            assert!(!invalid_windows_name(std::ffi::OsStr::new(name)), "{name}");
        }
    }
}
