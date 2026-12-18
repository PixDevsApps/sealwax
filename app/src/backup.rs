//! Export Backup… (ADR-036): the dialog that asks for a passphrase and a place, shows how the
//! export gets on and how it went. The export runs on its own thread
//! (`infrastructure::backup::export`); the dialog can be closed meanwhile and the command shows
//! it again. While it runs the application is held, so closing the window lets it finish, and
//! Quit asks first. A result nobody saw waits for the command, with a toast or, without a
//! window, a notification that opens it. Neither the passphrase nor a path is logged.

use crate::accessibility;
use crate::application::{AppState, ICON_NAME, SealwaxApplication};
use crate::mailbox;
use crate::notify;
use crate::search::thousands;
use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::{gio, glib};
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_domain::backup::{MIN_PASSPHRASE_CHARS, is_long_enough};
use sealwax_infrastructure::backup::clear_leftovers;
use sealwax_infrastructure::backup::export::{
    self, ExportError, Exported, Place, Progress, Request,
};
use sealwax_infrastructure::backup::seal::Passphrase;
use sealwax_infrastructure::cancel::Cancel;
use sealwax_ui_model::actions::ActionId;
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

/// The dialog's and the Quit question's widget names, for the self-tests.
pub(crate) const DIALOG: &str = "backup";
pub(crate) const QUIT_DIALOG: &str = "backup-quit";
/// The result's notification, when no window is open.
const NOTIFICATION_ID: &str = "backup";
/// How long Quit waits for a cancelled export: it stops within half a second unless it waits
/// for a slow disk, and what it would leave then is a `.part` file the next export removes.
const QUIT_WAIT: Duration = Duration::from_secs(3);

/// About what the archive adds to each file: a header of 512 bytes, and half of that to fill up
/// its last block.
const ENTRY_BYTES: u64 = 768;

const FORM: &str = "form";
const RUNNING: &str = "running";
const RESULT: &str = "result";

/// How a backup went, until the dialog has shown it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Outcome {
    made: bool,
    text: String,
}

/// The export under way.
struct Run {
    cancel: Cancel,
    progress: Progress,
    /// Closes when the export has ended.
    ended: async_channel::Receiver<()>,
}

thread_local! {
    static RUN: RefCell<Option<Run>> = const { RefCell::new(None) };
    static OUTCOME: RefCell<Option<Outcome>> = const { RefCell::new(None) };
    /// The dialog, while it is open: its widgets' handlers hold it weakly.
    static VIEW: RefCell<Option<Rc<View>>> = const { RefCell::new(None) };
    /// The self-test's file chooser: the place it answers, or `None` for Cancel.
    static CHOOSER: RefCell<Option<Option<gio::File>>> = const { RefCell::new(None) };
    /// The self-test's hold: an export waits until the sender is dropped.
    static HOLD: RefCell<Option<async_channel::Receiver<()>>> = const { RefCell::new(None) };
    /// The notification sent last (its title and text), for the self-tests.
    static NOTIFIED: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

/// Installs Export Backup…, offered while there is an account, and removes what a crashed
/// export left. Once at startup.
pub(crate) fn install(app: &SealwaxApplication, state: &Rc<AppState>) {
    let dirs = state.config().dirs.clone();
    drop(gio::spawn_blocking(move || clear_leftovers(&dirs)));
    let Some(actions) = state.app_actions() else {
        return;
    };
    let (weak_app, weak) = (app.downgrade(), Rc::downgrade(state));
    actions.connect(ActionId::ExportBackup, move || {
        if let (Some(app), Some(state)) = (weak_app.upgrade(), weak.upgrade()) {
            present(&app, &state);
        }
    });
    let follow = |state: &AppState| {
        if let Some(actions) = state.app_actions() {
            let applies = !state.mailbox().accounts().is_empty();
            actions.set_applies(ActionId::ExportBackup, applies);
        }
    };
    follow(state);
    let weak = Rc::downgrade(state);
    state.mailbox().connect_folders_changed(move || {
        if let Some(state) = weak.upgrade() {
            follow(&state);
        }
    });
}

pub(crate) fn is_running() -> bool {
    RUN.with_borrow(Option::is_some)
}

/// Cancels the export under way, for Quit. What it returns resolves once the export has ended,
/// or after [`QUIT_WAIT`]; `None` when none runs.
pub(crate) fn stop() -> Option<impl Future<Output = ()> + use<>> {
    let ended = RUN.with_borrow(|run| {
        let run = run.as_ref()?;
        run.cancel.cancel();
        Some(run.ended.clone())
    })?;
    Some(async move {
        let wait = async move { ended.recv().await.is_ok() };
        if mailbox::with_timeout(wait, QUIT_WAIT).await.is_none() {
            tracing::warn!("quitting before the cancelled backup has ended");
        }
    })
}

/// Asks whether to stop the backup and quit. Returns whether it asked; without a backup under
/// way, or a window to ask in, Quit goes on.
pub(crate) fn ask_before_quit(app: &SealwaxApplication, state: &Rc<AppState>) -> bool {
    let Some(window) = state.window().filter(|_| is_running()) else {
        return false;
    };
    let shown = window.window().visible_dialog();
    if shown.is_some_and(|dialog| dialog.widget_name() == QUIT_DIALOG) {
        return true;
    }
    let dialog = adw::AlertDialog::builder()
        .heading(tr!("backup-quit-title"))
        .body(tr!("backup-quit-body"))
        .close_response("stay")
        .default_response("stay")
        .build();
    dialog.set_widget_name(QUIT_DIALOG);
    dialog.add_response("stay", &tr!("backup-quit-stay"));
    dialog.add_response("stop", &tr!("backup-quit-stop"));
    dialog.set_response_appearance("stop", adw::ResponseAppearance::Destructive);
    let (app, weak) = (app.downgrade(), Rc::downgrade(state));
    dialog.connect_response(Some("stop"), move |_, _| {
        if let (Some(app), Some(state)) = (app.upgrade(), weak.upgrade()) {
            state.ask_to_quit(&app);
        }
    });
    dialog.present(Some(window.window()));
    true
}

/// Shows the dialog: how the backup gets on, how it went, or the passphrase for a new one.
fn present(app: &SealwaxApplication, state: &Rc<AppState>) {
    app.withdraw_notification(NOTIFICATION_ID);
    if VIEW.with_borrow(Option::is_some) {
        return;
    }
    if state.window().is_none() {
        state.show_main_window(app);
    }
    let Some(window) = state.window() else {
        return;
    };
    let view = View::new(app, state);
    VIEW.set(Some(view.clone()));
    // Closed, or gone with its window: either way the passphrase goes with it.
    view.dialog.connect_closed(|_| drop(VIEW.take()));
    view.dialog.connect_unrealize(|dialog| {
        let dialog = dialog.downgrade();
        glib::idle_add_local_once(move || {
            let gone = dialog.upgrade().is_some_and(|dialog| {
                !dialog.is_realized() && self::view().is_some_and(|view| view.dialog == dialog)
            });
            if gone {
                VIEW.take();
            }
        });
    });
    view.refresh();
    view.dialog.present(Some(window.window()));
}

fn view() -> Option<Rc<View>> {
    VIEW.with_borrow(Clone::clone)
}

/// What is wrong with what is typed so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Typed {
    Nothing,
    /// How many characters are missing.
    Short(usize),
    Differs,
    Ready,
}

fn typed(first: &str, second: &str) -> Typed {
    if first.is_empty() {
        Typed::Nothing
    } else if !is_long_enough(first) {
        Typed::Short(MIN_PASSPHRASE_CHARS - first.chars().count())
    } else if first != second {
        Typed::Differs
    } else {
        Typed::Ready
    }
}

struct View {
    app: glib::WeakRef<SealwaxApplication>,
    state: std::rc::Weak<AppState>,
    dialog: adw::Dialog,
    close: gtk::Button,
    choose: gtk::Button,
    stack: gtk::Stack,
    first: adw::PasswordEntryRow,
    second: adw::PasswordEntryRow,
    hint: gtk::Label,
    size: gtk::Label,
    status: gtk::Label,
    bar: gtk::ProgressBar,
    stop: gtk::Button,
    icon: gtk::Image,
    heading: gtk::Label,
    outcome: gtk::Label,
    again: gtk::Button,
    /// The file chooser is open.
    choosing: Cell<bool>,
}

pub(crate) fn paragraph(text: &str, name: &str) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(text)
        .wrap(true)
        .xalign(0.0)
        .build();
    label.set_widget_name(name);
    label
}

/// Names the buttons libadwaita puts in a password row (Show Password), which have only a
/// tooltip, for screen readers; the tooltip changes with what the button does.
pub(crate) fn name_row_buttons(widget: &gtk::Widget) {
    let mut child = widget.first_child();
    while let Some(current) = child {
        if current.is::<gtk::Button>() {
            let follow = |button: &gtk::Widget| {
                if let Some(text) = button.tooltip_text() {
                    button.update_property(&[gtk::accessible::Property::Label(&text)]);
                }
            };
            current.set_widget_name("backup-row-button");
            follow(&current);
            current.connect_tooltip_text_notify(follow);
        } else {
            name_row_buttons(&current);
        }
        child = current.next_sibling();
    }
}

pub(crate) fn page(children: &[&gtk::Widget]) -> gtk::Box {
    let page = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(18)
        .margin_top(12)
        .margin_bottom(24)
        .margin_start(18)
        .margin_end(18)
        .build();
    for child in children {
        page.append(*child);
    }
    page
}

impl View {
    fn new(app: &SealwaxApplication, state: &Rc<AppState>) -> Rc<View> {
        let close = gtk::Button::with_label(&tr!("dialog-cancel"));
        close.set_widget_name("backup-close");
        let choose = gtk::Button::builder()
            .label(tr!("backup-choose"))
            .css_classes(["suggested-action"])
            .sensitive(false)
            .build();
        choose.set_widget_name("backup-choose");
        let header = adw::HeaderBar::builder()
            .show_start_title_buttons(false)
            .show_end_title_buttons(false)
            .build();
        header.pack_start(&close);
        header.pack_end(&choose);

        let entry = |title: String, name: &str| {
            let row = adw::PasswordEntryRow::builder().title(title).build();
            row.set_widget_name(name);
            row
        };
        let first = entry(tr!("backup-passphrase"), "backup-passphrase");
        let second = entry(tr!("backup-passphrase-again"), "backup-passphrase-again");
        let passphrase = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .build();
        passphrase.update_property(&[gtk::accessible::Property::Label(&tr!("backup-passphrase"))]);
        passphrase.append(&first);
        passphrase.append(&second);
        let hint = paragraph("", "backup-hint");
        hint.add_css_class("sw-secondary");
        for row in [&first, &second] {
            name_row_buttons(row.upcast_ref());
            // The text inside has the focus, not the row.
            if let Some(text) = row.delegate() {
                text.upcast_ref::<gtk::Widget>().update_relation(&[
                    gtk::accessible::Relation::DescribedBy(&[hint.upcast_ref()]),
                ]);
            }
        }
        // A line kept free for the size, which comes once the dialog has its height.
        let size = paragraph(" ", "backup-size");
        let form = page(&[
            paragraph(&tr!("backup-body"), "backup-body").upcast_ref(),
            passphrase.upcast_ref(),
            hint.upcast_ref(),
            size.upcast_ref(),
        ]);

        let status = paragraph("", "backup-status");
        let bar = gtk::ProgressBar::new();
        bar.set_widget_name("backup-bar");
        bar.update_property(&[gtk::accessible::Property::Label(&tr!("backup-progress"))]);
        let stop = gtk::Button::builder()
            .label(tr!("backup-stop"))
            .halign(gtk::Align::Center)
            .css_classes(["pill"])
            .build();
        stop.set_widget_name("backup-stop");
        let running_body = paragraph(&tr!("backup-running-body"), "backup-running-body");
        running_body.add_css_class("sw-secondary");
        let running = page(&[
            status.upcast_ref(),
            bar.upcast_ref(),
            running_body.upcast_ref(),
            stop.upcast_ref(),
        ]);

        let again = gtk::Button::builder()
            .label(tr!("backup-again"))
            .halign(gtk::Align::Center)
            .css_classes(["pill"])
            .build();
        again.set_widget_name("backup-again");
        let icon = gtk::Image::builder().pixel_size(48).build();
        icon.add_css_class("sw-secondary");
        let heading = gtk::Label::builder()
            .accessible_role(gtk::AccessibleRole::Heading)
            .css_classes(["title-2"])
            .wrap(true)
            .justify(gtk::Justification::Center)
            .build();
        heading.set_widget_name("backup-heading");
        let outcome = paragraph("", "backup-outcome");
        let result = page(&[
            icon.upcast_ref(),
            heading.upcast_ref(),
            outcome.upcast_ref(),
            again.upcast_ref(),
        ]);

        let stack = gtk::Stack::builder().vhomogeneous(false).build();
        stack.add_named(&form, Some(FORM));
        stack.add_named(&running, Some(RUNNING));
        stack.add_named(&result, Some(RESULT));
        // A page without a control can still be scrolled with the keyboard, so it has a name.
        let scrolled = gtk::ScrolledWindow::builder()
            .accessible_role(gtk::AccessibleRole::Region)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&stack)
            .build();
        scrolled.update_property(&[gtk::accessible::Property::Label(&tr!("backup-title"))]);
        let toolbar = adw::ToolbarView::new();
        toolbar.add_top_bar(&header);
        toolbar.set_content(Some(&scrolled));
        let dialog = adw::Dialog::builder()
            .title(tr!("backup-title"))
            .content_width(460)
            .child(&toolbar)
            .build();
        dialog.set_widget_name(DIALOG);

        let view = Rc::new(View {
            app: app.downgrade(),
            state: Rc::downgrade(state),
            dialog,
            close,
            choose,
            stack,
            first,
            second,
            hint,
            size,
            status,
            bar,
            stop,
            icon,
            heading,
            outcome,
            again,
            choosing: Cell::new(false),
        });
        view.connect();
        view.estimate(state);
        view
    }

    fn connect(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.close.connect_clicked(move |_| {
            if let Some(view) = weak.upgrade() {
                view.dialog.close();
            }
        });
        for row in [&self.first, &self.second] {
            let weak = Rc::downgrade(self);
            row.connect_changed(move |_| {
                if let Some(view) = weak.upgrade() {
                    view.check();
                }
            });
        }
        let weak = Rc::downgrade(self);
        self.first.connect_entry_activated(move |_| {
            if let Some(view) = weak.upgrade() {
                view.second.grab_focus();
            }
        });
        let weak = Rc::downgrade(self);
        self.second.connect_entry_activated(move |_| {
            if let Some(view) = weak.upgrade() {
                view.choose_place();
            }
        });
        let weak = Rc::downgrade(self);
        self.choose.connect_clicked(move |_| {
            if let Some(view) = weak.upgrade() {
                view.choose_place();
            }
        });
        let weak = Rc::downgrade(self);
        self.stop.connect_clicked(move |_| {
            RUN.with_borrow(|run| {
                if let Some(run) = run {
                    run.cancel.cancel();
                }
            });
            if let Some(view) = weak.upgrade() {
                view.refresh();
            }
        });
        let weak = Rc::downgrade(self);
        self.again.connect_clicked(move |_| {
            if let Some(view) = weak.upgrade() {
                view.refresh();
            }
        });
        self.check();
    }

    fn typed(&self) -> Typed {
        typed(&self.first.text(), &self.second.text())
    }

    /// The hint and the button follow what is typed.
    fn check(&self) {
        let typed = self.typed();
        let hint = match typed {
            Typed::Nothing => tr!("backup-hint", count = MIN_PASSPHRASE_CHARS),
            Typed::Short(count) => tr!("backup-too-short", count = count),
            Typed::Differs => tr!("backup-differs"),
            Typed::Ready => tr!("backup-ready"),
        };
        self.hint.set_label(&hint);
        self.choose.set_sensitive(typed == Typed::Ready);
    }

    /// About how large the file will be: the messages as they are, and the database (what still
    /// waits in its write-ahead file too) without its search index, about half of it.
    fn estimate(self: &Rc<Self>, state: &AppState) {
        let Some(blobs) = state.mailbox().blobs() else {
            return;
        };
        let store = state.config().dirs.store_file();
        let mut wal = store.clone().into_os_string();
        wal.push("-wal");
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let bytes = gio::spawn_blocking(move || -> io::Result<u64> {
                let wal = std::fs::metadata(wal).map_or(0, |wal| wal.len());
                let store = std::fs::metadata(store)?.len();
                let blobs = blobs.disk_usage()?;
                Ok(blobs.bytes + blobs.files * ENTRY_BYTES + (store + wal) / 2)
            })
            .await;
            if let (Some(view), Ok(Ok(bytes))) = (weak.upgrade(), bytes) {
                let size = glib::format_size(bytes).to_string();
                view.size.set_label(&tr!("backup-size", size = size));
            }
        });
    }

    /// Shows the page that applies now.
    fn refresh(&self) {
        let progress = RUN.with_borrow(|run| {
            run.as_ref()
                .map(|run| (run.progress, run.cancel.is_cancelled()))
        });
        let outcome = OUTCOME.take();
        let name = match (&progress, &outcome) {
            (Some(_), _) => RUNNING,
            (None, Some(_)) => RESULT,
            (None, None) => FORM,
        };
        if let Some((progress, stopping)) = progress {
            self.show_progress(progress, stopping);
        } else if let Some(outcome) = &outcome {
            let title = outcome_title(outcome);
            self.heading.set_label(&title);
            self.outcome.set_label(&outcome.text);
            self.icon.set_icon_name(Some(if outcome.made {
                "object-select-symbolic"
            } else {
                "dialog-warning-symbolic"
            }));
            self.again.set_visible(!outcome.made);
            if outcome.made {
                self.first.set_text("");
                self.second.set_text("");
            }
            accessibility::announce(&self.stack, &format!("{title}. {}", outcome.text));
        }
        let changed = self.stack.visible_child_name().as_deref() != Some(name);
        self.stack.set_visible_child_name(name);
        self.choose.set_visible(name == FORM);
        self.dialog.set_title(&match name {
            RUNNING => tr!("backup-running"),
            _ => tr!("backup-title"),
        });
        self.close.set_label(&match name {
            FORM => tr!("dialog-cancel"),
            _ => tr!("backup-close"),
        });
        let focus: &gtk::Widget = match name {
            FORM => self.first.upcast_ref(),
            _ => self.close.upcast_ref(),
        };
        if changed || AdwDialogExt::focus(&self.dialog).is_none() {
            self.dialog.set_focus(Some(focus));
            focus.grab_focus();
        }
    }

    fn show_progress(&self, progress: Progress, stopping: bool) {
        self.stop.set_sensitive(!stopping);
        let (text, fraction) = progress_text(progress);
        self.bar.set_fraction(fraction);
        self.status.set_label(&if stopping {
            tr!("backup-stopping")
        } else {
            text
        });
    }

    /// Asks where the file goes, then starts.
    fn choose_place(self: &Rc<Self>) {
        if self.typed() != Typed::Ready || is_running() || self.choosing.replace(true) {
            return;
        }
        let view = self.clone();
        glib::spawn_future_local(async move {
            let chosen = view.ask_place().await;
            view.choosing.set(false);
            let (Some(file), Some(app), Some(state)) =
                (chosen, view.app.upgrade(), view.state.upgrade())
            else {
                return;
            };
            let Some(path) = file.path() else {
                view.hint.set_label(&tr!("backup-not-local"));
                accessibility::announce(&view.stack, &tr!("backup-not-local"));
                return;
            };
            if view.typed() == Typed::Ready {
                let passphrase = Passphrase::new(view.first.text().into());
                start(&app, &state, path, passphrase);
            }
        });
    }

    /// The place chosen; `None` when the chooser was cancelled.
    async fn ask_place(&self) -> Option<gio::File> {
        if let Some(answer) = CHOOSER.take() {
            return answer;
        }
        if gtk::gdk::Display::default()
            .is_some_and(|display| display.type_().name() == "GdkBroadwayDisplay")
        {
            tracing::warn!("a headless (Broadway) run opens no file chooser");
            return None;
        }
        let parent = self.dialog.root().and_downcast::<gtk::Window>();
        gtk::FileDialog::builder()
            .title(tr!("backup-chooser"))
            .initial_name(suggested_name())
            .modal(true)
            .build()
            .save_future(parent.as_ref())
            .await
            .ok()
    }
}

/// `sealwax-2026-12-15.tar.age`.
fn suggested_name() -> String {
    let today = glib::DateTime::now_local()
        .and_then(|now| now.format("-%Y-%m-%d"))
        .unwrap_or_default();
    format!("sealwax{today}.tar.age")
}

fn progress_text(progress: Progress) -> (String, f64) {
    match progress {
        Progress::Copying => (tr!("backup-copying"), 0.0),
        Progress::Writing { done, total } => {
            let fraction = done as f64 / total.max(1) as f64;
            let text = tr!(
                "backup-writing",
                percent = (fraction * 100.0) as u64,
                size = glib::format_size(total).to_string()
            );
            (text, fraction)
        }
        Progress::Finishing => (tr!("backup-finishing"), 1.0),
    }
}

fn start(app: &SealwaxApplication, state: &Rc<AppState>, target: PathBuf, passphrase: Passphrase) {
    let name = target
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let request = state.mailbox().blobs().map(|blobs| Request {
        dirs: state.config().dirs.clone(),
        blobs,
        target,
        passphrase,
    });
    let cancel = Cancel::default();
    let (end, ended) = async_channel::bounded::<()>(1);
    OUTCOME.take();
    RUN.set(Some(Run {
        cancel: cancel.clone(),
        progress: Progress::Copying,
        ended,
    }));
    if let Some(view) = view() {
        view.refresh();
    }
    // Closing the last window leaves Sealwax running until the backup is made.
    let hold = app.hold();
    let (app, state) = (app.clone(), state.clone());
    let wait = HOLD.with_borrow(Clone::clone);
    glib::spawn_future_local(async move {
        if let Some(wait) = wait {
            let _ = wait.recv().await;
        }
        let result = match request {
            Some(request) => run(request, cancel).await,
            None => Some(Err(ExportError::Store(
                sealwax_infrastructure::store::StoreError::Closed,
            ))),
        };
        RUN.take();
        drop(end);
        let outcome = match result {
            Some(Ok(exported)) => Some(made(&name, &exported)),
            Some(Err(ExportError::Cancelled)) => None,
            Some(Err(error)) => Some(Outcome {
                made: false,
                text: failure(&error, &name),
            }),
            None => Some(Outcome {
                made: false,
                text: tr!("backup-why-lost"),
            }),
        };
        if !state.is_quitting() {
            finished(&app, &state, outcome);
        }
        drop(hold);
    });
}

/// Runs the export, keeping [`RUN`]'s progress current; `None` when its thread died.
async fn run(request: Request, cancel: Cancel) -> Option<Result<Exported, ExportError>> {
    let export = match export::start(request, cancel) {
        Ok(export) => export,
        Err(error) => return Some(Err(ExportError::Target(error))),
    };
    while let Ok(progress) = export.progress.recv().await {
        let stopping = RUN.with_borrow_mut(|run| {
            let run = run.as_mut()?;
            run.progress = progress;
            Some(run.cancel.is_cancelled())
        });
        if let (Some(view), Some(stopping)) = (view(), stopping) {
            view.show_progress(progress, stopping);
        }
    }
    export.done.recv().await.ok()
}

/// Shows the outcome in the open dialog, else keeps it and says so. `None` is a backup the user
/// stopped, which needs no word.
fn finished(app: &SealwaxApplication, state: &Rc<AppState>, outcome: Option<Outcome>) {
    OUTCOME.set(outcome.clone());
    if let Some(view) = view() {
        view.refresh();
        return;
    }
    let Some(outcome) = outcome else {
        return;
    };
    let title = outcome_title(&outcome);
    let action = ActionId::ExportBackup.detailed_name();
    if state.window().is_some() {
        let toast = adw::Toast::builder()
            .title(title)
            .use_markup(false)
            .button_label(tr!("backup-show"))
            .action_name(action)
            .timeout(if outcome.made { 8 } else { 0 })
            .build();
        state.show_toast(&toast, false);
    } else {
        let notification = gio::Notification::new(&title);
        notification.set_body(Some(&outcome.text));
        notification.set_icon(&gio::ThemedIcon::new(ICON_NAME));
        // Without background mode Sealwax quits now, so a click starts it and only shows the
        // window: the result is in the notification, and would be gone.
        notification.set_default_action(&if state.is_background() {
            action
        } else {
            format!("app.{}", crate::background::SHOW_WINDOW_ACTION)
        });
        app.send_notification(Some(NOTIFICATION_ID), &notification);
        NOTIFIED.set(Some((title, outcome.text)));
    }
}

fn outcome_title(outcome: &Outcome) -> String {
    if outcome.made {
        tr!("backup-done")
    } else {
        tr!("backup-failed")
    }
}

fn made(name: &str, exported: &Exported) -> Outcome {
    let mut text = vec![tr!(
        "backup-done-body",
        name = name,
        size = glib::format_size(exported.bytes).to_string(),
        messages = tr!(
            "backup-messages",
            count = exported.messages,
            formatted = thousands(exported.messages)
        )
    )];
    let missing = exported.missing + exported.damaged;
    if missing > 0 {
        text.push(tr!("backup-missing", count = missing));
    }
    if exported.skipped_signatures > 0 {
        text.push(tr!("backup-skipped", count = exported.skipped_signatures));
    }
    text.push(tr!("backup-ready"));
    Outcome {
        made: true,
        text: text.join("\n\n"),
    }
}

fn failure(error: &ExportError, name: &str) -> String {
    let size = |needed: &u64| glib::format_size(*needed).to_string();
    match error {
        ExportError::Busy => tr!("backup-why-busy"),
        ExportError::NoSpace {
            place: Place::Target,
            needed,
        } => tr!("backup-why-no-space", size = size(needed)),
        ExportError::NoSpace {
            place: Place::Data,
            needed,
        } => tr!("backup-why-no-space-here", size = size(needed)),
        ExportError::TooLargeForDisk => tr!("backup-why-too-large"),
        ExportError::Settings { file, .. } => {
            tr!("backup-why-settings", file = file.to_string())
        }
        ExportError::Folder { name, .. } => tr!("backup-why-folder", folder = *name),
        ExportError::Accounts(errors) => {
            let mistake = errors.first().map(ToString::to_string).unwrap_or_default();
            tr!(
                "backup-why-accounts",
                mistake = notify::clean(&mistake, 200)
            )
        }
        ExportError::Store(_) => tr!("backup-why-store"),
        ExportError::InTheWay => tr!("backup-why-in-the-way", name = name),
        ExportError::Target(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            tr!("backup-why-not-allowed")
        }
        ExportError::Cancelled | ExportError::Target(_) => tr!("backup-why-target"),
    }
}

/// The self-tests' view of the module.
#[cfg(feature = "test-hooks")]
pub(crate) mod hooks {
    use super::*;

    /// The next file chooser answers `place`, or is cancelled.
    pub(crate) fn answer_chooser(place: Option<gio::File>) {
        CHOOSER.set(Some(place));
    }

    /// Exports wait until the returned sender is dropped.
    pub(crate) fn hold() -> async_channel::Sender<()> {
        let (sender, receiver) = async_channel::bounded(1);
        HOLD.set(Some(receiver));
        sender
    }

    /// `form`, `running` or `result` while the dialog is open.
    pub(crate) fn page() -> Option<String> {
        view().and_then(|view| view.stack.visible_child_name().map(Into::into))
    }

    pub(crate) fn running() -> bool {
        is_running()
    }

    /// The last notification's title and text.
    pub(crate) fn notified() -> Option<(String, String)> {
        NOTIFIED.with_borrow(Clone::clone)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sealwax_domain::config::FileError;

    #[test]
    fn a_passphrase_is_long_and_typed_twice() {
        assert_eq!(typed("", ""), Typed::Nothing);
        assert_eq!(typed("", "x"), Typed::Nothing);
        assert_eq!(typed("blåbærsyltet", ""), Typed::Differs);
        assert_eq!(typed("blåbærsylte", "blåbærsylte"), Typed::Short(1));
        assert_eq!(typed("blåbærsyltet", "blåbærsyltet "), Typed::Differs);
        assert_eq!(typed("blåbærsyltet", "blåbærsyltet"), Typed::Ready);
    }

    #[test]
    fn the_suggested_name_has_the_day() {
        let name = suggested_name();
        let day = name
            .strip_prefix("sealwax-")
            .and_then(|rest| rest.strip_suffix(".tar.age"))
            .unwrap();
        assert_eq!(day.len(), 10, "{name}");
    }

    #[test]
    fn the_outcome_says_what_is_missing_and_why_it_failed() {
        let whole = made(
            "mail.tar.age",
            &Exported {
                bytes: 2_500_000,
                messages: 1_234,
                blobs: 1_234,
                ..Exported::default()
            },
        );
        assert!(whole.made);
        assert!(whole.text.contains("1,234 messages"), "{}", whole.text);
        assert!(!whole.text.contains("missing"), "{}", whole.text);
        let part = made(
            "mail.tar.age",
            &Exported {
                missing: 1,
                damaged: 2,
                skipped_signatures: 1,
                ..Exported::default()
            },
        );
        assert!(part.text.contains("The content of 3"), "{}", part.text);
        assert!(part.text.contains("1 file in the signatures folder"));

        let why = |error| failure(&error, "mail.tar.age");
        let denied = io::Error::from(io::ErrorKind::PermissionDenied);
        assert!(why(ExportError::Target(denied)).contains("isn't allowed"));
        assert!(why(ExportError::InTheWay).contains("“mail.tar.age.part”"));
        assert!(why(ExportError::TooLargeForDisk).contains("FAT32"));
        let error = io::Error::from(io::ErrorKind::NotFound);
        assert!(
            why(ExportError::Folder {
                name: "rules",
                error
            })
            .contains("“rules”")
        );
        let mistake = FileError::at("[[account]]\nkye = 1\n", 12, "unknown key\nkye");
        let text = why(ExportError::Accounts(vec![mistake]));
        assert!(
            text.contains("(line 2, column 1: unknown key kye)"),
            "{text}"
        );
        assert!(text.ends_with("Fix accounts.toml and try again."), "{text}");
    }
}
