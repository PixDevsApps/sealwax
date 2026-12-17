//! The composer's backend on the real store, engine and compose rules (M6 phase B): drafts in
//! the store's drafts table (schema v9), saved with `open` so they reopen after a crash;
//! replies, forwards and quick replies planned by `compose::reply` from the original's raw
//! bytes (downloaded through the engine when the store doesn't hold them), their inline images
//! and a forward's attachments copied into the blob store; Edit Draft through the store or
//! `compose::stored`; sending through the outbox with the undo window; suggestions from the
//! store's contacts; and the account's submission limit from the engine.
//!
//! Every store call is a request answered on the GTK thread; parsing originals, copying parts
//! and deleting blobs run on worker threads (`gio::spawn_blocking`). Nothing here logs mail.

use super::ComposeRequest;
use super::backend::{AskLacking, Backend, Kept, Local, Prepared, Refusal, Sender, Suggestion};
use super::editor::InlineImage;
use crate::application::AppState;
use crate::engine_link::EngineLink;
use crate::mailbox;
use gtk4::{gio, glib};
use sealwax_domain::address::is_sendable;
use sealwax_domain::attachment::{eml_file_name, safe_file_name};
use sealwax_domain::account::{AccountSettings, Identity, PgpSettings};
use sealwax_domain::compose::protect::{self, Protection};
use sealwax_domain::compose::reply::{self, Original};
use sealwax_domain::compose::{self, Draft, DraftPart, ReplyKind, identity, ids, mime, stored};
use sealwax_domain::model::{Account, AccountId, Address, BlobKey, DraftId, MessageId};
use sealwax_domain::reading::{self, Encryption, SignatureKind};
use sealwax_engine::api::{Command, Event};
use sealwax_infrastructure::blobs::BlobStore;
use sealwax_infrastructure::signatures;
use sealwax_infrastructure::store::{
    BodyState, DraftSaved, SaveDraft, SendQueued, Store, StoredDraft,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::time::Duration;

/// The undo window before a queued message goes (triage's 7 s; accepted at the M6 gate).
pub(crate) const UNDO_SEND_MS: i64 = 7_000;
/// How long a reply waits for the engine to download the message it answers.
pub(crate) const DOWNLOAD_WAIT: Duration = Duration::from_secs(30);
/// How long the size check waits for the engine's answer about the submission limit.
pub(crate) const LIMIT_WAIT: Duration = Duration::from_secs(5);
/// Suggestions asked of the store.
const SUGGESTIONS: u32 = 8;

/// Unix milliseconds now.
pub(crate) fn now_ms() -> i64 {
    glib::real_time() / 1_000
}

/// 16 bytes from the operating system, for Message-IDs and Content-IDs.
pub(crate) fn random() -> [u8; 16] {
    let mut bytes = [0u8; 16];
    if getrandom::fill(&mut bytes).is_err() {
        // The kernel always answers on Linux; the clock and the process keep ids distinct.
        let mixed = (glib::real_time() as u128) << 32 | u128::from(std::process::id());
        bytes = mixed.to_le_bytes();
    }
    bytes
}

/// A fresh Message-ID on `sender`'s domain.
pub(crate) fn message_id(sender: &str) -> String {
    ids::message_id(sender, random())
        .unwrap_or_else(|| format!("{}@sealwax.invalid", ids::uuid(random())))
}

/// The account's senders: its own address first, then its identities (`accounts.toml`); a
/// local account that no file lists sends as its own address.
pub(crate) fn senders(account: &Account, settings: &[AccountSettings]) -> Vec<Identity> {
    match account
        .key
        .as_ref()
        .and_then(|key| settings.iter().find(|settings| &settings.key == key))
    {
        Some(settings) => identity::senders(settings),
        None => vec![Identity {
            name: account.name.clone(),
            address: account.address.clone(),
            signature: None,
            signature_html: None,
        }],
    }
}

/// The senders the From chip offers: other accounts' addresses that Sealwax can't send from
/// are left out (ADR-007, no SMTPUTF8); the draft's own account's stay, so its From is always
/// there, and Send says why it can't go.
fn offered(chips: Vec<Sender>, own: AccountId) -> Vec<Sender> {
    chips
        .into_iter()
        .filter(|chip| chip.account == own || is_sendable(&chip.address.email))
        .collect()
}

/// The chips of `account`'s `senders`; `pgp` its settings, whose key signs for its own
/// address (the first sender) only.
fn chips(account: AccountId, senders: &[Identity], pgp: &PgpSettings) -> Vec<Sender> {
    senders
        .iter()
        .enumerate()
        .map(|(at, identity)| Sender {
            account,
            label: identity.name.clone(),
            address: identity::from_address(identity),
            signature: identity.signature.clone(),
            signature_html: identity.signature_html.clone(),
            pgp_key: pgp.key.clone().filter(|_| at == 0),
        })
        .collect()
}

/// The composer's backend on the store and the engine.
pub(crate) struct StoreBackend {
    state: Weak<AppState>,
    /// Submission limits the engine reported, per account.
    limits: Rc<RefCell<HashMap<AccountId, Option<u64>>>>,
    /// Self-tests: the limit every account reports instead of asking the engine.
    limit_override: Cell<Option<Option<u64>>>,
    /// The account of each draft this process opened, for `DraftsChanged`.
    accounts: Rc<RefCell<HashMap<DraftId, AccountId>>>,
}

impl StoreBackend {
    pub(crate) fn new(state: &Rc<AppState>) -> Rc<Self> {
        Rc::new(Self {
            state: Rc::downgrade(state),
            limits: Rc::default(),
            limit_override: Cell::new(None),
            accounts: Rc::default(),
        })
    }

    /// Self-tests: every account's limit is `limit` from now on.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn set_limit(&self, limit: Option<u64>) {
        self.limit_override.set(Some(limit));
    }

    fn engine(&self) -> Option<EngineLink> {
        self.state.upgrade().map(|state| state.engine())
    }

    /// Records that draft `id` is `account`'s now; the account it left, if it moved (issue #7),
    /// is told to delete its copy at once.
    fn moved_to(&self, id: DraftId, account: AccountId) -> Option<AccountId> {
        self.accounts
            .borrow_mut()
            .insert(id, account)
            .filter(|left| *left != account)
    }
}

/// The account a draft left gets `DraftsChanged`, so its Drafts-folder copy goes now.
fn tell_left(engine: Option<EngineLink>, left: Option<AccountId>) {
    if let (Some(engine), Some(account)) = (engine, left) {
        let _ = engine.send(Command::DraftsChanged { account });
    }
}

/// What prepare needs from the app, read on the GTK thread before the first await.
struct Context {
    state: Weak<AppState>,
    settings: Vec<AccountSettings>,
}

impl Context {
    fn state(&self) -> Result<Rc<AppState>, String> {
        self.state
            .upgrade()
            .ok_or_else(|| tr!("composer-error-quitting"))
    }

    fn store(&self) -> Result<Arc<Store>, String> {
        self.state()?
            .mailbox()
            .shared_store()
            .ok_or_else(|| tr!("composer-error-store-closed"))
    }

    fn blobs(&self) -> Result<BlobStore, String> {
        self.state()?
            .mailbox()
            .blobs()
            .ok_or_else(|| tr!("composer-error-store-closed"))
    }

    fn account(&self, id: Option<AccountId>) -> Result<Account, String> {
        let accounts = self.state()?.mailbox().accounts();
        id.and_then(|id| accounts.iter().find(|account| account.id == id))
            .or_else(|| accounts.first())
            .cloned()
            .ok_or_else(|| tr!("composer-error-no-account"))
    }

    fn senders(&self, account: &Account) -> Vec<Identity> {
        senders(account, &self.settings)
    }

    /// The account's PGP settings (`accounts.toml`); none for an account no file lists.
    fn pgp(&self, account: &Account) -> PgpSettings {
        account
            .key
            .as_ref()
            .and_then(|key| self.settings.iter().find(|settings| &settings.key == key))
            .map(|settings| settings.pgp.clone())
            .unwrap_or_default()
    }

    /// What a new message from `account` starts with: its Sign and Encrypt defaults.
    fn protection(&self, account: &Account) -> Protection {
        let pgp = self.pgp(account);
        Protection {
            sign: pgp.sign,
            encrypt: pgp.encrypt,
            picked: Vec::new(),
        }
    }

    /// Who a draft of `account` can be sent as: every account that sends, in the sidebar's
    /// order, each its own address then its identities (issue #7). An account no settings file
    /// lists has no server, so it sends nothing, unless it is the draft's own; see [`offered`]
    /// for addresses Sealwax can't send from.
    fn all_senders(&self, account: &Account) -> Result<Vec<Sender>, String> {
        let chips = self
            .state()?
            .mailbox()
            .accounts()
            .iter()
            .filter(|known| known.key.is_some() || known.id == account.id)
            .flat_map(|known| chips(known.id, &self.senders(known), &self.pgp(known)))
            .collect();
        Ok(offered(chips, account.id))
    }

    /// The account a stored message belongs to.
    async fn account_of(&self, message: MessageId) -> Result<Account, String> {
        let detail = self
            .store()?
            .message(message)
            .recv()
            .await
            .map_err(|_| tr!("composer-error-message-unreadable"))?
            .value
            .ok_or_else(|| tr!("composer-error-message-gone"))?;
        let folder = self
            .state()?
            .mailbox()
            .folder(detail.summary.folder)
            .ok_or_else(|| tr!("composer-error-folder-gone"))?;
        self.account(Some(folder.account))
    }

    /// A new draft in the store, open in a window.
    async fn create(&self, draft: Draft) -> Result<DraftId, String> {
        let saved = self
            .store()?
            .save_draft(SaveDraft {
                id: None,
                draft,
                open: true,
                now: now_ms(),
            })
            .recv()
            .await
            .map_err(|_| tr!("composer-error-draft-unsaved"))?;
        match saved {
            DraftSaved::Saved { id, .. } => Ok(id),
            _ => Err(tr!("composer-error-draft-unsaved")),
        }
    }

    /// What the store holds of `message`.
    async fn body_state(&self, message: MessageId) -> Result<BodyState, String> {
        self.store()?
            .body_targets(vec![message])
            .recv()
            .await
            .map_err(|_| tr!("composer-error-message-unreadable"))?
            .pop()
            .map(|target| target.body_state)
            .ok_or_else(|| tr!("composer-error-message-gone"))
    }

    /// The raw message `message` as the server has it: from the blob store, after the engine
    /// downloads its body if the store has none, or whole from the server when the store
    /// keeps only its text parts, unless `want` is [`Want::Text`] (a reply, which needs no
    /// attachments, gets its inline images one by one: [`Self::fetch_parts`]). Offline, a
    /// message stored as its text parts is that copy, except for [`Want::Exact`]. The second
    /// value says whether it is whole; an error says why it couldn't be had.
    async fn original(&self, message: MessageId, want: Want) -> Result<(Vec<u8>, bool), String> {
        let store = self.store()?;
        let engine = self.state()?.engine();
        if matches!(
            self.body_state(message).await?,
            BodyState::Headers | BodyState::Partial
        ) {
            let fetched = ask(
                &engine,
                Command::FetchBodies {
                    messages: vec![message],
                },
                move |event| match event {
                    Event::BodyFetched {
                        message: answered,
                        result,
                    } if *answered == message => Some(result.is_ok()),
                    _ => None,
                },
                DOWNLOAD_WAIT,
            )
            .await;
            if fetched != Some(true) {
                return Err(tr!("composer-error-download-failed"));
            }
        }
        // A large message's download keeps its text parts only.
        let whole = self.body_state(message).await? == BodyState::Full;
        if want != Want::Text && !whole {
            let fetched = ask(
                &engine,
                Command::FetchOriginal { message },
                move |event| match event {
                    Event::OriginalFetched {
                        message: answered,
                        result,
                    } if *answered == message => Some(result.clone()),
                    _ => None,
                },
                DOWNLOAD_WAIT,
            )
            .await;
            if let Some(Ok(original)) = fetched {
                return Ok((original.0, true));
            }
            if want == Want::Exact {
                return Err(tr!("composer-error-download-failed"));
            }
            // Without the server, the stored text parts still make the quote; the forward says
            // which parts it lacks.
        }
        store
            .raw_message(message)
            .recv()
            .await
            .ok()
            .flatten()
            .map(|raw| (raw, whole))
            .ok_or_else(|| tr!("composer-error-message-unreadable"))
    }

    /// The bytes of `parts` of `message`, from [`crate::part_cache`] (the reader keeps the
    /// images it showed) or each downloaded by itself, all at once: `None` for a part the
    /// engine couldn't get.
    async fn fetch_parts(&self, message: MessageId, parts: &[u32]) -> Vec<Option<Vec<u8>>> {
        let Ok(state) = self.state() else {
            return vec![None; parts.len()];
        };
        let engine = state.engine();
        let fetches: Vec<_> = parts
            .iter()
            .map(|&part| {
                let engine = engine.clone();
                glib::spawn_future_local(async move {
                    if let Some(data) = crate::part_cache::get(message, part) {
                        return Some(data);
                    }
                    let data = ask(
                        &engine,
                        Command::FetchPart { message, part },
                        move |event| match event {
                            Event::PartFetched {
                                message: answered,
                                part: index,
                                result,
                            } if *answered == message && *index == part => {
                                Some(result.as_ref().ok().map(|fetched| fetched.data.clone()))
                            }
                            _ => None,
                        },
                        DOWNLOAD_WAIT,
                    )
                    .await
                    .flatten()?;
                    crate::part_cache::put(message, part, &data);
                    Some(data)
                })
            })
            .collect();
        let mut fetched = Vec::with_capacity(fetches.len());
        for fetch in fetches {
            fetched.push(fetch.await.ok().flatten());
        }
        fetched
    }
}

/// Sends `command` and waits at most `limit` for the first event `pick` takes; `None` when
/// no engine is connected or it didn't answer in time.
async fn ask<T: 'static>(
    engine: &EngineLink,
    command: Command,
    pick: impl Fn(&Event) -> Option<T> + 'static,
    limit: Duration,
) -> Option<T> {
    let (sender, receiver) = async_channel::bounded(1);
    let _subscription = engine.subscribe_reply(move |event| {
        if let Some(value) = pick(event) {
            let _ = sender.try_send(value);
        }
    });
    engine.send(command).ok()?;
    mailbox::with_timeout(receiver.recv(), limit).await?.ok()
}

/// Copies `parts` of `raw` into the blob store, in order; `None` for a part whose bytes the
/// message doesn't hold (a copy stored as its text parts). Runs off the GTK thread.
fn copy_parts(
    blobs: &BlobStore,
    raw: &[u8],
    whole: bool,
    parts: &[sealwax_domain::model::Attachment],
) -> std::io::Result<Vec<Option<DraftPart>>> {
    parts
        .iter()
        .map(|part| {
            sealwax_domain::message::part(raw, part.part)
                .filter(|found| whole || !found.data.is_empty())
                .map(|found| store_part(blobs, part, &found.data))
                .transpose()
        })
        .collect()
}

/// `data`, the bytes of `part`, in the blob store as a draft's part.
fn store_part(
    blobs: &BlobStore,
    part: &sealwax_domain::model::Attachment,
    data: &[u8],
) -> std::io::Result<DraftPart> {
    let mut draft_part = reply::draft_part(part, blobs.put(data)?);
    draft_part.size = data.len() as u64;
    Ok(draft_part)
}

fn title(kind: ReplyKind) -> String {
    match kind {
        ReplyKind::Reply => tr!("composer-title-reply"),
        ReplyKind::ReplyAll => tr!("composer-title-reply-all"),
        ReplyKind::Forward => tr!("composer-title-forward"),
    }
}

async fn prepare(
    context: Context,
    request: ComposeRequest,
    ask: AskLacking,
) -> Result<Option<Prepared>, String> {
    let mut restored = false;
    let mut lacking = Vec::new();
    let fresh = !matches!(
        request,
        ComposeRequest::Draft(_) | ComposeRequest::ServerDraft(_)
    );
    let state = context.state()?;
    state.mailbox().wait_ready().await;
    let (account, draft, title, id) = match request {
        ComposeRequest::New { account } => {
            let account = context.account(account)?;
            let sender = context.senders(&account).remove(0);
            let mut draft = compose::new_draft(account.id, &sender, message_id(&sender.address));
            draft.protection = context.protection(&account);
            (account, draft, tr!("composer-new-message"), None)
        }
        ComposeRequest::Mailto(mailto) => {
            let account = context.account(None)?;
            let sender = context.senders(&account).remove(0);
            let mut draft = compose::new_draft(account.id, &sender, message_id(&sender.address));
            mailto.fill(&mut draft);
            draft.protection = context.protection(&account);
            (account, draft, tr!("composer-new-message"), None)
        }
        ComposeRequest::Reply { message, kind } => {
            let account = context.account_of(message).await?;
            let (draft, names) = answer(&context, &account, message, kind, "").await?;
            lacking = names;
            (account, draft, title(kind), None)
        }
        ComposeRequest::QuickReply {
            message,
            text,
            kind,
        } => {
            let account = context.account_of(message).await?;
            let typed = compose::text::to_html(&text);
            let (draft, _) = answer(&context, &account, message, kind, &typed).await?;
            (account, draft, title(kind), None)
        }
        ComposeRequest::ForwardAsAttachment(messages) => {
            let first = *messages.first().ok_or_else(|| tr!("composer-error-no-forward"))?;
            let account = context.account_of(first).await?;
            let mut draft = forward_as_attachment(&context, &account, &messages).await?;
            draft.protection = context.protection(&account);
            (account, draft, tr!("composer-title-forward"), None)
        }
        ComposeRequest::Draft(id) => {
            let (account, stored) = open_stored(&context, id).await?;
            restored = stored.restored;
            (account, stored.draft, tr!("composer-title-draft"), Some(id))
        }
        ComposeRequest::ServerDraft(message) => {
            let store = context.store()?;
            let mine = store
                .draft_for_message(message)
                .recv()
                .await
                .map_err(|_| tr!("composer-error-draft-unreadable"))?;
            match mine {
                Some(id) => {
                    let (account, stored) = open_stored(&context, id).await?;
                    restored = stored.restored;
                    (account, stored.draft, tr!("composer-title-draft"), Some(id))
                }
                None => {
                    let account = context.account_of(message).await?;
                    let draft = server_draft(&context, &account, message).await?;
                    (account, draft, tr!("composer-title-draft"), None)
                }
            }
        }
    };
    if !lacking.is_empty() && !ask(lacking).await {
        return Ok(None);
    }
    let id = match id {
        Some(id) => id,
        None => context.create(draft.clone()).await?,
    };
    let senders = context.all_senders(&account)?;
    Ok(Some(Prepared {
        id,
        draft,
        senders,
        title,
        fresh,
        restored,
    }))
}

/// Draft `id` for a window to show, marked open in the step that reads it
/// (`Store::open_draft`), and its account. One being sent isn't opened.
async fn open_stored(context: &Context, id: DraftId) -> Result<(Account, StoredDraft), String> {
    let mut stored = context
        .store()?
        .open_draft(id)
        .recv()
        .await
        .map_err(|_| tr!("composer-error-draft-unreadable"))?
        .ok_or_else(|| tr!("composer-error-draft-gone"))?;
    if stored.send.is_some() {
        return Err(tr!("composer-error-draft-sending"));
    }
    let account = context.account(Some(stored.draft.account))?;
    stored.draft = know_signature(context, &account, stored.draft).await;
    Ok((account, stored))
}

/// A forward saved until 1.8.1 doesn't tell the hidden part of its designed signature from a
/// file of the forwarded message. The part is the signature when it holds what the sender's
/// signature file makes today and its images are the draft's; anything else stays a file.
async fn know_signature(context: &Context, account: &Account, mut draft: Draft) -> Draft {
    let signature = untold_signature(context, account, &draft).await;
    for (at, part) in draft.parts.iter_mut().enumerate() {
        if part.mime_type == identity::UNTOLD_SIGNATURE_TYPE {
            part.mime_type = match signature == Some(at) {
                true => identity::STYLED_SIGNATURE_TYPE.to_owned(),
                false => identity::file_type(&part.mime_type).to_owned(),
            };
        }
    }
    draft
}

/// Which of the parts that may be `draft`'s hidden signature is it.
async fn untold_signature(context: &Context, account: &Account, draft: &Draft) -> Option<usize> {
    let known = |part: &DraftPart| identity::is_styled_signature(draft, part);
    if draft.parts.iter().any(known) {
        return None;
    }
    let candidate = |part: &DraftPart| {
        part.content_id.is_none()
            && part.name == identity::STYLED_SIGNATURE_NAME
            && part.mime_type == identity::UNTOLD_SIGNATURE_TYPE
    };
    let candidates: Vec<(usize, BlobKey)> = draft
        .parts
        .iter()
        .enumerate()
        .filter(|(_, part)| candidate(part))
        .map(|(at, part)| (at, part.blob))
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let images: Vec<String> = draft
        .parts
        .iter()
        .filter_map(|part| part.content_id.clone())
        .collect();
    let path = context
        .senders(account)
        .into_iter()
        .find(|sender| sealwax_domain::address::same(&sender.address, &draft.from.email))
        .and_then(|sender| sender.signature_html);
    let (Some(path), Ok(state), Ok(blobs)) = (path, context.state(), context.blobs()) else {
        return None;
    };
    let dir = signatures::dir(&state.config().dirs.config);
    let found = gio::spawn_blocking(move || {
        candidates.into_iter().find(|(_, key)| {
            let html = blobs.get(key).ok();
            html.and_then(|data| String::from_utf8(data).ok())
                .is_some_and(|html| {
                    signatures::content_ids(&html)
                        .iter()
                        .all(|id| images.iter().any(|image| image == id))
                        && signatures::is_styled_html(&dir, &path, &html)
                })
        })
    });
    found.await.ok().flatten().map(|(at, _)| at)
}

/// A reply, reply all, forward or quick reply to `message`, `typed` above the quote, and the
/// names of the attachments a forward should have and couldn't get.
async fn answer(
    context: &Context,
    account: &Account,
    message: MessageId,
    kind: ReplyKind,
    typed: &str,
) -> Result<(Draft, Vec<String>), String> {
    let want = match kind {
        ReplyKind::Forward => Want::Whole,
        ReplyKind::Reply | ReplyKind::ReplyAll => Want::Text,
    };
    let (raw, whole) = context.original(message, want).await?;
    let blobs = context.blobs()?;
    let senders = context.senders(account);
    let worker = blobs.clone();
    let planned = gio::spawn_blocking(move || {
        let original = Original::parse(&raw);
        let planned = reply::plan(&original, kind, &senders);
        let parts = copy_parts(&worker, &raw, whole, &planned.parts);
        let inspected = reading::inspect(&raw);
        let encrypted = matches!(
            inspected.encrypted,
            Some(Encryption::PgpMime | Encryption::InlinePgp)
        );
        let signed = matches!(
            inspected.signed,
            Some(SignatureKind::PgpMime | SignatureKind::InlinePgp)
        );
        (planned, parts, encrypted, signed)
    })
    .await
    .map_err(|_| tr!("composer-error-message-unreadable"))?;
    let (planned, parts, encrypted, signed) = planned;
    let unsaved = |_| tr!("composer-error-files-unsaved");
    let mut parts = parts.map_err(unsaved)?;
    let defaults = context.protection(account);
    let protection = match kind {
        ReplyKind::Reply | ReplyKind::ReplyAll => protect::for_reply(&defaults, encrypted, signed),
        ReplyKind::Forward => defaults,
    };
    let missing: Vec<usize> = (0..parts.len()).filter(|&at| parts[at].is_none()).collect();
    if !missing.is_empty() {
        let indexes: Vec<u32> = missing.iter().map(|&at| planned.parts[at].part).collect();
        let fetched = context.fetch_parts(message, &indexes).await;
        let wanted: Vec<_> = missing
            .iter()
            .zip(fetched)
            .filter_map(|(&at, data)| Some((at, planned.parts[at].clone(), data?)))
            .collect();
        let stored = gio::spawn_blocking(move || {
            wanted
                .into_iter()
                .map(|(at, part, data)| Ok((at, store_part(&blobs, &part, &data)?)))
                .collect::<std::io::Result<Vec<_>>>()
        })
        .await
        .map_err(|_| tr!("composer-error-message-unreadable"))?
        .map_err(unsaved)?;
        for (at, part) in stored {
            parts[at] = Some(part);
        }
    }
    let lacking = match kind {
        ReplyKind::Forward => planned
            .parts
            .iter()
            .zip(&parts)
            .filter(|(_, part)| part.is_none())
            .map(|(part, _)| safe_file_name(part.name.as_deref(), &part.mime_type))
            .collect(),
        ReplyKind::Reply | ReplyKind::ReplyAll => Vec::new(),
    };
    let id = message_id(&planned.sender.address);
    let parts = parts.into_iter().flatten().collect();
    let mut draft = planned.draft(account.id, message, id, typed, parts);
    draft.protection = protection;
    Ok((draft, lacking))
}

/// A new message from `account` with each of `messages` attached whole as a `message/rfc822`
/// part named after its subject; the subject is the first's with "Fwd:", and how many more.
/// Only the server's original is attached, never the copy kept as its text parts.
async fn forward_as_attachment(
    context: &Context,
    account: &Account,
    messages: &[MessageId],
) -> Result<Draft, String> {
    let blobs = context.blobs()?;
    let mut parts = Vec::with_capacity(messages.len());
    let mut first_subject = None;
    for &message in messages {
        let (raw, _) = context.original(message, Want::Exact).await?;
        let worker = blobs.clone();
        let stored = gio::spawn_blocking(move || {
            let subject = Original::parse(&raw).headers.subject;
            let blob = worker.put(&raw).ok()?;
            Some((subject, blob, raw.len() as u64))
        })
        .await
        .ok()
        .flatten()
        .ok_or_else(|| tr!("composer-error-attach-message"))?;
        let (subject, blob, size) = stored;
        parts.push(DraftPart {
            name: eml_file_name(&subject),
            mime_type: "message/rfc822".to_owned(),
            size,
            blob,
            content_id: None,
        });
        first_subject.get_or_insert(subject);
    }
    let sender = context.senders(account).remove(0);
    let mut draft = compose::new_draft(account.id, &sender, message_id(&sender.address));
    draft.subject = reply::forward_subjects(first_subject.as_deref().unwrap_or(""), parts.len());
    draft.parts = parts;
    Ok(draft)
}

/// What [`Context::original`] has to give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Want {
    /// The text parts will do: a reply.
    Text,
    /// The whole message, or offline the copy kept as its text parts: a forward.
    Whole,
    /// The server's original, nothing else: Forward as Attachment, and a draft written
    /// elsewhere, since its edited copy replaces it on the server.
    Exact,
}

/// A Drafts-folder message written elsewhere, as a new local draft.
async fn server_draft(
    context: &Context,
    account: &Account,
    message: MessageId,
) -> Result<Draft, String> {
    let (raw, _) = context.original(message, Want::Exact).await?;
    let blobs = context.blobs()?;
    let parsed = gio::spawn_blocking(move || {
        let Some(stored) = stored::parse(&raw) else {
            return Err(tr!("composer-error-not-a-draft"));
        };
        // Every one of them, empty files too: the draft made here replaces the message.
        let parts: Vec<DraftPart> = stored
            .parts
            .iter()
            .map(|part| blobs.put(&part.data).map(|blob| part.draft_part(blob)))
            .collect::<std::io::Result<_>>()
            .map_err(|_| tr!("composer-error-draft-unreadable"))?;
        Ok((stored, parts))
    })
    .await
    .map_err(|_| tr!("composer-error-draft-unreadable"))?;
    let (stored, parts) = parsed?;
    let senders = context.senders(account);
    let from = stored
        .from
        .as_ref()
        .filter(|from| identity::is_own(&senders, &from.email))
        .cloned()
        .unwrap_or_else(|| identity::from_address(&senders[0]));
    let id = stored
        .message_id
        .clone()
        .filter(|id| same_domain(id, &from.email))
        .unwrap_or_else(|| message_id(&from.email));
    Ok(stored.draft(account.id, from, id, parts))
}

/// Whether Message-ID `id` is on `sender`'s domain (the builder refuses one that isn't).
pub(crate) fn same_domain(id: &str, sender: &str) -> bool {
    match (
        id.rsplit_once('@')
            .map(|(_, domain)| domain.to_ascii_lowercase()),
        ids::ascii_domain(sender),
    ) {
        (Some(id_domain), Some(sender_domain)) => id_domain == sender_domain,
        _ => false,
    }
}

impl StoreBackend {
    fn discard_at(&self, id: DraftId, at: Option<u64>) -> Local<Result<(), String>> {
        let state = self.state.upgrade();
        let store = state
            .as_ref()
            .and_then(|state| state.mailbox().shared_store());
        let blobs = state.as_ref().and_then(|state| state.mailbox().blobs());
        let engine = state.as_ref().map(|state| state.engine());
        Box::pin(async move {
            let store = store.ok_or("the mail store isn't open")?;
            let discarded = match at {
                Some(at) => store.discard_draft_at(id, at),
                None => store.discard_draft(id),
            };
            let discarded = discarded
                .recv()
                .await
                .map_err(|_| "the store failed".to_owned())?;
            if discarded.refused.is_some() {
                return Err("it is being sent".to_owned());
            }
            if let Some(blobs) = blobs
                && !discarded.orphaned_blobs.is_empty()
            {
                let orphaned = discarded.orphaned_blobs.clone();
                let _ = gio::spawn_blocking(move || {
                    for key in &orphaned {
                        let _ = blobs.remove(key);
                    }
                })
                .await;
            }
            if discarded.server_copy
                && let (Some(account), Some(engine)) = (discarded.account, engine)
            {
                let _ = engine.send(Command::DraftsChanged { account });
            }
            Ok(())
        })
    }
}

impl Backend for StoreBackend {
    fn prepare(
        &self,
        request: ComposeRequest,
        ask: AskLacking,
    ) -> Local<Result<Option<Prepared>, String>> {
        let settings = self
            .state
            .upgrade()
            .and_then(|state| state.preferences())
            .map(|prefs| prefs.accounts())
            .unwrap_or_default();
        let context = Context {
            state: self.state.clone(),
            settings,
        };
        let accounts = Rc::downgrade(&self.accounts);
        Box::pin(async move {
            let prepared = prepare(context, request, ask).await?;
            if let (Some(prepared), Some(accounts)) = (&prepared, accounts.upgrade()) {
                accounts
                    .borrow_mut()
                    .insert(prepared.id, prepared.draft.account);
            }
            Ok(prepared)
        })
    }

    fn save(&self, id: DraftId, draft: Draft) -> Local<Result<(), String>> {
        let left = self.moved_to(id, draft.account);
        let engine = self.engine();
        let store = self
            .state
            .upgrade()
            .and_then(|state| state.mailbox().shared_store());
        Box::pin(async move {
            let store = store.ok_or_else(|| tr!("composer-save-store-closed"))?;
            let saved = store
                .save_draft(SaveDraft {
                    id: Some(id),
                    draft,
                    open: true,
                    now: now_ms(),
                })
                .recv()
                .await
                .map_err(|_| tr!("composer-save-store-failed"))?;
            match saved {
                DraftSaved::Saved { .. } => {
                    tell_left(engine, left);
                    Ok(())
                }
                DraftSaved::NotEditable { .. } => Err(tr!("composer-save-being-sent")),
                DraftSaved::Gone | DraftSaved::Changed => Err(tr!("composer-save-gone")),
            }
        })
    }

    fn close(&self, id: DraftId) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        let Some(store) = state.mailbox().shared_store() else {
            return;
        };
        let account = self.accounts.borrow().get(&id).copied();
        let engine = state.engine();
        glib::spawn_future_local(async move {
            let _ = store.set_draft_open(id, false).recv().await;
            if let Some(account) = account {
                let _ = engine.send(Command::DraftsChanged { account });
            }
        });
    }

    fn discard(&self, id: DraftId) -> Local<Result<(), String>> {
        self.discard_at(id, None)
    }

    fn keep_quick(&self, id: DraftId, at: Option<u64>, draft: Draft) -> Local<Kept> {
        let account = draft.account;
        let engine = self.engine();
        let store = self
            .state
            .upgrade()
            .and_then(|state| state.mailbox().shared_store());
        Box::pin(async move {
            let store = store.ok_or_else(|| tr!("composer-save-store-closed"))?;
            let save = SaveDraft {
                id: Some(id),
                draft,
                open: false,
                now: now_ms(),
            };
            let saved = match at {
                Some(at) => store.save_draft_at(save, at),
                None => store.save_draft(save),
            };
            let saved = saved
                .recv()
                .await
                .map_err(|_| tr!("composer-save-store-failed"))?;
            let DraftSaved::Saved { revision, .. } = saved else {
                return Ok(None);
            };
            if let Some(engine) = engine {
                let _ = engine.send(Command::DraftsChanged { account });
            }
            Ok(Some(revision))
        })
    }

    fn drop_quick(&self, id: DraftId, at: u64) -> Local<Result<(), String>> {
        self.discard_at(id, Some(at))
    }

    fn send(&self, id: DraftId, draft: Draft) -> Local<Result<(), Refusal>> {
        let state = self.state.clone();
        let limit = self.submission_limit(draft.account);
        let left = self.moved_to(id, draft.account);
        let engine = self.engine();
        Box::pin(async move {
            let refuse = |text: String| Refusal(text);
            let size = mime::estimate(&draft);
            if let Some(limit) = limit.await.filter(|limit| size > *limit) {
                return Err(Refusal(tr!(
                    "composer-not-sent-too-large",
                    size = glib::format_size(size).to_string(),
                    limit = glib::format_size(limit).to_string()
                )));
            }
            let state = state
                .upgrade()
                .ok_or_else(|| refuse(tr!("composer-error-quitting")))?;
            let store = state
                .mailbox()
                .shared_store()
                .ok_or_else(|| refuse(tr!("composer-error-store-closed")))?;
            let saved = store
                .save_draft(SaveDraft {
                    id: Some(id),
                    draft: draft.clone(),
                    open: false,
                    now: now_ms(),
                })
                .recv()
                .await
                .map_err(|_| refuse(tr!("composer-error-send-unsaved")))?;
            if !matches!(saved, DraftSaved::Saved { .. }) {
                return Err(refuse(tr!("composer-error-send-not-allowed")));
            }
            tell_left(engine, left);
            let queued = store
                .queue_send(id, now_ms() + UNDO_SEND_MS)
                .recv()
                .await
                .map_err(|_| refuse(tr!("composer-error-queue-failed")))?;
            let refusal = match queued {
                SendQueued::Queued { account, .. } => {
                    let _ = state.engine().send(Command::OutboxQueued { account });
                    crate::outbox::queued(&state, id, account);
                    return Ok(());
                }
                SendQueued::LocalAccount => tr!("composer-error-no-server"),
                SendQueued::NotEditable(_) => tr!("composer-error-already-sending"),
                SendQueued::Gone => tr!("composer-error-draft-gone"),
            };
            // Still a draft in a window: keep it reopening after a crash.
            let _ = store
                .save_draft(SaveDraft {
                    id: Some(id),
                    draft,
                    open: true,
                    now: now_ms(),
                })
                .recv()
                .await;
            Err(refuse(refusal))
        })
    }

    fn recipients(&self, account: AccountId, query: String) -> Local<Vec<Suggestion>> {
        let store = self
            .state
            .upgrade()
            .and_then(|state| state.mailbox().shared_store());
        Box::pin(async move {
            let Some(store) = store else {
                return Vec::new();
            };
            if query.trim().is_empty() {
                return Vec::new();
            }
            store
                .recipients(account, query.trim(), SUGGESTIONS)
                .recv()
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|contact| Suggestion {
                    address: Address::new(contact.name, contact.address),
                    messages: contact.seen,
                })
                .collect()
        })
    }

    fn submission_limit(&self, account: AccountId) -> Local<Option<u64>> {
        if let Some(limit) = self.limit_override.get() {
            return Box::pin(async move { limit });
        }
        if let Some(limit) = self.limits.borrow().get(&account).copied() {
            return Box::pin(async move { limit });
        }
        let engine = self.engine();
        let limits = Rc::downgrade(&self.limits);
        Box::pin(async move {
            let engine = engine?;
            let request = engine.next_request();
            let answer = ask(
                &engine,
                Command::SubmissionLimit { request, account },
                move |event| match event {
                    Event::SubmissionLimit {
                        request: answered,
                        result,
                        ..
                    } if *answered == request => Some(result.clone()),
                    _ => None,
                },
                LIMIT_WAIT,
            )
            .await;
            match answer {
                Some(Ok(limit)) => {
                    if let Some(limits) = limits.upgrade() {
                        limits.borrow_mut().insert(account, limit);
                    }
                    limit
                }
                // Unknown until the engine answers (it refuses while that is unbuilt, or
                // offline): no limit is enforced, and it is asked again next time.
                _ => None,
            }
        })
    }

    fn blobs(&self) -> Option<BlobStore> {
        self.state
            .upgrade()
            .and_then(|state| state.mailbox().blobs())
    }

    fn html_signature(
        &self,
        path: String,
        domain: String,
    ) -> Local<Result<super::backend::HtmlSignature, String>> {
        let config = self
            .state
            .upgrade()
            .map(|state| state.config().dirs.config.clone());
        let blobs = self.blobs();
        Box::pin(async move {
            let (Some(config), Some(blobs)) = (config, blobs) else {
                return Err(tr!("composer-signature-store-closed"));
            };
            gio::spawn_blocking(move || {
                let loaded = signatures::load(&signatures::dir(&config), &path, &domain)
                    .map_err(|error| error.to_string())?;
                let mut images = Vec::with_capacity(loaded.images.len());
                for image in loaded.images {
                    let blob = blobs
                        .put(&image.data)
                        .map_err(|_| tr!("composer-signature-images-failed"))?;
                    images.push((
                        image.content_id,
                        InlineImage {
                            mime_type: image.mime_type.to_owned(),
                            blob,
                            size: image.data.len() as u64,
                            name: image.name,
                        },
                    ));
                }
                let styled = match loaded.styled {
                    Some(styled) => {
                        let blob = blobs
                            .put(styled.as_bytes())
                            .map_err(|_| tr!("composer-signature-store-failed"))?;
                        let part = DraftPart {
                            name: identity::STYLED_SIGNATURE_NAME.to_owned(),
                            mime_type: identity::STYLED_SIGNATURE_TYPE.to_owned(),
                            size: styled.len() as u64,
                            blob,
                            content_id: None,
                        };
                        Some((styled, part))
                    }
                    None => None,
                };
                Ok(super::backend::HtmlSignature {
                    block: loaded.block,
                    images,
                    styled,
                })
            })
            .await
            .map_err(|_| tr!("composer-signature-file-failed"))?
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sender(account: i64, email: &str) -> Sender {
        Sender {
            account: AccountId(account),
            label: String::new(),
            address: Address::new("", email),
            signature: None,
            signature_html: None,
            pgp_key: None,
        }
    }

    #[test]
    fn other_accounts_addresses_that_cant_be_sent_from_are_not_offered() {
        let chips = vec![
            sender(1, "jörg@example.test"),
            sender(1, "kari@example.test"),
            sender(2, "åse@example.test"),
            sender(2, "ola@example.test"),
        ];
        let offered: Vec<String> = offered(chips, AccountId(1))
            .into_iter()
            .map(|chip| chip.address.email)
            .collect();
        assert_eq!(
            offered,
            ["jörg@example.test", "kari@example.test", "ola@example.test"]
        );
    }

    /// An empty file is one the forward has, when the message is whole; in the copy kept as its
    /// text parts it stands for one the server still has to give.
    #[test]
    fn an_empty_file_is_missing_only_from_a_copy_that_isnt_whole() {
        let raw = b"From: ola@example.test\r\n\
            MIME-Version: 1.0\r\n\
            Content-Type: multipart/mixed; boundary=\"b\"\r\n\
            \r\n\
            --b\r\n\
            Content-Type: text/plain\r\n\
            \r\n\
            Hi\r\n\
            --b\r\n\
            Content-Type: application/x-empty; name=\"empty.dat\"\r\n\
            Content-Disposition: attachment; filename=\"empty.dat\"\r\n\
            \r\n\
            \r\n\
            --b--\r\n";
        let dir = std::env::temp_dir().join(format!("sealwax-forward-{}", std::process::id()));
        let blobs = BlobStore::open(&dir).unwrap();
        let sender = Identity {
            name: "Kari".to_owned(),
            address: "kari@example.test".to_owned(),
            signature: None,
            signature_html: None,
        };
        let planned = reply::plan(&Original::parse(raw), ReplyKind::Forward, &[sender]);
        assert_eq!(planned.parts.len(), 1);
        let copied = |whole| copy_parts(&blobs, raw, whole, &planned.parts).unwrap();
        let part = copied(true).remove(0).expect("the file");
        assert_eq!((part.name.as_str(), part.size), ("empty.dat", 0));
        assert_eq!(copied(false), [None]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
