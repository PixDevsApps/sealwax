//! Self-test commands for Export Backup… (ADR-036). The dialog's fields and buttons go through
//! `setup-type`, `setup-click` and `setup-respond`; no file chooser opens.
//!
//! | Command | What it does |
//! | --- | --- |
//! | `backup-answer PATH\|cancel\|remote` | The next file chooser answers PATH, is cancelled, or answers a place that isn't on this computer |
//! | `backup-hold` | Exports wait before their first step, with the dialog up, until `backup-release` |
//! | `backup-release` | Lets held and later exports run |
//! | `backup-wait` | Waits until no export runs |
//! | `assert-backup-page form\|running\|result\|closed` | The dialog's page, or that it is closed |
//! | `assert-backup-running BOOL` | Whether an export runs |
//! | `assert-backup-file PATH PASSPHRASE MESSAGES` | PATH is a whole backup that PASSPHRASE opens, with MESSAGES messages, only its owner can read, and its `.part` is gone |
//! | `assert-backup-missing PATH` | Neither PATH nor its `.part` exists |
//! | `assert-backup-notified title\|body TEXT` | The last notification's title is TEXT, or its text holds TEXT; `title none` when there was none |

use super::script::boolean;
use super::{StepResult, WAIT_TIMEOUT, blocking, equal, number};
use crate::backup::hooks;
use gtk4::{gio, glib};
use sealwax_infrastructure::backup::archive::ArchiveReader;
use sealwax_infrastructure::backup::seal::{self, Passphrase};
use sealwax_infrastructure::store::SCHEMA_VERSION;
use std::cell::RefCell;
use std::fs::File;
use std::io::BufReader;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub(super) const COMMANDS: &[(&str, usize, usize)] = &[
    ("backup-answer", 1, 1),
    ("backup-hold", 0, 0),
    ("backup-release", 0, 0),
    ("backup-wait", 0, 0),
    ("assert-backup-page", 1, 1),
    ("assert-backup-running", 1, 1),
    ("assert-backup-file", 3, 3),
    ("assert-backup-missing", 1, 1),
    ("assert-backup-notified", 2, 2),
];

thread_local! {
    static HOLD: RefCell<Option<async_channel::Sender<()>>> = const { RefCell::new(None) };
}

pub(super) fn handles(command: &str) -> bool {
    COMMANDS.iter().any(|(name, _, _)| *name == command)
}

pub(super) async fn step(command: &str, args: &[String]) -> StepResult {
    let arg = |index: usize| args[index].as_str();
    match command {
        "backup-answer" => {
            hooks::answer_chooser(match arg(0) {
                "cancel" => None,
                "remote" => Some(gio::File::for_uri("resource:///backup.tar.age")),
                path => Some(gio::File::for_path(path)),
            });
            Ok(())
        }
        "backup-hold" => {
            HOLD.set(Some(hooks::hold()));
            Ok(())
        }
        "backup-release" => {
            HOLD.take();
            Ok(())
        }
        "backup-wait" => {
            let started = Instant::now();
            while hooks::running() {
                if started.elapsed() > WAIT_TIMEOUT {
                    return Err("the backup still runs".to_owned());
                }
                glib::timeout_future(Duration::from_millis(20)).await;
            }
            Ok(())
        }
        "assert-backup-page" => equal(
            "the backup dialog's page",
            hooks::page().as_deref().unwrap_or("closed"),
            arg(0),
        ),
        "assert-backup-running" => equal("a backup runs", hooks::running(), boolean(arg(0))?),
        "assert-backup-file" => {
            let path = PathBuf::from(arg(0));
            if part(&path).exists() {
                return Err("the unfinished file is still there".to_owned());
            }
            let passphrase = Passphrase::new(arg(1).to_owned());
            let messages = blocking(move || read(&path, &passphrase)).await??;
            equal("messages in the backup", messages, number(arg(2))? as u64)
        }
        "assert-backup-missing" => {
            let path = Path::new(arg(0));
            equal("the backup exists", path.exists(), false)?;
            equal("its unfinished file exists", part(path).exists(), false)
        }
        "assert-backup-notified" => {
            let notified = hooks::notified();
            let (title, body) = notified.unwrap_or_else(|| ("none".to_owned(), String::new()));
            match arg(0) {
                "title" => equal("the notification's title", title.as_str(), arg(1)),
                "body" if body.contains(arg(1)) => Ok(()),
                "body" => Err(format!("the notification says {body:?}")),
                other => Err(format!("title or body, not {other}")),
            }
        }
        other => Err(format!("unknown command {other}")),
    }
}

fn part(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".part");
    PathBuf::from(name)
}

/// Reads the whole backup, as a restore would before it uses any of it; its message count.
fn read(path: &Path, passphrase: &Passphrase) -> Result<u64, String> {
    let file = File::open(path).map_err(|error| error.to_string())?;
    let mode = file.metadata().map_err(|error| error.to_string())?;
    equal("the mode", mode.permissions().mode() & 0o777, 0o600)?;
    let opened = seal::open(BufReader::new(file), passphrase);
    let opened = opened.map_err(|error| format!("{error:?}"))?;
    let reader = ArchiveReader::new(opened, SCHEMA_VERSION as u32);
    let mut reader = reader.map_err(|error| format!("{error:?}"))?;
    while reader
        .next()
        .map_err(|error| format!("{error:?}"))?
        .is_some()
    {}
    Ok(reader.manifest().messages)
}
