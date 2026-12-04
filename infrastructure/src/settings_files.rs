//! Reading `config.toml` and `keys.toml` (ADR-009), creating them with commented defaults
//! when the palette opens one that does not exist yet, and the one line of `config.toml` the
//! app writes: the Language dialog's (ADR-033).

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use crate::accounts::replace_unless_changed;
use crate::xdg::ensure_private_dir;
use sealwax_domain::config::{self, FileError};
use sealwax_domain::language::LanguageChoice;

/// How often a write starts over when the file changed while it was being written.
const ATTEMPTS: usize = 3;

/// Settings files larger than this are refused rather than read.
pub const MAX_BYTES: u64 = 1024 * 1024;

/// The text of a settings file, or `None` when there is none.
pub fn read_optional(path: &Path) -> io::Result<Option<String>> {
    match fs::metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
        Ok(meta) if meta.len() > MAX_BYTES => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("it is larger than {MAX_BYTES} bytes"),
            ));
        }
        Ok(_) => {}
    }
    match fs::read(path) {
        Ok(bytes) => String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "it is not UTF-8 text")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Writes `text` to `path` (mode 0600) unless the file exists, creating its directory (mode
/// 0700). Returns whether it wrote the file; an existing file is never touched.
pub fn create_if_missing(path: &Path, text: &str) -> io::Result<bool> {
    if let Some(dir) = path.parent() {
        ensure_private_dir(dir)?;
    }
    let mut file = match OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Ok(false),
        Err(error) => return Err(error),
    };
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    Ok(true)
}

/// Why the language wasn't written to `config.toml`.
#[derive(Debug, thiserror::Error)]
pub enum LanguageWriteError {
    #[error("{0}")]
    Io(#[from] io::Error),
    /// The file has mistakes, which are fixed by hand first.
    #[error("config.toml has {} mistake(s); the first: {}", .0.len(), .0.first().map(ToString::to_string).unwrap_or_default())]
    Invalid(Vec<FileError>),
    #[error("config.toml kept changing while Sealwax wrote it")]
    Busy,
}

/// Sets `[appearance] language` in the `config.toml` at `path` to `choice`, creating the file
/// from the defaults when it is missing. The write is atomic and keeps the rest of the file;
/// a file changed meanwhile is read again.
pub fn write_language(path: &Path, choice: LanguageChoice) -> Result<(), LanguageWriteError> {
    for _ in 0..ATTEMPTS {
        let before = read_optional(path)?;
        let text =
            config::set_language(before.as_deref(), choice).map_err(LanguageWriteError::Invalid)?;
        if before.as_deref() == Some(text.as_str()) {
            return Ok(());
        }
        if replace_unless_changed(path, &text, Some(before.as_deref()))? {
            return Ok(());
        }
    }
    Err(LanguageWriteError::Busy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xdg::SealwaxDirs;
    use std::os::unix::fs::PermissionsExt;

    /// A scratch root inside the repository's `.local/`, never the user's folders.
    fn scratch() -> tempfile::TempDir {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.local/test-scratch");
        fs::create_dir_all(&base).unwrap();
        tempfile::tempdir_in(base).unwrap()
    }

    #[test]
    fn missing_files_read_as_none() {
        let root = scratch();
        let dirs = SealwaxDirs::under(root.path());
        assert_eq!(read_optional(&dirs.config_file()).unwrap(), None);
        fs::create_dir_all(&dirs.config).unwrap();
        fs::write(dirs.config_file(), "[appearance]\n").unwrap();
        assert_eq!(
            read_optional(&dirs.config_file()).unwrap(),
            Some("[appearance]\n".to_owned())
        );
        fs::write(dirs.keys_file(), [0xff, 0xfe]).unwrap();
        assert!(read_optional(&dirs.keys_file()).is_err());
        let big = vec![b'#'; MAX_BYTES as usize + 1];
        fs::write(dirs.keys_file(), big).unwrap();
        assert_eq!(
            read_optional(&dirs.keys_file()).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn creates_once_and_never_overwrites() {
        let root = scratch();
        let dirs = SealwaxDirs::under(root.path());
        let path = dirs.keys_file();
        assert!(create_if_missing(&path, "# defaults\n").unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), "# defaults\n");
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            fs::metadata(&dirs.config).unwrap().permissions().mode() & 0o777,
            0o700
        );
        fs::write(&path, "quit = []\n").unwrap();
        assert!(!create_if_missing(&path, "# defaults\n").unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), "quit = []\n");
    }

    #[test]
    fn the_language_is_written_into_the_file_and_a_faulty_file_is_left_alone() {
        use sealwax_domain::language::Language;
        let root = scratch();
        let dirs = SealwaxDirs::under(root.path());
        let path = dirs.config_file();
        let pseudo = LanguageChoice::Fixed(Language::Pseudo);
        write_language(&path, pseudo).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(config::Config::parse(&text).unwrap().language, pseudo);
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        write_language(&path, LanguageChoice::System).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(
            config::Config::parse(&text).unwrap().language,
            LanguageChoice::System
        );
        fs::write(&path, "[appearance]\ncorner_radius = 900\n").unwrap();
        assert!(matches!(
            write_language(&path, pseudo),
            Err(LanguageWriteError::Invalid(_))
        ));
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "[appearance]\ncorner_radius = 900\n"
        );
    }
}
