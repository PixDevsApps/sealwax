//! Writes a backup while Sealwax runs (ADR-036): holds the raw messages in place, copies the
//! store's tables, and writes both with the settings into one encrypted file. Blocks from start
//! to end; [`start`] gives it a thread.
//!
//! The file is written beside the target as `<name>.part` and renamed once it is whole and on
//! the disk, so the target is the old file or the whole new one. Whatever stops an export, a
//! crash too, leaves at most that unfinished file, which can't be opened, and a copy of the
//! store in the data folder, which the next export and [`clear_leftovers`] remove.

use super::archive::ArchiveWriter;
use super::seal::{self, Passphrase, Sealed};
use super::settings::{self, Files};
use crate::blobs::BlobStore;
use crate::cancel::Cancel;
use crate::store::copy::{Copied, copy_store};
use crate::store::{SCHEMA_VERSION, StoreError};
use crate::xdg::{SealwaxDirs, ensure_private_dir};
use sealwax_domain::accounts_file;
use sealwax_domain::backup::{EntryPath, FORMAT, Manifest, ManifestAccount, SettingsFile};
use sealwax_domain::model::BlobKey;
use std::ffi::{CString, OsString};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, BufWriter, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Where the copy of the store is while a backup is made, in the data folder.
const STAGING_DIR: &str = "backup-tmp";
const PART: &str = ".part";
const AGE_MAGIC: &[u8] = b"age-encryption.org/";
const WRITE_BUFFER: usize = 1024 * 1024;
/// How often [`start`] reports progress.
const REPORT_EVERY: Duration = Duration::from_millis(100);

/// What to back up, and where to.
pub struct Request {
    pub dirs: SealwaxDirs,
    /// The running app's blob store or a clone of it: another one wouldn't hold its removals.
    pub blobs: BlobStore,
    /// A file there is replaced.
    pub target: PathBuf,
    pub passphrase: Passphrase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// Copying the store, for which there is no measure.
    Copying,
    /// Bytes read into the backup, of all there are.
    Writing { done: u64, total: u64 },
    /// Waiting for the disk, which takes long on a slow one. Cancelling works again after it.
    Finishing,
}

/// A finished backup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Exported {
    /// The file's size.
    pub bytes: u64,
    pub messages: u64,
    /// The raw messages and attachments written.
    pub blobs: u64,
    /// Those the store names whose file is gone or can't be read.
    pub missing: u64,
    /// Those written although their bytes aren't the ones that were stored.
    pub damaged: u64,
    /// Files in the signatures folder no signature could use, left out.
    pub skipped_signatures: u64,
}

/// Why there is no backup. The texts are for the log and name no file; the window has its own.
#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("cancelled")]
    Cancelled,
    #[error("another backup is being made")]
    Busy,
    /// `needed` is about what the backup, or the copy of the store in the data folder, takes.
    #[error("not enough free space ({place:?})")]
    NoSpace { place: Place, needed: u64 },
    /// FAT32 ends at 4 GiB.
    #[error("the disk doesn't take files this large")]
    TooLargeForDisk,
    #[error("a settings file can't be read: {error}")]
    Settings { file: EntryPath, error: io::Error },
    #[error("the store can't be copied: {0}")]
    Store(StoreError),
    /// The name the unfinished file would have is taken by a file that isn't a backup's.
    #[error("a file is in the way of the unfinished backup")]
    InTheWay,
    #[error("the backup can't be written: {0}")]
    Target(io::Error),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Sealwax's own data folder.
    Data,
    /// The folder the backup goes to.
    Target,
}

/// An export on its way.
pub struct Export {
    pub cancel: Cancel,
    /// The latest progress, when asked for often enough.
    pub progress: async_channel::Receiver<Progress>,
    /// One result.
    pub done: async_channel::Receiver<Result<Exported, ExportError>>,
}

/// Makes a backup on a thread of its own. Dropping the [`Export`] doesn't stop it.
pub fn start(request: Request) -> io::Result<Export> {
    let cancel = Cancel::default();
    let (progress_to, progress) = async_channel::bounded(1);
    let (done_to, done) = async_channel::bounded(1);
    let watched = cancel.clone();
    std::thread::Builder::new()
        .name("sealwax-backup".into())
        .spawn(move || {
            let mut last: Option<Instant> = None;
            let result = run(&request, &watched, &mut |progress| {
                let writing = matches!(progress, Progress::Writing { .. });
                if !writing || last.is_none_or(|at| at.elapsed() >= REPORT_EVERY) {
                    last = Some(Instant::now());
                    let _ = progress_to.force_send(progress);
                }
            });
            match &result {
                Ok(exported) => tracing::info!(?exported, "backup written"),
                Err(ExportError::Cancelled) => tracing::info!("backup cancelled"),
                Err(error) => tracing::warn!(%error, "backup failed"),
            }
            let _ = done_to.send_blocking(result);
        })?;
    Ok(Export {
        cancel,
        progress,
        done,
    })
}

/// Removes what a crashed export left in the data folder; nothing while one runs.
pub fn clear_leftovers(dirs: &SealwaxDirs) {
    if dirs.data.join(STAGING_DIR).exists()
        && let Err(error) = Staging::new(dirs)
        && !matches!(error, ExportError::Busy)
    {
        tracing::warn!(%error, "a backup's leftovers couldn't be removed");
    }
}

/// Makes a backup. `progress` is called often, and at least once per file.
pub fn run(
    request: &Request,
    cancel: &Cancel,
    progress: &mut dyn FnMut(Progress),
) -> Result<Exported, ExportError> {
    run_with(request, cancel, progress, seal::seal)
}

/// Like [`run`], with a lock that takes no time, for tests.
#[cfg(any(test, feature = "test-support"))]
pub fn run_lightly(
    request: &Request,
    cancel: &Cancel,
    progress: &mut dyn FnMut(Progress),
) -> Result<Exported, ExportError> {
    run_with(request, cancel, progress, seal::seal_lightly)
}

type Output = BufWriter<File>;
type Seal = fn(Output, &Passphrase) -> io::Result<Sealed<Output>>;

fn run_with(
    request: &Request,
    cancel: &Cancel,
    progress: &mut dyn FnMut(Progress),
    seal: Seal,
) -> Result<Exported, ExportError> {
    let result = export(request, cancel, progress, seal);
    // A cancelled step fails in its own way.
    match result {
        Err(_) if cancel.is_cancelled() => Err(ExportError::Cancelled),
        result => result,
    }
}

fn export(
    request: &Request,
    cancel: &Cancel,
    progress: &mut dyn FnMut(Progress),
    seal: Seal,
) -> Result<Exported, ExportError> {
    let dirs = &request.dirs;
    let staging = Staging::new(dirs)?;
    // Before the long work, so a target that can't be written is known at once.
    let part = Part::create(&request.target)?;
    progress(Progress::Copying);
    // Held before the copy reads, so every file its rows name is there until it is written.
    let hold = request.blobs.hold();
    let copy = staging.dir.join("store.sqlite");
    let copied =
        copy_store(&dirs.store_file(), &copy, cancel).map_err(|error| copy_error(error, dirs))?;
    let Files { files, skipped } =
        settings::gather(dirs).map_err(|(file, error)| ExportError::Settings { file, error })?;

    let sizes: Vec<(BlobKey, Option<u64>)> = copied
        .blobs
        .iter()
        .map(|key| (*key, size(&request.blobs.path(key))))
        .collect();
    stop_if(cancel)?;
    let mut store = File::open(&copy).map_err(|error| ExportError::Store(error.into()))?;
    let store_size = store
        .metadata()
        .map_err(|error| ExportError::Store(error.into()))?
        .len();
    let present = || sizes.iter().filter_map(|(_, size)| *size);
    let total = files.values().map(|file| file.len() as u64).sum::<u64>()
        + store_size
        + present().sum::<u64>();
    let manifest = Manifest {
        format: FORMAT,
        sealwax: env!("CARGO_PKG_VERSION").to_owned(),
        schema: SCHEMA_VERSION as u32,
        created: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs()),
        accounts: accounts(&files, &copied),
        messages: copied.messages,
        blobs: present().count() as u64,
        bytes: total,
    };
    let needed = file_size(total, files.len() as u64 + manifest.blobs);
    if part.folder_space().is_some_and(|free| free < needed) {
        return Err(ExportError::NoSpace {
            place: Place::Target,
            needed,
        });
    }

    let failed = |error: io::Error| target_error(error, needed);
    let mut written = Watched {
        cancel,
        progress,
        done: 0,
        total,
    };
    let output = BufWriter::with_capacity(WRITE_BUFFER, part.file.try_clone().map_err(failed)?);
    let sealed = seal(output, &request.passphrase).map_err(failed)?;
    let mut archive = ArchiveWriter::new(sealed, &manifest).map_err(failed)?;
    let mut exported = Exported {
        messages: copied.messages,
        skipped_signatures: skipped,
        ..Exported::default()
    };
    for (path, bytes) in files {
        let size = bytes.len() as u64;
        archive
            .file(path, size, &mut written.reading(&bytes[..]))
            .map_err(failed)?;
    }
    archive
        .file(
            EntryPath::Store,
            store_size,
            &mut written.reading(&mut store),
        )
        .map_err(failed)?;
    drop(store);
    // Its space may be the target's; its lock stays until the end.
    if let Err(error) = staging.remove() {
        tracing::warn!(%error, "a backup's copy of the store couldn't be removed yet");
    }
    for (key, size) in sizes {
        stop_if(cancel)?;
        // Read whole before its header is written, so a file the disk can't read is one message
        // less and not the end of the backup. One that has grown since isn't a stored message.
        let bytes = size.and_then(|size| {
            let bytes = request.blobs.get(&key).ok()?;
            (bytes.len() as u64 <= size).then_some(bytes)
        });
        let Some(bytes) = bytes else {
            archive.missing(key);
            exported.missing += 1;
            continue;
        };
        let intact = archive
            .blob(key, bytes.len() as u64, &mut written.reading(&bytes[..]))
            .map_err(failed)?;
        exported.blobs += 1;
        exported.damaged += u64::from(!intact);
    }
    drop(hold);
    (written.progress)(Progress::Finishing);
    let mut output = archive.finish().and_then(Sealed::finish).map_err(failed)?;
    output.flush().map_err(failed)?;
    part.file.sync_all().map_err(failed)?;
    exported.bytes = part.file.metadata().map_err(failed)?.len();
    stop_if(cancel)?;
    part.finish(&request.target).map_err(failed)?;
    Ok(exported)
}

fn stop_if(cancel: &Cancel) -> Result<(), ExportError> {
    if cancel.is_cancelled() {
        Err(ExportError::Cancelled)
    } else {
        Ok(())
    }
}

fn size(path: &Path) -> Option<u64> {
    let metadata = fs::metadata(path).ok()?;
    metadata.is_file().then_some(metadata.len())
}

/// The accounts as `accounts.toml` has them, else as the store does.
fn accounts(
    files: &std::collections::BTreeMap<EntryPath, Vec<u8>>,
    copied: &Copied,
) -> Vec<ManifestAccount> {
    let listed = files
        .get(&EntryPath::Settings(SettingsFile::Accounts))
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .and_then(|text| accounts_file::parse(text).ok());
    match listed {
        Some(listed) => listed
            .iter()
            .map(|account| ManifestAccount {
                name: shown(account.title()),
                address: shown(&account.address),
                incoming: shown(&account.incoming.host),
                outgoing: shown(&account.smtp.host),
            })
            .collect(),
        None => copied
            .accounts
            .iter()
            .map(|(name, address)| ManifestAccount {
                name: shown(name),
                address: shown(address),
                incoming: String::new(),
                outgoing: String::new(),
            })
            .collect(),
    }
}

/// `text` without control characters, which a manifest can't have.
fn shown(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// About how large a backup of `bytes` in `files` files is: a tar header and padding for each,
/// 16 bytes for every 64 KiB encrypted, and room for the manifest and the end record.
fn file_size(bytes: u64, files: u64) -> u64 {
    let tar = bytes + files * 1024 + WRITE_BUFFER as u64;
    tar + tar / (64 * 1024) * 16
}

fn target_error(error: io::Error, needed: u64) -> ExportError {
    match error.kind() {
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => ExportError::NoSpace {
            place: Place::Target,
            needed,
        },
        io::ErrorKind::FileTooLarge => ExportError::TooLargeForDisk,
        _ => ExportError::Target(error),
    }
}

fn copy_error(error: StoreError, dirs: &SealwaxDirs) -> ExportError {
    let full = match &error {
        StoreError::Sqlite(error) => {
            error.sqlite_error_code() == Some(rusqlite::ErrorCode::DiskFull)
        }
        StoreError::Io(error) => error.kind() == io::ErrorKind::StorageFull,
        _ => false,
    };
    if full {
        ExportError::NoSpace {
            place: Place::Data,
            needed: size(&dirs.store_file()).unwrap_or_default(),
        }
    } else {
        ExportError::Store(error)
    }
}

/// Reports what is read and stops when asked.
struct Watched<'a> {
    cancel: &'a Cancel,
    progress: &'a mut dyn FnMut(Progress),
    done: u64,
    total: u64,
}

impl<'a> Watched<'a> {
    fn reading<'b, R>(&'b mut self, input: R) -> WatchedRead<'a, 'b, R> {
        WatchedRead {
            input,
            watched: self,
        }
    }
}

struct WatchedRead<'a, 'b, R> {
    input: R,
    watched: &'b mut Watched<'a>,
}

impl<R: Read> Read for WatchedRead<'_, '_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.watched.cancel.is_cancelled() {
            // Not `Interrupted`, which means "try again".
            return Err(io::Error::other("cancelled"));
        }
        let read = self.input.read(buffer)?;
        self.watched.done += read as u64;
        (self.watched.progress)(Progress::Writing {
            done: self.watched.done,
            total: self.watched.total,
        });
        Ok(read)
    }
}

/// The folder the store is copied to, emptied when taken and removed when dropped.
struct Staging {
    dir: PathBuf,
    /// The data folder's lock, which says that one export runs. A crash lets go of it.
    _lock: File,
}

impl Staging {
    fn new(dirs: &SealwaxDirs) -> Result<Staging, ExportError> {
        let lock = File::open(&dirs.data).map_err(|error| ExportError::Store(error.into()))?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(ExportError::Busy),
            Err(TryLockError::Error(error)) => return Err(ExportError::Store(error.into())),
        }
        let staging = Staging {
            dir: dirs.data.join(STAGING_DIR),
            _lock: lock,
        };
        staging
            .remove()
            .and_then(|()| ensure_private_dir(&staging.dir))
            .map_err(|error| copy_error(error.into(), dirs))?;
        Ok(staging)
    }

    fn remove(&self) -> io::Result<()> {
        match fs::remove_dir_all(&self.dir) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        if let Err(error) = self.remove() {
            tracing::warn!(%error, "a backup's copy of the store couldn't be removed");
        }
    }
}

/// The unfinished backup beside its target, removed when dropped unless it was finished.
struct Part {
    path: PathBuf,
    file: File,
    finished: bool,
}

impl Part {
    fn create(target: &Path) -> Result<Part, ExportError> {
        let name = target.file_name().filter(|_| !target.is_dir());
        let Some(name) = name else {
            return Err(ExportError::Target(io::ErrorKind::IsADirectory.into()));
        };
        let mut part = OsString::from(name);
        part.push(PART);
        let path = target.with_file_name(part);
        if let Ok(there) = fs::symlink_metadata(&path) {
            if !there.is_file() || !is_unfinished(&path) {
                return Err(ExportError::InTheWay);
            }
            fs::remove_file(&path).map_err(ExportError::Target)?;
        }
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .map_err(|error| target_error(error, 0))?;
        Ok(Part {
            path,
            file,
            finished: false,
        })
    }

    /// The free bytes where the file is, when the file system says.
    fn folder_space(&self) -> Option<u64> {
        free_space(self.path.parent()?)
    }

    /// Gives the whole, synced file its name.
    fn finish(mut self, target: &Path) -> io::Result<()> {
        fs::rename(&self.path, target)?;
        self.finished = true;
        // Not every file system can sync a folder, and the file itself is safe already.
        if let Some(folder) = target.parent()
            && let Err(error) = File::open(or_here(folder)).and_then(|folder| folder.sync_all())
        {
            tracing::info!(%error, "a backup's folder couldn't be synced");
        }
        Ok(())
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        if !self.finished
            && let Err(error) = fs::remove_file(&self.path)
        {
            tracing::warn!(%error, "an unfinished backup couldn't be removed");
        }
    }
}

/// Whether the file is what a crashed export leaves: nothing yet, or the start of an age file.
fn is_unfinished(path: &Path) -> bool {
    let mut start = Vec::new();
    let read =
        File::open(path).and_then(|file| file.take(AGE_MAGIC.len() as u64).read_to_end(&mut start));
    read.is_ok() && (start.is_empty() || start == AGE_MAGIC)
}

/// A relative name's folder is "", which can't be opened.
fn or_here(folder: &Path) -> &Path {
    if folder.as_os_str().is_empty() {
        Path::new(".")
    } else {
        folder
    }
}

/// The bytes this user can still write to `folder`'s file system, when it says: some network and
/// portal file systems give all zeros.
fn free_space(folder: &Path) -> Option<u64> {
    let path = CString::new(or_here(folder).as_os_str().as_bytes()).ok()?;
    // SAFETY: statvfs is plain integers, for which all zeros is a value.
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `path` ends in a NUL and `stats` is a statvfs to write to; both outlive the call.
    let result = unsafe { libc::statvfs(path.as_ptr(), &mut stats) };
    (result == 0 && stats.f_blocks > 0)
        .then(|| (stats.f_bavail as u64).saturating_mul(stats.f_frsize as u64))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::unit_tests::scratch;

    #[test]
    fn errors_of_the_disk_have_their_own_names() {
        let error = |code| target_error(io::Error::from_raw_os_error(code), 7);
        for code in [libc::ENOSPC, libc::EDQUOT] {
            assert!(matches!(
                error(code),
                ExportError::NoSpace {
                    place: Place::Target,
                    needed: 7
                }
            ));
        }
        assert!(matches!(error(libc::EFBIG), ExportError::TooLargeForDisk));
        assert!(matches!(error(libc::EIO), ExportError::Target(_)));
        let full = rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(13), None);
        let dirs = SealwaxDirs::under(Path::new("/nonexistent"));
        assert!(matches!(
            copy_error(full.into(), &dirs),
            ExportError::NoSpace {
                place: Place::Data,
                ..
            }
        ));
        assert!(free_space(Path::new("")).is_some_and(|free| free > 0));
        assert_eq!(free_space(Path::new("/nonexistent")), None);
    }

    /// A download by the same name must survive.
    #[test]
    fn only_an_unfinished_backup_is_replaced() {
        let dir = scratch();
        let target = dir.path().join("mail.backup");
        let part = dir.path().join("mail.backup.part");
        for leftover in [&b""[..], b"age-encryption.org/v1\n-> "] {
            fs::write(&part, leftover).unwrap();
            drop(Part::create(&target).unwrap());
            assert!(!part.exists());
        }
        fs::write(&part, "another program's").unwrap();
        assert!(matches!(Part::create(&target), Err(ExportError::InTheWay)));
        assert_eq!(fs::read(&part).unwrap(), b"another program's");
        assert!(matches!(
            Part::create(dir.path()),
            Err(ExportError::Target(_))
        ));
        assert!(Part::create(&dir.path().join("gone/x")).is_err());
    }
}
