//! What goes into a backup's archive and in which order, and the checks on the way back:
//! the manifest first, the settings, the database, the messages, and last a record of what was
//! really written (`domain::backup`). The reader checks every file's sum, every path's place
//! and the total against the manifest, whatever its caller does with the bytes.

use super::ReadError;
use super::tar::{TarReader, TarWriter};
use sealwax_domain::backup::{EndRecord, EntryPath, FileRecord, Manifest, RecordError};
use sealwax_domain::model::BlobKey;
use sha2::{Digest, Sha256};
use std::io::{self, Read, Write};

impl From<RecordError> for ReadError {
    fn from(error: RecordError) -> ReadError {
        match error {
            RecordError::Newer => ReadError::Newer,
            RecordError::Damaged => ReadError::Damaged("its description can't be read"),
        }
    }
}

/// Hashes what is read through it.
struct Hashed<R> {
    input: R,
    hash: Sha256,
}

impl<R> Hashed<R> {
    fn new(input: R) -> Hashed<R> {
        Hashed {
            input,
            hash: Sha256::new(),
        }
    }

    fn sum(self) -> BlobKey {
        BlobKey(self.hash.finalize().into())
    }
}

impl<R: Read> Read for Hashed<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read = self.input.read(buffer)?;
        self.hash.update(&buffer[..read]);
        Ok(read)
    }
}

/// Writes a backup's contents. The files must come in [`EntryPath`]'s order.
pub struct ArchiveWriter<W> {
    tar: TarWriter<W>,
    last: EntryPath,
    /// What the manifest leaves for the files still to come.
    left: u64,
    end: EndRecord,
}

impl<W: Write> ArchiveWriter<W> {
    pub fn new(output: W, manifest: &Manifest) -> io::Result<ArchiveWriter<W>> {
        let mut tar = TarWriter::new(output, manifest.created);
        let json = manifest.to_json();
        within_limit(&EntryPath::Manifest, json.len() as u64)?;
        if Manifest::from_json(&json, manifest.schema).is_err() {
            return Err(misuse("a manifest that couldn't be read back"));
        }
        tar.file(
            &EntryPath::Manifest.to_string(),
            json.len() as u64,
            &mut &json[..],
        )?;
        Ok(ArchiveWriter {
            tar,
            last: EntryPath::Manifest,
            left: manifest.bytes,
            end: EndRecord::default(),
        })
    }

    /// Writes a settings file, a rules or signature file, or the database: `size` bytes of
    /// `body`.
    pub fn file(&mut self, path: EntryPath, size: u64, body: &mut impl Read) -> io::Result<()> {
        if matches!(
            path,
            EntryPath::Manifest | EntryPath::Blob(_) | EntryPath::End
        ) {
            return Err(misuse("not a file of its own"));
        }
        let name = path.to_string();
        let sha256 = self.write(path, size, body)?;
        self.end.files.push(FileRecord {
            path: name,
            bytes: size,
            sha256,
        });
        Ok(())
    }

    /// Writes the message `key`. Returns whether its bytes were the ones the key stands for;
    /// when they weren't they are in the archive all the same, recorded as damaged.
    pub fn blob(&mut self, key: BlobKey, size: u64, body: &mut impl Read) -> io::Result<bool> {
        let intact = self.write(EntryPath::Blob(key), size, body)? == key;
        self.end.blobs += 1;
        self.end.blob_bytes += size;
        if !intact {
            self.end.damaged.push(key);
        }
        Ok(intact)
    }

    /// Records a message whose file is gone.
    pub fn missing(&mut self, key: BlobKey) {
        self.end.missing.push(key);
    }

    /// Writes the record of what the archive holds, ends it and returns the output.
    pub fn finish(mut self) -> io::Result<W> {
        let json = self.end.to_json();
        within_limit(&EntryPath::End, json.len() as u64)?;
        self.tar.file(
            &EntryPath::End.to_string(),
            json.len() as u64,
            &mut &json[..],
        )?;
        self.tar.finish()
    }

    fn write(&mut self, path: EntryPath, size: u64, body: &mut impl Read) -> io::Result<BlobKey> {
        if path <= self.last {
            return Err(misuse("a file out of order"));
        }
        within_limit(&path, size)?;
        self.left = self
            .left
            .checked_sub(size)
            .ok_or_else(|| misuse("more bytes than the manifest says"))?;
        let mut body = Hashed::new(body);
        self.tar.file(&path.to_string(), size, &mut body)?;
        self.last = path;
        Ok(body.sum())
    }
}

fn within_limit(path: &EntryPath, size: u64) -> io::Result<()> {
    match path.max_bytes() {
        Some(most) if size > most => Err(io::Error::new(
            io::ErrorKind::FileTooLarge,
            "a file is larger than a backup takes",
        )),
        _ => Ok(()),
    }
}

fn misuse(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

/// Reads a backup's contents: [`ArchiveReader::next`], then the file's bytes through `Read`.
pub struct ArchiveReader<R> {
    tar: Hashed<TarReader<R>>,
    manifest: Manifest,
    /// The file being read and its size.
    current: Option<(EntryPath, u64)>,
    last: EntryPath,
    left: u64,
    /// What was read, as the end record should have it.
    found: EndRecord,
    end: Option<EndRecord>,
}

impl<R: Read> ArchiveReader<R> {
    /// Reads the manifest, refusing one whose database is newer than `newest_schema`.
    pub fn new(input: R, newest_schema: u32) -> Result<ArchiveReader<R>, ReadError> {
        let mut tar = TarReader::new(input);
        let header = tar.next()?;
        let path = header.as_ref().and_then(|h| EntryPath::parse(&h.path));
        let (Some(header), Some(EntryPath::Manifest)) = (header, path) else {
            return Err(ReadError::NotABackup);
        };
        let json = whole(&mut tar, &EntryPath::Manifest, header.size)?;
        let manifest = Manifest::from_json(&json, newest_schema)?;
        Ok(ArchiveReader {
            tar: Hashed::new(tar),
            left: manifest.bytes,
            manifest,
            current: None,
            last: EntryPath::Manifest,
            found: EndRecord::default(),
            end: None,
        })
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// The next file and its size, skipping what is left of this one. `None` means that the
    /// whole backup has been read and agrees with its own record; only then may anything read
    /// from it be used, except the messages [`ArchiveReader::end`] names as damaged.
    #[allow(
        clippy::should_implement_trait,
        reason = "an iterator couldn't lend the file's bytes between two files"
    )]
    pub fn next(&mut self) -> Result<Option<(EntryPath, u64)>, ReadError> {
        if self.end.is_some() {
            return Ok(None);
        }
        io::copy(&mut self.tar, &mut io::sink())?;
        let sum = BlobKey(self.tar.hash.finalize_reset().into());
        if let Some((path, size)) = self.current.take() {
            self.record(path, size, sum);
        }
        let header = self.tar.input.next()?;
        let header = header.ok_or(ReadError::Damaged("its end is missing"))?;
        let path = EntryPath::parse(&header.path)
            .ok_or(ReadError::Damaged("a file that doesn't belong in it"))?;
        if path <= self.last {
            return Err(ReadError::Damaged("its files are out of order"));
        }
        if path == EntryPath::End {
            return self.check_end(header.size).map(|()| None);
        }
        if path.max_bytes().is_some_and(|most| header.size > most) {
            return Err(ReadError::Damaged("a file is too large"));
        }
        self.left = self
            .left
            .checked_sub(header.size)
            .ok_or(ReadError::Damaged("it holds more than it says"))?;
        self.last = path.clone();
        self.current = Some((path.clone(), header.size));
        Ok(Some((path, header.size)))
    }

    /// The backup's own record, once [`ArchiveReader::next`] has returned `None`.
    pub fn end(&self) -> Option<&EndRecord> {
        self.end.as_ref()
    }

    fn record(&mut self, path: EntryPath, bytes: u64, sum: BlobKey) {
        if let EntryPath::Blob(key) = path {
            self.found.blobs += 1;
            self.found.blob_bytes += bytes;
            if sum != key {
                self.found.damaged.push(key);
            }
        } else {
            self.found.files.push(FileRecord {
                path: path.to_string(),
                bytes,
                sha256: sum,
            });
        }
    }

    fn check_end(&mut self, size: u64) -> Result<(), ReadError> {
        if self.last < EntryPath::Store {
            return Err(ReadError::Damaged("its mail is missing"));
        }
        let json = whole(&mut self.tar.input, &EntryPath::End, size)?;
        let end = EndRecord::from_json(&json)?;
        // The missing messages are checked against the database, which names them.
        self.found.missing.clone_from(&end.missing);
        if self.found != end {
            return Err(ReadError::Damaged("it doesn't hold what it says"));
        }
        if self.tar.input.next()?.is_some() {
            return Err(ReadError::Damaged("bytes after its end"));
        }
        self.end = Some(end);
        Ok(())
    }
}

/// The current file's bytes. They may still turn out to be damaged.
impl<R: Read> Read for ArchiveReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.tar.read(buffer)
    }
}

/// The whole of a small file.
fn whole(input: &mut impl Read, path: &EntryPath, size: u64) -> Result<Vec<u8>, ReadError> {
    if path.max_bytes().is_none_or(|most| size > most) {
        return Err(ReadError::Damaged("a file is too large"));
    }
    let mut bytes = Vec::new();
    input.read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::super::seal::{self, Passphrase};
    use super::*;
    use crate::blobs::BlobStore;
    use sealwax_domain::backup::FORMAT;

    const SCHEMA: u32 = 15;

    fn manifest(bytes: u64) -> Manifest {
        Manifest {
            format: FORMAT,
            sealwax: "1.8.0".into(),
            schema: SCHEMA,
            created: 1_797_000_000,
            accounts: Vec::new(),
            messages: 2,
            blobs: 2,
            bytes,
        }
    }

    fn path(text: &str) -> EntryPath {
        EntryPath::parse(text).unwrap()
    }

    /// Two messages' bytes in their keys' order, then a key after both.
    fn messages() -> ([&'static [u8]; 2], BlobKey) {
        let mut messages: [&[u8]; 2] = [b"Subject: en\r\n\r\n", b"Subject: to\r\n\r\n"];
        messages.sort_by_key(|bytes| BlobStore::key(bytes));
        (messages, BlobKey([0xff; 32]))
    }

    fn backup() -> Vec<u8> {
        let (messages, gone) = messages();
        let mut archive = ArchiveWriter::new(Vec::new(), &manifest(1000)).unwrap();
        for (name, bytes) in [
            ("config.toml", &b"a = 1\n"[..]),
            ("rules/work.sieve", b"keep;"),
            ("signatures/a/logo.png", b"png"),
            ("store.sqlite", &[3; 600]),
        ] {
            archive
                .file(path(name), bytes.len() as u64, &mut &bytes[..])
                .unwrap();
        }
        for mut bytes in messages {
            let key = BlobStore::key(bytes);
            assert!(archive.blob(key, bytes.len() as u64, &mut bytes).unwrap());
        }
        archive.missing(gone);
        archive.finish().unwrap()
    }

    type Files = Vec<(EntryPath, Vec<u8>)>;

    fn read(input: impl Read) -> Result<(Files, EndRecord), ReadError> {
        let mut archive = ArchiveReader::new(input, SCHEMA)?;
        let mut files = Vec::new();
        while let Some((path, size)) = archive.next()? {
            let mut bytes = Vec::new();
            archive.read_to_end(&mut bytes)?;
            assert_eq!(bytes.len() as u64, size);
            files.push((path, bytes));
        }
        assert!(archive.next()?.is_none());
        Ok((files, archive.end().unwrap().clone()))
    }

    /// An archive of exactly `files`, with sums that fit unless `end` gives another record.
    fn raw(manifest: &Manifest, files: &[(&str, &[u8])], end: Option<EndRecord>) -> Vec<u8> {
        let mut tar = TarWriter::new(Vec::new(), 0);
        let mut put = |path: &str, bytes: &[u8]| {
            tar.file(path, bytes.len() as u64, &mut &bytes[..]).unwrap();
        };
        put("manifest.json", &manifest.to_json());
        let mut found = EndRecord::default();
        for (name, bytes) in files {
            put(name, bytes);
            if name.starts_with("blobs/") {
                found.blobs += 1;
                found.blob_bytes += bytes.len() as u64;
            } else {
                found.files.push(FileRecord {
                    path: (*name).into(),
                    bytes: bytes.len() as u64,
                    sha256: BlobStore::key(bytes),
                });
            }
        }
        put("end.json", &end.unwrap_or(found).to_json());
        tar.finish().unwrap()
    }

    fn is_damaged(tar: &[u8]) -> bool {
        matches!(read(tar), Err(ReadError::Damaged(_)))
    }

    #[test]
    fn a_backup_reads_back_through_its_lock() {
        let passphrase = Passphrase::new("fire fiktive ord på rad".into());
        let mut file = seal::seal_lightly(Vec::new(), &passphrase).unwrap();
        file.write_all(&backup()).unwrap();
        let file = file.finish().unwrap();
        let (files, end) = read(seal::open(&file[..], &passphrase).unwrap()).unwrap();
        let names: Vec<String> = files.iter().map(|(path, _)| path.to_string()).collect();
        assert_eq!(
            names[..4],
            [
                "config.toml",
                "rules/work.sieve",
                "signatures/a/logo.png",
                "store.sqlite"
            ]
        );
        assert_eq!(files[3].1, [3; 600]);
        let (messages, gone) = messages();
        assert!(files[4..].iter().map(|(_, bytes)| &bytes[..]).eq(messages));
        assert_eq!((end.files.len(), end.blobs), (4, 2));
        assert_eq!(end.missing, [gone]);
        assert!(end.damaged.is_empty());
        for length in (0..file.len()).step_by(97) {
            let cut =
                seal::open(&file[..length], &passphrase).and_then(|plain| read(plain).map(|_| ()));
            assert!(cut.is_err(), "{length}");
        }
    }

    #[test]
    fn files_that_are_skipped_are_checked_all_the_same() {
        let tar = backup();
        let mut archive = ArchiveReader::new(&tar[..], SCHEMA).unwrap();
        assert_eq!(archive.manifest(), &manifest(1000));
        assert!(archive.end().is_none());
        while archive.next().unwrap().is_some() {}
        assert_eq!(archive.end().unwrap().files.len(), 4);
    }

    #[test]
    fn a_damaged_message_is_written_and_named() {
        let key = BlobStore::key(b"before");
        let mut archive = ArchiveWriter::new(Vec::new(), &manifest(100)).unwrap();
        archive
            .file(path("store.sqlite"), 1, &mut &b"s"[..])
            .unwrap();
        assert!(!archive.blob(key, 5, &mut &b"after"[..]).unwrap());
        let (files, end) = read(&archive.finish().unwrap()[..]).unwrap();
        assert_eq!(files[1].1, b"after");
        assert_eq!(end.damaged, [key]);
    }

    #[test]
    fn a_backup_that_differs_from_its_record_is_refused() {
        let store = ("store.sqlite", &b"s"[..]);
        let key = BlobStore::key(b"message");
        let blob = EntryPath::Blob(key).to_string();
        let good = raw(&manifest(100), &[store, (&blob, b"message")], None);
        assert!(read(&good[..]).is_ok());
        // A changed message, not named as damaged.
        let changed = raw(&manifest(100), &[store, (&blob, b"Message")], None);
        assert!(is_damaged(&changed));
        // A record of nothing, and one with another sum.
        let none = Some(EndRecord::default());
        assert!(is_damaged(&raw(&manifest(100), &[store], none)));
        let other = EndRecord {
            files: vec![FileRecord {
                path: "store.sqlite".into(),
                bytes: 1,
                sha256: key,
            }],
            ..EndRecord::default()
        };
        assert!(is_damaged(&raw(&manifest(100), &[store], Some(other))));
    }

    #[test]
    fn files_that_do_not_belong_repeat_or_come_out_of_order_are_refused() {
        let store = ("store.sqlite", &b"s"[..]);
        let config = ("config.toml", &b""[..]);
        for files in [
            &[][..],
            &[config],
            &[store, config],
            &[store, store],
            &[("accounts.toml", b""), ("keys.toml", b""), store],
            &[("manifest.json", b"{}"), store],
            &[("../config.toml", b""), store],
            &[("/etc/passwd", b""), store],
            &[("accounts-pending", b""), store],
            &[("signatures/../../x", b""), store],
        ] {
            let tar = raw(&manifest(100), files, None);
            let names: Vec<_> = files.iter().map(|(name, _)| name).collect();
            assert!(is_damaged(&tar), "{names:?}");
        }
        let mut second_end = TarWriter::new(Vec::new(), 0);
        let end = EndRecord::default().to_json();
        for _ in 0..2 {
            second_end
                .file("end.json", end.len() as u64, &mut &end[..])
                .unwrap();
        }
        assert!(matches!(
            read(&second_end.finish().unwrap()[..]),
            Err(ReadError::NotABackup)
        ));
    }

    #[test]
    fn sizes_are_bounded_before_anything_is_read() {
        // More than the manifest says.
        let tar = raw(&manifest(9), &[("store.sqlite", &[0; 10])], None);
        assert!(is_damaged(&tar));
        // A settings file over its limit, whatever the manifest says.
        let large = vec![b'#'; 1024 * 1024 + 1];
        let files = [("config.toml", &large[..]), ("store.sqlite", b"s")];
        assert!(is_damaged(&raw(&manifest(u64::MAX), &files, None)));
        // A header that claims a manifest of 4 GiB, with nothing behind it.
        let mut claim = Vec::new();
        TarWriter::new(&mut claim, 0)
            .file("manifest.json", 4 << 30, &mut io::empty())
            .unwrap_err();
        assert!(matches!(
            read(&claim[..]),
            Err(ReadError::Damaged("a file is too large"))
        ));
    }

    #[test]
    fn a_newer_backup_says_so() {
        let mut newer = manifest(100);
        newer.schema = SCHEMA + 1;
        let tar = raw(&newer, &[("store.sqlite", b"s")], None);
        assert!(matches!(read(&tar[..]), Err(ReadError::Newer)));
        newer = manifest(100);
        newer.format = FORMAT + 1;
        let tar = raw(&newer, &[("later.bin", b"s")], None);
        assert!(matches!(read(&tar[..]), Err(ReadError::Newer)));
    }

    #[test]
    fn the_writer_refuses_what_the_reader_would() {
        let mut unreadable = manifest(10);
        unreadable.sealwax = "1.8\n".into();
        assert!(ArchiveWriter::new(Vec::new(), &unreadable).is_err());

        let mut archive = ArchiveWriter::new(Vec::new(), &manifest(10)).unwrap();
        archive
            .file(path("keys.toml"), 4, &mut &b"abcd"[..])
            .unwrap();
        for (name, size) in [
            ("keys.toml", 0),
            ("config.toml", 0),
            ("store.sqlite", 7),
            ("accounts.toml", 2 << 20),
            ("end.json", 0),
        ] {
            let refused = archive.file(path(name), size, &mut io::repeat(0));
            assert!(refused.is_err(), "{name}");
        }
        assert!(
            archive
                .file(path("store.sqlite"), 6, &mut io::repeat(0))
                .is_ok()
        );
    }
}
