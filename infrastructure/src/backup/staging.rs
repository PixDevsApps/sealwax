//! The private folder a backup is prepared in, inside Sealwax's data folder so that it has the
//! data's file system and permissions, and what both directions ask of that file system.

use crate::store::StoreError;
use crate::xdg::{SealwaxDirs, ensure_private_dir};
use std::ffi::CString;
use std::fs::{self, File, TryLockError};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// A folder of its own, emptied when taken and removed when dropped.
pub(super) struct Staging {
    pub(super) dir: PathBuf,
    /// The data folder's lock, which says that one backup is made or read. A crash lets go of
    /// it.
    _lock: File,
}

#[derive(Debug)]
pub(super) enum StagingError {
    /// Another backup is being made or read.
    Busy,
    Io(io::Error),
}

impl From<io::Error> for StagingError {
    fn from(error: io::Error) -> StagingError {
        StagingError::Io(error)
    }
}

impl Staging {
    pub(super) fn new(dirs: &SealwaxDirs, name: &str) -> Result<Staging, StagingError> {
        ensure_private_dir(&dirs.data)?;
        let lock = File::open(&dirs.data)?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(StagingError::Busy),
            Err(TryLockError::Error(error)) => return Err(error.into()),
        }
        let staging = Staging {
            dir: dirs.data.join(name),
            _lock: lock,
        };
        staging.remove()?;
        ensure_private_dir(&staging.dir)?;
        Ok(staging)
    }

    /// Removes the folder, when its space is needed before the lock can go.
    pub(super) fn remove(&self) -> io::Result<()> {
        match fs::remove_dir_all(&self.dir) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        if let Err(error) = self.remove() {
            tracing::warn!(%error, "a backup's private folder couldn't be removed");
        }
    }
}

/// Removes the folder `name` that a crash left; nothing while a backup is made or read.
pub(super) fn clear(dirs: &SealwaxDirs, name: &str) {
    if dirs.data.join(name).exists()
        && let Err(StagingError::Io(error)) = Staging::new(dirs, name)
    {
        tracing::warn!(%error, "a backup's leftovers couldn't be removed");
    }
}

/// A relative name's folder is "", which can't be opened.
pub(super) fn or_here(folder: &Path) -> &Path {
    if folder.as_os_str().is_empty() {
        Path::new(".")
    } else {
        folder
    }
}

/// The bytes this user can still write to `folder`'s file system, when it says: some network and
/// portal file systems give all zeros.
pub(super) fn free_space(folder: &Path) -> Option<u64> {
    let path = CString::new(or_here(folder).as_os_str().as_bytes()).ok()?;
    // SAFETY: statvfs is plain integers, for which all zeros is a value.
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `path` ends in a NUL and `stats` is a statvfs to write to; both outlive the call.
    let result = unsafe { libc::statvfs(path.as_ptr(), &mut stats) };
    (result == 0 && stats.f_blocks > 0)
        .then(|| (stats.f_bavail as u64).saturating_mul(stats.f_frsize as u64))
}

/// Whether the disk took no more.
pub(super) fn is_full(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded
    )
}

/// Whether the store's step failed because the disk took no more.
pub(super) fn store_is_full(error: &StoreError) -> bool {
    match error {
        StoreError::Sqlite(error) => {
            error.sqlite_error_code() == Some(rusqlite::ErrorCode::DiskFull)
        }
        StoreError::Io(error) => is_full(error),
        _ => false,
    }
}
