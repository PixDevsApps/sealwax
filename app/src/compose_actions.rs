//! The main window's compose commands (M6: ML-068, ML-069, ML-074): Compose, Reply, Reply All,
//! Forward and Edit Draft from the list, the reader, the palette and their keys, and what the
//! reader asks for itself (the cards' buttons, the quick reply's expansion). Every one opens a
//! window through `composer::open`. The quick reply's Send goes through `send_quick`, the seam
//! phase B wires to the outbox.
//!
//! - **Compose** writes from the account the list shows; in All Inboxes from `[compose]
//!   default_account` ([`new_message_account`], issue #43), else the selected message's
//!   account, else the first account (`ComposeRequest::New { account: None }`).
//! - **Reply, Reply All, Reply to Sender and Forward** act on one message: in the list the
//!   selected one; once the reader shows its conversation, the message the user is on there
//!   ([`Reader::current_message`]). They don't apply to several messages, nor to a draft. Reply
//!   answers the sender, or everyone with `[reader] reply = "all"` ([`reply_kind`], issue #8);
//!   Reply to Sender always the sender. The quick reply answers as Reply does.
//! - **Edit Draft** opens the selected message of a Drafts folder.

use crate::actions::ActionSet;
use crate::application::{AppState, SealwaxApplication};
use crate::composer::backend::{Backend, Local, Prepared, Refusal};
use crate::composer::{self, ComposeRequest};
use crate::list::{MessageList, Selected};
use crate::outbox;
use crate::reader::Reader;
use crate::test_hooks::{self, Log};
use crate::triage::Target;
use crate::window::Window;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use sealwax_domain::account::AccountSettings;
use sealwax_domain::compose::protect::Problem;
use sealwax_domain::compose::{Draft, ReplyKind};
use sealwax_domain::config::DefaultReply;
use sealwax_domain::model::{Account, AccountId, DraftId, Folder, FolderId, FolderRole, MessageId};
use sealwax_infrastructure::store::ViewScope;
use sealwax_ui_model::actions::ActionId;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// The commands this module handles.
pub(crate) const COMMANDS: [ActionId; 7] = [
    ActionId::Compose,
    ActionId::Reply,
    ActionId::ReplyAll,
    ActionId::ReplySender,
    ActionId::Forward,
    ActionId::ForwardAsAttachment,
    ActionId::EditDraft,
];

/// Connects the compose commands to the window's actions.
pub(crate) fn install(state: &Rc<AppState>, window: &Window, actions: &ActionSet) {
    for id in COMMANDS {
        let weak = Rc::downgrade(state);
        let target = window.window().downgrade();
        actions.connect(id, move || {
            if let (Some(state), Some(window)) = (weak.upgrade(), target.upgrade())
                && let Some(request) = request_for(&state, id)
            {
                open(&window, request);
            }
        });
    }
}

/// The reader's own requests open composer windows too; its quick reply sends, and keeps its
/// text as a draft, through the composer's backend (`composer::backend`).
pub(crate) fn connect_reader(reader: &Reader, window: &Window) {
    let target = window.window().downgrade();
    reader.connect_compose(move |request| {
        if let Some(window) = target.upgrade() {
            open(&window, request);
        }
    });
    let Some(app) = window
        .window()
        .application()
        .and_downcast::<SealwaxApplication>()
    else {
        return;
    };
    let weak = app.downgrade();
    reader.set_quick_send(move |message, text| {
        let app = weak.upgrade();
        Box::pin(async move {
            match app {
                Some(app) => {
                    let taken = send_quick(&app, message, text.clone()).await;
                    quick_sent(&app, message, &text, taken).await;
                    taken
                }
                None => false,
            }
        })
    });
    let keeper = Rc::new(QuickDrafts {
        app: app.downgrade(),
        kept: RefCell::new(HashMap::new()),
    });
    KEEPER.with(|kept| kept.replace(Some(keeper.clone())));
    let saver = keeper.clone();
    reader.connect_quick_text(move |message, text| saver.changed(message, text));
    reader.set_quick_finder(move |message| keeper.find(message));
    let weak = app.downgrade();
    reader.set_own_addresses(move |folder| {
        let Some(state) = weak.upgrade().map(|app| app.state()) else {
            return Vec::new();
        };
        let settings = state.preferences().map(|prefs| prefs.accounts());
        let mailbox = state.mailbox();
        own_addresses(
            mailbox.folder(folder).map(|folder| folder.account),
            &mailbox.accounts(),
            &settings.unwrap_or_default(),
        )
    });
}

/// The addresses `account` sends from, as a reply to its mail knows them.
fn own_addresses(
    account: Option<AccountId>,
    accounts: &[Account],
    settings: &[AccountSettings],
) -> Vec<String> {
    accounts
        .iter()
        .find(|known| Some(known.id) == account)
        .map(|account| composer::store_backend::senders(account, settings))
        .unwrap_or_default()
        .into_iter()
        .map(|sender| sender.address)
        .collect()
}

/// Reply, Reply All, Reply to Sender and Forward apply to one selected message that isn't a
/// draft; Edit Draft to one in a Drafts folder; Forward as Attachment to any selected messages.
/// `targets` are the selected messages whose rows are loaded.
pub(crate) fn refresh(
    actions: &ActionSet,
    list: &MessageList,
    targets: &[Target],
    folders: &[Folder],
) {
    let one = matches!(list.reported(), Selected::One(_));
    let draft = one
        && targets
            .first()
            .and_then(|target| folders.iter().find(|folder| folder.id == target.folder))
            .is_some_and(|folder| folder.role == FolderRole::Drafts);
    for id in [
        ActionId::Reply,
        ActionId::ReplyAll,
        ActionId::ReplySender,
        ActionId::Forward,
    ] {
        actions.set_applies(id, one && !draft);
    }
    actions.set_applies(ActionId::EditDraft, draft);
    actions.set_applies(ActionId::ForwardAsAttachment, !targets.is_empty());
}

/// Opening a message of a Drafts folder (Enter, `o`, a double click) edits it in the composer
/// rather than showing it (the user's choice at the M6 gate); true when it did.
pub(crate) fn open_if_draft(state: &AppState, window: &Window, message: MessageId) -> bool {
    let Some(list) = state.list() else {
        return false;
    };
    let folders = state.mailbox().folders();
    let in_drafts = list
        .selected_targets()
        .ok()
        .and_then(|targets| targets.into_iter().find(|target| target.id == message))
        .and_then(|target| folders.iter().find(|folder| folder.id == target.folder))
        .is_some_and(|folder| folder.role == FolderRole::Drafts);
    if in_drafts {
        open(window.window(), ComposeRequest::ServerDraft(message));
    }
    in_drafts
}

fn open(window: &adw::ApplicationWindow, request: ComposeRequest) {
    if let Some(app) = window.application().and_downcast::<SealwaxApplication>() {
        composer::open(&app, request);
    }
}

/// What command `id` asks the composer for now; `None` when it doesn't apply.
fn request_for(state: &AppState, id: ActionId) -> Option<ComposeRequest> {
    let list = state.list()?;
    let kind = match id {
        ActionId::Compose => {
            let selected = list
                .selected_targets()
                .ok()
                .and_then(|targets| targets.first().map(|target| target.folder));
            let account = new_message_account(
                list.scope(),
                selected,
                &state.mailbox().folders(),
                default_account(state),
            );
            return Some(ComposeRequest::New { account });
        }
        ActionId::EditDraft => {
            return match list.reported() {
                Selected::One(message) => Some(ComposeRequest::ServerDraft(message)),
                _ => None,
            };
        }
        ActionId::ForwardAsAttachment => {
            let messages = match message_for(&list, state.reader().as_ref()) {
                Some(message) => vec![message],
                None => list
                    .selected_targets()
                    .ok()?
                    .into_iter()
                    .map(|target| target.id)
                    .collect(),
            };
            return (!messages.is_empty()).then_some(ComposeRequest::ForwardAsAttachment(messages));
        }
        ActionId::Reply => reply_kind(state),
        ActionId::ReplyAll => ReplyKind::ReplyAll,
        ActionId::Forward => ReplyKind::Forward,
        _ => ReplyKind::Reply,
    };
    let message = message_for(&list, state.reader().as_ref())?;
    Some(ComposeRequest::Reply { message, kind })
}

/// Whom Reply and the quick reply answer: the sender, or everyone with `[reader] reply = "all"`
/// (issue #8).
pub(crate) fn reply_kind(state: &AppState) -> ReplyKind {
    match state.preferences().map(|prefs| prefs.config().reader.reply) {
        Some(DefaultReply::All) => ReplyKind::ReplyAll,
        _ => ReplyKind::Reply,
    }
}

/// The message Reply, Reply All and Forward act on: the selected one, or, once the reader shows
/// its conversation, the one the user is on there.
fn message_for(list: &MessageList, reader: Option<&Reader>) -> Option<MessageId> {
    let Selected::One(selected) = list.reported() else {
        return None;
    };
    match reader {
        Some(reader) if reader.message() == Some(selected) => reader.current_message(),
        _ => Some(selected),
    }
}

/// The account a new message is written from: the one whose folder the list shows; in All
/// Inboxes the selected message's (`selected` is its folder); `None` leaves it to the composer,
/// which takes the first account.
pub(crate) fn compose_account(
    scope: Option<ViewScope>,
    selected: Option<FolderId>,
    folders: &[Folder],
) -> Option<AccountId> {
    let account_of = |id: FolderId| {
        folders
            .iter()
            .find(|folder| folder.id == id)
            .map(|folder| folder.account)
    };
    match scope {
        Some(ViewScope::Folder(folder)) => account_of(folder),
        _ => selected.and_then(account_of),
    }
}

/// The account a new message is written from: the shown account's; in All Inboxes `default`
/// (`[compose] default_account`) when there is one, else as [`compose_account`] has it.
fn new_message_account(
    scope: Option<ViewScope>,
    selected: Option<FolderId>,
    folders: &[Folder],
    default: Option<AccountId>,
) -> Option<AccountId> {
    match (scope, default) {
        (Some(ViewScope::UnifiedInbox), Some(default)) => Some(default),
        _ => compose_account(scope, selected, folders),
    }
}

/// The account `[compose] default_account` names, if the settings are loaded and still list it.
fn default_account(state: &AppState) -> Option<AccountId> {
    let key = state.preferences()?.config().compose.default_account?;
    state
        .mailbox()
        .accounts()
        .into_iter()
        .find(|account| account.key.as_ref() == Some(&key))
        .map(|account| account.id)
}

thread_local! {
    /// Every quick reply Send was asked for while a self-test records, oldest first.
    static QUICK_SENDS: Log<(MessageId, String)> = const { Log::new() };
}

/// Every quick reply Send was asked for while a self-test records (`test_hooks`), oldest first.
#[cfg(feature = "test-hooks")]
pub(crate) fn quick_sends() -> Vec<(MessageId, String)> {
    QUICK_SENDS.with(Log::entries)
}

/// The draft for a quick reply. Only a forward can lack files, so nothing is asked.
async fn prepare_quick(backend: &dyn Backend, request: ComposeRequest) -> Result<Prepared, String> {
    let complete = Box::new(|_| -> Local<bool> { Box::pin(async { true }) });
    let prepared = backend.prepare(request, complete).await?;
    prepared.ok_or_else(|| tr!("composer-error-message-unreadable"))
}

/// The quick reply's Send (M6 phase B): the reply prepared by the compose rules
/// (`ComposeRequest::QuickReply`), saved, and handed to the backend's send, which queues it with
/// Undo send (`outbox::queued`). `false` keeps the text in the box: the window says why. Only the
/// message's id is logged, never the text.
async fn send_quick(app: &SealwaxApplication, message: MessageId, text: String) -> bool {
    tracing::info!(id = message.0, "quick reply send requested");
    if test_hooks::recording() {
        QUICK_SENDS.with(|sends| sends.push((message, text.clone())));
    }
    let backend = composer::backend(app);
    let refuse = |why: &str| {
        let toast = adw::Toast::builder()
            .title(tr!("compose-quick-not-sent", why = why))
            .use_markup(false)
            .timeout(outbox::FAILED_SHOWN.as_secs() as u32)
            .build();
        app.state().show_toast(&toast, false);
        false
    };
    let request = ComposeRequest::QuickReply {
        message,
        text: text.clone(),
        kind: reply_kind(&app.state()),
    };
    let prepared = match prepare_quick(&*backend, request).await {
        Ok(prepared) => prepared,
        Err(why) => return refuse(&why),
    };
    // A reply to encrypted mail goes encrypted too (ADR-032); what stands in the way is said
    // here, before it reaches the outbox.
    if prepared.draft.protection.any() {
        let from = prepared.draft.from.email.clone();
        let configured = prepared
            .senders
            .iter()
            .find(|sender| {
                sender.account == prepared.draft.account
                    && sealwax_domain::address::same(&sender.address.email, &from)
            })
            .and_then(|sender| sender.pgp_key.clone());
        if let Err(problem) = crate::pgp::plan(prepared.draft.clone(), configured).await {
            let _ = backend.discard(prepared.id).await;
            let why = match problem {
                Problem::Choose(_) => tr!("compose-quick-choose-key"),
                problem => tr!(
                    "compose-quick-pgp-problem",
                    problem = crate::pgp::not_sent_reason(&problem, &from).unwrap_or_default()
                ),
            };
            return refuse(&why);
        }
    }
    if let Err(why) = backend.save(prepared.id, prepared.draft.clone()).await {
        let _ = backend.discard(prepared.id).await;
        return refuse(&why);
    }
    outbox::from_quick_reply(prepared.id, message, text);
    match backend.send(prepared.id, prepared.draft).await {
        Ok(()) => true,
        Err(Refusal(why)) => {
            outbox::forget_quick(prepared.id);
            let _ = backend.discard(prepared.id).await;
            refuse(&why)
        }
    }
}

/// The quick reply to `message` was sent with `text`, or wasn't: the window it was sent from may
/// be gone, and the one shown now may have found the same text in its draft.
async fn quick_sent(app: &SealwaxApplication, message: MessageId, text: &str, taken: bool) {
    let keeper = KEEPER.with(|keeper| keeper.borrow().clone());
    if taken && let Some(keeper) = keeper {
        keeper.sent(message, text).await;
    }
    if let Some(reader) = app.state().reader() {
        reader.quick_reply_sent(message, text, taken);
    }
}

/// How long the quick reply's text rests before it is saved as a draft, and the most it waits
/// while the typing goes on (PRD C5: at most 5 s behind the typing).
pub(crate) const QUICK_SAVE_IDLE: Duration = Duration::from_secs(2);
pub(crate) const QUICK_SAVE_AT_MOST: Duration = Duration::from_secs(5);

/// One message's quick reply as a draft.
#[derive(Default)]
struct Kept {
    /// The draft as it was last saved, with its revision; `None` until the first save.
    draft: Option<(DraftId, u64, Draft)>,
    text: String,
    saved: String,
    timer: Option<glib::SourceId>,
    first_unsaved: Option<Instant>,
    busy: bool,
    /// What was last sent from it: not to be found again.
    sent: Option<String>,
}

thread_local! {
    static KEEPER: RefCell<Option<Rc<QuickDrafts>>> = const { RefCell::new(None) };
}

/// Saves what the quick reply to `message` holds now rather than once the typing rests; whether
/// `text` is what its draft holds then.
pub(crate) async fn quick_text_kept(message: MessageId, text: &str) -> bool {
    let keeper = KEEPER.with(|keeper| keeper.borrow().clone());
    match keeper {
        Some(keeper) => {
            keeper.save_now(message).await
                && (keeper.kept.borrow().get(&message)).is_some_and(|entry| entry.saved == text)
        }
        None => false,
    }
}

/// Whether a quick reply's last words aren't in its draft yet.
pub(crate) fn is_quick_unsaved() -> bool {
    let keeper = KEEPER.with(|keeper| keeper.borrow().clone());
    keeper.is_some_and(|keeper| !keeper.unsaved().is_empty())
}

/// Saves what every quick reply holds now; `false` when one couldn't be.
pub(crate) async fn keep_quick_texts() -> bool {
    let Some(keeper) = KEEPER.with(|keeper| keeper.borrow().clone()) else {
        return true;
    };
    let mut kept = true;
    for message in keeper.unsaved() {
        kept &= keeper.save_now(message).await;
    }
    kept
}

/// The quick reply to `message` holds `text` now, as when it is typed (`selftest`).
#[cfg(feature = "test-hooks")]
pub(crate) fn quick_text(message: MessageId, text: &str) {
    KEEPER.with(|keeper| {
        if let Some(keeper) = &*keeper.borrow() {
            keeper.changed(message, text);
        }
    });
}

/// Keeps every quick reply's text as a draft through the composer's backend: prepared once as
/// a reply to its message (`ComposeRequest::QuickReply` with no text yet), saved with the text
/// as its body (the quote comes back when it is sent or opened in a composer, from the compose
/// rules), closed so no composer window reopens it, and discarded when the box empties. After a
/// restart the reader finds it again through the store's newest closed reply draft to the
/// message ([`QuickDrafts::find`]).
struct QuickDrafts {
    app: glib::WeakRef<SealwaxApplication>,
    kept: RefCell<HashMap<MessageId, Kept>>,
}

impl QuickDrafts {
    fn unsaved(&self) -> Vec<MessageId> {
        self.kept
            .borrow()
            .iter()
            .filter(|(_, entry)| entry.busy || entry.text != entry.saved)
            .map(|(message, _)| *message)
            .collect()
    }

    fn changed(self: &Rc<Self>, message: MessageId, text: &str) {
        let mut kept = self.kept.borrow_mut();
        let entry = kept.entry(message).or_default();
        entry.text = text.to_owned();
        if let Some(timer) = entry.timer.take() {
            timer.remove();
        }
        if entry.text == entry.saved && !entry.busy {
            entry.first_unsaved = None;
            return;
        }
        let now = Instant::now();
        let first = *entry.first_unsaved.get_or_insert(now);
        let delay =
            QUICK_SAVE_IDLE.min((first + QUICK_SAVE_AT_MOST).saturating_duration_since(now));
        let weak = Rc::downgrade(self);
        entry.timer = Some(glib::timeout_add_local_once(delay, move || {
            if let Some(keeper) = weak.upgrade() {
                keeper.flush(message);
            }
        }));
    }

    /// Saves what the quick reply holds once no save is running; `false` when it can't be.
    async fn save_now(self: &Rc<Self>, message: MessageId) -> bool {
        loop {
            let busy = {
                let mut kept = self.kept.borrow_mut();
                let Some(entry) = kept.get_mut(&message) else {
                    return false;
                };
                if !entry.busy
                    && let Some(timer) = entry.timer.take()
                {
                    timer.remove();
                }
                entry.busy
            };
            if !busy {
                return self.save(message).await;
            }
            glib::timeout_future(Duration::from_millis(50)).await;
        }
    }

    fn flush(self: &Rc<Self>, message: MessageId) {
        // Now, not when the save runs: the timer that calls this is gone after it.
        if let Some(entry) = self.kept.borrow_mut().get_mut(&message) {
            entry.timer = None;
        }
        let keeper = self.clone();
        glib::spawn_future_local(async move { keeper.save(message).await });
    }

    /// Saves what the quick reply holds, unless a save is running; `false` when it isn't saved.
    /// In a task of its own: whoever waits for it may stop waiting, and it still ends.
    async fn save(self: &Rc<Self>, message: MessageId) -> bool {
        let keeper = self.clone();
        let saved = glib::spawn_future_local(async move { keeper.save_held(message).await });
        saved.await.unwrap_or(false)
    }

    async fn save_held(self: &Rc<Self>, message: MessageId) -> bool {
        let Some(app) = self.app.upgrade() else {
            return false;
        };
        let (text, draft) = {
            let mut kept = self.kept.borrow_mut();
            let Some(entry) = kept.get_mut(&message) else {
                return false;
            };
            if entry.busy {
                return false;
            }
            entry.busy = true;
            (entry.text.clone(), entry.draft.clone())
        };
        let saved = keep(&app, message, &text, draft).await;
        let done = saved.is_ok();
        let again = {
            let mut kept = self.kept.borrow_mut();
            let Some(entry) = kept.get_mut(&message) else {
                return done;
            };
            entry.busy = false;
            if let Ok(draft) = saved {
                entry.draft = draft;
                entry.saved = text;
                entry.first_unsaved = None;
            }
            (entry.text != entry.saved).then(|| entry.text.clone())
        };
        if let Some(text) = again {
            self.changed(message, &text);
        }
        done
    }

    /// The quick reply to `message` was sent with `text`: the draft that kept it goes, unless it
    /// holds something else by now.
    async fn sent(self: &Rc<Self>, message: MessageId, text: &str) {
        if !self.kept.borrow().contains_key(&message) {
            self.find(message).await;
        }
        let holds = {
            let mut kept = self.kept.borrow_mut();
            let entry = kept.entry(message).or_default();
            entry.sent = Some(text.to_owned());
            entry.text == text
        };
        if holds {
            self.changed(message, "");
        }
    }

    /// What the quick reply held for `message` before this session: the text of its draft,
    /// when the draft's body is the quick reply's plain text.
    fn find(self: &Rc<Self>, message: MessageId) -> crate::reader::Local<Option<String>> {
        let known = self.kept.borrow().contains_key(&message);
        let reply = self.app.upgrade().filter(|_| !known).and_then(|app| {
            app.state()
                .mailbox()
                .store()
                .map(|store| store.reply_draft(message))
        });
        let keeper = self.clone();
        Box::pin(async move {
            let stored = reply?.recv().await.ok().flatten()?;
            let text = typed_text(&stored.draft.html)?;
            let mut kept = keeper.kept.borrow_mut();
            let entry = kept.entry(message).or_default();
            if entry.sent.as_ref() == Some(&text) {
                return None;
            }
            if entry.draft.is_none() && entry.text.is_empty() {
                entry.draft = Some((stored.id, stored.revision, stored.draft));
                entry.text = text.clone();
                entry.saved = text.clone();
            }
            Some(text)
        })
    }
}

/// Saves `text` as the quick reply's draft for `message`; empty, discards it. A draft that was
/// opened in a composer, sent or discarded since is left as it is, and the text goes into a new
/// one. The draft after it, or `Err` when the backend refused (the text stays in memory and is
/// saved again on the next change).
async fn keep(
    app: &SealwaxApplication,
    message: MessageId,
    text: &str,
    draft: Option<(DraftId, u64, Draft)>,
) -> Result<Option<(DraftId, u64, Draft)>, ()> {
    let backend = composer::backend(app);
    if text.trim().is_empty() {
        if let Some((id, at, _)) = draft {
            backend.drop_quick(id, at).await.map_err(|_| ())?;
        }
        return Ok(None);
    }
    let html = sealwax_domain::compose::text::to_html(text);
    let failed = |_| tracing::warn!(id = message.0, "the quick reply's draft couldn't be saved");
    if let Some((id, at, mut body)) = draft {
        body.html.clone_from(&html);
        let kept = backend.keep_quick(id, Some(at), body.clone()).await;
        if let Some(revision) = kept.map_err(failed)? {
            return Ok(Some((id, revision, body)));
        }
    }
    let request = ComposeRequest::QuickReply {
        message,
        text: String::new(),
        kind: reply_kind(&app.state()),
    };
    let prepared = prepare_quick(&*backend, request).await.map_err(|_| {
        tracing::warn!(id = message.0, "the quick reply's draft couldn't be made");
    })?;
    let mut body = prepared.draft;
    body.html = html;
    let kept = backend.keep_quick(prepared.id, None, body.clone()).await;
    let revision = kept.map_err(failed)?.ok_or(())?;
    Ok(Some((prepared.id, revision, body)))
}

/// The plain text of a body that is nothing but the editor's lines (`compose::text::to_html`'s
/// output); `None` for anything else (formatting, a quote, a signature).
pub(crate) fn typed_text(html: &str) -> Option<String> {
    let mut lines = Vec::new();
    let mut rest = html;
    while !rest.is_empty() {
        let inner = rest.strip_prefix("<div>")?;
        let end = inner.find("</div>")?;
        let line = &inner[..end];
        rest = &inner[end + "</div>".len()..];
        if line == "<br>" {
            lines.push(String::new());
            continue;
        }
        if line.contains('<') {
            return None;
        }
        lines.push(
            line.replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&#39;", "'")
                .replace("&nbsp;", " ")
                .replace("&amp;", "&"),
        );
    }
    let text = lines.join("\n");
    (sealwax_domain::compose::text::to_html(&text) == html).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(id: i64, account: i64, role: FolderRole) -> Folder {
        Folder {
            id: FolderId(id),
            account: AccountId(account),
            name: format!("{role:?}"),
            delimiter: Some('/'),
            role,
            selectable: true,
            inferiors: true,
            total: 0,
            unread: 0,
        }
    }

    #[test]
    fn a_quick_replys_draft_gives_its_text_back_and_nothing_else() {
        use sealwax_domain::compose::text::to_html;
        for text in [
            "See you Friday!",
            "Two lines\n\nand a gap",
            "  indented <b> & \"quoted\" 'text'",
            "æøå 😀",
        ] {
            assert_eq!(typed_text(&to_html(text)).as_deref(), Some(text), "{text}");
        }
        assert_eq!(typed_text("<div><b>bold</b></div>"), None);
        assert_eq!(
            typed_text("<div>Hi</div><div><br></div><blockquote type=\"cite\">x</blockquote>"),
            None
        );
        assert_eq!(typed_text("<p>Hi</p>"), None);
        assert_eq!(typed_text("<div>a</div>trailing"), None);
    }

    #[test]
    fn a_replys_own_addresses_are_its_accounts_and_its_identities() {
        let text = |key: &str| {
            format!(
                "[[account]]\nkey = \"{key}\"\nname = \"{key}\"\n\
                 address = \"{key}@example.test\"\n\
                 [account.imap]\nhost = \"imap.example.test\"\n\
                 [account.smtp]\nhost = \"smtp.example.test\"\n\
                 [[account.identity]]\nname = \"Help\"\naddress = \"help-{key}@example.test\"\n"
            )
        };
        let file = format!("{}{}", text("work"), text("home"));
        let settings = sealwax_domain::accounts_file::parse(&file).unwrap();
        let account = |id, key: &str| Account {
            id: AccountId(id),
            name: key.into(),
            address: format!("{key}@example.test"),
            key: Some(sealwax_domain::account::AccountKey::parse(key).unwrap()),
        };
        let accounts = [account(1, "work"), account(2, "home")];
        assert_eq!(
            own_addresses(Some(AccountId(2)), &accounts, &settings),
            ["home@example.test", "help-home@example.test"]
        );
        assert!(own_addresses(None, &accounts, &settings).is_empty());
    }

    #[test]
    fn compose_writes_from_the_account_shown() {
        let folders = [
            folder(1, 1, FolderRole::Inbox),
            folder(2, 1, FolderRole::Drafts),
            folder(3, 2, FolderRole::Inbox),
        ];
        let one = Some(ViewScope::Folder(FolderId(3)));
        assert_eq!(compose_account(one, None, &folders), Some(AccountId(2)));
        assert_eq!(
            compose_account(one, Some(FolderId(1)), &folders),
            Some(AccountId(2))
        );
        let all = Some(ViewScope::UnifiedInbox);
        assert_eq!(
            compose_account(all, Some(FolderId(3)), &folders),
            Some(AccountId(2))
        );
        assert_eq!(compose_account(all, None, &folders), None);
        assert_eq!(compose_account(None, None, &folders), None);
        let gone = Some(ViewScope::Folder(FolderId(9)));
        assert_eq!(compose_account(gone, None, &folders), None);
    }

    #[test]
    fn a_default_account_decides_in_all_inboxes_only() {
        let folders = [
            folder(1, 1, FolderRole::Inbox),
            folder(3, 2, FolderRole::Inbox),
        ];
        let default = Some(AccountId(1));
        let all = Some(ViewScope::UnifiedInbox);
        for selected in [None, Some(FolderId(1)), Some(FolderId(3))] {
            assert_eq!(
                new_message_account(all, selected, &folders, default),
                Some(AccountId(1))
            );
        }
        assert_eq!(
            new_message_account(all, Some(FolderId(3)), &folders, None),
            Some(AccountId(2))
        );
        let one = Some(ViewScope::Folder(FolderId(3)));
        assert_eq!(
            new_message_account(one, None, &folders, default),
            Some(AccountId(2))
        );
    }
}
