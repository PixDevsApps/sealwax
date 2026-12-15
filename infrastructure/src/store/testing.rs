//! What the store's suites (`tests/store/`) check beyond the public API (`test-support` only):
//! the schema's steps, to build stores of older versions, and the codes and rules the suites
//! compare with what SQLite holds.

use super::api::{BodyState, ViewFilter};
use super::restore::{self, Files};
use super::{StoreError, copy, schema, views, writer};
use crate::cancel::Cancel;
use rusqlite::Connection;
use sealwax_domain::model::BlobKey;
use sealwax_domain::search::Date;
use std::collections::BTreeSet;
use std::path::Path;

/// Schema version 1, as the first store held it.
pub const V1: &str = schema::V1;
/// Every schema step in order: `MIGRATIONS[n]` makes version `n + 1`.
pub const MIGRATIONS: &[&str] = schema::MIGRATIONS;
/// Takes the current schema back to version 14.
pub const UNDO_V15: &str = schema::UNDO_V15;
/// Takes the current schema back to version 13.
pub const UNDO_V14: &str = schema::UNDO_V14;
/// Takes the current schema back to version 12.
pub const UNDO_V13: &str = schema::UNDO_V13;
/// The prefix of a conversation key made from a `Thread-Index` header.
pub const THREAD_INDEX_ALIAS: &str = writer::THREAD_INDEX_ALIAS;

/// The column value the store keeps for `state`.
pub fn body_state_code(state: BodyState) -> i64 {
    state.code()
}

/// Whether a row with these values passes `filter`, as the views' SQL decides.
pub fn passes(filter: ViewFilter, flags: u32, has_attachments: bool) -> bool {
    views::passes(filter, flags, has_attachments)
}

/// Unix seconds at the start of `date` in the local time zone, as search's dates mean it.
pub fn local_midnight(date: Date) -> i64 {
    views::local_midnight(date)
}

/// Copies the store at `from` into the new file `to`, as a backup does.
pub fn copy_for_backup(from: &Path, to: &Path) -> Result<(), StoreError> {
    copy::copy_store(from, to, &Cancel::default()).map(drop)
}

/// What [`rebuild_backup`] held for the user, and put back among the drafts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Restored {
    pub messages: u64,
    pub held: u64,
    pub back_to_drafts: u64,
}

/// Makes the store `to` from a backup's database `from` of the schema `version`, as a restore
/// does, with every message file there but `missing`. The error is its text.
pub fn rebuild_backup(
    from: &Path,
    to: &Path,
    version: i64,
    missing: &[BlobKey],
) -> Result<Restored, String> {
    let missing: BTreeSet<BlobKey> = missing.iter().copied().collect();
    let named = Connection::open(from)
        .and_then(|conn| copy::blobs(&conn))
        .unwrap_or_default();
    let files = Files {
        present: named
            .into_iter()
            .filter(|key| !missing.contains(key))
            .collect(),
        missing,
    };
    let rebuilt = restore::rebuild(from, to, version, &files, &Cancel::default())
        .map_err(|error| error.to_string())?;
    if !rebuilt.problems.is_empty() {
        return Err(rebuilt.problems.join("; "));
    }
    Ok(Restored {
        messages: rebuilt.messages,
        held: rebuilt.held,
        back_to_drafts: rebuilt.back_to_drafts,
    })
}
