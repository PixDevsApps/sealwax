//! Passwords and OAuth refresh tokens. They live only in the Secret Service keyring, or in
//! memory for the session when no keyring answers; nothing secret is written anywhere else.

use futures_util::StreamExt;
use oo7::zbus;
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zeroize::Zeroizing;

pub type Secret = Zeroizing<Vec<u8>>;

/// How long to wait for the Secret Service before falling back to memory.
const OPEN_TIMEOUT: Duration = Duration::from_secs(5);

/// The Secret Service's name on the session bus.
const SERVICE: &str = "org.freedesktop.secrets";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SecretKind {
    Password,
    RefreshToken,
}

impl SecretKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::RefreshToken => "refresh-token",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error("the keyring is locked")]
    Locked,
    #[error("no keyring answered within {0:?}")]
    Timeout(Duration),
    #[error("keyring error: {0}")]
    Keyring(String),
    /// The Secret Service's answer to a session it doesn't know (its daemon restarted), or no
    /// answer at all: opening the keyring again may help.
    #[error("keyring error: {0}")]
    Lost(String),
}

pub trait SecretStore: Send + Sync {
    /// Stores or replaces the secret of `kind` for `account`. `label` is what keyring browsers show.
    fn store(
        &self,
        account: &str,
        kind: SecretKind,
        label: &str,
        secret: &[u8],
    ) -> impl Future<Output = Result<(), SecretError>> + Send;

    fn read(
        &self,
        account: &str,
        kind: SecretKind,
    ) -> impl Future<Output = Result<Option<Secret>, SecretError>> + Send;

    fn delete(
        &self,
        account: &str,
        kind: SecretKind,
    ) -> impl Future<Output = Result<(), SecretError>> + Send;

    /// Removes every secret of `account`, for account removal.
    fn delete_account(&self, account: &str)
    -> impl Future<Output = Result<(), SecretError>> + Send;
}

/// Secrets for this session only: headless tests and the no-keyring fallback.
#[derive(Default)]
pub struct MemoryStore {
    items: Mutex<HashMap<(String, SecretKind), Secret>>,
}

impl MemoryStore {
    fn items(&self) -> std::sync::MutexGuard<'_, HashMap<(String, SecretKind), Secret>> {
        self.items
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl SecretStore for MemoryStore {
    async fn store(
        &self,
        account: &str,
        kind: SecretKind,
        _label: &str,
        secret: &[u8],
    ) -> Result<(), SecretError> {
        self.items()
            .insert((account.to_owned(), kind), Zeroizing::new(secret.to_vec()));
        Ok(())
    }

    async fn read(&self, account: &str, kind: SecretKind) -> Result<Option<Secret>, SecretError> {
        Ok(self.items().get(&(account.to_owned(), kind)).cloned())
    }

    async fn delete(&self, account: &str, kind: SecretKind) -> Result<(), SecretError> {
        self.items().remove(&(account.to_owned(), kind));
        Ok(())
    }

    async fn delete_account(&self, account: &str) -> Result<(), SecretError> {
        self.items().retain(|(owner, _), _| owner != account);
        Ok(())
    }
}

/// The Secret Service (gnome-keyring on Omarchy), or the portal's file keyring when sandboxed.
///
/// A session with the Secret Service ends with its daemon, so a call that fails for that opens
/// the keyring again and is repeated once. Its prompt may stay open for as long as the user
/// needs, and ends with the daemon too.
pub struct KeyringStore {
    /// Locked while the keyring is opened again, so that calls failing together do it once.
    keyring: tokio::sync::Mutex<Arc<oo7::Keyring>>,
    application: String,
}

impl KeyringStore {
    /// `application` is the app-id; it scopes every item, so debug and release builds and
    /// tests never see each other's secrets.
    pub async fn open(application: &str) -> Result<Self, SecretError> {
        Ok(Self {
            keyring: tokio::sync::Mutex::new(connect().await?),
            application: application.to_owned(),
        })
    }

    /// Runs `call` with the unlocked keyring, and once more with a new session when this one is
    /// lost. `call` must be safe to repeat.
    async fn unlocked<T, F>(&self, call: impl Fn(Arc<oo7::Keyring>) -> F) -> Result<T, SecretError>
    where
        F: Future<Output = Result<T, oo7::Error>>,
    {
        let keyring = self.keyring.lock().await.clone();
        let error = match attempt(&keyring, &call).await {
            Err(error @ SecretError::Lost(_)) => error,
            result => return result,
        };
        match self.reopen(&keyring).await {
            Ok(keyring) => attempt(&keyring, &call).await,
            Err(reopening) => {
                tracing::warn!(error = %reopening, "the keyring couldn't be opened again");
                Err(error)
            }
        }
    }

    /// A new session in place of `lost`, or the one another call has put there meanwhile.
    async fn reopen(&self, lost: &Arc<oo7::Keyring>) -> Result<Arc<oo7::Keyring>, SecretError> {
        let mut held = self.keyring.lock().await;
        if Arc::ptr_eq(&held, lost) {
            *held = connect().await?;
            tracing::info!("the keyring's session was lost; opened it again");
        }
        Ok(held.clone())
    }

    fn attributes<'a>(&'a self, account: &'a str, kind: SecretKind) -> [(&'a str, &'a str); 3] {
        [
            ("application", self.application.as_str()),
            ("account", account),
            ("kind", kind.as_str()),
        ]
    }
}

impl SecretStore for KeyringStore {
    async fn store(
        &self,
        account: &str,
        kind: SecretKind,
        label: &str,
        secret: &[u8],
    ) -> Result<(), SecretError> {
        let attributes = &self.attributes(account, kind);
        self.unlocked(|keyring| async move {
            keyring
                .create_item(label, attributes, oo7::Secret::blob(secret), true)
                .await
        })
        .await
    }

    async fn read(&self, account: &str, kind: SecretKind) -> Result<Option<Secret>, SecretError> {
        let attributes = &self.attributes(account, kind);
        self.unlocked(|keyring| async move {
            let items = keyring.search_items(attributes).await?;
            let Some(item) = items.first() else {
                return Ok(None);
            };
            let secret = item.secret().await?;
            Ok(Some(Zeroizing::new(secret.as_bytes().to_vec())))
        })
        .await
    }

    async fn delete(&self, account: &str, kind: SecretKind) -> Result<(), SecretError> {
        let attributes = &self.attributes(account, kind);
        self.unlocked(|keyring| async move { keyring.delete(attributes).await })
            .await
    }

    async fn delete_account(&self, account: &str) -> Result<(), SecretError> {
        let attributes = &[
            ("application", self.application.as_str()),
            ("account", account),
        ];
        self.unlocked(|keyring| async move { keyring.delete(attributes).await })
            .await
    }
}

async fn connect() -> Result<Arc<oo7::Keyring>, SecretError> {
    tokio::time::timeout(OPEN_TIMEOUT, oo7::Keyring::new())
        .await
        .map_err(|_| SecretError::Timeout(OPEN_TIMEOUT))?
        .map(Arc::new)
        .map_err(keyring_error)
}

/// Runs `call` with the unlocked keyring, for as long as the daemon is there.
async fn attempt<T, F>(
    keyring: &Arc<oo7::Keyring>,
    call: &impl Fn(Arc<oo7::Keyring>) -> F,
) -> Result<T, SecretError>
where
    F: Future<Output = Result<T, oo7::Error>>,
{
    let gone = daemon_gone().await;
    tokio::select! {
        biased;
        result = unlock_and_call(keyring, call) => result,
        () = gone => Err(SecretError::Lost("the Secret Service left the bus".to_owned())),
    }
}

/// Ends when the Secret Service that runs now, or one started later, leaves the bus or is
/// replaced. oo7 waits for a prompt's answer without a limit, and doesn't see that its daemon is
/// gone. Watching starts before this returns, so nothing that happens later is missed.
async fn daemon_gone() -> impl Future<Output = ()> {
    let watching = async {
        let bus = zbus::Connection::session().await?;
        let names = zbus::fdo::DBusProxy::new(&bus).await?;
        names
            .receive_name_owner_changed_with_args(&[(0, SERVICE)])
            .await
    };
    let changes = match tokio::time::timeout(OPEN_TIMEOUT, watching).await {
        Ok(Ok(changes)) => Some(changes),
        // Without a bus there is no Secret Service either, and its calls say so themselves.
        Ok(Err(error)) => {
            tracing::warn!(%error, "the Secret Service can't be watched");
            None
        }
        Err(_) => {
            tracing::warn!("the Secret Service can't be watched: the bus doesn't answer");
            None
        }
    };
    async move {
        let Some(mut changes) = changes else {
            return std::future::pending().await;
        };
        // A change without an old owner is a daemon that starts.
        while let Some(change) = changes.next().await {
            if change.args().is_ok_and(|args| args.old_owner().is_some()) {
                return;
            }
        }
    }
}

async fn unlock_and_call<T, F>(
    keyring: &Arc<oo7::Keyring>,
    call: &impl Fn(Arc<oo7::Keyring>) -> F,
) -> Result<T, SecretError>
where
    F: Future<Output = Result<T, oo7::Error>>,
{
    if keyring.is_locked().await.map_err(keyring_error)? {
        keyring
            .unlock()
            .await
            .map_err(|error| match keyring_error(error) {
                lost @ SecretError::Lost(_) => lost,
                _ => SecretError::Locked,
            })?;
    }
    call(keyring.clone()).await.map_err(keyring_error)
}

/// A daemon that has gone or restarted shows in many ways, depending on the call and on who
/// answers it, so every Secret Service error counts as a lost session except the user's own no.
fn keyring_error(error: oo7::Error) -> SecretError {
    match error {
        oo7::Error::DBus(ref failure) if !matches!(failure, oo7::dbus::Error::Dismissed) => {
            SecretError::Lost(error.to_string())
        }
        _ => SecretError::Keyring(error.to_string()),
    }
}

/// The keyring when one answers, otherwise memory for the session. The app shows a banner when
/// `is_persistent` is false.
pub enum Secrets {
    Keyring(KeyringStore),
    Memory(MemoryStore),
}

impl Secrets {
    pub async fn open(application: &str) -> Self {
        match KeyringStore::open(application).await {
            Ok(store) => Self::Keyring(store),
            Err(error) => {
                tracing::warn!("no keyring, secrets stay in memory for this session: {error}");
                Self::Memory(MemoryStore::default())
            }
        }
    }

    pub fn is_persistent(&self) -> bool {
        matches!(self, Self::Keyring(_))
    }
}

impl SecretStore for Secrets {
    async fn store(
        &self,
        account: &str,
        kind: SecretKind,
        label: &str,
        secret: &[u8],
    ) -> Result<(), SecretError> {
        match self {
            Self::Keyring(store) => store.store(account, kind, label, secret).await,
            Self::Memory(store) => store.store(account, kind, label, secret).await,
        }
    }

    async fn read(&self, account: &str, kind: SecretKind) -> Result<Option<Secret>, SecretError> {
        match self {
            Self::Keyring(store) => store.read(account, kind).await,
            Self::Memory(store) => store.read(account, kind).await,
        }
    }

    async fn delete(&self, account: &str, kind: SecretKind) -> Result<(), SecretError> {
        match self {
            Self::Keyring(store) => store.delete(account, kind).await,
            Self::Memory(store) => store.delete(account, kind).await,
        }
    }

    async fn delete_account(&self, account: &str) -> Result<(), SecretError> {
        match self {
            Self::Keyring(store) => store.delete_account(account).await,
            Self::Memory(store) => store.delete_account(account).await,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runtime() -> tokio::runtime::Runtime {
        crate::runtime().unwrap()
    }

    async fn round_trip(store: &impl SecretStore) {
        let account = "test-account-0001";
        store
            .store(
                account,
                SecretKind::Password,
                "Sealwax test password",
                b"hunter2",
            )
            .await
            .unwrap();
        store
            .store(
                account,
                SecretKind::RefreshToken,
                "Sealwax test token",
                b"token-1",
            )
            .await
            .unwrap();
        store
            .store(
                account,
                SecretKind::RefreshToken,
                "Sealwax test token",
                b"token-2",
            )
            .await
            .unwrap();
        let password = store.read(account, SecretKind::Password).await.unwrap();
        assert_eq!(
            password.as_deref().map(Vec::as_slice),
            Some(&b"hunter2"[..])
        );
        let token = store.read(account, SecretKind::RefreshToken).await.unwrap();
        assert_eq!(token.as_deref().map(Vec::as_slice), Some(&b"token-2"[..]));

        store.delete(account, SecretKind::Password).await.unwrap();
        assert!(
            store
                .read(account, SecretKind::Password)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            store
                .read(account, SecretKind::RefreshToken)
                .await
                .unwrap()
                .is_some()
        );

        store.delete_account(account).await.unwrap();
        assert!(
            store
                .read(account, SecretKind::RefreshToken)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn memory_store_round_trip() {
        runtime().block_on(round_trip(&MemoryStore::default()));
    }

    #[test]
    fn memory_store_keeps_accounts_apart() {
        runtime().block_on(async {
            let store = MemoryStore::default();
            store
                .store("a", SecretKind::Password, "", b"one")
                .await
                .unwrap();
            store
                .store("b", SecretKind::Password, "", b"two")
                .await
                .unwrap();
            store.delete_account("a").await.unwrap();
            assert!(
                store
                    .read("a", SecretKind::Password)
                    .await
                    .unwrap()
                    .is_none()
            );
            let other = store.read("b", SecretKind::Password).await.unwrap();
            assert_eq!(other.as_deref().map(Vec::as_slice), Some(&b"two"[..]));
        });
    }

    /// Talks to the live Secret Service; run with
    /// `cargo test -p sealwax-engine -- --ignored keyring_round_trip` in a desktop session.
    #[test]
    #[ignore = "needs the session's Secret Service"]
    fn keyring_round_trip() {
        runtime().block_on(async {
            let store = KeyringStore::open("io.github.pixdevsapps.Sealwax.Devel.test")
                .await
                .unwrap();
            round_trip(&store).await;
        });
    }

    /// Run on a bus without a Secret Service, as `tools/headless.sh` provides:
    /// `tools/headless.sh <display> cargo test -p sealwax-engine -- --ignored falls_back`.
    #[test]
    #[ignore = "needs a session bus without a Secret Service"]
    fn falls_back_to_memory_without_a_keyring() {
        runtime().block_on(async {
            let secrets = Secrets::open("io.github.pixdevsapps.Sealwax.Devel.test").await;
            assert!(!secrets.is_persistent());
            round_trip(&secrets).await;
        });
    }
}
