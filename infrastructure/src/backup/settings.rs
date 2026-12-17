//! The files a backup takes from Sealwax's configuration and state folders: the settings as
//! they are on disk, the rules and the signatures. A setting or a folder that can't be read ends
//! the export, because a backup without it would look whole, and so does an `accounts.toml` with
//! a mistake, which no restore would take; a signature file no signature could use is counted
//! and left out.
//!
//! Coming back ([`check`]) they are another computer's, or anyone's: each is read as Sealwax
//! will read it, and what would run a program is switched off.

use super::restore::Unusable;
use crate::settings_files::MAX_BYTES;
use crate::xdg::SealwaxDirs;
use crate::{rules, signatures};
use sealwax_domain::account::{AccountKey, AccountSettings};
use sealwax_domain::backup::{EntryPath, SettingsFile, SignaturePath};
use sealwax_domain::config::{self, Config, FileError};
use sealwax_domain::open_with::OpenWith;
use sealwax_domain::{accounts_file, sieve};
use sealwax_ui_model::keymap::Keymap;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

/// The most signature files taken, far above what the form or a person makes; a folder of
/// something else is not a signatures folder.
const MAX_SIGNATURES: usize = 10_000;

/// The small files of a backup, in its order.
#[derive(Debug)]
pub(super) struct Files {
    pub files: BTreeMap<EntryPath, Vec<u8>>,
    /// What `accounts.toml` lists; `None` without the file.
    pub accounts: Option<Vec<AccountSettings>>,
    /// Files in the signatures folder that were left out.
    pub skipped: u64,
}

#[derive(Debug)]
pub(super) enum GatherError {
    File(EntryPath, io::Error),
    /// The rules or the signatures folder, by its name.
    Folder(&'static str, io::Error),
    /// `accounts.toml` has mistakes.
    Accounts(Vec<FileError>),
}

/// Reads every file there is.
pub(super) fn gather(dirs: &SealwaxDirs) -> Result<Files, GatherError> {
    let mut files = BTreeMap::new();
    for file in SettingsFile::ALL {
        let path = match file {
            SettingsFile::Config => dirs.config_file(),
            SettingsFile::Keys => dirs.keys_file(),
            SettingsFile::Accounts => dirs.accounts_file(),
            SettingsFile::Layout => dirs.layout_file(),
        };
        take(&mut files, EntryPath::Settings(file), &path)?;
    }
    let accounts = files
        .get(&EntryPath::Settings(SettingsFile::Accounts))
        .map(|bytes| account_list(bytes))
        .transpose()
        .map_err(GatherError::Accounts)?;
    let keys = rule_keys(&dirs.rules_dir())
        .map_err(|error| GatherError::Folder(rules::RULES_DIR, error))?;
    for key in keys {
        if let Some(path) = rules::path(&dirs.rules_dir(), &key) {
            take(&mut files, EntryPath::Rules(key), &path)?;
        }
    }
    let skipped = signature_files(&signatures::dir(&dirs.config), &mut files)
        .map_err(|error| GatherError::Folder(signatures::SIGNATURES_DIR, error))?;
    Ok(Files {
        files,
        accounts,
        skipped,
    })
}

/// Takes the files of the signatures folder; replies with how many were left out.
fn signature_files(dir: &Path, files: &mut BTreeMap<EntryPath, Vec<u8>>) -> io::Result<u64> {
    let root = match fs::canonicalize(dir) {
        Err(error) if is_absent(dir, &error) => return Ok(0),
        root => root?,
    };
    let mut walk = Walk {
        root: &root,
        files,
        taken: 0,
        skipped: 0,
    };
    walk.folder(&root, "")?;
    Ok(walk.skipped)
}

/// The accounts in an `accounts.toml`, read alike when a backup is made and restored.
fn account_list(bytes: &[u8]) -> Result<Vec<AccountSettings>, Vec<FileError>> {
    let text = std::str::from_utf8(bytes).map_err(|error| {
        let before = String::from_utf8_lossy(&bytes[..error.valid_up_to()]);
        vec![FileError::at(&before, before.len(), "not UTF-8 text")]
    })?;
    accounts_file::parse(text)
}

/// Whether reading `path` failed with `error` because nothing is there. A link to nowhere is
/// something: the settings it stands for would be missed.
fn is_absent(path: &Path, error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound
        && fs::symlink_metadata(path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
}

/// Reads the file at `path`, through a symbolic link as the app does. None there is fine.
fn take(
    files: &mut BTreeMap<EntryPath, Vec<u8>>,
    entry: EntryPath,
    path: &Path,
) -> Result<(), GatherError> {
    match read(path) {
        Ok(bytes) => {
            files.insert(entry, bytes);
            Ok(())
        }
        Err(error) if is_absent(path, &error) => Ok(()),
        Err(error) => Err(GatherError::File(entry, error)),
    }
}

fn read(path: &Path) -> io::Result<Vec<u8>> {
    // Asked before opening: opening a pipe would wait for its other end.
    if !fs::metadata(path)?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a file"));
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::FileTooLarge,
            format!("it is larger than {MAX_BYTES} bytes"),
        ));
    }
    Ok(bytes)
}

/// The accounts with a script in the rules folder.
fn rule_keys(dir: &Path) -> io::Result<Vec<AccountKey>> {
    let entries = match fs::read_dir(dir) {
        Err(error) if is_absent(dir, &error) => return Ok(Vec::new()),
        entries => entries?,
    };
    let mut keys = Vec::new();
    for entry in entries {
        let name = entry?.file_name();
        let key = name
            .to_str()
            .and_then(|name| name.strip_suffix(rules::EXTENSION)?.strip_suffix('.'))
            .and_then(|key| AccountKey::parse(key).ok());
        keys.extend(key);
    }
    Ok(keys)
}

struct Walk<'a> {
    root: &'a Path,
    files: &'a mut BTreeMap<EntryPath, Vec<u8>>,
    taken: usize,
    skipped: u64,
}

impl Walk<'_> {
    /// Takes the files in `dir`, whose path from the root is `prefix` (empty, or ending in a
    /// slash). Hidden names are an editor's or Git's and not counted.
    fn folder(&mut self, dir: &Path, prefix: &str) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name();
            if name.as_encoded_bytes().starts_with(b".") {
                continue;
            }
            let path = name
                .to_str()
                .and_then(|name| SignaturePath::parse(&format!("{prefix}{name}")));
            let Some(path) = path else {
                self.skipped += 1;
                continue;
            };
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                // The length of a path bounds the depth.
                self.folder(&entry.path(), &format!("{}/", path.as_str()))?;
            } else if let Some(bytes) = self.file(&entry.path()) {
                self.files.insert(EntryPath::Signature(path), bytes);
                self.taken += 1;
            } else {
                self.skipped += 1;
            }
        }
        Ok(())
    }

    /// A file's bytes, when it is one a signature could use: inside the folder once symbolic
    /// links are followed.
    fn file(&self, path: &Path) -> Option<Vec<u8>> {
        let real = fs::canonicalize(path).ok()?;
        if self.taken >= MAX_SIGNATURES || !real.starts_with(self.root) {
            return None;
        }
        read(&real).ok()
    }
}

/// The settings of an unpacked backup.
pub(super) struct Settings {
    pub accounts: Vec<AccountSettings>,
    /// The commands its `config.toml` had, now commented out there.
    pub open_with: Vec<OpenWith>,
    /// Its `config.toml` as it was, when there are any.
    pub config: Option<Vec<u8>>,
    pub unusable: Vec<Unusable>,
}

pub(super) enum CheckError {
    /// `accounts.toml` has mistakes.
    Accounts(Vec<FileError>),
    Io(io::Error),
}

impl From<io::Error> for CheckError {
    fn from(error: io::Error) -> CheckError {
        CheckError::Io(error)
    }
}

/// Reads the settings and rules unpacked into `dir`, and switches off the Open With commands.
/// `layout.toml` has no mistakes to report: what isn't understood there is a default.
pub(super) fn check(dir: &Path) -> Result<Settings, CheckError> {
    let mut unusable = Vec::new();
    let mut report = |file: EntryPath, errors: Vec<FileError>| {
        unusable.push(Unusable { file, errors });
    };

    let path = |file: SettingsFile| dir.join(file.name());
    let accounts = match unpacked(&path(SettingsFile::Accounts))? {
        None => Vec::new(),
        Some(bytes) => account_list(&bytes).map_err(CheckError::Accounts)?,
    };

    let mut open_with = Vec::new();
    let mut config = None;
    if let Some(bytes) = unpacked(&path(SettingsFile::Config))? {
        let file = EntryPath::Settings(SettingsFile::Config);
        match std::str::from_utf8(&bytes) {
            Err(_) => {
                report(file, Vec::new());
                let edited = config::all_off(&String::from_utf8_lossy(&bytes));
                fs::write(path(SettingsFile::Config), edited)?;
            }
            Ok(text) => {
                match Config::parse(text) {
                    Ok(parsed) => open_with = parsed.open_with,
                    Err(errors) => report(file, errors),
                }
                if let Some(edited) = config::without_open_with(text) {
                    fs::write(path(SettingsFile::Config), edited)?;
                    // Those nobody can be shown stay off.
                    config = (!open_with.is_empty()).then_some(bytes);
                }
            }
        }
    }

    if let Some(bytes) = unpacked(&path(SettingsFile::Keys))? {
        let file = EntryPath::Settings(SettingsFile::Keys);
        match std::str::from_utf8(&bytes) {
            Err(_) => report(file, Vec::new()),
            Ok(text) => {
                if let Err(errors) = Keymap::parse(text) {
                    report(file, errors);
                }
            }
        }
    }

    let rules_dir = dir.join(rules::RULES_DIR);
    for account in &accounts {
        let Some(path) = rules::path(&rules_dir, &account.key) else {
            continue;
        };
        let Some(bytes) = unpacked(&path)? else {
            continue;
        };
        let file = EntryPath::Rules(account.key.clone());
        match std::str::from_utf8(&bytes) {
            Err(_) => report(file, Vec::new()),
            Ok(text) => {
                if let Err(error) = sieve::compile(text) {
                    let error = FileError {
                        line: error.line as usize,
                        column: error.column as usize,
                        message: error.message,
                    };
                    report(file, vec![error]);
                }
            }
        }
    }
    Ok(Settings {
        accounts,
        open_with,
        config,
        unusable,
    })
}

/// A small file that was unpacked; `None` when the backup had none.
fn unpacked(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::unit_tests::scratch;
    use std::os::unix::fs::{PermissionsExt, symlink};

    fn names(files: &Files) -> Vec<String> {
        files.files.keys().map(EntryPath::to_string).collect()
    }

    fn unread(dirs: &SealwaxDirs) -> (EntryPath, io::Error) {
        match gather(dirs) {
            Err(GatherError::File(entry, error)) => (entry, error),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_rules_or_signatures_folder_is_read_whole_or_not_at_all() {
        let dir = scratch();
        let dirs = SealwaxDirs::under(dir.path());
        fs::create_dir_all(&dirs.config).unwrap();
        for folder in [dirs.rules_dir(), signatures::dir(&dirs.config)] {
            let refused = |why: &str| {
                let name = folder.file_name().unwrap().to_str().unwrap();
                match gather(&dirs) {
                    Err(GatherError::Folder(named, _)) => assert_eq!(named, name, "{why}"),
                    other => panic!("{why}: {other:?}"),
                }
            };
            symlink(dir.path().join("not mounted"), &folder).unwrap();
            refused("a link to nowhere");
            fs::remove_file(&folder).unwrap();
            fs::write(&folder, "").unwrap();
            refused("a file");
            fs::remove_file(&folder).unwrap();
            fs::create_dir(&folder).unwrap();
            for closed in [folder.clone(), folder.join("work")] {
                fs::create_dir_all(&closed).unwrap();
                fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).unwrap();
                // Root reads it all the same, and a folder among the rules isn't one.
                if fs::read_dir(&closed).is_err()
                    && (closed == folder || folder != dirs.rules_dir())
                {
                    refused("a folder that can't be listed");
                }
                fs::set_permissions(&closed, fs::Permissions::from_mode(0o700)).unwrap();
            }
            assert!(names(&gather(&dirs).unwrap()).is_empty());
        }
    }

    #[test]
    fn an_accounts_file_no_restore_would_take_ends_the_backup() {
        let dir = scratch();
        let dirs = SealwaxDirs::under(dir.path());
        fs::create_dir_all(&dirs.config).unwrap();
        assert!(gather(&dirs).unwrap().accounts.is_none());
        for (bytes, line, column) in [
            (&b"\n[[account]\n"[..], 2, 11),
            (b"# a\n# \xff\n", 2, 3),
            (b"[[account]]\nkind = \"nothing\"\n", 1, 1),
        ] {
            fs::write(dirs.accounts_file(), bytes).unwrap();
            let made = match gather(&dirs) {
                Err(GatherError::Accounts(errors)) => errors,
                other => panic!("{other:?}"),
            };
            assert_eq!((made[0].line, made[0].column), (line, column), "{made:?}");
            // What the restore would have said.
            match check(&dirs.config) {
                Err(CheckError::Accounts(restored)) => assert_eq!(restored, made),
                _ => panic!("the restore takes {bytes:?}"),
            }
        }
        fs::write(dirs.accounts_file(), "").unwrap();
        assert!(gather(&dirs).unwrap().accounts.unwrap().is_empty());
    }

    #[test]
    fn settings_are_read_through_links_and_the_rest_is_left() {
        let dir = scratch();
        let dirs = SealwaxDirs::under(dir.path());
        assert!(names(&gather(&dirs).unwrap()).is_empty());

        fs::create_dir_all(dirs.rules_dir()).unwrap();
        fs::create_dir_all(&dirs.state).unwrap();
        let dotfiles = dir.path().join("dotfiles.toml");
        fs::write(&dotfiles, "[mail]\n").unwrap();
        symlink(&dotfiles, dirs.config_file()).unwrap();
        fs::write(dirs.layout_file(), "").unwrap();
        fs::write(dirs.config.join("accounts-pending"), "x").unwrap();
        fs::write(dirs.rules_dir().join("work.sieve"), "keep;").unwrap();
        for stray in ["work.sieve~", ".hidden.sieve", "work", "a b.sieve"] {
            fs::write(dirs.rules_dir().join(stray), "x").unwrap();
        }
        let files = gather(&dirs).unwrap();
        assert_eq!(
            names(&files),
            ["config.toml", "layout.toml", "rules/work.sieve"]
        );
        let config = EntryPath::Settings(SettingsFile::Config);
        assert_eq!(files.files[&config], b"[mail]\n");

        fs::remove_file(&dotfiles).unwrap();
        assert_eq!(unread(&dirs).0, config);
        fs::write(&dotfiles, vec![b'#'; MAX_BYTES as usize + 1]).unwrap();
        let (entry, error) = unread(&dirs);
        assert_eq!(entry, config);
        assert_eq!(error.kind(), io::ErrorKind::FileTooLarge);
        fs::write(&dotfiles, "").unwrap();
        fs::create_dir(dirs.accounts_file()).unwrap();
        let (entry, _) = unread(&dirs);
        assert_eq!(entry, EntryPath::Settings(SettingsFile::Accounts));
    }

    #[test]
    fn only_files_inside_the_signatures_folder_are_taken() {
        let dir = scratch();
        let dirs = SealwaxDirs::under(dir.path());
        let root = signatures::dir(&dirs.config);
        fs::create_dir_all(root.join("work/img")).unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(root.join(".git/config"), "x").unwrap();
        fs::write(root.join("work/a.html"), "<b>a</b>").unwrap();
        fs::write(root.join("work/img/logo å.png"), "png").unwrap();
        symlink("a.html", root.join("work/b.html")).unwrap();
        let secret = dir.path().join("secret");
        fs::write(&secret, "secret").unwrap();
        // Left out: a file outside, a folder link (here a loop), one to nowhere, a name a
        // backup can't hold, a file too large.
        symlink(&secret, root.join("outside.html")).unwrap();
        symlink(&root, root.join("work/loop")).unwrap();
        symlink("gone", root.join("gone.html")).unwrap();
        fs::write(root.join("a\\b.html"), "x").unwrap();
        fs::write(root.join("large.html"), vec![0; MAX_BYTES as usize + 1]).unwrap();
        let files = gather(&dirs).unwrap();
        assert_eq!(
            names(&files),
            [
                "signatures/work/a.html",
                "signatures/work/b.html",
                "signatures/work/img/logo å.png"
            ]
        );
        assert_eq!(files.skipped, 5);
    }
}
