//! The lock around a backup: age's passphrase (scrypt) recipient, through the `age` crate and
//! only here, so another implementation of the format could take its place.

use super::ReadError;
use age::secrecy::SecretString;
use age::{DecryptError, Decryptor, Encryptor, scrypt};
use std::io::{self, BufRead, Read, Write};
use std::iter;

/// scrypt's work factor for a new backup, as a power of two: 256 MiB of memory, about half a
/// second here (2026-12-15), and the `age` tool's own. Fixed rather than fitted to the computer,
/// so a backup from a fast one opens on a slow one.
const WORK_FACTOR: u8 = 18;
/// The most a file may ask for: 1 GiB of memory.
const MAX_WORK_FACTOR: u8 = 20;
/// The longest header read. A passphrase's is about 150 bytes, and age requires it to be the
/// only recipient.
const MAX_HEADER: u64 = 1024;
/// How a header's last line begins.
const HEADER_END: &[u8] = b"\n--- ";

/// A backup's passphrase, wiped from memory when it is dropped and never shown. It is used as
/// typed, with no Unicode normalisation, as the `age` tool does.
#[derive(Clone)]
pub struct Passphrase(SecretString);

impl Passphrase {
    pub fn new(passphrase: String) -> Passphrase {
        Passphrase(SecretString::from(passphrase))
    }
}

/// Encrypts what is written to it. Without [`Sealed::finish`] the file is incomplete, and
/// opening it fails at its end.
pub struct Sealed<W: Write>(age::stream::StreamWriter<W>);

impl<W: Write> Sealed<W> {
    /// Writes the last chunk and returns the output, not yet flushed or synced.
    pub fn finish(self) -> io::Result<W> {
        self.0.finish()
    }
}

impl<W: Write> Write for Sealed<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

/// Starts an encrypted file in `output`. Takes about half a second and 256 MiB.
pub fn seal<W: Write>(output: W, passphrase: &Passphrase) -> io::Result<Sealed<W>> {
    seal_with(output, passphrase, WORK_FACTOR)
}

fn seal_with<W: Write>(
    output: W,
    passphrase: &Passphrase,
    work_factor: u8,
) -> io::Result<Sealed<W>> {
    let mut recipient = scrypt::Recipient::new(passphrase.0.clone());
    recipient.set_work_factor(work_factor);
    Encryptor::with_recipients(iter::once(&recipient as &dyn age::Recipient))
        .map_err(io::Error::other)?
        .wrap_output(output)
        .map(Sealed)
}

/// Opens an encrypted file. What the reader gives is authenticated chunk by chunk, but a file cut
/// short shows only at its end, so nothing may be used before that.
pub fn open<R: BufRead>(
    mut input: R,
    passphrase: &Passphrase,
) -> Result<impl Read + use<R>, ReadError> {
    let mut head = Vec::new();
    input.by_ref().take(MAX_HEADER).read_to_end(&mut head)?;
    if !has_whole_header(&head) {
        return Err(ReadError::NotABackup);
    }
    let decryptor = Decryptor::new_buffered(io::Cursor::new(head).chain(input)).map_err(refused)?;
    if !decryptor.is_scrypt() {
        return Err(ReadError::NotABackup);
    }
    let mut identity = scrypt::Identity::new(passphrase.0.clone());
    identity.set_max_work_factor(MAX_WORK_FACTOR);
    decryptor
        .decrypt(iter::once(&identity as &dyn age::Identity))
        .map_err(refused)
}

fn has_whole_header(head: &[u8]) -> bool {
    head.windows(HEADER_END.len())
        .position(|bytes| bytes == HEADER_END)
        .is_some_and(|at| head[at + HEADER_END.len()..].contains(&b'\n'))
}

fn refused(error: DecryptError) -> ReadError {
    match error {
        DecryptError::DecryptionFailed
        | DecryptError::KeyDecryptionFailed
        | DecryptError::NoMatchingKeys => ReadError::WrongPassphrase,
        DecryptError::ExcessiveWork { .. } => ReadError::TooMuchWork,
        DecryptError::InvalidMac => ReadError::Damaged("its header was changed"),
        DecryptError::Io(error) => error.into(),
        _ => ReadError::NotABackup,
    }
}

/// Like [`seal`], with a lock that takes no time, for tests.
#[cfg(any(test, feature = "test-support"))]
pub fn seal_lightly<W: Write>(output: W, passphrase: &Passphrase) -> io::Result<Sealed<W>> {
    seal_with(output, passphrase, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passphrase() -> Passphrase {
        Passphrase::new("fire fiktive ord på rad".into())
    }

    fn sealed(bytes: &[u8]) -> Vec<u8> {
        let mut file = seal_lightly(Vec::new(), &passphrase()).unwrap();
        file.write_all(bytes).unwrap();
        file.finish().unwrap()
    }

    fn opened(file: &[u8], passphrase: &Passphrase) -> Result<Vec<u8>, ReadError> {
        let mut bytes = Vec::new();
        open(file, passphrase)?.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    #[test]
    fn what_is_sealed_opens_with_its_passphrase_only() {
        for length in [0, 1, 65_535, 65_536, 65_537, 200_000] {
            let bytes: Vec<u8> = (0..length).map(|n| (n % 251) as u8).collect();
            let file = sealed(&bytes);
            assert_eq!(opened(&file, &passphrase()).unwrap(), bytes);
        }
        let other = Passphrase::new("fire fiktive ord på rad ".into());
        let file = sealed(b"x");
        assert!(matches!(
            opened(&file, &other),
            Err(ReadError::WrongPassphrase)
        ));
    }

    #[test]
    fn a_new_backup_uses_the_fixed_work_factor() {
        let file = seal(Vec::new(), &passphrase()).unwrap().finish().unwrap();
        let head = String::from_utf8_lossy(&file);
        let lock = head.lines().nth(1).unwrap();
        assert!(lock.starts_with("-> scrypt ") && lock.ends_with(" 18"));
        assert_eq!(opened(&file, &passphrase()).unwrap(), b"");
    }

    #[test]
    fn a_file_cut_short_or_changed_is_damaged_at_the_latest_at_its_end() {
        let file = sealed(&[7; 150_000]);
        let body = file.len() - 150_000 - 3 * 16;
        for length in [body, body + 100, body + 65_552, file.len() - 1] {
            let cut = opened(&file[..length], &passphrase());
            assert!(matches!(cut, Err(ReadError::Damaged(_))), "{length}");
        }
        for at in [body, body + 70_000, file.len() - 1] {
            let mut changed = file.clone();
            changed[at] ^= 1;
            let read = opened(&changed, &passphrase());
            assert!(matches!(read, Err(ReadError::Damaged(_))), "{at}");
        }
        let mut longer = file;
        longer.push(0);
        assert!(opened(&longer, &passphrase()).is_err());
    }

    #[test]
    fn a_file_that_asks_for_too_much_work_is_refused_before_any() {
        let file = sealed(b"x");
        let lock = file.windows(3).position(|bytes| bytes == b" 2\n").unwrap();
        for work_factor in ["21", "30", "63"] {
            let mut hostile = file[..=lock].to_vec();
            hostile.extend(work_factor.as_bytes());
            hostile.extend(&file[lock + 2..]);
            let refused = opened(&hostile, &passphrase());
            assert!(
                matches!(refused, Err(ReadError::TooMuchWork)),
                "{refused:?}"
            );
        }
    }

    /// Gives `A` for ever, and counts what is read.
    struct Endless(u64);

    impl Read for Endless {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            buffer.fill(b'A');
            self.0 += buffer.len() as u64;
            Ok(buffer.len())
        }
    }

    #[test]
    fn a_header_without_an_end_is_not_read_into_memory() {
        let start = &b"age-encryption.org/v1\n-> scrypt "[..];
        let mut endless = Endless(0);
        let input = io::BufReader::new(start.chain(&mut endless));
        assert!(matches!(
            open(input, &passphrase()).map(|_| ()),
            Err(ReadError::NotABackup)
        ));
        assert!(endless.0 < 64 * 1024);
    }

    #[test]
    fn other_files_are_not_backups() {
        let key_header = format!(
            "age-encryption.org/v1\n-> X25519 {0}\n{0}\n--- {0}\n{1}",
            "A".repeat(43),
            "0".repeat(64)
        );
        for other in [
            &b""[..],
            b"PK\x03\x04",
            b"-----BEGIN AGE ENCRYPTED FILE-----\n",
            b"age-encryption.org/v2\n-> scrypt x\n--- y\n",
            key_header.as_bytes(),
        ] {
            let read = opened(other, &passphrase());
            assert!(matches!(read, Err(ReadError::NotABackup)), "{read:?}");
        }
    }
}
