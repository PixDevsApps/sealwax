//! Self-test commands for Restore from a Backup… (ADR-036). The dialog's fields and buttons go
//! through `setup-type` and `setup-click`; no file chooser opens, and Sealwax doesn't restart
//! (but see `tools/restore-restart.sh`).
//!
//! | Command | What it does |
//! | --- | --- |
//! | `restore-empty` | Takes every account out of the store and removes `accounts.toml`, so the profile is one a backup can be restored into |
//! | `restore-answer PATH\|cancel\|remote` | The next file chooser answers PATH, is cancelled, or answers a file that isn't on this computer |
//! | `restore-hold` | Readings wait before their first step, with the dialog up, until `restore-release` |
//! | `restore-release` | Lets held and later readings run |
//! | `restore-wait` | Waits until no backup is being read |
//! | `restore-keep-commands BOOL` | Sets the review's switch |
//! | `restore-blocked busy\|failed\|given-up` | Shows the window a start shows when a restore can't be finished |
//! | `assert-restore-page form\|reading\|review\|placing\|result\|closed` | The dialog's page, or that it is closed |
//! | `assert-restore-folder BOOL` | Whether the private folder with what was read is there |
//! | `assert-restore-restart BOOL` | Whether Sealwax would start again once it has quit |
//! | `assert-restore-blocked open\|quit\|none` | What the window's buttons asked for since it was shown |

use super::script::boolean;
use super::{Harness, StepResult, WAIT_TIMEOUT, equal};
use crate::restore::hooks;
use crate::restore::start::{self, Problem};
use gtk4::prelude::*;
use gtk4::{gio, glib};
use std::cell::{Cell, RefCell};
use std::fs;
use std::io;
use std::time::{Duration, Instant};

pub(super) const COMMANDS: &[(&str, usize, usize)] = &[
    ("restore-empty", 0, 0),
    ("restore-answer", 1, 1),
    ("restore-hold", 0, 0),
    ("restore-release", 0, 0),
    ("restore-wait", 0, 0),
    ("restore-keep-commands", 1, 1),
    ("restore-blocked", 1, 1),
    ("assert-restore-page", 1, 1),
    ("assert-restore-folder", 1, 1),
    ("assert-restore-restart", 1, 1),
    ("assert-restore-blocked", 1, 1),
];

thread_local! {
    static HOLD: RefCell<Option<async_channel::Sender<()>>> = const { RefCell::new(None) };
    static ASKED: Cell<&'static str> = const { Cell::new("none") };
}

pub(super) fn handles(command: &str) -> bool {
    COMMANDS.iter().any(|(name, _, _)| *name == command)
}

pub(super) async fn step(harness: &Harness, command: &str, args: &[String]) -> StepResult {
    let arg = |index: usize| args[index].as_str();
    match command {
        "restore-empty" => empty(harness).await,
        "restore-answer" => {
            hooks::answer_chooser(match arg(0) {
                "cancel" => None,
                "remote" => Some(gio::File::for_uri("resource:///backup.tar.age")),
                path => Some(gio::File::for_path(path)),
            });
            Ok(())
        }
        "restore-hold" => {
            HOLD.set(Some(hooks::hold()));
            Ok(())
        }
        "restore-release" => {
            HOLD.take();
            Ok(())
        }
        "restore-wait" => wait(|| !hooks::running(), "a backup is still being read").await,
        "restore-keep-commands" => {
            let row = harness.widget("restore-keep-commands")?;
            let row = row
                .downcast_ref::<libadwaita::SwitchRow>()
                .ok_or("it isn't a switch")?;
            row.set_active(boolean(arg(0))?);
            Ok(())
        }
        "restore-blocked" => {
            let problem = match arg(0) {
                "busy" => Problem::Busy,
                "failed" => Problem::Failed(
                    io::Error::from_raw_os_error(30).to_string(), // a read-only file system
                ),
                "given-up" => Problem::GivenUp,
                other => return Err(format!("use busy, failed or given-up, not {other}")),
            };
            ASKED.set("none");
            if let Some(shown) = blocked_window() {
                shown.destroy();
            }
            let dirs = harness.state.config().dirs.clone();
            let window = start::window(
                &harness.app,
                problem,
                dirs,
                || ASKED.set("quit"),
                || ASKED.set("open"),
            );
            window.present();
            Ok(())
        }
        "assert-restore-page" => equal(
            "the restore dialog's page",
            hooks::page().as_deref().unwrap_or("closed"),
            arg(0),
        ),
        "assert-restore-folder" => {
            let folder = harness.state.config().dirs.data.join("restore");
            equal("the private folder", folder.exists(), boolean(arg(0))?)
        }
        "assert-restore-restart" => equal(
            "a restart is asked for",
            start::is_restart_asked(),
            boolean(arg(0))?,
        ),
        "assert-restore-blocked" => equal("the window asked for", ASKED.get(), arg(0)),
        other => Err(format!("unknown command {other}")),
    }
}

/// The window `restore-blocked` shows.
pub(super) fn blocked_window() -> Option<gtk4::Window> {
    gtk4::Window::list_toplevels()
        .into_iter()
        .filter_map(|window| window.downcast().ok())
        .find(|window: &gtk4::Window| window.widget_name() == "restore-blocked")
}

/// A widget of that window.
pub(super) fn blocked_widget(name: &str) -> Option<gtk4::Widget> {
    let window = blocked_window()?;
    let mut found = None;
    super::collect(window.upcast_ref(), &mut |widget| {
        if found.is_none() && widget.widget_name() == name {
            found = Some(widget.clone());
        }
    });
    found
}

async fn wait(done: impl Fn() -> bool, why_not: &str) -> StepResult {
    let started = Instant::now();
    while !done() {
        if started.elapsed() > WAIT_TIMEOUT {
            return Err(why_not.to_owned());
        }
        glib::timeout_future(Duration::from_millis(20)).await;
    }
    Ok(())
}

async fn empty(harness: &Harness) -> StepResult {
    let accounts = harness.state.config().dirs.accounts_file();
    match fs::remove_file(accounts) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.to_string()),
        _ => {}
    }
    let mailbox = harness.state.mailbox();
    for account in mailbox.accounts() {
        let reply = mailbox
            .store()
            .ok_or("the store is not open")?
            .remove_account(account.id);
        reply.recv().await.map_err(|error| error.to_string())?;
    }
    wait(
        || mailbox.accounts().is_empty(),
        "the sidebar still lists an account",
    )
    .await
}
