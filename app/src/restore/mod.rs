//! Restore from a Backup… (ADR-036): the dialog that asks for the file and its passphrase, shows
//! how reading it gets on and then what is in it, and on the user's word makes the next start
//! put it in place ([`start`]). The setup assistant and the command palette offer it while
//! there is no account. The backup is read on a thread of its own
//! (`infrastructure::backup::restore`) into a private folder; closing the dialog at any point
//! before Restore removes that folder and changes nothing. Neither the passphrase, a path nor
//! anything in the backup is logged.

mod review;
pub(crate) mod start;
mod text;

use crate::accessibility;
use crate::application::{AppState, SealwaxApplication};
use crate::backup::{name_row_buttons, page, paragraph};
use crate::mailbox;
use crate::test_hooks;
use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::{gio, glib};
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_infrastructure::backup::ReadError;
use sealwax_infrastructure::backup::place::NotReady;
use sealwax_infrastructure::backup::restore::{
    self, Prepared, Progress, Request, Restore, RestoreError,
};
use sealwax_infrastructure::backup::seal::Passphrase;
use sealwax_infrastructure::cancel::Cancel;
use sealwax_infrastructure::xdg::SealwaxDirs;
use sealwax_ui_model::actions::ActionId;
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

/// The dialog's widget name, for the self-tests.
pub(crate) const DIALOG: &str = "restore";
/// The review's height, where the window has room: what is in the backup is there to be read. The
/// other pages are as high as they need.
const REVIEW_HEIGHT: i32 = 680;
/// How long Quit waits for a cancelled reading. What it would leave then, the next start removes.
const QUIT_WAIT: Duration = Duration::from_secs(3);
/// How long a reading waits for the one before it, whose files may still be being removed (some
/// seconds with 100,000 messages).
const BUSY_WAIT: Duration = Duration::from_secs(15);

/// What the dialog shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    /// The file and its passphrase.
    Form,
    Reading,
    Review,
    /// Getting ready for the restart.
    Placing,
    /// Why it can't be restored.
    Result,
}

impl Page {
    const ALL: [Self; 4] = [Self::Form, Self::Reading, Self::Review, Self::Result];

    /// Its child of the stack: getting ready looks like reading.
    const fn name(self) -> &'static str {
        match self {
            Self::Form => "form",
            Self::Reading | Self::Placing => "reading",
            Self::Review => "review",
            Self::Result => "result",
        }
    }
}

/// The reading under way.
struct Run {
    cancel: Cancel,
    /// Closes when it has ended and its files are gone, or are the dialog's.
    ended: async_channel::Receiver<()>,
}

thread_local! {
    static RUN: RefCell<Option<Run>> = const { RefCell::new(None) };
    /// The dialog, while it is open: its widgets' handlers hold it weakly.
    static VIEW: RefCell<Option<Rc<View>>> = const { RefCell::new(None) };
    /// The self-test's file chooser: the file it answers, or `None` for Cancel.
    static CHOOSER: RefCell<Option<Option<gio::File>>> = const { RefCell::new(None) };
    /// The self-test's hold: a reading waits until the sender is dropped.
    static HOLD: RefCell<Option<async_channel::Receiver<()>>> = const { RefCell::new(None) };
}

/// Installs Restore from a Backup…, offered while there is no account, and says so when this
/// start has put a restored profile in place. Once at startup.
pub(crate) fn install(app: &SealwaxApplication, state: &Rc<AppState>) {
    if start::take_restored() {
        let weak = Rc::downgrade(state);
        state.run_after_first_frame(move || {
            if let Some(state) = weak.upgrade() {
                let toast = adw::Toast::builder()
                    .title(tr!("restore-done"))
                    .use_markup(false)
                    .timeout(8)
                    .build();
                state.show_toast(&toast, false);
            }
        });
    }
    let Some(actions) = state.app_actions() else {
        return;
    };
    let (weak_app, weak) = (app.downgrade(), Rc::downgrade(state));
    actions.connect(ActionId::RestoreBackup, move || {
        if let (Some(app), Some(state)) = (weak_app.upgrade(), weak.upgrade()) {
            present(&app, &state);
        }
    });
    let follow = |state: &AppState| {
        if let Some(actions) = state.app_actions() {
            actions.set_applies(ActionId::RestoreBackup, is_offered(state));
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

/// Whether there is no account: once the store has been read, which names them.
fn is_offered(state: &AppState) -> bool {
    state.mailbox().is_ready() && state.mailbox().accounts().is_empty()
}

/// For Quit: lets go of what was read and cancels the reading under way. What it returns
/// resolves once that has ended and its files are gone, or after [`QUIT_WAIT`]; `None` when none
/// runs.
pub(crate) fn stop() -> Option<impl Future<Output = ()> + use<>> {
    let ended = cancel();
    drop(VIEW.take());
    let ended = ended?;
    Some(async move {
        let wait = async move { ended.recv().await.is_ok() };
        if mailbox::with_timeout(wait, QUIT_WAIT).await.is_none() {
            tracing::info!("quitting before a cancelled restore's files are gone");
        }
    })
}

/// Cancels the reading under way; the channel closes when it has ended.
fn cancel() -> Option<async_channel::Receiver<()>> {
    // Gone already when the dialog is dropped as the thread ends.
    RUN.try_with(|run| {
        let run = run.borrow();
        let run = run.as_ref()?;
        run.cancel.cancel();
        Some(run.ended.clone())
    })
    .ok()
    .flatten()
}

fn view() -> Option<Rc<View>> {
    VIEW.with_borrow(Clone::clone)
}

fn present(app: &SealwaxApplication, state: &Rc<AppState>) {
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
    // Closed, or gone with its window: what was read goes with it.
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
    view.show(Page::Form);
    view.dialog.present(Some(window.window()));
}

/// Removes what was read, away from the window: many messages take some seconds.
fn discard(prepared: Prepared) {
    drop(gio::spawn_blocking(move || drop(prepared)));
}

struct View {
    app: glib::WeakRef<SealwaxApplication>,
    state: Weak<AppState>,
    dialog: adw::Dialog,
    close: gtk::Button,
    open: gtk::Button,
    restore: gtk::Button,
    stack: gtk::Stack,
    file_row: adw::ActionRow,
    choose: gtk::Button,
    passphrase: adw::PasswordEntryRow,
    hint: gtk::Label,
    status: gtk::Label,
    bar: gtk::ProgressBar,
    reading_body: gtk::Label,
    stop: gtk::Button,
    review: gtk::Box,
    heading: gtk::Label,
    outcome: gtk::Label,
    again: gtk::Button,
    page: Cell<Page>,
    /// The file chooser is open.
    choosing: Cell<bool>,
    file: RefCell<Option<PathBuf>>,
    /// What was read, until it is restored or dropped.
    prepared: RefCell<Option<Prepared>>,
    /// The review's switch that keeps the backup's commands, when it has any.
    commands: RefCell<Option<adw::SwitchRow>>,
}

impl Drop for View {
    fn drop(&mut self) {
        cancel();
        self.passphrase.set_text("");
        if let Some(prepared) = self.prepared.take() {
            discard(prepared);
        }
    }
}

/// The form's rows and its hint.
fn form(
    file_row: &adw::ActionRow,
    passphrase: &adw::PasswordEntryRow,
    hint: &gtk::Label,
) -> gtk::Box {
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    list.update_property(&[gtk::accessible::Property::Label(&tr!("restore-file"))]);
    list.append(file_row);
    list.append(passphrase);
    name_row_buttons(passphrase.upcast_ref());
    // The text inside has the focus, not the row.
    if let Some(text) = passphrase.delegate() {
        text.upcast_ref::<gtk::Widget>()
            .update_relation(&[gtk::accessible::Relation::DescribedBy(&[hint.upcast_ref()])]);
    }
    page(&[
        paragraph(&tr!("restore-body"), "restore-body").upcast_ref(),
        list.upcast_ref(),
        hint.upcast_ref(),
    ])
}

fn pill(label: &str, name: &str) -> gtk::Button {
    let button = gtk::Button::builder()
        .label(label)
        .halign(gtk::Align::Center)
        .css_classes(["pill"])
        .build();
    button.set_widget_name(name);
    button
}

impl View {
    fn new(app: &SealwaxApplication, state: &Rc<AppState>) -> Rc<View> {
        let close = gtk::Button::with_label(&tr!("dialog-cancel"));
        close.set_widget_name("restore-close");
        let suggested = |label: String, name: &str| {
            let button = gtk::Button::builder()
                .label(label)
                .css_classes(["suggested-action"])
                .build();
            button.set_widget_name(name);
            button
        };
        let open = suggested(tr!("restore-open"), "restore-open");
        let restore = suggested(tr!("restore-restore"), "restore-restore");
        let header = adw::HeaderBar::builder()
            .show_start_title_buttons(false)
            .show_end_title_buttons(false)
            .build();
        header.pack_start(&close);
        header.pack_end(&open);
        header.pack_end(&restore);

        let file_row = adw::ActionRow::builder()
            .title(tr!("restore-file"))
            .subtitle(tr!("restore-no-file"))
            .use_markup(false)
            .build();
        file_row.set_widget_name("restore-file");
        let choose = gtk::Button::builder()
            .label(tr!("restore-choose"))
            .valign(gtk::Align::Center)
            .build();
        choose.set_widget_name("restore-choose");
        file_row.add_suffix(&choose);
        let passphrase = adw::PasswordEntryRow::builder()
            .title(tr!("backup-passphrase"))
            .build();
        passphrase.set_widget_name("restore-passphrase");
        let hint = paragraph("", "restore-hint");

        let status = paragraph("", "restore-status");
        let bar = gtk::ProgressBar::new();
        bar.set_widget_name("restore-bar");
        bar.update_property(&[gtk::accessible::Property::Label(&tr!("restore-progress"))]);
        let reading_body = paragraph(&tr!("restore-reading-body"), "restore-reading-body");
        reading_body.add_css_class("sw-secondary");
        let stop = pill(&tr!("restore-stop"), "restore-stop");
        let reading = page(&[
            status.upcast_ref(),
            bar.upcast_ref(),
            reading_body.upcast_ref(),
            stop.upcast_ref(),
        ]);

        let review = page(&[]);
        review.set_widget_name("restore-review");

        let icon = gtk::Image::builder()
            .icon_name("dialog-warning-symbolic")
            .pixel_size(48)
            .build();
        icon.add_css_class("sw-secondary");
        let heading = gtk::Label::builder()
            .label(tr!("restore-failed"))
            .accessible_role(gtk::AccessibleRole::Heading)
            .css_classes(["title-2"])
            .wrap(true)
            .justify(gtk::Justification::Center)
            .build();
        heading.set_widget_name("restore-heading");
        let outcome = paragraph("", "restore-outcome");
        let again = pill(&tr!("backup-again"), "restore-again");
        let result = page(&[
            icon.upcast_ref(),
            heading.upcast_ref(),
            outcome.upcast_ref(),
            again.upcast_ref(),
        ]);

        let stack = gtk::Stack::builder().vhomogeneous(false).build();
        let pages = [
            form(&file_row, &passphrase, &hint),
            reading,
            review.clone(),
            result,
        ];
        for (page, child) in Page::ALL.into_iter().zip(&pages) {
            stack.add_named(child, Some(page.name()));
        }
        // A page without a control can still be scrolled with the keyboard, so it has a name.
        let scrolled = gtk::ScrolledWindow::builder()
            .accessible_role(gtk::AccessibleRole::Region)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&stack)
            .build();
        scrolled.update_property(&[gtk::accessible::Property::Label(&tr!("restore-title"))]);
        let toolbar = adw::ToolbarView::new();
        toolbar.add_top_bar(&header);
        toolbar.set_content(Some(&scrolled));
        let dialog = adw::Dialog::builder()
            .title(tr!("restore-title"))
            .content_width(560)
            .child(&toolbar)
            .build();
        dialog.set_widget_name(DIALOG);

        let view = Rc::new(View {
            app: app.downgrade(),
            state: Rc::downgrade(state),
            dialog,
            close,
            open,
            restore,
            stack,
            file_row,
            choose,
            passphrase,
            hint,
            status,
            bar,
            reading_body,
            stop,
            review,
            heading,
            outcome,
            again,
            page: Cell::new(Page::Form),
            choosing: Cell::new(false),
            file: RefCell::new(None),
            prepared: RefCell::new(None),
            commands: RefCell::new(None),
        });
        view.connect();
        view.check();
        view
    }

    fn connect(self: &Rc<Self>) {
        let on_click = |button: &gtk::Button, action: fn(&Rc<View>)| {
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                if let Some(view) = weak.upgrade() {
                    action(&view);
                }
            });
        };
        on_click(&self.close, |view| {
            view.dialog.close();
        });
        on_click(&self.choose, View::choose_file);
        on_click(&self.open, View::read);
        on_click(&self.stop, View::stop_reading);
        on_click(&self.restore, View::restore);
        on_click(&self.again, |view| {
            let read = view.prepared.borrow().is_some();
            view.show(if read { Page::Review } else { Page::Form });
        });
        let weak = Rc::downgrade(self);
        self.passphrase.connect_changed(move |_| {
            if let Some(view) = weak.upgrade() {
                view.check();
            }
        });
        let weak = Rc::downgrade(self);
        self.passphrase.connect_entry_activated(move |_| {
            if let Some(view) = weak.upgrade() {
                view.read();
            }
        });
        // Escape while it reads.
        let weak = Rc::downgrade(self);
        self.dialog.connect_close_attempt(move |_| {
            if let Some(view) = weak.upgrade()
                && view.page.get() == Page::Reading
            {
                view.stop_reading();
            }
        });
    }

    fn is_ready(&self) -> bool {
        self.file.borrow().is_some() && !self.passphrase.text().is_empty()
    }

    /// The hint and the button follow what is chosen and typed.
    fn check(&self) {
        let hint = if self.file.borrow().is_none() {
            tr!("restore-hint-file")
        } else if self.passphrase.text().is_empty() {
            tr!("restore-hint-passphrase")
        } else {
            tr!("restore-hint-ready")
        };
        self.hint.set_label(&hint);
        self.hint.set_css_classes(&["sw-secondary"]);
        self.fit();
        self.open.set_sensitive(self.is_ready());
    }

    /// Says what is wrong in the hint's place, until something is chosen or typed.
    fn warn(&self, text: &str) {
        self.hint.set_label(text);
        self.hint.set_css_classes(&["error"]);
        self.fit();
        accessibility::announce(&self.stack, text);
    }

    /// Makes the dialog as high as its page needs: libadwaita measures it when this is set, not
    /// when the page changes.
    fn fit(&self) {
        self.dialog.set_content_height(match self.page.get() {
            Page::Review => REVIEW_HEIGHT,
            _ => -1,
        });
    }

    fn show(&self, page: Page) {
        self.page.set(page);
        self.stack.set_visible_child_name(page.name());
        self.open.set_visible(page == Page::Form);
        self.restore.set_visible(page == Page::Review);
        let busy = matches!(page, Page::Reading | Page::Placing);
        self.close.set_visible(!busy);
        self.dialog.set_can_close(!busy);
        for widget in [
            self.bar.upcast_ref::<gtk::Widget>(),
            self.reading_body.upcast_ref(),
            self.stop.upcast_ref(),
        ] {
            widget.set_visible(page == Page::Reading);
        }
        self.dialog.set_title(&match page {
            Page::Form | Page::Result => tr!("restore-title"),
            Page::Reading => tr!("restore-reading-title"),
            Page::Review => tr!("restore-review-title"),
            Page::Placing => tr!("restore-placing-title"),
        });
        self.close.set_label(&match page {
            Page::Result => tr!("backup-close"),
            _ => tr!("dialog-cancel"),
        });
        self.fit();
        let focus: Option<&gtk::Widget> = match page {
            Page::Form if self.file.borrow().is_none() => Some(self.choose.upcast_ref()),
            Page::Form => Some(self.passphrase.upcast_ref()),
            Page::Reading => Some(self.stop.upcast_ref()),
            // Not Restore: what is above it is to be read first.
            Page::Review | Page::Result => Some(self.close.upcast_ref()),
            Page::Placing => None,
        };
        if let Some(focus) = focus {
            self.dialog.set_focus(Some(focus));
            focus.grab_focus();
        }
    }

    fn show_progress(&self, progress: Progress) {
        let stopping =
            RUN.with_borrow(|run| run.as_ref().is_some_and(|run| run.cancel.is_cancelled()));
        let (text, fraction) = text::progress(progress);
        self.bar.set_fraction(fraction);
        if !stopping {
            self.status.set_label(&text);
        }
    }

    fn stop_reading(self: &Rc<Self>) {
        if cancel().is_some() {
            self.status.set_label(&tr!("backup-stopping"));
            self.stop.set_sensitive(false);
        }
    }

    fn choose_file(self: &Rc<Self>) {
        if self.choosing.replace(true) {
            return;
        }
        let view = self.clone();
        glib::spawn_future_local(async move {
            let chosen = view.ask_file().await;
            view.choosing.set(false);
            let Some(file) = chosen else {
                return;
            };
            let Some(path) = file.path() else {
                view.warn(&tr!("restore-not-local"));
                return;
            };
            let name = path
                .file_name()
                .map(|name| text::clean(&name.to_string_lossy()));
            view.file_row.set_subtitle(&name.unwrap_or_default());
            view.file.replace(Some(path));
            view.check();
            view.passphrase.grab_focus();
        });
    }

    /// The file chosen; `None` when the chooser was cancelled.
    async fn ask_file(&self) -> Option<gio::File> {
        if let Some(answer) = CHOOSER.take() {
            return answer;
        }
        if gtk::gdk::Display::default()
            .is_some_and(|display| display.type_().name() == "GdkBroadwayDisplay")
        {
            tracing::warn!("a headless (Broadway) run opens no file chooser");
            return None;
        }
        let filter = |name: String, pattern: &str| {
            let filter = gtk::FileFilter::new();
            filter.set_name(Some(&name));
            filter.add_pattern(pattern);
            filter
        };
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&filter(tr!("restore-filter"), "*.age"));
        filters.append(&filter(tr!("restore-filter-all"), "*"));
        let parent = self.dialog.root().and_downcast::<gtk::Window>();
        gtk::FileDialog::builder()
            .title(tr!("restore-chooser"))
            .filters(&filters)
            .modal(true)
            .build()
            .open_future(parent.as_ref())
            .await
            .ok()
    }

    /// Reads the file chosen.
    fn read(self: &Rc<Self>) {
        let (Some(app), Some(state)) = (self.app.upgrade(), self.state.upgrade()) else {
            return;
        };
        let running = RUN.with_borrow(Option::is_some);
        let file = self.file.borrow().clone();
        let (true, false, Some(source)) = (self.is_ready(), running, file) else {
            return;
        };
        let passphrase = Passphrase::new(self.passphrase.text().into());
        let cancel = Cancel::default();
        let (end, ended) = async_channel::bounded::<()>(1);
        RUN.set(Some(Run {
            cancel: cancel.clone(),
            ended,
        }));
        self.status.set_label(&tr!("restore-opening"));
        self.bar.set_fraction(0.0);
        self.stop.set_sensitive(true);
        self.show(Page::Reading);
        // Closing the window cancels it; Sealwax stays until its files are gone.
        let hold = app.hold();
        let wait = HOLD.with_borrow(Clone::clone);
        let dirs = state.config().dirs.clone();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            if let Some(wait) = wait {
                let _ = wait.recv().await;
            }
            let result = read(&dirs, source, passphrase, &cancel, &weak).await;
            RUN.take();
            drop(end);
            match (weak.upgrade(), result) {
                (Some(view), result) => view.was_read(result),
                (None, Some(Ok(prepared))) => discard(prepared),
                (None, _) => {}
            }
            drop(hold);
        });
    }

    /// Shows what reading the backup came to; `None` when its thread died.
    fn was_read(&self, result: Option<Result<Prepared, RestoreError>>) {
        match result {
            Some(Ok(prepared)) => {
                self.passphrase.set_text("");
                self.commands
                    .replace(review::fill(&self.review, &prepared.review));
                self.prepared.replace(Some(prepared));
                self.show(Page::Review);
                accessibility::announce(&self.stack, &tr!("restore-review-title"));
            }
            Some(Err(RestoreError::Cancelled)) => self.show(Page::Form),
            Some(Err(RestoreError::Backup(ReadError::WrongPassphrase))) => {
                self.show(Page::Form);
                self.passphrase.select_region(0, -1);
                self.warn(&tr!("restore-wrong-passphrase"));
            }
            Some(Err(error)) => self.failed(&text::failure(&error)),
            None => self.failed(&tr!("restore-why-lost")),
        }
    }

    fn failed(&self, why: &str) {
        self.outcome.set_label(why);
        self.show(Page::Result);
        let title = self.heading.label();
        accessibility::announce(&self.stack, &format!("{title}. {why}"));
    }

    /// Makes what was read ready for the next start, and starts Sealwax again.
    fn restore(self: &Rc<Self>) {
        let Some(mut prepared) = self.prepared.take() else {
            return;
        };
        let commands = self.commands.borrow().clone();
        let keep = commands.as_ref().is_some_and(|row| row.is_active());
        if let Some(row) = commands.filter(|_| keep) {
            // They are back in the file from here on, also when this has to be tried again.
            row.set_sensitive(false);
        }
        self.status.set_label(&tr!("restore-placing"));
        self.show(Page::Placing);
        accessibility::announce(&self.stack, &tr!("restore-placing"));
        let (app, state, weak) = (self.app.clone(), self.state.clone(), Rc::downgrade(self));
        glib::spawn_future_local(async move {
            let made = gio::spawn_blocking(move || {
                let kept = if keep {
                    prepared.keep_open_with()
                } else {
                    Ok(())
                };
                let ready = kept
                    .map_err(NotReady::Io)
                    .and_then(|()| prepared.make_ready());
                (prepared, ready)
            })
            .await;
            match (made, weak.upgrade()) {
                (Ok((prepared, Ok(ready))), _) => {
                    // Its folder is the next start's now, so dropping it removes nothing.
                    drop(prepared);
                    start::keep(ready);
                    // A self-test looks at what would happen next.
                    if let (false, Some(app), Some(state)) =
                        (test_hooks::recording(), app.upgrade(), state.upgrade())
                    {
                        state.quit(&app);
                    }
                }
                (Ok((prepared, Err(error))), Some(view)) => {
                    tracing::warn!(%error, "a restore couldn't be made ready");
                    if matches!(error, NotReady::NotEmpty) {
                        discard(prepared);
                    } else {
                        view.prepared.replace(Some(prepared));
                    }
                    view.failed(&text::not_ready(&error));
                }
                (Ok((prepared, Err(_))), None) => discard(prepared),
                (Err(_), Some(view)) => view.failed(&tr!("restore-why-lost")),
                (Err(_), None) => {}
            }
        });
    }
}

/// Reads the backup, keeping the dialog's progress current; `None` when its thread died. Waits a
/// little for what still has the data folder: the files of the reading before, or a start's
/// clearing up.
async fn read(
    dirs: &SealwaxDirs,
    source: PathBuf,
    passphrase: Passphrase,
    cancel: &Cancel,
    view: &Weak<View>,
) -> Option<Result<Prepared, RestoreError>> {
    let started = Instant::now();
    loop {
        let request = Request {
            dirs: dirs.clone(),
            source: source.clone(),
            passphrase: passphrase.clone(),
        };
        let result = match restore::start(request, cancel.clone()) {
            Ok(restore) => follow(restore, view).await,
            Err(error) => Some(Err(RestoreError::Backup(ReadError::Io(error)))),
        };
        if cancel.is_cancelled() {
            if let Some(Ok(prepared)) = result {
                // Cancelled as it ended: its files go before the next reading can begin.
                let _ = gio::spawn_blocking(move || drop(prepared)).await;
            }
            return Some(Err(RestoreError::Cancelled));
        }
        if !matches!(result, Some(Err(RestoreError::Busy))) || started.elapsed() >= BUSY_WAIT {
            return result;
        }
        glib::timeout_future(Duration::from_millis(200)).await;
    }
}

async fn follow(restore: Restore, view: &Weak<View>) -> Option<Result<Prepared, RestoreError>> {
    while let Ok(progress) = restore.progress.recv().await {
        if let Some(view) = view.upgrade() {
            view.show_progress(progress);
        }
    }
    restore.done.recv().await.ok()
}

/// Whether a restore is under way.
pub(crate) fn is_running() -> bool {
    RUN.with_borrow(Option::is_some)
}

/// The self-tests' view of the module.
#[cfg(feature = "test-hooks")]
pub(crate) mod hooks {
    use super::*;

    /// The next file chooser answers `file`, or is cancelled.
    pub(crate) fn answer_chooser(file: Option<gio::File>) {
        CHOOSER.set(Some(file));
    }

    /// Readings wait until the returned sender is dropped.
    pub(crate) fn hold() -> async_channel::Sender<()> {
        let (sender, receiver) = async_channel::bounded(1);
        HOLD.set(Some(receiver));
        sender
    }

    /// `form`, `reading`, `review`, `placing` or `result` while the dialog is open.
    pub(crate) fn page() -> Option<String> {
        view().map(|view| format!("{:?}", view.page.get()).to_lowercase())
    }

    pub(crate) fn running() -> bool {
        RUN.with_borrow(Option::is_some)
    }
}
