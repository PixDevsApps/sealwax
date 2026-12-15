//! The old secrets of restored accounts (ADR-036). A backup holds no secrets, but the keyring may
//! still have some under the same account key, from before Sealwax was set up anew. The restored
//! `accounts.toml` names the servers those would go to, and it may have been made up by someone
//! who wants them. So the restore writes `restored <key>` into the account journal, and while that
//! stands the keyring's items for the account are deleted before anything else is done with them.
//!
//! Every use of a secret goes through [`Guarded`], so there is no way around it: with a locked
//! keyring the account has no password, and once it is unlocked it has none either.

use crate::secrets::{Secret, SecretError, SecretKind, SecretStore};
use sealwax_infrastructure::accounts::{Pending, PendingOp};
use std::io;

/// A secret store that gives out nothing a restored account had before its restore.
pub(crate) struct Guarded<S> {
    inner: S,
    /// `None` when `inner` can't hold anything old.
    pending: Option<Pending>,
    /// One at a time, so that a new password stored meanwhile isn't taken for an old one.
    forgetting: tokio::sync::Mutex<()>,
}

impl<S: SecretStore> Guarded<S> {
    pub(crate) fn new(inner: S, pending: Pending) -> Self {
        Self {
            inner,
            pending: Some(pending),
            forgetting: tokio::sync::Mutex::default(),
        }
    }

    /// For the memory that stands in for a keyring that doesn't answer: it starts empty, and the
    /// journal must keep what the keyring hasn't done.
    pub(crate) fn unguarded(inner: S) -> Self {
        Self {
            inner,
            pending: None,
            forgetting: tokio::sync::Mutex::default(),
        }
    }

    /// Deletes the old secrets of every restored account. What fails is tried again when the
    /// account's secret is next asked for.
    pub(crate) async fn forget_old(&self) {
        let Some(pending) = &self.pending else {
            return;
        };
        let pending = pending.clone();
        let entries = match blocking(move || pending.list()).await {
            Ok(entries) => entries,
            Err(error) => {
                tracing::warn!(%error, "the account journal could not be read");
                return;
            }
        };
        for (op, key) in entries {
            if op == PendingOp::Restored
                && let Err(error) = self.forget_old_of(key.as_str()).await
            {
                tracing::warn!(%error, "a restored account waits until its old secrets are gone");
            }
        }
    }

    /// Returns once `account` has no secret from before a restore. An error means it may have.
    async fn forget_old_of(&self, account: &str) -> Result<(), SecretError> {
        let Some(pending) = &self.pending else {
            return Ok(());
        };
        let _one = self.forgetting.lock().await;
        let listing = pending.clone();
        let key = blocking(move || listing.list())
            .await
            .map_err(|error| SecretError::Keyring(format!("the account journal: {error}")))?
            .into_iter()
            .find(|(op, key)| *op == PendingOp::Restored && key.as_str() == account);
        let Some((_, key)) = key else {
            return Ok(());
        };
        self.inner.delete_account(account).await?;
        let pending = pending.clone();
        blocking(move || pending.finish(&key))
            .await
            .map_err(|error| SecretError::Keyring(format!("the account journal: {error}")))?;
        tracing::info!("a restored account's old secrets are gone");
        Ok(())
    }
}

impl<S: SecretStore> SecretStore for Guarded<S> {
    async fn store(
        &self,
        account: &str,
        kind: SecretKind,
        label: &str,
        secret: &[u8],
    ) -> Result<(), SecretError> {
        self.forget_old_of(account).await?;
        self.inner.store(account, kind, label, secret).await
    }

    async fn read(&self, account: &str, kind: SecretKind) -> Result<Option<Secret>, SecretError> {
        self.forget_old_of(account).await?;
        self.inner.read(account, kind).await
    }

    async fn delete(&self, account: &str, kind: SecretKind) -> Result<(), SecretError> {
        self.inner.delete(account, kind).await
    }

    async fn delete_account(&self, account: &str) -> Result<(), SecretError> {
        self.inner.delete_account(account).await
    }
}

/// Runs `work` on tokio's blocking pool: the journal's writes fsync.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> io::Result<T> {
    tokio::task::spawn_blocking(work)
        .await
        .unwrap_or_else(|error| Err(io::Error::other(error)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::MemoryStore;
    use sealwax_domain::account::AccountKey;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// A keyring that may be locked.
    #[derive(Default)]
    struct Keyring {
        items: MemoryStore,
        locked: AtomicBool,
    }

    impl Keyring {
        fn open(&self) -> Result<&MemoryStore, SecretError> {
            if self.locked.load(Ordering::SeqCst) {
                Err(SecretError::Locked)
            } else {
                Ok(&self.items)
            }
        }
    }

    impl SecretStore for Keyring {
        async fn store(
            &self,
            account: &str,
            kind: SecretKind,
            label: &str,
            secret: &[u8],
        ) -> Result<(), SecretError> {
            self.open()?.store(account, kind, label, secret).await
        }

        async fn read(
            &self,
            account: &str,
            kind: SecretKind,
        ) -> Result<Option<Secret>, SecretError> {
            self.open()?.read(account, kind).await
        }

        async fn delete(&self, account: &str, kind: SecretKind) -> Result<(), SecretError> {
            self.open()?.delete(account, kind).await
        }

        async fn delete_account(&self, account: &str) -> Result<(), SecretError> {
            self.open()?.delete_account(account).await
        }
    }

    const KINDS: [SecretKind; 2] = [SecretKind::Password, SecretKind::RefreshToken];

    /// A keyring with old secrets for "work" and "home", of which "work" was restored.
    async fn restored() -> (tempfile::TempDir, Pending, Keyring) {
        let dir = tempfile::tempdir().unwrap();
        let pending = Pending::new(dir.path().join("accounts-pending"));
        let key = AccountKey::parse("work").unwrap();
        pending.begin(PendingOp::Restored, &key).unwrap();
        let keyring = Keyring::default();
        for account in ["work", "home"] {
            for kind in KINDS {
                keyring.store(account, kind, "", b"old").await.unwrap();
            }
        }
        (dir, pending, keyring)
    }

    fn text(secret: Option<Secret>) -> Option<String> {
        secret.map(|secret| String::from_utf8(secret.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn a_restored_account_never_gets_its_old_secrets() {
        for kind in KINDS {
            let (_dir, pending, keyring) = restored().await;
            let secrets = Guarded::new(keyring, pending.clone());
            secrets.inner.locked.store(true, Ordering::SeqCst);
            secrets.forget_old().await;
            assert!(secrets.read("work", kind).await.is_err());
            assert!(secrets.store("work", kind, "", b"new").await.is_err());
            assert_eq!(pending.list().unwrap().len(), 1, "still to be done");

            // Unlocked later: whatever is asked first, the old ones are gone.
            secrets.inner.locked.store(false, Ordering::SeqCst);
            assert_eq!(text(secrets.read("work", kind).await.unwrap()), None);
            for kind in KINDS {
                assert_eq!(text(secrets.inner.read("work", kind).await.unwrap()), None);
                let home = secrets.read("home", kind).await.unwrap();
                assert_eq!(text(home).as_deref(), Some("old"), "another account's stay");
            }
            assert!(pending.list().unwrap().is_empty());
            secrets.store("work", kind, "", b"new").await.unwrap();
            secrets.forget_old().await;
            let new = secrets.read("work", kind).await.unwrap();
            assert_eq!(text(new).as_deref(), Some("new"));
        }
    }

    #[tokio::test]
    async fn a_new_password_takes_the_old_token_with_it() {
        let (_dir, pending, keyring) = restored().await;
        let secrets = Guarded::new(keyring, pending);
        let kind = SecretKind::Password;
        secrets.store("work", kind, "", b"new").await.unwrap();
        let token = secrets.read("work", SecretKind::RefreshToken).await;
        assert_eq!(text(token.unwrap()), None);
        let password = secrets.read("work", kind).await.unwrap();
        assert_eq!(text(password).as_deref(), Some("new"));
    }

    #[tokio::test]
    async fn the_start_forgets_them_and_memory_in_a_keyrings_place_does_not() {
        let (_dir, pending, keyring) = restored().await;
        let memory = Guarded::unguarded(MemoryStore::default());
        memory.forget_old().await;
        let password = SecretKind::Password;
        memory.store("work", password, "", b"new").await.unwrap();
        assert!(memory.read("work", password).await.unwrap().is_some());
        assert_eq!(pending.list().unwrap().len(), 1);

        let secrets = Guarded::new(keyring, pending.clone());
        secrets.forget_old().await;
        assert!(pending.list().unwrap().is_empty());
        assert_eq!(
            text(secrets.inner.read("work", password).await.unwrap()),
            None
        );
    }

    #[tokio::test]
    async fn a_journal_that_cant_be_read_gives_out_nothing() {
        let (dir, _, keyring) = restored().await;
        let secrets = Guarded::new(keyring, Pending::new(dir.path().to_owned()));
        assert!(secrets.read("home", SecretKind::Password).await.is_err());
    }
}
