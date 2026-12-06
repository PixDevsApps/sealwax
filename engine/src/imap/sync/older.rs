//! Older mail (ML-043): the next messages below a folder's floor, found with a UID SEARCH under
//! the floor that widens until it has enough, fetched in one FETCH and stored with the lower
//! floor in one transaction. Load Older Mail… (issue #59, ADR-035) repeats it down to a bottom
//! UID, the lowest that arrived since a day ([`older_target`]), or the folder's first.

use super::folder::pass;
use super::view;
use super::{FolderLocks, SyncOptions, SyncReport, count, load_state};
use crate::imap::connection::Connection;
use crate::imap::error::SyncError;
use crate::imap::raw;
use sealwax_domain::model::FolderId;
use sealwax_domain::sync::OlderTo;
use sealwax_infrastructure::store::{FolderChanges, Store, SyncState};
use std::collections::HashSet;

/// What [`load_older`] did (`Event::OlderLoaded`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Older {
    /// Older messages stored.
    pub fetched: u32,
    /// Nothing older is left on the server.
    pub complete: bool,
    /// Nothing is left between the bottom asked for and the floor.
    pub reached: bool,
    /// The folder needed a pass first (its first sync wasn't done, or its UIDVALIDITY changed):
    /// a bottom found before may no longer hold.
    pub passed: bool,
    pub report: SyncReport,
}

/// How far a Load Older Mail… goes in a folder ([`older_target`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    /// The lowest UID to fetch: everything from it up to the floor comes in.
    pub bottom: u32,
    /// About how many headers that is: the server's count of those it matched.
    pub total: u32,
}

/// Where Load Older Mail… stops in `folder`: the lowest UID below its floor that arrived since
/// the day `to` names (the server compares dates, in its time zone), or the folder's first for
/// the whole folder. A folder whose first sync isn't done gets its pass first. `total` 0: nothing
/// to fetch.
pub async fn older_target(
    conn: &mut Connection,
    store: &Store,
    folder: FolderId,
    to: OlderTo,
    options: &SyncOptions,
    locks: &FolderLocks,
) -> Result<Target, SyncError> {
    let _held = locks.lock(folder).await;
    let mut state = load_state(store, folder).await?;
    if !state.selectable {
        return Err(SyncError::NotSelectable);
    }
    let mut view = view::examine(conn, &state.name_raw).await?;
    view.unreadable = options.unreadable.clone();
    if state.state != SyncState::Ready || state.uidvalidity != Some(view.uidvalidity) {
        let mut report = SyncReport::default();
        pass(conn, store, folder, options, &mut |_| {}, &mut report).await?;
        state = load_state(store, folder).await?;
        view = view::examine(conn, &state.name_raw).await?;
        view.unreadable = options.unreadable.clone();
    }
    let floor = state.floor.unwrap_or(1);
    if floor <= 1 {
        return Ok(Target {
            bottom: 1,
            total: 0,
        });
    }
    let criteria = match to {
        OlderTo::All => format!("UID 1:{}", floor - 1),
        OlderTo::Since(since) => format!("UID 1:{} SINCE {}", floor - 1, view::imap_date(since)),
    };
    let mut found = view::uid_search(conn, &criteria, &mut view).await?;
    found.retain(|&uid| uid >= 1 && uid < floor);
    Ok(match found.iter().min() {
        Some(&bottom) => Target {
            bottom,
            total: count(found.len()),
        },
        None => Target {
            bottom: floor,
            total: 0,
        },
    })
}

/// Fetches the newest `options.older` messages below the folder's floor and lowers the floor,
/// holding the folder's lock. A folder whose first sync isn't done, or whose UIDVALIDITY
/// changed, gets a pass instead, which reports what its first sync stored.
pub async fn load_older(
    conn: &mut Connection,
    store: &Store,
    folder: FolderId,
    options: &SyncOptions,
    locks: &FolderLocks,
) -> Result<Older, SyncError> {
    load_older_to(conn, store, folder, options, locks, options.older, 1).await
}

/// [`load_older`], `want` messages at most and none below `bottom`.
pub async fn load_older_to(
    conn: &mut Connection,
    store: &Store,
    folder: FolderId,
    options: &SyncOptions,
    locks: &FolderLocks,
    want: u32,
    bottom: u32,
) -> Result<Older, SyncError> {
    let bottom = bottom.max(1);
    let _held = locks.lock(folder).await;
    let mut report = SyncReport::default();
    let state = load_state(store, folder).await?;
    if !state.selectable {
        return Err(SyncError::NotSelectable);
    }
    if state.state != SyncState::Ready {
        pass(conn, store, folder, options, &mut |_| {}, &mut report).await?;
        let complete = load_state(store, folder).await?.complete();
        return Ok(Older {
            fetched: report.stats.stored,
            complete,
            reached: complete,
            passed: true,
            report,
        });
    }
    let floor = state.floor.unwrap_or(1);
    if floor <= bottom {
        return Ok(Older {
            fetched: 0,
            complete: floor <= 1,
            reached: true,
            passed: false,
            report,
        });
    }
    let mut view = view::examine(conn, &state.name_raw).await?;
    view.unreadable = options.unreadable.clone();
    if state.uidvalidity != Some(view.uidvalidity) {
        pass(conn, store, folder, options, &mut |_| {}, &mut report).await?;
        let complete = load_state(store, folder).await?.complete();
        return Ok(Older {
            fetched: 0,
            complete,
            reached: complete,
            passed: true,
            report,
        });
    }
    report.stats.older_loads += 1;
    let want = want.max(1) as usize;
    let mut span = (want as u32).saturating_mul(4).max(1_000);
    let (found, lowest) = loop {
        let lowest = floor.saturating_sub(span).max(bottom);
        let mut found =
            view::uid_search(conn, &format!("UID {lowest}:{}", floor - 1), &mut view).await?;
        found.retain(|&uid| uid >= lowest && uid < floor);
        if found.len() >= want || lowest == bottom {
            break (found, lowest);
        }
        span = span.saturating_mul(8);
    };
    let take = &found[found.len().saturating_sub(want)..];
    let reached = lowest == bottom && found.len() <= want;
    let complete = lowest == 1 && found.len() <= want;
    let mut changes = FolderChanges {
        floor: Some(if complete {
            1
        } else {
            take.first().copied().unwrap_or(floor)
        }),
        below: Some(if complete {
            0
        } else if lowest == 1 {
            count(found.len() - take.len())
        } else {
            state.below.saturating_sub(count(take.len()))
        }),
        ..FolderChanges::default()
    };
    if !take.is_empty() {
        let wanted: HashSet<u32> = take.iter().copied().collect();
        let set = raw::uid_set(take);
        changes.new =
            view::fetch_rows(conn, folder, &set, |uid| wanted.contains(&uid), &mut view).await?;
    }
    let synced = store.sync_changes(folder, changes).recv().await?;
    report.stats.stored += synced.inserted;
    report.orphaned_blobs.extend(synced.orphaned_blobs);
    tracing::debug!(%folder, fetched = synced.inserted, complete, "older mail loaded");
    Ok(Older {
        fetched: synced.inserted,
        complete,
        reached,
        passed: false,
        report,
    })
}
