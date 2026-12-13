//! Crash-recovery copies in per-user application data, separate from normal workbook saves.
//! Scheduling is informed by pinned GridCraft's MIT autosave flow; see ATTRIBUTION.md.
mod record;
pub(crate) mod snapshot;
#[cfg(test)]
mod tests;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};
use vietcell_core::addr::CellAddr;

pub const INTERVAL_SECONDS: u64 = 60;
pub const RETENTION_SECONDS: u64 = 7 * 24 * 60 * 60;
pub const MAX_BYTES: usize = 128 * 1024 * 1024;
pub const MAX_RECORDS: usize = 128;
pub const MAX_DIRECTORY_BYTES: u64 = 512 * 1024 * 1024;
static INSTANCE: AtomicU64 = AtomicU64::new(0);

pub trait Clock: std::fmt::Debug + Send + Sync {
    fn now(&self) -> u64;
}
#[derive(Debug)]
struct SystemClock;
impl Clock for SystemClock {
    fn now(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    pub id: String,
    pub title: String,
    /// Informational only. Recovery never opens, writes or deletes this path.
    pub source: String,
    pub sheet: String,
    pub locale: String,
    pub cell: CellAddr,
    pub recorded_at: u64,
    pub expires_at: u64,
}
impl Info {
    pub fn time_label(&self, vietnamese: bool) -> String {
        i64::try_from(self.recorded_at)
            .ok()
            .and_then(|n| chrono::DateTime::from_timestamp(n, 0))
            .map(|time| {
                time.format(if vietnamese {
                    "%d/%m/%Y %H:%M:%S UTC"
                } else {
                    "%Y-%m-%d %H:%M:%S UTC"
                })
                .to_string()
            })
            .unwrap_or_else(|| self.recorded_at.to_string())
    }
}
#[derive(Debug)]
struct Lease {
    file: Option<File>,
    path: PathBuf,
}
impl Drop for Lease {
    fn drop(&mut self) {
        drop(self.file.take());
        let _ = fs::remove_file(&self.path);
    }
}
#[derive(Debug)]
pub struct Store {
    root: PathBuf,
    owner: String,
    _lease: Arc<Lease>,
    clock: Arc<dyn Clock>,
}
#[derive(Debug, Default)]
pub struct Listing {
    pub records: Vec<Info>,
    pub problems: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct Checkpoint {
    pub info: Info,
    pub(crate) content: Arc<dyn crate::session::content::Content>,
}
fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
        && id
            .rsplit_once('-')
            .is_some_and(|(owner, document)| !owner.is_empty() && !document.is_empty())
}
impl Store {
    pub fn at(root: PathBuf) -> io::Result<Self> {
        Self::with_clock(root, Arc::new(SystemClock))
    }
    pub fn with_clock(root: PathBuf, clock: Arc<dyn Clock>) -> io::Result<Self> {
        let mut directory = fs::DirBuilder::new();
        directory.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            directory.mode(0o700);
        }
        directory.create(&root)?;
        let root = fs::canonicalize(root)?;
        for _ in 0..32 {
            let owner = format!(
                "{:x}-{:x}-{:x}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos(),
                std::process::id(),
                INSTANCE.fetch_add(1, Ordering::Relaxed)
            );
            let path = root.join(format!("{owner}.lock"));
            let file = match OpenOptions::new()
                .read(true)
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => file,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            };
            if let Err(error) = file.try_lock() {
                drop(file);
                let _ = fs::remove_file(&path);
                return Err(io::Error::other(error.to_string()));
            }
            return Ok(Self {
                root,
                owner,
                _lease: Arc::new(Lease {
                    file: Some(file),
                    path,
                }),
                clock,
            });
        }
        Err(io::Error::other("recovery instance identifier collision"))
    }
    pub fn platform_directory() -> io::Result<PathBuf> {
        if let Some(path) = std::env::var_os("VIETCELL_RECOVERY_DIR") {
            let path = PathBuf::from(path);
            return if path.is_absolute() {
                Ok(path)
            } else {
                Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "VIETCELL_RECOVERY_DIR must be an absolute directory",
                ))
            };
        }
        let nonempty = |key| {
            std::env::var_os(key)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        let base = if cfg!(windows) {
            nonempty("LOCALAPPDATA")
        } else if cfg!(target_os = "macos") {
            nonempty("HOME").map(|p| p.join("Library/Application Support"))
        } else {
            nonempty("XDG_DATA_HOME")
                .filter(|p| p.is_absolute())
                .or_else(|| nonempty("HOME").map(|p| p.join(".local/share")))
        };
        base.filter(|p| p.is_absolute())
            .map(|p| p.join("VietCell/recovery"))
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "per-user application data directory is unavailable",
                )
            })
    }
    pub fn directory(&self) -> &Path {
        &self.root
    }
    pub fn now(&self) -> u64 {
        self.clock.now()
    }
    pub(crate) fn key(&self, document: u64) -> String {
        format!("{}-{document:x}", self.owner)
    }
    pub(crate) fn has_record(&self, id: &str) -> bool {
        self.open(id).is_ok()
    }
    fn path(&self, id: &str) -> io::Result<PathBuf> {
        if !valid_id(id) {
            return Err(invalid("invalid recovery record identifier"));
        }
        Ok(self.root.join(format!("{id}.vcr")))
    }
    fn entries(&self) -> io::Result<Vec<(String, PathBuf, u64)>> {
        let mut records = Vec::new();
        for (index, entry) in fs::read_dir(&self.root)?.enumerate() {
            if index >= 4096 {
                return Err(invalid("recovery directory exceeds 4096 entries"));
            }
            let entry = entry?;
            let path = entry.path();
            let Some(id) = path
                .file_stem()
                .and_then(|s| s.to_str())
                .filter(|s| valid_id(s))
            else {
                continue;
            };
            if path.extension().is_none_or(|e| e != "vcr") {
                continue;
            }
            let metadata = fs::symlink_metadata(&path)?;
            if !metadata.file_type().is_file() {
                continue;
            }
            if records.len() >= MAX_RECORDS {
                return Err(invalid("recovery directory exceeds 128 records"));
            }
            records.push((id.to_owned(), path.clone(), metadata.len()));
        }
        Ok(records)
    }
    fn active(&self, id: &str) -> io::Result<bool> {
        self.path(id)?;
        let (owner, _) = id
            .rsplit_once('-')
            .ok_or_else(|| invalid("invalid recovery owner"))?;
        let path = self.root.join(format!("{owner}.lock"));
        match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e),
            Ok(metadata) if !metadata.file_type().is_file() => {
                return Err(invalid("recovery lease is not a regular file"));
            }
            Ok(_) => {}
        }
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        match file.try_lock() {
            Ok(()) => Ok(false),
            Err(fs::TryLockError::WouldBlock) => Ok(true),
            Err(fs::TryLockError::Error(e)) => Err(e),
        }
    }
    fn open(&self, id: &str) -> io::Result<(File, Info, usize)> {
        let path = self.path(id)?;
        let metadata = fs::symlink_metadata(&path)?;
        if !metadata.file_type().is_file() || metadata.len() > MAX_BYTES as u64 + 4 * 8192 + 128 {
            return Err(invalid("invalid recovery record type or size"));
        }
        let mut file = File::open(path)?;
        let (info, length) = record::header(&mut file, id)?;
        if file.stream_position()?.saturating_add(length as u64) != metadata.len() {
            return Err(invalid("truncated recovery record or trailing bytes"));
        }
        Ok((file, info, length))
    }
    pub fn list(&self) -> io::Result<Listing> {
        let mut listing = Listing::default();
        for (id, _, _) in self.entries()? {
            match self.active(&id).and_then(|active| {
                if active {
                    Ok(None)
                } else {
                    self.open(&id).map(|(_, info, _)| Some(info))
                }
            }) {
                Ok(Some(info)) if info.expires_at >= self.now() => listing.records.push(info),
                Ok(_) => {}
                Err(error) => listing.problems.push(format!("{id}: {error}")),
            }
        }
        listing.records.sort_by(|a, b| {
            b.recorded_at
                .cmp(&a.recorded_at)
                .then_with(|| a.id.cmp(&b.id))
        });
        Ok(listing)
    }
    pub(crate) fn read(&self, id: &str) -> io::Result<(Info, Vec<u8>)> {
        if self.active(id)? {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "the recovery document is still open in another session",
            ));
        }
        let (file, info, length) = self.open(id)?;
        if info.expires_at < self.now() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "the recovery record has expired",
            ));
        }
        let mut bytes = Vec::with_capacity(length);
        file.take(length as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() != length {
            return Err(invalid("recovery record changed during reading"));
        }
        Ok((info, bytes))
    }
    pub(crate) fn write(&self, info: &Info, bytes: &[u8]) -> io::Result<()> {
        let path = self.path(&info.id)?;
        let encoded = record::encode(info, bytes)?;
        let entries = self.entries()?;
        if entries.len() >= MAX_RECORDS && !entries.iter().any(|(id, _, _)| id == &info.id) {
            return Err(invalid("recovery directory exceeds 128 records"));
        }
        let total = entries
            .iter()
            .filter(|(id, _, _)| id != &info.id)
            .fold(0u64, |n, (_, _, size)| n.saturating_add(*size));
        if total.saturating_add(encoded.len() as u64) > MAX_DIRECTORY_BYTES {
            return Err(invalid("recovery directory exceeds 512 MiB"));
        }
        if fs::symlink_metadata(&path).is_ok_and(|m| !m.file_type().is_file()) {
            return Err(invalid("recovery record is not a regular file"));
        }
        crate::cmd::file::atomic_write_private(&path, &encoded)
    }
    pub(crate) fn defer(&self, id: &str) -> io::Result<()> {
        let (mut info, bytes) = self.read(id)?;
        info.expires_at = record::retained_until(self.now());
        self.write(&info, &bytes)
    }
    /// Transfer a validated inactive copy without needing a spare quota slot or duplicating it.
    pub(crate) fn claim(&self, previous: &str, next: &str) -> io::Result<Info> {
        if self.active(previous)? {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "the recovery document is still open in another session",
            ));
        }
        let (file, mut info, _) = self.open(previous)?;
        drop(file);
        if info.expires_at < self.now() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "the recovery record has expired",
            ));
        }
        let destination = self.path(next)?;
        match fs::symlink_metadata(&destination) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "the recovery destination already exists",
                ));
            }
        }
        fs::rename(self.path(previous)?, destination)?;
        info.id = next.to_owned();
        Ok(info)
    }
    pub(crate) fn remove(&self, id: &str) -> io::Result<()> {
        let path = self.path(id)?;
        match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e),
            Ok(metadata) if !metadata.file_type().is_file() => {
                return Err(invalid("recovery record is not a regular file"));
            }
            Ok(_) => {}
        }
        fs::remove_file(path)
    }
    pub(crate) fn prune(&self) -> io::Result<usize> {
        let mut removed = 0;
        for (id, _, _) in self.entries()? {
            if !matches!(self.active(&id), Ok(false)) {
                continue;
            }
            if let Ok((_, info, _)) = self.open(&id)
                && info.expires_at < self.now()
                && self.remove(&id).is_ok()
            {
                removed += 1;
            }
        }
        Ok(removed)
    }
    pub(crate) fn info(
        &self,
        id: String,
        title: String,
        source: String,
        selection: &crate::session::Selection,
        locale: String,
    ) -> Info {
        Info {
            id,
            title,
            source,
            sheet: selection.sheet.clone(),
            cell: selection.active_cell,
            locale,
            recorded_at: self.now(),
            expires_at: record::retained_until(self.now()),
        }
    }
}
