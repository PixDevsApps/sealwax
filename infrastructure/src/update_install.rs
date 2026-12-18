//! Update Now's local half (ADR-021 amendment, 2026-12-18): whether this Sealwax can install its
//! own update, the downloaded package's signature checked against the release key the package
//! ships, and the install through polkit's `pkexec` and the package's root helper
//! (`packaging/install-update`). The helper reads the files as the user who asked, checks the
//! signature again as root, and has pacman install only a newer Sealwax. The desktop's polkit
//! agent asks for the password; Sealwax never sees it.

use std::fs;
use std::io;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Where the package puts Sealwax.
pub const PROGRAM: &str = "/usr/bin/sealwax";
/// The package's root helper; its polkit action (`io.github.pixdevsapps.Sealwax.install-update`)
/// names this path.
pub const HELPER: &str = "/usr/lib/sealwax/install-update";
/// The public key releases are signed with, as a binary keyring for `gpgv`.
pub const KEYRING: &str = "/usr/share/sealwax/release-key.gpg";
pub const PKEXEC: &str = "/usr/bin/pkexec";
pub const GPGV: &str = "/usr/bin/gpgv";

/// The largest package downloaded and installed; the helper has the same limit.
pub const MAX_PACKAGE: u64 = 256 * 1024 * 1024;
/// The largest signature; a detached one is a few hundred bytes.
pub const MAX_SIGNATURE: u64 = 16 * 1024;

/// The programs and files an install needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installer {
    /// The program that must be the one running: the package's.
    pub program: PathBuf,
    pub helper: PathBuf,
    pub keyring: PathBuf,
    pub pkexec: PathBuf,
    pub gpgv: PathBuf,
}

/// Why an update wasn't installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InstallError {
    /// The password dialog was closed (pkexec's 126).
    #[error("the password wasn't given")]
    Dismissed,
    /// polkit refused, or no agent could ask for the password (pkexec's 127).
    #[error("the system didn't allow the install")]
    NotAllowed,
    #[error("the package's signature didn't verify")]
    Unverified,
    /// Not a Sealwax package, not newer than the one installed, or no Sealwax installed with
    /// pacman.
    #[error("the package isn't a newer Sealwax")]
    NotNewer,
    /// pacman's database is locked: another install or a system update is running.
    #[error("another install is running")]
    Busy,
    #[error("pacman couldn't install the package")]
    Failed,
    #[error("the install couldn't be started")]
    NotStarted,
}

impl Installer {
    /// The installed package's.
    pub fn system() -> Self {
        Self {
            program: PROGRAM.into(),
            helper: HELPER.into(),
            keyring: KEYRING.into(),
            pkexec: PKEXEC.into(),
            gpgv: GPGV.into(),
        }
    }

    /// Whether Update Now can install: the package's Sealwax is the one running, its helper
    /// and key are there, and so are polkit's `pkexec` and GnuPG's `gpgv`. Not in a build from
    /// source, which runs from elsewhere, nor in a Flatpak.
    pub fn available(&self) -> bool {
        running_program().is_some_and(|running| running == self.program)
            && [&self.helper, &self.keyring, &self.pkexec, &self.gpgv]
                .iter()
                .all(|path| path.is_file())
    }

    /// Whether `signature` is a good signature of `package` by the release key. Checked here
    /// first, so a bad download never asks for the password; the helper checks it again.
    pub fn verify(&self, package: &Path, signature: &Path) -> Result<(), InstallError> {
        let small = fs::metadata(signature).is_ok_and(|meta| meta.len() <= MAX_SIGNATURE);
        if !small {
            return Err(InstallError::Unverified);
        }
        let home = package
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("gnupg");
        let verified = verify_in(&self.gpgv, &self.keyring, &home, package, signature);
        let _ = fs::remove_dir_all(&home);
        match verified {
            Ok(true) => Ok(()),
            Ok(false) => Err(InstallError::Unverified),
            Err(error) => {
                tracing::warn!(%error, "gpgv couldn't run");
                Err(InstallError::Unverified)
            }
        }
    }

    /// Installs `package` as root through `pkexec` and the helper. Blocks until the password
    /// dialog is answered and pacman has finished.
    pub fn install(&self, package: &Path, signature: &Path) -> Result<(), InstallError> {
        let status = Command::new(&self.pkexec)
            .arg("--disable-internal-agent")
            .arg(&self.helper)
            .arg(package)
            .arg(signature)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let status = match status {
            Ok(status) => status,
            Err(error) => {
                tracing::warn!(%error, "pkexec couldn't start");
                return Err(InstallError::NotStarted);
            }
        };
        match status.code() {
            Some(0) => Ok(()),
            code => {
                tracing::info!(?code, "the update wasn't installed");
                Err(outcome(code))
            }
        }
    }
}

/// What the helper's or pkexec's exit code means (`packaging/install-update` lists the
/// helper's).
fn outcome(code: Option<i32>) -> InstallError {
    match code {
        Some(126) => InstallError::Dismissed,
        Some(127) => InstallError::NotAllowed,
        Some(3 | 4) => InstallError::Unverified,
        Some(5) => InstallError::NotNewer,
        Some(6) => InstallError::Busy,
        _ => InstallError::Failed,
    }
}

fn verify_in(
    gpgv: &Path,
    keyring: &Path,
    home: &Path,
    package: &Path,
    signature: &Path,
) -> io::Result<bool> {
    let _ = fs::remove_dir_all(home);
    fs::DirBuilder::new().mode(0o700).create(home)?;
    let output = Command::new(gpgv)
        .env_clear()
        .env("LC_ALL", "C")
        .arg("--homedir")
        .arg(home)
        .arg("--keyring")
        .arg(keyring)
        .args(["--status-fd", "1", "--"])
        .arg(signature)
        .arg(package)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()?;
    let valid = output
        .stdout
        .split(|&byte| byte == b'\n')
        .any(|line| line.starts_with(b"[GNUPG:] VALIDSIG "));
    Ok(output.status.success() && valid)
}

/// This program's path. An update may have replaced the file meanwhile, and Linux then adds a
/// word to the old one's name: the new one is meant.
pub fn running_program() -> Option<PathBuf> {
    let path = std::env::current_exe().ok()?;
    let bytes = path.as_os_str().as_bytes();
    let bytes = bytes.strip_suffix(b" (deleted)").unwrap_or(bytes);
    Some(std::ffi::OsString::from_vec(bytes.to_vec()).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn installer(dir: &Path, pkexec: &str) -> Installer {
        let helper = script(dir, "install-update", "exit 0");
        let keyring = dir.join("release-key.gpg");
        fs::write(&keyring, b"key").unwrap();
        Installer {
            program: running_program().unwrap(),
            helper,
            keyring,
            pkexec: script(dir, "pkexec", pkexec),
            gpgv: script(dir, "gpgv", "exit 0"),
        }
    }

    #[test]
    fn only_the_packages_own_sealwax_installs() {
        let dir = tempfile::tempdir().unwrap();
        let mut installer = installer(dir.path(), "exit 0");
        assert!(installer.available());
        installer.program = PROGRAM.into();
        assert!(
            !installer.available(),
            "a test program isn't /usr/bin/sealwax"
        );
        let mut missing = self::installer(dir.path(), "exit 0");
        missing.helper = dir.path().join("none");
        assert!(!missing.available());
        let mut missing = self::installer(dir.path(), "exit 0");
        missing.keyring = dir.path().join("none");
        assert!(!missing.available());
        let mut missing = self::installer(dir.path(), "exit 0");
        missing.pkexec = dir.path().join("none");
        assert!(!missing.available());
    }

    #[test]
    fn the_helper_gets_the_package_and_the_signature() {
        let dir = tempfile::tempdir().unwrap();
        let seen = dir.path().join("seen");
        let installer = installer(
            dir.path(),
            &format!("printf '%s\\n' \"$@\" > '{}'", seen.display()),
        );
        let package = dir.path().join("package");
        let signature = dir.path().join("signature");
        assert_eq!(installer.install(&package, &signature), Ok(()));
        let arguments = fs::read_to_string(&seen).unwrap();
        assert_eq!(
            arguments.lines().collect::<Vec<_>>(),
            [
                "--disable-internal-agent",
                &*installer.helper.to_string_lossy(),
                &*package.to_string_lossy(),
                &*signature.to_string_lossy(),
            ]
        );
    }

    #[test]
    fn exit_codes() {
        let dir = tempfile::tempdir().unwrap();
        for (code, error) in [
            (126, InstallError::Dismissed),
            (127, InstallError::NotAllowed),
            (2, InstallError::Failed),
            (3, InstallError::Unverified),
            (4, InstallError::Unverified),
            (5, InstallError::NotNewer),
            (6, InstallError::Busy),
            (7, InstallError::Failed),
            (1, InstallError::Failed),
        ] {
            let installer = installer(dir.path(), &format!("exit {code}"));
            let file = dir.path().join("file");
            assert_eq!(installer.install(&file, &file), Err(error), "{code}");
        }
        let mut gone = installer(dir.path(), "exit 0");
        gone.pkexec = dir.path().join("none");
        let file = dir.path().join("file");
        assert_eq!(gone.install(&file, &file), Err(InstallError::NotStarted));
        let killed = installer(dir.path(), "kill -9 $$");
        assert_eq!(killed.install(&file, &file), Err(InstallError::Failed));
    }

    #[test]
    fn running_program_drops_the_deleted_mark() {
        assert!(running_program().is_some_and(|path| path.is_file()));
    }
}
