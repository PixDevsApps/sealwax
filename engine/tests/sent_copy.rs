//! A sent message whose copy the Sent folder doesn't take, against the fake IMAP server: the
//! outbox holds what may be the only copy there is, so it stays until the copy is stored or the
//! user gives it up, and the user is told. Synthetic data only.

mod fake;
mod mock;

use fake::{Fake, Flavor, NOW};
use sealwax_domain::account::{AccountKey, AccountSettings, AuthMethod, Endpoint, Security};
use sealwax_domain::compose::Draft;
use sealwax_domain::model::{AccountId, Address, DraftId};
use sealwax_engine::api::{Command, Event, Password, SentCopyProblem, SyncStatus};
use sealwax_engine::autoconfig::DetectOptions;
use sealwax_engine::imap::SyncOptions;
use sealwax_engine::net::Trust;
use sealwax_engine::service::{Engine, EngineConfig, SecretBackend, SignInOptions, SyncConfig};
use sealwax_infrastructure::accounts::AccountPaths;
use sealwax_infrastructure::blobs::BlobStore;
use sealwax_infrastructure::store::{
    DraftSaved, Prepared, SaveDraft, SendState, SentCopyDone, Store, StoreOptions,
};
use sealwax_infrastructure::xdg::SealwaxDirs;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const WAIT: Duration = Duration::from_secs(20);
const APPEND: &str = "APPEND \"Sendt\"";

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

struct Profile {
    engine: Option<Engine>,
    store: Arc<Store>,
    blobs: BlobStore,
}

impl Profile {
    fn start(dirs: &SealwaxDirs, trust: &Trust) -> Profile {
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
            paths: AccountPaths::new(dirs),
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
        }
    }

    fn send(&self, command: Command) {
        let engine = self.engine.as_ref().unwrap();
        engine.commands().try_send(command).unwrap();
    }

    /// Adds the account and syncs it.
    async fn add(&self, fake: &Fake) -> AccountId {
        self.add_sending_through(fake, "127.0.0.1").await
    }

    async fn add_sending_through(&self, fake: &Fake, smtp: &str) -> AccountId {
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
                    host: smtp.into(),
                    port: 1,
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

    /// A message the submission server took, whose Sent copy is due.
    async fn sent(&self, account: AccountId, n: u32) -> DraftId {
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
        let DraftSaved::Saved { id, .. } = saved.recv().await.unwrap() else {
            panic!("not saved")
        };
        self.store.queue_send(id, now_ms()).recv().await.unwrap();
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
        let started = self.store.send_started(queued.turn(), prepared, now_ms());
        started.recv().await.unwrap();
        let done = self.store.send_done(id, now_ms()).recv().await.unwrap();
        assert!(done.applied);
        id
    }

    /// The next word that a Sent copy waits.
    async fn waiting(&self) -> (DraftId, SentCopyProblem) {
        let events = self.engine.as_ref().unwrap().events();
        tokio::time::timeout(WAIT, async {
            loop {
                let event = events.recv().await.expect("the engine stopped");
                if let Event::SentCopyWaiting { draft, problem, .. } = event {
                    return (draft, problem);
                }
            }
        })
        .await
        .expect("no word of the Sent copy in time")
    }

    /// The message's bytes, still in the outbox.
    async fn kept(&self, id: DraftId) -> Vec<u8> {
        let entries = self.store.outbox(None).recv().await.unwrap();
        let entry = entries
            .into_iter()
            .find(|entry| entry.draft == id)
            .expect("the message left the outbox");
        assert_eq!(entry.state, SendState::Sent);
        self.blobs.get(&entry.sent_copy.unwrap()).unwrap()
    }

    /// The user's Try Again.
    async fn again(&self, account: AccountId, id: DraftId) {
        let due = self.store.sent_copy_failed(id, now_ms()).recv().await;
        assert!(due.unwrap().applied);
        self.send(Command::OutboxQueued { account });
    }

    /// Waits until the outbox lets the message go.
    async fn gone(&self, id: DraftId) {
        tokio::time::timeout(WAIT, async {
            while self.store.draft(id).recv().await.unwrap().is_some() {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("still kept");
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

async fn started(sent_folder: bool) -> (Fake, tempfile::TempDir, Profile, AccountId) {
    let (fake, dir, profile) = profile(sent_folder).await;
    let account = profile.add(&fake).await;
    (fake, dir, profile, account)
}

async fn profile(sent_folder: bool) -> (Fake, tempfile::TempDir, Profile) {
    let fake = Fake::start(Flavor::Qresync).await;
    {
        let mut world = fake.world();
        world.create("INBOX", &[]);
        if sent_folder {
            world.create("Sendt", &["\\Sent"]);
        }
        world.append_many("INBOX", 2, |_| 1);
    }
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::start(&SealwaxDirs::under(dir.path()), &fake.trust);
    (fake, dir, profile)
}

fn stored(fake: &Fake) -> usize {
    fake.world().mailboxes["Sendt"].messages.len()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sent_message_stays_until_the_sent_folder_takes_it() {
    for (reply, times, problem) in [
        (
            "NO [OVERQUOTA] the mailbox is full",
            1,
            SentCopyProblem::QuotaFull,
        ),
        ("NO [CANNOT] not here", 1, SentCopyProblem::Refused),
        ("BAD what", 1, SentCopyProblem::Refused),
        // No reason named: tried again a few times before the user hears of it.
        ("NO not now", 5, SentCopyProblem::Refused),
    ] {
        let (fake, _dir, profile, account) = started(true).await;
        for _ in 0..times {
            fake.world().refuse(APPEND, reply);
        }
        let id = profile.sent(account, 1).await;
        profile.send(Command::OutboxQueued { account });
        assert_eq!(profile.waiting().await, (id, problem), "{reply}");
        let kept = profile.kept(id).await;
        assert!(kept.ends_with(b"Hei\r\n"), "{reply}");
        assert_eq!(stored(&fake), 0, "{reply}");
        // The server takes it now.
        profile.again(account, id).await;
        profile.gone(id).await;
        assert_eq!(stored(&fake), 1, "{reply}");
        assert!(profile.store.outbox(None).recv().await.unwrap().is_empty());
    }
}

/// The account sends through a server that keeps copies of its own now, but this message went out
/// before that: its copy is still Sealwax's to store.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_copy_stays_when_the_account_moves_to_a_server_that_saves_its_own() {
    let (fake, _dir, profile) = profile(true).await;
    let account = profile.add_sending_through(&fake, "smtp.gmail.com").await;
    fake.world()
        .refuse(APPEND, "NO [OVERQUOTA] the mailbox is full");
    let id = profile.sent(account, 1).await;
    profile.send(Command::OutboxQueued { account });
    assert_eq!(profile.waiting().await, (id, SentCopyProblem::QuotaFull));
    profile.kept(id).await;
    profile.again(account, id).await;
    profile.gone(id).await;
    assert_eq!(stored(&fake), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sent_message_stays_without_a_sent_folder_until_the_user_gives_it_up() {
    let (_fake, _dir, profile, account) = started(false).await;
    let id = profile.sent(account, 1).await;
    profile.send(Command::OutboxQueued { account });
    assert_eq!(profile.waiting().await, (id, SentCopyProblem::NoFolder));
    profile.kept(id).await;
    // Tried again, it says so again.
    profile.again(account, id).await;
    assert_eq!(profile.waiting().await, (id, SentCopyProblem::NoFolder));
    let done = profile.store.sent_copy_done(id, SentCopyDone::Discarded);
    let done = done.recv().await.unwrap();
    assert!(done.applied);
    assert_eq!(done.orphaned_blobs.len(), 1);
    assert!(profile.store.draft(id).recv().await.unwrap().is_none());
}
