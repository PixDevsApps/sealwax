//! Reads a backup into a private folder of the data folder and makes a whole new profile of it
//! there, checked and ready to be moved into place (ADR-036). Blocks from start to end;
//! [`start`] gives it a thread. Nothing outside that folder is written, read as settings or
//! connected to, and whatever stops it, a crash too, leaves at most the folder, which the next
//! one and [`super::clear_leftovers`] remove.
//!
//! The backup is untrusted input. Its files get the names [`EntryPath`] gives them, its
//! database is rebuilt (`store::restore`), and its settings go through their ordinary parsers.

use super::ReadError;
use super::archive::ArchiveReader;
use super::seal::{self, Passphrase};
use super::settings::{self, Settings};
use super::staging::{Staging, StagingError, free_space, is_full, store_is_full};
use crate::cancel::Cancel;
use crate::store::restore::{self as store, Files, RebuildError};
use crate::store::{SCHEMA_VERSION, StoreError};
use crate::xdg::SealwaxDirs;
use sealwax_domain::account::AccountSettings;
use sealwax_domain::backup::{EntryPath, SettingsFile};
use sealwax_domain::config::FileError;
use sealwax_domain::model::BlobKey;
use sealwax_domain::open_with::OpenWith;
use std::collections::BTreeSet;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Where a backup is unpacked, in the data folder.
pub(super) const STAGING_DIR: &str = "restore";
/// The backup's own database, until the new one is made from it.
const UNTRUSTED: &str = "untrusted.sqlite";
const READ_BUFFER: usize = 1024 * 1024;
const WRITE_BUFFER: usize = 128 * 1024;
/// What a small file takes on the disk beyond its size, on average.
const FILE_OVERHEAD: u64 = 2048;
/// How often [`start`] reports progress.
const REPORT_EVERY: Duration = Duration::from_millis(100);

/// What to read.
pub struct Request {
    pub dirs: SealwaxDirs,
    pub source: PathBuf,
    pub passphrase: Passphrase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// Bytes unpacked, of all there should be.
    Reading { done: u64, total: u64 },
    /// Rebuilding the store and checking it, for which there is no measure.
    Checking,
}

/// A backup read whole, for the user to look at before it becomes their profile. Not `Debug`:
/// the accounts and the commands are the user's.
#[derive(Clone)]
pub struct Review {
    /// The version of the Sealwax that made it, and when (Unix seconds), as it says itself.
    pub sealwax: String,
    pub created: u64,
    /// As its `accounts.toml` has them: the servers are what the user should look at.
    pub accounts: Vec<AccountSettings>,
    pub messages: u64,
    /// The raw messages and attachments in it, and their size.
    pub blobs: u64,
    pub blob_bytes: u64,
    /// Those its mail names that weren't in it, or were damaged.
    pub missing: u64,
    /// Messages that were waiting to be sent: held until the user says what became of them.
    pub held: u64,
    /// Those that are drafts again, since they weren't ready to send.
    pub back_to_drafts: u64,
    /// The Open With commands, which are switched off ([`Prepared::keep_open_with`]).
    pub open_with: Vec<OpenWith>,
    /// Settings and rules files with mistakes. They go in as they are, and Sealwax says the
    /// same of them as of any file with mistakes.
    pub unusable: Vec<Unusable>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Unusable {
    pub file: EntryPath,
    /// None when it isn't text.
    pub errors: Vec<FileError>,
}

/// A new profile in its private folder, until [`Prepared::make_ready`]. Dropping it removes the folder, which takes a moment
/// with much mail, and lets the next backup be made or read.
pub struct Prepared {
    pub review: Review,
    pub(super) dirs: SealwaxDirs,
    pub(super) staging: Staging,
    /// `config.toml` as it was, when its Open With commands were switched off.
    config: Option<Vec<u8>>,
}

impl Prepared {
    /// Where the profile is: the files by their names in a backup.
    pub fn folder(&self) -> &Path {
        &self.staging.dir
    }

    /// Puts back the `config.toml` the backup had, with its Open With commands.
    pub fn keep_open_with(&mut self) -> io::Result<()> {
        let Some(config) = &self.config else {
            return Ok(());
        };
        let path = self.staging.dir.join(SettingsFile::Config.name());
        let mut file = OpenOptions::new().write(true).truncate(true).open(path)?;
        file.write_all(config)?;
        file.sync_all()?;
        self.config = None;
        Ok(())
    }
}

/// Why a backup can't be restored. The texts are for the log and name no file; the window has
/// its own.
#[derive(Debug, thiserror::Error)]
pub enum RestoreError {
    #[error("cancelled")]
    Cancelled,
    /// Or one is being made, or waits for the next start.
    #[error("another backup is being read")]
    Busy,
    /// `needed` is about what it takes in Sealwax's data folder.
    #[error("not enough free space")]
    NoSpace { needed: u64 },
    #[error(transparent)]
    Backup(ReadError),
    /// Without its accounts the mail has no owner. No errors are listed when it isn't text.
    /// `sealwax` is the version that made the backup, as it says itself: a newer one may write
    /// what this one can't read.
    #[error("the backup's accounts can't be read")]
    Accounts {
        sealwax: String,
        errors: Vec<FileError>,
    },
    /// The data folder doesn't take it.
    #[error("the backup can't be unpacked: {0}")]
    Store(StoreError),
}

impl From<ReadError> for RestoreError {
    fn from(error: ReadError) -> RestoreError {
        RestoreError::Backup(error)
    }
}

/// A backup being read.
pub struct Restore {
    /// The latest progress, when asked for often enough.
    pub progress: async_channel::Receiver<Progress>,
    /// One result.
    pub done: async_channel::Receiver<Result<Prepared, RestoreError>>,
}

/// Reads a backup on a thread of its own, until `cancel` stops it. Dropping the [`Restore`]
/// doesn't.
pub fn start(request: Request, cancel: Cancel) -> io::Result<Restore> {
    let (progress_to, progress) = async_channel::bounded(1);
    let (done_to, done) = async_channel::bounded(1);
    std::thread::Builder::new()
        .name("sealwax-restore".into())
        .spawn(move || {
            let mut last: Option<Instant> = None;
            let result = run(&request, &cancel, &mut |progress| {
                let reading = matches!(progress, Progress::Reading { .. });
                if !reading || last.is_none_or(|at| at.elapsed() >= REPORT_EVERY) {
                    last = Some(Instant::now());
                    let _ = progress_to.force_send(progress);
                }
            });
            match &result {
                Ok(_) => {}
                Err(RestoreError::Cancelled) => tracing::info!("reading a backup was cancelled"),
                Err(error) => tracing::warn!(%error, "a backup can't be restored"),
            }
            let _ = done_to.send_blocking(result);
        })?;
    Ok(Restore { progress, done })
}

/// Reads a backup. `progress` is called often, and at least once per file.
pub fn run(
    request: &Request,
    cancel: &Cancel,
    progress: &mut dyn FnMut(Progress),
) -> Result<Prepared, RestoreError> {
    let result = restore(request, cancel, progress);
    // A cancelled step fails in its own way.
    match result {
        Err(_) if cancel.is_cancelled() => Err(RestoreError::Cancelled),
        result => result,
    }
}

fn restore(
    request: &Request,
    cancel: &Cancel,
    progress: &mut dyn FnMut(Progress),
) -> Result<Prepared, RestoreError> {
    let source = File::open(&request.source).map_err(ReadError::Io)?;
    if !source.metadata().map_err(ReadError::Io)?.is_file() {
        return Err(ReadError::NotABackup.into());
    }
    let staging = Staging::new(&request.dirs, STAGING_DIR).map_err(|error| match error {
        StagingError::Busy => RestoreError::Busy,
        StagingError::Io(error) => disk_error(error, 0),
    })?;
    let input = BufReader::with_capacity(READ_BUFFER, source);
    let plain = seal::open(input, &request.passphrase)?;
    let mut archive = ArchiveReader::new(plain, SCHEMA_VERSION as u32)?;
    let mut unpack = Unpack {
        dir: &staging.dir,
        cancel,
        progress,
        done: 0,
        total: archive.manifest().bytes,
        needed: 0,
        folder: None,
        buffer: vec![0; WRITE_BUFFER],
    };
    let mut blobs = archive.manifest().blobs;
    unpack.require_space(blobs, 0)?;
    let mut present = BTreeSet::new();
    while let Some((path, size)) = archive.next()? {
        match &path {
            EntryPath::Store => unpack.require_space(blobs, size)?,
            EntryPath::Blob(key) => {
                blobs = blobs.saturating_sub(1);
                present.insert(*key);
            }
            _ => {}
        }
        unpack.file(&path, &mut archive)?;
    }
    let needed = unpack.needed;
    progress(Progress::Checking);

    // The whole backup agrees with its own record. What is missing is checked against the mail.
    let Some(end) = archive.end() else {
        return Err(ReadError::Damaged("its end is missing").into());
    };
    let mut missing: BTreeSet<BlobKey> = end.missing.iter().copied().collect();
    for key in &end.damaged {
        fs::remove_file(staging.dir.join(EntryPath::Blob(*key).to_string()))
            .map_err(|error| disk_error(error, needed))?;
        present.remove(key);
        missing.insert(*key);
    }
    let disk = |error| disk_error(error, needed);
    let Settings {
        accounts,
        open_with,
        config,
        unusable,
    } = settings::check(&staging.dir).map_err(|error| match error {
        settings::CheckError::Accounts(errors) => RestoreError::Accounts {
            sealwax: archive.manifest().sealwax.clone(),
            errors,
        },
        settings::CheckError::Io(error) => disk(error),
    })?;

    let files = Files { present, missing };
    let untrusted = staging.dir.join(UNTRUSTED);
    let rebuilt = store::rebuild(
        &untrusted,
        &staging.dir.join(EntryPath::Store.to_string()),
        i64::from(archive.manifest().schema),
        &files,
        cancel,
    )
    .map_err(|error| match error {
        RebuildError::Damaged(what) => ReadError::Damaged(what).into(),
        RebuildError::Store(error) if store_is_full(&error) => RestoreError::NoSpace { needed },
        RebuildError::Store(error) => RestoreError::Store(error),
    })?;
    fs::remove_file(&untrusted).map_err(disk)?;
    sync_file_system(&staging.dir).map_err(disk)?;
    if cancel.is_cancelled() {
        return Err(RestoreError::Cancelled);
    }

    let manifest = archive.manifest();
    let review = Review {
        sealwax: manifest.sealwax.clone(),
        created: manifest.created,
        accounts,
        messages: rebuilt.messages,
        blobs: files.present.len() as u64,
        blob_bytes: end.blob_bytes,
        missing: files.missing.len() as u64,
        held: rebuilt.held,
        back_to_drafts: rebuilt.back_to_drafts,
        open_with,
        unusable,
    };
    tracing::info!(
        schema = manifest.schema,
        messages = review.messages,
        blobs = review.blobs,
        missing = review.missing,
        held = review.held,
        back_to_drafts = review.back_to_drafts,
        problems = ?rebuilt.problems,
        "a backup was read and can be restored"
    );
    Ok(Prepared {
        review,
        dirs: request.dirs.clone(),
        staging,
        config,
    })
}

/// Writes the files of a backup into the private folder.
struct Unpack<'a> {
    dir: &'a Path,
    cancel: &'a Cancel,
    progress: &'a mut dyn FnMut(Progress),
    done: u64,
    total: u64,
    /// What the whole restore takes, as last reckoned.
    needed: u64,
    /// The folder made last: message files come in their folders' order.
    folder: Option<PathBuf>,
    buffer: Vec<u8>,
}

impl Unpack<'_> {
    /// Refuses early when the disk hasn't room for the files still to come, `blobs` messages
    /// among them, and once its size is known for a second copy of the store and its WAL.
    fn require_space(&mut self, blobs: u64, store: u64) -> Result<(), RestoreError> {
        let files = self.total.saturating_sub(self.done);
        let needed = files
            .saturating_add(blobs.saturating_mul(FILE_OVERHEAD))
            .saturating_add(store.saturating_mul(2));
        let needed = needed.saturating_add(needed / 10);
        self.needed = self.done.saturating_add(needed);
        if free_space(self.dir).is_some_and(|free| free < needed) {
            return Err(RestoreError::NoSpace {
                needed: self.needed,
            });
        }
        Ok(())
    }

    /// Writes the archive's current file. Its name comes from the path's parsed form, its folder
    /// was empty before and is nobody else's, and nothing there is opened twice, so no link can
    /// lead out of it.
    fn file(&mut self, path: &EntryPath, archive: &mut impl Read) -> Result<(), RestoreError> {
        let needed = self.needed;
        let at = match path {
            EntryPath::Store => self.dir.join(UNTRUSTED),
            path => self.dir.join(path.to_string()),
        };
        // A signature may have the name of another one's folder, or one the disk can't hold.
        let unwritable = |error: io::Error| match error.kind() {
            io::ErrorKind::AlreadyExists
            | io::ErrorKind::NotADirectory
            | io::ErrorKind::IsADirectory
            | io::ErrorKind::InvalidFilename => {
                ReadError::Damaged("two of its files have one name").into()
            }
            _ => disk_error(error, needed),
        };
        let folder = at.parent();
        if folder != self.folder.as_deref()
            && let Some(folder) = folder
        {
            DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(folder)
                .map_err(unwritable)?;
            self.folder = Some(folder.to_path_buf());
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&at)
            .map_err(unwritable)?;
        loop {
            if self.cancel.is_cancelled() {
                return Err(RestoreError::Cancelled);
            }
            let read = match archive.read(&mut self.buffer) {
                Ok(read) => read,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(ReadError::from(error).into()),
            };
            self.done += read as u64;
            (self.progress)(Progress::Reading {
                done: self.done,
                total: self.total,
            });
            if read == 0 {
                return Ok(());
            }
            file.write_all(&self.buffer[..read])
                .map_err(|error| disk_error(error, needed))?;
        }
    }
}

/// An error of the disk the private folder is on.
fn disk_error(error: io::Error, needed: u64) -> RestoreError {
    if is_full(&error) {
        RestoreError::NoSpace { needed }
    } else {
        RestoreError::Store(error.into())
    }
}

/// Waits until everything written is on the disk: one call for what could be 100,000 files.
fn sync_file_system(dir: &Path) -> io::Result<()> {
    let dir = File::open(dir)?;
    // SAFETY: the descriptor is open until after the call.
    if unsafe { libc::syncfs(dir.as_raw_fd()) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}
