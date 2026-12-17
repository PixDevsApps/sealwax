//! The outbox and the Drafts folder on the account's actor (ML-076, ML-077, ML-074; ADR-015's
//! at-most-once send), run on the command connection after the op runner: after every login,
//! on `Command::OutboxQueued` and `Command::DraftsChanged`, and when the store's next send,
//! Sent copy, upload or deletion comes due.
//!
//! **A send:** the message is built from the draft and its parts' bytes off the async threads
//! (or the bytes an earlier start recorded are read back), the store recording that it is being
//! built until the build returns: a start that finds it so gives the send back to its draft as
//! failed instead of building it again, as the build may be what stopped Sealwax (a Drafts-folder
//! copy left so waits for the draft to change). Then the Sent folder's mark is taken, and
//! one SMTP connection per round carries every due send: MAIL FROM and RCPT TO, then the store's
//! durable `send_started`, then DATA. Only a missing answer after the data started is uncertain;
//! a stop or `Reconnect` while the data goes out is recorded as uncertain before the actor ends,
//! and one the actor couldn't record is made uncertain by `recover_sends` at the next start.
//! Refusals go back to the user as a failed draft; offline and a login the user must fix keep
//! the send queued, with the account's status saying why.
//!
//! **The Sent copy:** none for servers that save their own (Microsoft's, Gmail's); otherwise a
//! look for the Message-ID from the mark taken before the send (a server may have saved one),
//! then APPEND `\Seen` with the folder's mark recorded first, so a retry finds an earlier
//! attempt's copy instead of making a second. The copy kept here may be the only one, so it
//! is never given up: what the server or the account won't take waits [`SENT_COPY_RETRY`]
//! between attempts, and `Event::SentCopyWaiting` lets the user decide.
//!
//! **Drafts:** each changed draft's copy is appended (`\Draft \Seen`) with the folder's mark
//! recorded first; the store queues the copy it replaces for deletion. A retry never takes a
//! copy above the mark for the new revision (an older revision shares its Message-ID): it
//! appends again and removes what the earlier attempts left. Deletions the store holds no row
//! for go by UID or by a Message-ID search above a mark.

use super::ops::{MAX_ATTEMPTS, instant_at, unix_ms};
use super::{
    Interrupt, Jitter, Poller, Shared, Signal, Status, SyncConfig, backoff_delay, discard, race,
};
use crate::accounts::secret_label;
use crate::api::{Event, ProtectionError, SendError, SentCopyProblem, SyncStatus, UncertainReason};
use crate::imap::Credentials;
use crate::imap::write::{self, Append, Mark, OpFolder, WriteError, WriteFailure};
use crate::secrets::{SecretKind, SecretStore};
use crate::smtp::submit::{self, Envelope, SubmitError, SubmitFailure, Submitter};
use sealwax_domain::account::{AccountSettings, AuthMethod, LoginFailure};
use sealwax_domain::address::same;
use sealwax_domain::autoconfig::presets;
use sealwax_domain::compose::Draft;
use sealwax_domain::compose::mime::{self, BuildError, Field};
use sealwax_domain::model::{AccountId, DraftId, Flags, FolderRole};
use sealwax_infrastructure::blobs::BlobStore;
use sealwax_infrastructure::pgp::{Gpg, SealError};
use sealwax_infrastructure::store::{
    DeletionTarget, DraftDeletion, DraftUpload, DueSend, DueSends, DueSentCopy, Failure, Prepared,
    SendFailed, SendFailure, SendStarted, SentCopyDone,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::watch;

/// Between attempts at a Sent copy the server or the account doesn't take.
const SENT_COPY_RETRY: Duration = Duration::from_secs(30 * 60);

/// Whether the account's server keeps its own copy of what it sends, so Sealwax appends none:
/// Outlook.com and Microsoft 365 (and Gmail, for accounts added by hand). Hosts by suffix.
pub(super) fn server_saves_sent(settings: &AccountSettings) -> bool {
    if matches!(settings.auth, AuthMethod::OAuth(_)) {
        return true;
    }
    let host = &settings.smtp.host;
    presets::microsoft_host(host) || presets::google_host(host)
}

/// The message as it goes out: what the store records at the start, and its bytes.
struct Built {
    prepared: Prepared,
    bytes: Vec<u8>,
}

/// Why a message couldn't be built.
pub(super) enum Unbuilt {
    /// The draft can't be sent as it is.
    Draft(BuildError),
    /// A part's or the recorded message's bytes couldn't be read or written.
    Blobs,
    /// It couldn't be signed or encrypted (ADR-032).
    Protection(ProtectionError),
}

/// What signs and encrypts a draft: the user's GnuPG, and the account's `pgp_key`, which
/// counts for mail from the account's own address only.
pub(super) struct Sealer {
    pub gpg: Option<Gpg>,
    pub configured: Option<String>,
}

impl Sealer {
    fn seal(&self, draft: &Draft, message: &[u8]) -> Result<Vec<u8>, ProtectionError> {
        let gpg = self.gpg.as_ref().ok_or(ProtectionError::NoGnuPG)?;
        gpg.seal(draft, message, self.configured.as_deref())
            .map_err(|error| match error {
                SealError::Problem(problem) => problem.into(),
                SealError::GnuPG(error) => {
                    tracing::warn!(%error, "GnuPG couldn't be run for a send");
                    ProtectionError::Failed
                }
                SealError::Failed => ProtectionError::Failed,
            })
    }
}

/// What the round does after one send.
enum Next {
    Continue,
    /// The SMTP server can't be reached or refused the login: the rest wait too.
    Stop,
}

/// Unix seconds, for the message's Date.
fn unix_seconds() -> i64 {
    unix_ms() / 1000
}

/// Reads the parts' bytes and builds the transmitted copy and the Sent copy, signed and
/// encrypted when the draft says so, storing both in the blob store: blocking work, for
/// `spawn_blocking` (signing may wait for the user's passphrase).
fn build(blobs: &BlobStore, draft: &Draft, date: i64, sealer: &Sealer) -> Result<Built, Unbuilt> {
    let parts: Vec<Vec<u8>> = draft
        .parts
        .iter()
        .map(|part| blobs.get(&part.blob))
        .collect::<Result<_, _>>()
        .map_err(|_| Unbuilt::Blobs)?;
    let slices: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    let mut outgoing = mime::build(draft, date, &slices).map_err(Unbuilt::Draft)?;
    if draft.protection.any() {
        outgoing.transmitted = sealer
            .seal(draft, &outgoing.transmitted)
            .map_err(Unbuilt::Protection)?;
        outgoing.sent_copy =
            mime::sent_copy(draft, &outgoing.transmitted).map_err(Unbuilt::Draft)?;
    }
    let message_blob = blobs
        .put(&outgoing.transmitted)
        .map_err(|_| Unbuilt::Blobs)?;
    let sent_copy_blob = if outgoing.sent_copy == outgoing.transmitted {
        None
    } else {
        Some(blobs.put(&outgoing.sent_copy).map_err(|_| Unbuilt::Blobs)?)
    };
    Ok(Built {
        prepared: Prepared {
            message_blob,
            sent_copy_blob,
            size: outgoing.transmitted.len() as u64,
            envelope_from: outgoing.envelope.mail_from,
            envelope_to: outgoing.envelope.recipients,
        },
        bytes: outgoing.transmitted,
    })
}

/// The Drafts folder's copy of `draft`.
pub(super) fn build_drafts_copy(
    blobs: &BlobStore,
    draft: &Draft,
    date: i64,
) -> Result<Vec<u8>, Unbuilt> {
    let parts: Vec<Vec<u8>> = draft
        .parts
        .iter()
        .map(|part| blobs.get(&part.blob))
        .collect::<Result<_, _>>()
        .map_err(|_| Unbuilt::Blobs)?;
    let slices: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    mime::drafts_copy(draft, date, &slices).map_err(Unbuilt::Draft)
}

/// Runs `build`, the making of `upload`'s Drafts-folder copy, on a blocking thread, recorded as
/// being built first so that a build that stops Sealwax isn't run again at the next start
/// (`Store::recover_sends`). `None` when it shouldn't run now: the draft is gone or in the
/// outbox, or the store couldn't record it (try again shortly).
pub(super) async fn build_copy<T: Send + 'static>(
    shared: &Shared,
    upload: &DraftUpload,
    build: impl FnOnce() -> Result<T, Unbuilt> + Send + 'static,
) -> Option<Result<T, Unbuilt>> {
    match shared
        .store
        .draft_building(upload.draft, upload.revision)
        .recv()
        .await
    {
        Ok(true) => {}
        Ok(false) => return None,
        Err(error) => {
            tracing::warn!(account = upload.account.0, %error, "a build couldn't be recorded");
            return None;
        }
    }
    let built = tokio::task::spawn_blocking(build)
        .await
        .unwrap_or(Err(Unbuilt::Blobs));
    if let Err(error) = shared.store.draft_built(upload.draft).recv().await {
        tracing::warn!(account = upload.account.0, %error, "a built copy couldn't be recorded");
    }
    Some(built)
}

/// The store's reason and the app's error for a draft that can't be built.
fn build_failure(draft: &Draft, error: BuildError) -> (SendFailure, SendError) {
    let list = match error {
        BuildError::Address(Field::To) => Some(&draft.to),
        BuildError::Address(Field::Cc) => Some(&draft.cc),
        BuildError::Address(Field::Bcc) => Some(&draft.bcc),
        _ => None,
    };
    match list {
        Some(list) => (
            SendFailure::RecipientsRefused,
            SendError::RecipientsRefused(
                list.iter()
                    .filter(|recipient| sealwax_domain::address::wire(&recipient.email).is_none())
                    .map(|recipient| recipient.email.clone())
                    .collect(),
            ),
        ),
        None => (SendFailure::Refused, SendError::Refused),
    }
}

/// The store's reason for a refused submission.
fn refusal(error: &SubmitError) -> SendFailure {
    match error {
        SubmitError::RecipientsRefused { .. }
        | SubmitError::InvalidAddress { sender: false, .. }
        | SubmitError::NeedsSmtpUtf8 { sender: false, .. } => SendFailure::RecipientsRefused,
        SubmitError::TooLarge { .. } => SendFailure::TooLarge,
        SubmitError::Auth(_) => SendFailure::NeedsSignIn,
        SubmitError::Connect(_) | SubmitError::Transient | SubmitError::Uncertain(_) => {
            SendFailure::Other
        }
        _ => SendFailure::Refused,
    }
}

/// The login failure behind an SMTP connection that couldn't log in.
fn login_failure(error: &SubmitError) -> LoginFailure {
    match error {
        SubmitError::Connect(failure) | SubmitError::Auth(failure) => *failure,
        _ => LoginFailure::Other,
    }
}

impl Poller {
    /// What the account shows when nothing is wrong with its IMAP side: a full mailbox, a
    /// submission login the user must fix, or synced.
    pub(super) fn healthy(&self) -> SyncStatus {
        if self.quota {
            SyncStatus::QuotaFull
        } else {
            self.status.smtp().unwrap_or(SyncStatus::Synced)
        }
    }

    /// Sends what is due, then the Sent copies, and sets the timer for the next.
    pub(super) async fn run_outbox(&mut self, seen: u64) -> Result<(), Interrupt> {
        let Some(due) = self.outbox.due().await else {
            return Ok(());
        };
        if !due.sends.is_empty() {
            let mark = self.sent_mark(seen).await?;
            let base = if self.quota {
                SyncStatus::QuotaFull
            } else {
                SyncStatus::Synced
            };
            let sent = self.outbox.send_all(due.sends, mark, base, seen).await;
            self.ops_now |= std::mem::take(&mut self.outbox.ops_queued);
            self.drafts_now |= std::mem::take(&mut self.outbox.copies_to_delete);
            sent?;
            if self.conn.is_none() {
                return Ok(());
            }
        }
        for copy in due.sent_copies {
            self.sent_copy(copy, seen).await?;
            if self.conn.is_none() {
                return Ok(());
            }
        }
        Ok(())
    }

    /// The Sent folder's mark before any data goes out: a server that saves its own copy puts
    /// it above the mark, where the Sent copy's step looks first.
    async fn sent_mark(&mut self, seen: u64) -> Result<Option<Mark>, Interrupt> {
        if server_saves_sent(&self.settings) {
            return Ok(None);
        }
        let folders = self.shared.store.account_folders(self.account).recv().await;
        let Some(sent) = folders.ok().and_then(|folders| {
            folders
                .into_iter()
                .find(|folder| folder.role == FolderRole::Sent && folder.selectable)
        }) else {
            return Ok(None);
        };
        let Some(conn) = self.conn.as_mut() else {
            return Ok(None);
        };
        let _held = race(&self.signals, seen, self.locks.lock(sent.folder)).await?;
        let marked = race(
            &self.signals,
            seen,
            write::mark_target(conn, &sent.name_raw),
        )
        .await?;
        self.used = Instant::now();
        Ok(match marked {
            Ok(mark) => Some(mark),
            Err(error) => {
                if error.is_connection() {
                    self.lost();
                }
                None
            }
        })
    }
}

/// The outbox's sends over SMTP, as an account's actor runs them (ADR-015's at-most-once send):
/// the IMAP actor's and, from M8, the POP3 actor's. One SMTP connection per round of due sends;
/// the store's durable start before DATA; a stop or `Reconnect` while the data goes out records
/// the send uncertain first.
pub(super) struct Submission {
    shared: Arc<Shared>,
    settings: Arc<AccountSettings>,
    account: AccountId,
    status: Arc<Status>,
    signals: watch::Receiver<Signal>,
    jitter: Jitter,
    /// Run the due sends and Sent copies at the next chance.
    pub(super) now: bool,
    /// When the next send or Sent copy becomes due.
    pub(super) next: Option<Instant>,
    /// Submission failures in a row, for the backoff.
    failures: u32,
    /// The Sent folder's mark taken before each send's data went out, until its Sent copy is
    /// done: a server that saves its own copy puts it above.
    pub(super) sent_marks: HashMap<DraftId, Mark>,
    /// How often the server has answered a Sent copy with a failure that names no reason, this
    /// session; lost connections don't count.
    copy_refusals: HashMap<DraftId, u32>,
    /// A send recorded since the actor last looked queued the source's flag in the op queue.
    pub(super) ops_queued: bool,
    /// A send recorded since the actor last looked queued Drafts-folder copies for deletion.
    pub(super) copies_to_delete: bool,
}

impl Submission {
    pub(super) fn new(
        shared: Arc<Shared>,
        settings: Arc<AccountSettings>,
        account: AccountId,
        status: Arc<Status>,
        signals: watch::Receiver<Signal>,
    ) -> Submission {
        Submission {
            shared,
            settings,
            jitter: Jitter::new(account),
            account,
            status,
            signals,
            now: true,
            next: None,
            failures: 0,
            sent_marks: HashMap::new(),
            copy_refusals: HashMap::new(),
            ops_queued: false,
            copies_to_delete: false,
        }
    }

    fn config(&self) -> &SyncConfig {
        &self.shared.sync
    }

    /// Whether a round is due now.
    pub(super) fn is_due(&self) -> bool {
        self.now || self.next.is_some_and(|due| due <= Instant::now())
    }

    /// `Reconnect`: the next round goes at once, without the backoff.
    pub(super) fn reset(&mut self) {
        self.failures = 0;
        self.now = true;
    }

    /// Runs `at` at the latest.
    pub(super) fn retry_by(&mut self, at: Instant) {
        self.next = Some(self.next.map_or(at, |next| next.min(at)));
    }

    /// The account's sends and Sent copies due now, with the timer set for the next; `None`
    /// when the store couldn't say.
    pub(super) async fn due(&mut self) -> Option<DueSends> {
        self.now = false;
        let now = unix_ms();
        match self.shared.store.due_sends(self.account, now).recv().await {
            Ok(due) => {
                self.next = due.next.map(|at| instant_at(at, now));
                Some(due)
            }
            Err(error) => {
                tracing::warn!(account = self.account.0, %error, "due sends couldn't be read");
                self.next = Some(Instant::now() + self.config().backoff_max);
                None
            }
        }
    }

    /// The wait before trying the submission server again after a failure.
    fn backoff(&mut self) -> std::time::Duration {
        self.failures += 1;
        let unit = self.jitter.unit();
        backoff_delay(self.config(), self.failures + 1, unit).max(self.config().backoff_min)
    }

    /// Every due send on one SMTP connection. `mark` is the Sent folder's mark taken before;
    /// `base` is what the account shows once a submission login works again.
    pub(super) async fn send_all(
        &mut self,
        sends: Vec<DueSend>,
        mark: Option<Mark>,
        base: SyncStatus,
        seen: u64,
    ) -> Result<(), Interrupt> {
        let mut smtp: Option<Submitter> = None;
        let mut result = Ok(());
        for send in sends {
            match self.send_one(&send, &mut smtp, mark, base, seen).await {
                Ok(Next::Continue) => {}
                Ok(Next::Stop) => break,
                Err(interrupt) => {
                    result = Err(interrupt);
                    break;
                }
            }
        }
        if let Some(smtp) = smtp
            && result.is_ok()
        {
            smtp.quit().await;
        }
        result
    }

    /// Records that `send`'s message is about to be built, so that a build that stops Sealwax
    /// isn't run again at the next start (`Store::recover_sends`); `false` when it is no longer
    /// queued, or the store couldn't record it (tried again shortly).
    async fn building(&mut self, send: &DueSend) -> bool {
        match self
            .shared
            .store
            .send_building(send.draft, unix_ms())
            .recv()
            .await
        {
            Ok(queued) => queued,
            Err(error) => {
                tracing::warn!(account = self.account.0, %error, "a build couldn't be recorded");
                self.retry_by(Instant::now() + self.config().backoff_min);
                false
            }
        }
    }

    /// The message to send: the bytes an earlier start recorded, or built now.
    async fn message(&self, send: &DueSend) -> Result<Built, Unbuilt> {
        let blobs = self.shared.blobs.clone();
        let task = match &send.prepared {
            Some(prepared) => {
                let prepared = prepared.clone();
                tokio::task::spawn_blocking(move || {
                    let bytes = blobs
                        .get(&prepared.message_blob)
                        .map_err(|_| Unbuilt::Blobs)?;
                    Ok(Built { prepared, bytes })
                })
            }
            None => {
                let draft = send.message.clone();
                let date = unix_seconds();
                let sealer = Sealer {
                    gpg: self.shared.gpg.clone(),
                    configured: self
                        .settings
                        .pgp
                        .key
                        .clone()
                        .filter(|_| same(&draft.from.email, &self.settings.address)),
                };
                tokio::task::spawn_blocking(move || build(&blobs, &draft, date, &sealer))
            }
        };
        task.await.unwrap_or(Err(Unbuilt::Blobs))
    }

    /// An SMTP session with the account's password, or its access token refreshed once when
    /// the server refuses it.
    async fn submitter(&self) -> Result<Submitter, SubmitError> {
        let settings = &self.settings;
        let shared = &self.shared;
        let timeouts = shared.sync.submission;
        let secrets = shared.secrets().await;
        match settings.auth {
            AuthMethod::Password => {
                let password = secrets
                    .read(settings.key.as_str(), SecretKind::Password)
                    .await
                    .map_err(|error| {
                        tracing::warn!(%error, "the account's password couldn't be read");
                        SubmitError::Connect(LoginFailure::Keyring)
                    })?
                    .ok_or(SubmitError::Auth(LoginFailure::WrongPassword))?;
                let password = std::str::from_utf8(&password)
                    .map_err(|_| SubmitError::Auth(LoginFailure::WrongPassword))?;
                let credentials = Credentials::Password {
                    username: &settings.username,
                    password,
                };
                Submitter::connect_with(&settings.smtp, credentials, &shared.trust, timeouts).await
            }
            AuthMethod::OAuth(_) => {
                let label = secret_label(&settings.address);
                let client = shared.oauth();
                submit::connect_oauth(
                    &settings.smtp,
                    &settings.username,
                    &shared.trust,
                    timeouts,
                    |renew| {
                        shared
                            .access
                            .get(&settings.key, &label, secrets, client.as_deref(), renew)
                    },
                )
                .await
            }
        }
    }

    /// The submission server couldn't be reached or refused the login: the sends wait, and a
    /// login the user must fix shows in the account's status.
    fn failed(&mut self, error: &SubmitError) {
        let wait = self.backoff();
        tracing::info!(
            account = self.account.0,
            ?error,
            "the submission server couldn't be used"
        );
        if error.failure() == SubmitFailure::Account {
            let status = SyncStatus::from_failure(login_failure(error));
            self.status.set_smtp(Some(status));
            self.status.set(status);
        }
        self.retry_by(Instant::now() + wait);
    }

    fn ok(&mut self, base: SyncStatus) {
        self.failures = 0;
        if self.status.set_smtp(None).is_some() {
            self.status.set(base);
        }
    }

    async fn send_one(
        &mut self,
        send: &DueSend,
        smtp: &mut Option<Submitter>,
        mark: Option<Mark>,
        base: SyncStatus,
        seen: u64,
    ) -> Result<Next, Interrupt> {
        let started = Instant::now();
        let building = send.prepared.is_none();
        if building && !self.building(send).await {
            return Ok(Next::Continue);
        }
        let built = self.message(send).await;
        if building && let Err(error) = self.shared.store.send_built(send.draft).recv().await {
            tracing::warn!(account = self.account.0, %error, "a built message couldn't be recorded");
        }
        let built = match built {
            Ok(built) => built,
            Err(Unbuilt::Draft(error)) => {
                tracing::info!(
                    account = self.account.0,
                    ?error,
                    "a draft couldn't be built"
                );
                let (reason, error) = build_failure(&send.message, error);
                self.refused(send, reason, error).await;
                return Ok(Next::Continue);
            }
            Err(Unbuilt::Blobs) => {
                tracing::warn!(
                    account = self.account.0,
                    "a draft's parts couldn't be read or its message stored"
                );
                self.refused(send, SendFailure::Other, SendError::Store)
                    .await;
                return Ok(Next::Continue);
            }
            Err(Unbuilt::Protection(error)) => {
                tracing::info!(
                    account = self.account.0,
                    ?error,
                    "a draft couldn't be signed or encrypted"
                );
                self.refused(send, SendFailure::Protection, SendError::Protection(error))
                    .await;
                return Ok(Next::Continue);
            }
        };
        if !smtp.as_ref().is_some_and(Submitter::is_connected) {
            match race(&self.signals, seen, self.submitter()).await? {
                Ok(submitter) => {
                    *smtp = Some(submitter);
                    self.ok(base);
                }
                Err(error) => {
                    self.failed(&error);
                    return Ok(Next::Stop);
                }
            }
        }
        let Some(submitter) = smtp.as_mut() else {
            return Ok(Next::Stop);
        };
        let envelope = Envelope {
            from: &built.prepared.envelope_from,
            to: &built.prepared.envelope_to,
        };
        let prepared = match race(
            &self.signals,
            seen,
            submitter.prepare(envelope, &built.bytes),
        )
        .await?
        {
            Ok(prepared) => prepared,
            Err(error) => {
                self.not_sent(send, &built.prepared, &error).await;
                return Ok(Next::Continue);
            }
        };
        if let Some(mark) = mark {
            self.sent_marks.entry(send.draft).or_insert(mark);
        }
        let prepared_copy = built.prepared.clone();
        let store = &self.shared.store;
        let start = if server_saves_sent(&self.settings) {
            store.send_started_saved(send.draft, prepared_copy, unix_ms())
        } else {
            store.send_started(send.draft, prepared_copy, unix_ms())
        };
        let recorded = start.recv().await;
        match recorded {
            Ok(SendStarted::Started) => {}
            other => {
                // Undone meanwhile, or the start couldn't be made durable: no data goes out.
                tracing::info!(account = self.account.0, ?other, "a send didn't start");
                let _ = race(&self.signals, seen, prepared.cancel()).await?;
                if other.is_err() {
                    let retry = Instant::now() + self.config().backoff_min;
                    self.retry_by(retry);
                }
                return Ok(Next::Continue);
            }
        }
        match race(&self.signals, seen, prepared.send()).await {
            Err(interrupt) => {
                self.uncertain(send, UncertainReason::Stopped).await;
                Err(interrupt)
            }
            Ok(Ok(())) => {
                self.delivered(send, started).await;
                Ok(Next::Continue)
            }
            Ok(Err(error)) => {
                self.not_sent(send, &built.prepared, &error).await;
                Ok(Next::Continue)
            }
        }
    }

    /// The server took the message.
    async fn delivered(&mut self, send: &DueSend, started: Instant) {
        self.failures = 0;
        match self
            .shared
            .store
            .send_done(send.draft, unix_ms())
            .recv()
            .await
        {
            Ok(recorded) => {
                tracing::debug!(
                    account = self.account.0,
                    attempts = send.attempts + 1,
                    ms = started.elapsed().as_secs_f64() * 1000.0,
                    "message sent"
                );
                self.shared.send(Event::Sent {
                    account: self.account,
                    draft: send.draft,
                });
                self.ops_queued |= recorded.ops_queued;
                self.copies_to_delete |= recorded.copies_to_delete;
                self.now = true;
                discard(&self.shared, recorded.orphaned_blobs).await;
            }
            Err(error) => {
                // Left `Sending`: the next start makes it uncertain, never sent again.
                tracing::warn!(account = self.account.0, %error, "a sent message couldn't be recorded");
            }
        }
    }

    /// The data may have reached the server: never sent again without the user.
    async fn uncertain(&mut self, send: &DueSend, reason: UncertainReason) {
        tracing::info!(
            account = self.account.0,
            ?reason,
            "a send's outcome is unknown"
        );
        match self.shared.store.send_uncertain(send.draft).recv().await {
            Ok(recorded) if recorded.applied => self.shared.send(Event::SendUncertain {
                account: self.account,
                draft: send.draft,
                reason,
            }),
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(account = self.account.0, %error, "an uncertain send couldn't be recorded");
            }
        }
    }

    /// Back to the user: a draft whose send failed for good.
    async fn refused(&mut self, send: &DueSend, reason: SendFailure, error: SendError) {
        tracing::info!(account = self.account.0, ?reason, "a send was refused");
        match self
            .shared
            .store
            .send_failed(send.draft, SendFailed::Permanent(reason))
            .recv()
            .await
        {
            Ok(recorded) => {
                if recorded.applied {
                    self.shared.send(Event::SendFailed {
                        account: self.account,
                        draft: send.draft,
                        error,
                    });
                }
                discard(&self.shared, recorded.orphaned_blobs).await;
            }
            Err(error) => {
                tracing::warn!(account = self.account.0, %error, "a refused send couldn't be recorded");
            }
        }
    }

    /// A submission that didn't go through, by its class.
    async fn not_sent(&mut self, send: &DueSend, prepared: &Prepared, error: &SubmitError) {
        match error.failure() {
            SubmitFailure::Uncertain(reason) => self.uncertain(send, reason).await,
            SubmitFailure::Refuse => {
                let reason = refusal(error);
                self.refused(send, reason, error.send_error(&prepared.envelope_to))
                    .await;
            }
            SubmitFailure::Retry | SubmitFailure::Account => {
                if error.failure() == SubmitFailure::Account {
                    self.failed(error);
                }
                let wait = self.backoff();
                let retry_at = unix_ms() + wait.as_millis() as i64;
                tracing::info!(
                    account = self.account.0,
                    ?error,
                    "a send waits to be tried again"
                );
                let recorded = self
                    .shared
                    .store
                    .send_failed(send.draft, SendFailed::Transient { retry_at })
                    .recv()
                    .await;
                if let Err(error) = recorded {
                    tracing::warn!(account = self.account.0, %error, "a deferred send couldn't be recorded");
                }
                self.retry_by(Instant::now() + wait);
            }
        }
    }
}

impl Submission {
    /// Keeps a Sent copy that can't be stored now, to try again from `wait` on.
    pub(super) async fn copy_waits(&mut self, draft: DraftId, wait: Duration) {
        let retry_at = unix_ms() + wait.as_millis() as i64;
        let recorded = self
            .shared
            .store
            .sent_copy_failed(draft, retry_at)
            .recv()
            .await;
        if let Err(error) = recorded {
            tracing::warn!(account = self.account.0, %error, "a failed Sent copy couldn't be recorded");
        }
        self.retry_by(Instant::now() + wait);
    }

    /// Keeps a Sent copy that another attempt won't help soon, and says why.
    pub(super) async fn copy_stuck(&mut self, draft: DraftId, problem: SentCopyProblem) {
        tracing::warn!(
            account = self.account.0,
            ?problem,
            "a Sent copy can't be stored; it is kept"
        );
        self.copy_waits(draft, SENT_COPY_RETRY).await;
        self.shared.send(Event::SentCopyWaiting {
            account: self.account,
            draft,
            problem,
        });
    }

    /// The Sent copy is stored, or none is needed: the outbox lets the message go.
    pub(super) async fn copy_done(&mut self, draft: DraftId, done: SentCopyDone) {
        self.sent_marks.remove(&draft);
        self.copy_refusals.remove(&draft);
        tracing::debug!(account = self.account.0, ?done, "Sent copy done");
        match self.shared.store.sent_copy_done(draft, done).recv().await {
            Ok(recorded) => discard(&self.shared, recorded.orphaned_blobs).await,
            Err(error) => {
                tracing::warn!(account = self.account.0, %error, "a Sent copy couldn't be recorded");
            }
        }
    }
}

impl Poller {
    /// The Sent copy of a sent message: none where the server saves its own; else found from
    /// the mark taken before the send, or appended `\Seen` with the folder's mark recorded
    /// first.
    async fn sent_copy(&mut self, copy: DueSentCopy, seen: u64) -> Result<(), Interrupt> {
        if copy.server_saves {
            self.outbox
                .copy_done(copy.draft, SentCopyDone::ServerSaves)
                .await;
            return Ok(());
        }
        let Some(folder) = copy.folder.clone() else {
            self.outbox
                .copy_stuck(copy.draft, SentCopyProblem::NoFolder)
                .await;
            return Ok(());
        };
        if copy.message_id.is_empty() {
            // Without one an earlier attempt's copy can't be found.
            self.outbox
                .copy_stuck(copy.draft, SentCopyProblem::Unreadable)
                .await;
            return Ok(());
        }
        let _held = race(&self.signals, seen, self.locks.lock(folder.folder)).await?;
        let Some(conn) = self.conn.as_mut() else {
            return Ok(());
        };
        let (mark, retry) = match copy.retry_from {
            Some(uidnext) => (
                Mark {
                    uidvalidity: folder.uidvalidity,
                    uidnext,
                },
                true,
            ),
            None => {
                let before = self.outbox.sent_marks.get(&copy.draft).copied();
                let found = race(
                    &self.signals,
                    seen,
                    write::find(conn, &folder.name_raw, &copy.message_id, before),
                )
                .await?;
                match found {
                    Ok(found) if !found.uids.is_empty() => {
                        self.used = Instant::now();
                        let uid = found.uids.first().copied();
                        self.outbox
                            .copy_done(copy.draft, SentCopyDone::Appended { uid })
                            .await;
                        return Ok(());
                    }
                    Ok(_) => {}
                    Err(error) => {
                        self.copy_failed(&copy, &error).await;
                        return Ok(());
                    }
                }
                match race(
                    &self.signals,
                    seen,
                    write::mark_target(conn, &folder.name_raw),
                )
                .await?
                {
                    Ok(mark) => (mark, false),
                    Err(error) => {
                        self.copy_failed(&copy, &error).await;
                        return Ok(());
                    }
                }
            }
        };
        let uidvalidity = mark.uidvalidity.or(folder.uidvalidity).unwrap_or(0);
        let started = self
            .shared
            .store
            .sent_copy_started(copy.draft, folder.folder, uidvalidity, mark.uidnext)
            .recv()
            .await;
        if !started.is_ok_and(|started| started.applied) {
            return Ok(());
        }
        let blobs = self.shared.blobs.clone();
        let key = copy.blob;
        let bytes = match tokio::task::spawn_blocking(move || blobs.get(&key)).await {
            Ok(Ok(bytes)) => bytes,
            _ => {
                tracing::warn!(
                    account = self.account.0,
                    "a Sent copy's bytes couldn't be read"
                );
                self.outbox
                    .copy_stuck(copy.draft, SentCopyProblem::Unreadable)
                    .await;
                return Ok(());
            }
        };
        let Some(conn) = self.conn.as_mut() else {
            return Ok(());
        };
        let request = Append {
            folder: &folder.name_raw,
            message: &bytes,
            message_id: &copy.message_id,
            flags: Flags::SEEN,
            mark,
            retry,
        };
        let appended = race(&self.signals, seen, write::append(conn, request)).await?;
        self.used = Instant::now();
        match appended {
            Ok(appended) => {
                self.outbox
                    .copy_done(copy.draft, SentCopyDone::Appended { uid: appended.uid })
                    .await;
            }
            Err(error) => self.copy_failed(&copy, &error).await,
        }
        Ok(())
    }

    async fn copy_failed(&mut self, copy: &DueSentCopy, error: &WriteError) {
        tracing::info!(account = self.account.0, %error, "a Sent copy failed");
        if error.is_connection() {
            self.lost();
        }
        let refusals = match error.failure() {
            _ if error.is_connection() => 0,
            WriteFailure::Retry => {
                let refusals = self.outbox.copy_refusals.entry(copy.draft).or_default();
                *refusals += 1;
                *refusals
            }
            WriteFailure::Retarget(_) => 0,
            WriteFailure::QuotaFull => {
                let problem = SentCopyProblem::QuotaFull;
                return self.outbox.copy_stuck(copy.draft, problem).await;
            }
            WriteFailure::Refuse => MAX_ATTEMPTS,
        };
        if refusals >= MAX_ATTEMPTS {
            let problem = SentCopyProblem::Refused;
            return self.outbox.copy_stuck(copy.draft, problem).await;
        }
        let unit = self.jitter.unit();
        let wait = backoff_delay(
            self.config(),
            copy.attempts.max(refusals).saturating_add(2),
            unit,
        )
        .max(self.config().backoff_min);
        self.outbox.copy_waits(copy.draft, wait).await;
    }

    /// The Drafts folder's uploads and deletions that are due.
    pub(super) async fn run_drafts(&mut self, seen: u64) -> Result<(), Interrupt> {
        self.drafts_now = false;
        let now = unix_ms();
        let due = match self.shared.store.due_drafts(self.account, now).recv().await {
            Ok(due) => due,
            Err(error) => {
                tracing::warn!(account = self.account.0, %error, "due drafts couldn't be read");
                self.next_drafts = Some(Instant::now() + self.config().backoff_max);
                return Ok(());
            }
        };
        self.next_drafts = due.next.map(|at| instant_at(at, now));
        for upload in due.uploads {
            self.upload(upload, seen).await?;
            if self.conn.is_none() {
                return Ok(());
            }
        }
        let mut done = Vec::new();
        for deletion in due.deletions {
            if self.delete_copy(&deletion, seen).await? {
                done.push(deletion.id);
            }
            if self.conn.is_none() {
                break;
            }
        }
        if !done.is_empty()
            && let Err(error) = self.shared.store.draft_deletions_done(done).recv().await
        {
            tracing::warn!(account = self.account.0, %error, "draft deletions couldn't be recorded");
        }
        Ok(())
    }

    fn write_failure(&mut self, attempts: u32, error: &WriteError) -> Failure {
        if error.is_connection() {
            self.lost();
        }
        match error.failure() {
            WriteFailure::Refuse => Failure::Permanent,
            _ if attempts + 1 >= MAX_ATTEMPTS => Failure::Permanent,
            _ => {
                let unit = self.jitter.unit();
                let wait =
                    backoff_delay(self.config(), attempts + 2, unit).max(self.config().backoff_min);
                let retry = Instant::now() + wait;
                self.next_drafts = Some(self.next_drafts.map_or(retry, |next| next.min(retry)));
                Failure::Transient {
                    retry_at: Some(unix_ms() + wait.as_millis() as i64),
                }
            }
        }
    }

    /// One draft's copy: appended `\Draft \Seen` with the folder's mark recorded first. A retry
    /// appends again and then removes what earlier attempts left above the mark, since an
    /// older revision shares the Message-ID and can't be told from this one by it.
    async fn upload(&mut self, upload: DraftUpload, seen: u64) -> Result<(), Interrupt> {
        let started_at = Instant::now();
        let folder = upload.folder.clone();
        let message_id = upload.message.message_id.clone();
        let blobs = self.shared.blobs.clone();
        let draft = upload.message.clone();
        let date = unix_seconds();
        let build = move || build_drafts_copy(&blobs, &draft, date);
        let Some(built) = build_copy(&self.shared, &upload, build).await else {
            let retry = Instant::now() + self.config().backoff_min;
            self.next_drafts = Some(self.next_drafts.map_or(retry, |next| next.min(retry)));
            return Ok(());
        };
        let bytes = match built {
            Ok(bytes) if !message_id.is_empty() => bytes,
            _ => {
                let _ = self
                    .shared
                    .store
                    .draft_upload_failed(upload.draft, Failure::Permanent)
                    .recv()
                    .await;
                return Ok(());
            }
        };
        let _held = race(&self.signals, seen, self.locks.lock(folder.folder)).await?;
        let Some(conn) = self.conn.as_mut() else {
            return Ok(());
        };
        let mark = match upload.retry_from {
            Some(uidnext) => Mark {
                uidvalidity: folder.uidvalidity,
                uidnext,
            },
            None => match race(
                &self.signals,
                seen,
                write::mark_target(conn, &folder.name_raw),
            )
            .await?
            {
                Ok(mark) => mark,
                Err(error) => {
                    let failure = self.write_failure(upload.attempts, &error);
                    let _ = self
                        .shared
                        .store
                        .draft_upload_failed(upload.draft, failure)
                        .recv()
                        .await;
                    return Ok(());
                }
            },
        };
        let earlier = if upload.retry_from.is_some() {
            match race(
                &self.signals,
                seen,
                write::find(conn, &folder.name_raw, &message_id, Some(mark)),
            )
            .await?
            {
                Ok(found) => found.uids,
                Err(error) => {
                    let failure = self.write_failure(upload.attempts, &error);
                    let _ = self
                        .shared
                        .store
                        .draft_upload_failed(upload.draft, failure)
                        .recv()
                        .await;
                    return Ok(());
                }
            }
        } else {
            Vec::new()
        };
        let uidvalidity = mark.uidvalidity.or(folder.uidvalidity).unwrap_or(0);
        let recorded = self
            .shared
            .store
            .draft_upload_started(
                upload.draft,
                upload.revision,
                folder.folder,
                uidvalidity,
                mark.uidnext,
            )
            .recv()
            .await;
        if !recorded.is_ok_and(|recorded| recorded.applied) {
            return Ok(());
        }
        let Some(conn) = self.conn.as_mut() else {
            return Ok(());
        };
        let request = Append {
            folder: &folder.name_raw,
            message: &bytes,
            message_id: &message_id,
            flags: Flags::DRAFT.union(Flags::SEEN),
            mark,
            retry: false,
        };
        let appended = race(&self.signals, seen, write::append(conn, request)).await?;
        self.used = Instant::now();
        let appended = match appended {
            Ok(appended) => appended,
            Err(error) => {
                let failure = self.write_failure(upload.attempts, &error);
                let _ = self
                    .shared
                    .store
                    .draft_upload_failed(upload.draft, failure)
                    .recv()
                    .await;
                return Ok(());
            }
        };
        let stale: Vec<u32> = earlier
            .into_iter()
            .filter(|uid| Some(*uid) != appended.uid)
            .collect();
        if let (false, Some(uidvalidity), Some(conn)) =
            (stale.is_empty(), appended.uidvalidity, self.conn.as_mut())
        {
            let folder = OpFolder {
                name_raw: &folder.name_raw,
                uidvalidity,
            };
            if let Err(error) =
                race(&self.signals, seen, write::expunge(conn, folder, &stale)).await?
            {
                tracing::info!(account = self.account.0, %error, "an earlier upload's copy wasn't removed");
                if error.is_connection() {
                    self.lost();
                }
            }
        }
        match self
            .shared
            .store
            .draft_upload_done(upload.draft, upload.revision, appended.uid)
            .recv()
            .await
        {
            Ok(recorded) => {
                self.ops_now |= recorded.ops_queued;
                tracing::debug!(
                    account = self.account.0,
                    attempts = upload.attempts + 1,
                    stale = stale.len(),
                    ms = started_at.elapsed().as_secs_f64() * 1000.0,
                    "draft uploaded"
                );
            }
            Err(error) => {
                tracing::warn!(account = self.account.0, %error, "an upload couldn't be recorded");
            }
        }
        Ok(())
    }

    /// A copy the store holds no row for, by UID or by Message-ID above a mark. True when it
    /// is done (deleted, gone, or the folder's UIDVALIDITY isn't its own any more).
    async fn delete_copy(
        &mut self,
        deletion: &DraftDeletion,
        seen: u64,
    ) -> Result<bool, Interrupt> {
        let _held = race(&self.signals, seen, self.locks.lock(deletion.folder)).await?;
        let Some(conn) = self.conn.as_mut() else {
            return Ok(false);
        };
        let folder = OpFolder {
            name_raw: &deletion.folder_name,
            uidvalidity: deletion.uidvalidity,
        };
        let uids = match &deletion.target {
            DeletionTarget::Uid(uid) => Ok(vec![*uid]),
            DeletionTarget::Search {
                message_id,
                from_uid,
                below_uid,
            } => {
                let mark = Mark {
                    uidvalidity: Some(deletion.uidvalidity),
                    uidnext: *from_uid,
                };
                race(
                    &self.signals,
                    seen,
                    write::find(conn, &deletion.folder_name, message_id, Some(mark)),
                )
                .await?
                .map(|found| {
                    if found.uidvalidity != deletion.uidvalidity {
                        return Vec::new();
                    }
                    found
                        .uids
                        .into_iter()
                        .filter(|uid| below_uid.is_none_or(|below| *uid < below))
                        .collect()
                })
            }
        };
        let deleted = match uids {
            Ok(uids) if uids.is_empty() => Ok(()),
            Ok(uids) => race(&self.signals, seen, write::expunge(conn, folder, &uids))
                .await?
                .map(drop),
            Err(error) => Err(error),
        };
        self.used = Instant::now();
        match deleted {
            Ok(()) | Err(WriteError::UidValidity { .. }) => Ok(true),
            Err(error) => {
                let failure = self.write_failure(deletion.attempts, &error);
                let _ = self
                    .shared
                    .store
                    .draft_deletion_failed(deletion.id, failure)
                    .recv()
                    .await;
                Ok(false)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sealwax_domain::account::{AccountKey, Endpoint, OAuthProvider, Security};
    use sealwax_domain::compose::protect::Protection;
    use sealwax_domain::model::Address;

    /// ADR-032: a draft marked Sign or Encrypt is never sent as it is when GnuPG can't be
    /// reached; an unmarked one is built as before.
    #[test]
    fn a_protected_draft_without_gnupg_is_not_built() {
        let dir = tempfile::tempdir().unwrap();
        let blobs = BlobStore::open(dir.path()).unwrap();
        let mut draft = Draft {
            from: Address::new("Ada", "ada@example.test"),
            to: vec![Address::new("Bob", "bob@example.test")],
            subject: "Plans".into(),
            html: "<div>Plans</div>".into(),
            message_id: "plans@example.test".into(),
            ..Draft::default()
        };
        let sealer = Sealer {
            gpg: None,
            configured: None,
        };
        assert!(build(&blobs, &draft, 1_795_000_000, &sealer).is_ok());
        for (sign, encrypt) in [(true, false), (false, true)] {
            draft.protection = Protection {
                sign,
                encrypt,
                ..Protection::default()
            };
            assert!(matches!(
                build(&blobs, &draft, 1_795_000_000, &sealer),
                Err(Unbuilt::Protection(ProtectionError::NoGnuPG))
            ));
        }
    }

    fn settings(smtp: &str, auth: AuthMethod) -> AccountSettings {
        let endpoint = |host: &str| Endpoint {
            host: host.into(),
            port: 465,
            security: Security::Tls,
            certificate: None,
        };
        AccountSettings {
            key: AccountKey::parse("k").unwrap(),
            name: "n".into(),
            label: None,
            color: None,
            address: "a@example.test".into(),
            incoming: endpoint("imap.example.test"),
            receive: sealwax_domain::account::Receive::Imap,
            smtp: endpoint(smtp),
            username: "a".into(),
            auth,
            signature: None,
            signature_html: None,
            identities: Vec::new(),
            pgp: Default::default(),
            first_sync: Default::default(),
        }
    }

    #[test]
    fn servers_that_save_their_own_sent_copy() {
        for (host, auth, saves) in [
            ("smtp.example.test", AuthMethod::Password, false),
            ("127.0.0.1", AuthMethod::Password, false),
            (
                "smtp-mail.outlook.com",
                AuthMethod::OAuth(OAuthProvider::Microsoft),
                true,
            ),
            ("smtp.office365.com", AuthMethod::Password, true),
            ("SMTP.Gmail.com.", AuthMethod::Password, true),
            ("notgmail.com.example.test", AuthMethod::Password, false),
            ("evilgmail.com", AuthMethod::Password, false),
        ] {
            assert_eq!(server_saves_sent(&settings(host, auth)), saves, "{host}");
        }
    }
}
