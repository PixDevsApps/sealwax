//! Backups made from a store in use (ADR-036): what is in one, deletions meanwhile, cancelling,
//! and `kill -9` at points through the whole export.

use rusqlite::Connection;
use sealwax_domain::backup::EntryPath;
use sealwax_domain::model::{BlobKey, FolderId, FolderRole, MessageId};
use sealwax_infrastructure::backup::archive::ArchiveReader;
use sealwax_infrastructure::backup::export::{
    self, ExportError, Exported, Progress, Request, run_lightly,
};
use sealwax_infrastructure::backup::seal::{self, Passphrase};
use sealwax_infrastructure::backup::{ReadError, clear_leftovers};
use sealwax_infrastructure::blobs::BlobStore;
use sealwax_infrastructure::cancel::Cancel;
use sealwax_infrastructure::ingest::{RawMessage, ingest_raw};
use sealwax_infrastructure::store::{FolderSpec, NewAccount, SCHEMA_VERSION, Store, StoreOptions};
use sealwax_infrastructure::xdg::SealwaxDirs;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const PASSPHRASE: &str = "korrekt hest batteri stift";
const CRASH_DIR: &str = "SEALWAX_BACKUP_CRASH_DIR";
const CRASH_AT: &str = "SEALWAX_BACKUP_CRASH_AT";

fn scratch() -> tempfile::TempDir {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/scratch");
    fs::create_dir_all(&base).unwrap();
    tempfile::Builder::new()
        .prefix("backup-")
        .tempdir_in(base)
        .unwrap()
}

/// Stops a test's writer thread, also when the test fails: its scope would wait for ever.
struct StopOnDrop<'a>(&'a AtomicBool);

impl Drop for StopOnDrop<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

struct Profile {
    dirs: SealwaxDirs,
    blobs: BlobStore,
    store: Store,
    target: PathBuf,
}

impl Profile {
    fn open(root: &Path) -> Profile {
        let dirs = SealwaxDirs::under(root);
        fs::create_dir_all(&dirs.config).unwrap();
        let blobs = BlobStore::open(&dirs.blobs_dir()).unwrap();
        let store = open_store(&dirs.store_file(), &blobs);
        Profile {
            dirs,
            blobs,
            store,
            target: root.join("mail.sealwax-backup"),
        }
    }

    fn folder(&self) -> FolderId {
        let account = self
            .store
            .add_account(NewAccount {
                name: "Kari".into(),
                address: "kari@example.test".into(),
            })
            .recv_blocking()
            .unwrap()
            .value;
        self.store
            .upsert_folder(FolderSpec::local(account, "INBOX", FolderRole::Inbox))
            .recv_blocking()
            .unwrap()
            .value
    }

    fn ingest(&self, folder: FolderId, numbers: std::ops::Range<u32>) -> Vec<MessageId> {
        let messages = numbers
            .map(|n| RawMessage {
                folder,
                raw: raw(n),
                ..RawMessage::default()
            })
            .collect();
        ingest_raw(&self.store, &self.blobs, messages)
            .unwrap()
            .ids
            .into_iter()
            .flatten()
            .collect()
    }

    /// Deletes messages as the app does: the rows, then the files nothing needs.
    fn delete(&self, ids: Vec<MessageId>) -> Vec<BlobKey> {
        let removed = self.store.remove(ids).recv_blocking().unwrap();
        for key in &removed.orphaned_blobs {
            self.blobs.remove(key).unwrap();
        }
        removed.orphaned_blobs
    }

    fn request(&self) -> Request {
        Request {
            dirs: self.dirs.clone(),
            blobs: self.blobs.clone(),
            target: self.target.clone(),
            passphrase: passphrase(),
        }
    }

    fn export(&self) -> Result<Exported, ExportError> {
        run_lightly(&self.request(), &Cancel::default(), &mut |_| {})
    }

    fn part(&self) -> PathBuf {
        self.target.with_extension("sealwax-backup.part")
    }

    fn staging(&self) -> PathBuf {
        self.dirs.data.join("backup-tmp")
    }

    fn assert_no_leftovers(&self) {
        assert!(!self.part().exists());
        assert!(!self.staging().exists());
    }
}

fn open_store(path: &Path, blobs: &BlobStore) -> Store {
    let options = StoreOptions {
        blobs: Some(blobs.clone()),
        ..StoreOptions::default()
    };
    Store::open(path, options).unwrap()
}

fn passphrase() -> Passphrase {
    Passphrase::new(PASSPHRASE.to_owned())
}

fn raw(n: u32) -> Vec<u8> {
    format!(
        "From: Avsender {n} <avsender{n}@example.test>\r\nTo: kari@example.test\r\n\
         Subject: Melding {n}\r\nDate: Mon, 05 Oct 2026 09:{:02}:00 +0000\r\n\
         Message-ID: <m{n}@example.test>\r\n\r\nInnhold {n} bringebær {}\r\n",
        n % 60,
        "fyll ".repeat(n as usize * 37 % 1_000)
    )
    .into_bytes()
}

/// Everything in a backup, checked to its end.
struct Contents {
    files: BTreeMap<String, Vec<u8>>,
    blobs: BTreeMap<BlobKey, Vec<u8>>,
    missing: Vec<BlobKey>,
    damaged: Vec<BlobKey>,
    accounts: Vec<[String; 4]>,
}

fn read(path: &Path) -> Result<Contents, ReadError> {
    let input = BufReader::new(File::open(path).map_err(ReadError::Io)?);
    let plain = seal::open(input, &passphrase())?;
    let mut archive = ArchiveReader::new(plain, SCHEMA_VERSION as u32)?;
    let (mut files, mut blobs) = (BTreeMap::new(), BTreeMap::new());
    while let Some((path, _)) = archive.next()? {
        let mut bytes = Vec::new();
        archive.read_to_end(&mut bytes)?;
        match path {
            EntryPath::Blob(key) => drop(blobs.insert(key, bytes)),
            path => drop(files.insert(path.to_string(), bytes)),
        }
    }
    let end = archive.end().unwrap();
    Ok(Contents {
        files,
        blobs,
        missing: end.missing.clone(),
        damaged: end.damaged.clone(),
        accounts: archive
            .manifest()
            .accounts
            .iter()
            .map(|a| [&a.name, &a.address, &a.incoming, &a.outgoing].map(String::clone))
            .collect(),
    })
}

/// Unpacks a backup's store and messages, opens them as Sealwax would, and checks that every
/// message is there and can be found. Returns how many there are.
fn assert_restorable(contents: &Contents, root: &Path) -> usize {
    let blobs = BlobStore::open(&root.join("blobs")).unwrap();
    for (key, bytes) in &contents.blobs {
        assert_eq!(BlobStore::key(bytes), *key);
        // Not `put`, whose sync for each would take most of the test.
        let path = blobs.path(key);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    let path = root.join("store.sqlite");
    fs::write(&path, &contents.files["store.sqlite"]).unwrap();
    let conn = Connection::open(&path).unwrap();
    let named: BTreeSet<BlobKey> = conn
        .prepare("SELECT DISTINCT blob_key FROM messages WHERE blob_key IS NOT NULL")
        .unwrap()
        .query_map([], |row| row.get::<_, [u8; 32]>(0).map(BlobKey))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(named.iter().eq(contents.blobs.keys()));
    drop(conn);

    let store = open_store(&path, &blobs);
    // Answered once the writer has started, and with it the index's rebuild.
    store.ingest(Vec::new()).recv_blocking().unwrap();
    while store.index_progress().is_some() {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(store.check().recv_blocking().unwrap(), Vec::<String>::new());
    let found = store
        .search("bringebær", None, u32::MAX)
        .recv_blocking()
        .unwrap()
        .value;
    assert_eq!(found.len(), named.len());
    store.close().unwrap();
    named.len()
}

#[test]
fn a_backup_holds_the_mail_and_the_settings_and_nothing_else() {
    let dir = scratch();
    let profile = Profile::open(dir.path());
    let inbox = profile.folder();
    let ids = profile.ingest(inbox, 0..60);
    profile.delete(ids[..10].to_vec());
    // What must not be in it.
    let stray = profile.blobs.put(b"SECRET no row needs this").unwrap();
    for (name, text) in [
        ("accounts-pending", "SECRET"),
        ("config.toml.bak", "SECRET"),
        ("config.toml", "[appearance]\n"),
    ] {
        fs::write(profile.dirs.config.join(name), text).unwrap();
    }
    fs::create_dir_all(profile.dirs.data.join("keyrings")).unwrap();
    fs::write(profile.dirs.data.join("keyrings/login"), "SECRET").unwrap();
    fs::write(&profile.target, "an older backup").unwrap();

    let mut steps = Vec::new();
    // The one export here with the real lock.
    let exported = export::run(&profile.request(), &Cancel::default(), &mut |step| {
        steps.push(step)
    })
    .unwrap();
    profile.assert_no_leftovers();
    let metadata = fs::metadata(&profile.target).unwrap();
    assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
    assert_eq!(
        exported,
        Exported {
            bytes: metadata.len(),
            messages: 50,
            blobs: 50,
            ..Exported::default()
        }
    );
    assert_eq!(steps.first(), Some(&Progress::Copying));
    assert_eq!(steps.last(), Some(&Progress::Finishing));
    let Some(Progress::Writing { done, total }) = steps.iter().rev().nth(1) else {
        panic!("no progress");
    };
    assert_eq!(done, total);

    let contents = read(&profile.target).unwrap();
    assert!(contents.files.keys().eq(["config.toml", "store.sqlite"]));
    assert!(!contents.blobs.contains_key(&stray));
    assert_eq!(
        contents.accounts,
        [["Kari", "kari@example.test", "", ""].map(str::to_owned)]
    );
    let secret = |bytes: &Vec<u8>| bytes.windows(6).any(|part| part == b"SECRET");
    assert!(!contents.files.values().any(secret));
    assert_eq!(
        assert_restorable(&contents, &dir.path().join("restored")),
        50
    );
}

#[test]
fn messages_stored_and_deleted_during_a_backup_neither_spoil_it_nor_stay() {
    let dir = scratch();
    let profile = Profile::open(dir.path());
    let inbox = profile.folder();
    profile.ingest(inbox, 0..200);
    let stop = AtomicBool::new(false);
    let mut gone = Vec::new();
    std::thread::scope(|scope| {
        let writer = scope.spawn(|| {
            let mut gone = Vec::new();
            let mut kept = Vec::new();
            let mut next = 200;
            while !stop.load(Ordering::Relaxed) {
                let mut ids = profile.ingest(inbox, next..next + 8);
                next += 8;
                kept.push(ids.pop().unwrap());
                gone.extend(profile.delete(ids));
                // One of the first ones too, which the copy has rows for.
                let old = MessageId(i64::from(next - 200) / 8);
                if old.0 < 150 {
                    gone.extend(profile.delete(vec![old]));
                }
            }
            gone
        });
        let stopping = StopOnDrop(&stop);
        for round in 0..6 {
            let exported = profile.export().unwrap();
            assert_eq!((exported.missing, exported.damaged), (0, 0));
            assert_eq!(exported.blobs, exported.messages);
            let contents = read(&profile.target).unwrap();
            assert_restorable(&contents, &dir.path().join(format!("restored-{round}")));
        }
        drop(stopping);
        gone = writer.join().unwrap();
    });
    assert!(gone.len() > 20, "{}", gone.len());
    assert!(gone.iter().all(|key| !profile.blobs.contains(key)));
    assert_eq!(
        profile.store.check().recv_blocking().unwrap(),
        Vec::<String>::new()
    );
}

/// Deleted exactly between the copy and the reading of its file.
#[test]
fn a_message_deleted_after_the_copy_is_still_in_the_backup() {
    let dir = scratch();
    let profile = Profile::open(dir.path());
    let inbox = profile.folder();
    let ids = profile.ingest(inbox, 0..20);
    let mut gone = Vec::new();
    run_lightly(&profile.request(), &Cancel::default(), &mut |step| {
        if matches!(step, Progress::Writing { .. }) && gone.is_empty() {
            gone = profile.delete(ids.clone());
            assert!(gone.iter().all(|key| profile.blobs.contains(key)));
        }
    })
    .unwrap();
    assert_eq!(gone.len(), 20);
    assert!(gone.iter().all(|key| !profile.blobs.contains(key)));
    let contents = read(&profile.target).unwrap();
    assert_eq!(
        assert_restorable(&contents, &dir.path().join("restored")),
        20
    );
}

#[test]
fn missing_and_damaged_messages_are_counted_not_fatal() {
    let dir = scratch();
    let profile = Profile::open(dir.path());
    let inbox = profile.folder();
    profile.ingest(inbox, 0..10);
    let keys: Vec<BlobKey> = (0..10).map(|n| BlobStore::key(&raw(n))).collect();
    fs::remove_file(profile.blobs.path(&keys[1])).unwrap();
    fs::write(profile.blobs.path(&keys[2]), "changed").unwrap();
    fs::set_permissions(
        profile.blobs.path(&keys[3]),
        fs::Permissions::from_mode(0o0),
    )
    .unwrap();
    let exported = profile.export().unwrap();
    assert_eq!(
        (exported.blobs, exported.missing, exported.damaged),
        (8, 2, 1)
    );
    let contents = read(&profile.target).unwrap();
    let missing: BTreeSet<_> = contents.missing.into_iter().collect();
    assert_eq!(missing, BTreeSet::from([keys[1], keys[3]]));
    assert_eq!(contents.damaged, [keys[2]]);
}

#[test]
fn a_cancelled_backup_leaves_everything_as_it_was() {
    let dir = scratch();
    let profile = Profile::open(dir.path());
    let inbox = profile.folder();
    let ids = profile.ingest(inbox, 0..40);
    fs::write(&profile.target, "an older backup").unwrap();
    let mut steps = 0;
    run_lightly(&profile.request(), &Cancel::default(), &mut |_| steps += 1).unwrap();
    fs::write(&profile.target, "an older backup").unwrap();
    for at in [1, 2, 3, steps / 2, steps - 1, steps] {
        let cancel = Cancel::default();
        let mut step = 0;
        let result = run_lightly(&profile.request(), &cancel, &mut |_| {
            step += 1;
            if step == at {
                cancel.cancel();
            }
        });
        assert!(
            matches!(result, Err(ExportError::Cancelled)),
            "{at} of {steps}: {result:?}"
        );
        assert_eq!(fs::read(&profile.target).unwrap(), b"an older backup");
        profile.assert_no_leftovers();
    }
    // The hold went with it.
    let gone = profile.delete(ids);
    assert!(gone.iter().all(|key| !profile.blobs.contains(key)));
}

#[test]
fn one_backup_at_a_time_and_a_setting_that_cannot_be_read_ends_it() {
    let dir = scratch();
    let profile = Profile::open(dir.path());
    let inbox = profile.folder();
    profile.ingest(inbox, 0..5);
    let mut refused = 0;
    run_lightly(&profile.request(), &Cancel::default(), &mut |_| {
        assert!(matches!(profile.export(), Err(ExportError::Busy)));
        let staged = profile.staging().exists();
        clear_leftovers(&profile.dirs);
        assert_eq!(profile.staging().exists(), staged);
        refused += 1;
    })
    .unwrap();
    assert!(refused > 5);
    read(&profile.target).unwrap();

    fs::create_dir(profile.dirs.keys_file()).unwrap();
    let error = profile.export().unwrap_err();
    assert!(matches!(&error, ExportError::Settings { file, .. }
        if file.to_string() == "keys.toml"));
    profile.assert_no_leftovers();
    read(&profile.target).unwrap();

    fs::remove_dir(profile.dirs.keys_file()).unwrap();
    fs::write(
        profile.dirs.accounts_file(),
        "[[account]]\nkey = \"secret\n",
    )
    .unwrap();
    let error = profile.export().unwrap_err();
    assert!(matches!(&error, ExportError::Accounts(errors) if errors[0].line == 2));
    assert!(!error.to_string().contains("secret"), "{error}");
    profile.assert_no_leftovers();
    read(&profile.target).unwrap();
}

/// With a file-size limit, which gives the error FAT32 does. The limit and its signal are the
/// whole process's, so a child has them. It holds for the store too, so the mail is larger.
#[test]
fn a_file_the_disk_does_not_take_is_named_as_that() {
    let dir = scratch();
    let profile = Profile::open(dir.path());
    let inbox = profile.folder();
    let mut large = raw(1);
    large.resize(8 * 1024 * 1024, b'x');
    let message = RawMessage {
        folder: inbox,
        raw: large,
        ..RawMessage::default()
    };
    ingest_raw(&profile.store, &profile.blobs, vec![message]).unwrap();
    profile.store.close().unwrap();
    let child =
        r#"trap '' XFSZ; ulimit -f 4096; exec "$0" --ignored --exact export_child --nocapture"#;
    let output = Command::new("bash")
        .args(["-c", child])
        .arg(std::env::current_exe().unwrap())
        .env(CRASH_DIR, dir.path())
        .env(CRASH_AT, "never")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("result TooLargeForDisk"), "{text}");
    assert!(!dir.path().join("mail.sealwax-backup").exists());
    assert!(!dir.path().join("mail.sealwax-backup.part").exists());
}

#[test]
fn a_started_backup_reports_and_can_be_cancelled() {
    let dir = scratch();
    let profile = Profile::open(dir.path());
    let inbox = profile.folder();
    profile.ingest(inbox, 0..5);
    let started = export::start(profile.request(), Cancel::default()).unwrap();
    assert_eq!(started.done.recv_blocking().unwrap().unwrap().messages, 5);
    assert!(started.progress.recv_blocking().is_ok());
    fs::remove_file(&profile.target).unwrap();
    let cancel = Cancel::default();
    let started = export::start(profile.request(), cancel.clone()).unwrap();
    cancel.cancel();
    let result = started.done.recv_blocking().unwrap();
    assert!(matches!(result, Err(ExportError::Cancelled)), "{result:?}");
    assert!(!profile.target.exists());
}

/// The child of the tests that need a process of their own. It exports while another thread
/// stores and deletes mail, and at the step `CRASH_AT` says so and waits to be killed.
#[test]
#[ignore = "run by the tests that stop it"]
fn export_child() {
    let Some(root) = std::env::var_os(CRASH_DIR) else {
        return;
    };
    let at = std::env::var(CRASH_AT).unwrap();
    let profile = Profile::open(Path::new(&root));
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        if at != "never" {
            let inbox = profile.store.folders().recv_blocking().unwrap().value[0].id;
            let (profile, stop) = (&profile, &stop);
            scope.spawn(move || {
                let mut next = 100_000 + std::process::id() % 1_000 * 1_000;
                while !stop.load(Ordering::Relaxed) {
                    let mut ids = profile.ingest(inbox, next..next + 4);
                    next += 4;
                    ids.pop();
                    profile.delete(ids);
                }
            });
        }
        let stopping = StopOnDrop(&stop);
        let mut step = 0;
        let result = run_lightly(&profile.request(), &Cancel::default(), &mut |progress| {
            step += 1;
            let here = match at.as_str() {
                "finishing" => progress == Progress::Finishing,
                at => at == step.to_string(),
            };
            if here {
                println!("at {step}");
                std::io::stdout().flush().unwrap();
                loop {
                    std::thread::park();
                }
            }
            if at.starts_with("after") && step == 1 {
                println!("at {step}");
                std::io::stdout().flush().unwrap();
            }
        });
        if at == "renamed" {
            println!("at the end");
            std::io::stdout().flush().unwrap();
            loop {
                std::thread::park();
            }
        }
        drop(stopping);
        match result {
            Ok(_) => println!("result Ok"),
            Err(error) => println!("result {error:?}"),
        }
    });
}

#[test]
fn kill_during_a_backup_leaves_the_old_file_or_the_new_one_and_a_sound_store() {
    let dir = scratch();
    let profile = Profile::open(dir.path());
    let inbox = profile.folder();
    profile.ingest(inbox, 0..120);
    profile.export().unwrap();
    let Profile {
        dirs, store, blobs, ..
    } = profile;
    store.close().unwrap();
    drop(blobs);

    // At a step each, then some time after the first one: inside the copy, the syncs, the rename.
    let steps = [1, 2, 3, 4, 5, 8, 12, 20, 30, 45, 60, 80, 100, 120].map(|n| n.to_string());
    let delays = [0, 1, 2, 4, 7, 11, 16, 23, 35, 60, 90, 140];
    let rounds = steps
        .into_iter()
        .chain(["finishing".to_owned(), "renamed".to_owned()])
        .map(|at| (at, 0))
        .chain(delays.map(|delay| ("after".to_owned(), delay)));
    let (mut unfinished, mut replaced) = (0, 0);
    for (at, delay) in rounds {
        let target = dir.path().join("mail.sealwax-backup");
        let old = fs::read(&target).unwrap();
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "export_child", "--nocapture"])
            .env(CRASH_DIR, dir.path())
            .env(CRASH_AT, &at)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let reached = BufReader::new(child.stdout.take().unwrap())
            .lines()
            .map_while(Result::ok)
            .any(|line| line.contains("at "));
        assert!(reached, "{at}: the child never got there");
        std::thread::sleep(Duration::from_millis(delay));
        child.kill().unwrap();
        child.wait().unwrap();

        let contents = read(&target).unwrap();
        if fs::read(&target).unwrap() == old {
            unfinished += 1;
        } else {
            replaced += 1;
            assert_restorable(
                &contents,
                &dir.path().join(format!("restored-{at}-{delay}")),
            );
        }
        let part = dir.path().join("mail.sealwax-backup.part");
        if part.exists() {
            assert!(read(&part).is_err(), "{at}+{delay}");
        }

        // The next start, and the next export over what is left.
        clear_leftovers(&dirs);
        assert!(!dirs.data.join("backup-tmp").exists());
        let profile = Profile::open(dir.path());
        assert_eq!(
            profile.store.check().recv_blocking().unwrap(),
            Vec::<String>::new(),
            "{at}+{delay}"
        );
        let exported = profile.export().unwrap();
        assert_eq!((exported.missing, exported.damaged), (0, 0));
        profile.assert_no_leftovers();
        profile.store.close().unwrap();
    }
    read(&dir.path().join("mail.sealwax-backup")).unwrap();
    assert!(
        unfinished >= 15 && replaced >= 1,
        "{unfinished} unfinished, {replaced} replaced"
    );
    eprintln!("kill -9 during a backup: {unfinished} unfinished, {replaced} replaced");
}
