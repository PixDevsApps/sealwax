//! The few kinds of tar headers a backup has: a regular file with a POSIX ustar header, and
//! before it a pax header when its path isn't short ASCII or its size is 8 GiB or more.
//!
//! Each path, size and time has exactly one encoding (`headers`), and the reader takes only
//! that one: it reads the three values, encodes them again and compares. So links, folders,
//! devices, other programs' extensions, owners, odd numbers and wrong checksums need no rules of
//! their own. The encoding is part of backup format 1 and must never change.

use super::ReadError;
use std::io::{self, Read, Write};

const BLOCK: usize = 512;
const NAME: usize = 100;
const PREFIX: usize = 155;
/// The first size ustar's eleven octal digits can't hold.
const PAX_SIZE: u64 = 1 << 33;
const MAX_TIME: u64 = PAX_SIZE - 1;
/// The longest pax records read: a signature's path takes about 1 KiB at most.
const MAX_PAX: u64 = 4096;
const PAX_NAME: &str = "pax";

const FILE: u8 = b'0';
const PAX: u8 = b'x';

/// A file in the archive, as its headers describe it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub path: String,
    pub size: u64,
    /// Unix seconds, below 2^33.
    pub mtime: u64,
}

/// Writes an archive file by file.
pub struct TarWriter<W> {
    output: W,
    mtime: u64,
}

impl<W: Write> TarWriter<W> {
    /// Every file gets `mtime`, in Unix seconds.
    pub fn new(output: W, mtime: u64) -> TarWriter<W> {
        TarWriter {
            output,
            mtime: mtime.min(MAX_TIME),
        }
    }

    /// Writes the file `path` with the first `size` bytes of `body`, which must have them.
    pub fn file(&mut self, path: &str, size: u64, body: &mut impl Read) -> io::Result<()> {
        let encoded = headers(&Header {
            path: path.to_owned(),
            size,
            mtime: self.mtime,
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "a path tar can't hold"))?;
        self.output.write_all(&encoded)?;
        let copied = io::copy(&mut body.take(size), &mut self.output)?;
        if copied != size {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "a file became shorter while it was read",
            ));
        }
        self.output.write_all(&[0; BLOCK][..padding(size)])
    }

    /// Ends the archive and returns the output.
    pub fn finish(mut self) -> io::Result<W> {
        self.output.write_all(&[0; 2 * BLOCK])?;
        Ok(self.output)
    }
}

/// Reads an archive file by file: [`TarReader::next`], then the file's bytes through `Read`.
pub struct TarReader<R> {
    input: R,
    left: u64,
    padding: usize,
    ended: bool,
}

impl<R: Read> TarReader<R> {
    pub fn new(input: R) -> TarReader<R> {
        TarReader {
            input,
            left: 0,
            padding: 0,
            ended: false,
        }
    }

    /// The next file, skipping what is left of this one; `None` after the last, once the input
    /// has been read to its end and holds nothing more.
    #[allow(
        clippy::should_implement_trait,
        reason = "an iterator couldn't lend the file's bytes between two files"
    )]
    pub fn next(&mut self) -> Result<Option<Header>, ReadError> {
        if self.ended {
            return Ok(None);
        }
        io::copy(self, &mut io::sink())?;
        let mut between = [0; BLOCK];
        self.input.read_exact(&mut between[..self.padding])?;
        if between != [0; BLOCK] {
            return Err(ReadError::Damaged("bytes between its files"));
        }
        self.padding = 0;

        let mut encoded = self.block()?.to_vec();
        if encoded == [0; BLOCK] {
            let mut byte = [0];
            if self.block()? != [0; BLOCK] || self.input.read(&mut byte)? != 0 {
                return Err(ReadError::Damaged("bytes after its end"));
            }
            self.ended = true;
            return Ok(None);
        }
        let mut records = Records::default();
        if encoded[156] == PAX {
            let size = octal(&encoded[124..136]).filter(|size| *size <= MAX_PAX);
            let size = size.ok_or(ReadError::Damaged("an unknown file header"))?;
            let mut body = vec![0; size.next_multiple_of(BLOCK as u64) as usize];
            self.input.read_exact(&mut body)?;
            records = Records::parse(&body[..size as usize])
                .ok_or(ReadError::Damaged("an unknown file header"))?;
            encoded.extend(body);
            encoded.extend(self.block()?);
        }
        let header = decode(&encoded[encoded.len() - BLOCK..], records)
            .filter(|header| headers(header).as_ref() == Some(&encoded))
            .ok_or(ReadError::Damaged("an unknown file header"))?;
        self.left = header.size;
        self.padding = padding(header.size);
        Ok(Some(header))
    }

    fn block(&mut self) -> io::Result<[u8; BLOCK]> {
        let mut block = [0; BLOCK];
        self.input.read_exact(&mut block)?;
        Ok(block)
    }
}

/// The current file's bytes.
impl<R: Read> Read for TarReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let most = buffer
            .len()
            .min(usize::try_from(self.left).unwrap_or(usize::MAX));
        if most == 0 {
            return Ok(0);
        }
        let read = self.input.read(&mut buffer[..most])?;
        if read == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        self.left -= read as u64;
        Ok(read)
    }
}

fn padding(size: u64) -> usize {
    (size.wrapping_neg() % BLOCK as u64) as usize
}

/// The one encoding of a file's headers; `None` for a path or time they can't hold.
fn headers(header: &Header) -> Option<Vec<u8>> {
    let Header { path, size, mtime } = header;
    if path.is_empty() || path.contains(['\0', '\n']) || *mtime > MAX_TIME {
        return None;
    }
    let split = split(path);
    let mut records = Vec::new();
    if split.is_none() {
        records.extend(record("path", path));
    }
    if *size >= PAX_SIZE {
        records.extend(record("size", &size.to_string()));
    }
    let mut encoded = Vec::new();
    if !records.is_empty() {
        let length = records.len() as u64;
        if length > MAX_PAX {
            return None;
        }
        encoded.extend(block(("", PAX_NAME), length, *mtime, PAX));
        encoded.extend(&records);
        encoded.resize(encoded.len() + padding(length), 0);
    }
    // A program that doesn't know pax sees this name and no size.
    let names = split.unwrap_or(("", PAX_NAME));
    let size = if *size >= PAX_SIZE { 0 } else { *size };
    encoded.extend(block(names, size, *mtime, FILE));
    Some(encoded)
}

/// `path` as ustar's prefix and name: whole in the name when it fits, else split at the first
/// slash that leaves a name that fits.
fn split(path: &str) -> Option<(&str, &str)> {
    if !path.is_ascii() || path == PAX_NAME {
        return None;
    }
    if path.len() <= NAME {
        return Some(("", path));
    }
    path.match_indices('/')
        .map(|(at, _)| (&path[..at], &path[at + 1..]))
        .find(|(prefix, name)| {
            (1..=PREFIX).contains(&prefix.len()) && (1..=NAME).contains(&name.len())
        })
}

/// A pax record: its own length, the key and the value.
fn record(key: &str, value: &str) -> Vec<u8> {
    let rest = key.len() + value.len() + 3;
    let mut length = rest + 1;
    while length != rest + length.to_string().len() {
        length = rest + length.to_string().len();
    }
    format!("{length} {key}={value}\n").into_bytes()
}

fn block((prefix, name): (&str, &str), size: u64, mtime: u64, kind: u8) -> [u8; BLOCK] {
    let mut block = [0; BLOCK];
    let mut put = |at: usize, bytes: &[u8]| block[at..at + bytes.len()].copy_from_slice(bytes);
    put(0, name.as_bytes());
    put(100, b"0000600\0");
    put(108, b"0000000\0");
    put(116, b"0000000\0");
    put(124, format!("{size:011o}\0").as_bytes());
    put(136, format!("{mtime:011o}\0").as_bytes());
    put(148, b"        ");
    put(156, &[kind]);
    put(257, b"ustar\x0000");
    put(345, prefix.as_bytes());
    let sum: u32 = block.iter().map(|byte| u32::from(*byte)).sum();
    block[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    block
}

/// The pax records a backup has.
#[derive(Default)]
struct Records {
    path: Option<String>,
    size: Option<u64>,
}

impl Records {
    /// Reads the values only; [`headers`] then decides whether they were written as they must be.
    fn parse(mut bytes: &[u8]) -> Option<Records> {
        let mut records = Records::default();
        while !bytes.is_empty() {
            let space = bytes.iter().position(|byte| *byte == b' ')?;
            let length: usize = std::str::from_utf8(&bytes[..space]).ok()?.parse().ok()?;
            let line = bytes.get(space + 1..length)?.strip_suffix(b"\n")?;
            let (key, value) = std::str::from_utf8(line).ok()?.split_once('=')?;
            match key {
                "path" => records.path = Some(value.to_owned()),
                "size" => records.size = Some(value.parse().ok()?),
                _ => return None,
            }
            bytes = &bytes[length..];
        }
        Some(records)
    }
}

fn decode(block: &[u8], records: Records) -> Option<Header> {
    let path = match records.path {
        Some(path) => path,
        None => {
            let name = text(&block[..NAME])?;
            match text(&block[345..345 + PREFIX])? {
                "" => name.to_owned(),
                prefix => format!("{prefix}/{name}"),
            }
        }
    };
    Some(Header {
        path,
        size: match records.size {
            Some(size) => size,
            None => octal(&block[124..136])?,
        },
        mtime: octal(&block[136..148])?,
    })
}

/// A field's text, up to its first NUL.
fn text(field: &[u8]) -> Option<&str> {
    std::str::from_utf8(field.split(|byte| *byte == 0).next()?).ok()
}

fn octal(field: &[u8]) -> Option<u64> {
    u64::from_str_radix(text(field)?, 8).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::process::{Command, Stdio};

    const TIME: u64 = 1_797_000_000;

    fn archive(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut tar = TarWriter::new(Vec::new(), TIME);
        for (path, bytes) in files {
            tar.file(path, bytes.len() as u64, &mut &bytes[..]).unwrap();
        }
        tar.finish().unwrap()
    }

    fn read(tar: &[u8]) -> Result<Vec<(String, Vec<u8>)>, ReadError> {
        let mut reader = TarReader::new(tar);
        let mut files = Vec::new();
        while let Some(header) = reader.next()? {
            let mut bytes = Vec::new();
            reader.read_to_end(&mut bytes)?;
            assert_eq!(bytes.len() as u64, header.size);
            files.push((header.path, bytes));
        }
        Ok(files)
    }

    fn long_path() -> String {
        format!("signatures/{}/{}.html", "å".repeat(120), "b".repeat(110))
    }

    #[test]
    fn files_read_back_and_unread_bytes_are_skipped() {
        let long = long_path();
        let split = format!("{}/{}", "a".repeat(120), "b".repeat(100));
        let files: [(&str, &[u8]); 6] = [
            ("a", b""),
            ("b", b"1"),
            (&split, &[1; 512]),
            (&long, &[2; 513]),
            ("signatures/blåbær.html", b"<p>"),
            ("pax", b"its own name"),
        ];
        let tar = archive(&files);
        assert_eq!(tar.len() % BLOCK, 0);
        let read = read(&tar).unwrap();
        assert!(
            read.iter()
                .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
                .eq(files)
        );
        let mut reader = TarReader::new(&tar[..]);
        let mut paths = Vec::new();
        while let Some(header) = reader.next().unwrap() {
            paths.push(header.path);
        }
        assert!(paths.iter().eq(files.iter().map(|(path, _)| path)));
        assert!(reader.next().unwrap().is_none());
    }

    /// The bytes of format 1. If this test fails, old backups no longer open.
    #[test]
    fn the_encoding_never_changes() {
        let header = |path: &str, size| {
            let encoded = headers(&Header {
                path: path.to_owned(),
                size,
                mtime: TIME,
            });
            crate::blobs::BlobStore::key(&encoded.unwrap()).to_hex()
        };
        assert_eq!(
            [
                header("config.toml", 12),
                header("store.sqlite", 9 << 30),
                header("signatures/blåbær.html", 3),
            ],
            [
                "82773539cde04c961e15c93b2acf2c4460563f81180d5728f14233906976eaee",
                "9e935d5e61cf220d7b332fbc0bfa193d29e5de764e315046a50118eabecd54b8",
                "3014250862f16058edec5548621c5f0a6d0d1454b51663aba367f9f82b644365",
            ]
        );
    }

    #[test]
    fn a_size_of_8_gib_or_more_reads_back() {
        for size in [PAX_SIZE - 1, PAX_SIZE, u64::MAX] {
            let header = Header {
                path: "store.sqlite".into(),
                size,
                mtime: TIME,
            };
            let encoded = headers(&header).unwrap();
            assert_eq!(TarReader::new(&encoded[..]).next().unwrap(), Some(header));
        }
    }

    #[test]
    fn any_changed_header_byte_is_noticed() {
        for path in ["config.toml", long_path().as_str()] {
            let tar = archive(&[(path, b"x")]);
            let length = tar.len() - 3 * BLOCK;
            for at in 0..length {
                let mut changed = tar.clone();
                changed[at] ^= 1;
                // A long path's record has no checksum: a letter changed in it is another path.
                let same = read(&changed).is_ok_and(|files| files[0].0 == path);
                assert!(!same, "{path} {at}");
            }
        }
    }

    #[test]
    fn other_programs_archives_links_and_folders_are_refused() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir(folder.path().join("d")).unwrap();
        std::fs::write(folder.path().join("f"), "x").unwrap();
        std::os::unix::fs::symlink("/etc/passwd", folder.path().join("l")).unwrap();
        std::fs::hard_link(folder.path().join("f"), folder.path().join("h")).unwrap();
        for format in ["ustar", "gnu", "pax", "v7"] {
            for name in ["d", "f", "l", "h"] {
                let tar = Command::new("tar")
                    .args([&format!("--format={format}"), "-cf", "-", "f", name])
                    .current_dir(&folder)
                    .output()
                    .unwrap();
                assert!(tar.status.success());
                assert!(matches!(read(&tar.stdout), Err(ReadError::Damaged(_))));
            }
        }
        // The same headers, with another kind of file and a right checksum.
        for kind in [b'1', b'2', b'3', b'5', b'g', b'L', b'S', 0] {
            let mut tar = block(("", "config.toml"), 0, TIME, kind).to_vec();
            tar.extend([0; 2 * BLOCK]);
            assert!(matches!(read(&tar), Err(ReadError::Damaged(_))), "{kind}");
        }
    }

    #[test]
    fn an_archive_cut_short_or_with_more_after_it_is_refused() {
        let tar = archive(&[("a", &[1; 700]), ("b", b"2")]);
        for length in 0..tar.len() {
            assert!(read(&tar[..length]).is_err(), "{length}");
        }
        for more in [1, BLOCK] {
            let mut longer = tar.clone();
            longer.resize(tar.len() + more, 0);
            assert!(read(&longer).is_err());
        }
        let mut padded = tar;
        padded[BLOCK + 700] = 1;
        assert!(read(&padded).is_err());
    }

    #[test]
    fn a_large_pax_header_is_not_read() {
        let mut tar = block(("", PAX_NAME), MAX_PAX + 1, TIME, PAX).to_vec();
        tar.extend([b'a'; 16 * BLOCK]);
        assert!(matches!(read(&tar), Err(ReadError::Damaged(_))));
    }

    #[test]
    fn a_body_shorter_than_its_size_stops_the_writer() {
        let mut tar = TarWriter::new(Vec::new(), TIME);
        let error = tar.file("a", 3, &mut &b"12"[..]).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    }

    #[test]
    fn gnu_tar_unpacks_it() {
        let long = long_path();
        let files: [(&str, &[u8]); 3] = [
            ("config.toml", b"a = 1\n"),
            (&long, &[2; 600]),
            ("signatures/bl\u{e5}b\u{e6}r.html", b"<p>"),
        ];
        let folder = tempfile::tempdir().unwrap();
        let mut child = Command::new("tar")
            .args(["-xf", "-"])
            .current_dir(&folder)
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = child.stdin.take().unwrap();
        input.write_all(&archive(&files)).unwrap();
        drop(input);
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success() && output.stderr.is_empty());
        for (path, bytes) in files {
            assert_eq!(std::fs::read(folder.path().join(path)).unwrap(), bytes);
        }
    }

    proptest! {
        #[test]
        fn any_path_reads_back(path in "[^\\x00\\n]{1,300}", bytes in proptest::collection::vec(any::<u8>(), 0..1500)) {
            let mut tar = TarWriter::new(Vec::new(), TIME);
            if tar.file(&path, bytes.len() as u64, &mut &bytes[..]).is_ok() {
                let tar = tar.finish().unwrap();
                prop_assert_eq!(read(&tar).unwrap(), vec![(path, bytes)]);
            }
        }
    }
}
