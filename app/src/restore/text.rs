//! The words of Restore from a Backup…: how it gets on, and why a backup can't be restored.

use crate::notify;
use gtk4::glib;
use sealwax_domain::config::FileError;
use sealwax_infrastructure::backup::ReadError;
use sealwax_infrastructure::backup::place::NotReady;
use sealwax_infrastructure::backup::restore::{Progress, RestoreError};

/// The most characters shown of one thing a backup or a file name says.
const CHARS: usize = 200;
/// And of a command, whose end matters as much as its start.
const COMMAND_CHARS: usize = 4_000;

/// What a backup says, made safe to show on one line.
pub(super) fn clean(text: &str) -> String {
    notify::clean(text, CHARS)
}

/// A command as it would run, so that nothing at its end goes unseen.
pub(super) fn clean_command(command: &[String]) -> String {
    notify::clean(&command.join(" "), COMMAND_CHARS)
}

pub(super) fn progress(progress: Progress) -> (String, f64) {
    match progress {
        Progress::Reading { done, total } => {
            let fraction = (done as f64 / total.max(1) as f64).min(1.0);
            let text = tr!(
                "restore-reading",
                percent = (fraction * 100.0) as u64,
                size = glib::format_size(total).to_string()
            );
            (text, fraction)
        }
        Progress::Checking => (tr!("restore-checking"), 1.0),
    }
}

/// The first mistake in a settings file, as a clause in brackets or nothing.
pub(super) fn mistake(errors: &[FileError]) -> String {
    errors.first().map_or_else(String::new, |error| {
        tr!("restore-mistake", error = clean(&error.to_string()))
    })
}

pub(super) fn failure(error: &RestoreError) -> String {
    match error {
        RestoreError::Busy => tr!("restore-why-busy"),
        RestoreError::NoSpace { needed: 0 } => tr!("restore-why-full"),
        RestoreError::NoSpace { needed } => tr!(
            "restore-why-no-space",
            size = glib::format_size(*needed).to_string()
        ),
        RestoreError::Backup(error) => match error {
            ReadError::NotABackup | ReadError::TooMuchWork => tr!("restore-why-not-a-backup"),
            ReadError::WrongPassphrase => tr!("restore-wrong-passphrase"),
            ReadError::Newer => tr!("restore-why-newer"),
            ReadError::Damaged(_) => tr!("restore-why-damaged"),
            ReadError::Io(_) => tr!("restore-why-unreadable"),
        },
        RestoreError::Accounts { sealwax, errors } => tr!(
            "restore-why-accounts",
            mistake = mistake(errors),
            theirs = clean(sealwax),
            ours = env!("CARGO_PKG_VERSION")
        ),
        RestoreError::Cancelled | RestoreError::Store(_) => tr!("restore-why-store"),
    }
}

pub(super) fn not_ready(error: &NotReady) -> String {
    match error {
        NotReady::NotEmpty => tr!("restore-why-not-empty"),
        NotReady::Profile(_) | NotReady::Io(_) => tr!("restore-why-settings"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[test]
    fn what_a_backup_says_is_made_safe_and_kept_short() {
        let error = FileError {
            line: 3,
            column: 1,
            message: format!("unknown key \u{202e}evil\n{}", "x".repeat(500)),
        };
        let text = failure(&RestoreError::Accounts {
            sealwax: "9.0\n\u{202e}0".to_owned(),
            errors: vec![error],
        });
        assert!(
            text.contains("line 3, column 1: unknown key evil x"),
            "{text}"
        );
        assert!(text.contains("Sealwax 9.0 0"), "{text}");
        assert!(!text.contains('\u{202e}') && !text.contains('\n'), "{text}");
        assert!(text.chars().count() < 600, "{text}");
        let text = failure(&RestoreError::Accounts {
            sealwax: "1.8.0".to_owned(),
            errors: Vec::new(),
        });
        assert!(!text.contains("()") && !text.contains("line"), "{text}");
    }

    #[test]
    fn each_reason_says_what_to_do() {
        let disk = || io::Error::from(io::ErrorKind::PermissionDenied);
        let read = |error| failure(&RestoreError::Backup(error));
        assert!(read(ReadError::Newer).contains("Update Sealwax"));
        assert!(read(ReadError::Damaged("its end is missing")).contains("another copy"));
        assert!(read(ReadError::Io(disk())).contains("couldn't be read"));
        let space = failure(&RestoreError::NoSpace { needed: 3_000_000 });
        assert!(space.contains("3.0"), "{space}");
        assert!(not_ready(&NotReady::NotEmpty).contains("accounts.toml"));
    }

    #[test]
    fn progress_never_passes_the_end() {
        let (_, fraction) = progress(Progress::Reading { done: 9, total: 3 });
        assert!((fraction - 1.0).abs() < f64::EPSILON);
        let (_, fraction) = progress(Progress::Reading { done: 0, total: 0 });
        assert!(fraction.abs() < f64::EPSILON);
    }
}
