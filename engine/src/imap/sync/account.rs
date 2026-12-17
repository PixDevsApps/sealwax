//! The account pass: S1's `sync_account` on M2's folder list. LIST with SPECIAL-USE and STATUS
//! in one round trip, pipelined behind an UNSELECT so no STATUS comes from the connection's own
//! selected mailbox (Dovecot answers that from a stale view, S1); the store's folder list made
//! the server's, so folders gone from it leave with their messages; then a folder pass for
//! every folder the policy syncs whose STATUS differs from the store, and for a folder that
//! keeps only its newest mail, the server's counts below its floor from that STATUS (ML-043).

use super::folder::sync_folder;
use super::{FolderLocks, SyncOptions, SyncReport, load_state};
use crate::imap::connection::Connection;
use crate::imap::error::{ImapError, SyncError};
use crate::imap::first_sync::Progress;
use crate::imap::folders::{self, FolderStatus, ListedFolder};
use crate::imap::raw::quote;
use sealwax_domain::model::{AccountId, FolderId};
use sealwax_domain::sync::{Facts, Plan, plan};
use sealwax_infrastructure::store::{FolderSync, Store, SyncState};
use std::collections::HashMap;
use std::time::Instant;

/// One account pass. `progress` follows the batches of first syncs. A folder that vanished
/// between LIST and its pass (the server's NO) is skipped; the next pass removes it. So is one
/// whose pass fails with the connection whole; a connection that broke ends the pass, and the
/// folder it keeps breaking in sits out some of the next ones ([`super::Failing`]).
pub async fn sync_account(
    conn: &mut Connection,
    store: &Store,
    account: AccountId,
    options: &SyncOptions,
    locks: &FolderLocks,
    mut progress: impl FnMut(FolderId, Progress),
) -> Result<SyncReport, SyncError> {
    let started = Instant::now();
    let listed = folders::list(conn).await?;
    if listed.is_empty() {
        return Err(ImapError::Protocol("an empty folder list").into());
    }
    let specs = listed
        .iter()
        .map(|folder| folders::spec(account, folder))
        .collect();
    let replaced = store.replace_folders(account, specs).recv().await?;
    options.failing.retain(&replaced.ids);
    let mut report = SyncReport::default();
    report.stats.folders_removed = replaced.removed_folders;
    report.orphaned_blobs = replaced.orphaned_blobs;
    let states: HashMap<FolderId, FolderSync> = store
        .account_folders(account)
        .recv()
        .await?
        .into_iter()
        .map(|state| (state.folder, state))
        .collect();
    for (id, folder) in replaced.ids.iter().copied().zip(&listed) {
        let Some(state) = states.get(&id) else {
            continue;
        };
        let mut passed = false;
        if wanted(id, folder, state, options) {
            if folder
                .status
                .is_some_and(|status| unchanged(state, &status, options))
            {
                report.stats.status_skips += 1;
                options.failing.passed(id);
            } else if !options.failing.due(id) {
                report.stats.skipped_failing += 1;
            } else {
                match sync_folder(conn, store, id, options, locks, |p| progress(id, p)).await {
                    Ok(done) => {
                        report.add(done);
                        passed = true;
                    }
                    Err(SyncError::Imap(ImapError::No(_))) => report.stats.skipped_missing += 1,
                    Err(SyncError::Imap(error)) if !error.is_connection() => {
                        tracing::warn!(folder = %id, %error, "a folder's pass failed");
                        report.stats.skipped_failing += 1;
                    }
                    Err(error @ SyncError::Parse) => {
                        tracing::warn!(folder = %id, %error, "a folder's pass failed");
                        report.stats.skipped_failing += 1;
                    }
                    Err(error) => return Err(error),
                }
            }
        }
        // Whether or not it synced, a windowed folder's counts follow the server's.
        let windowed = state.state == SyncState::Ready && !state.complete();
        if let Some(mut status) = folder.status.and_then(|status| status.server())
            && (passed || windowed)
        {
            let left_out = options
                .unreadable
                .left_out(id, state.floor.unwrap_or(1).max(1));
            status.counts.total = status.counts.total.saturating_sub(left_out);
            // More messages than the store knows of are for the folder's pass to find, or for its
            // next opening: counted as older mail they would never be asked for. Only new ones,
            // in a folder that doesn't sync by itself, show in its count until then.
            let now = load_state(store, id).await?;
            let more = status.counts.total > now.messages.saturating_add(now.below)
                && (syncs(folder, state) || status.uidnext == now.uidnext);
            if !more && store.count_below(id, status).recv().await?.value {
                report.stats.below_counts += 1;
            }
        }
    }
    tracing::debug!(
        %account,
        folders = listed.len(),
        passes = report.stats.passes,
        status_skips = report.stats.status_skips,
        below_counts = report.stats.below_counts,
        removed_folders = report.stats.folders_removed,
        ms = started.elapsed().as_secs_f64() * 1000.0,
        "account pass done"
    );
    Ok(report)
}

/// The policy syncs the folder, on this connection or another.
fn syncs(folder: &ListedFolder, state: &FolderSync) -> bool {
    let facts = Facts {
        role: folder.role,
        attributes: &folder.attributes,
        selectable: folder.selectable,
        synced_before: state.uidvalidity.is_some(),
    };
    plan(facts) == Plan::Sync
}

/// The policy syncs the folder here, not on another connection (unless STATUS is the backstop).
fn wanted(id: FolderId, folder: &ListedFolder, state: &FolderSync, options: &SyncOptions) -> bool {
    syncs(folder, state)
        // A name no command can hold: its messages can't be asked for.
        && quote(&folder.name_raw).is_ok()
        && options
            .elsewhere
            .filter(|elsewhere| elsewhere.folder == id)
            .is_none_or(|elsewhere| elsewhere.backstop && folder.status.is_some())
}

/// STATUS shows nothing the store doesn't hold, besides the messages left out
/// ([`super::Unreadable`]), none of which is to be asked for now. Without HIGHESTMODSEQ a flag
/// change can't show, so such a folder always gets its pass.
fn unchanged(state: &FolderSync, status: &FolderStatus, options: &SyncOptions) -> bool {
    let floor = state.floor.unwrap_or(1).max(1);
    state.state == SyncState::Ready
        && !state.unsubscribe_backfill
        && !options.unreadable.due(state.folder, floor)
        && status.uidvalidity.is_some()
        && status.uidvalidity == state.uidvalidity
        && status.uidnext == Some(state.uidnext)
        && status.highestmodseq == Some(state.highestmodseq)
        && status.messages
            == Some(
                state
                    .messages
                    .saturating_add(state.below)
                    .saturating_add(options.unreadable.left_out(state.folder, floor)),
            )
}
