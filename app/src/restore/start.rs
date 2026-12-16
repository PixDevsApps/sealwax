//! The restart a restore ends with (ADR-036), and the start after it. Once the profile is ready,
//! Sealwax quits and this process becomes a new Sealwax (`exec`): not a child of it, because a
//! Flatpak ends with its first process. The new one moves the profile into place before it reads
//! any of it. When it can't, it shows a window with the reason instead of opening a profile that
//! may be half moved.

use crate::accessibility;
use crate::application::{ICON_NAME, app_id_from_env};
use crate::backup::{page, paragraph};
use crate::{cli, config, language};
use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::{gio, glib};
use libadwaita as adw;
use sealwax_infrastructure::backup::place::{self, PlaceError, Placed, Ready};
use sealwax_infrastructure::xdg::SealwaxDirs;
use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

/// A profile waits for the next start. It holds the data folder's lock until this process ends,
/// which is what that start waits for.
static READY: Mutex<Option<Ready>> = Mutex::new(None);
/// Sealwax starts again once it has quit, with these arguments.
static RESTART: Mutex<Option<Vec<OsString>>> = Mutex::new(None);
/// This start put a restored profile into place.
static RESTORED: AtomicBool = AtomicBool::new(false);

/// Why this start doesn't open Sealwax.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Problem {
    /// Another Sealwax still has the profile open.
    Busy,
    /// The files couldn't be moved; the reason, in the system's words.
    Failed(String),
    /// The restore was dropped, and the profile is as it was.
    GivenUp,
}

impl From<PlaceError> for Problem {
    fn from(error: PlaceError) -> Problem {
        match error {
            PlaceError::Busy => Problem::Busy,
            PlaceError::Profile(error) => Problem::Failed(error.to_string()),
            PlaceError::Io(error) => Problem::Failed(error.to_string()),
        }
    }
}

/// Puts a restored profile that waits for this start into place. After an error Sealwax must not
/// open the profile; [`show`] says why.
pub(crate) fn finish() -> Result<(), Problem> {
    let problem = match place::finish(&SealwaxDirs::named(config::DIR_NAME)) {
        Ok(Placed::Nothing) => return Ok(()),
        Ok(Placed::Restored) => {
            RESTORED.store(true, Ordering::Relaxed);
            return Ok(());
        }
        Ok(Placed::GivenUp) => Problem::GivenUp,
        Err(error) => {
            tracing::error!(%error, "a restore couldn't be finished");
            eprintln!("Sealwax couldn't finish restoring the backup: {error}");
            error.into()
        }
    };
    Err(problem)
}

/// Whether this start put a restored profile into place; the first asker is told.
pub(crate) fn take_restored() -> bool {
    RESTORED.swap(false, Ordering::Relaxed)
}

/// The next start has a profile to put into place: `ready` is kept until this process ends, and
/// Sealwax starts again then. Not with the link or the folder it was given long ago.
pub(super) fn keep(ready: Ready) {
    set(&READY, ready);
    set(&RESTART, arguments(std::iter::empty()));
}

fn set<T>(place: &Mutex<Option<T>>, value: T) {
    *place.lock().unwrap_or_else(PoisonError::into_inner) = Some(value);
}

#[cfg(feature = "test-hooks")]
pub(crate) fn is_restart_asked() -> bool {
    RESTART
        .lock()
        .is_ok_and(|arguments| arguments.as_ref().is_some())
}

/// Once the application has ended: starts Sealwax again if that was asked for. Returns when it
/// wasn't, or when it can't; the user's next start does the same then.
pub(crate) fn restart_if_asked() {
    let asked = RESTART
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    let (Some(arguments), Some(exe)) = (asked, exe()) else {
        return;
    };
    tracing::info!("starting again");
    let mut command = Command::new(exe);
    command.args(arguments);
    language::undo(&mut command);
    let error = command.exec();
    tracing::error!(%error, "Sealwax couldn't start again");
    eprintln!("Sealwax couldn't start again ({error}). Start it yourself to finish the restore.");
}

/// This program. An update may have replaced the file meanwhile, and Linux then adds a word to
/// the old one's name: the new one is meant.
fn exe() -> Option<PathBuf> {
    match std::env::current_exe() {
        Ok(path) => {
            let bytes = path.as_os_str().as_bytes();
            let bytes = bytes.strip_suffix(b" (deleted)").unwrap_or(bytes);
            Some(OsString::from_vec(bytes.to_vec()).into())
        }
        Err(error) => {
            tracing::error!(%error, "Sealwax can't tell where its program is");
            None
        }
    }
}

/// What a new Sealwax is started with to do what this one was `given` to do, and to open a window
/// whatever this one was for, since somebody pressed a button.
fn arguments(given: impl Iterator<Item = OsString>) -> Vec<OsString> {
    let restarted = format!("--{}", cli::RESTARTED);
    let dropped = [&*restarted, "--gapplication-service", "--background"];
    let kept = given.filter(|argument| !dropped.iter().any(|name| argument == name));
    std::iter::once(restarted.clone().into())
        .chain(kept)
        .collect()
}

/// Shows why Sealwax doesn't open, in an application of its own, and starts Sealwax again when
/// the problem has gone.
pub(crate) fn show(problem: Problem) -> glib::ExitCode {
    // Not the one Sealwax: that one owns the name on the bus, and links are sent to it.
    let app = adw::Application::builder()
        .application_id(app_id_from_env())
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(move |app| {
        if let Some(window) = app.active_window() {
            window.present();
            return;
        }
        gtk::Window::set_default_icon_name(ICON_NAME);
        let dirs = SealwaxDirs::named(config::DIR_NAME);
        let (quitting, again) = (app.downgrade(), app.downgrade());
        let quit = move || {
            if let Some(app) = quitting.upgrade() {
                app.quit();
            }
        };
        let open = move || {
            set(&RESTART, arguments(std::env::args_os().skip(1)));
            if let Some(app) = again.upgrade() {
                app.quit();
            }
        };
        window(app, problem.clone(), dirs, quit, open).present();
    });
    app.run_with_args::<&str>(&[]);
    restart_if_asked();
    glib::ExitCode::FAILURE
}

/// The window for `problem`. `open` is for when Sealwax can be opened after all.
pub(crate) fn window(
    app: &impl IsA<gtk::Application>,
    problem: Problem,
    dirs: SealwaxDirs,
    quit: impl Fn() + 'static,
    open: impl Fn() + 'static,
) -> adw::ApplicationWindow {
    let icon = gtk::Image::builder()
        .icon_name("dialog-warning-symbolic")
        .pixel_size(48)
        .build();
    let heading = gtk::Label::builder()
        .accessible_role(gtk::AccessibleRole::Heading)
        .css_classes(["title-2"])
        .wrap(true)
        .justify(gtk::Justification::Center)
        .build();
    heading.set_widget_name("restore-blocked-heading");
    let body = paragraph("", "restore-blocked-body");
    let reason = paragraph("", "restore-blocked-reason");
    reason.add_css_class("dim-label");
    let button = |label: String, name: &str| {
        let button = gtk::Button::builder()
            .label(label)
            .css_classes(["pill"])
            .build();
        button.set_widget_name(name);
        button
    };
    let quit_button = button(tr!("restore-blocked-quit"), "restore-blocked-quit");
    let go = button(String::new(), "restore-blocked-go");
    go.add_css_class("suggested-action");
    let buttons = gtk::Box::builder()
        .spacing(12)
        .halign(gtk::Align::Center)
        .build();
    buttons.append(&quit_button);
    buttons.append(&go);
    let content = page(&[
        icon.upcast_ref(),
        heading.upcast_ref(),
        body.upcast_ref(),
        reason.upcast_ref(),
        buttons.upcast_ref(),
    ]);
    let clamp = adw::Clamp::builder()
        .maximum_size(480)
        .valign(gtk::Align::Center)
        .child(&content)
        .build();
    let scrolled = gtk::ScrolledWindow::builder()
        .accessible_role(gtk::AccessibleRole::Region)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .child(&clamp)
        .build();
    scrolled.update_property(&[gtk::accessible::Property::Label(&tr!("restore-title"))]);
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());
    toolbar.set_content(Some(&scrolled));
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Sealwax")
        .default_width(520)
        .content(&toolbar)
        .build();
    window.set_widget_name("restore-blocked");
    window.set_default_widget(Some(&go));

    let shown = Rc::new(std::cell::RefCell::new(problem));
    let describe = {
        let (shown, go) = (shown.clone(), go.clone());
        move |announce: bool| {
            let shown = shown.borrow();
            let texts = texts(&shown);
            heading.set_label(&texts.heading);
            body.set_label(&texts.body);
            reason.set_label(&texts.reason);
            reason.set_visible(!texts.reason.is_empty());
            go.set_label(&texts.go);
            go.set_sensitive(true);
            if announce {
                let text = format!("{}. {}", texts.heading, texts.body);
                accessibility::announce(&heading, &text);
            }
        }
    };
    describe(false);
    quit_button.connect_clicked(move |_| quit());
    let open = Rc::new(open);
    let describe = Rc::new(describe);
    go.connect_clicked(move |button| {
        if *shown.borrow() == Problem::GivenUp {
            open();
            return;
        }
        button.set_sensitive(false);
        let (dirs, shown) = (dirs.clone(), shown.clone());
        let (open, describe) = (open.clone(), describe.clone());
        glib::spawn_future_local(async move {
            let placed = gio::spawn_blocking(move || place::finish(&dirs)).await;
            let problem = match placed {
                Ok(Ok(Placed::Nothing | Placed::Restored)) => {
                    open();
                    return;
                }
                Ok(Ok(Placed::GivenUp)) => Problem::GivenUp,
                Ok(Err(error)) => {
                    tracing::error!(%error, "a restore still couldn't be finished");
                    error.into()
                }
                Err(_) => Problem::Failed(String::new()),
            };
            shown.replace(problem);
            describe(true);
        });
    });
    go.grab_focus();
    window
}

struct Texts {
    heading: String,
    body: String,
    reason: String,
    go: String,
}

fn texts(problem: &Problem) -> Texts {
    let blocked = |body: String, reason: String| Texts {
        heading: tr!("restore-blocked-title"),
        body,
        reason,
        go: tr!("restore-blocked-again"),
    };
    match problem {
        Problem::Busy => blocked(tr!("restore-blocked-busy"), String::new()),
        Problem::Failed(error) if error.is_empty() => {
            blocked(tr!("restore-blocked-failed"), String::new())
        }
        Problem::Failed(error) => blocked(
            tr!("restore-blocked-failed"),
            tr!("restore-blocked-reason", error = error.as_str()),
        ),
        Problem::GivenUp => Texts {
            heading: tr!("restore-failed"),
            body: tr!("restore-given-up"),
            reason: String::new(),
            go: tr!("restore-open-sealwax"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restart_keeps_what_was_asked_for_and_opens_a_window() {
        let given = |arguments: &[&str]| {
            super::arguments(arguments.iter().map(OsString::from))
                .into_iter()
                .map(|argument| argument.into_string().unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(given(&[]), ["--restarted"]);
        assert_eq!(given(&["--gapplication-service"]), ["--restarted"]);
        assert_eq!(given(&["--background", "--restarted"]), ["--restarted"]);
        let links = given(&["--compose", "mailto:kari@example.test"]);
        assert_eq!(
            links,
            ["--restarted", "--compose", "mailto:kari@example.test"]
        );
        // What it is started with is a command line it takes.
        let parsed = cli::parse(std::iter::once("sealwax".to_owned()).chain(links)).unwrap();
        assert!(parsed.restarted && parsed.compose && !parsed.service);
    }
}
