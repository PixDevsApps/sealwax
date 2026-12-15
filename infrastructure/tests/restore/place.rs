//! A restored profile moved into the place of an empty one: what is replaced and what is kept,
//! only where nobody has an account, and crashes at every step, each ending in the old profile or
//! the new one.

use super::*;
use sealwax_infrastructure::accounts::{self, AccountPaths, Pending, PendingOp};
use sealwax_infrastructure::backup::place::{
    NotReady, PlaceError, Placed, Ready, finish, finish_stepwise,
};
use sealwax_infrastructure::xdg::ensure_private_dir;
use std::io;
use std::process::Command;

const CRASH_DIR: &str = "SEALWAX_TEST_PLACE_DIR";
const CRASH_AT: &str = "SEALWAX_TEST_PLACE_AT";
const OWN_CONFIG: &str = "[reader]\nreply = \"sender\"\n";

type Tree = BTreeMap<PathBuf, (u32, Vec<u8>)>;

impl Computers {
    /// With a backup made, and some settings of the new computer's own.
    fn with_backup() -> Computers {
        let computers = Computers::new();
        computers.export();
        let new = &computers.new;
        for dir in [&new.config, &new.rules_dir(), &new.state] {
            ensure_private_dir(dir).unwrap();
        }
        fs::create_dir(new.config.join("signatures")).unwrap();
        fs::write(new.config_file(), OWN_CONFIG).unwrap();
        fs::write(new.rules_dir().join("work.sieve"), "discard;\n").unwrap();
        fs::write(new.blobs_dir().join("stray"), "x").unwrap();
        computers
    }

    fn new_root(&self) -> PathBuf {
        self._root.path().join("new")
    }

    fn profile(&self) -> Tree {
        tree(&self.new_root())
    }

    fn pending(&self) -> Vec<(PendingOp, AccountKey)> {
        let pending = Pending::new(AccountPaths::new(&self.new).pending);
        pending.list().unwrap()
    }

    /// Runs a restore up to its mark.
    fn make_ready(&self) -> Ready {
        let mut prepared = ready(run(&self.request(), &Cancel::default(), &mut |_| {}));
        prepared.make_ready().unwrap()
    }

    /// Checks that the profile is the old computer's, whole, and opens it.
    fn assert_restored(&self, at: &str) {
        let (old, new) = (&self.old, &self.new);
        for (from, to) in [
            (old.accounts_file(), new.accounts_file()),
            (old.keys_file(), new.keys_file()),
            (old.layout_file(), new.layout_file()),
        ] {
            assert_eq!(fs::read(from).unwrap(), fs::read(to).unwrap(), "{at}");
        }
        let config = fs::read_to_string(new.config_file()).unwrap();
        assert!(config.starts_with("[reader]\nreply = \"all\"\n"), "{at}");
        for folder in ["rules", "signatures"] {
            let same = tree(&old.config.join(folder)).into_keys();
            assert!(same.eq(tree(&new.config.join(folder)).into_keys()), "{at}");
        }
        let kept = new.config.join("config.toml.before-restore");
        assert_eq!(fs::read_to_string(kept).unwrap(), OWN_CONFIG, "{at}");
        let kept = new.config.join("rules.before-restore/work.sieve");
        assert_eq!(fs::read_to_string(kept).unwrap(), "discard;\n", "{at}");
        let key = AccountKey::parse("work").unwrap();
        assert_eq!(self.pending(), [(PendingOp::Restored, key)], "{at}");

        let blobs = BlobStore::open(&new.blobs_dir()).unwrap();
        for n in 0..MESSAGES {
            let bytes = blobs.get(&BlobStore::key(&raw(n))).unwrap();
            assert!(bytes == raw(n), "{at}");
        }
        assert!(!new.blobs_dir().join("stray").exists(), "{at}");
        let store = open_store(new, &blobs);
        assert_eq!(
            store.accounts().recv_blocking().unwrap().value.len(),
            1,
            "{at}"
        );
        let problems = store.check().recv_blocking().unwrap();
        assert_eq!(problems, Vec::<String>::new(), "{at}");
        store.close().unwrap();
    }

    /// Nothing of the restore itself is left.
    fn assert_tidy(&self, at: &str) {
        let left: Vec<_> = self
            .profile()
            .into_keys()
            .filter(|path| {
                path.starts_with("data/sealwax/restore")
                    || path.components().any(|part| part.as_os_str() == ".restore")
            })
            .collect();
        assert!(left.is_empty(), "{at}: {left:?}");
    }
}

/// `tree` without what a restore keeps for itself until it is done.
fn without_restore(mut tree: Tree) -> Tree {
    tree.retain(|path, _| {
        !path.starts_with("data/sealwax/restore")
            && !path.components().any(|part| part.as_os_str() == ".restore")
            && !path.ends_with("accounts-pending")
    });
    tree
}

/// The two are the same, or it says which files differ.
fn assert_same(before: &Tree, after: &Tree, at: &str) {
    let differ: BTreeSet<_> = before
        .iter()
        .filter(|(path, file)| after.get(*path) != Some(file))
        .chain(after.iter().filter(|(path, _)| !before.contains_key(*path)))
        .map(|(path, _)| path)
        .collect();
    assert!(differ.is_empty(), "{at}: {differ:?}");
}

/// Stops at the step `at`, counted from 0, as a crash would.
fn stop_at(at: usize) -> impl FnMut(&'static str) -> io::Result<()> {
    let mut step = 0;
    move |_| {
        step += 1;
        if step > at {
            return Err(io::Error::other("stopped"));
        }
        Ok(())
    }
}

fn copy_tree(from: &Path, to: &Path) {
    let copied = Command::new("cp").arg("-a").args([from, to]).status();
    assert!(copied.unwrap().success());
}

#[test]
fn a_restored_profile_takes_an_empty_ones_place() {
    let computers = Computers::with_backup();
    let before = computers.profile();
    assert_eq!(finish(&computers.new).unwrap(), Placed::Nothing);
    let waiting = computers.make_ready();
    assert_same(&before, &without_restore(computers.profile()), "waiting");

    // It waits for the next start: nothing clears it or takes its place, and that start waits
    // for this process to end.
    clear_leftovers(&computers.new);
    let again = || run(&computers.request(), &Cancel::default(), &mut |_| {});
    assert!(matches!(again(), Err(RestoreError::Busy)));
    let hurried = finish_stepwise(&computers.new, Duration::from_millis(50), &mut |_| Ok(()));
    assert!(matches!(hurried, Err(PlaceError::Busy)));
    drop(waiting);
    assert!(matches!(again(), Err(RestoreError::Busy)));
    clear_leftovers(&computers.new);

    // What a Sealwax that crashed may have left beside its store.
    let logs = ["store.sqlite-wal", "store.sqlite-shm"].map(|log| computers.new.data.join(log));
    let placed = finish_stepwise(&computers.new, Duration::ZERO, &mut |step| {
        // After the look into the store, which would tidy them up.
        if step == "moving" {
            logs.iter().try_for_each(|log| fs::write(log, "stale"))?;
        }
        Ok(())
    });
    assert_eq!(placed.unwrap(), Placed::Restored);
    assert!(logs.iter().all(|log| !log.exists()));
    computers.assert_restored("whole");
    for (path, (mode, _)) in computers.profile() {
        let theirs = path.starts_with("data/sealwax/restore/old")
            || path.to_string_lossy().contains(".before-restore");
        if path.components().count() > 2 && !theirs {
            assert_eq!(mode & 0o077, 0, "{}", path.display());
        }
    }
    assert_eq!(finish(&computers.new).unwrap(), Placed::Nothing);
    clear_leftovers(&computers.new);
    computers.assert_tidy("whole");
}

#[test]
fn a_file_kept_by_an_earlier_restore_stays() {
    let computers = Computers::with_backup();
    let kept = computers.new.config.join("config.toml.before-restore");
    fs::write(&kept, "# earlier\n").unwrap();
    drop(computers.make_ready());
    assert_eq!(finish(&computers.new).unwrap(), Placed::Restored);
    assert_eq!(fs::read_to_string(kept).unwrap(), "# earlier\n");
    let second = computers.new.config.join("config.toml.before-restore-2");
    assert_eq!(fs::read_to_string(second).unwrap(), OWN_CONFIG);
}

/// A dotfile manager's link is kept as a link, and its file isn't written to.
#[test]
fn a_linked_settings_file_is_kept_as_it_is() {
    let computers = Computers::with_backup();
    let dotfile = computers._root.path().join("dotfile.toml");
    fs::write(&dotfile, OWN_CONFIG).unwrap();
    let config = computers.new.config_file();
    fs::remove_file(&config).unwrap();
    std::os::unix::fs::symlink(&dotfile, &config).unwrap();
    drop(computers.make_ready());
    assert_eq!(finish(&computers.new).unwrap(), Placed::Restored);
    computers.assert_restored("linked");
    assert_eq!(fs::read_to_string(&dotfile).unwrap(), OWN_CONFIG);
    assert!(!fs::symlink_metadata(&config).unwrap().is_symlink());
    let kept = computers.new.config.join("config.toml.before-restore");
    assert_eq!(fs::read_link(kept).unwrap(), dotfile);
}

#[test]
fn a_profile_with_an_account_is_never_replaced() {
    let in_store = |computers: &Computers| {
        let blobs = BlobStore::open(&computers.new.blobs_dir()).unwrap();
        let store = open_store(&computers.new, &blobs);
        let account = NewAccount {
            name: "Someone".into(),
            address: "else@example.test".into(),
        };
        store
            .ensure_account(AccountKey::parse("other").unwrap(), account)
            .recv_blocking()
            .unwrap();
        store.close().unwrap();
    };
    let in_file = |computers: &Computers| {
        let accounts = ACCOUNTS.replace("\"work\"", "\"other\"");
        fs::write(computers.new.accounts_file(), accounts).unwrap();
    };
    let unreadable = |computers: &Computers| {
        fs::write(computers.new.accounts_file(), "[[account]\n").unwrap();
    };
    let cases: [&dyn Fn(&Computers); 3] = [&in_store, &in_file, &unreadable];
    for (n, make) in cases.into_iter().enumerate() {
        // Already when the user chose the backup.
        let computers = Computers::with_backup();
        make(&computers);
        let before = computers.profile();
        let mut prepared = ready(run(&computers.request(), &Cancel::default(), &mut |_| {}));
        assert!(
            matches!(prepared.make_ready(), Err(NotReady::NotEmpty)),
            "{n}"
        );
        drop(prepared);
        assert_same(&before, &computers.profile(), &format!("{n}"));

        // Or between that and the next start.
        let computers = Computers::with_backup();
        drop(computers.make_ready());
        make(&computers);
        let before = without_restore(computers.profile());
        assert_eq!(finish(&computers.new).unwrap(), Placed::GivenUp, "{n}");
        assert_same(
            &before,
            &without_restore(computers.profile()),
            &format!("{n}"),
        );
        assert_eq!(finish(&computers.new).unwrap(), Placed::Nothing, "{n}");
        clear_leftovers(&computers.new);
        computers.assert_tidy("given up");
    }
}

#[test]
fn a_restore_with_a_part_gone_is_given_up() {
    for part in [
        "data/sealwax/restore/store.sqlite",
        "data/sealwax/restore/blobs",
        "config/sealwax/.restore",
        "state/sealwax/.restore",
    ] {
        let computers = Computers::with_backup();
        drop(computers.make_ready());
        let path = computers.new_root().join(part);
        if path.is_dir() {
            fs::remove_dir_all(path).unwrap();
        } else {
            fs::remove_file(path).unwrap();
        }
        let before = without_restore(computers.profile());
        assert_eq!(finish(&computers.new).unwrap(), Placed::GivenUp, "{part}");
        assert_same(&before, &without_restore(computers.profile()), part);
        clear_leftovers(&computers.new);
        computers.assert_tidy(part);
    }
}

#[test]
fn an_error_before_the_mark_changes_nothing_and_can_be_tried_again() {
    let computers = Computers::with_backup();
    let mut prepared = ready(run(&computers.request(), &Cancel::default(), &mut |_| {}));
    let before = without_restore(computers.profile());
    let mut stopped = 0;
    let waiting = loop {
        match prepared.make_ready_stepwise(&mut stop_at(stopped)) {
            Ok(waiting) => break waiting,
            Err(NotReady::Io(_)) => {}
            Err(error) => panic!("{error}"),
        }
        stopped += 1;
        assert_same(
            &before,
            &without_restore(computers.profile()),
            &format!("{stopped}"),
        );
        assert!(computers.pending().is_empty(), "{stopped}");
        assert_eq!(finish(&computers.new).unwrap(), Placed::Nothing);
    };
    assert!(stopped >= 10, "{stopped} steps");
    drop((prepared, waiting));
    assert_eq!(finish(&computers.new).unwrap(), Placed::Restored);
    computers.assert_restored("at last");
}

/// Two crashes: at every step of the move, and again at every step of the start after it.
#[test]
fn a_move_stopped_twice_is_finished_by_the_third_start() {
    let computers = Computers::with_backup();
    drop(computers.make_ready());
    let root = computers.new_root();
    let saved = computers._root.path().join("saved");
    let halfway = computers._root.path().join("halfway");
    fs::rename(&root, &saved).unwrap();
    let start = |at| finish_stepwise(&computers.new, Duration::ZERO, &mut stop_at(at));
    let (mut first, mut starts) = (0, 0);
    loop {
        copy_tree(&saved, &root);
        let whole = start(first).is_ok();
        fs::rename(&root, &halfway).unwrap();
        for second in 0.. {
            copy_tree(&halfway, &root);
            let done = start(second).is_ok();
            assert!(finish(&computers.new).is_ok());
            computers.assert_restored(&format!("{first}, {second}"));
            clear_leftovers(&computers.new);
            computers.assert_tidy(&format!("{first}, {second}"));
            fs::remove_dir_all(&root).unwrap();
            starts += 1;
            if done {
                break;
            }
        }
        fs::remove_dir_all(&halfway).unwrap();
        if whole {
            break;
        }
        first += 1;
    }
    assert!(first >= 12, "{first} steps");
    eprintln!("a move stopped twice: {first} steps, {starts} pairs");
}

/// The child of the next test: a restore from start to end that kills itself at a step.
#[test]
#[ignore = "run by the test that stops it"]
fn place_child() {
    let Some(root) = std::env::var_os(CRASH_DIR) else {
        return;
    };
    let root = PathBuf::from(root);
    let at: usize = std::env::var(CRASH_AT).unwrap().parse().unwrap();
    let mut step = 0;
    let mut count = |name: &'static str| {
        if step == at {
            println!("\nat {name}");
            let pid = std::process::id().to_string();
            Command::new("kill").args(["-9", &pid]).status().unwrap();
            std::thread::sleep(Duration::from_secs(60));
        }
        step += 1;
        Ok(())
    };
    let request = Request {
        dirs: SealwaxDirs::under(&root.join("new")),
        source: root.join("mail.tar.age"),
        passphrase: passphrase(),
    };
    let mut prepared = ready(run(&request, &Cancel::default(), &mut |_| {}));
    let waiting = prepared.make_ready_stepwise(&mut count).unwrap();
    drop((prepared, waiting));
    println!("\nmarked");
    finish_stepwise(&request.dirs, Duration::ZERO, &mut count).unwrap();
    println!("\nfinished");
}

#[test]
fn kill_at_every_step_leaves_the_old_profile_or_ends_in_the_new_one() {
    let computers = Computers::with_backup();
    let root = computers.new_root();
    let saved = computers._root.path().join("saved");
    copy_tree(&root, &saved);
    let before = computers.profile();
    let (mut old, mut new) = (0, 0);
    for at in 0.. {
        fs::remove_dir_all(&root).unwrap();
        copy_tree(&saved, &root);
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "place::place_child", "--nocapture"])
            .env(CRASH_DIR, computers._root.path())
            .env(CRASH_AT, at.to_string())
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&output.stdout);
        if text.contains("finished") {
            assert!(output.status.success());
            break;
        }
        assert!(text.contains("\nat "), "{at}: {text}");
        let placed = finish(&computers.new).unwrap();
        clear_leftovers(&computers.new);
        computers.assert_tidy(&text);
        if text.contains("marked") {
            assert_eq!(placed, Placed::Restored, "{at}");
            computers.assert_restored(&format!("killed at {at}"));
            new += 1;
        } else {
            assert_eq!(placed, Placed::Nothing, "{at}");
            assert_same(
                &before,
                &without_restore(computers.profile()),
                &format!("{at}"),
            );
            // The next try isn't in the way of what this one left.
            drop(computers.make_ready());
            assert_eq!(finish(&computers.new).unwrap(), Placed::Restored, "{at}");
            computers.assert_restored(&format!("killed at {at}, tried again"));
            old += 1;
        }
    }
    assert!(old >= 10 && new >= 12, "{old} old, {new} new");
    assert_eq!(
        accounts::read(&computers.new.accounts_file())
            .unwrap()
            .len(),
        1
    );
    eprintln!("kill -9 while a profile is moved: {old} left the old one, {new} ended in the new");
}
