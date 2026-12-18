//! `Installer::verify` against the real `gpgv`, with throwaway keys made by the real `gpg`
//! (Update Now, ADR-021 amendment of 2026-12-18). Skipped where GnuPG isn't installed.

use sealwax_infrastructure::update_install::{InstallError, Installer, MAX_SIGNATURE};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

struct Key {
    home: tempfile::TempDir,
}

impl Drop for Key {
    fn drop(&mut self) {
        let _ = Command::new("gpgconf")
            .arg("--homedir")
            .arg(self.home.path())
            .args(["--kill", "all"])
            .status();
    }
}

impl Key {
    fn new(user: &str) -> Option<Key> {
        which("gpg")?;
        let home = tempfile::Builder::new()
            .prefix("g")
            .tempdir_in("/tmp")
            .ok()?;
        let key = Key { home };
        let made = key
            .gpg(&[
                "--passphrase",
                "",
                "--quick-gen-key",
                user,
                "future-default",
                "sign",
                "never",
            ])
            .status()
            .ok()?
            .success();
        assert!(made, "the test key couldn't be made");
        Some(key)
    }

    fn gpg(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new("gpg");
        command
            .env("GNUPGHOME", self.home.path())
            .args(["--batch", "--yes", "--no-tty", "--quiet"])
            .args(arguments)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command
    }

    fn run(&self, arguments: &[&str]) {
        let ran = self.gpg(arguments).status().unwrap();
        assert!(ran.success(), "gpg {arguments:?}");
    }

    /// The public key as a binary keyring, as the package installs it.
    fn export(&self, to: &Path) {
        self.run(&["--output", &to.to_string_lossy(), "--export"]);
    }

    fn sign(&self, file: &Path, to: &Path, how: &str) {
        self.run(&[
            how,
            "--output",
            &to.to_string_lossy(),
            &file.to_string_lossy(),
        ]);
    }
}

fn which(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|folder| folder.join(name))
        .find(|path| path.is_file())
}

fn installer(keyring: PathBuf) -> Option<Installer> {
    Some(Installer {
        keyring,
        gpgv: which("gpgv")?,
        ..Installer::system()
    })
}

#[test]
fn only_a_good_signature_by_the_release_key() {
    let (Some(release), Some(other)) = (
        Key::new("Sealwax release test"),
        Key::new("Somebody else test"),
    ) else {
        eprintln!("GnuPG isn't installed: skipped");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let keyring = dir.path().join("release-key.gpg");
    release.export(&keyring);
    let Some(installer) = installer(keyring) else {
        eprintln!("gpgv isn't installed: skipped");
        return;
    };
    let download = dir.path().join("update");
    fs::create_dir(&download).unwrap();
    let package = download.join("sealwax-x86_64.pkg.tar.zst");
    fs::write(&package, b"the package").unwrap();
    let signature = download.join("sealwax-x86_64.pkg.tar.zst.sig");

    release.sign(&package, &signature, "--detach-sign");
    assert_eq!(installer.verify(&package, &signature), Ok(()));
    assert!(!download.join("gnupg").exists(), "the check's folder stays");

    fs::write(&package, b"another package").unwrap();
    assert_eq!(
        installer.verify(&package, &signature),
        Err(InstallError::Unverified),
        "changed after signing"
    );

    other.sign(&package, &signature, "--detach-sign");
    assert_eq!(
        installer.verify(&package, &signature),
        Err(InstallError::Unverified),
        "another key"
    );

    // A signed message carries what it signs; the package beside it would go unchecked.
    release.sign(&package, &signature, "--sign");
    assert_eq!(
        installer.verify(&package, &signature),
        Err(InstallError::Unverified),
        "not a detached signature"
    );

    release.sign(&package, &signature, "--detach-sign");
    let mut padded = fs::read(&signature).unwrap();
    padded.resize(MAX_SIGNATURE as usize + 1, 0);
    fs::write(&signature, padded).unwrap();
    assert_eq!(
        installer.verify(&package, &signature),
        Err(InstallError::Unverified),
        "too large"
    );

    fs::remove_file(&signature).unwrap();
    assert_eq!(
        installer.verify(&package, &signature),
        Err(InstallError::Unverified),
        "no signature"
    );
}
