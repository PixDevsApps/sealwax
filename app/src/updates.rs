//! Check for Updates (ADR-021 amendment, 2026-10-20): only when the user runs it, the engine asks
//! GitHub which release is the latest, and a dialog says whether this Sealwax is it. When a newer
//! one is out, the dialog shows the command that installs it, with a button that copies it.
//!
//! Update Now (ADR-021 amendment, 2026-12-18): where the package's own Sealwax runs with polkit,
//! the dialog offers a button instead, the command under an expander. The engine downloads the
//! release, checks its signature and installs it through the package's root helper, the desktop
//! asking for the password; then Sealwax starts again, asking first when a draft or a backup is
//! under way. The update goes on with the dialog closed: Check for Updates shows how it gets on,
//! and a failure opens the dialog again.

use crate::accessibility;
use crate::application::{AppState, SealwaxApplication};
use crate::window::Window;
use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::{gio, glib};
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_domain::updates::{self, Outcome, Version};
use sealwax_engine::api::{Command, Event, RequestId, UpdateError, UpdateNowError, UpdateStep};
use sealwax_infrastructure::update_install::{InstallError, Installer};
use sealwax_ui_model::actions::ActionId;
use sealwax_ui_model::keymap::Keymap;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Duration;

/// The dialog's widget name, for the self-tests.
pub(crate) const DIALOG: &str = "check-for-updates";
/// The command's label.
pub(crate) const COMMAND: &str = "update-command";
/// The button that copies the command.
pub(crate) const COPY: &str = "update-copy";
/// Update Now, and Try Again after a failure.
pub(crate) const UPDATE_NOW: &str = "update-now";
/// The expander that holds the command under Update Now.
pub(crate) const TERMINAL: &str = "update-terminal";
pub(crate) const PROGRESS: &str = "update-progress";
pub(crate) const CANCEL: &str = "update-cancel";
pub(crate) const RESTART: &str = "update-restart";

/// The folder in the cache the engine downloads into.
const FOLDER: &str = "update";
/// How long "Sealwax starts again now" shows before it does.
const RESTART_DELAY: Duration = Duration::from_millis(1500);

thread_local! {
    static OPEN: Cell<bool> = const { Cell::new(false) };
    /// The update under way.
    static RUNNING: RefCell<Option<Rc<Running>>> = const { RefCell::new(None) };
}

#[cfg(feature = "test-hooks")]
thread_local! {
    static CAN_INSTALL: Cell<Option<bool>> = const { Cell::new(None) };
}

/// Whether Update Now is offered from now on, whatever this build is (`setup-update-now`).
#[cfg(feature = "test-hooks")]
pub(crate) fn set_can_install(can: bool) {
    CAN_INSTALL.set(Some(can));
}

/// Whether this Sealwax can install its own update ([`Installer::available`]), asked off the
/// GTK thread.
async fn can_install() -> bool {
    #[cfg(feature = "test-hooks")]
    if let Some(can) = CAN_INSTALL.get() {
        return can;
    }
    gio::spawn_blocking(|| Installer::system().available())
        .await
        .unwrap_or(false)
}

/// The running Sealwax's version.
pub(crate) fn running() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_default()
}

/// What the dialog says once the engine answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Answer {
    pub heading: String,
    pub body: String,
    /// The command that installs the newer release.
    pub command: Option<String>,
    /// The newer release, when Update Now can install it.
    pub update_now: Option<Version>,
}

pub(crate) fn answer(
    running: Version,
    result: Result<Version, UpdateError>,
    keymap: &Keymap,
    can_install: bool,
) -> Answer {
    let latest = match result {
        Ok(latest) => latest,
        Err(error) => {
            return Answer {
                heading: tr!("updates-failed-title"),
                body: failure(error),
                command: None,
                update_now: None,
            };
        }
    };
    match updates::compare(running, latest) {
        Outcome::Latest => Answer {
            heading: tr!("updates-latest-title"),
            body: tr!("updates-latest-body", running = running.to_string()),
            command: None,
            update_now: None,
        },
        Outcome::Ahead(latest) => Answer {
            heading: tr!("updates-latest-title"),
            body: tr!(
                "updates-ahead-body",
                running = running.to_string(),
                latest = latest.to_string()
            ),
            command: None,
            update_now: None,
        },
        Outcome::Newer(latest) if can_install => available(running, latest),
        Outcome::Newer(latest) => {
            let body = match keymap.shown(ActionId::Quit).first() {
                Some(key) => tr!(
                    "updates-available-body-key",
                    running = running.to_string(),
                    key = key.display()
                ),
                None => tr!("updates-available-body-menu", running = running.to_string()),
            };
            Answer {
                heading: tr!("updates-available-title", latest = latest.to_string()),
                body,
                command: Some(updates::update_command(latest)),
                update_now: None,
            }
        }
    }
}

/// A newer release Update Now can install.
fn available(running: Version, latest: Version) -> Answer {
    Answer {
        heading: tr!("updates-available-title", latest = latest.to_string()),
        body: tr!("updates-now-body", running = running.to_string()),
        command: Some(updates::update_command(latest)),
        update_now: Some(latest),
    }
}

fn failure(error: UpdateError) -> String {
    match error {
        UpdateError::Offline => tr!("updates-offline"),
        UpdateError::Timeout => tr!("updates-timeout"),
        UpdateError::Certificate => tr!("updates-certificate"),
        UpdateError::Busy => tr!("updates-busy"),
        UpdateError::NoRelease => tr!("updates-no-release"),
        UpdateError::Unreadable => tr!("updates-unreadable"),
    }
}

/// What the dialog offers after Update Now failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Offer {
    /// Try Again, and the command under the expander.
    Retry,
    /// Try Again only: the command would install the same unchecked package.
    RetryOnly,
    /// The command, shown: Update Now can't do it.
    Command,
    Nothing,
}

/// Why Update Now didn't install, and what the dialog offers then.
pub(crate) fn not_installed(error: UpdateNowError) -> (String, Offer) {
    match error {
        UpdateNowError::Unavailable => (tr!("updates-now-unavailable"), Offer::Command),
        UpdateNowError::Download(UpdateError::NoRelease) => {
            (tr!("updates-now-missing"), Offer::Command)
        }
        UpdateNowError::Download(error) => (failure(error), Offer::Retry),
        UpdateNowError::Disk => (tr!("updates-now-disk"), Offer::Retry),
        UpdateNowError::Install(error) => match error {
            InstallError::Unverified => (tr!("updates-now-unverified"), Offer::RetryOnly),
            InstallError::Dismissed => (tr!("updates-now-dismissed"), Offer::Retry),
            InstallError::NotAllowed => (tr!("updates-now-not-allowed"), Offer::Command),
            InstallError::NotNewer => (tr!("updates-now-not-newer"), Offer::Nothing),
            InstallError::Busy => (tr!("updates-now-busy"), Offer::Retry),
            InstallError::Failed | InstallError::NotStarted => {
                (tr!("updates-now-failed"), Offer::Command)
            }
        },
    }
}

/// Installs Check for Updates, once at startup. Not in a Flatpak (the owner's decision,
/// 2026-11-06): Flatpak updates it, and the command it shows is pacman's. The action stays
/// disabled, so the menu and the palette leave it out.
pub(crate) fn install(state: &Rc<AppState>) {
    if sealwax_infrastructure::sandbox::is_flatpak() {
        tracing::debug!("in a Flatpak: no Check for Updates");
        return;
    }
    let Some(actions) = state.app_actions() else {
        return;
    };
    let weak = Rc::downgrade(state);
    actions.connect(ActionId::CheckForUpdates, move || {
        if let Some(state) = weak.upgrade()
            && let Some(window) = state.window()
        {
            check(&state, &window);
        }
    });
}

/// The dialog, with its one response; closed, it lets the update go on without it.
fn new_dialog() -> adw::AlertDialog {
    let dialog = adw::AlertDialog::builder()
        .close_response("close")
        .default_response("close")
        .build();
    dialog.set_widget_name(DIALOG);
    dialog.add_response("close", &tr!("updates-close"));
    OPEN.set(true);
    dialog.connect_closed(|dialog| {
        OPEN.set(false);
        if let Some(running) = RUNNING.with_borrow(Clone::clone) {
            running.leave(dialog);
        }
    });
    dialog
}

fn check(state: &Rc<AppState>, window: &Window) {
    if OPEN.get() {
        return;
    }
    let dialog = new_dialog();
    if let Some(running) = RUNNING.with_borrow(Clone::clone) {
        running.show_in(&dialog);
        dialog.present(Some(window.window()));
        return;
    }
    let keymap = state
        .preferences()
        .map(|prefs| prefs.keymap())
        .unwrap_or_default();
    let engine = state.engine();
    let request = engine.next_request();
    let (sender, answers) = async_channel::bounded(1);
    let subscription = engine.subscribe_reply(move |event| {
        if let Event::UpdateChecked {
            request: answered,
            result,
        } = event
            && *answered == request
        {
            let _ = sender.try_send(*result);
        }
    });
    dialog.set_heading(Some(&tr!("updates-checking")));
    dialog.set_body(&tr!("updates-asking"));
    dialog.set_response_label("close", &tr!("dialog-cancel"));
    dialog.set_extra_child(Some(&adw::Spinner::new()));
    dialog.present(Some(window.window()));
    let sent = engine.send(Command::CheckForUpdates { request });
    let weak = Rc::downgrade(state);
    glib::spawn_future_local(async move {
        let _subscription = subscription;
        let can_install = can_install().await;
        let result = match sent {
            Ok(()) => match answers.recv().await {
                Ok(result) => result,
                Err(_) => {
                    tracing::warn!("the engine stopped before it answered Check for Updates");
                    Err(UpdateError::Offline)
                }
            },
            Err(_) => {
                tracing::warn!("Check for Updates has no engine to ask");
                Err(UpdateError::Offline)
            }
        };
        // Closed meanwhile: a newer dialog may be open by now.
        if dialog.root().is_none() {
            return;
        }
        let answer = answer(running(), result, &keymap, can_install);
        show(&weak, &dialog, &answer);
        accessibility::announce(
            dialog.upcast_ref::<gtk::Widget>(),
            &format!("{}. {}", answer.heading, answer.body),
        );
    });
}

/// Shows `answer` in `dialog`.
fn show(state: &Weak<AppState>, dialog: &adw::AlertDialog, answer: &Answer) {
    dialog.set_heading(Some(&answer.heading));
    dialog.set_body(&answer.body);
    dialog.set_response_label("close", &tr!("updates-close"));
    match (answer.update_now, &answer.command) {
        (Some(latest), Some(command)) => {
            let offer = offer(state, dialog, latest, &tr!("updates-now"), Some(command));
            dialog.set_extra_child(Some(&offer));
        }
        (_, Some(command)) => dialog.set_extra_child(Some(&command_box(command))),
        _ => dialog.set_extra_child(gtk::Widget::NONE),
    }
}

/// Update Now (or Try Again, as `label`), and the command under an expander when given.
fn offer(
    state: &Weak<AppState>,
    dialog: &adw::AlertDialog,
    latest: Version,
    label: &str,
    command: Option<&str>,
) -> gtk::Box {
    let button = gtk::Button::builder()
        .label(label)
        .halign(gtk::Align::Center)
        .css_classes(["pill", "suggested-action"])
        .build();
    button.set_widget_name(UPDATE_NOW);
    let (state, weak_dialog) = (state.clone(), dialog.downgrade());
    button.connect_clicked(move |_| {
        if let (Some(state), Some(dialog)) = (state.upgrade(), weak_dialog.upgrade()) {
            begin(&state, &dialog, latest);
        }
    });
    let column = gtk::Box::new(gtk::Orientation::Vertical, 12);
    column.append(&button);
    if let Some(command) = command {
        let expander = gtk::Expander::builder()
            .label(tr!("updates-terminal"))
            .child(&command_box(command))
            .build();
        expander.set_widget_name(TERMINAL);
        column.append(&expander);
    }
    column
}

/// The command, selectable in the terminal's font, and a button that copies it.
fn command_box(command: &str) -> gtk::Box {
    let label = gtk::Label::builder()
        .label(command)
        .selectable(true)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::Char)
        .xalign(0.0)
        .css_classes(["card", "sw-update-command"])
        .build();
    label.set_widget_name(COMMAND);
    // A break in the URL gets no hyphen, which would read as part of it.
    let attributes = gtk::pango::AttrList::new();
    attributes.insert(gtk::pango::AttrInt::new_insert_hyphens(false));
    label.set_attributes(Some(&attributes));
    let copy = gtk::Button::builder()
        .label(tr!("updates-copy"))
        .halign(gtk::Align::Center)
        .css_classes(["pill"])
        .build();
    copy.set_widget_name(COPY);
    let text = command.to_owned();
    copy.connect_clicked(move |button| {
        button.clipboard().set_text(&text);
        button.set_label(&tr!("updates-copied"));
        accessibility::announce(button, &tr!("updates-command-copied"));
    });
    let column = gtk::Box::new(gtk::Orientation::Vertical, 12);
    column.append(&label);
    column.append(&copy);
    column
}

/// What reaches an update under way: the engine's events, or the user's cancel.
enum Message {
    Step(UpdateStep),
    Done(Result<(), UpdateNowError>),
    Cancelled,
}

/// An update under way.
struct Running {
    request: RequestId,
    latest: Version,
    state: Weak<AppState>,
    messages: async_channel::Sender<Message>,
    step: Cell<UpdateStep>,
    /// The dialog showing it, if one is open.
    view: RefCell<Option<View>>,
}

struct View {
    dialog: adw::AlertDialog,
    bar: gtk::ProgressBar,
    cancel: gtk::Button,
}

/// Update Now, pressed in `dialog`.
fn begin(state: &Rc<AppState>, dialog: &adw::AlertDialog, latest: Version) {
    if RUNNING.with_borrow(Option::is_some) {
        return;
    }
    let engine = state.engine();
    let request = engine.next_request();
    let (messages, received) = async_channel::unbounded();
    let sender = messages.clone();
    let subscription = engine.subscribe_reply(move |event| {
        let message = match event {
            Event::UpdateProgress {
                request: answered,
                step,
            } if *answered == request => Message::Step(*step),
            Event::UpdateInstalled {
                request: answered,
                result,
            } if *answered == request => Message::Done(*result),
            _ => return,
        };
        let _ = sender.try_send(message);
    });
    let running = Rc::new(Running {
        request,
        latest,
        state: Rc::downgrade(state),
        messages,
        step: Cell::new(UpdateStep::Downloading {
            received: 0,
            total: None,
        }),
        view: RefCell::new(None),
    });
    RUNNING.set(Some(running.clone()));
    running.show_in(dialog);
    let folder = state.dirs().cache.join(FOLDER);
    let sent = engine.send(Command::UpdateNow {
        request,
        version: latest,
        folder,
    });
    if sent.is_err() {
        tracing::warn!("Update Now has no engine to ask");
        let failed = Err(UpdateNowError::Download(UpdateError::Offline));
        let _ = running.messages.try_send(Message::Done(failed));
    }
    accessibility::announce(
        dialog.upcast_ref::<gtk::Widget>(),
        &tr!("updates-downloading"),
    );
    glib::spawn_future_local(async move {
        let _subscription = subscription;
        let result = loop {
            match received.recv().await {
                Ok(Message::Step(step)) => running.step(step),
                Ok(Message::Done(result)) => break Some(result),
                Ok(Message::Cancelled) | Err(_) => break None,
            }
        };
        RUNNING.with_borrow_mut(|current| {
            if current
                .as_ref()
                .is_some_and(|now| Rc::ptr_eq(now, &running))
            {
                current.take();
            }
        });
        let (Some(result), Some(state)) = (result, running.state.upgrade()) else {
            return;
        };
        match result {
            Ok(()) => installed(&state, &running),
            Err(error) => running.failed(&state, error),
        }
    });
}

impl Running {
    /// Shows the update in `dialog`.
    fn show_in(self: &Rc<Self>, dialog: &adw::AlertDialog) {
        dialog.set_heading(Some(&tr!(
            "updates-updating-title",
            latest = self.latest.to_string()
        )));
        dialog.set_response_label("close", &tr!("updates-close"));
        let bar = gtk::ProgressBar::builder().show_text(true).build();
        bar.set_widget_name(PROGRESS);
        let cancel = gtk::Button::builder()
            .label(tr!("updates-cancel"))
            .halign(gtk::Align::Center)
            .css_classes(["pill"])
            .build();
        cancel.set_widget_name(CANCEL);
        let weak = Rc::downgrade(self);
        cancel.connect_clicked(move |_| {
            if let Some(running) = weak.upgrade() {
                running.cancel();
            }
        });
        let column = gtk::Box::new(gtk::Orientation::Vertical, 12);
        column.append(&bar);
        column.append(&cancel);
        dialog.set_extra_child(Some(&column));
        self.view.replace(Some(View {
            dialog: dialog.clone(),
            bar,
            cancel,
        }));
        self.paint();
    }

    /// `dialog` closed: the update goes on without it.
    fn leave(&self, dialog: &adw::AlertDialog) {
        let mut view = self.view.borrow_mut();
        if view.as_ref().is_some_and(|view| view.dialog == *dialog) {
            view.take();
        }
    }

    fn step(&self, step: UpdateStep) {
        let was = self.step.replace(step);
        self.paint();
        if step == UpdateStep::Installing
            && was != step
            && let Some(view) = self.view.borrow().as_ref()
        {
            accessibility::announce(
                view.dialog.upcast_ref::<gtk::Widget>(),
                &tr!("updates-installing"),
            );
        }
    }

    fn paint(&self) {
        let view = self.view.borrow();
        let Some(view) = view.as_ref() else {
            return;
        };
        match self.step.get() {
            UpdateStep::Downloading { received, total } => {
                view.dialog.set_body(&tr!("updates-downloading"));
                let got = glib::format_size(received).to_string();
                match total.filter(|total| *total > 0) {
                    Some(total) => {
                        view.bar
                            .set_fraction((received as f64 / total as f64).min(1.0));
                        view.bar.set_text(Some(&tr!(
                            "updates-downloaded",
                            received = got,
                            total = glib::format_size(total).to_string()
                        )));
                    }
                    None => {
                        view.bar.pulse();
                        view.bar.set_text(Some(&got));
                    }
                }
            }
            UpdateStep::Installing => {
                view.dialog.set_body(&tr!("updates-installing"));
                view.bar.set_fraction(1.0);
                view.bar.set_text(None);
                view.bar.set_show_text(false);
                view.cancel.set_visible(false);
            }
        }
    }

    /// Cancel Update: the dialog offers the update again.
    fn cancel(self: &Rc<Self>) {
        if self.step.get() == UpdateStep::Installing {
            return;
        }
        if let Some(state) = self.state.upgrade() {
            let _ = state.engine().send(Command::CancelUpdate {
                request: self.request,
            });
        }
        let _ = self.messages.try_send(Message::Cancelled);
        RUNNING.with_borrow_mut(|current| {
            if current.as_ref().is_some_and(|now| Rc::ptr_eq(now, self)) {
                current.take();
            }
        });
        if let Some(view) = self.view.take() {
            show(
                &self.state,
                &view.dialog,
                &available(running(), self.latest),
            );
        }
    }

    /// The dialog showing the update, or a new one when it was closed. `None` without a
    /// window.
    fn dialog(&self, state: &Rc<AppState>) -> Option<adw::AlertDialog> {
        if let Some(view) = self.view.take() {
            return Some(view.dialog);
        }
        let window = state.window()?;
        if OPEN.get() {
            return None;
        }
        let dialog = new_dialog();
        dialog.present(Some(window.window()));
        Some(dialog)
    }

    fn failed(&self, state: &Rc<AppState>, error: UpdateNowError) {
        let Some(dialog) = self.dialog(state) else {
            return;
        };
        let (body, offered) = not_installed(error);
        let heading = tr!(
            "updates-not-installed-title",
            latest = self.latest.to_string()
        );
        dialog.set_heading(Some(&heading));
        dialog.set_body(&body);
        dialog.set_response_label("close", &tr!("updates-close"));
        let command = updates::update_command(self.latest);
        let again = tr!("updates-try-again");
        let child: Option<gtk::Widget> = match offered {
            Offer::Retry => {
                Some(offer(&self.state, &dialog, self.latest, &again, Some(&command)).upcast())
            }
            Offer::RetryOnly => {
                Some(offer(&self.state, &dialog, self.latest, &again, None).upcast())
            }
            Offer::Command => Some(command_box(&command).upcast()),
            Offer::Nothing => None,
        };
        dialog.set_extra_child(child.as_ref());
        accessibility::announce(
            dialog.upcast_ref::<gtk::Widget>(),
            &format!("{heading}. {body}"),
        );
    }
}

/// The update is installed: Sealwax starts again, at once when nothing is lost by it, or when
/// the user says so when a draft is being written or a backup or a restore is under way.
fn installed(state: &Rc<AppState>, running: &Running) {
    let in_the_way = crate::composer::is_writing()
        || crate::backup::is_running()
        || crate::restore::is_running();
    let dialog = running.dialog(state);
    let heading = tr!(
        "updates-installed-title",
        latest = running.latest.to_string()
    );
    let Some(dialog) = dialog else {
        if !in_the_way {
            restart(state);
        }
        return;
    };
    dialog.set_heading(Some(&heading));
    if in_the_way {
        dialog.set_body(&tr!("updates-restart-ask"));
        dialog.set_response_label("close", &tr!("updates-later"));
        let button = gtk::Button::builder()
            .label(tr!("updates-restart"))
            .halign(gtk::Align::Center)
            .css_classes(["pill", "suggested-action"])
            .build();
        button.set_widget_name(RESTART);
        let (weak, weak_dialog) = (Rc::downgrade(state), dialog.downgrade());
        button.connect_clicked(move |_| {
            if let Some(dialog) = weak_dialog.upgrade() {
                dialog.close();
            }
            if let Some(state) = weak.upgrade() {
                restart(&state);
            }
        });
        dialog.set_extra_child(Some(&button));
        accessibility::announce(
            dialog.upcast_ref::<gtk::Widget>(),
            &format!("{heading}. {}", tr!("updates-restart-ask")),
        );
    } else {
        dialog.set_body(&tr!("updates-restarting"));
        dialog.set_extra_child(gtk::Widget::NONE);
        accessibility::announce(
            dialog.upcast_ref::<gtk::Widget>(),
            &format!("{heading}. {}", tr!("updates-restarting")),
        );
        let weak = Rc::downgrade(state);
        glib::timeout_add_local_once(RESTART_DELAY, move || {
            if let Some(state) = weak.upgrade() {
                restart(&state);
            }
        });
    }
}

/// Quits as Quit does, drafts saved first, and starts the new Sealwax with a window. A draft
/// that can't be saved is asked about, and staying keeps this Sealwax running; the next start
/// is the new one.
fn restart(state: &Rc<AppState>) {
    let Some(app) = gio::Application::default().and_downcast::<SealwaxApplication>() else {
        return;
    };
    let state = state.clone();
    glib::spawn_future_local(async move {
        if let Some(window) = state.window().filter(|_| crate::composer::is_writing())
            && !crate::composer::ready_to_leave(window.window(), crate::composer::Leave::Quit).await
        {
            return;
        }
        tracing::info!("starting again after the update");
        crate::restore::start::restart_after_quit();
        // A self-test looks at what would happen next.
        if !crate::test_hooks::recording() {
            state.quit(&app);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn says_whether_this_is_the_latest() {
        let keymap = Keymap::default();
        let same = answer(v("0.5.0"), Ok(v("0.5.0")), &keymap, true);
        assert_eq!(same.heading, "You have the latest version");
        assert_eq!(same.body, "Sealwax 0.5.0 is the newest release.");
        assert_eq!(same.command, None);
        assert_eq!(same.update_now, None);
        let ahead = answer(v("0.5.1"), Ok(v("0.5.0")), &keymap, true);
        assert_eq!(ahead.heading, "You have the latest version");
        assert!(
            ahead
                .body
                .contains("0.5.1, is newer than the latest release, 0.5.0")
        );
        assert_eq!(ahead.command, None);
    }

    #[test]
    fn a_newer_release_comes_with_its_command() {
        let newer = answer(v("0.5.0"), Ok(v("0.6.0")), &Keymap::default(), false);
        assert_eq!(newer.heading, "Sealwax 0.6.0 is available");
        assert!(newer.body.starts_with("You have 0.5.0."), "{}", newer.body);
        assert!(
            newer.body.contains("press Ctrl+Q in Sealwax"),
            "{}",
            newer.body
        );
        assert_eq!(newer.command, Some(updates::update_command(v("0.6.0"))));
        let unbound = Keymap::with_overrides([(ActionId::Quit, Vec::new())]);
        let newer = answer(v("0.5.0"), Ok(v("0.6.0")), &unbound, false);
        assert!(
            newer.body.contains("choose Quit in Sealwax's menu"),
            "{}",
            newer.body
        );
    }

    #[test]
    fn update_now_where_this_sealwax_can_install_it() {
        let newer = answer(v("0.5.0"), Ok(v("0.6.0")), &Keymap::default(), true);
        assert_eq!(newer.heading, "Sealwax 0.6.0 is available");
        assert!(
            newer.body.contains("Update Now downloads the new version"),
            "{}",
            newer.body
        );
        assert_eq!(newer.update_now, Some(v("0.6.0")));
        assert_eq!(newer.command, Some(updates::update_command(v("0.6.0"))));
        let elsewhere = answer(v("0.5.0"), Ok(v("0.6.0")), &Keymap::default(), false);
        assert_eq!(elsewhere.update_now, None);
    }

    #[test]
    fn why_update_now_didnt_install() {
        use sealwax_infrastructure::update_install::InstallError as I;
        for (error, offered) in [
            (UpdateNowError::Unavailable, Offer::Command),
            (
                UpdateNowError::Download(UpdateError::NoRelease),
                Offer::Command,
            ),
            (UpdateNowError::Download(UpdateError::Offline), Offer::Retry),
            (UpdateNowError::Disk, Offer::Retry),
            (UpdateNowError::Install(I::Unverified), Offer::RetryOnly),
            (UpdateNowError::Install(I::Dismissed), Offer::Retry),
            (UpdateNowError::Install(I::NotAllowed), Offer::Command),
            (UpdateNowError::Install(I::NotNewer), Offer::Nothing),
            (UpdateNowError::Install(I::Busy), Offer::Retry),
            (UpdateNowError::Install(I::Failed), Offer::Command),
            (UpdateNowError::Install(I::NotStarted), Offer::Command),
        ] {
            let (body, offer) = not_installed(error);
            assert!(!body.is_empty(), "{error:?}");
            assert_eq!(offer, offered, "{error:?}");
        }
    }

    #[test]
    fn failures_say_what_to_do() {
        for error in [
            UpdateError::Offline,
            UpdateError::Timeout,
            UpdateError::Certificate,
            UpdateError::Busy,
            UpdateError::NoRelease,
            UpdateError::Unreadable,
        ] {
            let failed = answer(v("0.5.0"), Err(error), &Keymap::default(), true);
            assert_eq!(failed.heading, "Couldn't check for updates");
            assert!(!failed.body.is_empty());
            assert_eq!(failed.command, None);
        }
    }

    #[test]
    fn the_running_version_reads() {
        assert_eq!(running().to_string(), env!("CARGO_PKG_VERSION"));
    }
}
