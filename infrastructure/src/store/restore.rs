//! A store rebuilt from a backup's database (ADR-036). That database is untrusted: it is only
//! read, through a connection that trusts nothing in its schema, and nothing but the known
//! columns of the known tables goes into a new database made here. The copy is then brought up
//! to this build's schema, and what the old computer had not finished is settled: no mail
//! leaves by itself, and no change made there before the backup is replayed on the server.

use super::compose::{self, COPY_PENDING, COPY_SERVER, UNCERTAIN};
use super::compose_api::{SendFailure, SendState};
use super::writer::compose::leave_outbox;
use super::writer::recompute_thread;
use super::{BodyState, StoreError, check, copy, schema};
use crate::cancel::Cancel;
use rusqlite::config::DbConfig;
use rusqlite::limits::Limit;
use rusqlite::{Connection, ErrorCode, OpenFlags, params};
use sealwax_domain::model::{BlobKey, DraftId, ThreadId};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

/// The longest value taken, in bytes: far above the largest draft, far below SQLite's own limit
/// of 1 GB for each value of a row.
const MAX_VALUE: i32 = 256 * 1024 * 1024;

/// The message files of a backup, as the database should name them.
pub(crate) struct Files {
    /// Those that are there.
    pub present: BTreeSet<BlobKey>,
    /// Those that were gone when the backup was made, or damaged.
    pub missing: BTreeSet<BlobKey>,
}

/// What a rebuilt store holds.
#[derive(Debug)]
pub(crate) struct Rebuilt {
    pub messages: u64,
    /// Messages that were waiting or being sent, held until the user says what became of them.
    pub held: u64,
    /// Those whose message wasn't built yet, drafts again.
    pub back_to_drafts: u64,
    /// What [`check`] found, for the log: a store lives with these, so a restored one does too.
    pub problems: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum RebuildError {
    #[error("{0}")]
    Damaged(&'static str),
    #[error(transparent)]
    Store(StoreError),
}

impl From<StoreError> for RebuildError {
    fn from(error: StoreError) -> RebuildError {
        match error {
            StoreError::Sqlite(error) => error.into(),
            error => RebuildError::Store(error),
        }
    }
}

/// The disk's errors are the store's; any other comes from what the backup holds.
impl From<rusqlite::Error> for RebuildError {
    fn from(error: rusqlite::Error) -> RebuildError {
        match error.sqlite_error_code() {
            Some(
                ErrorCode::DiskFull
                | ErrorCode::SystemIoFailure
                | ErrorCode::CannotOpen
                | ErrorCode::OutOfMemory
                | ErrorCode::PermissionDenied
                | ErrorCode::ReadOnly
                | ErrorCode::OperationInterrupted,
            ) => RebuildError::Store(error.into()),
            _ => {
                tracing::warn!(%error, "a backup's database can't be used");
                RebuildError::Damaged("its mail can't be read")
            }
        }
    }
}

/// Whether the store at `path` has an account, hidden ones too. One that isn't there hasn't.
pub(crate) fn has_accounts(path: &Path) -> Result<bool, StoreError> {
    if !path.try_exists()? {
        return Ok(false);
    }
    // Not read-only: such a connection leaves the files beside the store that it had to make.
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    conn.busy_timeout(Duration::from_secs(5))?;
    let made = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'accounts')",
        [],
        |row| row.get::<_, bool>(0),
    )?;
    Ok(made
        && conn.query_row("SELECT EXISTS (SELECT 1 FROM accounts)", [], |row| {
            row.get(0)
        })?)
}

/// Makes the new store `to` from a backup's database `from`, whose schema has the version
/// `version`. Blocks; a cancelled one ends with SQLite's "interrupted". The store that opens it
/// first makes the search index.
pub(crate) fn rebuild(
    from: &Path,
    to: &Path,
    version: i64,
    files: &Files,
    cancel: &Cancel,
) -> Result<Rebuilt, RebuildError> {
    let mut conn = copy::create(to, cancel)?;
    schema::migrate_to(&mut conn, version)?;
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    conn.set_limit(Limit::SQLITE_LIMIT_LENGTH, MAX_VALUE)?;
    conn.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA cell_size_check=ON;")?;
    // Immutable: no lock, no journal, no file beside it is looked for.
    let uri = copy::read_only_uri(from) + "&immutable=1";
    conn.execute("ATTACH ?1 AS backup", [uri])?;
    check_source(&conn, version)?;
    let tx = conn.transaction()?;
    copy::copy_rows(&tx, "backup")?;
    tx.commit()?;
    conn.execute_batch("DETACH backup")?;
    let violations = conn
        .prepare("PRAGMA foreign_key_check")?
        .query([])?
        .next()?
        .is_some();
    if violations {
        return Err(RebuildError::Damaged("its mail doesn't fit together"));
    }
    conn.pragma_update(None, "foreign_keys", true)?;
    schema::migrate(&mut conn)?;

    let named = copy::blobs(&conn)?;
    if !named.iter().eq(files.present.union(&files.missing)) {
        return Err(RebuildError::Damaged(
            "its mail and its message files don't agree",
        ));
    }
    let tx = conn.transaction()?;
    let recounted = counted_folders(&tx)?;
    undo_ops(&tx)?;
    let (held, back_to_drafts) = hold_sends(&tx)?;
    settle_drafts(&tx)?;
    for key in &files.missing {
        without_file(&tx, key)?;
    }
    recount(&tx, &recounted)?;
    copy::index_later(&tx)?;
    tx.commit()?;

    let sound: String = conn.query_row("PRAGMA integrity_check(1)", [], |row| row.get(0))?;
    if sound != "ok" {
        return Err(RebuildError::Damaged("its mail doesn't fit together"));
    }
    let messages: i64 = conn.query_row("SELECT count(*) FROM messages", [], |row| row.get(0))?;
    let problems = check::run(&conn)?;
    conn.close().map_err(|(_, error)| error)?;
    Ok(Rebuilt {
        messages: messages as u64,
        held,
        back_to_drafts,
        problems,
    })
}

/// Refuses a database that isn't sound, isn't of the version it should be, or lacks a table or
/// a column. What it has beyond that is never looked at.
fn check_source(conn: &Connection, version: i64) -> Result<(), RebuildError> {
    let found: i64 = conn.query_row("PRAGMA backup.user_version", [], |row| row.get(0))?;
    if found != version {
        return Err(RebuildError::Damaged("its mail is of another version"));
    }
    for table in copy::copied_tables(conn)? {
        // A view or a virtual table by that name would run what it was made with.
        let ordinary: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM backup.sqlite_schema WHERE type = 'table' \
               AND name = ?1 AND sql LIKE 'CREATE TABLE%')",
            [&table],
            |row| row.get(0),
        )?;
        let there: BTreeSet<String> = copy::columns(conn, "backup", &table)?.into_iter().collect();
        let needed = copy::columns(conn, "main", &table)?;
        if !ordinary || !needed.iter().all(|column| there.contains(column)) {
            return Err(RebuildError::Damaged("a part of its mail is missing"));
        }
    }
    let sound: String = conn.query_row("PRAGMA backup.quick_check(1)", [], |row| row.get(0))?;
    if sound != "ok" {
        return Err(RebuildError::Damaged("its mail can't be read"));
    }
    Ok(())
}

/// Drops the changes to mail that the old computer had not passed on, and shows the messages as
/// the server last had them. Weeks later such a change could delete or move mail the user has
/// dealt with since.
fn undo_ops(tx: &Connection) -> rusqlite::Result<()> {
    tx.execute_batch(
        "UPDATE messages SET flags = coalesce(server_flags, flags) & ~256, server_flags = NULL
             WHERE server_flags IS NOT NULL OR flags & 256 <> 0;
         DELETE FROM ops;
         DELETE FROM op_batches;
         DELETE FROM op_refusals;",
    )
}

/// Takes every message out of the queue for the user to decide about, since the old computer
/// may have sent it after the backup was made. Returns how many are uncertain now, and how many
/// are drafts again.
fn hold_sends(tx: &Connection) -> rusqlite::Result<(u64, u64)> {
    let sends: Vec<(DraftId, SendState, bool)> = tx
        .prepare("SELECT draft, state, message_blob IS NOT NULL FROM outbox ORDER BY draft")?
        .query_map([], |row| {
            Ok((DraftId(row.get(0)?), row.get(1)?, row.get(2)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let (mut held, mut back_to_drafts) = (0, 0);
    for (draft, state, built) in sends {
        match (state, built) {
            // Without a mark, the whole Sent folder is searched for the copy before it is added.
            (SendState::Sent, _) => {
                tx.execute(
                    "UPDATE outbox SET copy_state = CASE copy_state WHEN ?3 THEN ?3 ELSE ?2 END, \
                       copy_folder = NULL, \
                       copy_uidvalidity = NULL, copy_mark = NULL, copy_attempts = 0, \
                       copy_not_before = 0 WHERE draft = ?1",
                    params![draft.0, COPY_PENDING, COPY_SERVER],
                )?;
            }
            (SendState::Uncertain, true) => {}
            (SendState::Queued | SendState::Sending, true) => {
                tx.execute(
                    "UPDATE outbox SET state = ?2, building = NULL WHERE draft = ?1",
                    params![draft.0, UNCERTAIN],
                )?;
                compose::mark_restored(tx, draft)?;
                held += 1;
            }
            // There are no bytes to send again. The files it returns are none: nothing was built.
            (SendState::Queued | SendState::Sending | SendState::Uncertain, false) => {
                let _ = leave_outbox(tx, draft, Some(SendFailure::Interrupted), true)?;
                compose::mark_restored(tx, draft)?;
                back_to_drafts += 1;
            }
        }
    }
    Ok((held, back_to_drafts))
}

/// A draft with a copy on the server stays as it is until the user edits it: the old computer
/// may have changed either since. One that never got there is uploaded as usual.
fn settle_drafts(tx: &Connection) -> rusqlite::Result<()> {
    tx.execute_batch(
        "UPDATE drafts SET upload_refused = max(upload_refused, revision), upload_revision = NULL,
                 upload_folder = NULL, upload_uidvalidity = NULL, upload_mark = NULL,
                 upload_attempts = 0, upload_not_before = 0, upload_building = NULL
             WHERE copy_folder IS NOT NULL OR copy_uid IS NOT NULL OR copy_revision > 0;
         DELETE FROM draft_deletions;",
    )
}

/// The messages whose file isn't in the backup. An IMAP account's are fetched again when they
/// are needed, as one the disk cap removed is. A POP3 account's leave the store with the record
/// of their download, so they are fetched again if the server still has them, and not deleted
/// there. A draft keeps an attachment without its file by name, and can't be sent with it.
fn without_file(tx: &Connection, key: &BlobKey) -> rusqlite::Result<()> {
    let key = key.0.as_slice();
    let messages: Vec<(i64, ThreadId, bool)> = tx
        .prepare_cached(
            "SELECT m.id, m.thread_id, a.key IS NULL \
               OR EXISTS(SELECT 1 FROM pop3_accounts WHERE account_id = a.id) \
             FROM messages m JOIN folders f ON f.id = m.folder_id \
               JOIN accounts a ON a.id = f.account_id WHERE m.blob_key = ?1",
        )?
        .query_map([key], |row| {
            Ok((row.get(0)?, ThreadId(row.get(1)?), row.get(2)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    for (message, thread, only_here) in messages {
        if only_here {
            tx.prepare_cached("DELETE FROM pop3_uidls WHERE message = ?1")?
                .execute([message])?;
            tx.prepare_cached("DELETE FROM messages WHERE id = ?1")?
                .execute([message])?;
            recompute_thread(tx, thread)?;
        } else {
            tx.prepare_cached(
                "UPDATE messages SET blob_key = NULL, body_state = ?2 WHERE id = ?1",
            )?
            .execute(params![message, BodyState::Partial.code()])?;
            tx.prepare_cached("DELETE FROM message_parts WHERE message = ?1")?
                .execute([message])?;
        }
    }
    tx.prepare_cached("DELETE FROM bodies WHERE blob_key = ?1")?
        .execute([key])?;
    Ok(())
}

/// The folders whose counts are those of their rows; a new folder without any has the server's.
fn counted_folders(tx: &Connection) -> rusqlite::Result<Vec<i64>> {
    tx.prepare(
        "SELECT id FROM folders WHERE sync_state <> 'new' \
           OR EXISTS(SELECT 1 FROM messages WHERE folder_id = folders.id)",
    )?
    .query_map([], |row| row.get(0))?
    .collect()
}

fn recount(tx: &Connection, folders: &[i64]) -> rusqlite::Result<()> {
    let mut update = tx.prepare(
        "UPDATE folders SET \
           total_count = (SELECT count(*) FROM messages WHERE folder_id = ?1 AND flags & 264 = 0), \
           unread_count = (SELECT count(*) FROM messages WHERE folder_id = ?1 AND flags & 265 = 0) \
         WHERE id = ?1",
    )?;
    for folder in folders {
        update.execute([folder])?;
    }
    Ok(())
}
