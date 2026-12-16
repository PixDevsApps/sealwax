//! Backups read back into a new profile (ADR-036): the whole way from one computer to another,
//! mail that is missing or damaged, settings with mistakes and with commands, files nobody's
//! Sealwax made, cancelling, and that nothing but the private folder is ever written.

#[path = "restore/place.rs"]
mod place;

use sealwax_domain::account::AccountKey;
use sealwax_domain::backup::{
    EntryPath, FORMAT, Manifest, ManifestAccount, SettingsFile, SignaturePath,
};
use sealwax_domain::config::Config;
use sealwax_domain::model::{BlobKey, FolderRole};
use sealwax_infrastructure::backup::archive::ArchiveWriter;
use sealwax_infrastructure::backup::export::{self, ExportError};
use sealwax_infrastructure::backup::restore::{
    Prepared, Progress, Request, RestoreError, run, start,
};
use sealwax_infrastructure::backup::seal::{self, Passphrase};
use sealwax_infrastructure::backup::{ReadError, clear_leftovers};
use sealwax_infrastructure::blobs::BlobStore;
use sealwax_infrastructure::cancel::Cancel;
use sealwax_infrastructure::ingest::{RawMessage, ingest_raw};
use sealwax_infrastructure::store::{
    FolderSpec, NewAccount, SCHEMA_VERSION, Store, StoreOptions, testing,
};
use sealwax_infrastructure::xdg::SealwaxDirs;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

const PASSPHRASE: &str = "korrekt hest batteri stift";
const MESSAGES: u32 = 20;

const ACCOUNTS: &str = r#"[[account]]
key = "work"
name = "Kari"
address = "kari@example.test"
username = "kari"
auth = "password"

[account.imap]
host = "imap.example.test"

[account.smtp]
host = "smtp.example.test"
"#;
const CONFIG: &str = r#"[reader]
reply = "all"

[[open_with]]
name = "Archive"
command = ["my-archiver", "{file}"]
"#;

fn scratch() -> tempfile::TempDir {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/scratch");
    fs::create_dir_all(&base).unwrap();
    tempfile::Builder::new()
        .prefix("restore-")
        .tempdir_in(base)
        .unwrap()
}

fn passphrase() -> Passphrase {
    Passphrase::new(PASSPHRASE.to_owned())
}

fn open_store(dirs: &SealwaxDirs, blobs: &BlobStore) -> Store {
    let options = StoreOptions {
        blobs: Some(blobs.clone()),
        ..StoreOptions::default()
    };
    Store::open(&dirs.store_file(), options).unwrap()
}

/// The old computer, with its mail and settings, and the new one, with nothing but what Sealwax
/// makes at its first start.
struct Computers {
    _root: tempfile::TempDir,
    old: SealwaxDirs,
    blobs: BlobStore,
    new: SealwaxDirs,
    file: PathBuf,
}

impl Computers {
    fn new() -> Computers {
        let root = scratch();
        let old = SealwaxDirs::under(&root.path().join("old"));
        let blobs = BlobStore::open(&old.blobs_dir()).unwrap();
        let store = open_store(&old, &blobs);
        let account = store
            .ensure_account(
                AccountKey::parse("work").unwrap(),
                NewAccount {
                    name: "Kari".into(),
                    address: "kari@example.test".into(),
                },
            )
            .recv_blocking()
            .unwrap()
            .value;
        let folder = store
            .upsert_folder(FolderSpec::local(account, "INBOX", FolderRole::Inbox))
            .recv_blocking()
            .unwrap()
            .value;
        let messages = (0..MESSAGES)
            .map(|n| RawMessage {
                folder,
                raw: raw(n),
                ..RawMessage::default()
            })
            .collect();
        ingest_raw(&store, &blobs, messages).unwrap();

        store.close().unwrap();
        for dir in [&old.config, &old.rules_dir(), &old.state] {
            fs::create_dir_all(dir).unwrap();
        }
        fs::write(old.accounts_file(), ACCOUNTS).unwrap();
        fs::write(old.config_file(), CONFIG).unwrap();
        fs::write(old.keys_file(), "archive = [\"e\"]\n").unwrap();
        fs::write(old.layout_file(), "sidebar = 250\n").unwrap();
        fs::write(old.rules_dir().join("work.sieve"), "keep;\n").unwrap();
        let signatures = old.config.join("signatures/work");
        fs::create_dir_all(&signatures).unwrap();
        fs::write(signatures.join("logo å.png"), "png").unwrap();

        let new = SealwaxDirs::under(&root.path().join("new"));
        let empty = BlobStore::open(&new.blobs_dir()).unwrap();
        open_store(&new, &empty).close().unwrap();
        Computers {
            file: root.path().join("mail.tar.age"),
            _root: root,
            old,
            blobs,
            new,
        }
    }

    fn export(&self) {
        let request = export::Request {
            dirs: self.old.clone(),
            blobs: self.blobs.clone(),
            target: self.file.clone(),
            passphrase: passphrase(),
        };
        export::run_lightly(&request, &Cancel::default(), &mut |_| {}).unwrap();
    }

    fn request(&self) -> Request {
        Request {
            dirs: self.new.clone(),
            source: self.file.clone(),
            passphrase: passphrase(),
        }
    }

    /// Reads the backup, and checks that the new computer's files are as they were, the
    /// private folder aside; after an error that is gone too.
    fn restore(&self) -> Result<Prepared, RestoreError> {
        let before = tree(&self._root.path().join("new"));
        let result = run(&self.request(), &Cancel::default(), &mut |_| {});
        let mut after = tree(&self._root.path().join("new"));
        if result.is_ok() {
            after.retain(|path, _| !path.starts_with("data/sealwax/restore"));
        }
        assert!(before == after, "something else was written");
        result
    }

    fn refused(&self) -> RestoreError {
        match self.restore() {
            Ok(_) => panic!("restored"),
            Err(error) => error,
        }
    }

    /// Writes a backup with what `files` has, as the maker of a hostile one would.
    fn forge(&self, files: &Forged) {
        let bytes = files.files.values().map(|b| b.len() as u64).sum::<u64>();
        let manifest = Manifest {
            format: FORMAT,
            sealwax: "9.9.9".into(),
            schema: files.schema,
            created: 0,
            accounts: vec![ManifestAccount {
                name: "Someone else".into(),
                address: "else@example.test".into(),
                incoming: "imap.example.test".into(),
                outgoing: "smtp.example.test".into(),
            }],
            messages: 7,
            blobs: 3,
            bytes: bytes.max(files.bytes),
        };
        let output = seal::seal_lightly(File::create(&self.file).unwrap(), &passphrase()).unwrap();
        let mut archive = ArchiveWriter::new(output, &manifest).unwrap();
        for (path, bytes) in &files.files {
            let mut body = &bytes[..];
            match path {
                EntryPath::Blob(key) => {
                    let _ = archive.blob(*key, bytes.len() as u64, &mut body).unwrap();
                }
                path => archive
                    .file(path.clone(), bytes.len() as u64, &mut body)
                    .unwrap(),
            }
        }
        for key in &files.missing {
            archive.missing(*key);
        }
        archive.finish().unwrap().finish().unwrap();
    }

    /// What a real backup of the old computer holds, for a test to change.
    fn forged(&self) -> Forged {
        let copy = self._root.path().join("copy.sqlite");
        testing::copy_for_backup(&self.old.store_file(), &copy).unwrap();
        let mut files = BTreeMap::new();
        files.insert(EntryPath::Store, fs::read(&copy).unwrap());
        fs::remove_file(&copy).unwrap();
        let accounts = EntryPath::Settings(SettingsFile::Accounts);
        files.insert(accounts, ACCOUNTS.into());
        for n in 0..MESSAGES {
            files.insert(EntryPath::Blob(BlobStore::key(&raw(n))), raw(n));
        }
        Forged {
            files,
            missing: Vec::new(),
            schema: SCHEMA_VERSION as u32,
            bytes: 0,
        }
    }
}

#[derive(Clone)]
struct Forged {
    files: BTreeMap<EntryPath, Vec<u8>>,
    missing: Vec<BlobKey>,
    schema: u32,
    /// What the manifest says at least.
    bytes: u64,
}

fn raw(n: u32) -> Vec<u8> {
    format!(
        "From: Avsender {n} <avsender{n}@example.test>\r\nTo: kari@example.test\r\n\
         Subject: Melding {n}\r\nDate: Mon, 05 Oct 2026 09:{n:02}:00 +0000\r\n\
         Message-ID: <m{n}@example.test>\r\n\r\nInnhold {n} bringebær {}\r\n",
        "fyll ".repeat(n as usize * 997 % 60_000)
    )
    .into_bytes()
}

/// Every file and folder under `root`, with its bytes and mode.
fn tree(root: &Path) -> BTreeMap<PathBuf, (u32, Vec<u8>)> {
    fn walk(root: &Path, dir: &Path, found: &mut BTreeMap<PathBuf, (u32, Vec<u8>)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let metadata = fs::symlink_metadata(&path).unwrap();
            let bytes = if metadata.is_dir() {
                walk(root, &path, found);
                Vec::new()
            } else {
                fs::read(&path).unwrap()
            };
            let name = path.strip_prefix(root).unwrap().to_owned();
            found.insert(name, (metadata.permissions().mode() & 0o777, bytes));
        }
    }
    let mut found = BTreeMap::new();
    walk(root, root, &mut found);
    found
}

fn ready(result: Result<Prepared, RestoreError>) -> Prepared {
    match result {
        Ok(prepared) => prepared,
        Err(error) => panic!("{error}: {:?}", std::error::Error::source(&error)),
    }
}

fn settings(file: SettingsFile) -> EntryPath {
    EntryPath::Settings(file)
}

#[test]
fn a_profile_comes_back_whole_in_its_private_folder() {
    let computers = Computers::new();
    computers.export();
    let mut prepared = ready(computers.restore());
    let review = prepared.review.clone();
    assert_eq!(review.sealwax, env!("CARGO_PKG_VERSION"));
    assert!(review.created > 1_790_000_000);
    assert_eq!(review.accounts.len(), 1);
    assert_eq!(review.accounts[0].incoming.host, "imap.example.test");
    assert_eq!(
        (review.messages, review.blobs, review.missing),
        (u64::from(MESSAGES), u64::from(MESSAGES), 0)
    );
    let size: usize = (0..MESSAGES).map(|n| raw(n).len()).sum();
    assert_eq!(review.blob_bytes, size as u64);
    assert_eq!((review.held, review.back_to_drafts), (0, 0));
    assert_eq!(review.open_with.len(), 1);
    assert!(review.unusable.is_empty());

    let folder = prepared.folder().to_owned();
    assert_eq!(folder, computers.new.data.join("restore"));
    let files = tree(&folder);
    let private = |mode: u32| mode == 0o600 || mode == 0o700;
    assert!(files.values().all(|(mode, _)| private(*mode)));
    for (name, from) in [
        ("accounts.toml", computers.old.accounts_file()),
        ("keys.toml", computers.old.keys_file()),
        ("layout.toml", computers.old.layout_file()),
        (
            "rules/work.sieve",
            computers.old.rules_dir().join("work.sieve"),
        ),
        (
            "signatures/work/logo å.png",
            computers.old.config.join("signatures/work/logo å.png"),
        ),
    ] {
        assert_eq!(files[Path::new(name)].1, fs::read(from).unwrap(), "{name}");
    }
    let top: BTreeSet<_> = files
        .keys()
        .map(|path| path.iter().next().unwrap().to_str().unwrap())
        .collect();
    assert_eq!(
        top.into_iter().collect::<Vec<_>>().join(" "),
        "accounts.toml blobs config.toml keys.toml layout.toml rules signatures store.sqlite"
    );

    // Commands are off until the user keeps them.
    let config = || fs::read_to_string(folder.join("config.toml")).unwrap();
    let off = Config::parse(&config()).unwrap();
    assert!(off.open_with.is_empty());
    assert_eq!(off.reader, Config::parse(CONFIG).unwrap().reader);
    prepared.keep_open_with().unwrap();
    assert_eq!(config(), CONFIG);
    prepared.keep_open_with().unwrap();

    // The folder is a profile: opened where it is, every message is there and is found.
    let blobs = BlobStore::open(&folder.join("blobs")).unwrap();
    let options = StoreOptions {
        blobs: Some(blobs.clone()),
        ..StoreOptions::default()
    };
    let store = Store::open(&folder.join("store.sqlite"), options).unwrap();
    store.ingest(Vec::new()).recv_blocking().unwrap();
    while store.index_progress().is_some() {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(store.check().recv_blocking().unwrap(), Vec::<String>::new());
    let found = store.search("bringebær", None, u32::MAX);
    assert_eq!(
        found.recv_blocking().unwrap().value.len(),
        MESSAGES as usize
    );
    for n in 0..MESSAGES {
        assert_eq!(blobs.get(&BlobStore::key(&raw(n))).unwrap(), raw(n));
    }
    store.close().unwrap();

    drop(prepared);
    assert!(!folder.exists());
}

#[test]
fn mail_whose_file_is_gone_or_damaged_is_counted_and_left_out() {
    let computers = Computers::new();
    let path = |n| computers.blobs.path(&BlobStore::key(&raw(n)));
    fs::remove_file(path(3)).unwrap();
    fs::write(path(5), "something else").unwrap();
    computers.export();
    let prepared = ready(computers.restore());
    assert_eq!(prepared.review.missing, 2);
    assert_eq!(prepared.review.blobs, u64::from(MESSAGES) - 2);
    // An IMAP account's, so the server has them still.
    assert_eq!(prepared.review.messages, u64::from(MESSAGES));
    let blobs = BlobStore::open(&prepared.folder().join("blobs")).unwrap();
    for n in 0..MESSAGES {
        let there = blobs.path(&BlobStore::key(&raw(n))).exists();
        assert_eq!(there, n != 3 && n != 5);
    }
}

#[test]
fn settings_with_mistakes_are_reported_and_only_the_accounts_stop_it() {
    let computers = Computers::new();
    let (config, keys) = (settings(SettingsFile::Config), settings(SettingsFile::Keys));
    let rules = EntryPath::Rules(AccountKey::parse("work").unwrap());
    let mut forged = computers.forged();
    let broken = "[reader]\nreply = \"nobody\"\n[[open_with]]\nname = \"A\"\ncommand = [\"a\", \"{file}\"]\n";
    forged.files.insert(config.clone(), broken.into());
    forged.files.insert(keys.clone(), "archive = 7\n".into());
    forged.files.insert(rules.clone(), "keep".into());
    let layout = settings(SettingsFile::Layout);
    forged.files.insert(layout, vec![0xFF, 0x00]);
    computers.forge(&forged);
    let mut prepared = ready(computers.restore());
    let unusable: Vec<_> = prepared
        .review
        .unusable
        .iter()
        .map(|found| (found.file.clone(), found.errors.len()))
        .collect();
    assert_eq!(unusable, [(config.clone(), 1), (keys, 1), (rules, 1)]);
    // A command nobody could be shown stays off whatever is asked.
    assert!(prepared.review.open_with.is_empty());
    prepared.keep_open_with().unwrap();
    let text = fs::read_to_string(prepared.folder().join("config.toml")).unwrap();
    assert!(text.contains("\nreply = \"nobody\"\n") && text.contains("\n# [[open_with]]\n"));
    let keys = fs::read_to_string(prepared.folder().join("keys.toml")).unwrap();
    assert_eq!(keys, "archive = 7\n");
    drop(prepared);

    // Neither does one in a file that can't be read at all.
    for bytes in [
        &b"x = \xFF\n[[open_with]]\n"[..],
        b"[reader\n[[open_with]]\n",
    ] {
        forged.files.insert(config.clone(), bytes.to_vec());
        computers.forge(&forged);
        let prepared = ready(computers.restore());
        assert!(prepared.review.unusable[0].file == config);
        let text = fs::read_to_string(prepared.folder().join("config.toml")).unwrap();
        assert!(text.lines().all(|line| line.starts_with('#')), "{text}");
    }

    let accounts = settings(SettingsFile::Accounts);
    for (bytes, errors) in [(&b"[[account]]\nadress = 1\n"[..], true), (b"\xFF", false)] {
        forged.files.insert(accounts.clone(), bytes.to_vec());
        computers.forge(&forged);
        match computers.refused() {
            RestoreError::Accounts {
                sealwax,
                errors: found,
            } => {
                assert!(!sealwax.is_empty());
                assert_eq!(!found.is_empty(), errors);
            }
            other => panic!("{other}"),
        }
    }
    // A store without any account in the settings has none to show.
    forged.files.remove(&accounts);
    computers.forge(&forged);
    let prepared = ready(computers.restore());
    assert!(prepared.review.accounts.is_empty());
}

#[test]
fn a_file_that_is_no_sound_backup_is_refused_and_leaves_nothing() {
    let computers = Computers::new();
    let damaged = |error: RestoreError| match error {
        RestoreError::Backup(ReadError::Damaged(what)) => what,
        other => panic!("{other}"),
    };
    let forged = computers.forged();
    let key = BlobStore::key(&raw(0));

    let mut more = forged.clone();
    more.files
        .insert(EntryPath::Blob(BlobStore::key(b"x")), b"x".into());
    let mut fewer = forged.clone();
    fewer.files.remove(&EntryPath::Blob(key));
    let mut unknown = forged.clone();
    unknown.missing.push(BlobKey([7; 32]));
    for files in [&more, &fewer, &unknown] {
        computers.forge(files);
        assert_eq!(
            damaged(computers.refused()),
            "its mail and its message files don't agree"
        );
    }
    let mut known = fewer;
    known.missing.push(key);
    computers.forge(&known);
    assert_eq!(ready(computers.restore()).review.missing, 1);

    let signature = |path: &str| EntryPath::Signature(SignaturePath::parse(path).unwrap());
    for names in [["a", "a/b"], ["a/b/c", "a/b/c/d"]] {
        let mut clash = forged.clone();
        for name in names {
            clash.files.insert(signature(name), b"x".into());
        }
        computers.forge(&clash);
        assert_eq!(
            damaged(computers.refused()),
            "two of its files have one name"
        );
    }
    let mut long = forged.clone();
    long.files.insert(signature(&"å".repeat(200)), b"x".into());
    computers.forge(&long);
    assert!(matches!(damaged(computers.refused()), _));

    let mut no_store = forged.clone();
    no_store.files.insert(EntryPath::Store, b"nothing".into());
    computers.forge(&no_store);
    assert_eq!(damaged(computers.refused()), "its mail can't be read");
    let mut other_schema = forged.clone();
    other_schema.schema = 14;
    computers.forge(&other_schema);
    assert!(matches!(
        damaged(computers.refused()),
        "its mail is of another version" | "a part of its mail is missing"
    ));
    let mut newer = forged.clone();
    newer.schema = SCHEMA_VERSION as u32 + 1;
    computers.forge(&newer);
    assert!(matches!(
        computers.refused(),
        RestoreError::Backup(ReadError::Newer)
    ));
    let mut huge = forged.clone();
    huge.bytes = u64::MAX / 2;
    computers.forge(&huge);
    assert!(matches!(
        computers.refused(),
        RestoreError::NoSpace { needed } if needed > u64::MAX / 2
    ));

    computers.forge(&forged);
    let whole = fs::read(&computers.file).unwrap();
    for end in [whole.len() / 2, whole.len() - 1] {
        fs::write(&computers.file, &whole[..end]).unwrap();
        damaged(computers.refused());
    }
    fs::write(&computers.file, "From: a@example.test\n").unwrap();
    assert!(matches!(
        computers.refused(),
        RestoreError::Backup(ReadError::NotABackup)
    ));
    fs::remove_file(&computers.file).unwrap();
    fs::create_dir(&computers.file).unwrap();
    assert!(matches!(
        computers.refused(),
        RestoreError::Backup(ReadError::NotABackup)
    ));
    fs::remove_dir(&computers.file).unwrap();
    assert!(matches!(
        computers.refused(),
        RestoreError::Backup(ReadError::Io(_))
    ));
    fs::write(&computers.file, &whole).unwrap();
    let wrong = Request {
        passphrase: Passphrase::new("feil hest batteri stift".into()),
        ..computers.request()
    };
    assert!(matches!(
        run(&wrong, &Cancel::default(), &mut |_| {}),
        Err(RestoreError::Backup(ReadError::WrongPassphrase))
    ));
    assert!(!computers.new.data.join("restore").exists());
    assert!(computers.restore().is_ok());
}

#[test]
fn a_cancelled_restore_leaves_nothing() {
    let computers = Computers::new();
    computers.export();
    let mut steps = 0;
    let mut seen = Vec::new();
    let prepared = run(&computers.request(), &Cancel::default(), &mut |progress| {
        steps += 1;
        seen.push(progress);
    });
    drop(ready(prepared));
    assert_eq!(seen.last(), Some(&Progress::Checking));
    assert!(
        matches!(seen[steps - 2], Progress::Reading { done, total } if done == total && done > 0)
    );
    for at in [1, steps / 3, steps - 1, steps] {
        let cancel = Cancel::default();
        let mut step = 0;
        let result = run(&computers.request(), &cancel, &mut |_| {
            step += 1;
            if step == at {
                cancel.cancel();
            }
        });
        assert!(matches!(result, Err(RestoreError::Cancelled)), "{at}");
        assert!(!computers.new.data.join("restore").exists());
    }
}

#[test]
fn one_at_a_time_and_a_crash_is_cleared_up() {
    let computers = Computers::new();
    computers.export();
    let leftovers = computers.new.data.join("restore");
    fs::create_dir_all(leftovers.join("blobs/00")).unwrap();
    fs::write(leftovers.join("accounts.toml"), "old").unwrap();

    let prepared = ready(run(&computers.request(), &Cancel::default(), &mut |_| {}));
    assert!(!leftovers.join("blobs/00").exists());
    // The user is looking at it.
    clear_leftovers(&computers.new);
    assert!(leftovers.exists());
    assert!(matches!(
        run(&computers.request(), &Cancel::default(), &mut |_| {}),
        Err(RestoreError::Busy)
    ));
    let request = export::Request {
        dirs: computers.new.clone(),
        blobs: BlobStore::open(&computers.new.blobs_dir()).unwrap(),
        target: computers.file.with_extension("other"),
        passphrase: passphrase(),
    };
    assert!(matches!(
        export::run_lightly(&request, &Cancel::default(), &mut |_| {}),
        Err(ExportError::Busy)
    ));
    assert!(leftovers.join("accounts.toml").exists());
    drop(prepared);

    fs::create_dir_all(&leftovers).unwrap();
    clear_leftovers(&computers.new);
    assert!(!leftovers.exists());
}

#[test]
fn a_started_restore_reports_and_answers_once() {
    let computers = Computers::new();
    computers.export();
    let restore = start(computers.request(), Cancel::default()).unwrap();
    let prepared = ready(restore.done.recv_blocking().unwrap());
    assert_eq!(prepared.review.messages, u64::from(MESSAGES));
    assert_eq!(restore.progress.try_recv(), Ok(Progress::Checking));
}
