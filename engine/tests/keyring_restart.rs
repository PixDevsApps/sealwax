//! A Secret Service whose daemon restarts under a running Sealwax: its sessions end with it, and
//! the store must open a new one by itself. Runs the real gnome-keyring-daemon, so only through
//! `tools/keyring-restart.sh`, which gives it a bus, a home and a keyring of its own. Where the
//! daemon would ask for the keyring's password, `Prompting` stands in for it.

use oo7::zbus;
use sealwax_engine::secrets::{KeyringStore, SecretError, SecretKind, SecretStore};
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::time::{Duration, Instant};
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};

const APPLICATION: &str = "io.github.pixdevsapps.Sealwax.Test";
const ACCOUNT: &str = "restart";
/// Longer than any step takes, so a call that hangs fails the test.
const LIMIT: Duration = Duration::from_secs(40);

/// The running daemon, killed when dropped, as a crash would end it.
struct Daemon(Child);

impl Daemon {
    /// Starts the daemon, with its keyring unlocked unless `locked`, and waits until it answers.
    async fn start(locked: bool) -> Self {
        // Relative to the script's scratch folder: a socket's path holds 108 bytes at most.
        let control = "control";
        let _ = std::fs::remove_dir_all(control);
        let mut command = Command::new("gnome-keyring-daemon");
        command
            .args(["--foreground", "--components=secrets"])
            .arg(format!("--control-directory={control}"))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if !locked {
            command.arg("--unlock");
        }
        let mut child = command.spawn().expect("gnome-keyring-daemon is installed");
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(b"fictional-keyring-password").unwrap();
        drop(stdin);
        let daemon = Self(child);
        for _ in 0..100 {
            if KeyringStore::open(APPLICATION).await.is_ok() {
                return daemon;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("the daemon never answered");
    }

    fn crash(mut self) {
        self.0.kill().unwrap();
        self.0.wait().unwrap();
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

async fn password(store: &KeyringStore) -> Result<Option<Vec<u8>>, SecretError> {
    tokio::time::timeout(LIMIT, store.read(ACCOUNT, SecretKind::Password))
        .await
        .expect("the read ends")
        .map(|secret| secret.map(|secret| secret.to_vec()))
}

async fn save(store: &KeyringStore, secret: &[u8]) -> Result<(), SecretError> {
    let label = "Sealwax test password";
    store
        .store(ACCOUNT, SecretKind::Password, label, secret)
        .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "needs a keyring of its own; run tools/keyring-restart.sh"]
async fn a_restarted_daemon_is_opened_again() {
    let scratch = std::env::var_os("SEALWAX_KEYRING_TEST")
        .expect("run tools/keyring-restart.sh: this must never reach the user's keyring");
    std::env::set_current_dir(scratch).unwrap();

    let daemon = Daemon::start(false).await;
    let store = KeyringStore::open(APPLICATION).await.unwrap();
    save(&store, b"one").await.unwrap();
    assert_eq!(
        password(&store).await.unwrap().as_deref(),
        Some(&b"one"[..])
    );

    // Every account asks at once, as after a lost network.
    daemon.crash();
    let daemon = Daemon::start(false).await;
    let reads = tokio::join!(
        password(&store),
        password(&store),
        password(&store),
        password(&store)
    );
    for read in [reads.0, reads.1, reads.2, reads.3] {
        assert_eq!(read.unwrap().as_deref(), Some(&b"one"[..]));
    }

    // A store and a delete as the first call after a restart.
    daemon.crash();
    let daemon = Daemon::start(false).await;
    save(&store, b"two").await.unwrap();
    assert_eq!(
        password(&store).await.unwrap().as_deref(),
        Some(&b"two"[..])
    );
    daemon.crash();
    let daemon = Daemon::start(false).await;
    store.delete(ACCOUNT, SecretKind::Password).await.unwrap();
    assert_eq!(password(&store).await.unwrap(), None);
    save(&store, b"three").await.unwrap();

    // No daemon at all is an error, never a missing password, and ends once there is one.
    daemon.crash();
    for _ in 0..2 {
        let error = password(&store).await.unwrap_err();
        assert!(matches!(error, SecretError::Lost(_)), "{error:?}");
    }
    let daemon = Daemon::start(false).await;
    assert_eq!(
        password(&store).await.unwrap().as_deref(),
        Some(&b"three"[..])
    );

    // So is a keyring that came back locked: nothing here can ask for its password.
    daemon.crash();
    let daemon = Daemon::start(true).await;
    let error = password(&store).await.unwrap_err();
    assert!(matches!(error, SecretError::Locked), "{error:?}");
    daemon.crash();
    let _daemon = Daemon::start(false).await;
    assert_eq!(
        password(&store).await.unwrap().as_deref(),
        Some(&b"three"[..])
    );
}

const SERVICE: &str = "/org/freedesktop/secrets";
const COLLECTION: &str = "/org/freedesktop/secrets/collection/login";
const PROMPT: &str = "/org/freedesktop/secrets/prompt/p1";

fn path(path: &'static str) -> OwnedObjectPath {
    ObjectPath::from_static_str(path).unwrap().into()
}

/// What a prompting service has been asked, and whether its keyring is still locked.
#[derive(Default)]
struct Asked {
    prompts: AtomicUsize,
    unlocked: AtomicBool,
}

/// A Secret Service with one empty, locked keyring. Its prompt is answered after a while, or never.
struct Prompting(zbus::Connection, Arc<Asked>);

struct Service;
struct Collection(Arc<Asked>);
struct Prompt(Arc<Asked>, Option<Duration>);

#[zbus::interface(name = "org.freedesktop.Secret.Service", crate = "oo7::zbus")]
impl Service {
    fn open_session(
        &self,
        algorithm: &str,
        _input: Value<'_>,
    ) -> zbus::fdo::Result<(OwnedValue, OwnedObjectPath)> {
        if algorithm != "plain" {
            return Err(zbus::fdo::Error::NotSupported("plain only".into()));
        }
        let session = path("/org/freedesktop/secrets/session/s1");
        Ok((Value::from("").try_into().unwrap(), session))
    }

    fn read_alias(&self, _name: &str) -> OwnedObjectPath {
        path(COLLECTION)
    }

    fn unlock(&self, _objects: Vec<OwnedObjectPath>) -> (Vec<OwnedObjectPath>, OwnedObjectPath) {
        (Vec::new(), path(PROMPT))
    }
}

#[zbus::interface(name = "org.freedesktop.Secret.Collection", crate = "oo7::zbus")]
impl Collection {
    #[zbus(property)]
    fn locked(&self) -> bool {
        !self.0.unlocked.load(SeqCst)
    }

    fn search_items(
        &self,
        _attributes: std::collections::HashMap<String, String>,
    ) -> Vec<OwnedObjectPath> {
        Vec::new()
    }
}

#[zbus::interface(name = "org.freedesktop.Secret.Prompt", crate = "oo7::zbus")]
impl Prompt {
    fn prompt(&self, _window: &str, #[zbus(signal_emitter)] emitter: SignalEmitter<'_>) {
        self.0.prompts.fetch_add(1, SeqCst);
        let Some(after) = self.1 else { return };
        let (asked, emitter) = (self.0.clone(), emitter.to_owned());
        tokio::spawn(async move {
            tokio::time::sleep(after).await;
            asked.unlocked.store(true, SeqCst);
            let unlocked = Value::from(vec![path(COLLECTION)]);
            Self::completed(&emitter, false, unlocked).await.unwrap();
        });
    }

    #[zbus(signal)]
    async fn completed(
        emitter: &SignalEmitter<'_>,
        dismissed: bool,
        result: Value<'_>,
    ) -> zbus::Result<()>;
}

impl Prompting {
    /// Takes the Secret Service's name, from another one when there is one.
    async fn start(answered: Option<Duration>) -> Self {
        let asked = Arc::new(Asked::default());
        let prompt = Prompt(asked.clone(), answered);
        let connection = zbus::connection::Builder::session()
            .and_then(|bus| bus.serve_at(SERVICE, Service))
            .and_then(|bus| bus.serve_at(COLLECTION, Collection(asked.clone())))
            .and_then(|bus| bus.serve_at(PROMPT, prompt))
            .unwrap()
            .allow_name_replacements(true)
            .replace_existing_names(true)
            .name("org.freedesktop.secrets")
            .unwrap()
            .build()
            .await
            .unwrap();
        Self(connection, asked)
    }

    /// Waits until the prompt is open in `count` calls.
    async fn asked(&self, count: usize) {
        let started = Instant::now();
        while self.1.prompts.load(SeqCst) < count {
            assert!(started.elapsed() < LIMIT, "the prompt never opened");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    /// Leaves the bus, as the bus sees a crash.
    async fn crash(self) {
        self.0.close().await.unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "needs a bus of its own; run tools/keyring-restart.sh"]
async fn an_open_prompt_ends_with_its_daemon_and_not_before() {
    std::env::var_os("SEALWAX_KEYRING_TEST")
        .expect("run tools/keyring-restart.sh: this must never reach the user's keyring");

    // Someone takes their time to type the password: longer than the keyring may take to open.
    let service = Prompting::start(Some(Duration::from_secs(7))).await;
    let store = KeyringStore::open(APPLICATION).await.unwrap();
    assert_eq!(password(&store).await.unwrap(), None);
    assert_eq!(service.1.prompts.load(SeqCst), 1);
    service.crash().await;

    // The daemon goes with its prompt open: an error for every call, never a missing password.
    let service = Prompting::start(None).await;
    let store = KeyringStore::open(APPLICATION).await.unwrap();
    let (first, second, ()) = tokio::join!(password(&store), password(&store), async {
        service.asked(2).await;
        service.crash().await;
    });
    for read in [first, second] {
        let error = read.unwrap_err();
        assert!(matches!(error, SecretError::Lost(_)), "{error:?}");
    }

    // Another one takes its place: that one asks, once, and its answer counts.
    let service = Prompting::start(None).await;
    let store = KeyringStore::open(APPLICATION).await.unwrap();
    let (read, next) = tokio::join!(password(&store), async {
        service.asked(1).await;
        Prompting::start(Some(Duration::from_millis(100))).await
    });
    assert_eq!(read.unwrap(), None);
    assert_eq!(next.1.prompts.load(SeqCst), 1);
}
