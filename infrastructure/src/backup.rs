//! The encrypted backup's file (ADR-036): a tar archive ([`tar`]) inside an age file locked
//! with a passphrase ([`seal`]), its contents written and checked by [`archive`]. The `age` and
//! `tar` programs open it without Sealwax. Those three take bytes and give them back; [`export`],
//! [`restore`] and [`place`] are what know the store and the settings folders.
//!
//! A backup is untrusted input whoever made it: the passphrase shows only that its maker knew
//! it. Nothing read from one may be used before [`archive::ArchiveReader::next`] has returned
//! `None`, which it does once the whole file has been read and agrees with its own record.

pub mod archive;
pub mod export;
pub mod place;
pub mod restore;
pub mod seal;
mod settings;
mod staging;
pub mod tar;

use crate::xdg::SealwaxDirs;
use std::io;

/// Removes what a crash left of a backup being made or read; nothing while one is, and not what
/// waits to be moved into place ([`place`]).
pub fn clear_leftovers(dirs: &SealwaxDirs) {
    staging::clear(dirs, export::STAGING_DIR);
    place::clear(dirs);
}

/// Why a backup can't be read.
#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    #[error("the file is not a Sealwax backup")]
    NotABackup,
    /// Or the few bytes that hold the passphrase's lock are damaged: age can't tell the two
    /// apart.
    #[error("the passphrase is wrong")]
    WrongPassphrase,
    /// Its passphrase would take more memory and time to check than Sealwax's own ever does.
    #[error("the file asks for too much work to open")]
    TooMuchWork,
    #[error("a newer Sealwax made the backup")]
    Newer,
    #[error("the backup is damaged: {0}")]
    Damaged(&'static str),
    #[error("the backup couldn't be read: {0}")]
    Io(io::Error),
}

/// age reports a changed or cut-short file as `InvalidData` or `UnexpectedEof`; anything else is
/// the disk's.
impl From<io::Error> for ReadError {
    fn from(error: io::Error) -> ReadError {
        match error.kind() {
            io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof => {
                ReadError::Damaged("its bytes were changed or cut short")
            }
            _ => ReadError::Io(error),
        }
    }
}
