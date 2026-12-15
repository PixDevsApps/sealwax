//! The entry point of the `backup` fuzz target in `fuzz/` (ADR-036). The test runs it over the
//! checked-in corpus, so a crash once found stays fixed. Built only for tests and with the
//! `fuzz` feature.

use crate::backup::archive::ArchiveReader;
use crate::backup::tar::{TarReader, TarWriter};
use std::io::Read;

/// A backup's archive as it comes out of its lock: whatever the tar reader takes, the writer
/// writes the same way, and a backup that is accepted holds no more than its manifest says.
pub fn backup(data: &[u8]) {
    let mut tar = TarReader::new(data);
    let mut files = Vec::new();
    let whole = loop {
        match tar.next() {
            Ok(Some(header)) => {
                let mut bytes = Vec::new();
                if tar.read_to_end(&mut bytes).is_err() {
                    break false;
                }
                assert_eq!(bytes.len() as u64, header.size);
                files.push((header, bytes));
            }
            Ok(None) => break true,
            Err(_) => break false,
        }
    };
    let mtime = files.first().map_or(0, |(header, _)| header.mtime);
    if whole && files.iter().all(|(header, _)| header.mtime == mtime) {
        let mut again = TarWriter::new(Vec::new(), mtime);
        for (header, bytes) in &files {
            again
                .file(&header.path, header.size, &mut &bytes[..])
                .expect("a header that was read can be written");
        }
        assert_eq!(again.finish().expect("a vector takes everything"), data);
    }

    let Ok(mut archive) = ArchiveReader::new(data, u32::MAX) else {
        return;
    };
    let most = archive.manifest().bytes;
    let mut last = None;
    let mut total = 0;
    while let Ok(Some((path, size))) = archive.next() {
        assert!(last.as_ref().is_none_or(|last| *last < path));
        total += size;
        assert!(total <= most);
        last = Some(path);
    }
    assert!(archive.end().is_none() || whole);
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn backup_corpus() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fuzz/corpus/backup");
        let mut files = 0;
        for entry in std::fs::read_dir(&dir).expect("the corpus folder") {
            let path = entry.expect("a corpus entry").path();
            super::backup(&std::fs::read(&path).expect("a corpus file"));
            files += 1;
        }
        assert!(files > 0, "an empty corpus");
    }
}
