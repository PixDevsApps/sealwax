//! A backup restored and then synced (ADR-036), against the fake IMAP server and a small SMTP
//! server (CI, no network beyond 127.0.0.1): whatever the old computer had waiting, the new one
//! sends nothing, changes and deletes nothing on the server, and finds the Sent copy that is
//! there already. Synthetic data only.

mod fake;
mod mock;

use fake::{Fake, Flavor, NOW};
use sealwax_domain::account::{
    AccountKey, AccountSettings, AuthMethod, Endpoint, LoginFailure, Security,
};
use sealwax_domain::compose::Draft;
use sealwax_domain::model::{AccountId, Address, DraftId, FolderId};
use sealwax_domain::triage::Triage;
use sealwax_engine::api::{Command, Event, Password, SyncStatus};
use sealwax_engine::autoconfig::DetectOptions;
use sealwax_engine::imap::SyncOptions;
use sealwax_engine::net::Trust;
use sealwax_engine::service::{Engine, EngineConfig, SecretBackend, SignInOptions, SyncConfig};
use sealwax_infrastructure::accounts::{AccountPaths, Pending, PendingOp};
use sealwax_infrastructure::backup::place::{self, Placed};
use sealwax_infrastructure::backup::seal::Passphrase;
use sealwax_infrastructure::backup::{export, restore};
use sealwax_infrastructure::blobs::BlobStore;
use sealwax_infrastructure::cancel::Cancel;
use sealwax_infrastructure::store::{
    DraftSaved, Prepared, QueueTriage, Resolution, SaveDraft, SendState, Store, StoreOptions,
};
use sealwax_infrastructure::xdg::SealwaxDirs;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

const WAIT: Duration = Duration::from_secs(20);

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

/// Where mail would be sent: it takes any login, counts the messages offered and refuses them
/// for now.
struct Submission {
    tls: mock::Tls,
    port: u16,
    offered: Arc<AtomicUsize>,
}

impl Submission {
    async fn start() -> Submission {
        let tls = mock::tls();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let local = listener.local_addr().unwrap();
        let acceptor = tokio_rustls::TlsAcceptor::from(tls.server.clone());
        let offered = Arc::new(AtomicUsize::new(0));
        let counted = offered.clone();
        tokio::spawn(async move {
            while let Ok((tcp, peer)) = listener.accept().await {
                if sealwax_infrastructure::loopback::from_outside(peer, local) {
                    continue;
                }
                let (acceptor, counted) = (acceptor.clone(), counted.clone());
                tokio::spawn(async move {
                    let Ok(stream) = acceptor.accept(tcp).await else {
                        return;
                    };
                    let mut io = BufReader::new(stream);
                    let mut reply = "220 fake ESMTP\r\n";
                    loop {
                        let written = io.get_mut().write_all(reply.as_bytes()).await;
                        let flushed = io.get_mut().flush().await;
                        let mut line = String::new();
                        if written.and(flushed).is_err()
                            || io.read_line(&mut line).await.unwrap_or(0) == 0
                        {
                            return;
                        }
                        let line = line.to_ascii_uppercase();
                        reply = if line.starts_with("EHLO") {
                            "250-fake\r\n250 AUTH PLAIN\r\n"
                        } else if line.starts_with("AUTH") {
                            "235 2.7.0 ok\r\n"
                        } else if line.starts_with("MAIL") {
                            counted.fetch_add(1, Ordering::Relaxed);
                            "451 4.3.0 later\r\n"
                        } else if line.starts_with("QUIT") {
                            "221 bye\r\n"
                        } else {
                            "250 ok\r\n"
                        };
                    }
                });
            }
        });
        Submission {
            tls,
            port: local.port(),
            offered,
        }
    }

    fn offered(&self) -> usize {
        self.offered.load(Ordering::Relaxed)
    }
}

struct Profile {
    engine: Option<Engine>,
    store: Arc<Store>,
    blobs: BlobStore,
    dirs: SealwaxDirs,
}

impl Profile {
    fn start(dirs: SealwaxDirs, trust: &Trust) -> Profile {
        let blobs = BlobStore::open(&dirs.blobs_dir()).unwrap();
        let options = StoreOptions {
            blobs: Some(blobs.clone()),
            ..StoreOptions::default()
        };
        let store = Arc::new(Store::open(&dirs.store_file(), options).unwrap());
        let sync = SyncConfig {
            options: SyncOptions {
                now: Some(NOW),
                ..SyncOptions::default()
            },
            backoff_min: Duration::from_millis(50),
            backoff_max: Duration::from_millis(200),
            logout_wait: Duration::from_millis(300),
            ..SyncConfig::default()
        };
        let engine = Engine::start(EngineConfig {
            application: "io.github.pixdevsapps.Sealwax.Test".into(),
            store: store.clone(),
            blobs: blobs.clone(),
            paths: AccountPaths::new(&dirs),
            trust: trust.clone(),
            secrets: SecretBackend::Memory,
            detect: DetectOptions::default(),
            microsoft_client_id: None,
            sign_in: SignInOptions::default(),
            sync,
            gpg: None,
        })
        .unwrap();
        Profile {
            engine: Some(engine),
            store,
            blobs,
            dirs,
        }
    }

    fn send(&self, command: Command) {
        let engine = self.engine.as_ref().unwrap();
        engine.commands().try_send(command).unwrap();
    }

    /// Adds the account and syncs it.
    async fn add(&self, fake: &Fake, submission: &Submission) -> AccountId {
        self.send(Command::AddAccount {
            request: 1,
            settings: AccountSettings {
                key: AccountKey::unassigned(),
                name: "Kari".into(),
                label: None,
                color: None,
                address: "kari@example.test".into(),
                incoming: fake.endpoint(),
                receive: sealwax_domain::account::Receive::Imap,
                smtp: Endpoint {
                    host: "127.0.0.1".into(),
                    port: submission.port,
                    security: Security::Tls,
                    certificate: None,
                },
                username: "kari@example.test".into(),
                auth: AuthMethod::Password,
                signature: None,
                signature_html: None,
                identities: Vec::new(),
                pgp: Default::default(),
                first_sync: Default::default(),
            },
            password: Password::new("fake-password".into()),
            sign_in: None,
        });
        self.synced().await
    }

    /// Gives a restored account its password, as the sign-in banner does, and syncs it.
    async fn sign_in(&self, key: AccountKey) -> AccountId {
        self.send(Command::UpdatePassword {
            request: 2,
            key,
            password: Password::new("fake-password".into()),
        });
        self.synced().await
    }

    async fn synced(&self) -> AccountId {
        self.status(SyncStatus::Synced).await
    }

    async fn status(&self, want: SyncStatus) -> AccountId {
        let events = self.engine.as_ref().unwrap().events();
        tokio::time::timeout(WAIT, async {
            loop {
                let event = events.recv().await.expect("the engine stopped");
                if let Event::AccountStatus { account, status } = event
                    && status == want
                {
                    return account;
                }
            }
        })
        .await
        .unwrap_or_else(|_| panic!("not {want:?} in time"))
    }

    async fn folder(&self, account: AccountId, name: &str) -> (FolderId, u32) {
        let folders = self.store.account_folders(account).recv().await.unwrap();
        let found = folders.into_iter().find(|f| f.name_raw == name).unwrap();
        (found.folder, found.uidvalidity.unwrap())
    }

    /// A message waiting to be sent.
    async fn queue(&self, account: AccountId, n: u32) -> DraftId {
        let id = self.draft(account, n).await;
        self.store.queue_send(id, now_ms()).recv().await.unwrap();
        id
    }

    async fn draft(&self, account: AccountId, n: u32) -> DraftId {
        let saved = self.store.save_draft(SaveDraft {
            id: None,
            draft: Draft {
                account,
                from: Address::new("Kari", "kari@example.test"),
                to: vec![Address::new("Ola", "ola@example.test")],
                subject: format!("Utkast {n}"),
                html: format!("<p>Utkast {n}</p>"),
                message_id: format!("d{n}@example.test"),
                ..Draft::default()
            },
            open: false,
            now: 0,
        });
        match saved.recv().await.unwrap() {
            DraftSaved::Saved { id, .. } => id,
            other => panic!("{other:?}"),
        }
    }

    /// Records that the message is being sent.
    async fn begin(&self, id: DraftId, n: u32) {
        let built = format!("Message-ID: <d{n}@example.test>\r\nSubject: {n}\r\n\r\nHei\r\n");
        let prepared = Prepared {
            message_blob: self.blobs.put(built.as_bytes()).unwrap(),
            sent_copy_blob: None,
            size: built.len() as u64,
            envelope_from: "kari@example.test".into(),
            envelope_to: vec!["ola@example.test".into()],
        };
        let queued = self.store.outbox(None).recv().await.unwrap();
        let queued = queued.iter().find(|entry| entry.draft == id).unwrap();
        self.store
            .send_started(queued.turn(), prepared, now_ms())
            .recv()
            .await
            .unwrap();
    }

    fn stop(&mut self) {
        if let Some(engine) = self.engine.take() {
            tokio::task::block_in_place(|| engine.stop());
        }
    }
}

impl Drop for Profile {
    fn drop(&mut self) {
        self.stop();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restored_mailbox_syncs_and_sends_nothing() {
    let fake = Fake::start(Flavor::Qresync).await;
    {
        let mut world = fake.world();
        world.moves = true;
        world.create("INBOX", &[]);
        world.create("Utkast", &["\\Drafts"]);
        world.create("Sendt", &["\\Sent"]);
        world.create("Papirkurv", &["\\Trash"]);
        world.append_many("INBOX", 5, |_| 1);
        world.append_id("Utkast", "d5@example.test", 1, &["\\Draft"]);
        world.append_many("Sendt", 3, |_| 1);
    }
    let submission = Submission::start().await;
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/scratch");
    fs::create_dir_all(&base).unwrap();
    let dir = tempfile::Builder::new()
        .prefix("restored-")
        .tempdir_in(base)
        .unwrap();

    // One file with both servers' certificate authorities.
    let mut roots = Vec::new();
    for trust in [&fake.trust, &submission.tls.trust] {
        let Trust::Roots(path) = trust else { panic!() };
        roots.extend(fs::read(path).unwrap());
    }
    let trust = Trust::Roots(dir.path().join("roots.pem"));
    fs::write(dir.path().join("roots.pem"), roots).unwrap();

    let mut old = Profile::start(SealwaxDirs::under(&dir.path().join("old")), &trust);
    let account = old.add(&fake, &submission).await;
    old.stop();
    let queued = old.queue(account, 1).await;
    let sending = old.queue(account, 2).await;
    old.begin(sending, 2).await;
    let sent = old.queue(account, 3).await;
    old.begin(sent, 3).await;
    old.store.send_done(sent, now_ms()).recv().await.unwrap();
    let (sent_folder, uidvalidity) = old.folder(account, "Sendt").await;
    // Its copy got there long before the mark that was recorded says.
    let copy = fake
        .world()
        .append_id("Sendt", "d3@example.test", 0, &["\\Seen"]);
    old.store
        .sent_copy_started(sent, sent_folder, uidvalidity, copy + 20)
        .recv()
        .await
        .unwrap();
    let (drafts, uidvalidity) = old.folder(account, "Utkast").await;
    for (n, discard) in [(4, true), (5, false)] {
        let id = old.draft(account, n).await;
        let started = old
            .store
            .draft_upload_started(id, 1, drafts, uidvalidity, 1);
        started.recv().await.unwrap();
        let done = old.store.draft_upload_done(id, 1, Some(1));
        done.recv().await.unwrap();
        if discard {
            old.store.discard_draft(id).recv().await.unwrap();
        }
    }
    let (inbox, _) = old.folder(account, "INBOX").await;
    let messages = old.store.folder_messages(inbox).recv().await.unwrap();
    for (message, action) in messages.iter().zip([
        Triage::Delete,
        Triage::Archive,
        Triage::Read(true),
        Triage::Star(true),
    ]) {
        let queued = old.store.queue_triage(QueueTriage {
            action,
            messages: vec![message.id],
            not_before: 0,
        });
        queued.recv().await.unwrap();
    }
    assert!(old.store.pending_ops(account).recv().await.unwrap() > 0);

    let passphrase = || Passphrase::new("korrekt hest batteri stift".into());
    let file = dir.path().join("mail.tar.age");
    let request = export::Request {
        dirs: old.dirs.clone(),
        blobs: old.blobs.clone(),
        target: file.clone(),
        passphrase: passphrase(),
    };
    export::run_lightly(&request, &Cancel::default(), &mut |_| {}).unwrap();
    drop(old);
    let before = fake.world().mailboxes();

    let new = SealwaxDirs::under(&dir.path().join("new"));
    let request = restore::Request {
        dirs: new.clone(),
        source: file,
        passphrase: passphrase(),
    };
    let prepared = restore::run(&request, &Cancel::default(), &mut |_| {});
    let mut prepared = prepared.unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        (prepared.review.held, prepared.review.back_to_drafts),
        (1, 1)
    );
    let accounts = prepared.review.accounts.clone();
    let key = accounts[0].key.clone();
    drop(prepared.make_ready().unwrap());
    drop(prepared);
    assert_eq!(place::finish(&new).unwrap(), Placed::Restored);
    let journal = Pending::new(AccountPaths::new(&new).pending);
    assert_eq!(
        journal.list().unwrap(),
        [(PendingOp::Restored, key.clone())]
    );

    let commands = fake.world().commands.len();
    let new = Profile::start(new, &trust);
    // It has no password until the user types one, and the journal's work is done.
    new.send(Command::Accounts {
        accounts: accounts.clone(),
    });
    let refused = SyncStatus::NeedsSignIn(LoginFailure::WrongPassword);
    assert_eq!(new.status(refused).await, account);
    assert!(journal.list().unwrap().is_empty());
    assert_eq!(new.sign_in(key).await, account);
    // The Sent copy is found, and the message is done.
    let deadline = tokio::time::Instant::now() + WAIT;
    while new.store.draft(sent).recv().await.unwrap().is_some() {
        assert!(tokio::time::Instant::now() < deadline, "no Sent copy");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // The message that wasn't ready to send is a draft again, and goes to the Drafts folder as
    // any that isn't there yet. Nothing else is changed.
    let drafts_before = before["Utkast"].messages.len();
    while fake.world().uids("Utkast").len() == drafts_before {
        assert!(tokio::time::Instant::now() < deadline, "no draft");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(submission.offered(), 0);
    {
        let mut world = fake.world();
        let drafts = world.ids("Utkast");
        assert_eq!(drafts, ["d5@example.test", "d1@example.test"]);
        let uid = world.uids("Utkast")[1];
        let mailbox = world.mailboxes.get_mut("Utkast").unwrap();
        mailbox.messages.remove(&uid);
        for (name, mailbox) in &before {
            let same = |messages: &BTreeMap<u32, fake::Message>| {
                messages
                    .iter()
                    .map(|(uid, m)| (*uid, m.message_id.clone(), m.flags.clone()))
                    .collect::<Vec<_>>()
            };
            let now = &world.mailboxes[name];
            assert_eq!(same(&mailbox.messages), same(&now.messages), "{name}");
        }
        let changing = ["STORE", "MOVE", "COPY", "EXPUNGE", "APPEND"];
        let changed = world.commands[commands..]
            .iter()
            .filter(|command| changing.iter().any(|verb| command.contains(verb)))
            .count();
        assert_eq!(changed, 1);
    }
    let outbox = new.store.outbox(Some(account)).recv().await.unwrap();
    assert_eq!(outbox.len(), 1);
    assert!(outbox[0].draft == sending && outbox[0].restored);
    assert_eq!(outbox[0].state, SendState::Uncertain);
    let back = new.store.draft(queued).recv().await.unwrap().unwrap();
    assert!(back.send.is_none() && back.restored);

    // Only the user's word sends it, and then this server does see it.
    let again = Resolution::SendAgain { not_before: 0 };
    let answered = new.store.resolve_uncertain(sending, again, now_ms());
    assert!(answered.recv().await.unwrap().applied);
    new.send(Command::OutboxQueued { account });
    let deadline = tokio::time::Instant::now() + WAIT;
    while submission.offered() == 0 {
        assert!(tokio::time::Instant::now() < deadline, "never sent");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
