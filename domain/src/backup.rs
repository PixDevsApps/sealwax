//! What an encrypted backup holds (ADR-036): the files in it and their order, the manifest
//! before them and the record after them, and which versions can be read. The archive and its
//! encryption are `infrastructure::backup`'s.
//!
//! A backup is untrusted input: [`EntryPath::parse`] takes only the paths Sealwax writes, and
//! the order of [`EntryPath`] is the order in the archive, so a path out of order or repeated
//! is refused by one comparison.

use crate::account::AccountKey;
use crate::model::BlobKey;
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// The version of the archive's layout. It rises only when an earlier Sealwax couldn't read the
/// file correctly; every later one reads every earlier format.
pub const FORMAT: u32 = 1;

/// The fewest characters a new backup's passphrase has.
pub const MIN_PASSPHRASE_CHARS: usize = 12;

/// The longest path of a signature's file, in characters (as `accounts.toml` takes them).
const MAX_SIGNATURE_PATH_CHARS: usize = 255;

const MIB: u64 = 1024 * 1024;

const MANIFEST: &str = "manifest.json";
const STORE: &str = "store.sqlite";
const END: &str = "end.json";
const RULES: &str = "rules/";
const RULES_EXTENSION: &str = ".sieve";
const SIGNATURES: &str = "signatures/";
const BLOBS: &str = "blobs/";

/// Whether `passphrase` is long enough for a new backup.
pub fn is_long_enough(passphrase: &str) -> bool {
    passphrase.chars().count() >= MIN_PASSPHRASE_CHARS
}

/// A settings file, in the archive's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SettingsFile {
    Config,
    Keys,
    Accounts,
    Layout,
}

impl SettingsFile {
    pub const ALL: [SettingsFile; 4] = [Self::Config, Self::Keys, Self::Accounts, Self::Layout];

    pub fn name(self) -> &'static str {
        match self {
            Self::Config => "config.toml",
            Self::Keys => "keys.toml",
            Self::Accounts => "accounts.toml",
            Self::Layout => "layout.toml",
        }
    }
}

/// A file's path inside the signatures folder: relative, with no step that leaves the folder.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SignaturePath(String);

impl SignaturePath {
    pub fn parse(path: &str) -> Option<SignaturePath> {
        let ok = path.chars().count() <= MAX_SIGNATURE_PATH_CHARS
            && !path.contains('\\')
            && !path.chars().any(char::is_control)
            && path
                .split('/')
                .all(|step| !step.is_empty() && step != "." && step != "..");
        ok.then(|| SignaturePath(path.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A file in the archive. The order of the variants, then of what they hold, is the archive's.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EntryPath {
    Manifest,
    Settings(SettingsFile),
    Rules(AccountKey),
    Signature(SignaturePath),
    Store,
    Blob(BlobKey),
    End,
}

impl EntryPath {
    /// The file `path` names; `None` for any path Sealwax doesn't write.
    pub fn parse(path: &str) -> Option<EntryPath> {
        if let Some(file) = SettingsFile::ALL.into_iter().find(|f| f.name() == path) {
            return Some(Self::Settings(file));
        }
        if let Some(name) = path.strip_prefix(RULES) {
            let key = AccountKey::parse(name.strip_suffix(RULES_EXTENSION)?).ok()?;
            return Some(Self::Rules(key)).filter(|entry| entry.to_string() == path);
        }
        if let Some(inside) = path.strip_prefix(SIGNATURES) {
            return SignaturePath::parse(inside).map(Self::Signature);
        }
        if let Some(inside) = path.strip_prefix(BLOBS) {
            let key = BlobKey::from_hex(inside.rsplit('/').next()?)?;
            return Some(Self::Blob(key)).filter(|entry| entry.to_string() == path);
        }
        match path {
            MANIFEST => Some(Self::Manifest),
            STORE => Some(Self::Store),
            END => Some(Self::End),
            _ => None,
        }
    }

    /// The most bytes the file may have; `None` for the database and the messages, which only
    /// the manifest's total bounds.
    pub fn max_bytes(&self) -> Option<u64> {
        match self {
            Self::Manifest | Self::Settings(_) | Self::Rules(_) | Self::Signature(_) => Some(MIB),
            Self::Store | Self::Blob(_) => None,
            Self::End => Some(64 * MIB),
        }
    }
}

/// The path in the archive.
impl fmt::Display for EntryPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Manifest => f.write_str(MANIFEST),
            Self::Settings(file) => f.write_str(file.name()),
            Self::Rules(key) => write!(f, "{RULES}{key}{RULES_EXTENSION}"),
            Self::Signature(path) => write!(f, "{SIGNATURES}{}", path.as_str()),
            Self::Store => f.write_str(STORE),
            Self::Blob(key) => {
                let hex = key.to_hex();
                write!(f, "{BLOBS}{}/{}/{hex}", &hex[..2], &hex[2..4])
            }
            Self::End => f.write_str(END),
        }
    }
}

/// The kind only: account keys and file names are the user's.
impl fmt::Debug for EntryPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Manifest => "Manifest",
            Self::Settings(_) => "Settings",
            Self::Rules(_) => "Rules",
            Self::Signature(_) => "Signature",
            Self::Store => "Store",
            Self::Blob(_) => "Blob",
            Self::End => "End",
        })
    }
}

/// Why a manifest or an end record can't be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordError {
    /// Written by a newer Sealwax, in a format or with a database this one can't read.
    Newer,
    Damaged,
}

/// `manifest.json`, the archive's first file: what the rest is expected to hold, for the space
/// it needs and the first lines of the review. What counts is what is really read.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    /// The version of the Sealwax that wrote it.
    pub sealwax: String,
    /// The database's schema version.
    pub schema: u32,
    /// Unix seconds.
    pub created: u64,
    pub accounts: Vec<ManifestAccount>,
    pub messages: u64,
    pub blobs: u64,
    /// The size of every file after the manifest and before the end record: the most the
    /// archive may hold.
    pub bytes: u64,
}

/// An account as the review page names it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestAccount {
    pub name: String,
    pub address: String,
    pub incoming: String,
    pub outgoing: String,
}

impl Manifest {
    /// Reads a manifest, refusing one of a newer format or with a schema above `newest_schema`.
    pub fn from_json(json: &[u8], newest_schema: u32) -> Result<Manifest, RecordError> {
        /// What every format has: read first, since a newer one may differ in the rest.
        #[derive(Deserialize)]
        struct Head {
            format: u32,
        }
        let head: Head = from_json(json)?;
        if head.format > FORMAT {
            return Err(RecordError::Newer);
        }
        let manifest: Manifest = from_json(json)?;
        if manifest.schema > newest_schema {
            return Err(RecordError::Newer);
        }
        let texts = manifest.accounts.iter().flat_map(|account| {
            [
                &account.name,
                &account.address,
                &account.incoming,
                &account.outgoing,
            ]
        });
        let clean = texts
            .chain([&manifest.sealwax])
            .all(|text| !text.chars().any(char::is_control));
        if manifest.format == 0 || manifest.schema == 0 || !clean {
            return Err(RecordError::Damaged);
        }
        Ok(manifest)
    }

    pub fn to_json(&self) -> Vec<u8> {
        to_json(self)
    }
}

impl fmt::Debug for Manifest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Manifest")
            .field("format", &self.format)
            .field("sealwax", &self.sealwax)
            .field("schema", &self.schema)
            .field("accounts", &self.accounts.len())
            .field("messages", &self.messages)
            .field("blobs", &self.blobs)
            .field("bytes", &self.bytes)
            .finish_non_exhaustive()
    }
}

/// `end.json`, the archive's last file: what was really written.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndRecord {
    /// Every file but the messages, the manifest and this one, in the archive's order.
    pub files: Vec<FileRecord>,
    /// The messages written, the damaged ones included.
    pub blobs: u64,
    pub blob_bytes: u64,
    /// Messages the database names whose file was gone when the backup was made.
    pub missing: Vec<BlobKey>,
    /// Messages written as they were found, with bytes that aren't the ones their name stands
    /// for.
    pub damaged: Vec<BlobKey>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileRecord {
    pub path: String,
    pub bytes: u64,
    /// The SHA-256 of the file's bytes.
    pub sha256: BlobKey,
}

impl EndRecord {
    pub fn from_json(json: &[u8]) -> Result<EndRecord, RecordError> {
        from_json(json)
    }

    pub fn to_json(&self) -> Vec<u8> {
        to_json(self)
    }
}

impl fmt::Debug for EndRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EndRecord")
            .field("files", &self.files.len())
            .field("blobs", &self.blobs)
            .field("blob_bytes", &self.blob_bytes)
            .field("missing", &self.missing.len())
            .field("damaged", &self.damaged.len())
            .finish()
    }
}

fn from_json<T: DeserializeOwned>(json: &[u8]) -> Result<T, RecordError> {
    serde_json::from_slice(json).map_err(|_| RecordError::Damaged)
}

fn to_json(record: &impl Serialize) -> Vec<u8> {
    serde_json::to_vec_pretty(record).expect("a record of plain fields is always JSON")
}

/// As lowercase hexadecimal.
impl Serialize for BlobKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for BlobKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<BlobKey, D::Error> {
        let text = String::deserialize(deserializer)?;
        BlobKey::from_hex(&text).ok_or_else(|| D::Error::custom("not a SHA-256"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn key(byte: u8) -> BlobKey {
        BlobKey([byte; 32])
    }

    fn manifest() -> Manifest {
        Manifest {
            format: FORMAT,
            sealwax: "1.8.0".into(),
            schema: 15,
            created: 1_797_000_000,
            accounts: vec![ManifestAccount {
                name: "Arbeid".into(),
                address: "kari@example.test".into(),
                incoming: "imap.example.test".into(),
                outgoing: "smtp.example.test".into(),
            }],
            messages: 3,
            blobs: 2,
            bytes: 4096,
        }
    }

    #[test]
    fn every_kind_of_path_reads_back_and_sorts_in_the_archives_order() {
        let hex = "0a".repeat(32);
        let paths = [
            "manifest.json".to_owned(),
            "config.toml".to_owned(),
            "keys.toml".to_owned(),
            "accounts.toml".to_owned(),
            "layout.toml".to_owned(),
            "rules/hjem.sieve".to_owned(),
            "rules/work.sieve".to_owned(),
            "signatures/arbeid/logo.png".to_owned(),
            "signatures/blåbær.html".to_owned(),
            "store.sqlite".to_owned(),
            format!("blobs/0a/0a/{hex}"),
            format!("blobs/ff/ff/{}", "ff".repeat(32)),
            "end.json".to_owned(),
        ];
        let entries: Vec<EntryPath> = paths
            .iter()
            .map(|path| EntryPath::parse(path).unwrap_or_else(|| panic!("{path}")))
            .collect();
        for (entry, path) in entries.iter().zip(&paths) {
            assert_eq!(entry.to_string(), *path);
        }
        assert!(entries.is_sorted_by(|a, b| a < b));
    }

    #[test]
    fn other_paths_are_refused() {
        let hex = "0a".repeat(32);
        for path in [
            "",
            "/config.toml",
            "./config.toml",
            "Config.toml",
            "config.toml/",
            "accounts-pending",
            "store.sqlite-wal",
            "rules/../config.toml",
            "rules/Work.sieve",
            "rules/.sieve",
            "rules/work",
            "rules/a/b.sieve",
            "signatures/",
            "signatures//a.html",
            "signatures/../config.toml",
            "signatures/a/../../x",
            "signatures/a/.",
            "signatures/a\\b",
            "signatures/a\nb",
            "signatures/a/",
            &format!("blobs/{hex}"),
            &format!("blobs/0a/0b/{hex}"),
            &format!("blobs/0a/0a/../0a/{hex}"),
            &format!("blobs/0A/0A/{}", "0A".repeat(32)),
            &format!("blobs/0a/0a/{hex}0"),
        ] {
            assert!(EntryPath::parse(path).is_none(), "{path:?}");
        }
    }

    #[test]
    fn a_manifest_reads_back_and_ignores_unknown_fields() {
        let manifest = manifest();
        let json = manifest.to_json();
        assert_eq!(Manifest::from_json(&json, 15), Ok(manifest.clone()));
        let text = String::from_utf8(json).unwrap();
        let more = text.replacen('{', "{\"later\": {\"a\": [1]},", 1);
        assert_eq!(Manifest::from_json(more.as_bytes(), 15), Ok(manifest));
    }

    #[test]
    fn a_newer_format_or_schema_is_told_apart_from_damage() {
        let newer = br#"{"format": 2, "other": true}"#;
        assert_eq!(Manifest::from_json(newer, 15), Err(RecordError::Newer));
        let json = manifest().to_json();
        assert_eq!(Manifest::from_json(&json, 14), Err(RecordError::Newer));
        for damaged in [
            &b""[..],
            b"{}",
            b"[1]",
            br#"{"format": 1}"#,
            br#"{"format": -1}"#,
            b"\xff",
        ] {
            assert_eq!(Manifest::from_json(damaged, 15), Err(RecordError::Damaged));
        }
        for change in [
            |m: &mut Manifest| m.format = 0,
            |m: &mut Manifest| m.schema = 0,
            |m: &mut Manifest| m.accounts[0].name = "a\u{1b}[2J".into(),
        ] {
            let mut changed = manifest();
            change(&mut changed);
            let read = Manifest::from_json(&changed.to_json(), 15);
            assert_eq!(read, Err(RecordError::Damaged));
        }
    }

    #[test]
    fn deep_json_is_refused_rather_than_followed() {
        let deep = format!("{{\"format\": 1, \"x\": {}", "[".repeat(1_000_000));
        assert_eq!(
            Manifest::from_json(deep.as_bytes(), 15),
            Err(RecordError::Damaged)
        );
    }

    #[test]
    fn an_end_record_reads_back_with_its_sums_as_hex() {
        let end = EndRecord {
            files: vec![FileRecord {
                path: "config.toml".into(),
                bytes: 12,
                sha256: key(0xab),
            }],
            blobs: 2,
            blob_bytes: 900,
            missing: vec![key(1)],
            damaged: vec![key(2)],
        };
        let json = end.to_json();
        assert!(String::from_utf8_lossy(&json).contains(&"ab".repeat(32)));
        assert_eq!(EndRecord::from_json(&json), Ok(end));
        let odd = br#"{"files":[],"blobs":0,"blob_bytes":0,"missing":["AB"],"damaged":[]}"#;
        assert_eq!(EndRecord::from_json(odd), Err(RecordError::Damaged));
    }

    #[test]
    fn debug_output_names_nothing_of_the_users() {
        let path = EntryPath::parse("rules/hemmelig.sieve").unwrap();
        let shown = format!("{path:?} {:?}", manifest());
        for word in ["hemmelig", "kari", "Arbeid", "example.test"] {
            assert!(!shown.contains(word), "{shown}");
        }
    }

    #[test]
    fn a_passphrase_is_counted_in_characters() {
        assert!(!is_long_enough("blåbærsylte"));
        assert!(is_long_enough("blåbærsyltet"));
    }

    proptest! {
        #[test]
        fn a_path_taken_is_the_path_written(path in "(signatures/|rules/|blobs/)?[a-z0-9./å\\\\-]{0,40}") {
            if let Some(entry) = EntryPath::parse(&path) {
                prop_assert_eq!(entry.to_string(), path);
            }
        }
    }
}
