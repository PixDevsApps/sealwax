//! State-driven re-sync (ML-041) and the first-sync window (ML-043), ported from S1's sync model
//! onto M2's connection, first sync and store. Every pass starts from the server's state
//! (EXAMINE, or the account's STATUS) and the stored sync state; server notices only decide
//! when a pass runs, never what it concludes (ADR-006).
//!
//! - The folder pass ([`sync_folder`]): EXAMINE; a UIDVALIDITY change resets the folder; an
//!   unfinished first sync continues; then new UIDs, flag changes (CHANGEDSINCE with VANISHED,
//!   CHANGEDSINCE, or a full flag scan), and a count check against EXISTS with a UID diff as
//!   the fallback. Every step commits on its own, so a cut pass loses nothing.
//! - The account pass ([`sync_account`]): LIST with STATUS in one round trip, folders gone from
//!   the server removed, then a folder pass for each folder the policy syncs whose STATUS
//!   changed; a windowed folder's counts below its floor follow its STATUS.
//! - Older mail ([`load_older`]): the next batch below a folder's floor.
//!
//! Passes over one folder are serialized by [`FolderLocks`], so two connections of an account
//! (the IDLE connection and the polling one, phase B) can share its folders.
//!
//! New mail ([`Arrived`], ML-083): the rows a folder pass stores at or above the UIDNEXT the
//! store held when it began, step by step as they commit, into the report and to
//! [`SyncOptions::arrivals`]. A pass that runs a first sync (a UIDVALIDITY reset's included)
//! reports none, and neither does older mail; a row the store holds already (one the op runner
//! re-homed after a move) is never inserted again.
//!
//! A header FETCH whose reply async-imap can't read (issue #20) breaks the connection; the
//! account's [`Unreadable`] remembers the folder, so the passes after it ask for less until the
//! one message that can't be read at all is left out. One the server answers NO for costs less:
//! the rows that came are kept, the rest asked for in smaller sets, and the messages still
//! refused on their own left out for [`REFUSED_FOR`].
//!
//! A folder whose passes keep failing is remembered in [`Failing`]: the account pass goes on
//! with the next folder, tries one that breaks the connection ever more rarely, and the account
//! says that something is wrong.

mod account;
mod backfill;
mod folder;
mod older;
pub(crate) mod view;

pub use account::sync_account;
pub use folder::sync_folder;
pub use older::{Older, Target, load_older, load_older_to, older_target};

use super::error::SyncError;
use super::raw::quote;
use sealwax_domain::model::{BlobKey, FolderId, MessageId};
use sealwax_domain::sync::{OLDER_BATCH, Window};
use sealwax_infrastructure::store::{FolderSync, Store, StoreError};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How passes run.
#[derive(Clone, Debug)]
pub struct SyncOptions {
    /// How far back a first sync reaches.
    pub window: Window,
    /// Older messages per [`load_older`].
    pub older: u32,
    /// A folder another connection keeps current (INBOX on the IDLE connection).
    pub elsewhere: Option<Elsewhere>,
    /// The time the window and the body prefetch count back from (Unix seconds); the clock
    /// when `None`.
    pub now: Option<i64>,
    /// Where each step's new mail goes the moment it is committed, besides the report.
    pub arrivals: Option<async_channel::Sender<Arrived>>,
    /// The account's header FETCHes that couldn't be read, kept across its reconnects.
    pub unreadable: Unreadable,
    /// The account's folders whose passes keep failing, kept across its reconnects.
    pub failing: Failing,
}

impl Default for SyncOptions {
    fn default() -> Self {
        SyncOptions {
            window: Window::DEFAULT,
            older: OLDER_BATCH,
            elsewhere: None,
            now: None,
            arrivals: None,
            unreadable: Unreadable::default(),
            failing: Failing::default(),
        }
    }
}

/// Mail that arrived in a folder after its first sync: rows one step stored above the UIDNEXT
/// the store held when the pass began, in the step's order (ML-083).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrived {
    pub folder: FolderId,
    pub messages: Vec<MessageId>,
}

impl SyncOptions {
    /// Where the first-sync window starts.
    pub(crate) fn since(&self) -> i64 {
        self.window.since(self.clock())
    }

    /// `now`, or the clock.
    pub(crate) fn clock(&self) -> i64 {
        self.now.unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_secs() as i64)
        })
    }
}

/// A folder the account pass leaves to another connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Elsewhere {
    pub folder: FolderId,
    /// Still compare its STATUS in the account pass and sync it when STATUS shows a change: the
    /// backstop for notices a server never sends (S1: Stalwart misses changes made just before
    /// IDLE).
    pub backstop: bool,
}

/// What passes did: counters only, no names, subjects or addresses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Folder passes (one EXAMINE each).
    pub passes: u32,
    /// Passes that found nothing changed in one round trip.
    pub fast_path: u32,
    /// Folders the account pass skipped because STATUS matched the store.
    pub status_skips: u32,
    /// Folders whose UIDVALIDITY changed.
    pub resets: u32,
    pub first_sync_batches: u32,
    /// Messages stored: first sync, new mail, UID diffs and older mail.
    pub stored: u32,
    pub new_mail_fetches: u32,
    pub changedsince_fetches: u32,
    pub full_flag_scans: u32,
    /// Stored messages whose flags or keywords changed.
    pub flag_changes: u32,
    /// Stored messages a VANISHED named.
    pub vanished: u32,
    /// Stored messages removed (VANISHED, flag scans and UID diffs).
    pub removed: u32,
    pub count_mismatches: u32,
    pub uid_diffs: u32,
    /// Folders gone from the server, removed from the store.
    pub folders_removed: u32,
    /// Folders the server answered NO for: most vanished between LIST and EXAMINE.
    pub skipped_missing: u32,
    /// Other folders the account pass couldn't sync, or left for a later pass ([`Failing`]).
    pub skipped_failing: u32,
    pub older_loads: u32,
    /// Windowed folders whose server counts below the floor changed with STATUS.
    pub below_counts: u32,
}

impl Stats {
    pub fn add(&mut self, other: &Stats) {
        self.passes += other.passes;
        self.fast_path += other.fast_path;
        self.status_skips += other.status_skips;
        self.resets += other.resets;
        self.first_sync_batches += other.first_sync_batches;
        self.stored += other.stored;
        self.new_mail_fetches += other.new_mail_fetches;
        self.changedsince_fetches += other.changedsince_fetches;
        self.full_flag_scans += other.full_flag_scans;
        self.flag_changes += other.flag_changes;
        self.vanished += other.vanished;
        self.removed += other.removed;
        self.count_mismatches += other.count_mismatches;
        self.uid_diffs += other.uid_diffs;
        self.folders_removed += other.folders_removed;
        self.skipped_missing += other.skipped_missing;
        self.skipped_failing += other.skipped_failing;
        self.older_loads += other.older_loads;
        self.below_counts += other.below_counts;
    }
}

/// What a pass did, and what it leaves for the caller.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SyncReport {
    pub stats: Stats,
    /// Raw messages no row refers to any more (folders removed, UIDVALIDITY resets,
    /// expunges); the caller deletes them from the blob store.
    pub orphaned_blobs: Vec<BlobKey>,
    /// New mail, one entry per committed step that stored some.
    pub arrived: Vec<Arrived>,
}

impl SyncReport {
    pub fn add(&mut self, other: SyncReport) {
        self.stats.add(&other.stats);
        self.orphaned_blobs.extend(other.orphaned_blobs);
        self.arrived.extend(other.arrived);
    }
}

/// One async lock per folder, shared by an account's connections, so passes over a folder never
/// overlap (S1's per-mailbox lock). Clones share the locks.
#[derive(Clone, Debug, Default)]
pub struct FolderLocks(Arc<Mutex<HashMap<FolderId, Arc<tokio::sync::Mutex<()>>>>>);

impl FolderLocks {
    /// Waits until no other pass holds `folder`.
    pub(crate) async fn lock(&self, folder: FolderId) -> tokio::sync::OwnedMutexGuard<()> {
        let lock = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(folder)
            .or_default()
            .clone();
        lock.lock_owned().await
    }
}

/// How a folder's header FETCHes ask, after replies async-imap couldn't read (issue #20).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Careful {
    /// Everything [`super::fetch::items`] names.
    #[default]
    Full,
    /// The same without BODYSTRUCTURE, the most involved part of the grammar.
    Lean,
    /// Lean, one message per FETCH, so the one that can't be read is found and left out.
    Single,
}

/// How long a message the server refused on its own is left out before it is asked for again:
/// the refusal may have been a passing one.
const REFUSED_FOR: Duration = Duration::from_secs(60 * 60);

/// How many FETCHes in a row may bring nothing but refusals before the messages refused are left
/// out. A server that refuses the whole folder for a moment doesn't get that far.
const REFUSALS: u32 = 3;

#[derive(Debug, Default)]
struct Folder {
    careful: Careful,
    /// The messages left out, and when those the server refused are asked for again.
    skipped: BTreeMap<u32, Option<Instant>>,
    /// FETCHes in a row that brought nothing but refusals.
    refusals: u32,
}

/// An account's folders whose header FETCH broke the connection with a reply async-imap
/// couldn't parse, kept by the account across reconnects so the next pass asks for less: each
/// failure goes one step down from `Careful::Full`, a FETCH that gets through goes back to
/// it, and a message that fails on its own is left out until Sealwax starts again. Messages the
/// server answers NO for are left out here too, for a while. Nothing of the reply is kept.
/// Clones share it.
#[derive(Clone, Debug, Default)]
pub struct Unreadable(Arc<Mutex<HashMap<FolderId, Folder>>>);

impl Unreadable {
    fn with<R>(&self, folder: FolderId, f: impl FnOnce(&mut Folder) -> R) -> R {
        let mut folders = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = folders.entry(folder).or_default();
        let out = f(entry);
        if entry.careful == Careful::Full && entry.skipped.is_empty() && entry.refusals == 0 {
            folders.remove(&folder);
        }
        out
    }

    pub(crate) fn careful(&self, folder: FolderId) -> Careful {
        self.with(folder, |entry| entry.careful)
    }

    /// The messages left out of `folder` now, ascending.
    pub fn skipped(&self, folder: FolderId) -> Vec<u32> {
        let now = Instant::now();
        self.with(folder, |entry| {
            entry
                .skipped
                .iter()
                .filter(|(_, until)| until.is_none_or(|until| until > now))
                .map(|(uid, _)| *uid)
                .collect()
        })
    }

    /// How many messages at or above `floor` are left out of `folder` now: the server counts them
    /// and the store doesn't. Those below it are among the messages the window leaves there.
    pub(crate) fn left_out(&self, folder: FolderId, floor: u32) -> u32 {
        let skipped = self.skipped(folder);
        count(skipped.len() - skipped.partition_point(|&uid| uid < floor))
    }

    /// Whether a message at or above `floor` has been left out for its time and is to be asked
    /// for: no count of the folder's shows it for sure, since an older message may have gone
    /// meanwhile, so the next pass compares the UIDs.
    pub(crate) fn due(&self, folder: FolderId, floor: u32) -> bool {
        let now = Instant::now();
        self.with(folder, |entry| {
            let mut above = entry.skipped.range(floor..);
            above.any(|(_, until)| until.is_some_and(|until| until <= now))
        })
    }

    /// The messages of `folder` that were due at or above `floor` have been asked for: one the
    /// server refused again is left out anew, the others came.
    fn asked(&self, folder: FolderId, floor: u32) {
        let now = Instant::now();
        self.with(folder, |entry| {
            entry
                .skipped
                .retain(|&uid, until| uid < floor || until.is_none_or(|until| until > now));
        });
    }

    /// Every message left out for a while is due now (for tests).
    #[doc(hidden)]
    pub fn all_due(&self) {
        let now = Instant::now();
        let mut folders = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for until in folders
            .values_mut()
            .flat_map(|entry| entry.skipped.values_mut())
        {
            *until = until.map(|_| now);
        }
    }

    /// Forgets `folder`: its UIDs mean other messages now.
    pub(crate) fn forget(&self, folder: FolderId) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&folder);
    }

    /// How careful `folder` is and how much of it is left out: a pass that fails but changes
    /// this got further than the one before.
    pub(crate) fn step(&self, folder: FolderId) -> (Careful, usize) {
        self.with(folder, |entry| (entry.careful, entry.skipped.len()))
    }

    /// A FETCH in `folder` couldn't be read: the next one asks for less.
    pub(crate) fn failed(&self, folder: FolderId) -> Careful {
        self.with(folder, |entry| {
            entry.careful = match entry.careful {
                Careful::Full => Careful::Lean,
                Careful::Lean | Careful::Single => Careful::Single,
            };
            entry.careful
        })
    }

    /// `uid` couldn't be read on its own: it is left out.
    pub(crate) fn skip(&self, folder: FolderId, uid: u32) {
        self.with(folder, |entry| entry.skipped.insert(uid, None));
    }

    /// The server answered NO for each of `uids` on its own. They are left out for `wait` when
    /// the folder is served otherwise: other messages came (`served`), they were refused before,
    /// or nothing but refusals came [`REFUSALS`] times in a row. False: they aren't left out yet.
    pub(crate) fn refused(
        &self,
        folder: FolderId,
        uids: &[u32],
        served: bool,
        wait: Duration,
    ) -> bool {
        self.with(folder, |entry| {
            let known = uids.iter().all(|uid| entry.skipped.contains_key(uid));
            if !served && !known && entry.refusals + 1 < REFUSALS {
                entry.refusals += 1;
                return false;
            }
            entry.careful = Careful::Full;
            entry.refusals = 0;
            let until = Some(Instant::now() + wait);
            entry.skipped.extend(uids.iter().map(|uid| (*uid, until)));
            true
        })
    }

    /// A header FETCH in `folder` got through: the next one asks for everything again.
    pub(crate) fn passed(&self, folder: FolderId) {
        self.with(folder, |entry| {
            entry.careful = Careful::Full;
            entry.refusals = 0;
        });
    }

    /// Forgets the left-out messages of `folder` the server no longer holds.
    pub(crate) fn retain(&self, folder: FolderId, on_server: impl Fn(u32) -> bool) {
        self.with(folder, |entry| {
            entry.skipped.retain(|&uid, _| on_server(uid));
        });
    }
}

/// Passes in a row a folder may fail before the account's status says so.
const LASTING: u32 = 3;

/// The most account passes a folder that keeps breaking the connection sits out: new mail may
/// still come in before it breaks.
const LONGEST_WAIT: u32 = 4;

#[derive(Clone, Copy, Debug, Default)]
struct Failed {
    /// Passes in a row that failed without getting any further.
    passes: u32,
    /// Account passes left to sit out.
    wait: u32,
}

/// An account's folders whose passes fail one after another, kept by the account across
/// reconnects. One that breaks the connection twice in a row sits out account passes, twice as
/// many each time, so the folders after it get theirs. Clones share it.
#[derive(Clone, Debug, Default)]
pub struct Failing(Arc<Mutex<HashMap<FolderId, Failed>>>);

impl Failing {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<FolderId, Failed>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Some folder has failed so often that it isn't passing by itself.
    pub fn lasting(&self) -> bool {
        self.lock().values().any(|failed| failed.passes >= LASTING)
    }

    /// `folder` sits out account passes: only the user's own opening of it tries it sooner.
    pub fn waiting(&self, folder: FolderId) -> bool {
        self.lock()
            .get(&folder)
            .is_some_and(|failed| failed.wait > 0)
    }

    /// Every folder is tried again at the next account pass.
    pub fn try_again(&self) {
        for failed in self.lock().values_mut() {
            failed.wait = 0;
        }
    }

    /// Whether the account pass tries `folder` now; one it doesn't has one pass less to wait.
    fn due(&self, folder: FolderId) -> bool {
        match self.lock().get_mut(&folder) {
            Some(failed) if failed.wait > 0 => {
                failed.wait -= 1;
                false
            }
            _ => true,
        }
    }

    fn passed(&self, folder: FolderId) {
        self.lock().remove(&folder);
    }

    fn failed(&self, folder: FolderId, broke: bool) {
        let mut folders = self.lock();
        let failed = folders.entry(folder).or_default();
        failed.passes = failed.passes.saturating_add(1);
        if broke && failed.passes >= 2 {
            failed.wait = (1 << (failed.passes - 2).min(8)).min(LONGEST_WAIT);
        }
        if failed.passes == LASTING {
            tracing::warn!(%folder, broke, "a folder keeps failing to sync");
        }
    }

    /// Forgets the folders the server no longer lists.
    fn retain(&self, listed: &[FolderId]) {
        self.lock().retain(|folder, _| listed.contains(folder));
    }
}

pub(crate) async fn load_state(store: &Store, folder: FolderId) -> Result<FolderSync, SyncError> {
    let mut state = store
        .folder_sync(folder)
        .recv()
        .await?
        .ok_or(StoreError::UnknownFolder(folder))?;
    // A folder whose name no command can hold (one with a line break) can't be opened.
    state.selectable &= quote(&state.name_raw).is_ok();
    Ok(state)
}

pub(crate) fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOLDER: FolderId = FolderId(1);

    #[test]
    fn a_refused_message_is_left_out_for_a_while() {
        let unreadable = Unreadable::default();
        assert!(unreadable.refused(FOLDER, &[7], true, REFUSED_FOR));
        assert_eq!(unreadable.skipped(FOLDER), [7]);
        assert!(unreadable.refused(FOLDER, &[7], false, Duration::ZERO));
        assert!(unreadable.skipped(FOLDER).is_empty(), "asked for again");
        assert!(
            unreadable.refused(FOLDER, &[7], false, REFUSED_FOR),
            "known, so left out again at once"
        );
        unreadable.skip(FOLDER, 9);
        assert_eq!(unreadable.skipped(FOLDER), [7, 9]);
        unreadable.retain(FOLDER, |uid| uid == 9);
        assert_eq!(unreadable.skipped(FOLDER), [9]);
    }

    #[test]
    fn a_folder_that_only_refuses_leaves_nothing_out_at_first() {
        let unreadable = Unreadable::default();
        assert!(!unreadable.refused(FOLDER, &[7], false, REFUSED_FOR));
        assert!(!unreadable.refused(FOLDER, &[7], false, REFUSED_FOR));
        unreadable.passed(FOLDER);
        assert!(!unreadable.refused(FOLDER, &[7], false, REFUSED_FOR));
        assert!(!unreadable.refused(FOLDER, &[7], false, REFUSED_FOR));
        assert!(unreadable.skipped(FOLDER).is_empty());
        assert!(unreadable.refused(FOLDER, &[7], false, REFUSED_FOR));
        assert_eq!(unreadable.skipped(FOLDER), [7]);
    }

    #[test]
    fn a_folder_that_breaks_the_connection_sits_out_more_and_more_passes() {
        let failing = Failing::default();
        let mut sat_out = Vec::new();
        for _ in 0..8 {
            let mut passes = 0;
            while !failing.due(FOLDER) {
                passes += 1;
            }
            sat_out.push(passes);
            failing.failed(FOLDER, true);
        }
        assert_eq!(sat_out, [0, 0, 1, 2, 4, 4, 4, 4]);
        assert!(failing.lasting() && failing.waiting(FOLDER));
        failing.try_again();
        assert!(failing.due(FOLDER) && failing.lasting());
        failing.passed(FOLDER);
        assert!(!failing.lasting());
    }

    #[test]
    fn a_folder_the_server_refuses_is_tried_at_every_pass() {
        let failing = Failing::default();
        for passes in 0..5 {
            assert!(failing.due(FOLDER));
            assert_eq!(failing.lasting(), passes >= 3);
            failing.failed(FOLDER, false);
        }
        failing.retain(&[FolderId(2)]);
        assert!(!failing.lasting(), "the server no longer lists it");
    }
}
