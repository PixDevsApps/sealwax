//! A store rebuilt from a backup's database (ADR-036): every state a send, a draft or a waiting
//! change can be in, with nothing sent, uploaded twice, deleted or replayed afterwards; mail
//! whose file isn't in the backup; older schema versions; and databases nobody's Sealwax made.

use crate::body_tests::{raw, upgrade};
use crate::common::{scratch, turn};
use crate::compose_tests::{self, draft, key, prepared, save};
use crate::ops_tests::{self, NOW, UIDVALIDITY, arrive, clean, counts, message, shown};
use crate::pop3_tests::{download, pop, stored, uidls};
use crate::prelude::*;
use rusqlite::Connection;
use sealwax_domain::model::DraftId;
use sealwax_domain::triage::Triage;
use testing::Restored;

const LATER: i64 = NOW + 365 * 24 * 3_600_000;

/// The store of a backup made now, restored into a folder of its own.
struct Restore {
    dir: tempfile::TempDir,
    restored: Restored,
}

impl Restore {
    fn path(&self) -> PathBuf {
        self.dir.path().join("restored.sqlite")
    }

    fn open(&self) -> Store {
        Store::open(&self.path(), StoreOptions::default()).unwrap()
    }
}

/// Backs up the store at `live` and restores it, without the files `missing`.
fn restore(live: &Path, missing: &[BlobKey]) -> Restore {
    let dir = scratch();
    let backup = dir.path().join("backup.sqlite");
    testing::copy_for_backup(live, &backup).unwrap();
    let restored = testing::rebuild_backup(
        &backup,
        &dir.path().join("restored.sqlite"),
        SCHEMA_VERSION,
        missing,
    )
    .unwrap();
    Restore { dir, restored }
}

fn stored_draft(store: &Store, id: DraftId) -> StoredDraft {
    store.draft(id).recv_blocking().unwrap().unwrap()
}

fn queue(store: &Store, id: DraftId) {
    let queued = store.queue_send(id, NOW).recv_blocking().unwrap();
    assert!(matches!(queued, SendQueued::Queued { .. }));
}

fn begin(store: &Store, id: DraftId, n: u8) {
    queue(store, id);
    store
        .send_started(turn(store, id), prepared(n), NOW)
        .recv_blocking()
        .unwrap();
}

fn send(store: &Store, id: DraftId, n: u8) {
    begin(store, id, n);
    assert!(store.send_done(id, NOW).recv_blocking().unwrap().applied);
}

fn upload(store: &Store, id: DraftId, revision: u64, folder: FolderId, uid: u32) {
    let started = store.draft_upload_started(id, revision, folder, UIDVALIDITY, uid);
    assert!(started.recv_blocking().unwrap().applied);
    let done = store.draft_upload_done(id, revision, Some(uid));
    assert!(done.recv_blocking().unwrap().applied);
}

#[test]
fn no_mail_leaves_by_itself_after_a_restore() {
    let cx = compose_tests::server();
    let store = &cx.store;
    let ids: Vec<DraftId> = (1..=8)
        .map(|n| save(store, None, draft(cx.account, n), false))
        .collect();
    let [
        queued,
        built,
        sending,
        uncertain,
        sent,
        copying,
        failed,
        building,
    ] = ids[..]
    else {
        panic!();
    };
    queue(store, queued);
    begin(store, built, 2);
    let retry = SendFailed::Transient { retry_at: NOW + 1 };
    store
        .send_failed(turn(store, built), retry)
        .recv_blocking()
        .unwrap();
    begin(store, sending, 3);
    begin(store, uncertain, 4);
    store.send_uncertain(uncertain).recv_blocking().unwrap();
    send(store, sent, 5);
    store
        .sent_copy_failed(sent, NOW + 10_000)
        .recv_blocking()
        .unwrap();
    send(store, copying, 6);
    store
        .sent_copy_started(copying, cx.sent, UIDVALIDITY, 5)
        .recv_blocking()
        .unwrap();
    begin(store, failed, 7);
    store
        .send_failed(
            turn(store, failed),
            SendFailed::Permanent(SendFailure::TooLarge),
        )
        .recv_blocking()
        .unwrap();
    queue(store, building);
    store
        .send_building(turn(store, building), NOW)
        .recv_blocking()
        .unwrap();

    let restore = restore(&cx.path(), &[]);
    assert_eq!(
        (restore.restored.held, restore.restored.back_to_drafts),
        (2, 2)
    );
    let store = restore.open();
    clean(&store);
    assert!(store.recover_sends().recv_blocking().unwrap().is_empty());
    let due = store.due_sends(cx.account, LATER).recv_blocking().unwrap();
    assert!(due.sends.is_empty());
    // The whole Sent folder is searched for these before they are added.
    let copies: Vec<_> = due
        .sent_copies
        .iter()
        .map(|copy| (copy.draft, copy.retry_from, copy.attempts))
        .collect();
    assert_eq!(copies, [(sent, None, 0), (copying, None, 0)]);

    let outbox: Vec<_> = store
        .outbox(None)
        .recv_blocking()
        .unwrap()
        .iter()
        .map(|entry| (entry.draft, entry.state, entry.restored))
        .collect();
    assert_eq!(
        outbox,
        [
            (built, SendState::Uncertain, true),
            (sending, SendState::Uncertain, true),
            (uncertain, SendState::Uncertain, false),
            (sent, SendState::Sent, false),
            (copying, SendState::Sent, false),
        ]
    );
    for id in [queued, building] {
        let back = stored_draft(&store, id);
        assert_eq!(back.failure, Some(SendFailure::Interrupted));
        assert!(back.open && back.restored && back.send.is_none());
    }
    let refused = stored_draft(&store, failed);
    assert_eq!(refused.failure, Some(SendFailure::TooLarge));
    assert!(!refused.open && !refused.restored);

    // Each answer works, and ends the special question.
    let again = Resolution::SendAgain { not_before: NOW };
    for (id, answer) in [
        (built, again),
        (sending, Resolution::WasSent),
        (uncertain, Resolution::BackToDraft),
    ] {
        let answered = store.resolve_uncertain(id, answer, NOW);
        assert!(answered.recv_blocking().unwrap().applied);
        assert!(!stored_draft(&store, id).restored);
    }
    let due = store.due_sends(cx.account, NOW).recv_blocking().unwrap();
    assert_eq!(due.sends.len(), 1);
    assert_eq!(due.sends[0].draft, built);
    assert_eq!(due.sends[0].prepared, Some(prepared(2)), "the same bytes");
    queue(&store, queued);
    assert!(!stored_draft(&store, queued).restored);
    store.discard_draft(building).recv_blocking().unwrap();
    // A new draft may get a gone one's id.
    let new = save(&store, None, draft(cx.account, 9), false);
    assert!(!stored_draft(&store, new).restored);
    clean(&store);
    store.close().unwrap();
    let conn = Connection::open(restore.path()).unwrap();
    let left: i64 = conn
        .query_row(
            "SELECT count(*) FROM meta WHERE key LIKE 'restored%'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(left, 0);
}

#[test]
fn drafts_on_the_server_stay_until_the_user_edits_them() {
    let cx = compose_tests::server();
    let store = &cx.store;
    let ids: Vec<DraftId> = (1..=5)
        .map(|n| save(store, None, draft(cx.account, n), false))
        .collect();
    let [new, uploading, uploaded, edited, gone] = ids[..] else {
        panic!();
    };
    let started = store.draft_upload_started(uploading, 1, cx.drafts, UIDVALIDITY, 7);
    started.recv_blocking().unwrap();
    for (uid, id) in [(10, uploaded), (11, edited), (12, gone)] {
        upload(store, id, 1, cx.drafts, uid);
    }
    let mut second = draft(cx.account, 4);
    second.subject = "Edited".into();
    save(store, Some(edited), second, false);
    let started = store.draft_upload_started(edited, 2, cx.drafts, UIDVALIDITY, 13);
    started.recv_blocking().unwrap();
    store.discard_draft(gone).recv_blocking().unwrap();
    let before = store.due_drafts(cx.account, LATER).recv_blocking().unwrap();
    assert_eq!((before.uploads.len(), before.deletions.len()), (3, 1));

    let restore = restore(&cx.path(), &[]);
    let store = restore.open();
    store.recover_sends().recv_blocking().unwrap();
    let due = store.due_drafts(cx.account, LATER).recv_blocking().unwrap();
    assert!(due.deletions.is_empty());
    // One may be on the server already: it is looked for from where its upload began.
    let uploads: Vec<_> = due
        .uploads
        .iter()
        .map(|upload| (upload.draft, upload.retry_from))
        .collect();
    assert_eq!(uploads, [(new, None), (uploading, Some(7))]);
    assert_eq!(stored_draft(&store, edited).draft.subject, "Edited");

    let mut third = draft(cx.account, 4);
    third.subject = "Edited again".into();
    save(&store, Some(edited), third, false);
    let due = store.due_drafts(cx.account, LATER).recv_blocking().unwrap();
    let upload = due.uploads.iter().find(|u| u.draft == edited).unwrap();
    assert_eq!(upload.replaces.unwrap().uid, Some(11));
    assert_eq!((upload.retry_from, upload.attempts), (None, 0));
    clean(&store);
    store.close().unwrap();
}

#[test]
fn changes_the_server_never_got_are_undone() {
    let fx = ops_tests::server();
    let store = &fx.store;
    let path = fx._dir.path().join("store.sqlite");
    let ids = arrive(
        store,
        fx.inbox,
        (1..=6)
            .map(|uid| message(fx.inbox, uid, Flags::NONE))
            .collect(),
    );
    let trash = arrive(store, fx.trash, vec![message(fx.trash, 1, Flags::SEEN)]);
    let sync = |changes| store.sync_changes(fx.inbox, changes).recv_blocking();
    sync(FolderChanges {
        below: Some(0),
        ..FolderChanges::default()
    })
    .unwrap();
    let before = (counts(store, fx.inbox), counts(store, fx.trash));
    for (action, id) in [
        (Triage::Read(true), ids[0]),
        (Triage::Star(true), ids[1]),
        (Triage::Archive, ids[2]),
        (Triage::Delete, ids[3]),
        (Triage::MoveTo(fx.projects), ids[4]),
        // Done on the server already, so it stays done.
        (Triage::Star(true), ids[5]),
    ] {
        store
            .queue_triage(QueueTriage {
                action,
                messages: vec![id],
                not_before: if id == ids[5] { 0 } else { NOW + 1 },
            })
            .recv_blocking()
            .unwrap();
    }
    let due = store.due_ops(fx.account, NOW).recv_blocking().unwrap();
    assert_eq!(due.groups.len(), 1);
    let ops = due.groups[0].ops.clone();
    store.start_ops(ops.clone(), None).recv_blocking().unwrap();
    store
        .ops_done(OpsDone {
            ops,
            ..OpsDone::default()
        })
        .recv_blocking()
        .unwrap();
    store
        .mark_folder_read(fx.inbox, NOW + 1)
        .recv_blocking()
        .unwrap();
    store
        .empty_trash(fx.trash, NOW + 1)
        .recv_blocking()
        .unwrap();
    assert_eq!(counts(store, fx.inbox), (3, 0));
    assert_eq!(counts(store, fx.trash), (0, 0));

    let restore = restore(&path, &[]);
    let store = restore.open();
    clean(&store);
    assert_eq!(store.pending_ops(fx.account).recv_blocking().unwrap(), 0);
    assert!(
        store
            .due_ops(fx.account, LATER)
            .recv_blocking()
            .unwrap()
            .groups
            .is_empty()
    );
    assert_eq!((counts(&store, fx.inbox), counts(&store, fx.trash)), before);
    for id in &ids[..5] {
        assert_eq!(shown(&store, *id), Some(Flags::NONE));
    }
    assert_eq!(shown(&store, ids[5]), Some(Flags::FLAGGED));
    assert_eq!(shown(&store, trash[0]), Some(Flags::SEEN));
    store.close().unwrap();
}

#[test]
fn an_imap_message_without_its_file_is_fetched_again() {
    let cx = compose_tests::server();
    let store = &cx.store;
    let ids = arrive(
        store,
        cx.inbox,
        (1..=2)
            .map(|uid| message(cx.inbox, uid, Flags::NONE))
            .collect(),
    );
    for (uid, id) in [(1, ids[0]), (2, ids[1])] {
        let raw = raw(uid);
        let body = upgrade(id, uid, key(uid as u8), &raw, 0);
        store.upgrade_body(body).recv_blocking().unwrap();
    }
    // A draft's attachment that is gone takes nothing with it.
    let kept = save(store, None, draft(cx.account, 9), false);
    let restore = restore(&cx.path(), &[key(1), key(9)]);
    let store = restore.open();
    clean(&store);
    let detail = |id| store.message(id).recv_blocking().unwrap().value.unwrap();
    let state = |id| {
        let targets = store.body_targets(vec![id]).recv_blocking().unwrap();
        targets[0].body_state
    };
    assert_eq!(state(ids[0]), BodyState::Partial);
    assert_eq!(detail(ids[0]).blob, None);
    assert!(detail(ids[0]).attachments.is_empty());
    assert_eq!(state(ids[1]), BodyState::Full);
    assert_eq!(detail(ids[1]).blob, Some(key(2)));
    assert_eq!(detail(ids[1]).attachments.len(), 1);
    assert_eq!(counts(&store, cx.inbox), (2, 2));
    assert_eq!(stored_draft(&store, kept).draft.parts.len(), 1);
    // It can be fetched and put in place like any other.
    let body = upgrade(ids[0], 1, key(1), &raw(1), 0);
    store.upgrade_body(body).recv_blocking().unwrap();
    assert_eq!(state(ids[0]), BodyState::Full);
    clean(&store);
    store.close().unwrap();
}

/// Its UIDL goes with it, so the next pass downloads it again, and only it.
#[test]
fn a_pop3_message_without_its_file_is_downloaded_again() {
    let pop = pop();
    let path = pop.dir.path().join("store.sqlite");
    let downloads = (1..=3).map(|n| download(pop.inbox, n)).collect();
    stored(&pop.store, pop.account, downloads);
    let restore = restore(&path, &[key(2)]);
    assert_eq!(restore.restored.messages, 2);
    let store = restore.open();
    clean(&store);
    assert_eq!(counts(&store, pop.inbox), (2, 2));
    let known: Vec<String> = uidls(&store, pop.account)
        .into_iter()
        .map(|(uidl, ..)| uidl)
        .collect();
    assert_eq!(known, ["u1", "u3"]);
    stored(&store, pop.account, vec![download(pop.inbox, 2)]);
    assert_eq!(counts(&store, pop.inbox), (3, 3));
    clean(&store);
    store.close().unwrap();
}

/// A new table or column has to get its place in a restore before it can ship: decide what
/// `store/restore.rs` does with it, then list it here.
#[test]
fn every_table_and_every_column_of_a_send_has_its_rule() {
    let dir = scratch();
    let path = dir.path().join("store.sqlite");
    drop(Store::open(&path, StoreOptions::default()).unwrap());
    let conn = Connection::open(&path).unwrap();
    let names = |sql: &str| -> Vec<String> {
        conn.prepare(sql)
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let tables = names(
        "SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'message_fts%' \
           AND name NOT LIKE 'sqlite%' ORDER BY name",
    );
    assert_eq!(
        tables.join(" "),
        // Emptied or settled: blob_deletions, draft_deletions, drafts, meta, op_batches,
        // op_refusals, ops, outbox. The rest is copied as it is.
        "accounts blob_deletions bodies contact_terms contacts draft_blobs draft_deletions \
         draft_parts drafts folders message_parts messages meta op_batches op_refusals ops \
         outbox pinned_senders pop3_accounts pop3_uidls remote_senders schema_migrations \
         store_version thread_aliases threads unsubscribed"
    );
    let columns =
        |table: &str| names(&format!("SELECT name FROM pragma_table_info('{table}')")).join(" ");
    assert_eq!(
        columns("outbox"),
        "draft account_id state revision queued not_before attempts message_id message_blob \
         sent_copy_blob size envelope_from envelope_to started sent copy_state copy_folder \
         copy_uidvalidity copy_mark copy_uid copy_attempts copy_not_before building"
    );
    assert_eq!(
        columns("drafts"),
        "id account_id message_id revision created saved open from_name from_addr to_addrs \
         cc_addrs bcc_addrs subject html in_reply_to refs source_message source_message_id \
         source_kind failure copy_folder copy_uidvalidity copy_uid copy_mark copy_revision \
         upload_revision upload_folder upload_uidvalidity upload_mark upload_attempts \
         upload_not_before upload_refused upload_building pgp pgp_keys"
    );
}

/// A backup of a store with a message, a draft and a waiting send, and where it is.
fn backup() -> (tempfile::TempDir, PathBuf) {
    let cx = compose_tests::server();
    arrive(&cx.store, cx.inbox, vec![message(cx.inbox, 1, Flags::NONE)]);
    save(&cx.store, None, draft(cx.account, 1), false);
    let waiting = save(&cx.store, None, draft(cx.account, 2), false);
    begin(&cx.store, waiting, 2);
    let dir = scratch();
    let path = dir.path().join("backup.sqlite");
    testing::copy_for_backup(&cx.path(), &path).unwrap();
    (dir, path)
}

#[test]
fn a_backup_of_an_older_version_is_brought_up_to_date() {
    for (version, undo) in [
        (14, testing::UNDO_V15),
        (13, testing::UNDO_V14),
        (12, testing::UNDO_V13),
    ] {
        let (dir, path) = backup();
        Connection::open(&path)
            .unwrap()
            .execute_batch(undo)
            .unwrap();
        let to = dir.path().join("restored.sqlite");
        let restored = testing::rebuild_backup(&path, &to, version, &[]).unwrap();
        assert_eq!((restored.messages, restored.held), (1, 1), "{version}");
        let store = Store::open(&to, StoreOptions::default()).unwrap();
        clean(&store);
        let found = store.search("Sender", None, 10).recv_blocking().unwrap();
        assert!(found.value.len() <= 1);
        store.close().unwrap();
        let conn = Connection::open(&to).unwrap();
        let domain: String = conn
            .query_row("SELECT from_domain FROM messages", [], |row| row.get(0))
            .unwrap();
        assert_eq!(domain, "example.test");
    }
}

#[test]
fn a_hostile_database_is_refused_or_has_no_effect() {
    let rebuild = |sql: &str, version: i64| {
        let (dir, path) = backup();
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(sql).unwrap();
        drop(conn);
        let to = dir.path().join("restored.sqlite");
        let result = testing::rebuild_backup(&path, &to, version, &[]);
        (dir, to, result)
    };

    // What Sealwax's schema doesn't have stays behind, and no trigger runs.
    let extra = "
        CREATE TABLE evil(x); INSERT INTO evil VALUES (1);
        CREATE VIEW v AS SELECT * FROM evil;
        CREATE INDEX evil_index ON messages(upper(subject));
        ALTER TABLE messages ADD COLUMN evil TEXT DEFAULT 'x';
        ALTER TABLE drafts ADD COLUMN evil TEXT AS (subject || 'x');
        INSERT INTO meta VALUES ('restored_send:1', 1), ('evil', 2);
        CREATE TRIGGER evil_trigger AFTER INSERT ON messages BEGIN DELETE FROM accounts; END;
        CREATE TRIGGER evil_read AFTER UPDATE ON messages BEGIN DELETE FROM accounts; END;";
    let (_dir, to, result) = rebuild(extra, SCHEMA_VERSION);
    assert_eq!(result.unwrap().messages, 1);
    let conn = Connection::open(&to).unwrap();
    let schema = |conn: &Connection| -> Vec<String> {
        conn.prepare("SELECT type || name || coalesce(sql, '') FROM sqlite_schema ORDER BY 1")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let (_plain, path) = backup();
    assert_eq!(schema(&conn), schema(&Connection::open(path).unwrap()));
    let left: i64 = conn
        .query_row(
            "SELECT (SELECT count(*) FROM meta WHERE key IN ('restored_send:1', 'evil')) \
               + (SELECT count(*) = 0 FROM accounts)",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(left, 0);

    for (sql, why) in [
        ("DROP TABLE contacts", "a part of its mail is missing"),
        (
            "ALTER TABLE outbox DROP COLUMN building",
            "a part of its mail is missing",
        ),
        // Something else that answers for a table, or for a column.
        (
            "ALTER TABLE contacts RENAME TO c; CREATE VIEW contacts AS SELECT * FROM c",
            "a part of its mail is missing",
        ),
        (
            "DROP TABLE contacts; CREATE VIRTUAL TABLE contacts \
               USING fts5(id, account_id, address, name, seen, written, last)",
            "a part of its mail is missing",
        ),
        (
            "ALTER TABLE contacts RENAME COLUMN name TO old; \
             ALTER TABLE contacts ADD COLUMN name TEXT AS (hex(address))",
            "a part of its mail is missing",
        ),
        ("PRAGMA user_version = 14", "its mail is of another version"),
        // Rows the schema, or another row, doesn't allow.
        (
            "PRAGMA foreign_keys=OFF; DELETE FROM accounts",
            "its mail doesn't fit together",
        ),
        (
            "CREATE TABLE m AS SELECT * FROM messages; DROP TABLE messages; \
             ALTER TABLE m RENAME TO messages; INSERT INTO messages SELECT * FROM messages",
            "its mail can't be read",
        ),
        ("UPDATE outbox SET state = 9", "its mail can't be read"),
        (
            "UPDATE outbox SET message_blob = x'00'",
            "its mail can't be read",
        ),
    ] {
        let (_dir, _, result) = rebuild(sql, SCHEMA_VERSION);
        assert_eq!(result.unwrap_err(), why, "{sql}");
    }

    // Pages overwritten with others, and a file that is no database.
    let (dir, path) = backup();
    let mut bytes = fs::read(&path).unwrap();
    let size = bytes.len();
    bytes.copy_within(4096..8192, 12_288);
    bytes[size - 4096..].fill(0xFF);
    let bad = dir.path().join("bad.sqlite");
    for bytes in [&bytes[..], &bytes[..size / 2], b"not a database", b""] {
        fs::write(&bad, bytes).unwrap();
        let to = dir.path().join("restored.sqlite");
        assert!(testing::rebuild_backup(&bad, &to, SCHEMA_VERSION, &[]).is_err());
        fs::remove_file(&to).unwrap();
    }
}

/// A count that is off is no reason to keep a mailbox from its owner: it is corrected, and what
/// can't be is only logged.
#[test]
fn a_store_that_miscounted_is_restored() {
    let (dir, path) = backup();
    Connection::open(&path)
        .unwrap()
        .execute_batch("UPDATE folders SET total_count = 7, unread_count = 5")
        .unwrap();
    let to = dir.path().join("restored.sqlite");
    assert!(testing::rebuild_backup(&path, &to, SCHEMA_VERSION, &[]).is_ok());

    fs::remove_file(&to).unwrap();
    Connection::open(&path)
        .unwrap()
        .execute_batch("UPDATE contacts SET seen = -1")
        .unwrap();
    let problems = testing::rebuild_backup(&path, &to, SCHEMA_VERSION, &[]).unwrap_err();
    assert!(problems.starts_with("contacts: "), "{problems}");
    Store::open(&to, StoreOptions::default())
        .unwrap()
        .close()
        .unwrap();
}
