//! Which commits reach the disk before their reply (`synchronous=FULL`, where the store's other
//! commits wait for a checkpoint): this binary's own `fdatasync` counts SQLite's syncs of the
//! write-ahead log and then does them.

#![allow(
    clippy::unwrap_used,
    reason = "tests unwrap: a failure is the test failing"
)]

use sealwax_domain::account::AccountKey;
use sealwax_domain::compose::Draft;
use sealwax_domain::model::{Address, BlobKey};
use sealwax_infrastructure::store::{
    BodyState, DraftSaved, NewAccount, NewMessage, Pop3Download, SaveDraft, SendUndone, Store,
    StoreOptions,
};
use std::sync::atomic::{AtomicUsize, Ordering};

static SYNCS: AtomicUsize = AtomicUsize::new(0);

/// SQLite's syncs, in place of the C library's.
///
/// # Safety
/// As `fdatasync(2)`: any descriptor may be given.
// SAFETY: the name is the C library's own, with its signature and its behaviour.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fdatasync(fd: libc::c_int) -> libc::c_int {
    let path = std::fs::read_link(format!("/proc/self/fd/{fd}"));
    if path.is_ok_and(|path| path.to_string_lossy().ends_with("-wal")) {
        SYNCS.fetch_add(1, Ordering::SeqCst);
    }
    // SAFETY: the call this function stands for, with its argument.
    unsafe { libc::syscall(libc::SYS_fdatasync, fd) as libc::c_int }
}

/// How often the log was synced by `commit`.
fn synced<T>(commit: impl FnOnce() -> T) -> (T, usize) {
    let before = SYNCS.load(Ordering::SeqCst);
    let done = commit();
    (done, SYNCS.load(Ordering::SeqCst) - before)
}

#[test]
fn what_another_server_acts_on_is_on_the_disk_first() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("store.sqlite"), StoreOptions::default()).unwrap();
    let account = store
        .ensure_account(
            AccountKey::parse("pop3-test").unwrap(),
            NewAccount {
                name: "Pop".into(),
                address: "pop@example.test".into(),
            },
        )
        .recv_blocking()
        .unwrap()
        .value;
    let inbox = store.pop3_account(account).recv_blocking().unwrap().inbox;

    // A draft's save: an ordinary commit, which waits for a checkpoint.
    let save = || {
        let draft = Draft {
            account,
            from: Address::new("Pop", "pop@example.test"),
            subject: "Notes".into(),
            message_id: "d1@example.test".into(),
            ..Draft::default()
        };
        let saved = store.save_draft(SaveDraft {
            id: None,
            draft,
            open: false,
            now: 0,
        });
        match saved.recv_blocking().unwrap() {
            DraftSaved::Saved { id, .. } => id,
            other => panic!("{other:?}"),
        }
    };
    let (draft, syncs) = synced(save);
    assert_eq!(syncs, 0);

    // A download the server may be told to delete next.
    let download = Pop3Download {
        uidl: "u1".into(),
        message: NewMessage {
            folder: inbox,
            blob: Some(BlobKey([1; 32])),
            body_state: BodyState::Full,
            ..NewMessage::default()
        },
        whole: true,
    };
    let (stored, syncs) = synced(|| {
        let stored = store.pop3_store(account, vec![download], 0);
        stored.recv_blocking().unwrap()
    });
    assert!(stored.ids[0].is_some());
    assert!(syncs > 0, "the download isn't on the disk yet");

    // A send taken back: the next start must not send it.
    store.queue_send(draft, 0).recv_blocking().unwrap();
    let (undone, syncs) = synced(|| store.undo_send(draft).recv_blocking().unwrap());
    assert!(matches!(undone, SendUndone::Undone { .. }));
    assert!(syncs > 0, "the Undo isn't on the disk yet");

    // And the ordinary commits still don't wait.
    let (_, syncs) = synced(save);
    assert_eq!(syncs, 0);
}
