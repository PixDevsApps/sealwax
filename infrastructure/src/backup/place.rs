//! Moves a prepared profile into the place of an empty one, in two halves with a restart between
//! them (ADR-036), so that it is never done under a running Sealwax and a crash at any point
//! leaves the old profile or ends in the new one.
//!
//! [`Prepared::make_ready`] does what can fail for an ordinary reason while there is still a
//! window to say so in: it looks that the profile is empty, copies the settings to a hidden
//! folder beside where they go, and writes into the account journal whose old secrets must be
//! deleted. Last it writes the mark `READY`, from which on the next start finishes the job.
//!
//! [`finish`] is that start's first step, before any setting is read or the store opened. It only
//! renames, each time within one file system. The first rename is the mark's own, to `MOVING`:
//! before it the new profile can still be given up, after it every step is repeated until it has
//! been done. A step knows by its source whether it has been: once that is gone, it was.

use super::restore::Prepared;
use super::staging::{self, StagingError};
use crate::accounts::{self, AccountPaths, AccountsFileError, Pending, PendingOp};
use crate::store::{StoreError, restore::has_accounts};
use crate::xdg::{SealwaxDirs, ensure_private_dir};
use crate::{rules, signatures};
use sealwax_domain::backup::SettingsFile;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// In the private folder: the profile in it is whole, on the disk and wanted.
const READY: &str = "ready";
/// The same, once something has been moved.
const MOVING: &str = "moving";
/// Where the empty profile's store and message files go, in the private folder.
const OLD: &str = "old";
/// The settings, in the folder they will be renamed into.
const SETTINGS_DIR: &str = ".restore";
const STORE: &str = "store.sqlite";
const BLOBS: &str = "blobs";
/// How long a start waits for the Sealwax that wrote the mark to end.
const PATIENCE: Duration = Duration::from_secs(10);

/// Called with a few words before each change to the disk. For the tests, which stop there.
type Step<'a> = &'a mut dyn FnMut(&'static str) -> io::Result<()>;

/// A profile that the next start moves into place. Keep it until this process ends: it holds the
/// data folder's lock, and the next start waits for that.
#[must_use = "the next start waits for the process that holds this"]
pub struct Ready {
    _lock: File,
}

/// Why a prepared profile can't be moved into place; everything is as it was.
#[derive(Debug, thiserror::Error)]
pub enum NotReady {
    /// The profile has an account, or an `accounts.toml` that can't be read.
    #[error("there is an account already")]
    NotEmpty,
    #[error("the profile can't be read: {0}")]
    Profile(#[from] StoreError),
    #[error("the settings can't be written: {0}")]
    Io(#[from] io::Error),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placed {
    /// No backup was waiting.
    Nothing,
    /// The restored profile is in place.
    Restored,
    /// The profile got an account meanwhile, or part of what was prepared is gone. The profile
    /// is as it was.
    GivenUp,
}

/// Why a restore couldn't be finished. The profile may be half moved, so it must not be opened;
/// the next start goes on from there.
#[derive(Debug, thiserror::Error)]
pub enum PlaceError {
    #[error("another Sealwax is still using the profile")]
    Busy,
    #[error("the profile can't be read: {0}")]
    Profile(#[from] StoreError),
    #[error("the restored files can't be moved: {0}")]
    Io(#[from] io::Error),
}

impl Prepared {
    /// Makes the next start put this profile in place of the empty one. Writes settings only, so
    /// it takes a moment; after an error everything is as before and it can be tried again.
    pub fn make_ready(&mut self) -> Result<Ready, NotReady> {
        self.make_ready_stepwise(&mut |_| Ok(()))
    }

    #[doc(hidden)]
    pub fn make_ready_stepwise(&mut self, step: Step) -> Result<Ready, NotReady> {
        let dirs = self.dirs.clone();
        if !is_empty(&dirs)? {
            return Err(NotReady::NotEmpty);
        }
        let lock = self.staging.lock()?;
        let pending = Pending::new(AccountPaths::new(&dirs).pending);
        let result = (|| {
            copy_settings(&self.staging.dir, &dirs, step)?;
            for account in &self.review.accounts {
                step("journal")?;
                pending.begin(PendingOp::Restored, &account.key)?;
            }
            // The store's folder is replaced whole, also by that of a mailbox without any mail.
            step("blobs")?;
            ensure_private_dir(&self.staging.dir.join(BLOBS))?;
            step("ready")?;
            write_mark(&self.staging.dir)
        })();
        match result {
            Ok(()) => {
                self.staging.keep();
                tracing::info!("a restored profile waits for the next start");
                Ok(Ready { _lock: lock })
            }
            Err(error) => {
                undo(&self.staging.dir, &dirs);
                for account in &self.review.accounts {
                    let _ = pending.finish(&account.key);
                }
                Err(NotReady::Io(error))
            }
        }
    }
}

/// Whether the profile has no account: none in `accounts.toml`, and none in the store, where
/// one taken out of the file by hand still has its mail.
fn is_empty(dirs: &SealwaxDirs) -> Result<bool, StoreError> {
    match accounts::read(&dirs.accounts_file()) {
        Ok(accounts) if accounts.is_empty() => {}
        Err(AccountsFileError::Io(error)) => return Err(error.into()),
        Ok(_) | Err(_) => return Ok(false),
    }
    Ok(!has_accounts(&dirs.store_file())?)
}

/// What is restored in the folders outside the data folder: the name, and where it goes.
/// `accounts.toml` is last, because it is what makes an account exist.
fn settings(dirs: &SealwaxDirs) -> [(OsString, &Path); 6] {
    let file = |file: SettingsFile| OsString::from(file.name());
    let config = dirs.config.as_path();
    [
        (file(SettingsFile::Layout), dirs.state.as_path()),
        (rules::RULES_DIR.into(), config),
        (signatures::SIGNATURES_DIR.into(), config),
        (file(SettingsFile::Keys), config),
        (file(SettingsFile::Config), config),
        (file(SettingsFile::Accounts), config),
    ]
}

/// Copies the settings in `from` to the hidden folders, synced.
fn copy_settings(from: &Path, dirs: &SealwaxDirs, step: Step) -> io::Result<()> {
    for folder in [&dirs.config, &dirs.state] {
        ensure_private_dir(folder)?;
        let hidden = folder.join(SETTINGS_DIR);
        remove_tree(&hidden)?;
        step("settings folder")?;
        ensure_private_dir(&hidden)?;
    }
    for (name, folder) in settings(dirs) {
        let to = folder.join(SETTINGS_DIR).join(&name);
        step("setting")?;
        if exists(&from.join(&name))? {
            copy(&from.join(&name), &to)?;
        } else if folder.join(&name).is_dir() {
            // Rules and signatures of an account that had none in the backup must not stay.
            ensure_private_dir(&to)?;
        }
    }
    for folder in [&dirs.config, &dirs.state] {
        sync_dir(&folder.join(SETTINGS_DIR))?;
        sync_dir(folder)?;
    }
    Ok(())
}

/// Copies a file or a folder of them, synced. They were unpacked by `restore`, which makes
/// nothing else.
fn copy(from: &Path, to: &Path) -> io::Result<()> {
    if from.is_dir() {
        fs::DirBuilder::new().mode(0o700).create(to)?;
        for entry in fs::read_dir(from)? {
            let name = entry?.file_name();
            copy(&from.join(&name), &to.join(&name))?;
        }
        return sync_dir(to);
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(to)?;
    io::copy(&mut File::open(from)?, &mut file)?;
    file.sync_all()
}

fn write_mark(folder: &Path) -> io::Result<()> {
    // What is in the folder first, then the mark that vouches for it.
    sync_dir(folder)?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(folder.join(READY))?
        .sync_all()?;
    sync_dir(folder)
}

/// Takes the mark and the copied settings away again.
fn undo(folder: &Path, dirs: &SealwaxDirs) {
    let removed = remove_file(&folder.join(READY))
        .and_then(|()| sync_dir(folder))
        .and_then(|()| remove_settings(dirs));
    if let Err(error) = removed {
        tracing::warn!(%error, "what a restore prepared couldn't be removed");
    }
}

fn remove_settings(dirs: &SealwaxDirs) -> io::Result<()> {
    remove_tree(&dirs.config.join(SETTINGS_DIR))?;
    remove_tree(&dirs.state.join(SETTINGS_DIR))
}

/// Whether a start has to move the profile in `folder`, the private one, so nothing may clear
/// it. Also when that can't be told.
pub(super) fn is_marked(folder: &Path) -> bool {
    [READY, MOVING]
        .iter()
        .any(|mark| exists(&folder.join(mark)).unwrap_or(true))
}

/// Removes what a restore left that never got its mark, or is done.
pub(super) fn clear(dirs: &SealwaxDirs) {
    let folder = dirs.data.join(super::restore::STAGING_DIR);
    let left = [
        &folder,
        &dirs.config.join(SETTINGS_DIR),
        &dirs.state.join(SETTINGS_DIR),
    ]
    .into_iter()
    .any(|path| exists(path).unwrap_or(false));
    if !left {
        return;
    }
    let cleared = staging::lock(&dirs.data).and_then(|_lock| {
        if is_marked(&folder) {
            return Ok(());
        }
        remove_settings(dirs)?;
        Ok(remove_tree(&folder)?)
    });
    if let Err(StagingError::Io(error)) = cleared {
        tracing::warn!(%error, "a restore's leftovers couldn't be removed");
    }
}

/// Finishes a restore whose profile waits. Call it when Sealwax starts, before anything reads
/// the profile; without one waiting it only looks for the mark. After an error Sealwax must not
/// open the profile.
pub fn finish(dirs: &SealwaxDirs) -> Result<Placed, PlaceError> {
    finish_stepwise(dirs, PATIENCE, &mut |_| Ok(()))
}

#[doc(hidden)]
pub fn finish_stepwise(
    dirs: &SealwaxDirs,
    patience: Duration,
    step: Step,
) -> Result<Placed, PlaceError> {
    let folder = dirs.data.join(super::restore::STAGING_DIR);
    let (ready, moving) = (folder.join(READY), folder.join(MOVING));
    if !exists(&ready)? && !exists(&moving)? {
        return Ok(Placed::Nothing);
    }
    let _lock = wait_for_lock(&dirs.data, patience)?;
    // Another start may have finished it meanwhile.
    if exists(&ready)? {
        if !is_whole(&folder, dirs)? || !is_empty(dirs)? {
            tracing::warn!("a restore was given up: the profile has changed since");
            step("give up")?;
            remove_file(&ready)?;
            sync_dir(&folder)?;
            return Ok(Placed::GivenUp);
        }
        step("moving")?;
        fs::rename(&ready, &moving)?;
        sync_dir(&folder)?;
    } else if !exists(&moving)? {
        return Ok(Placed::Nothing);
    }

    place_mail(&folder, dirs, step)?;
    for (name, parent) in settings(dirs) {
        if name == SettingsFile::Accounts.name() {
            // Everything an account needs is on the disk before there is one.
            sync_dir(&dirs.state)?;
            sync_dir(&dirs.config)?;
        }
        place_setting(parent, &name, step)?;
    }
    sync_dir(&dirs.config)?;

    step("done")?;
    remove_file(&moving)?;
    // The rest is in nobody's way, and `clear` would remove it too.
    if let Err(error) = sync_dir(&folder).and_then(|()| remove_settings(dirs)) {
        tracing::warn!(%error, "a finished restore's folders stay for now");
    }
    tracing::info!("a restored profile was put in place");
    Ok(Placed::Restored)
}

/// Whether what was prepared is all there: the mark may outlive a folder someone cleaned up, or
/// this start may look for the settings somewhere else.
fn is_whole(folder: &Path, dirs: &SealwaxDirs) -> io::Result<bool> {
    for path in [
        &folder.join(STORE),
        &folder.join(BLOBS),
        &dirs.config.join(SETTINGS_DIR),
        &dirs.state.join(SETTINGS_DIR),
    ] {
        if !exists(path)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The store and the message files. While the new ones are still in the private folder, those
/// in place are the empty profile's.
fn place_mail(folder: &Path, dirs: &SealwaxDirs, step: Step) -> io::Result<()> {
    let old = folder.join(OLD);
    ensure_private_dir(&old)?;
    let store = dirs.store_file();
    if exists(&folder.join(STORE))? {
        // The log goes first, and is gone for good before the new database comes: SQLite would
        // take it for the new one's.
        for suffix in ["-wal", "-shm", ""] {
            let name = format!("{STORE}{suffix}");
            let from = store.with_file_name(&name);
            if exists(&from)? {
                step("old store")?;
                fs::rename(from, old.join(name))?;
            }
        }
        sync_dir(&dirs.data)?;
        step("store")?;
        fs::rename(folder.join(STORE), &store)?;
    }
    let (from, to) = (folder.join(BLOBS), dirs.blobs_dir());
    if exists(&from)? {
        if exists(&to)? {
            step("old blobs")?;
            fs::rename(&to, old.join(BLOBS))?;
        }
        step("blobs")?;
        fs::rename(from, to)?;
    }
    sync_dir(&dirs.data)
}

/// One settings file or folder; what it replaces stays beside it.
fn place_setting(folder: &Path, name: &OsString, step: Step) -> io::Result<()> {
    let (from, to) = (folder.join(SETTINGS_DIR).join(name), folder.join(name));
    if !exists(&from)? {
        return Ok(());
    }
    if exists(&to)? {
        step("keep setting")?;
        // An empty folder is nothing to keep.
        if fs::remove_dir(&to).is_err() {
            fs::rename(&to, free_name(folder, name)?)?;
        }
    }
    step("setting")?;
    fs::rename(from, to)
}

/// `<name>.before-restore`, with a number when an earlier restore's is there.
fn free_name(folder: &Path, name: &OsString) -> io::Result<PathBuf> {
    let mut number = 1;
    loop {
        let mut kept = name.clone();
        kept.push(".before-restore");
        if number > 1 {
            kept.push(format!("-{number}"));
        }
        let path = folder.join(kept);
        if !exists(&path)? {
            return Ok(path);
        }
        number += 1;
    }
}

fn wait_for_lock(data: &Path, patience: Duration) -> Result<File, PlaceError> {
    let started = Instant::now();
    loop {
        match staging::lock(data) {
            Ok(lock) => return Ok(lock),
            Err(StagingError::Io(error)) => return Err(error.into()),
            Err(StagingError::Busy) if started.elapsed() >= patience => {
                return Err(PlaceError::Busy);
            }
            Err(StagingError::Busy) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}

/// Whether there is anything by that name, a link to nowhere too.
fn exists(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn remove_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn remove_tree(path: &Path) -> io::Result<()> {
    match fs::remove_dir_all(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn sync_dir(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
}
