//! The outbox in the main window (M6 phase B, ML-076): the toast with Undo that follows a draft
//! queued to send, from a composer window or the quick reply, and what the window says about a
//! send that failed or may have gone out.
//!
//! - **Queued** ([`queued`]): a toast for the undo window (triage's 7 s) with Undo; the send
//!   becomes the last action, so `z` and Ctrl+Z take it back too while it can be (ADR-015: only
//!   the last action). Undo asks the store (`undo_send`): back to a draft, it reopens in a
//!   composer window, or its text goes back to the quick reply it came from; too late, it says
//!   it is being sent.
//! - **Sent**: a short toast. **Failed for good**: a toast for 10 s, like refused changes, with
//!   Open (the store kept the draft and why). **May have gone out**: the window's banner, whose
//!   Choose… asks the user to send it again, file it as sent, or take it back to a draft.
//! - **Sent, but its copy isn't in the Sent folder**: the outbox holds the message, the
//!   account keeps trying, and the window's banner lets the user try again at once, save the
//!   message to a file, or let it go, one message after another. One from an earlier session
//!   shows too, by what the store recorded.
//! - The offline banner's "N waiting" counts the sends waiting in the outbox too.
//!
//! The outbox is read off the GTK thread when the store says it changed. Nothing here logs a
//! recipient, a subject or a text: drafts are named by id.

use crate::application::{AppState, SealwaxApplication};
use crate::compose_actions;
use crate::composer::{self, ComposeRequest};
use crate::engine_link::Subscription;
use crate::triage;
use crate::window::banner::Attention;
use gtk4::prelude::*;
use gtk4::{gio, glib};
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_domain::compose::protect::OwnKeyProblem;
use sealwax_domain::model::{Account, AccountId, BlobKey, DraftId, MessageId};
use sealwax_engine::api::{
    Command, Event, ProtectionError, SendError, SentCopyProblem, UncertainReason,
};
use sealwax_infrastructure::store::{
    OutboxEntry, Resolution, SendRecorded, SendState, SendUndone, SentCopyDone, StoreError,
};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};
use std::time::Duration;

/// How long a failed send's toast shows (as refused changes').
pub(crate) const FAILED_SHOWN: Duration = Duration::from_secs(10);
/// How long "Message sent" shows.
pub(crate) const SENT_SHOWN: Duration = Duration::from_secs(4);

/// What the uncertain-send dialog's answers do, by response id, and their labels.
fn answers() -> [(&'static str, String); 3] {
    [
        ("back-to-draft", tr!("outbox-answer-back-to-drafts")),
        ("was-sent", tr!("outbox-answer-was-sent")),
        ("send-again", tr!("outbox-answer-send-again")),
    ]
}

#[derive(Default)]
struct Outbox {
    state: RefCell<Weak<AppState>>,
    /// The send Undo takes back while it is the last action.
    last: Cell<Option<DraftId>>,
    expiry: RefCell<Option<glib::SourceId>>,
    /// Sends that came from the quick reply: the message they answer and the text, for Undo.
    from_quick: RefCell<HashMap<DraftId, (MessageId, String)>>,
    /// Why each send that may have gone out is uncertain, as the engine said this session;
    /// one from an earlier session has none.
    reasons: RefCell<HashMap<DraftId, UncertainReason>>,
    /// The sent messages whose copy isn't in the Sent folder: why, as the engine last said this
    /// session, or nothing for one of an earlier session tried again.
    copies: RefCell<HashMap<DraftId, Option<SentCopyProblem>>>,
    /// The outbox as last read.
    entries: RefCell<Vec<OutboxEntry>>,
    reading: Cell<bool>,
    read_again: Cell<bool>,
    events: RefCell<Option<Subscription>>,
}

thread_local! {
    static OUTBOX: Rc<Outbox> = Rc::default();
}

fn shared() -> Rc<Outbox> {
    OUTBOX.with(Rc::clone)
}

fn now_ms() -> i64 {
    glib::real_time() / 1000
}

fn app() -> Option<SealwaxApplication> {
    gio::Application::default().and_downcast::<SealwaxApplication>()
}

/// Follows the engine's sends and the store's outbox, once at startup.
pub(crate) fn install(state: &Rc<AppState>) {
    let outbox = shared();
    outbox.state.replace(Rc::downgrade(state));
    let weak = Rc::downgrade(state);
    let subscription = state.engine().subscribe(move |event| {
        let Some(state) = weak.upgrade() else {
            return;
        };
        match event {
            Event::Sent { draft, .. } => sent(&state, *draft),
            Event::SendFailed {
                account,
                draft,
                error,
            } => failed(&state, *account, *draft, error),
            Event::SendUncertain { draft, reason, .. } => {
                tracing::info!(draft = draft.0, ?reason, "a send may have gone out");
                shared().reasons.borrow_mut().insert(*draft, *reason);
                settle(&state, *draft);
                read(&state);
            }
            Event::SentCopyWaiting { draft, problem, .. } => {
                tracing::info!(draft = draft.0, ?problem, "a Sent copy waits");
                shared().copies.borrow_mut().insert(*draft, Some(*problem));
                read(&state);
            }
            _ => {}
        }
    });
    outbox.events.replace(Some(subscription));
    let weak = Rc::downgrade(state);
    state.mailbox().connect_event(move |event| {
        if event.outbox.is_empty() {
            return;
        }
        if let Some(state) = weak.upgrade() {
            read(&state);
        }
    });
    let ready = state.mailbox().wait_ready();
    let weak = Rc::downgrade(state);
    glib::spawn_future_local(async move {
        ready.await;
        if let Some(state) = weak.upgrade() {
            read(&state);
        }
    });
}

/// Reads the outbox again, at most one read at a time, and updates the banner.
fn read(state: &Rc<AppState>) {
    let outbox = shared();
    if outbox.reading.replace(true) {
        outbox.read_again.set(true);
        return;
    }
    let Some(reply) = state.mailbox().store().map(|store| store.outbox(None)) else {
        outbox.reading.set(false);
        return;
    };
    let weak = Rc::downgrade(state);
    glib::spawn_future_local(async move {
        let entries = reply.recv().await;
        let outbox = shared();
        outbox.reading.set(false);
        match entries {
            Ok(entries) => {
                let there = |draft: &DraftId| entries.iter().any(|entry| entry.draft == *draft);
                outbox.copies.borrow_mut().retain(|draft, _| there(draft));
                outbox.entries.replace(entries);
            }
            Err(error) => tracing::warn!(%error, "the outbox couldn't be read"),
        }
        let Some(state) = weak.upgrade() else {
            return;
        };
        if outbox.read_again.replace(false) {
            read(&state);
        }
        state.update_banner();
    });
}

/// Sends waiting for a server (queued or being sent), for the offline banner's count.
pub(crate) fn waiting_sends() -> u32 {
    shared()
        .entries
        .borrow()
        .iter()
        .filter(|entry| matches!(entry.state, SendState::Queued | SendState::Sending))
        .count() as u32
}

/// Why a message's send has no known outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// As the engine said this session.
    Send(UncertainReason),
    /// It was waiting or being sent in the backup this Sealwax was restored from (ADR-036).
    Restored,
    /// The engine said why in an earlier session.
    Unknown,
}

/// A send that may have gone out (issue #2): its draft and account, why, and what names it for
/// the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unconfirmed {
    pub draft: DraftId,
    pub account: AccountId,
    pub cause: Cause,
    pub subject: String,
    /// When its send started (Unix ms).
    pub started: Option<i64>,
}

/// The sends that may have gone out, oldest first.
pub(crate) fn uncertain() -> Vec<Unconfirmed> {
    let outbox = shared();
    let reasons = outbox.reasons.borrow();
    outbox
        .entries
        .borrow()
        .iter()
        .filter(|entry| entry.state == SendState::Uncertain)
        .map(|entry| Unconfirmed {
            draft: entry.draft,
            account: entry.account,
            cause: match reasons.get(&entry.draft) {
                Some(reason) => Cause::Send(*reason),
                None if entry.restored => Cause::Restored,
                None => Cause::Unknown,
            },
            subject: entry.subject.clone(),
            started: entry.started,
        })
        .collect()
}

/// The sent messages whose copy isn't in the Sent folder, oldest first, and why, when the
/// engine said so this session.
fn uncopied() -> Vec<(OutboxEntry, Option<SentCopyProblem>)> {
    let outbox = shared();
    let copies = outbox.copies.borrow();
    let now = now_ms();
    outbox
        .entries
        .borrow()
        .iter()
        .filter(|entry| entry.state == SendState::Sent)
        .filter(|entry| copies.contains_key(&entry.draft) || entry.copy_delayed(now))
        .map(|entry| (entry.clone(), copies.get(&entry.draft).copied().flatten()))
        .collect()
}

/// What the banner says of the outbox, each message named with its account in `accounts`:
/// the sends that may have gone out, then the sent messages without a copy in the Sent folder.
pub(crate) fn attention(accounts: &[Account]) -> Vec<Attention> {
    let now = now();
    let what = |subject: &str, account: AccountId, started: Option<i64>| {
        let name = accounts.iter().find(|known| known.id == account);
        let name = name.map(|known| known.name.as_str()).unwrap_or_default();
        described(subject, name, started, &now)
    };
    let uncertain = uncertain()
        .into_iter()
        .map(|send| Attention::UncertainSend {
            what: what(&send.subject, send.account, send.started),
            cause: send.cause,
        });
    let uncopied = uncopied()
        .into_iter()
        .map(|(entry, problem)| Attention::SentCopy {
            what: what(&entry.subject, entry.account, entry.started),
            problem,
        });
    uncertain.chain(uncopied).collect()
}

/// The outbox as last read, for checks.
#[cfg(feature = "test-hooks")]
pub(crate) fn entries() -> Vec<OutboxEntry> {
    shared().entries.borrow().clone()
}

/// A send from the quick reply that answers `message` with `text`: Undo puts the text back.
pub(crate) fn from_quick_reply(draft: DraftId, message: MessageId, text: String) {
    shared()
        .from_quick
        .borrow_mut()
        .insert(draft, (message, text));
}

/// The send left the outbox's hands: it no longer goes back to the quick reply, nor is it the
/// one Undo takes back.
fn settle(state: &AppState, draft: DraftId) {
    let outbox = shared();
    outbox.from_quick.borrow_mut().remove(&draft);
    if outbox.last.get() == Some(draft) {
        outbox.last.set(None);
        state.refresh_commands();
    }
}

/// A refused send of the quick reply: forget it.
pub(crate) fn forget_quick(draft: DraftId) {
    shared().from_quick.borrow_mut().remove(&draft);
}

/// `draft` was queued to send with the undo window (the backend's `send` calls it after the
/// store's `queue_send` and `Command::OutboxQueued`): a toast with Undo for the window, and the
/// send becomes the last action.
pub(crate) fn queued(state: &AppState, draft: DraftId, account: AccountId) {
    tracing::info!(draft = draft.0, account = account.0, "send queued");
    let outbox = shared();
    if let Some(triage) = state.triage() {
        triage.forget_last();
    }
    crate::rules::forget_last();
    outbox.last.set(Some(draft));
    let window = state
        .triage()
        .map_or(triage::UNDO_WINDOW, |triage| triage.window());
    let toast = toast(&tr!("outbox-queued"), window);
    toast.set_button_label(Some(&tr!("outbox-undo")));
    toast.connect_button_clicked(move |_| {
        if let Some(state) = shared().state.borrow().upgrade() {
            undo(&state, draft);
        }
    });
    // The window over, the toast's Undo would take nothing back: it goes, also from a toast
    // still up because it is hovered or focused.
    let expiring = toast.clone();
    let expiry = glib::timeout_add_local_once(window, move || {
        let outbox = shared();
        outbox.expiry.replace(None);
        let state = outbox.state.borrow().upgrade();
        if let Some(state) = &state {
            state.retire_toast_button(&expiring);
        }
        if outbox.last.get() == Some(draft) {
            outbox.last.set(None);
            if let Some(state) = state {
                state.refresh_commands();
            }
        }
    });
    if let Some(old) = outbox.expiry.replace(Some(expiry)) {
        old.remove();
    }
    state.show_toast(&toast, true);
    state.refresh_commands();
}

fn toast(text: &str, shown: Duration) -> adw::Toast {
    adw::Toast::builder()
        .title(text)
        .use_markup(false)
        .timeout(shown.as_millis().div_ceil(1000).max(1) as u32)
        .priority(adw::ToastPriority::High)
        .build()
}

/// Whether Undo would take back a send: the last action is one still in its window.
pub(crate) fn can_undo() -> bool {
    shared().last.get().is_some()
}

/// Another action became the last one: the send's Undo no longer works.
pub(crate) fn forget_last() {
    shared().last.set(None);
}

/// Undo (`z`, Ctrl+Z, the palette): takes back the last send if the last action is one;
/// `false` leaves Undo to triage.
pub(crate) fn undo_last(state: &AppState) -> bool {
    match shared().last.get() {
        Some(draft) => {
            undo(state, draft);
            true
        }
        None => false,
    }
}

/// Takes `draft` back from the outbox, if it is still the last action.
fn undo(state: &AppState, draft: DraftId) {
    let outbox = shared();
    if outbox.last.get() != Some(draft) {
        return;
    }
    outbox.last.set(None);
    state.refresh_commands();
    let Some(reply) = state.mailbox().store().map(|store| store.undo_send(draft)) else {
        return;
    };
    let weak = outbox.state.borrow().clone();
    glib::spawn_future_local(async move {
        let answer = reply.recv().await;
        let Some(state) = weak.upgrade() else {
            return;
        };
        let text = match answer {
            Ok(SendUndone::Undone {
                account,
                orphaned_blobs,
                ..
            }) => {
                tracing::info!(draft = draft.0, "send undone");
                remove_blobs(&state, orphaned_blobs);
                wake(&state, Command::OutboxQueued { account });
                reopen(&state, draft)
            }
            Ok(SendUndone::TooLate(SendState::Sent)) => {
                tr!("outbox-too-late-sent")
            }
            Ok(SendUndone::TooLate(SendState::Uncertain)) => {
                tr!("outbox-too-late-uncertain")
            }
            Ok(SendUndone::TooLate(_)) => tr!("outbox-too-late-sending"),
            Ok(SendUndone::NotQueued) => tr!("outbox-not-queued"),
            Err(error) => {
                tracing::warn!(%error, "a send couldn't be undone");
                tr!("outbox-undo-failed")
            }
        };
        state.show_toast(&toast(&text, Duration::from_secs(4)), true);
    });
}

/// An undone send goes back where it was written: its text to the quick reply it came from, or
/// its draft to a composer window, also when the quick reply holds another text by now. Returns
/// the toast's text.
fn reopen(state: &Rc<AppState>, draft: DraftId) -> String {
    let quick = shared().from_quick.borrow_mut().remove(&draft);
    let restored = quick.filter(|(message, text)| {
        state
            .reader()
            .is_some_and(|reader| reader.restore_quick_reply(*message, text))
    });
    match restored {
        Some((message, text)) => {
            let weak = Rc::downgrade(state);
            glib::spawn_future_local(async move {
                // The undone draft (with the quote) goes once the quick reply's own is saved.
                if compose_actions::quick_text_kept(message, &text).await
                    && let Some(state) = weak.upgrade()
                {
                    discard(&state, draft).await;
                }
            });
            tr!("outbox-undone-quick")
        }
        None => {
            if let Some(app) = app() {
                composer::open(&app, ComposeRequest::Draft(draft));
            }
            tr!("outbox-undone")
        }
    }
}

async fn discard(state: &AppState, draft: DraftId) {
    let Some(reply) = state
        .mailbox()
        .store()
        .map(|store| store.discard_draft(draft))
    else {
        return;
    };
    if let Ok(discarded) = reply.recv().await {
        remove_blobs(state, discarded.orphaned_blobs);
        if let (true, Some(account)) = (discarded.server_copy, discarded.account) {
            wake(state, Command::DraftsChanged { account });
        }
    }
}

fn wake(state: &AppState, command: Command) {
    if state.engine().send(command).is_err() {
        tracing::debug!("no engine to tell about the outbox");
    }
}

/// Deletes blobs nothing references any more, off the GTK thread.
fn remove_blobs(state: &AppState, keys: Vec<BlobKey>) {
    if keys.is_empty() {
        return;
    }
    let Some(blobs) = state.mailbox().blobs() else {
        return;
    };
    gio::spawn_blocking(move || {
        for key in keys {
            if let Err(error) = blobs.remove(&key) {
                tracing::warn!(%error, "a blob nothing needs couldn't be removed");
            }
        }
    });
}

/// The server took `draft`.
fn sent(state: &Rc<AppState>, draft: DraftId) {
    tracing::info!(draft = draft.0, "sent");
    settle(state, draft);
    state.show_toast(&toast(&tr!("outbox-sent"), SENT_SHOWN), false);
    read(state);
}

/// What a failed send's toast says (never the recipients or the subject).
pub(crate) fn failure_text(error: &SendError) -> String {
    let why = match error {
        SendError::RecipientsRefused(refused) => {
            tr!("outbox-why-refused-recipients", count = refused.len())
        }
        SendError::TooLarge { limit: Some(limit) } => tr!(
            "outbox-why-too-large-limit",
            limit = glib::format_size(*limit).to_string()
        ),
        SendError::TooLarge { limit: None } => tr!("outbox-why-too-large"),
        SendError::Refused => tr!("outbox-why-refused"),
        SendError::NeedsSignIn => tr!("outbox-why-sign-in"),
        SendError::Offline => tr!("outbox-why-offline"),
        SendError::Interrupted => tr!("outbox-why-interrupted"),
        SendError::Protection(error) => protection_text(error),
        SendError::Store | SendError::Other => String::new(),
    };
    if why.is_empty() {
        tr!("outbox-failed-plain")
    } else {
        tr!("outbox-failed", why = why)
    }
}

/// Why a message couldn't be signed or encrypted, for the toast (no addresses).
pub(crate) fn protection_text(error: &ProtectionError) -> String {
    match error {
        ProtectionError::NoGnuPG => tr!("outbox-why-no-gnupg"),
        ProtectionError::OwnKey(OwnKeyProblem::Missing) => tr!("outbox-why-own-key-missing"),
        ProtectionError::OwnKey(OwnKeyProblem::Unusable) => tr!("outbox-why-own-key-unusable"),
        ProtectionError::OwnKey(OwnKeyProblem::Several) => tr!("outbox-why-own-key-several"),
        ProtectionError::Missing(list) => tr!("outbox-why-missing-keys", count = list.len()),
        ProtectionError::Choose(_) => tr!("outbox-why-choose-key"),
        ProtectionError::Failed => tr!("outbox-why-protect-failed"),
    }
}

/// The server refused `draft` for good: the store put it back as a draft that says why.
fn failed(state: &Rc<AppState>, account: AccountId, draft: DraftId, error: &SendError) {
    tracing::info!(draft = draft.0, account = account.0, ?error, "send failed");
    settle(state, draft);
    let toast = toast(&failure_text(error), FAILED_SHOWN);
    toast.set_button_label(Some(&tr!("outbox-open")));
    toast.connect_button_clicked(move |_| {
        if let Some(app) = app() {
            composer::open(&app, ComposeRequest::Draft(draft));
        }
    });
    state.show_toast(&toast, false);
    // A refused send leaves its draft with no copy in the Drafts folder; tell the engine
    // so it sends the copy now.
    wake(state, Command::DraftsChanged { account });
    read(state);
}

/// The banner's Choose… for the first send that may have gone out: send it again, file it as
/// sent, or take it back to a draft.
pub(crate) fn decide(state: &Rc<AppState>) {
    let Some(Unconfirmed {
        draft,
        account,
        cause,
        subject,
        started,
    }) = uncertain().into_iter().next()
    else {
        return;
    };
    let Some(window) = state.window() else {
        return;
    };
    let name = state
        .mailbox()
        .accounts()
        .into_iter()
        .find(|known| known.id == account)
        .map(|known| known.name)
        .unwrap_or_default();
    let dialog = adw::AlertDialog::builder()
        .heading(tr!("outbox-decide-heading"))
        .body(decide_text(
            &described(&subject, &name, started, &now()),
            cause,
        ))
        .close_response("later")
        .default_response("later")
        .build();
    dialog.set_widget_name("uncertain-send");
    dialog.add_response("later", &tr!("outbox-decide-later"));
    for (id, label) in answers() {
        dialog.add_response(id, &label);
    }
    dialog.set_response_appearance("send-again", adw::ResponseAppearance::Destructive);
    let weak = Rc::downgrade(state);
    dialog.connect_response(None, move |_, response| {
        let resolution = match response {
            "send-again" => Resolution::SendAgain {
                not_before: now_ms(),
            },
            "was-sent" => Resolution::WasSent,
            "back-to-draft" => Resolution::BackToDraft,
            _ => return,
        };
        if let Some(state) = weak.upgrade() {
            resolve(&state, draft, account, resolution);
        }
    });
    dialog.present(Some(window.window()));
}

/// What names a send that may have gone out: its subject, the account (`account` empty:
/// unnamed) and when it started, as "“Quarterly report” from Work (today at 14:32)".
pub(crate) fn described(
    subject: &str,
    account: &str,
    started: Option<i64>,
    now: &glib::DateTime,
) -> String {
    let subject = crate::notify::clean(subject, SUBJECT_CHARS);
    let subject = if subject.is_empty() {
        tr!("outbox-subject-none")
    } else {
        tr!("outbox-subject-quoted", subject = subject)
    };
    let when = started.and_then(|ms| when_text(ms / 1000, now));
    match (account.is_empty(), when) {
        (false, Some(when)) => tr!(
            "outbox-described-account-when",
            subject = subject,
            account = account,
            when = when
        ),
        (false, None) => tr!(
            "outbox-described-account",
            subject = subject,
            account = account
        ),
        (true, Some(when)) => tr!("outbox-described-when", subject = subject, when = when),
        (true, None) => subject,
    }
}

/// The subject's length in the banner and the question; longer ones end in "…".
const SUBJECT_CHARS: usize = 60;

/// "today at 14:32", "yesterday at 09:05", "on 4 Oct at 14:32", "on 04.10.2025 at 14:32".
fn when_text(secs: i64, now: &glib::DateTime) -> Option<String> {
    let time = glib::DateTime::from_unix_local(secs).ok()?;
    let clock = crate::dates::clock(&time);
    let yesterday = now.add_days(-1).ok()?;
    Some(if time.ymd() == now.ymd() {
        tr!("outbox-when-today", clock = clock.as_str())
    } else if time.ymd() == yesterday.ymd() {
        tr!("outbox-when-yesterday", clock = clock.as_str())
    } else {
        let day = if time.year() == now.year() {
            crate::dates::day_month(&time)
        } else {
            crate::dates::numeric(&time)
        };
        tr!("outbox-when-day", day = day, clock = clock.as_str())
    })
}

/// The local time now, for [`described`].
pub(crate) fn now() -> glib::DateTime {
    glib::DateTime::now_local().unwrap_or_else(|_| glib::DateTime::now_utc().expect("a clock"))
}

/// What happened to `what` ([`described`]), a send that may have gone out, by why its outcome
/// is unknown (issue #2).
pub(crate) fn uncertain_cause(what: &str, cause: Cause) -> String {
    match cause {
        Cause::Send(UncertainReason::Stopped) => tr!("outbox-cause-stopped", what = what),
        Cause::Send(UncertainReason::NoReply) => tr!("outbox-cause-no-reply", what = what),
        Cause::Send(UncertainReason::UnreadableReply) => {
            tr!("outbox-cause-unreadable-reply", what = what)
        }
        Cause::Restored => tr!("outbox-cause-restored", what = what),
        Cause::Unknown => tr!("outbox-cause-unknown", what = what),
    }
}

/// The banner's text for `what`, a send that may have gone out.
pub(crate) fn uncertain_banner(what: &str, cause: Cause) -> String {
    tr!("outbox-banner", cause = uncertain_cause(what, cause))
}

/// The dialog's text: what happened, how to tell, and what each answer does.
pub(crate) fn decide_text(what: &str, cause: Cause) -> String {
    tr!("outbox-decide-body", cause = uncertain_cause(what, cause))
}

/// What happened to `what`, a sent message whose copy isn't in the Sent folder.
fn copy_cause(what: &str, problem: Option<SentCopyProblem>) -> String {
    let Some(problem) = problem else {
        return tr!("outbox-copy-delayed", what = what);
    };
    match problem {
        SentCopyProblem::NoFolder => tr!("outbox-copy-no-folder", what = what),
        SentCopyProblem::QuotaFull => tr!("outbox-copy-quota", what = what),
        SentCopyProblem::Refused => tr!("outbox-copy-refused", what = what),
        SentCopyProblem::Unreadable => tr!("outbox-copy-unreadable", what = what),
    }
}

/// The banner's text for `what`.
pub(crate) fn copy_banner(what: &str, problem: Option<SentCopyProblem>) -> String {
    tr!("outbox-copy-banner", cause = copy_cause(what, problem))
}

/// The banner's Choose… for the sent messages whose copy isn't in the Sent folder, one after
/// another: try again now, save it to a file, let it go, or the next one.
pub(crate) fn decide_copy(state: &Rc<AppState>) {
    let weak = Rc::downgrade(state);
    glib::spawn_future_local(async move {
        let mut dealt = HashSet::new();
        let mut at = 0;
        loop {
            let mut waiting = uncopied();
            waiting.retain(|(entry, _)| !dealt.contains(&entry.draft));
            let Some(state) = weak.upgrade().filter(|_| !waiting.is_empty()) else {
                return;
            };
            at %= waiting.len();
            let (entry, problem) = &waiting[at];
            let answer = ask_copy(&state, entry, *problem, (at + 1, waiting.len())).await;
            // It may have been stored while the question was open.
            let there = uncopied().iter().any(|(now, _)| now.draft == entry.draft);
            if !there && matches!(answer.as_str(), "try-again" | "save" | "discard") {
                let text = tr!("outbox-already-dealt");
                state.show_toast(&toast(&text, Duration::from_secs(4)), false);
                continue;
            }
            match answer.as_str() {
                "try-again" => {
                    dealt.insert(entry.draft);
                    copy_again(&state, entry);
                }
                "discard" => {
                    dealt.insert(entry.draft);
                    discard_copy(&state, entry);
                }
                "save" => return save_copy(&state, entry),
                // By the message: those before it may have gone meanwhile.
                "next" => {
                    let after = waiting[(at + 1) % waiting.len()].0.draft;
                    let mut left = uncopied();
                    left.retain(|(entry, _)| !dealt.contains(&entry.draft));
                    at = left
                        .iter()
                        .position(|(entry, _)| entry.draft == after)
                        .unwrap_or(at);
                }
                _ => return,
            }
        }
    });
}

/// Asks what to do with `entry`, the message at `at.0` of the `at.1` that wait.
async fn ask_copy(
    state: &AppState,
    entry: &OutboxEntry,
    problem: Option<SentCopyProblem>,
    at: (usize, usize),
) -> String {
    let Some(window) = state.window() else {
        return String::new();
    };
    let name = state
        .mailbox()
        .accounts()
        .into_iter()
        .find(|known| known.id == entry.account)
        .map(|known| known.name)
        .unwrap_or_default();
    let what = described(&entry.subject, &name, entry.started, &now());
    let several = at.1 > 1;
    let mut body = tr!("outbox-copy-body", cause = copy_cause(&what, problem));
    if several {
        let position = tr!("outbox-copy-position", at = at.0, count = at.1);
        body = format!("{position}\n\n{body}");
    }
    let dialog = adw::AlertDialog::builder()
        .heading(tr!("outbox-copy-heading"))
        .body(body)
        .close_response("later")
        .default_response("later")
        .build();
    dialog.set_widget_name("sent-copy");
    dialog.add_response("later", &tr!("outbox-decide-later"));
    if several {
        dialog.add_response("next", &tr!("outbox-copy-next"));
    }
    dialog.add_response("discard", &tr!("outbox-copy-discard"));
    dialog.add_response("save", &tr!("outbox-copy-save"));
    dialog.add_response("try-again", &tr!("outbox-copy-try-again"));
    dialog.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
    dialog.set_response_appearance("try-again", adw::ResponseAppearance::Suggested);
    let answer = dialog.choose_future(Some(window.window())).await;
    answer.to_string()
}

/// Has the account try the Sent copy again now; it can be reached until it is stored.
fn copy_again(state: &Rc<AppState>, entry: &OutboxEntry) {
    let (draft, account) = (entry.draft, entry.account);
    let Some(reply) = state
        .mailbox()
        .store()
        .map(|store| store.sent_copy_failed(draft, now_ms()))
    else {
        return;
    };
    let weak = Rc::downgrade(state);
    glib::spawn_future_local(async move {
        let answer = reply.recv().await;
        let Some(state) = weak.upgrade() else {
            return;
        };
        match answer {
            Ok(_) => {
                shared().copies.borrow_mut().entry(draft).or_default();
                wake(&state, Command::OutboxQueued { account });
                let trying = toast(&tr!("app-trying-again"), Duration::from_secs(4));
                state.show_toast(&trying, false);
                read(&state);
            }
            Err(error) => not_recorded(&state, &error),
        }
    });
}

/// Saves the sent message to a file; it stays in the outbox.
fn save_copy(state: &AppState, entry: &OutboxEntry) {
    let (Some(reader), Some(blobs), Some(key)) =
        (state.reader(), state.mailbox().blobs(), entry.sent_copy)
    else {
        return;
    };
    reader.save_bytes(entry.subject.clone(), move || blobs.get(&key));
}

/// Lets the sent message go, at the user's word.
fn discard_copy(state: &Rc<AppState>, entry: &OutboxEntry) {
    let draft = entry.draft;
    let Some(reply) = state
        .mailbox()
        .store()
        .map(|store| store.sent_copy_done(draft, SentCopyDone::Discarded))
    else {
        return;
    };
    let weak = Rc::downgrade(state);
    glib::spawn_future_local(async move {
        let answer = reply.recv().await;
        let Some(state) = weak.upgrade() else {
            return;
        };
        match answer {
            Ok(recorded) => {
                remove_blobs(&state, recorded.orphaned_blobs);
                read(&state);
            }
            Err(error) => not_recorded(&state, &error),
        }
    });
}

fn not_recorded(state: &AppState, error: &StoreError) {
    tracing::warn!(%error, "the answer about a send couldn't be recorded");
    state.show_toast(
        &toast(&tr!("outbox-record-failed"), Duration::from_secs(4)),
        false,
    );
}

fn resolve(state: &Rc<AppState>, draft: DraftId, account: AccountId, resolution: Resolution) {
    let Some(reply) = state
        .mailbox()
        .store()
        .map(|store| store.resolve_uncertain(draft, resolution, now_ms()))
    else {
        return;
    };
    let weak = Rc::downgrade(state);
    glib::spawn_future_local(async move {
        let answer = reply.recv().await;
        let Some(state) = weak.upgrade() else {
            return;
        };
        let recorded: SendRecorded = match answer {
            Ok(recorded) => recorded,
            Err(error) => return not_recorded(&state, &error),
        };
        tracing::info!(
            draft = draft.0,
            applied = recorded.applied,
            "uncertain send resolved"
        );
        remove_blobs(&state, recorded.orphaned_blobs.clone());
        if !recorded.applied {
            state.show_toast(
                &toast(&tr!("outbox-already-dealt"), Duration::from_secs(4)),
                false,
            );
            read(&state);
            return;
        }
        let text = match resolution {
            Resolution::SendAgain { .. } => {
                wake(&state, Command::OutboxQueued { account });
                Some(tr!("outbox-sending-again"))
            }
            Resolution::WasSent => {
                wake(&state, Command::OutboxQueued { account });
                Some(tr!("outbox-filed-as-sent"))
            }
            Resolution::BackToDraft => {
                if let Some(app) = app() {
                    composer::open(&app, ComposeRequest::Draft(draft));
                }
                None
            }
        };
        if recorded.ops_queued {
            wake(&state, Command::OpsQueued { account });
        }
        if recorded.copies_to_delete {
            wake(&state, Command::DraftsChanged { account });
        }
        if let Some(text) = text {
            state.show_toast(&toast(&text, Duration::from_secs(4)), false);
        }
        read(&state);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_send_says_why_without_its_recipients() {
        let refused = SendError::RecipientsRefused(vec![
            "kari@example.test".into(),
            "ola@example.test".into(),
        ]);
        let text = failure_text(&refused);
        assert_eq!(
            text,
            "Your message wasn't sent: the server refused 2 recipients. It's back in your drafts."
        );
        assert!(!text.contains("example.test"));
        assert_eq!(
            failure_text(&SendError::RecipientsRefused(vec!["a@example.test".into()])),
            "Your message wasn't sent: the server refused 1 recipient. It's back in your drafts."
        );
        // GLib may put a no-break space between the number and the unit.
        assert!(
            failure_text(&SendError::TooLarge {
                limit: Some(26_214_400)
            })
            .contains("(26.2")
        );
        assert!(failure_text(&SendError::TooLarge { limit: None }).contains("larger"));
        assert_eq!(
            failure_text(&SendError::Other),
            "Your message wasn't sent. It's back in your drafts."
        );
        assert_eq!(
            failure_text(&SendError::Interrupted),
            "Your message wasn't sent: Sealwax stopped while preparing it. It's back in your drafts."
        );
    }

    #[test]
    fn the_uncertain_question_names_the_message_and_each_answer() {
        let what = "\u{201c}Plans\u{201d} from Work";
        let text = decide_text(what, Cause::Send(UncertainReason::Stopped));
        assert!(
            text.starts_with(
                "Sealwax stopped while it was sending \u{201c}Plans\u{201d} from Work,"
            )
        );
        for (_, label) in answers() {
            assert!(text.contains(&label), "{label}");
        }
    }

    #[test]
    fn the_uncertain_cause_says_why_only_when_it_is_known() {
        let what = "\u{201c}Plans\u{201d} from Work";
        assert_eq!(
            uncertain_cause(what, Cause::Send(UncertainReason::NoReply)),
            "The server didn't answer when Sealwax sent \u{201c}Plans\u{201d} from Work, so it may have it."
        );
        assert_eq!(
            uncertain_cause(what, Cause::Send(UncertainReason::UnreadableReply)),
            "Sealwax couldn't read the server's answer to \u{201c}Plans\u{201d} from Work, so it can't \
             tell whether the server took it."
        );
        assert_eq!(
            uncertain_cause(what, Cause::Unknown),
            "Sealwax couldn't confirm that \u{201c}Plans\u{201d} from Work was sent."
        );
        assert_eq!(
            uncertain_cause(what, Cause::Restored),
            "\u{201c}Plans\u{201d} from Work was waiting to be sent when the backup was made, so the \
             other computer may have sent it since."
        );
        for cause in [
            Cause::Unknown,
            Cause::Restored,
            Cause::Send(UncertainReason::UnreadableReply),
        ] {
            assert!(!uncertain_cause(what, cause).contains("stopped"));
        }
    }

    #[test]
    fn a_send_is_named_by_its_subject_account_and_time() {
        let now = glib::DateTime::from_local(2026, 10, 11, 15, 0, 0.0).unwrap();
        let at = |year, month, day, hour| {
            let time = glib::DateTime::from_local(year, month, day, hour, 0, 0.0).unwrap();
            Some(time.to_unix() * 1000)
        };
        assert_eq!(
            described("Quarterly report", "Work", at(2026, 10, 11, 14), &now),
            "\u{201c}Quarterly report\u{201d} from Work (today at 14:00)"
        );
        assert_eq!(
            described("  ", "Work", at(2026, 10, 10, 19), &now),
            "a message with no subject from Work (yesterday at 19:00)"
        );
        assert_eq!(described("Hi", "", None, &now), "\u{201c}Hi\u{201d}");
        let this_year = described("Hi", "Work", at(2026, 9, 11, 15), &now);
        assert!(
            this_year.contains("(on ") && this_year.ends_with(" at 15:00)"),
            "{this_year}"
        );
        assert!(
            described("Hi", "Work", at(2025, 9, 6, 15), &now).ends_with("(on 06.09.2025 at 15:00)")
        );
        let long = described(&"word ".repeat(40), "Work", None, &now);
        assert!(long.chars().count() < 90, "{long}");
    }
}
