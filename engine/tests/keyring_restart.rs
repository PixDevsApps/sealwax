//! A Secret Service whose daemon restarts under a running Sealwax: its sessions end with it, and
//! the store must open a new one by itself. Runs the real gnome-keyring-daemon, so only through
//! `tools/keyring-restart.sh`, which gives it a bus, a home and a keyring of its own.

use sealwax_engine::secrets::{KeyringStore, SecretError, SecretKind, SecretStore};
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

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
