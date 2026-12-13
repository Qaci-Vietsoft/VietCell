//! Already-open activation and read-only source protection adapt GridCraft's MIT file flow.
//! Copyright (c) 2026 ArtCraft Team and the GridCraft contributors. See ATTRIBUTION.md.
use super::*;

pub(crate) const READ_ONLY_REQUIRED: &str =
    t!("The file is locked or read-only. Open a read-only copy or choose another file.");
/// Probe without waiting for another process or changing bytes. The handle releases its lock.
pub(super) fn requires_read_only(path: &Path) -> std::io::Result<bool> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(if metadata.is_dir() {
            std::io::ErrorKind::IsADirectory.into()
        } else {
            std::io::Error::other("source is not a regular file")
        });
    }
    if metadata.permissions().readonly() {
        return Ok(true);
    }
    let file = match OpenOptions::new().read(true).write(true).open(path) {
        Ok(file) => file,
        Err(error)
            if error.kind() == std::io::ErrorKind::PermissionDenied
                || (cfg!(windows) && matches!(error.raw_os_error(), Some(32 | 33))) =>
        {
            return Ok(true);
        }
        Err(error) => return Err(error),
    };
    match file.try_lock() {
        Ok(()) => Ok(false),
        Err(fs::TryLockError::WouldBlock) => Ok(true),
        Err(fs::TryLockError::Error(error)) => Err(error),
    }
}
pub(super) fn identity(path: &Path) -> std::io::Result<PathBuf> {
    fs::canonicalize(path)
}
pub(super) fn is_source(path: &Path, source: &Path) -> bool {
    identity(path)
        .or_else(|error| {
            if error.kind() != std::io::ErrorKind::NotFound {
                return Err(error);
            }
            let parent = path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."));
            let name = path.file_name().ok_or(error)?;
            identity(parent).map(|parent| parent.join(name))
        })
        .is_ok_and(|path| path == source)
}
