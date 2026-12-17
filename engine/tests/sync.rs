//! The sync engine against a fake IMAP server (no network beyond 127.0.0.1, in CI): QRESYNC,
//! CONDSTORE-only and IMAP4rev1 paths, UIDVALIDITY resets, the count check's UID diff, folders
//! that disappear, other mail programs' housekeeping left out, the first-sync window and older
//! mail, the folder policy, connections cut in the middle of a FETCH, replies async-imap can't
//! read (issue #20), header FETCHes the server refuses, folders whose passes fail, and a short randomized run per flavour.

mod fake;
mod snapshot;

use fake::{Fake, Flavor, Garble, Mailbox, NOW, Unfetchable};
use sealwax_domain::model::{AccountId, Flags, FolderId, FolderRole};
use sealwax_domain::sync::{FirstSync, OlderTo, Window};
use sealwax_engine::imap::{
    Connection, Elsewhere, FolderLocks, ImapError, SyncError, SyncOptions, SyncReport, Target,
    load_older, load_older_to, older_target, sync_account, sync_folder,
};
use sealwax_infrastructure::store::{FolderSpec, NewAccount, Store, StoreOptions, SyncState};
use snapshot::{Folder, Rng};
use std::collections::BTreeMap;
use std::path::Path;

fn runtime() -> tokio::runtime::Runtime {
    sealwax_engine::runtime().unwrap()
}

fn store() -> (tempfile::TempDir, Store, AccountId) {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/scratch");
    std::fs::create_dir_all(&base).unwrap();
    let dir = tempfile::Builder::new()
        .prefix("sync-")
        .tempdir_in(base)
        .unwrap();
    let store = Store::open(&dir.path().join("store.sqlite"), StoreOptions::default()).unwrap();
    let account = store
        .add_account(NewAccount {
            name: "Fake".into(),
            address: "test@example.test".into(),
        })
        .recv_blocking()
        .unwrap()
        .value;
    (dir, store, account)
}

fn options() -> SyncOptions {
    SyncOptions {
        now: Some(NOW),
        ..SyncOptions::default()
    }
}

/// The fake's mailboxes as the cache should hold them.
fn server(mailboxes: &BTreeMap<String, Mailbox>) -> BTreeMap<String, Folder> {
    mailboxes
        .iter()
        .filter(|(_, mailbox)| {
            !mailbox
                .attributes
                .iter()
                .any(|a| a.eq_ignore_ascii_case("\\Noselect"))
        })
        .map(|(name, mailbox)| {
            let messages = mailbox
                .messages
                .iter()
                .map(|(uid, message)| {
                    let (flags, keywords) =
                        Flags::from_imap(message.flags.iter().map(String::as_str));
                    (*uid, (flags, keywords, Some(message.message_id.clone())))
                })
                .collect();
            (
                name.clone(),
                Folder {
                    uidvalidity: Some(mailbox.uidvalidity),
                    floor: 1,
                    synced: true,
                    messages,
                },
            )
        })
        .collect()
}

async fn diverged(fake: &Fake, store: &Store, account: AccountId) -> Vec<String> {
    let mailboxes = fake.world().mailboxes();
    snapshot::diff(&server(&mailboxes), &snapshot::local(store, account).await)
}

/// Synced folders whose shown counts aren't the fake's.
async fn counts_diverged(fake: &Fake, store: &Store, account: AccountId) -> Vec<String> {
    let mailboxes = fake.world().mailboxes();
    snapshot::count_diff(
        &server(&mailboxes),
        &snapshot::local(store, account).await,
        &snapshot::shown(store, account).await,
    )
}

/// The counts the sidebar shows for a folder: total and unread.
async fn shown(store: &Store, folder: FolderId) -> (u32, u32) {
    let folders = store.folders().recv().await.unwrap().value;
    let found = folders.iter().find(|f| f.id == folder).unwrap();
    (found.total, found.unread)
}

async fn account_pass(
    conn: &mut Connection,
    store: &Store,
    account: AccountId,
    options: &SyncOptions,
) -> SyncReport {
    sync_account(
        conn,
        store,
        account,
        options,
        &FolderLocks::default(),
        |_, _| {},
    )
    .await
    .unwrap()
}

async fn folder(store: &Store, account: AccountId, name: &str) -> FolderId {
    store
        .account_folders(account)
        .recv()
        .await
        .unwrap()
        .into_iter()
        .find(|state| state.name_raw == name)
        .unwrap_or_else(|| panic!("{name} not stored"))
        .folder
}

async fn state(store: &Store, folder: FolderId) -> sealwax_infrastructure::store::FolderSync {
    store.folder_sync(folder).recv().await.unwrap().unwrap()
}

/// INBOX with 30 recent messages, a Sent folder with 5 and a plain folder with 3.
fn seed(fake: &Fake) {
    let mut world = fake.world();
    world.create("INBOX", &[]);
    world.create("Sendt", &["\\Sent"]);
    world.create("Arkiv2", &[]);
    for n in 0..30 {
        let flags: &[&str] = if n % 3 == 0 { &[] } else { &["\\Seen"] };
        world.append("INBOX", 1 + n % 5, flags);
    }
    world.append_many("Sendt", 5, |_| 2);
    world.append_many("Arkiv2", 3, |_| 2);
}

/// An IMAP4rev2-only server answers every SEARCH with ESEARCH, which imap-proto couldn't read
/// (the vendored copy's change, vendor/README.md): the first sync, new mail and expunges come
/// through.
#[test]
fn esearch_replies_sync_on_every_flavour() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            seed(&fake);
            fake.world().esearch = true;
            let (_dir, store, account) = store();
            let mut conn = fake.connect().await;
            let first = account_pass(&mut conn, &store, account, &options()).await;
            assert_eq!(first.stats.stored, 35, "{flavor:?}");
            {
                let mut world = fake.world();
                world.append("INBOX", 0, &[]);
                world.append("INBOX", 0, &["\\Seen"]);
                world.expunge("INBOX", 4);
            }
            let second = account_pass(&mut conn, &store, account, &options()).await;
            assert_eq!(
                (second.stats.stored, second.stats.removed),
                (2, 1),
                "{flavor:?}: {:?}",
                second.stats
            );
            assert_eq!(
                diverged(&fake, &store, account).await,
                Vec::<String>::new(),
                "{flavor:?}"
            );
            assert!(fake.world().count("SEARCH") > 0, "{flavor:?}");
            assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
            conn.logout().await;
            store.close().unwrap();
        }
    });
}

/// Folder names with a `\` or a `"` (issue #31): LIST and STATUS quote them, the vendored
/// imap-proto decodes them once (vendor/README.md), and STATUS asks for the name the server
/// listed. Escaped twice, the server refused it and the whole account's discovery stopped.
#[test]
fn folder_names_with_backslashes_and_quotes_sync_on_every_flavour() {
    const NAMES: [&str; 3] = [r"Labels\Archive", r#"Say "hi""#, r#"Both\"and\\"#];
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            seed(&fake);
            {
                let mut world = fake.world();
                for name in NAMES {
                    world.create(name, &[]);
                    world.append(name, 2, &[]);
                    world.append(name, 2, &["\\Seen"]);
                }
            }
            let (_dir, store, account) = store();
            let mut conn = fake.connect().await;
            let first = account_pass(&mut conn, &store, account, &options()).await;
            assert_eq!(first.stats.stored, 35, "{flavor:?}");
            for name in NAMES {
                let id = folder(&store, account, name).await;
                assert_eq!(shown(&store, id).await, (2, 1), "{flavor:?}: {name}");
            }
            assert_eq!(
                counts_diverged(&fake, &store, account).await,
                Vec::<String>::new(),
                "{flavor:?}"
            );
            conn.logout().await;
            store.close().unwrap();
        }
    });
}

/// A folder whose name holds a line break can't be named in a command: it is listed, and the
/// folders after it sync.
#[test]
fn a_name_no_command_can_hold_stops_no_other_folder() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            {
                let mut world = fake.world();
                world.create("INBOX", &[]);
                world.create("A\r\nB", &["\\Sent"]);
                world.create("Arkiv", &["\\Archive"]);
                for name in ["INBOX", "A\r\nB", "Arkiv"] {
                    world.append_many(name, 3, |_| 1);
                }
            }
            let (_dir, store, account) = store();
            let mut conn = fake.connect().await;
            account_pass(&mut conn, &store, account, &options()).await;
            let archive = folder(&store, account, "Arkiv").await;
            assert_eq!(state(&store, archive).await.messages, 3, "{flavor:?}");
            // Opened by the user: that folder can't be read, and the connection goes on.
            let broken = folder(&store, account, "A\r\nB").await;
            let options = options();
            let locks = FolderLocks::default();
            let opened = sync_folder(&mut conn, &store, broken, &options, &locks, |_| {}).await;
            assert!(
                matches!(opened, Err(SyncError::NotSelectable)),
                "{opened:?}"
            );
            store.close().unwrap();
        }
    });
}

#[test]
fn new_mail_flag_changes_and_expunges_reach_the_store_on_every_flavour() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            seed(&fake);
            let (_dir, store, account) = store();
            let mut conn = fake.connect().await;
            let first = account_pass(&mut conn, &store, account, &options()).await;
            assert_eq!(first.stats.passes, 2, "{flavor:?}: INBOX and Sent");
            assert_eq!(first.stats.stored, 35, "{flavor:?}");
            let plain = folder(&store, account, "Arkiv2").await;
            let plain_state = state(&store, plain).await;
            assert_eq!(plain_state.state, SyncState::New, "{flavor:?}: counts only");
            let counts = store.folders().recv().await.unwrap().value;
            let shown = counts.iter().find(|f| f.id == plain).unwrap();
            assert_eq!((shown.total, shown.unread), (3, 3), "{flavor:?}");
            assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());

            {
                let mut world = fake.world();
                for _ in 0..3 {
                    world.append("INBOX", 0, &[]);
                }
                world.set_flags("INBOX", 2, &["\\Seen", "\\Flagged"]);
                world.set_flags("INBOX", 3, &["$Label1"]);
                world.set_flags("INBOX", 4, &["\\Seen", "Prioritert"]);
                world.set_flags("Sendt", 1, &["\\Answered"]);
                for uid in [5, 6, 7, 20] {
                    world.expunge("INBOX", uid);
                }
            }
            let second = account_pass(&mut conn, &store, account, &options()).await;
            assert_eq!(
                diverged(&fake, &store, account).await,
                Vec::<String>::new(),
                "{flavor:?}"
            );
            let stats = second.stats;
            assert_eq!(
                (stats.stored, stats.removed),
                (3, 4),
                "{flavor:?}: {stats:?}"
            );
            assert!(stats.flag_changes >= 4, "{flavor:?}: {stats:?}");
            match flavor {
                Flavor::Qresync => {
                    assert_eq!(stats.changedsince_fetches, 2, "{stats:?}");
                    assert_eq!((stats.vanished, stats.uid_diffs), (4, 0), "{stats:?}");
                }
                Flavor::Condstore => {
                    assert_eq!(stats.changedsince_fetches, 2, "{stats:?}");
                    assert!(
                        stats.count_mismatches >= 1 && stats.uid_diffs >= 1,
                        "{stats:?}"
                    );
                }
                Flavor::Rev1 => {
                    assert_eq!(stats.full_flag_scans, 2, "{stats:?}");
                    assert_eq!(stats.uid_diffs, 0, "{stats:?}");
                }
            }

            let third = account_pass(&mut conn, &store, account, &options()).await;
            match flavor {
                Flavor::Rev1 => assert_eq!(third.stats.full_flag_scans, 2, "no HIGHESTMODSEQ"),
                _ => assert_eq!(
                    (third.stats.status_skips, third.stats.passes),
                    (2, 0),
                    "{flavor:?}: STATUS shows no change"
                ),
            }
            assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
            conn.logout().await;
            store.close().unwrap();
        }
    });
}

#[test]
fn a_new_uidvalidity_resets_the_folder() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            seed(&fake);
            let (_dir, store, account) = store();
            let mut conn = fake.connect().await;
            account_pass(&mut conn, &store, account, &options()).await;
            {
                let mut world = fake.world();
                world.recreate("INBOX");
                world.append_many("INBOX", 4, |_| 1);
            }
            let report = account_pass(&mut conn, &store, account, &options()).await;
            assert_eq!(report.stats.resets, 1, "{flavor:?}");
            assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
            let inbox = folder(&store, account, "INBOX").await;
            assert_eq!(state(&store, inbox).await.messages, 4);
            assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
            store.close().unwrap();
        }
    });
}

#[test]
fn the_count_check_repairs_expunges_no_notice_reported() {
    runtime().block_on(async {
        let fake = Fake::start(Flavor::Qresync).await;
        seed(&fake);
        let (_dir, store, account) = store();
        let mut conn = fake.connect().await;
        account_pass(&mut conn, &store, account, &options()).await;
        {
            let mut world = fake.world();
            world.forget_vanished = true;
            world.quiet = true;
            for uid in [1, 2, 30] {
                world.expunge("INBOX", uid);
            }
        }
        let report = account_pass(&mut conn, &store, account, &options()).await;
        let stats = report.stats;
        assert_eq!((stats.vanished, stats.removed), (0, 3), "{stats:?}");
        assert_eq!(
            (stats.count_mismatches, stats.uid_diffs),
            (1, 1),
            "{stats:?}"
        );
        assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
        store.close().unwrap();
    });
}

#[test]
fn notices_during_a_pass_are_followed() {
    runtime().block_on(async {
        let fake = Fake::start(Flavor::Qresync).await;
        seed(&fake);
        let (_dir, store, account) = store();
        let mut conn = fake.connect().await;
        account_pass(&mut conn, &store, account, &options()).await;
        {
            let mut world = fake.world();
            world.set_flags("INBOX", 9, &["\\Flagged"]);
            // While the pass fetches flag changes, another client expunges two messages and
            // appends one: VANISHED and EXISTS arrive in the middle of the pass.
            world.on("CHANGEDSINCE", |world| {
                world.expunge("INBOX", 10);
                world.expunge("INBOX", 11);
                world.append("INBOX", 0, &[]);
            });
        }
        let report = account_pass(&mut conn, &store, account, &options()).await;
        assert_eq!(report.stats.vanished, 2, "{:?}", report.stats);
        assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
        store.close().unwrap();
    });
}

/// A server without LIST-STATUS is asked for each folder's STATUS on its own. A folder it
/// answers NO or BAD for is still listed, without a STATUS, and takes no other folder with it;
/// its pass syncs it all the same.
#[test]
fn a_refused_status_leaves_the_folder_list_whole() {
    runtime().block_on(async {
        for flavor in [Flavor::Condstore, Flavor::Rev1] {
            let fake = Fake::start(flavor).await;
            seed(&fake);
            let (_dir, store, account) = store();
            let mut conn = fake.connect().await;

            for reply in ["NO [NOPERM] not allowed", "BAD not understood"] {
                fake.world().refuse("STATUS \"Sendt\"", reply);
                let listed = sealwax_engine::imap::list(&mut conn).await.unwrap();
                let names: Vec<&str> = listed.iter().map(|f| f.name_raw.as_str()).collect();
                assert_eq!(names.len(), 3, "{flavor:?} {reply}: {names:?}");
                for folder in &listed {
                    assert_eq!(
                        folder.status.is_none(),
                        folder.name_raw == "Sendt",
                        "{flavor:?} {reply}: {}",
                        folder.name_raw
                    );
                }
            }

            fake.world()
                .refuse("STATUS \"Sendt\"", "NO [NOPERM] not allowed");
            account_pass(&mut conn, &store, account, &options()).await;
            assert_eq!(
                diverged(&fake, &store, account).await,
                Vec::<String>::new(),
                "{flavor:?}"
            );
            let sent = folder(&store, account, "Sendt").await;
            assert_eq!(state(&store, sent).await.messages, 5, "{flavor:?}");
            store.close().unwrap();
        }
    });
}

#[test]
fn folders_gone_from_the_server_leave_the_store() {
    runtime().block_on(async {
        let fake = Fake::start(Flavor::Qresync).await;
        seed(&fake);
        fake.world().create("Utkast", &["\\Drafts"]);
        let (_dir, store, account) = store();
        let mut conn = fake.connect().await;
        account_pass(&mut conn, &store, account, &options()).await;
        let sent = folder(&store, account, "Sendt").await;
        assert_eq!(state(&store, sent).await.messages, 5);
        {
            let mut world = fake.world();
            world.delete("Sendt");
            world.on("EXAMINE \"Utkast\"", |world| world.delete("Utkast"));
            world.append("Utkast", 1, &[]);
        }
        let report = account_pass(&mut conn, &store, account, &options()).await;
        assert_eq!(report.stats.folders_removed, 1);
        assert_eq!(
            report.stats.skipped_missing, 1,
            "Utkast vanished after LIST"
        );
        let names: Vec<String> = store
            .account_folders(account)
            .recv()
            .await
            .unwrap()
            .into_iter()
            .map(|state| state.name_raw)
            .collect();
        assert!(!names.contains(&"Sendt".to_owned()));
        assert!(names.contains(&"Utkast".to_owned()));
        let report = account_pass(&mut conn, &store, account, &options()).await;
        assert_eq!(report.stats.folders_removed, 1, "Utkast goes now");
        assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
        assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
        store.close().unwrap();
    });
}

#[test]
fn housekeeping_folders_leave_the_store_and_snoozed_mail_shows_mailsprings() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            seed(&fake);
            {
                let mut world = fake.world();
                world.create("Notes", &[]);
                world.create("Synkroniseringsfeil", &[]);
                world.create("Synkroniseringsfeil/Konflikter", &[]);
                world.create("Mailspring", &["\\Noselect"]);
                world.create("Mailspring/Snoozed", &[]);
            }
            let (_dir, store, account) = store();
            let held = [
                "Synkroniseringsfeil",
                "Synkroniseringsfeil/Konflikter",
                "Mailspring",
                "Mailspring/Snoozed",
            ]
            .map(|name| FolderSpec {
                account,
                name: name.into(),
                name_raw: name.into(),
                delimiter: Some('/'),
                role: FolderRole::Other,
                attributes: Vec::new(),
                selectable: name != "Mailspring",
                server_counts: None,
            });
            store.upsert_folders(held.to_vec()).recv().await.unwrap();
            let stored = async || {
                let mut names: Vec<String> = store
                    .account_folders(account)
                    .recv()
                    .await
                    .unwrap()
                    .into_iter()
                    .map(|state| state.name_raw)
                    .collect();
                names.sort();
                names
            };
            let mut conn = fake.connect().await;
            let report = account_pass(&mut conn, &store, account, &options()).await;
            assert_eq!(report.stats.folders_removed, 4, "{flavor:?}");
            assert_eq!(
                stored().await,
                ["Arkiv2", "INBOX", "Notes", "Sendt"],
                "{flavor:?}: Notes stays off Microsoft's servers"
            );
            fake.world().append("Mailspring/Snoozed", 1, &[]);
            account_pass(&mut conn, &store, account, &options()).await;
            assert_eq!(
                stored().await,
                ["Arkiv2", "INBOX", "Mailspring/Snoozed", "Notes", "Sendt"],
                "{flavor:?}"
            );
            assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
            store.close().unwrap();
        }
    });
}

#[test]
fn the_first_sync_keeps_a_window_and_older_mail_loads_on_request() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            {
                let mut world = fake.world();
                world.create("INBOX", &[]);
                world.create("Sendt", &["\\Sent"]);
                // UIDs 1-400 are 200 days old, 401-600 ten days old.
                world.append_many("INBOX", 600, |n| if n < 400 { 200 } else { 10 });
                // Nothing recent: the newest 200 are kept anyway.
                world.append_many("Sendt", 300, |_| 400);
            }
            let (_dir, store, account) = store();
            let mut conn = fake.connect().await;
            let mut options = options();
            options.older = 150;
            account_pass(&mut conn, &store, account, &options).await;
            let inbox = folder(&store, account, "INBOX").await;
            let sent = folder(&store, account, "Sendt").await;
            let state_of = |s: sealwax_infrastructure::store::FolderSync| {
                (s.floor, s.below, s.messages, s.complete())
            };
            assert_eq!(
                state_of(state(&store, inbox).await),
                (Some(401), 400, 200, false),
                "{flavor:?}"
            );
            assert_eq!(
                state_of(state(&store, sent).await),
                (Some(101), 100, 200, false),
                "{flavor:?}"
            );
            assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
            let again = account_pass(&mut conn, &store, account, &options).await;
            if flavor != Flavor::Rev1 {
                assert_eq!(again.stats.status_skips, 2, "{flavor:?}: {:?}", again.stats);
            }
            assert_eq!(again.stats.uid_diffs, 0, "{flavor:?}: {:?}", again.stats);

            // An old message below the floor goes, and new mail arrives.
            {
                let mut world = fake.world();
                world.expunge("INBOX", 50);
                world.append("INBOX", 0, &["\\Seen"]);
            }
            let report = account_pass(&mut conn, &store, account, &options).await;
            assert_eq!(report.stats.stored, 1, "{flavor:?}: {:?}", report.stats);
            assert_eq!(
                state_of(state(&store, inbox).await),
                (Some(401), 399, 201, false),
                "{flavor:?}: the UID diff counted again"
            );
            let quiet = account_pass(&mut conn, &store, account, &options).await;
            assert_eq!(quiet.stats.uid_diffs, 0, "{flavor:?}: {:?}", quiet.stats);

            let locks = FolderLocks::default();
            let mut loads = Vec::new();
            loop {
                let older = load_older(&mut conn, &store, inbox, &options, &locks)
                    .await
                    .unwrap();
                loads.push((older.fetched, older.complete));
                assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
                if older.complete {
                    break;
                }
            }
            assert_eq!(
                loads,
                [(150, false), (150, false), (99, true)],
                "{flavor:?}"
            );
            let done = state(&store, inbox).await;
            assert_eq!(state_of(done), (Some(1), 0, 600, true), "{flavor:?}");
            let older = load_older(&mut conn, &store, inbox, &options, &locks)
                .await
                .unwrap();
            assert_eq!((older.fetched, older.complete), (0, true));
            let report = account_pass(&mut conn, &store, account, &options).await;
            assert_eq!(report.stats.uid_diffs, 0, "{flavor:?}: {:?}", report.stats);
            assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
            store.close().unwrap();
        }
    });
}

/// Load Older Mail… (issue #59, ADR-035): the bottom is the lowest UID since the day asked for,
/// or the folder's first; steps stop there, and the store matches the server at every step. The
/// account's `first_sync` choices reach a year back, or the whole folder, at the first sync.
#[test]
fn older_mail_loads_down_to_a_day_or_the_whole_folder() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            {
                let mut world = fake.world();
                world.create("INBOX", &[]);
                // UIDs 1-200 are 400 days old, 201-400 200 days, 401-600 ten days.
                world.append_many("INBOX", 600, |n| match n {
                    0..200 => 400,
                    200..400 => 200,
                    _ => 10,
                });
            }
            let (_dir, store, account) = store();
            let mut conn = fake.connect().await;
            let options = options();
            account_pass(&mut conn, &store, account, &options).await;
            let inbox = folder(&store, account, "INBOX").await;
            assert_eq!(state(&store, inbox).await.floor, Some(401), "{flavor:?}");

            let locks = FolderLocks::default();
            let since = OlderTo::Since(NOW - 300 * 86_400);
            let target = older_target(&mut conn, &store, inbox, since, &options, &locks)
                .await
                .unwrap();
            assert_eq!(
                target,
                Target {
                    bottom: 201,
                    total: 200
                },
                "{flavor:?}"
            );
            let mut steps = Vec::new();
            loop {
                let older = load_older_to(&mut conn, &store, inbox, &options, &locks, 150, 201)
                    .await
                    .unwrap();
                steps.push((older.fetched, older.reached, older.complete, older.passed));
                assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
                if older.reached {
                    break;
                }
            }
            assert_eq!(
                steps,
                [(150, false, false, false), (50, true, false, false)],
                "{flavor:?}"
            );
            let reached = state(&store, inbox).await;
            assert_eq!(
                (reached.floor, reached.below, reached.messages),
                (Some(201), 200, 400),
                "{flavor:?}"
            );
            let again = older_target(&mut conn, &store, inbox, since, &options, &locks)
                .await
                .unwrap();
            assert_eq!(again.total, 0, "{flavor:?}: nothing since the day is left");

            let all = older_target(&mut conn, &store, inbox, OlderTo::All, &options, &locks)
                .await
                .unwrap();
            assert_eq!(
                all,
                Target {
                    bottom: 1,
                    total: 200
                },
                "{flavor:?}"
            );
            let older = load_older_to(&mut conn, &store, inbox, &options, &locks, 500, 1)
                .await
                .unwrap();
            assert_eq!(
                (older.fetched, older.reached, older.complete),
                (200, true, true),
                "{flavor:?}"
            );
            assert!(state(&store, inbox).await.complete());
            let done = older_target(&mut conn, &store, inbox, OlderTo::All, &options, &locks)
                .await
                .unwrap();
            assert_eq!(done.total, 0, "{flavor:?}");
            assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
            assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
            store.close().unwrap();

            for (choice, floor) in [(FirstSync::Year, 201), (FirstSync::All, 1)] {
                let (_dir, store, account) = self::store();
                let options = SyncOptions {
                    window: choice.window(),
                    ..options.clone()
                };
                account_pass(&mut conn, &store, account, &options).await;
                let inbox = folder(&store, account, "INBOX").await;
                let first = state(&store, inbox).await;
                assert_eq!(first.floor, Some(floor), "{flavor:?} {choice:?}");
                assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
                store.close().unwrap();
            }
        }
    });
}

/// The M3 gate's decision (2026-10-06): a folder that keeps only its newest mail shows the
/// server's counts, its own plus what STATUS leaves below the floor, and they follow the
/// server: changes below the floor, new mail, older mail loaded, and a `\All` folder that syncs
/// only when opened. Without UNSELECT the connection's selected folder gets no STATUS (S1), so
/// its counts wait for an account pass that starts with another folder selected.
#[test]
fn a_windowed_folders_counts_follow_status() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            {
                let mut world = fake.world();
                world.create("INBOX", &[]);
                // Listed after INBOX and synced in every pass, so it is the one left selected.
                world.create("Sendt", &["\\Sent"]);
                world.append_many("Sendt", 5, |_| 2);
                world.create("Alt", &["\\All"]);
                // UIDs 1-400 are 200 days old, every other one unread; 401-600 ten days old,
                // three in four unread: 350 unread, 150 of them in the window.
                for n in 0..600 {
                    let (days, seen) = if n < 400 {
                        (200, n % 2 == 0)
                    } else {
                        (10, n % 4 == 0)
                    };
                    let flags: &[&str] = if seen { &["\\Seen"] } else { &[] };
                    world.append("INBOX", days, flags);
                }
                world.append_many("Alt", 300, |_| 200);
            }
            let (_dir, store, account) = store();
            let mut conn = fake.connect().await;
            let mut options = options();
            options.older = 150;
            let locks = FolderLocks::default();
            let first = account_pass(&mut conn, &store, account, &options).await;
            let inbox = folder(&store, account, "INBOX").await;
            assert_eq!(state(&store, inbox).await.messages, 200, "{flavor:?}");
            assert_eq!(first.stats.below_counts, 1, "{flavor:?}: {:?}", first.stats);
            assert_eq!(shown(&store, inbox).await, (600, 350), "{flavor:?}");
            let quiet = account_pass(&mut conn, &store, account, &options).await;
            assert_eq!(quiet.stats.below_counts, 0, "{flavor:?}: {:?}", quiet.stats);

            // Another client reads ten old messages and deletes five; new mail arrives.
            {
                let mut world = fake.world();
                for uid in (2..=20).step_by(2) {
                    world.set_flags("INBOX", uid, &["\\Seen"]);
                }
                for uid in (1..=9).step_by(2) {
                    world.expunge("INBOX", uid);
                }
                world.append("INBOX", 0, &[]);
            }
            let changed = account_pass(&mut conn, &store, account, &options).await;
            assert_eq!(
                changed.stats.below_counts, 1,
                "{flavor:?}: {:?}",
                changed.stats
            );
            assert_eq!(shown(&store, inbox).await, (596, 341), "{flavor:?}");

            // Older mail moves into the store; what is shown stays.
            let older = load_older(&mut conn, &store, inbox, &options, &locks)
                .await
                .unwrap();
            assert_eq!((older.fetched, older.complete), (150, false), "{flavor:?}");
            assert_eq!(shown(&store, inbox).await, (596, 341), "{flavor:?}");
            fake.world().set_flags("INBOX", 22, &["\\Seen"]);
            account_pass(&mut conn, &store, account, &options).await;
            if flavor == Flavor::Rev1 {
                assert_eq!(
                    shown(&store, inbox).await,
                    (596, 341),
                    "INBOX was selected for the older mail: no STATUS for it"
                );
                account_pass(&mut conn, &store, account, &options).await;
            }
            assert_eq!(
                shown(&store, inbox).await,
                (596, 340),
                "{flavor:?}: a message read below the floor"
            );

            // `\All` opened once keeps a window and isn't synced by itself again, but its
            // counts follow STATUS.
            let all = folder(&store, account, "Alt").await;
            sync_folder(&mut conn, &store, all, &options, &locks, |_| {})
                .await
                .unwrap();
            assert_eq!(state(&store, all).await.below, 100, "{flavor:?}");
            assert_eq!(
                shown(&store, all).await,
                (300, 200),
                "{flavor:?}: the unread below the floor wait for the account pass"
            );
            fake.world().append_many("Alt", 5, |_| 0);
            account_pass(&mut conn, &store, account, &options).await;
            if flavor == Flavor::Rev1 {
                account_pass(&mut conn, &store, account, &options).await;
            }
            assert_eq!(state(&store, all).await.messages, 200, "{flavor:?}");
            assert_eq!(shown(&store, all).await, (305, 305), "{flavor:?}");
            sync_folder(&mut conn, &store, all, &options, &locks, |_| {})
                .await
                .unwrap();
            assert_eq!(state(&store, all).await.messages, 205, "{flavor:?}");
            assert_eq!(shown(&store, all).await, (305, 305), "{flavor:?}");

            assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
            assert_eq!(
                counts_diverged(&fake, &store, account).await,
                Vec::<String>::new()
            );
            assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
            store.close().unwrap();
        }
    });
}

#[test]
fn a_cut_first_sync_resumes_without_loss_or_duplication() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            {
                let mut world = fake.world();
                world.create("INBOX", &[]);
                world.append_many("INBOX", 700, |_| 1);
                // The second batch's FETCH is cut after 120 of its 200 responses.
                world.cut("BODY.PEEK[HEADER.FIELDS", 1, 120);
            }
            let (_dir, store, account) = store();
            let mut conn = fake.connect().await;
            let cut = sync_account(
                &mut conn,
                &store,
                account,
                &options(),
                &FolderLocks::default(),
                |_, _| {},
            )
            .await
            .unwrap_err();
            assert!(
                matches!(&cut, sealwax_engine::imap::SyncError::Imap(e) if e.is_connection()),
                "{flavor:?}: {cut}"
            );
            assert_eq!(fake.world().cuts, 1);
            let inbox = folder(&store, account, "INBOX").await;
            let cut_state = state(&store, inbox).await;
            assert_eq!(
                cut_state.messages, 200,
                "{flavor:?}: the first batch committed"
            );
            assert!(matches!(
                cut_state.state,
                SyncState::Initial { floor: 501, .. }
            ));
            let mut conn = fake.connect().await;
            let report = account_pass(&mut conn, &store, account, &options()).await;
            assert_eq!(
                report.stats.stored, 500,
                "{flavor:?}: resumed, not refetched"
            );
            assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
            assert_eq!(state(&store, inbox).await.messages, 700);
            assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
            store.close().unwrap();
        }
    });
}

#[test]
fn a_cut_flag_fetch_leaves_the_store_untouched() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            {
                let mut world = fake.world();
                world.create("INBOX", &[]);
                world.append_many("INBOX", 300, |_| 1);
            }
            let (_dir, store, account) = store();
            let mut conn = fake.connect().await;
            account_pass(&mut conn, &store, account, &options()).await;
            let before = snapshot::local(&store, account).await;
            {
                let mut world = fake.world();
                for uid in 1..=300 {
                    world.set_flags("INBOX", uid, &["Kuttet"]);
                }
                world.cut("(UID FLAGS)", 0, 100);
            }
            let cut = sync_account(
                &mut conn,
                &store,
                account,
                &options(),
                &FolderLocks::default(),
                |_, _| {},
            )
            .await;
            assert!(cut.is_err(), "{flavor:?}");
            assert_eq!(
                snapshot::local(&store, account).await,
                before,
                "{flavor:?}: nothing of the partial response stored"
            );
            let mut conn = fake.connect().await;
            account_pass(&mut conn, &store, account, &options()).await;
            assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
            store.close().unwrap();
        }
    });
}

/// An account pass on a new connection that fails on a header FETCH it couldn't read.
async fn unreadable_pass(fake: &Fake, store: &Store, account: AccountId, options: &SyncOptions) {
    let mut conn = fake.connect().await;
    let failed = sync_account(
        &mut conn,
        store,
        account,
        options,
        &FolderLocks::default(),
        |_, _| {},
    )
    .await
    .unwrap_err();
    assert!(
        matches!(failed, SyncError::Imap(ImapError::Unreadable("UID FETCH"))),
        "{failed}"
    );
}

/// The last header FETCH the fake received.
fn last_header_fetch(fake: &Fake) -> String {
    fake.world()
        .commands
        .iter()
        .rev()
        .find(|command| command.contains("HEADER.FIELDS"))
        .cloned()
        .unwrap()
}

/// A message whose BODYSTRUCTURE is `garble` costs one reconnect: the next pass asks without
/// BODYSTRUCTURE, every message arrives, and a new message gets the full FETCH again.
fn an_unreadable_structure_costs_one_reconnect(garble: Garble) {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            seed(&fake);
            let (_dir, store, account) = store();
            let options = options();
            let mut conn = fake.connect().await;
            account_pass(&mut conn, &store, account, &options).await;
            {
                let mut world = fake.world();
                world.append("INBOX", 0, &[]);
                let uid = world.append("INBOX", 0, &["\\Seen"]);
                world.append("INBOX", 0, &[]);
                world.garbled.insert(("INBOX".into(), uid), garble);
            }
            unreadable_pass(&fake, &store, account, &options).await;
            let mut conn = fake.connect().await;
            let report = account_pass(&mut conn, &store, account, &options).await;
            assert_eq!(report.stats.stored, 3, "{flavor:?}: {:?}", report.stats);
            assert!(
                !last_header_fetch(&fake).contains("BODYSTRUCTURE"),
                "{flavor:?}"
            );
            assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
            let inbox = folder(&store, account, "INBOX").await;
            assert!(options.unreadable.skipped(inbox).is_empty(), "{flavor:?}");

            fake.world().append("INBOX", 0, &[]);
            let report = account_pass(&mut conn, &store, account, &options).await;
            assert_eq!(report.stats.stored, 1, "{flavor:?}");
            assert!(
                last_header_fetch(&fake).contains("BODYSTRUCTURE"),
                "{flavor:?}: the full FETCH again"
            );
            assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
            assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
            store.close().unwrap();
        }
    });
}

#[test]
fn a_body_structure_that_cant_be_read_costs_one_reconnect() {
    an_unreadable_structure_costs_one_reconnect(Garble::Structure);
}

#[test]
fn a_body_structure_nested_too_deep_costs_one_reconnect() {
    an_unreadable_structure_costs_one_reconnect(Garble::Deep);
}

#[test]
fn a_message_that_cant_be_read_is_left_out_and_the_rest_arrives() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            seed(&fake);
            let (_dir, store, account) = store();
            let options = options();
            let mut conn = fake.connect().await;
            account_pass(&mut conn, &store, account, &options).await;
            let garbled = {
                let mut world = fake.world();
                world.append("INBOX", 0, &[]);
                let uid = world.append("INBOX", 0, &[]);
                world.append("INBOX", 0, &["\\Seen"]);
                world.garbled.insert(("INBOX".into(), uid), Garble::Flags);
                uid
            };
            let inbox = folder(&store, account, "INBOX").await;
            // The full FETCH, then without BODYSTRUCTURE, then one message at a time.
            for _ in 0..3 {
                unreadable_pass(&fake, &store, account, &options).await;
            }
            assert_eq!(
                options.unreadable.skipped(inbox),
                vec![garbled],
                "{flavor:?}"
            );
            let mut conn = fake.connect().await;
            let report = account_pass(&mut conn, &store, account, &options).await;
            assert_eq!(report.stats.stored, 2, "{flavor:?}: {:?}", report.stats);
            assert_eq!(state(&store, inbox).await.messages, 32, "{flavor:?}");

            let report = account_pass(&mut conn, &store, account, &options).await;
            let stats = report.stats;
            assert_eq!(
                (stats.stored, stats.count_mismatches, stats.uid_diffs),
                (0, 0, 0),
                "{flavor:?}: the left-out message counts as held: {stats:?}"
            );

            fake.world().expunge("INBOX", garbled);
            account_pass(&mut conn, &store, account, &options).await;
            assert!(options.unreadable.skipped(inbox).is_empty(), "{flavor:?}");
            assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
            assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
            store.close().unwrap();
        }
    });
}

#[test]
fn a_first_sync_gets_past_a_message_that_cant_be_read() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            let garbled = {
                let mut world = fake.world();
                world.create("INBOX", &[]);
                world.append_many("INBOX", 450, |_| 1);
                world.garbled.insert(("INBOX".into(), 100), Garble::Flags);
                100
            };
            let (_dir, store, account) = store();
            let options = options();
            for _ in 0..3 {
                unreadable_pass(&fake, &store, account, &options).await;
            }
            let inbox = folder(&store, account, "INBOX").await;
            assert_eq!(
                options.unreadable.skipped(inbox),
                vec![garbled],
                "{flavor:?}"
            );
            let mut conn = fake.connect().await;
            account_pass(&mut conn, &store, account, &options).await;
            let done = state(&store, inbox).await;
            assert_eq!(done.messages, 449, "{flavor:?}");
            assert_eq!(done.state, SyncState::Ready, "{flavor:?}");
            assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
            store.close().unwrap();
        }
    });
}

/// A NO to a header FETCH keeps the messages that came, asks again for the rest, and leaves out
/// only the one refused on its own, whatever the server sent with the NO.
#[test]
fn a_message_the_server_refuses_is_left_out_and_the_rest_arrives() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            for how in [
                Unfetchable::Alone,
                Unfetchable::WithTheSet,
                Unfetchable::Structure,
            ] {
                let fake = Fake::start(flavor).await;
                seed(&fake);
                let (_dir, store, account) = store();
                let options = options();
                let mut conn = fake.connect().await;
                account_pass(&mut conn, &store, account, &options).await;
                let refused = {
                    let mut world = fake.world();
                    world.append("INBOX", 0, &[]);
                    let uid = world.append("INBOX", 0, &[]);
                    world.append("INBOX", 0, &["\\Seen"]);
                    world.unfetchable.insert(("INBOX".into(), uid), how);
                    uid
                };
                let inbox = folder(&store, account, "INBOX").await;
                let (arrived, left_out) = match how {
                    Unfetchable::Structure => (3, vec![]),
                    _ => (2, vec![refused]),
                };
                let case = format!("{flavor:?} {how:?}");
                let report = account_pass(&mut conn, &store, account, &options).await;
                assert_eq!(report.stats.stored, arrived, "{case}: {:?}", report.stats);
                assert_eq!(report.arrived.len(), 1, "{case}: announced as new mail");
                assert_eq!(options.unreadable.skipped(inbox), left_out, "{case}");

                fake.world().append("INBOX", 0, &[]);
                let stats = account_pass(&mut conn, &store, account, &options)
                    .await
                    .stats;
                assert_eq!(
                    (stats.stored, stats.count_mismatches, stats.uid_diffs),
                    (1, 0, 0),
                    "{case}: {stats:?}"
                );
                assert!(!options.failing.lasting(), "{case}");

                // Asked for again, here as after a restart, it arrives once the server serves it.
                fake.world().unfetchable.clear();
                account_pass(&mut conn, &store, account, &self::options()).await;
                assert_eq!(
                    diverged(&fake, &store, account).await,
                    Vec::<String>::new(),
                    "{case}"
                );
                assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
                store.close().unwrap();
            }
        }
    });
}

/// A message refused in a folder that holds only its newest mail isn't counted as older mail, so
/// it arrives once the server serves it, with nothing else new in the folder: after the time it
/// is left out for and after a restart, also when the passes after that are refused first.
#[test]
fn a_message_refused_in_a_window_isnt_taken_for_older_mail() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            for refusals in [0, 2] {
                let case = format!("{flavor:?} {refusals}");
                let fake = Fake::start(flavor).await;
                let refused = {
                    let mut world = fake.world();
                    world.create("INBOX", &[]);
                    // Synced after INBOX, so INBOX's STATUS is asked for.
                    world.create("Sendt", &["\\Sent"]);
                    world.append_many("INBOX", 400, |_| 200);
                    world.append_many("INBOX", 200, |_| 10);
                    let message = ("INBOX".to_owned(), 500);
                    world
                        .unfetchable
                        .insert(message.clone(), Unfetchable::Alone);
                    message
                };
                let (_dir, store, account) = store();
                let first = options();
                let mut conn = fake.connect().await;
                let counts = async || {
                    let inbox = folder(&store, account, "INBOX").await;
                    let state = state(&store, inbox).await;
                    (state.messages, state.below)
                };
                for _ in 0..3 {
                    account_pass(&mut conn, &store, account, &first).await;
                    assert_eq!(counts().await, (199, 400), "{case}");
                }
                let again = options();
                for _ in 0..refusals {
                    account_pass(&mut conn, &store, account, &again).await;
                    assert_eq!(counts().await, (199, 400), "{case}: refused again");
                }
                fake.world().unfetchable.remove(&refused);
                account_pass(&mut conn, &store, account, &again).await;
                assert_eq!(counts().await, (200, 400), "{case}");
                store.close().unwrap();
            }
        }
    });
}

/// The time a message is left out for is over, and an older message, below what the folder
/// holds, went meanwhile: the counts agree by chance, and it is asked for all the same.
#[test]
fn a_message_due_again_is_asked_for_whatever_the_counts_say() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            {
                let mut world = fake.world();
                world.create("INBOX", &[]);
                world.create("Sendt", &["\\Sent"]);
                world.append_many("INBOX", 400, |_| 200);
                world.append_many("INBOX", 200, |_| 10);
                world
                    .unfetchable
                    .insert(("INBOX".to_owned(), 500), Unfetchable::Alone);
            }
            let (_dir, store, account) = store();
            let options = options();
            let mut conn = fake.connect().await;
            account_pass(&mut conn, &store, account, &options).await;
            let inbox = folder(&store, account, "INBOX").await;
            assert_eq!(options.unreadable.skipped(inbox), [500]);
            {
                let mut world = fake.world();
                world.unfetchable.clear();
                world.expunge("INBOX", 7);
            }
            options.unreadable.all_due();
            account_pass(&mut conn, &store, account, &options).await;
            let synced = state(&store, inbox).await;
            assert_eq!((synced.messages, synced.below), (200, 399), "{flavor:?}");
            // Asked for once, not at every pass from here on.
            let report = account_pass(&mut conn, &store, account, &options).await;
            assert_eq!(report.stats.uid_diffs, 0, "{flavor:?}");
            store.close().unwrap();
        }
    });
}

/// In a folder that syncs only while it is open (All Mail) the account pass takes the server's
/// counts; a message left out there isn't taken for older mail either, after a restart.
#[test]
fn a_message_refused_in_all_mail_arrives_when_it_is_opened_again() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            seed(&fake);
            {
                let mut world = fake.world();
                world.create("Alt", &["\\All"]);
                world.append_many("Alt", 400, |_| 200);
                world.append_many("Alt", 200, |_| 10);
                world
                    .unfetchable
                    .insert(("Alt".to_owned(), 500), Unfetchable::Alone);
            }
            let (_dir, store, account) = store();
            let locks = FolderLocks::default();
            let mut conn = fake.connect().await;
            let first = options();
            account_pass(&mut conn, &store, account, &first).await;
            let all = folder(&store, account, "Alt").await;
            sync_folder(&mut conn, &store, all, &first, &locks, |_| {})
                .await
                .unwrap();
            assert_eq!(first.unreadable.skipped(all), [500], "{flavor:?}");
            fake.world().unfetchable.clear();
            // A connection of its own for each pass: the open folder may get no STATUS.
            let mut conn = fake.connect().await;
            let again = options();
            account_pass(&mut conn, &store, account, &again).await;
            let counted = state(&store, all).await;
            assert_eq!((counted.messages, counted.below), (199, 400), "{flavor:?}");
            sync_folder(&mut conn, &store, all, &again, &locks, |_| {})
                .await
                .unwrap();
            let opened = state(&store, all).await;
            assert_eq!((opened.messages, opened.below), (200, 400), "{flavor:?}");
            // New mail still shows in its count before it is opened.
            fake.world().append("Alt", 0, &[]);
            let mut conn = fake.connect().await;
            account_pass(&mut conn, &store, account, &again).await;
            let counted = state(&store, all).await;
            assert_eq!(counted.messages + counted.below, 601, "{flavor:?}");
            store.close().unwrap();
        }
    });
}

/// What is left out of a folder is forgotten with its UIDs: after a new UIDVALIDITY they are
/// other messages'.
#[test]
fn a_renumbered_folder_leaves_nothing_out() {
    runtime().block_on(async {
        let fake = Fake::start(Flavor::Qresync).await;
        seed(&fake);
        let message = ("INBOX".to_owned(), 2);
        fake.world()
            .unfetchable
            .insert(message.clone(), Unfetchable::Alone);
        let (_dir, store, account) = store();
        let options = options();
        let mut conn = fake.connect().await;
        account_pass(&mut conn, &store, account, &options).await;
        let inbox = folder(&store, account, "INBOX").await;
        assert_eq!(options.unreadable.skipped(inbox), [2]);
        {
            let mut world = fake.world();
            world.unfetchable.clear();
            world.recreate("INBOX");
            world.append_many("INBOX", 4, |_| 1);
        }
        account_pass(&mut conn, &store, account, &options).await;
        assert!(options.unreadable.skipped(inbox).is_empty());
        assert_eq!(state(&store, inbox).await.messages, 4);
        store.close().unwrap();
    });
}

/// Load Older Mail gets past a message that can't be fetched, with the folder's passes between.
#[test]
fn older_mail_loads_past_a_message_left_out() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            for refused in [true, false] {
                let case = format!("{flavor:?} refused {refused}");
                let fake = Fake::start(flavor).await;
                {
                    let mut world = fake.world();
                    world.create("INBOX", &[]);
                    world.create("Sendt", &["\\Sent"]);
                    world.append_many("INBOX", 400, |_| 200);
                    world.append_many("INBOX", 200, |_| 10);
                    let message = ("INBOX".to_owned(), 250);
                    if refused {
                        world.unfetchable.insert(message, Unfetchable::Alone);
                    } else {
                        world.garbled.insert(message, Garble::Flags);
                    }
                }
                let (_dir, store, account) = store();
                let mut options = options();
                options.older = 200;
                let locks = FolderLocks::default();
                let mut conn = fake.connect().await;
                account_pass(&mut conn, &store, account, &options).await;
                let inbox = folder(&store, account, "INBOX").await;
                for _ in 0..8 {
                    if load_older(&mut conn, &store, inbox, &options, &locks)
                        .await
                        .is_err()
                    {
                        conn = fake.connect().await;
                    }
                    // A server without CONDSTORE has its flags scanned, which meets the garbled
                    // ones too.
                    if sync_account(&mut conn, &store, account, &options, &locks, |_, _| {})
                        .await
                        .is_err()
                    {
                        conn = fake.connect().await;
                    }
                }
                let state = state(&store, inbox).await;
                assert_eq!((state.messages, state.below), (599, 0), "{case}");
                store.close().unwrap();
            }
        }
    });
}

#[test]
fn a_first_sync_gets_past_messages_the_server_refuses() {
    runtime().block_on(async {
        for how in [Unfetchable::Alone, Unfetchable::WithTheSet] {
            let fake = Fake::start(Flavor::Qresync).await;
            {
                let mut world = fake.world();
                world.create("INBOX", &[]);
                world.append_many("INBOX", 450, |_| 1);
                for uid in [100, 101, 440] {
                    world.unfetchable.insert(("INBOX".into(), uid), how);
                }
            }
            let (_dir, store, account) = store();
            let options = options();
            let mut conn = fake.connect().await;
            account_pass(&mut conn, &store, account, &options).await;
            let inbox = folder(&store, account, "INBOX").await;
            let done = state(&store, inbox).await;
            assert_eq!(done.messages, 447, "{how:?}");
            assert_eq!(done.state, SyncState::Ready, "{how:?}");
            assert_eq!(options.unreadable.skipped(inbox), [100, 101, 440]);
            let fetches = fake.world().count("UID FETCH");
            assert!(fetches < 60, "{how:?}: {fetches} FETCHes");
            store.close().unwrap();
        }
    });
}

/// A refusal of the only new message may be a refusal of the moment, so it is asked for at
/// three passes before it is left out. Meanwhile the other folders sync.
#[test]
fn the_only_new_message_is_left_out_at_the_third_refusal() {
    runtime().block_on(async {
        let fake = Fake::start(Flavor::Condstore).await;
        seed(&fake);
        let (_dir, store, account) = store();
        let options = options();
        let mut conn = fake.connect().await;
        account_pass(&mut conn, &store, account, &options).await;
        let inbox = folder(&store, account, "INBOX").await;
        {
            let mut world = fake.world();
            let uid = world.append("INBOX", 0, &[]);
            let refused = ("INBOX".into(), uid);
            world.unfetchable.insert(refused, Unfetchable::Alone);
            world.set_flags("INBOX", 5, &["\\Flagged"]);
        }
        for pass in 1..=3 {
            fake.world().append("Sendt", 0, &[]);
            let stats = account_pass(&mut conn, &store, account, &options)
                .await
                .stats;
            let left_out = options.unreadable.skipped(inbox).len();
            assert_eq!(
                (stats.stored, stats.skipped_missing, left_out),
                if pass < 3 { (1, 1, 0) } else { (1, 0, 1) },
                "pass {pass}"
            );
        }
        let rows = store.folder_messages(inbox).recv().await.unwrap();
        let five = rows.iter().find(|row| row.uid == 5).unwrap();
        assert!(five.flags.is_flagged(), "the folder's changes go on");
        assert!(!options.failing.lasting());
        store.close().unwrap();
    });
}

/// A server that stops serving a folder in the middle of it: what came is kept, only a few of
/// the rest are asked for one by one and left out for now, and nothing is missed for good.
#[test]
fn a_folder_refused_halfway_keeps_what_came() {
    runtime().block_on(async {
        let fake = Fake::start(Flavor::Qresync).await;
        {
            let mut world = fake.world();
            world.create("INBOX", &[]);
            world.append_many("INBOX", 150, |_| 1);
            for uid in 51..=150 {
                let message = ("INBOX".into(), uid);
                world.unfetchable.insert(message, Unfetchable::Alone);
            }
        }
        let (_dir, store, account) = store();
        let options = options();
        let mut conn = fake.connect().await;
        account_pass(&mut conn, &store, account, &options).await;
        let inbox = folder(&store, account, "INBOX").await;
        assert_eq!(state(&store, inbox).await.messages, 50);
        assert!(options.unreadable.skipped(inbox).len() < 20);
        let fetches = fake.world().count("UID FETCH");
        assert!(fetches < 80, "{fetches} FETCHes");
        fake.world().unfetchable.clear();
        account_pass(&mut conn, &store, account, &self::options()).await;
        assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
        store.close().unwrap();
    });
}

/// Four folders, in LIST's order: Drafts, INBOX, Sent and Trash, with three messages each.
async fn four_folders() -> Fake {
    let fake = Fake::start(Flavor::Qresync).await;
    {
        let mut world = fake.world();
        world.create("INBOX", &[]);
        world.create("Drafts", &["\\Drafts"]);
        world.create("Sent", &["\\Sent"]);
        world.create("Trash", &["\\Trash"]);
        for name in ["Drafts", "INBOX", "Sent", "Trash"] {
            world.append_many(name, 3, |_| 1);
        }
    }
    fake
}

/// The messages stored in [`four_folders`], in order.
async fn held(store: &Store, account: AccountId) -> Vec<u32> {
    let mut held = Vec::new();
    for name in ["Drafts", "INBOX", "Sent", "Trash"] {
        let id = folder(store, account, name).await;
        held.push(state(store, id).await.messages);
    }
    held
}

#[test]
fn a_folder_the_server_refuses_doesnt_stop_the_others() {
    runtime().block_on(async {
        for (needle, reply) in [
            ("EXAMINE \"Drafts\"", "BAD internal error"),
            ("EXAMINE \"Drafts\"", "NO [SERVERBUG] internal error"),
        ] {
            let fake = four_folders().await;
            fake.world()
                .always
                .push((needle.into(), Some(reply.into())));
            let (_dir, store, account) = store();
            let options = options();
            let mut conn = fake.connect().await;
            for pass in 1..=3 {
                account_pass(&mut conn, &store, account, &options).await;
                assert_eq!(held(&store, account).await, [0, 3, 3, 3], "{reply}");
                assert_eq!(options.failing.lasting(), pass >= 3, "{reply}: pass {pass}");
            }
            fake.world().always.clear();
            account_pass(&mut conn, &store, account, &options).await;
            assert_eq!(held(&store, account).await, [3, 3, 3, 3], "{reply}");
            assert!(!options.failing.lasting(), "{reply}");
            store.close().unwrap();
        }
    });
}

/// A folder the user may not read, and a folder gone, are no lasting failure.
#[test]
fn a_folder_without_permission_isnt_a_failing_one() {
    runtime().block_on(async {
        let fake = four_folders().await;
        fake.world().always.push((
            "EXAMINE \"Drafts\"".into(),
            Some("NO [NOPERM] Permission denied".into()),
        ));
        let (_dir, store, account) = store();
        let options = options();
        let mut conn = fake.connect().await;
        for _ in 0..4 {
            let report = account_pass(&mut conn, &store, account, &options).await;
            assert_eq!(report.stats.skipped_missing, 1);
        }
        assert!(!options.failing.lasting());
        store.close().unwrap();
    });
}

/// A folder the server lists but never opens, saying only NO, is no failing one; one that opened
/// before, and INBOX, are.
#[test]
fn a_listed_folder_that_never_opens_isnt_a_failing_one() {
    runtime().block_on(async {
        for (name, opened, failing) in [
            ("Drafts", false, false),
            ("Drafts", true, true),
            ("INBOX", false, true),
        ] {
            let fake = four_folders().await;
            let (_dir, store, account) = store();
            let options = options();
            let mut conn = fake.connect().await;
            if opened {
                account_pass(&mut conn, &store, account, &options).await;
                fake.world().append(name, 0, &[]);
            }
            fake.world().always.push((
                format!("EXAMINE \"{name}\""),
                Some("NO The item can't be opened".into()),
            ));
            for _ in 0..4 {
                let report = account_pass(&mut conn, &store, account, &options).await;
                assert_eq!(report.stats.skipped_missing, 1, "{name} {opened}");
            }
            assert_eq!(options.failing.lasting(), failing, "{name} {opened}");
            store.close().unwrap();
        }
    });
}

/// A server that answers NO to every FETCH in a folder has nothing left out there: the folder
/// fails, and its mail comes when the server serves it again.
#[test]
fn a_folder_that_refuses_every_fetch_keeps_failing() {
    runtime().block_on(async {
        let fake = four_folders().await;
        {
            let mut world = fake.world();
            world.append_many("Drafts", 300, |_| 1);
            for uid in 1..=303 {
                let message = ("Drafts".into(), uid);
                world.unfetchable.insert(message, Unfetchable::WithTheSet);
            }
        }
        let (_dir, store, account) = store();
        let options = options();
        let mut conn = fake.connect().await;
        for _ in 0..4 {
            account_pass(&mut conn, &store, account, &options).await;
        }
        let drafts = folder(&store, account, "Drafts").await;
        assert_eq!(held(&store, account).await, [0, 3, 3, 3]);
        assert!(options.unreadable.skipped(drafts).is_empty());
        assert!(options.failing.lasting());
        let fetches = fake.world().count("UID FETCH");
        assert!(fetches < 150, "{fetches} FETCHes in four passes");
        fake.world().unfetchable.clear();
        account_pass(&mut conn, &store, account, &options).await;
        assert_eq!(held(&store, account).await, [303, 3, 3, 3]);
        store.close().unwrap();
    });
}

/// A folder that breaks the connection twice in a row sits out the next pass, so the folders
/// after it sync, and is tried again later.
#[test]
fn a_folder_that_breaks_the_connection_doesnt_stop_the_others() {
    runtime().block_on(async {
        let fake = four_folders().await;
        fake.world()
            .always
            .push(("EXAMINE \"Drafts\"".into(), None));
        let (_dir, store, account) = store();
        let options = options();
        let mut passes = Vec::new();
        for _ in 0..8 {
            let mut conn = fake.connect().await;
            let locks = FolderLocks::default();
            let passed = sync_account(&mut conn, &store, account, &options, &locks, |_, _| {});
            passes.push(passed.await.is_ok());
        }
        assert_eq!(
            passes,
            [false, false, true, false, true, true, false, true],
            "tried more and more rarely"
        );
        assert_eq!(held(&store, account).await, [0, 3, 3, 3]);
        assert!(options.failing.lasting());

        fake.world().always.clear();
        options.failing.try_again();
        let mut conn = fake.connect().await;
        account_pass(&mut conn, &store, account, &options).await;
        assert_eq!(held(&store, account).await, [3, 3, 3, 3]);
        assert!(!options.failing.lasting());
        store.close().unwrap();
    });
}

/// A first sync cut again and again gets further each time, so its folder never sits out.
#[test]
fn a_folder_that_gets_further_at_every_cut_isnt_failing() {
    runtime().block_on(async {
        let fake = Fake::start(Flavor::Qresync).await;
        {
            let mut world = fake.world();
            world.create("INBOX", &[]);
            world.append_many("INBOX", 900, |_| 1);
        }
        let (_dir, store, account) = store();
        let options = options();
        for _ in 0..4 {
            fake.world().cut("HEADER.FIELDS", 1, 10);
            let mut conn = fake.connect().await;
            let locks = FolderLocks::default();
            sync_account(&mut conn, &store, account, &options, &locks, |_, _| {})
                .await
                .unwrap_err();
            let inbox = folder(&store, account, "INBOX").await;
            assert!(!options.failing.waiting(inbox));
        }
        assert!(!options.failing.lasting());
        let mut conn = fake.connect().await;
        account_pass(&mut conn, &store, account, &options).await;
        assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
        store.close().unwrap();
    });
}

#[test]
fn the_inbox_left_to_another_connection_gets_only_the_backstop() {
    runtime().block_on(async {
        let fake = Fake::start(Flavor::Qresync).await;
        seed(&fake);
        let (_dir, store, account) = store();
        let mut conn = fake.connect().await;
        account_pass(&mut conn, &store, account, &options()).await;
        let inbox = folder(&store, account, "INBOX").await;
        fake.world().append("INBOX", 0, &[]);
        let mut options = options();
        options.elsewhere = Some(Elsewhere {
            folder: inbox,
            backstop: false,
        });
        let skipped = account_pass(&mut conn, &store, account, &options).await;
        assert_eq!(skipped.stats.passes, 0, "{:?}", skipped.stats);
        assert_eq!(state(&store, inbox).await.messages, 30);
        options.elsewhere = Some(Elsewhere {
            folder: inbox,
            backstop: true,
        });
        let backstop = account_pass(&mut conn, &store, account, &options).await;
        assert_eq!((backstop.stats.passes, backstop.stats.stored), (1, 1));
        let quiet = account_pass(&mut conn, &store, account, &options).await;
        assert_eq!((quiet.stats.passes, quiet.stats.status_skips), (0, 2));
        store.close().unwrap();
    });
}

#[test]
fn opened_folders_sync_and_all_mail_never_by_itself() {
    runtime().block_on(async {
        let fake = Fake::start(Flavor::Qresync).await;
        seed(&fake);
        {
            let mut world = fake.world();
            world.create("Alt", &["\\All"]);
            world.append_many("Alt", 4, |_| 1);
            world.create("Mappe", &["\\Noselect"]);
        }
        let (_dir, store, account) = store();
        let mut conn = fake.connect().await;
        let locks = FolderLocks::default();
        account_pass(&mut conn, &store, account, &options()).await;
        let plain = folder(&store, account, "Arkiv2").await;
        let all = folder(&store, account, "Alt").await;
        for id in [plain, all] {
            assert_eq!(state(&store, id).await.state, SyncState::New);
            let opened = sync_folder(&mut conn, &store, id, &options(), &locks, |_| {})
                .await
                .unwrap();
            assert_eq!(opened.stats.passes, 1);
        }
        assert_eq!(state(&store, plain).await.messages, 3);
        {
            let mut world = fake.world();
            world.append("Arkiv2", 0, &[]);
            world.append("Alt", 0, &[]);
        }
        account_pass(&mut conn, &store, account, &options()).await;
        assert_eq!(
            state(&store, plain).await.messages,
            4,
            "opened once, synced since"
        );
        assert_eq!(
            state(&store, all).await.messages,
            4,
            "\\All: only when opened"
        );
        store.close().unwrap();
    });
}

/// One random change to the fake, like S1's mutator: appends, flag changes, moves, expunges,
/// copies and flag storms over INBOX and two folders, and one delete-and-recreate.
fn mutate(world: &mut fake::World, rng: &mut Rng, reset: bool) {
    const FOLDERS: [&str; 3] = ["INBOX", "Arkiv", "Midlertidig"];
    const FLAGS: [&str; 6] = [
        "\\Seen",
        "\\Flagged",
        "\\Answered",
        "\\Deleted",
        "$Label1",
        "Prioritert",
    ];
    if reset {
        world.recreate("Midlertidig");
        world.append("Midlertidig", 1, &[]);
        return;
    }
    let name = if rng.chance(50) {
        "INBOX"
    } else {
        *rng.pick(&FOLDERS)
    };
    let uids = world.uids(name);
    let flags: Vec<&str> = FLAGS.iter().copied().filter(|_| rng.chance(30)).collect();
    match rng.below(100) {
        _ if uids.is_empty() => {
            world.append(name, rng.below(200) as i64, &flags);
        }
        0..25 => {
            world.append(name, rng.below(200) as i64, &flags);
        }
        25..55 => {
            let uid = *rng.pick(&uids);
            world.set_flags(name, uid, &flags);
        }
        55..70 => {
            let uid = *rng.pick(&uids);
            let target = *rng.pick(&FOLDERS);
            if target != name {
                world.append(target, 1, &flags);
                world.expunge(name, uid);
            }
        }
        70..85 => {
            let uid = *rng.pick(&uids);
            world.expunge(name, uid);
        }
        85..93 => {
            let target = *rng.pick(&FOLDERS);
            world.append(target, rng.below(200) as i64, &flags);
        }
        _ => {
            for uid in world.uids("INBOX") {
                world.set_flags("INBOX", uid, &["\\Flagged"]);
            }
        }
    }
}

#[test]
fn a_short_randomized_run_ends_equal_on_every_flavour() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            for seed in 1..=4u64 {
                let fake = Fake::start(flavor).await;
                let mut rng = Rng(seed);
                {
                    let mut world = fake.world();
                    for name in ["INBOX", "Arkiv", "Midlertidig"] {
                        world.create(name, &[]);
                    }
                    world.append_many("INBOX", 120, |n| if n < 60 { 150 } else { 5 });
                    world.append_many("Arkiv", 30, |_| 3);
                    world.append_many("Midlertidig", 10, |_| 3);
                }
                let (_dir, store, account) = store();
                let mut options = options();
                options.window = Window {
                    days: 90,
                    max: 50,
                    min: 20,
                };
                options.older = 15;
                let locks = FolderLocks::default();
                let mut conn = fake.connect().await;
                let reset_at = 50 + rng.below(200);
                let mut report = account_pass(&mut conn, &store, account, &options).await;
                for step in 0..300 {
                    {
                        let mut world = fake.world();
                        mutate(&mut world, &mut rng, step == reset_at);
                        if rng.chance(10) {
                            let mut during = rng.clone();
                            during.next_u64();
                            world.on("UID FETCH", move |world| {
                                let mut during = during;
                                mutate(world, &mut during, false);
                            });
                        }
                    }
                    if rng.chance(25) {
                        report.add(account_pass(&mut conn, &store, account, &options).await);
                        for name in ["Arkiv", "Midlertidig"] {
                            let id = folder(&store, account, name).await;
                            if state(&store, id).await.uidvalidity.is_none() {
                                report.add(
                                    sync_folder(&mut conn, &store, id, &options, &locks, |_| {})
                                        .await
                                        .unwrap(),
                                );
                            }
                        }
                    }
                    if rng.chance(5) {
                        let inbox = folder(&store, account, "INBOX").await;
                        let older = load_older(&mut conn, &store, inbox, &options, &locks)
                            .await
                            .unwrap();
                        report.add(older.report);
                    }
                }
                fake.world().clear_hooks();
                report.add(account_pass(&mut conn, &store, account, &options).await);
                let mut divergences = diverged(&fake, &store, account).await;
                if !divergences.is_empty() {
                    // A change made during the last pass shows in the next one.
                    report.add(account_pass(&mut conn, &store, account, &options).await);
                    divergences = diverged(&fake, &store, account).await;
                }
                assert_eq!(
                    divergences,
                    Vec::<String>::new(),
                    "{flavor:?} seed {seed}: {:?}",
                    report.stats
                );
                if flavor == Flavor::Rev1 {
                    // Without UNSELECT the folder left selected got no STATUS; the last pass
                    // leaves another one selected.
                    report.add(account_pass(&mut conn, &store, account, &options).await);
                }
                assert_eq!(
                    counts_diverged(&fake, &store, account).await,
                    Vec::<String>::new(),
                    "{flavor:?} seed {seed}: the counts shown are the server's"
                );
                assert!(report.stats.resets >= 1, "{flavor:?} seed {seed}");
                assert_eq!(store.check().recv().await.unwrap(), Vec::<String>::new());
                println!("{flavor:?} seed {seed}: {:?}", report.stats);
                store.close().unwrap();
            }
        }
    });
}

/// The control: a cache with one flag flipped and one row removed behind the sync's back must
/// show exactly those two divergences.
#[test]
fn the_comparison_catches_a_corrupted_cache() {
    runtime().block_on(async {
        let fake = Fake::start(Flavor::Qresync).await;
        seed(&fake);
        let (_dir, store, account) = store();
        let mut conn = fake.connect().await;
        account_pass(&mut conn, &store, account, &options()).await;
        assert_eq!(diverged(&fake, &store, account).await, Vec::<String>::new());
        let inbox = folder(&store, account, "INBOX").await;
        let rows = store.folder_messages(inbox).recv().await.unwrap();
        store
            .set_flags(vec![rows[3].id], Flags::FLAGGED, Flags::NONE)
            .recv()
            .await
            .unwrap();
        store.remove(vec![rows[7].id]).recv().await.unwrap();
        let found = diverged(&fake, &store, account).await;
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].contains("uid 4 server") && found[1].contains("uid 8 missing"));
        store.close().unwrap();
    });
}

/// A message the server refuses doesn't hold up the folder's other changes when the pass also
/// fills in List-Unsubscribe.
#[test]
fn a_refused_list_unsubscribe_fetch_ends_the_backfill() {
    runtime().block_on(async {
        let fake = Fake::start(Flavor::Qresync).await;
        seed(&fake);
        let (dir, store, account) = store();
        let mut conn = fake.connect().await;
        account_pass(&mut conn, &store, account, &options()).await;
        let db = rusqlite::Connection::open(dir.path().join("store.sqlite")).unwrap();
        db.busy_timeout(std::time::Duration::from_secs(5)).unwrap();
        db.execute_batch("UPDATE folders SET unsubscribe_backfill = 1;")
            .unwrap();
        drop(db);
        let refused = ("INBOX".into(), 5);
        let how = Unfetchable::Alone;
        fake.world().unfetchable.insert(refused, how);
        let report = account_pass(&mut conn, &store, account, &options()).await;
        assert_eq!(report.stats.skipped_missing, 0, "{:?}", report.stats);
        let inbox = folder(&store, account, "INBOX").await;
        assert!(!state(&store, inbox).await.unsubscribe_backfill);
        store.close().unwrap();
    });
}

#[test]
fn mail_stored_before_v13_gets_its_list_unsubscribe_once() {
    runtime().block_on(async {
        for flavor in Flavor::ALL {
            let fake = Fake::start(flavor).await;
            seed(&fake);
            fake.world().append_extra(
                "INBOX",
                "List-Unsubscribe: <mailto:ut@butikk.example>, <https://butikk.example/u/1>\r\n\
                 List-Unsubscribe-Post: List-Unsubscribe=One-Click\r\n",
            );
            let (dir, store, account) = store();
            let mut conn = fake.connect().await;
            account_pass(&mut conn, &store, account, &options()).await;
            let found = |store: &Store| {
                store
                    .search("is:subscription", None, 10)
                    .recv_blocking()
                    .unwrap()
                    .value
                    .len()
            };
            assert_eq!(found(&store), 1, "{flavor:?}: the header FETCH asks for it");
            // What a store migrated to v13 holds: the rows without it, the folders marked.
            let db = rusqlite::Connection::open(dir.path().join("store.sqlite")).unwrap();
            db.busy_timeout(std::time::Duration::from_secs(5)).unwrap();
            db.execute_batch(
                "UPDATE messages SET list_unsubscribe = NULL, one_click = 0;
                 UPDATE folders SET unsubscribe_backfill = 1;",
            )
            .unwrap();
            assert_eq!(found(&store), 0);
            let inbox = folder(&store, account, "INBOX").await;
            assert!(state(&store, inbox).await.unsubscribe_backfill);
            account_pass(&mut conn, &store, account, &options()).await;
            assert_eq!(found(&store), 1, "{flavor:?}: backfilled");
            // A folder the policy doesn't sync gets it when it is opened.
            assert_eq!(marked(&store, account).await, ["Arkiv2"], "{flavor:?}");
            let archive = folder(&store, account, "Arkiv2").await;
            sync_folder(
                &mut conn,
                &store,
                archive,
                &options(),
                &FolderLocks::default(),
                |_| {},
            )
            .await
            .unwrap();
            assert_eq!(
                marked(&store, account).await,
                Vec::<String>::new(),
                "{flavor:?}"
            );
            let one_click: bool = db
                .query_row(
                    "SELECT one_click FROM messages WHERE list_unsubscribe IS NOT NULL",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert!(one_click);
            if flavor != Flavor::Rev1 {
                let report = account_pass(&mut conn, &store, account, &options()).await;
                assert_eq!(
                    report.stats.passes, 0,
                    "{flavor:?}: STATUS skips them again"
                );
            }
            drop(db);
            store.close().unwrap();
        }
    });
}

/// The folders still marked for the List-Unsubscribe backfill.
async fn marked(store: &Store, account: AccountId) -> Vec<String> {
    store
        .account_folders(account)
        .recv()
        .await
        .unwrap()
        .into_iter()
        .filter(|state| state.unsubscribe_backfill)
        .map(|state| state.name_raw)
        .collect()
}
