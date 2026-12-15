//! The store's rows copied into a database of their own while the store is in use, for a backup
//! (ADR-036): every table but the search index, in one read transaction, so the copy is the
//! store at one moment. The copy has this build's schema, made here, and holds nothing but rows:
//! no free pages with deleted mail, and no index. Opening it as a store builds the index again.

use super::{StoreError, schema};
use crate::cancel::Cancel;
use rusqlite::{Connection, OpenFlags, params};
use sealwax_domain::model::BlobKey;
use std::fmt::Write as _;
use std::fs::OpenOptions;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::time::Duration;

/// SQLite asks whether to stop after this many of its instructions, well under a millisecond.
const CANCEL_STEPS: i32 = 10_000;

/// The tables the copy fills itself or leaves empty: the schema's own, the index's marks, and
/// the deletions another run has to finish.
const NOT_COPIED: [&str; 4] = [
    "schema_migrations",
    "store_version",
    "meta",
    "blob_deletions",
];

/// Every column that names a file in the blob store. `bodies` and `blob_deletions` only describe
/// files: the first lists some of `messages`', the second files no row needs.
const BLOBS: &str = "
SELECT blob_key FROM messages WHERE blob_key IS NOT NULL
UNION SELECT blob_key FROM draft_parts
UNION SELECT blob_key FROM draft_blobs
UNION SELECT message_blob FROM outbox WHERE message_blob IS NOT NULL
UNION SELECT sent_copy_blob FROM outbox WHERE sent_copy_blob IS NOT NULL
ORDER BY 1";

/// What a copy holds.
pub(crate) struct Copied {
    pub messages: u64,
    /// The name and address of each account `accounts.toml` listed.
    pub accounts: Vec<(String, String)>,
    /// The raw messages and attachments its rows refer to, in their keys' order.
    pub blobs: Vec<BlobKey>,
}

/// Copies the store at `from` into the new file `to`. Blocks, and takes about as long as reading
/// the rows does; a cancelled copy ends with SQLite's "interrupted".
pub(crate) fn copy_store(from: &Path, to: &Path, cancel: &Cancel) -> Result<Copied, StoreError> {
    let mut conn = create(to, cancel)?;
    schema::migrate(&mut conn)?;
    conn.execute("ATTACH ?1 AS live", [read_only_uri(from)])?;
    let found: i64 = conn.query_row("PRAGMA live.user_version", [], |row| row.get(0))?;
    if found != schema::VERSION {
        return Err(StoreError::OlderSchema {
            found,
            expected: schema::VERSION,
        });
    }
    let tx = conn.transaction()?;
    copy_rows(&tx, "live")?;
    // The index is empty: the store that opens the copy builds it in the background, and has
    // nothing to catch up on before that.
    index_later(&tx)?;
    tx.commit()?;
    conn.execute_batch("DETACH live")?;
    read(&conn)
}

/// A new, empty, private database at `to` for a copy to be made in. Its statements stop once
/// `cancel` says so.
pub(super) fn create(to: &Path, cancel: &Cancel) -> Result<Connection, StoreError> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(to)?;
    let mut conn = Connection::open_with_flags(
        to,
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.busy_timeout(Duration::from_secs(5))?;
    // Nothing needs the copy after a crash, so it has no journal and is never synced.
    conn.execute_batch(
        "PRAGMA journal_mode=OFF;
         PRAGMA synchronous=OFF;
         PRAGMA foreign_keys=OFF;
         PRAGMA temp_store=MEMORY;
         PRAGMA cache_size=-65536;",
    )?;
    let watched = cancel.clone();
    conn.progress_handler(CANCEL_STEPS, Some(move || watched.is_cancelled()))?;
    Ok(conn)
}

/// Fills the new database's tables with those of the attached database `from`, which has the
/// same schema version. The indexes are made after the rows, which is faster and packs them,
/// and the triggers too, so none runs.
pub(super) fn copy_rows(conn: &Connection, from: &str) -> rusqlite::Result<()> {
    let mut later = Vec::new();
    for kind in ["index", "trigger"] {
        for (name, sql) in names_and_sql(conn, kind)? {
            conn.execute_batch(&format!("DROP {kind} main.{name}"))?;
            later.push(sql);
        }
    }
    for table in copied_tables(conn)? {
        let columns = columns(conn, "main", &table)?.join(", ");
        conn.execute_batch(&format!(
            "INSERT INTO main.{table}({columns}) SELECT {columns} FROM {from}.{table}"
        ))?;
    }
    for sql in &later {
        conn.execute_batch(sql)?;
    }
    Ok(())
}

/// Has the store that opens the database next make its whole search index, in the background.
pub(super) fn index_later(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "INSERT OR REPLACE INTO main.meta(key, value)
             SELECT 'fts_through', max(id) FROM main.messages HAVING count(*) > 0
             UNION ALL SELECT 'fts_rebuild_through', 0 WHERE EXISTS (SELECT 1 FROM main.messages)",
    )
}

/// The tables whose rows a copy takes.
pub(super) fn copied_tables(conn: &Connection) -> rusqlite::Result<Vec<String>> {
    Ok(names_and_sql(conn, "table")?
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| !NOT_COPIED.contains(&name.as_str()) && !name.starts_with("message_fts"))
        .collect())
}

/// The files the store's rows name, in their keys' order.
pub(super) fn blobs(conn: &Connection) -> rusqlite::Result<Vec<BlobKey>> {
    conn.prepare(BLOBS)?
        .query_map([], |row| row.get::<_, [u8; 32]>(0).map(BlobKey))?
        .collect()
}

fn read(conn: &Connection) -> Result<Copied, StoreError> {
    let messages = conn.query_row("SELECT count(*) FROM messages", [], |row| {
        row.get::<_, i64>(0)
    })?;
    let accounts = conn
        .prepare("SELECT name, address FROM accounts WHERE detached = 0 ORDER BY id")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Copied {
        messages: messages as u64,
        accounts,
        blobs: blobs(conn)?,
    })
}

/// The schema's own tables, indexes or triggers: their names and how they are made.
fn names_and_sql(conn: &Connection, kind: &str) -> rusqlite::Result<Vec<(String, String)>> {
    conn.prepare(
        "SELECT name, sql FROM main.sqlite_schema \
         WHERE type = ?1 AND sql IS NOT NULL AND name NOT LIKE 'sqlite!_%' ESCAPE '!' \
         ORDER BY rowid",
    )?
    .query_map([kind], |row| Ok((row.get(0)?, row.get(1)?)))?
    .collect()
}

/// The stored columns of a table of the database `schema`; none when there is no such table.
pub(super) fn columns(
    conn: &Connection,
    schema: &str,
    table: &str,
) -> rusqlite::Result<Vec<String>> {
    conn.prepare("SELECT name FROM pragma_table_xinfo(?1, ?2) WHERE hidden = 0 ORDER BY cid")?
        .query_map(params![table, schema], |row| row.get(0))?
        .collect()
}

/// `path` as a URI that SQLite opens for reading only.
pub(super) fn read_only_uri(path: &Path) -> String {
    let mut uri = String::from("file:");
    for byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(byte) {
            uri.push(char::from(*byte));
        } else {
            let _ = write!(uri, "%{byte:02X}");
        }
    }
    uri + "?mode=ro"
}

#[cfg(test)]
mod tests {
    use super::super::unit_tests::scratch;
    use super::*;

    fn store(path: &Path) -> Connection {
        let conn = schema::open_writer(path).unwrap();
        conn.execute_batch(
            "INSERT INTO accounts(id, name, address, key) VALUES
                 (1, 'Kari', 'kari@example.test', 'work'), (2, 'Ola', 'ola@example.test', 'home');
             UPDATE accounts SET detached = 1 WHERE id = 2;
             INSERT INTO folders(id, account_id, name, name_raw) VALUES (1, 1, 'INBOX', 'INBOX');
             INSERT INTO threads(id, account_id, subject, first_date, last_date, message_count)
                 VALUES (1, 1, 'Hei', 1, 2, 2);
             INSERT INTO messages(id, folder_id, uid, thread_id, date, from_name, from_addr,
                     subject, snippet, flags, has_attachments, body_kind, size, body_state, blob_key)
                 VALUES (3, 1, 1, 1, 1, '', 'a@example.test', 'Hei', '', 0, 0, 0, 9, 1, randomblob(32)),
                        (7, 1, 2, 1, 2, '', 'a@example.test', 'Hei', '', 0, 0, 0, 9, 0, NULL);
             INSERT INTO drafts(id, account_id, message_id, revision, created, saved, from_name,
                     from_addr, to_addrs, cc_addrs, bcc_addrs, subject, html, refs)
                 VALUES (1, 1, 'd', 1, 0, 0, '', '', '', '', '', '', '', '');
             INSERT INTO draft_parts VALUES (1, 0, 'a.txt', 'text/plain', 1, randomblob(32), NULL);
             INSERT INTO draft_blobs VALUES (1, randomblob(32));
             INSERT INTO outbox(draft, account_id, state, revision, queued, not_before,
                     message_blob, sent_copy_blob)
                 VALUES (1, 1, 0, 1, 0, 0, randomblob(32), randomblob(32));
             INSERT INTO blob_deletions VALUES (randomblob(32));
             INSERT INTO message_fts(rowid, subject, body) VALUES (3, 'hemmelig', 'hemmelig');
             INSERT INTO meta VALUES ('fts_through', 3), ('wal_restarts', 5);",
        )
        .unwrap();
        conn
    }

    fn rows(conn: &Connection, sql: &str) -> i64 {
        conn.query_row(sql, [], |row| row.get(0)).unwrap()
    }

    #[test]
    fn a_copy_has_every_row_and_the_same_schema_but_no_index() {
        let dir = scratch();
        // A path with what a URI would take for its own.
        let folder = dir.path().join("a b?c#d%41å");
        std::fs::create_dir(&folder).unwrap();
        let live = store(&folder.join("store.sqlite"));
        let to = dir.path().join("copy.sqlite");
        let copied = copy_store(&folder.join("store.sqlite"), &to, &Cancel::default()).unwrap();
        assert_eq!((copied.messages, copied.blobs.len()), (2, 5));
        assert!(copied.blobs.is_sorted_by(|a, b| a < b));
        assert_eq!(
            copied.accounts,
            [("Kari".to_owned(), "kari@example.test".to_owned())]
        );

        live.execute("ATTACH ?1 AS copy", [to.to_str().unwrap()])
            .unwrap();
        for (table, _) in names_and_sql(&live, "table").unwrap() {
            if NOT_COPIED.contains(&table.as_str()) || table.starts_with("message_fts") {
                continue;
            }
            let differing = format!(
                "SELECT (SELECT count(*) FROM (SELECT * FROM main.{table} EXCEPT SELECT * FROM copy.{table})) \
                      + abs((SELECT count(*) FROM main.{table}) - (SELECT count(*) FROM copy.{table}))"
            );
            assert_eq!(rows(&live, &differing), 0, "{table}");
        }
        let schema = "SELECT count(*) FROM (SELECT type, name, sql FROM main.sqlite_schema \
                      EXCEPT SELECT type, name, sql FROM copy.sqlite_schema)";
        assert_eq!(rows(&live, schema), 0);
        assert_eq!(rows(&live, "SELECT count(*) FROM copy.blob_deletions"), 0);
        assert_eq!(rows(&live, "SELECT count(*) FROM copy.message_fts"), 0);
        for (key, value) in [("fts_through", 7), ("fts_rebuild_through", 0)] {
            let sql = format!("SELECT value FROM copy.meta WHERE key = '{key}'");
            assert_eq!(rows(&live, &sql), value);
        }
        let bytes = std::fs::read(&to).unwrap();
        assert!(!bytes.windows(8).any(|part| part == b"hemmelig"));
    }

    /// A new column that names a blob must be added to [`BLOBS`], or backups would lack its
    /// files.
    #[test]
    fn every_column_that_names_a_blob_is_known() {
        let dir = scratch();
        let conn = store(&dir.path().join("store.sqlite"));
        let mut found = Vec::new();
        for (table, _) in names_and_sql(&conn, "table").unwrap() {
            if table.starts_with("message_fts") {
                continue;
            }
            let columns = conn
                .prepare("SELECT name FROM pragma_table_info(?1) WHERE type = 'BLOB'")
                .unwrap()
                .query_map([&table], |row| row.get::<_, String>(0))
                .unwrap()
                .map(|name| format!("{table}.{}", name.unwrap()))
                .collect::<Vec<_>>();
            found.extend(columns);
        }
        found.sort();
        assert_eq!(
            found,
            [
                "blob_deletions.blob_key",
                "bodies.blob_key",
                "draft_blobs.blob_key",
                "draft_parts.blob_key",
                "messages.blob_key",
                "messages.thread_index",
                "outbox.message_blob",
                "outbox.sent_copy_blob",
            ]
        );
    }

    #[test]
    fn an_empty_store_copies_and_a_cancelled_or_repeated_copy_fails() {
        let dir = scratch();
        let from = dir.path().join("store.sqlite");
        let live = schema::open_writer(&from).unwrap();
        let to = dir.path().join("copy.sqlite");
        let copied = copy_store(&from, &to, &Cancel::default()).unwrap();
        assert_eq!((copied.messages, copied.blobs.len()), (0, 0));
        assert!(copy_store(&from, &to, &Cancel::default()).is_err());

        live.execute_batch(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20000)
             INSERT INTO blob_deletions SELECT randomblob(32) FROM n;
             INSERT INTO accounts(id, name, address, key) VALUES (1, '', '', 'work');
             INSERT INTO drafts(id, account_id, message_id, revision, created, saved, from_name,
                     from_addr, to_addrs, cc_addrs, bcc_addrs, subject, html, refs)
                 VALUES (1, 1, 'd', 1, 0, 0, '', '', '', '', '', '', '', '');
             INSERT INTO draft_blobs SELECT 1, blob_key FROM blob_deletions;",
        )
        .unwrap();
        let cancel = Cancel::default();
        cancel.cancel();
        let error = copy_store(&from, &dir.path().join("other"), &cancel).err();
        assert!(
            matches!(&error, Some(StoreError::Sqlite(error))
                if error.sqlite_error_code() == Some(rusqlite::ErrorCode::OperationInterrupted)),
            "{error:?}"
        );
        drop(live);
    }
}
