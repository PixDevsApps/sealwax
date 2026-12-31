//! The GApplication (ML-020): one instance per app-id. A second `sealwax mailto:…` hands its
//! command line to the running instance and exits; launchers activate it over D-Bus
//! (`DBusActivatable=true`: `Activate` and `Open`). The `command-line`, `open` and `activate`
//! handlers build the window synchronously: GApplication shuts down when one of them returns
//! with neither a window nor a hold (ADR-003 amendment, S6). Until the window is presented the
//! GTK thread does nothing but build it. SIGTERM, SIGHUP and SIGINT quit cleanly.

use crate::actions::{self, ActionSet};
use crate::background;
use crate::cli;
use crate::compose_actions;
use crate::composer::{self, ComposeRequest};
use crate::config;
use crate::default_handler;
use crate::desktop::{self, DesktopEvent, DesktopWatch};
use crate::engine::{self, EngineOptions};
use crate::engine_link::{EngineLink, Subscription};
use crate::latest_write::LatestWrite;
use crate::list::{MessageList, NoTargets, Quick, Selected};
use crate::mailbox::{self, Latch, Mailbox};
use crate::menu;
use crate::move_to;
use crate::notify;
use crate::oauth;
use crate::outbox;
use crate::palette;
use crate::pop3;
use crate::preferences::{self, Preferences, SettingsFile, Update};
use crate::reader::{self, MessageSource, Opened, Position, Reader};
use crate::search;
use crate::setup::{self, Again, edit::Editable, remove::Removable};
use crate::shortcuts;
use crate::status::{self, Waiting};
use crate::support;
use crate::theme::{self, ThemeController};
use crate::triage::{
    self, Controller, Directory, MARK_READ_ON_OPEN, Notice, OpsBackend, Origin, Target,
};
use crate::updates;
use crate::window::{self, Attention, BannerAction, Pane, Window};
use gtk4::{gio, glib};
use libadwaita as adw;
use libadwaita::prelude::*;
use libadwaita::subclass::prelude::*;
use sealwax_domain::account::AccountKey;
use sealwax_ui_model::actions::{ActionId, Scope};
use sealwax_domain::compose::ReplyKind;
use sealwax_ui_model::keymap::Keymap;
use sealwax_ui_model::layout::Layout;
#[cfg(feature = "test-hooks")]
use sealwax_domain::mailto::Mailto;
use sealwax_domain::mailto;
use sealwax_domain::model::{AccountId, Folder, FolderId, FolderRole, MessageId};
use sealwax_domain::senders::GroupBy;
use sealwax_domain::triage::Triage;
use sealwax_engine::api::{Command, Event};
use sealwax_engine::service::Engine;
use sealwax_infrastructure::store::{ViewFilter, ViewScope};
use sealwax_infrastructure::xdg::SealwaxDirs;
use std::cell::{Cell, OnceCell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// The installed icon (hicolor), the same for debug and release builds.
pub(crate) const ICON_NAME: &str = "io.github.pixdevsapps.Sealwax";

/// Test hook: overrides the application id, so a self-test and the instances it starts share
/// an id that no real Sealwax uses.
pub(crate) const APP_ID_ENV: &str = "SEALWAX_APP_ID";

/// The signals that end a session: uwsm stops app units with SIGTERM at logout and reboot, a
/// closing terminal sends SIGHUP, Ctrl+C SIGINT. Linux's numbers.
const QUIT_SIGNALS: [(i32, &str); 3] = [(15, "SIGTERM"), (1, "SIGHUP"), (2, "SIGINT")];

/// How long the first window waits for `config.toml` and `keys.toml`, so its first frame already
/// has the user's corners, fonts and keys. The first read takes a few milliseconds.
const SETTINGS_WAIT: Duration = Duration::from_millis(150);

/// How long the first window waits for the store's first rows (S6: at most 300 ms), so its
/// first frame never shows an empty list. The store opens in about 2 ms.
const FIRST_ROWS_WAIT: Duration = Duration::from_millis(300);

/// How long an engine started without a window waits for the settings files: the accounts it
/// syncs come from `accounts.toml` (ML-084).
const ENGINE_SETTINGS_WAIT: Duration = Duration::from_secs(5);

/// How long the pending-op count waits after an action, an Undo or a change event, so a burst
/// of them is one count.
const PENDING_COUNT_DELAY: Duration = Duration::from_millis(200);

/// How often the pending-op count is read again while ops wait.
const PENDING_RECHECK: Duration = Duration::from_secs(3);

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_id: String,
    pub dirs: SealwaxDirs,
    pub exit_after: Option<Duration>,
    /// No title bar and no window controls ([`window::tiling_desktop`]).
    pub tiling: bool,
    /// Starts the engine after the first frame; self-tests start it from their script.
    pub engine: Option<EngineOptions>,
    /// The build's Microsoft client ID ([`oauth::BUILD_MICROSOFT_CLIENT_ID`]), which
    /// `config.toml` overrides. Self-tests run without one, whatever the build had.
    pub microsoft_client_id: Option<String>,
}

impl AppConfig {
    pub fn from_env(exit_after: Option<Duration>) -> Self {
        Self {
            app_id: app_id_from_env(),
            dirs: SealwaxDirs::named(config::DIR_NAME),
            exit_after,
            tiling: window::tiling_desktop(),
            engine: Some(EngineOptions::from_env()),
            microsoft_client_id: oauth::BUILD_MICROSOFT_CLIENT_ID.map(str::to_owned),
        }
    }
}

pub(crate) fn app_id_from_env() -> String {
    std::env::var(APP_ID_ENV)
        .ok()
        .filter(|id| gio::Application::id_is_valid(id))
        .unwrap_or_else(|| config::APP_ID.to_owned())
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct SealwaxApplication {
        pub state: OnceCell<Rc<AppState>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SealwaxApplication {
        const NAME: &'static str = "SealwaxApplication";
        type Type = super::SealwaxApplication;
        type ParentType = adw::Application;
    }

    impl ObjectImpl for SealwaxApplication {}

    impl ApplicationImpl for SealwaxApplication {
        fn startup(&self) {
            let state = self.state();
            for hook in state.early_startup.take() {
                hook();
            }
            self.parent_startup();
            state.startup(&self.obj());
        }

        fn shutdown(&self) {
            crate::unread::clear(&self.state());
            self.state().stop_engine();
            self.state().mailbox.close();
            self.parent_shutdown();
        }

        fn command_line(&self, command_line: &gio::ApplicationCommandLine) -> glib::ExitCode {
            self.state().command_line(&self.obj(), command_line)
        }

        fn open(&self, files: &[gio::File], _hint: &str) {
            self.state().open(&self.obj(), files);
        }

        fn activate(&self) {
            let state = self.state();
            let window = state.window_or_new(&self.obj());
            state.present(&window);
        }
    }

    impl GtkApplicationImpl for SealwaxApplication {}
    impl AdwApplicationImpl for SealwaxApplication {}

    impl SealwaxApplication {
        fn state(&self) -> Rc<AppState> {
            self.state
                .get()
                .expect("the state is set when the application is built")
                .clone()
        }
    }
}

glib::wrapper! {
    pub struct SealwaxApplication(ObjectSubclass<imp::SealwaxApplication>)
        @extends adw::Application, gtk4::Application, gio::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl SealwaxApplication {
    pub fn new(config: AppConfig, started: Instant) -> Self {
        let flags =
            gio::ApplicationFlags::HANDLES_COMMAND_LINE | gio::ApplicationFlags::HANDLES_OPEN;
        let app: Self = glib::Object::builder()
            .property("application-id", config.app_id.as_str())
            .property("flags", flags)
            .build();
        let state = Rc::new(AppState {
            config,
            launched: started,
            started: Cell::new(Some(started)),
            window: RefCell::new(None),
            first_frame: Rc::new(Cell::new(None)),
            after_first_frame: Rc::default(),
            early_startup: RefCell::new(Vec::new()),
            on_first_window: RefCell::new(None),
            present_gate: RefCell::new(None),
            activations: Cell::new(0),
            background: RefCell::new(None),
            hidden: RefCell::new(None),
            unasked: RefCell::new(None),
            quitting: Cell::new(false),
            theme: OnceCell::new(),
            prefs: OnceCell::new(),
            app_actions: OnceCell::new(),
            win_actions: RefCell::new(None),
            mailbox: Mailbox::new(),
            first_rows: Latch::new(),
            list: RefCell::new(None),
            store_warned: Cell::new(false),
            reader: RefCell::new(None),
            reader_shows: Cell::new(None),
            reader_for_conversation: Cell::new(false),
            engine: EngineLink::new(),
            engine_service: RefCell::new(None),
            engine_events: RefCell::new(None),
            engine_pending: Cell::new(false),
            triage_listening: Cell::new(false),
            reader_listening: Cell::new(false),
            accounts_read: Cell::new(false),
            layout: RefCell::new(None),
            layout_writes: Rc::default(),
            keyring_missing: Cell::new(false),
            keyring_dismissed: Cell::new(false),
            network: Cell::new(true),
            desktop: RefCell::new(None),
            triage: RefCell::new(None),
            toast: RefCell::new(None),
            mark_read_on_open: Cell::new(MARK_READ_ON_OPEN),
            read_on_leave: RefCell::new((None, Vec::new())),
            read_when_shown: RefCell::new(Vec::new()),
            triage_started: Cell::new(None),
            pending_ops: Cell::new(0),
            pending_queued: Cell::new(false),
            pending_recheck: Cell::new(false),
        });
        let mailbox = state.mailbox.clone();
        let dirs = state.config.dirs.clone();
        state.connect_early_startup(move || mailbox.open(&dirs));
        if app.imp().state.set(state).is_err() {
            unreachable!("a new application has no state yet");
        }
        app
    }

    pub fn state(&self) -> Rc<AppState> {
        self.imp()
            .state
            .get()
            .expect("the state is set when the application is built")
            .clone()
    }
}

pub(crate) fn run(config: AppConfig, started: Instant) -> glib::ExitCode {
    SealwaxApplication::new(config, started).run()
}

type Hook = Box<dyn FnOnce()>;
type WindowHook = Box<dyn FnOnce(Window)>;
type PresentGate = Pin<Box<dyn Future<Output = ()>>>;

pub struct AppState {
    config: AppConfig,
    /// When the process started.
    launched: Instant,
    started: Cell<Option<Instant>>,
    window: RefCell<Option<Window>>,
    first_frame: Rc<Cell<Option<Instant>>>,
    /// Work that waits until the first frame is painted, so it never delays it.
    after_first_frame: Rc<RefCell<Vec<Hook>>>,
    early_startup: RefCell<Vec<Hook>>,
    on_first_window: RefCell<Option<WindowHook>>,
    present_gate: RefCell<Option<PresentGate>>,
    activations: Cell<u32>,
    background: RefCell<Option<gio::ApplicationHoldGuard>>,
    /// Started with `--background`: held until a main window shows, whatever `[background]`
    /// says (ML-084).
    hidden: RefCell<Option<gio::ApplicationHoldGuard>>,
    /// Started through its service file with `[background]` off: held until the request comes
    /// ([`Self::wait_to_be_asked`]).
    unasked: RefCell<Option<gio::ApplicationHoldGuard>>,
    quitting: Cell<bool>,
    theme: OnceCell<Rc<ThemeController>>,
    prefs: OnceCell<Rc<Preferences>>,
    app_actions: OnceCell<ActionSet>,
    win_actions: RefCell<Option<ActionSet>>,
    mailbox: Rc<Mailbox>,
    /// Opens when the list has the first rows of its first folder, or there is nothing to show.
    first_rows: Rc<Latch>,
    list: RefCell<Option<MessageList>>,
    store_warned: Cell<bool>,
    reader: RefCell<Option<Reader>>,
    /// The message the reader shows; `None` while the window shows "No message selected".
    reader_shows: Cell<Option<MessageId>>,
    /// The reader shows a conversation selected in Group by Conversation (issue #4), which
    /// goes when no conversation is selected any more.
    reader_for_conversation: Cell<bool>,
    /// The engine's commands and events (ADR-003); not connected until an engine is attached.
    engine: EngineLink,
    /// The engine this application started; the setup self-tests attach a fake one instead.
    engine_service: RefCell<Option<Engine>>,
    engine_events: RefCell<Option<Subscription>>,
    /// An engine started without a window waits for the store and the settings.
    engine_pending: Cell<bool>,
    /// The mail actions' and the reader's store listeners are connected (once per process).
    triage_listening: Cell<bool>,
    reader_listening: Cell<bool>,
    /// `accounts.toml` has been read without mistakes at least once.
    accounts_read: Cell<bool>,
    /// The window's remembered layout (`layout.toml`), once read.
    layout: RefCell<Option<Layout>>,
    /// `layout.toml`'s writes, one at a time, of the latest layout.
    layout_writes: Rc<RefCell<LatestWrite<Layout>>>,
    /// The engine keeps secrets in memory: no Secret Service answered (ML-048).
    keyring_missing: Cell<bool>,
    /// The no-keyring banner was dismissed for this session.
    keyring_dismissed: Cell<bool>,
    /// The desktop reports a network; true until it says otherwise.
    network: Cell<bool>,
    /// logind and the network monitor, watched once this application's engine starts.
    desktop: RefCell<Option<Rc<DesktopWatch>>>,
    /// The mail actions (ML-052 to ML-055), once there is a window.
    triage: RefCell<Option<Controller>>,
    /// The toast of the last action, which a new one replaces.
    toast: RefCell<Option<adw::Toast>>,
    /// Whether a message the reader shows is marked read ([`MARK_READ_ON_OPEN`]; the self-test
    /// turns it off and on).
    mark_read_on_open: Cell<bool>,
    /// Unread messages a conversation shown in the Unread view expanded, marked read once the
    /// selection leaves the message it was shown for.
    read_on_leave: RefCell<(Option<MessageId>, Vec<Target>)>,
    /// Unread messages the reader showed while it was hidden (one pane at a time), marked read
    /// when the reader is shown.
    read_when_shown: RefCell<Vec<Target>>,
    /// When the last mail command's handler ran, and the window's frame then (measurements).
    triage_started: Cell<Option<(Instant, i64)>>,
    /// The ops waiting for a server, for the offline banner.
    pending_ops: Cell<u32>,
    pending_queued: Cell<bool>,
    pending_recheck: Cell<bool>,
}

impl AppState {
    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    pub fn window(&self) -> Option<Window> {
        self.window.borrow().clone()
    }

    /// Runs `hook` first in `startup`, before GTK and libadwaita initialise (≈ 45 ms, S6): the
    /// place to start the store's reader thread (ADR-003), so the first page is ready before
    /// the window needs it.
    pub fn connect_early_startup(&self, hook: impl FnOnce() + 'static) {
        self.early_startup.borrow_mut().push(Box::new(hook));
    }

    /// Runs `hook` once the first window has been presented (the self-test starts there).
    #[cfg(feature = "test-hooks")]
    pub fn connect_first_window(&self, hook: impl FnOnce(Window) + 'static) {
        self.on_first_window.replace(Some(Box::new(hook)));
    }

    /// Keeps the first window hidden until `gate` resolves, such as the theme's first read
    /// (ADR-004: at most 500 ms) or the store's first page (S6: at most 300 ms); with several
    /// gates, until all of them have. The window is still built synchronously.
    pub fn hold_first_window(&self, gate: impl Future<Output = ()> + 'static) {
        let gate: PresentGate = match self.present_gate.take() {
            Some(earlier) => Box::pin(both(earlier, gate)),
            None => Box::pin(gate),
        };
        self.present_gate.replace(Some(gate));
    }

    /// The message store (ADR-005), opening from `startup` on.
    pub fn mailbox(&self) -> Rc<Mailbox> {
        self.mailbox.clone()
    }

    /// The window's message list, once there is a window.
    pub fn list(&self) -> Option<MessageList> {
        self.list.borrow().clone()
    }

    /// The reader (ML-027), once the first window exists.
    pub fn reader(&self) -> Option<Reader> {
        self.reader.borrow().clone()
    }

    /// The link to the engine; `EngineLink::attach` connects it.
    /// Where this Sealwax keeps its files.
    pub(crate) fn dirs(&self) -> &SealwaxDirs {
        &self.config.dirs
    }

    pub fn engine(&self) -> EngineLink {
        self.engine.clone()
    }

    /// The Microsoft client ID in use (ADR-008): `config.toml`'s, else the build's. Microsoft
    /// sign-in is offered only with one.
    pub fn microsoft_client_id(&self) -> Option<String> {
        let config = self
            .preferences()
            .map(|prefs| prefs.config())
            .unwrap_or_default();
        oauth::microsoft_client_id(&config, self.config.microsoft_client_id.as_deref())
    }

    /// For the setup assistant: whether a Microsoft client ID is in use, asked when it draws.
    fn microsoft_available(self: &Rc<Self>) -> setup::MicrosoftAvailable {
        let weak = Rc::downgrade(self);
        Rc::new(move || {
            weak.upgrade()
                .is_some_and(|state| state.microsoft_client_id().is_some())
        })
    }

    /// What the window's banner shows (ML-048), most important first: the keyring, then the
    /// accounts `accounts.toml` lists by the state the engine reported, then the network.
    pub fn waiting(&self) -> Vec<Waiting> {
        let listed = self
            .preferences()
            .map(|prefs| prefs.accounts())
            .unwrap_or_default();
        let known = self.mailbox.sidebar_accounts();
        let accounts: Vec<status::Account<'_>> = known
            .iter()
            .filter_map(|account| {
                let key = account.key.as_ref()?;
                Some(status::Account {
                    name: &account.name,
                    status: self.mailbox.status(account.id),
                    settings: listed.iter().find(|settings| &settings.key == key)?,
                })
            })
            .collect();
        let mut queue = status::queue(
            &accounts,
            self.keyring_missing.get() && !self.keyring_dismissed.get(),
            self.network.get(),
            self.pending_ops.get() + outbox::waiting_sends(),
            outbox::attention(&known),
        );
        crate::rules::add_waiting(self, &mut queue);
        queue
    }

    /// The accounts that must sign in again, in the sidebar's order: with Microsoft in the
    /// browser (ML-032) or with their password typed again (ML-048).
    #[cfg(feature = "test-hooks")]
    pub(crate) fn sign_in_needed(&self) -> Vec<Again> {
        self.waiting()
            .into_iter()
            .filter(|waiting| matches!(waiting.attention, Attention::SignIn { .. }))
            .filter_map(|waiting| self.again(waiting.account.as_ref()?))
            .collect()
    }

    /// The account `key` as the setup assistant and the certificate's details need it.
    fn again(&self, key: &AccountKey) -> Option<Again> {
        let settings = self
            .preferences()?
            .accounts()
            .into_iter()
            .find(|settings| &settings.key == key)?;
        let account = self
            .mailbox
            .accounts()
            .into_iter()
            .find(|account| account.key.as_ref() == Some(key))?;
        Some(Again {
            key: key.clone(),
            name: account.name,
            address: settings.address,
            incoming: settings.incoming,
            receive: settings.receive,
            smtp: settings.smtp,
        })
    }

    /// One banner shows the most important state and counts the others.
    pub(crate) fn update_banner(&self) {
        let Some(window) = self.window() else {
            return;
        };
        let queue: Vec<Attention> = self
            .waiting()
            .into_iter()
            .map(|waiting| waiting.attention)
            .collect();
        window.show_banner(&queue);
    }

    /// A banner button, for the state the banner shows.
    fn banner_action(self: &Rc<Self>, action: BannerAction) {
        let Some(window) = self.window() else {
            return;
        };
        let again = self
            .waiting()
            .into_iter()
            .next()
            .and_then(|first| self.again(first.account.as_ref()?));
        match (action, again) {
            (BannerAction::SignIn, Some(again)) => {
                setup::sign_in_again(&window, &self.engine, self.microsoft_available(), again);
            }
            (BannerAction::TypePassword, Some(again)) => {
                setup::type_password_again(
                    &window,
                    &self.engine,
                    self.microsoft_available(),
                    again,
                );
            }
            (BannerAction::Details, Some(again)) => {
                let weak = Rc::downgrade(self);
                status::certificate_details(&window, &again, move || {
                    if let Some(state) = weak.upgrade() {
                        state.retry();
                    }
                });
            }
            (BannerAction::Retry, _) => self.retry(),
            (BannerAction::CheckMail, _) => self.try_folders_again(),
            (BannerAction::Decide, _) => outbox::decide(self),
            (BannerAction::DecideCopy, _) => outbox::decide_copy(self),
            (BannerAction::OpenRules, _) => crate::rules::open_shown(self),
            (BannerAction::Dismiss, _) => {
                self.keyring_dismissed.set(true);
                self.update_banner();
            }
            (BannerAction::SignIn | BannerAction::TypePassword | BannerAction::Details, None) => {
                tracing::warn!("a banner button for an account accounts.toml doesn't list");
            }
        }
    }

    /// A folder (not All Inboxes) is shown: the engine syncs a server's folder now and keeps it
    /// current while shown (ML-042); a POP3 account's local folder has nothing to sync and
    /// nothing older to load (M8).
    fn folder_opened(&self, folder: FolderId) {
        if pop3::is_local_folder(self, folder) {
            if let Some(list) = self.list() {
                list.older_loaded(folder, 0, true);
            }
        } else {
            let _ = self.engine.send(Command::FolderOpened { folder });
        }
    }

    /// The list reached the end of a folder's first-sync window (ML-043): the engine loads
    /// older mail. A local folder (M8) has none, so the list stops asking at once.
    fn older_wanted(&self, folder: FolderId) {
        let local = pop3::is_local_folder(self, folder);
        if (local || self.engine.send(Command::LoadOlder { folder }).is_err())
            && let Some(list) = self.list()
        {
            list.older_loaded(folder, 0, local);
        }
    }

    /// Retry: reconnect now, and say so.
    fn retry(&self) {
        self.reconnect("retry");
        if let Some(window) = self.window() {
            window.add_toast(crate::window::plain_toast(&tr!("app-reconnecting")));
        }
    }

    /// The banner's Try Again for folders that keep failing: what Refresh does, and a word, as
    /// the banner stays while they fail.
    fn try_folders_again(&self) {
        self.check_mail();
        if let Some(window) = self.window() {
            window.add_toast(crate::window::plain_toast(&tr!("app-trying-again")));
        }
    }

    /// Refresh (M8): every account checks for new mail now and keeps its connections; an IMAP
    /// account runs an account pass, a POP3 account a pass.
    fn check_mail(&self) {
        match self.engine.send(Command::CheckMail) {
            Ok(()) => tracing::info!("checking for new mail"),
            Err(_) => tracing::debug!("no engine to check mail"),
        }
    }

    /// Drops every connection and makes it again (ADR-003 amendment, S6), without waiting for
    /// a socket to fail.
    fn reconnect(&self, why: &'static str) {
        match self.engine.send(Command::Reconnect) {
            Ok(()) => tracing::info!(why, "reconnecting"),
            Err(_) => tracing::debug!(why, "no engine to reconnect"),
        }
    }

    /// The machine resumed, or the desktop's network came or went (ML-048): reconnect when
    /// it is back, and show whether it is.
    pub fn desktop_event(&self, event: DesktopEvent) {
        match event {
            DesktopEvent::Resumed => self.reconnect("resumed"),
            DesktopEvent::Network(available) => {
                let was = self.network.replace(available);
                if available && !was {
                    self.reconnect("network back");
                }
                if available != was {
                    tracing::info!(available, "the desktop's network changed");
                    self.update_banner();
                }
            }
        }
    }

    /// logind's resume and the network monitor, for the engine this application started.
    fn watch_desktop(self: &Rc<Self>) {
        if self.desktop.borrow().is_some() {
            return;
        }
        let weak = Rc::downgrade(self);
        let watch = desktop::watch(move |event| {
            if let Some(state) = weak.upgrade() {
                state.desktop_event(event);
            }
        });
        self.desktop.replace(Some(watch));
    }

    /// When the first window's first frame was painted.
    pub fn first_frame(&self) -> Option<Instant> {
        self.first_frame.get()
    }

    /// The `mailto:` links handed to the composer so far, oldest first (`composer::requests`).
    #[cfg(feature = "test-hooks")]
    pub fn compose_requests(&self) -> Vec<Mailto> {
        composer::requests()
            .into_iter()
            .filter_map(|request| match request {
                ComposeRequest::Mailto(mailto) => Some(mailto),
                _ => None,
            })
            .collect()
    }

    /// Whether nothing has asked Sealwax for anything yet: a start through its service file,
    /// whose request comes as a message of its own.
    pub(crate) fn is_unasked(&self) -> bool {
        self.activations.get() == 0 && !self.is_hidden_start()
    }

    /// Keeps Sealwax running until it is asked for a window or to run without one, for as long
    /// as `wait` at the most; then it quits.
    pub(crate) fn wait_to_be_asked(self: &Rc<Self>, app: &SealwaxApplication, wait: Duration) {
        self.unasked.replace(Some(app.hold()));
        let (app, weak) = (app.downgrade(), Rc::downgrade(self));
        glib::timeout_add_local_once(wait, move || {
            if let (Some(app), Some(state)) = (app.upgrade(), weak.upgrade())
                && state.unasked.take().is_some()
                && app.windows().is_empty()
            {
                tracing::info!("nothing asked for a window; quitting");
                state.quit(&app);
            }
        });
    }

    /// How many launches and activations showed the window.
    #[cfg(feature = "test-hooks")]
    pub fn activations(&self) -> u32 {
        self.activations.get()
    }

    /// Background mode (D6) is an application hold: with it, closing the window leaves the
    /// process running, and the next activation builds a new window (ADR-003 amendment).
    pub fn set_background(&self, app: &SealwaxApplication, on: bool) {
        if on {
            if self.background.borrow().is_none() {
                self.background.replace(Some(app.hold()));
            }
            self.unasked.take();
        } else {
            self.background.take();
        }
    }

    pub fn is_background(&self) -> bool {
        self.background.borrow().is_some()
    }

    /// Whether Quit is under way: windows closing then are not closing into background mode.
    pub fn is_quitting(&self) -> bool {
        self.quitting.get()
    }

    /// Whether `--background` holds Sealwax until a main window shows.
    pub fn is_hidden_start(&self) -> bool {
        self.hidden.borrow().is_some()
    }

    /// Shows the main window, built anew when it was closed (background mode): what an
    /// activation and a click on the background notice do.
    pub fn show_main_window(self: &Rc<Self>, app: &SealwaxApplication) {
        let window = self.window_or_new(app);
        self.present(&window);
    }

    /// The theme follower (ADR-004), from `startup` on.
    pub fn theme(&self) -> Option<Rc<ThemeController>> {
        self.theme.get().cloned()
    }

    /// `config.toml` and `keys.toml` (ADR-009), from `startup` on.
    pub fn preferences(&self) -> Option<Rc<Preferences>> {
        self.prefs.get().cloned()
    }

    /// The application's commands (`app.*`), from `startup` on: M7's modules connect theirs.
    pub fn app_actions(&self) -> Option<&ActionSet> {
        self.app_actions.get()
    }

    /// Whether the window's command `id` applies now.
    pub(crate) fn set_window_applies(&self, id: ActionId, applies: bool) {
        if let Some(actions) = self.win_actions.borrow().as_ref() {
            actions.set_applies(id, applies);
        }
    }

    /// Whether the window's command `id` is offered at all, such as an Open With command
    /// without its `config.toml` entry.
    pub(crate) fn set_window_available(&self, id: ActionId, available: bool) {
        if let Some(actions) = self.win_actions.borrow().as_ref() {
            actions.set_available(id, available);
        }
    }

    /// The saved searches (1.5.0), as `layout.toml` keeps them.
    pub(crate) fn saved_searches(&self) -> Vec<sealwax_ui_model::layout::SavedSearch> {
        self.layout
            .borrow()
            .as_ref()
            .map(|layout| layout.searches.clone())
            .unwrap_or_default()
    }

    /// Changes the saved searches through the layout, which is written off the GTK thread; the
    /// sidebar shows them again.
    pub(crate) fn change_searches(&self, change: impl FnOnce(&mut Layout)) {
        self.change_layout(change);
        crate::saved_searches::show(self);
    }

    /// Whether a command is built and usable now, in either action group, or, for the
    /// composer's commands, in every composer window.
    pub fn is_available(&self, id: ActionId) -> bool {
        self.app_actions
            .get()
            .is_some_and(|set| set.is_available(id))
            || self
                .win_actions
                .borrow()
                .as_ref()
                .is_some_and(|set| set.is_available(id))
            || (id.scope() == Scope::Composer && crate::composer::card::runs(id))
    }

    /// Quit as the user chooses it: everything written is saved first, and Sealwax stays when
    /// something can't be and the user would rather keep it.
    pub(crate) fn ask_to_quit(self: &Rc<Self>, app: &SealwaxApplication) {
        let Some(window) = self.window().filter(|_| composer::is_writing()) else {
            self.quit(app);
            return;
        };
        let (app, state) = (app.clone(), self.clone());
        glib::spawn_future_local(async move {
            if composer::ready_to_leave(window.window(), composer::Leave::Quit).await {
                state.quit(&app);
            }
        });
    }

    /// Quits the application: the one path for signals, the exit timer and the Quit action.
    /// Open composer windows save their drafts first (`composer::save_all`), and a backup under
    /// way stops; the Quit action has asked about both (`backup::ask_before_quit`,
    /// [`AppState::ask_to_quit`]). So does reading one, which is easily done again.
    pub fn quit(&self, app: &SealwaxApplication) {
        if self.quitting.replace(true) {
            return;
        }
        self.background.take();
        self.hidden.take();
        self.unasked.take();
        let app = app.clone();
        let finish = move || {
            for window in app.windows() {
                window.destroy();
            }
            app.quit();
        };
        let backup = crate::backup::stop();
        let restore = crate::restore::stop();
        if backup.is_some() || restore.is_some() || composer::is_writing() {
            glib::spawn_future_local(async move {
                composer::save_all().await;
                if let Some(backup) = backup {
                    backup.await;
                }
                if let Some(restore) = restore {
                    restore.await;
                }
                finish();
            });
        } else {
            finish();
        }
    }

    fn startup(self: &Rc<Self>, app: &SealwaxApplication) {
        crate::icon_cache::install();
        gtk4::Window::set_default_icon_name(ICON_NAME);
        self.start_settings(app);
        // Composer windows draft into the store; the ones open when Sealwax last stopped
        // reopen once the first frame is painted.
        composer::use_store(app);
        let reopen = app.downgrade();
        self.run_after_first_frame(move || {
            if let Some(app) = reopen.upgrade() {
                composer::reopen_drafts(&app);
            }
        });
        let weak = Rc::downgrade(self);
        self.mailbox.connect_folders_changed(move || {
            let Some(state) = weak.upgrade() else {
                return;
            };
            state.update_account_commands();
            if let (Some(window), Some(list)) = (state.window(), state.list()) {
                state.fill_sidebar(&window, &list);
            }
            state.refresh_commands();
            state.update_banner();
        });
        crate::unread::install(self);
        // The sidebar's account states and the banner follow whatever engine the link has: the
        // one started below, or a self-test's scripted one.
        let weak = Rc::downgrade(self);
        let subscription = self.engine.subscribe(move |event| {
            let Some(state) = weak.upgrade() else {
                return;
            };
            if let Some((account, status)) = engine::account_status(event) {
                state.mailbox.set_status(account, status);
            }
            if let Event::KeyringUnavailable = event {
                tracing::info!("secrets stay in memory: no keyring answered");
                state.keyring_missing.set(true);
                state.update_banner();
            }
            if let Event::OlderLoaded {
                folder,
                fetched,
                complete,
            } = event
                && let Some(list) = state.list()
            {
                list.older_loaded(*folder, *fetched, *complete);
            }
            if let Event::OpsRefused {
                account,
                change,
                messages,
            } = event
                && let Some(triage) = state.triage()
            {
                tracing::info!(account = account.0, messages, "the server refused changes");
                let notice = triage.refused(*account, *change, *messages);
                state.show_notice(&notice, false);
            }
        });
        self.engine_events.replace(Some(subscription));
        outbox::install(self);
        notify::install(self);
        search::install(self);
        updates::install(self);
        crate::rules::install(self);
        crate::older::install(self);
        background::install(app, self);
        crate::backup::install(app, self);
        crate::restore::install(app, self);
        if let Some(options) = self.config.engine.clone() {
            let ready = self.mailbox.wait_ready();
            let weak = Rc::downgrade(self);
            glib::spawn_future_local(async move {
                ready.await;
                if let Some(state) = weak.upgrade() {
                    let started = Rc::downgrade(&state);
                    state.run_after_first_frame(move || {
                        if let Some(state) = started.upgrade() {
                            state.start_engine(&options);
                            state.watch_desktop();
                        }
                    });
                }
            });
        }
        let ready = self.mailbox.wait_ready();
        let first_rows = self.first_rows.wait();
        self.hold_first_window(async move {
            let rows = async move {
                ready.await;
                first_rows.await;
            };
            if mailbox::with_timeout(rows, FIRST_ROWS_WAIT).await.is_none() {
                tracing::debug!("the first window stopped waiting for the list's first rows");
            }
        });
        // A closed window leaves the application here; GTK emits `destroy` only once nothing
        // holds the window, and this state does.
        app.connect_window_removed(glib::clone!(
            #[weak(rename_to = state)]
            self,
            move |_, removed| {
                let ours =
                    state.window.borrow().as_ref().is_some_and(|window| {
                        window.window().upcast_ref::<gtk4::Window>() == removed
                    });
                if ours {
                    state.main_window_closed();
                }
            }
        ));
        for (signal, name) in QUIT_SIGNALS {
            glib_unix::unix_signal_add_local(
                signal,
                glib::clone!(
                    #[weak]
                    app,
                    #[weak(rename_to = state)]
                    self,
                    #[upgrade_or]
                    glib::ControlFlow::Break,
                    move || {
                        tracing::info!("{name}: quitting");
                        state.quit(&app);
                        glib::ControlFlow::Continue
                    }
                ),
            );
        }
        if let Some(delay) = self.config.exit_after {
            glib::timeout_add_local_once(
                delay,
                glib::clone!(
                    #[weak]
                    app,
                    #[weak(rename_to = state)]
                    self,
                    move || {
                        tracing::info!("{} elapsed; quitting", config::EXIT_AFTER_ENV);
                        state.quit(&app);
                    }
                ),
            );
        }
    }

    fn command_line(
        self: &Rc<Self>,
        app: &SealwaxApplication,
        command_line: &gio::ApplicationCommandLine,
    ) -> glib::ExitCode {
        let parsed = match cli::parse(command_line.arguments()) {
            Ok(parsed) => parsed,
            Err(error) => {
                let text = error.render().to_string();
                if error.use_stderr() {
                    command_line.printerr_literal(&text);
                } else {
                    command_line.print_literal(&text);
                }
                return glib::ExitCode::from(error.exit_code() as u8);
            }
        };
        #[cfg(feature = "test-hooks")]
        if parsed.self_test.is_some() {
            command_line.printerr_literal(
                "sealwax: --self-test starts its own instance; it cannot be sent to a running \
                 one\n",
            );
            return glib::ExitCode::from(2);
        }
        if parsed.background {
            self.start_hidden(app);
        } else if let Some(key) = &parsed.folder {
            self.show_folder(app, key);
        } else if parsed.compose && parsed.uris.is_empty() {
            self.compose_new(app);
        } else {
            let uris: Vec<&str> = parsed.uris.iter().map(String::as_str).collect();
            self.compose_links(app, &uris);
        }
        glib::ExitCode::SUCCESS
    }

    /// `--background` (ML-084): no window. A Sealwax with no window yet holds itself until a
    /// main window shows, so it runs with `[background]` off too, and starts its engine without
    /// waiting for a first frame; a running one shows nothing.
    fn start_hidden(self: &Rc<Self>, app: &SealwaxApplication) {
        if app.windows().is_empty() && self.hidden.borrow().is_none() {
            self.hidden.replace(Some(app.hold()));
            self.unasked.take();
            tracing::info!("started without a window");
            background::ask_desktop(app, self);
        }
        if self.window().is_none() {
            self.start_engine_without_window();
        }
    }

    /// `--folder` (1.6.3): the window on the folder `key`, as the bar widget's list asks. A new
    /// window opens on it (the view it remembers); a shown one switches to it. A key the
    /// sidebar doesn't have leaves the window as it was.
    fn show_folder(self: &Rc<Self>, app: &SealwaxApplication, key: &str) {
        if let Some(view) = self.mailbox.view_of_key(key) {
            self.mailbox.set_view(Some(view));
        }
        let window = self.window_or_new(app);
        if self.mailbox.sidebar_model().contains(key) {
            window.select_folder(key);
        } else {
            tracing::info!("--folder names a folder Sealwax doesn't have");
        }
        self.present(&window);
    }

    /// `--compose` (ML-084): a new message, the window's Compose (from the account the list
    /// shows). The composer docks in the main window (the user's UI tweak, 2026-10-08), so the
    /// window shows first when it isn't.
    fn compose_new(self: &Rc<Self>, app: &SealwaxApplication) {
        let window = self.window_or_new(app);
        self.present(&window);
        let compose = ActionId::Compose.detailed_name();
        if WidgetExt::activate_action(window.window(), &compose, None).is_err() {
            tracing::warn!("the window has no Compose command");
        }
    }

    /// `mailto:` links from the command line or D-Bus `Open`: a composer for each in the main
    /// window, shown first when it isn't (a link from a browser, or background mode after the
    /// window closed).
    fn compose_links(self: &Rc<Self>, app: &SealwaxApplication, uris: &[&str]) {
        let window = self.window_or_new(app);
        for uri in uris {
            compose(app, uri);
        }
        self.present(&window);
    }

    fn open(self: &Rc<Self>, app: &SealwaxApplication, files: &[gio::File]) {
        let uris: Vec<String> = files
            .iter()
            .map(|file| file.uri().to_string())
            .filter(|uri| {
                let link = mailto::is_mailto(uri);
                if !link {
                    tracing::warn!("ignored an open request that is not a mailto: link");
                }
                link
            })
            .collect();
        let uris: Vec<&str> = uris.iter().map(String::as_str).collect();
        self.compose_links(app, &uris);
    }

    /// The theme, the settings files and the application's commands. The theme read blocks
    /// for at most `theme::STARTUP_WAIT` (about 9 ms here); the settings are read off the GTK
    /// thread, and the first window waits up to `SETTINGS_WAIT` for them.
    fn start_settings(self: &Rc<Self>, app: &SealwaxApplication) {
        self.read_layout();
        let prefs = Preferences::start(&self.config.dirs);
        let theme = ThemeController::start(prefs.config().appearance, theme::STARTUP_WAIT);
        let app_actions = actions::install_app_actions(app);
        let weak_app = app.downgrade();
        let weak = Rc::downgrade(self);
        app_actions.connect(ActionId::Quit, move || {
            if let (Some(app), Some(state)) = (weak_app.upgrade(), weak.upgrade())
                && !crate::backup::ask_before_quit(&app, &state)
            {
                state.ask_to_quit(&app);
            }
        });
        for (id, file) in [
            (ActionId::Preferences, SettingsFile::Config),
            (ActionId::CustomizeShortcuts, SettingsFile::Keys),
        ] {
            let weak = Rc::downgrade(self);
            app_actions.connect(id, move || {
                if let Some(state) = weak.upgrade() {
                    state.open_settings(file);
                }
            });
        }
        let weak = Rc::downgrade(self);
        app_actions.connect(ActionId::KeyboardShortcuts, move || {
            if let Some(state) = weak.upgrade() {
                state.show_shortcuts();
            }
        });
        let weak = Rc::downgrade(self);
        app_actions.connect(ActionId::DefaultMailApp, move || {
            if let Some(state) = weak.upgrade()
                && let Some(window) = state.window()
            {
                default_handler::run(&window, &state.config.app_id);
            }
        });
        let weak = Rc::downgrade(self);
        app_actions.connect(ActionId::Language, move || {
            if let Some(state) = weak.upgrade() {
                crate::language::present(&state);
            }
        });
        support::install(self, &app_actions, &self.config.app_id);
        let weak_app = app.downgrade();
        let weak = Rc::downgrade(self);
        prefs.connect_changed(move |update| {
            if let (Some(app), Some(state)) = (weak_app.upgrade(), weak.upgrade()) {
                state.settings_changed(&app, update);
            }
        });
        let ready = prefs.clone();
        self.hold_first_window(async move { ready.ready(SETTINGS_WAIT).await });
        let _ = self.theme.set(theme);
        let _ = self.prefs.set(prefs);
        let _ = self.app_actions.set(app_actions);
    }

    /// `config.toml` or `keys.toml` changed, or one of them has a mistake.
    fn settings_changed(&self, app: &SealwaxApplication, update: &Update) {
        let Some(prefs) = self.preferences() else {
            return;
        };
        if update.config_before.is_some() {
            if let Some(theme) = self.theme() {
                theme.set_options(prefs.config().appearance);
            }
            if let Some(reader) = self.reader() {
                reader.set_conversation_order(prefs.config().reader.conversation_order);
                reader.set_default_reply(prefs.config().reader.reply);
            }
            crate::open_with::apply(self);
            // A client ID added or removed makes Microsoft sign-in available or not.
            setup::refresh();
            self.send_microsoft_client();
            self.send_storage();
        }
        if update.keymap_changed {
            let keymap = prefs.keymap();
            actions::apply_accels(app, &keymap);
            if let Some(window) = self.window() {
                window.set_menu_model(Some(menu::primary_menu(&keymap).upcast_ref()));
                window.set_keymap(&keymap);
            }
            if let Some(list) = self.list() {
                list.update_keys(&keymap);
                list.set_quick_tooltips(quick_tooltips(&keymap));
            }
            if let Some(reader) = self.reader() {
                reader.update_keys(&keymap);
            }
            self.refresh_commands();
        }
        if update.accounts_changed {
            self.accounts_read.set(true);
            self.update_account_commands();
            self.mailbox.set_colors(
                prefs
                    .accounts()
                    .into_iter()
                    .filter_map(|account| Some((account.key, account.color?)))
                    .collect(),
            );
            self.send_accounts();
            self.update_banner();
        }
        for problem in &update.problems {
            tracing::warn!("{problem}");
            if let Some(window) = self.window() {
                window.add_toast(crate::window::plain_toast(problem));
            }
        }
    }

    /// The window's commands: the palette, and the main menu built from the registry.
    fn install_window(self: &Rc<Self>, app: &SealwaxApplication, window: &Window) {
        let Some(prefs) = self.preferences() else {
            return;
        };
        let keymap = prefs.keymap();
        let win_actions = actions::install_window_actions(window.window());
        let target = window.window().downgrade();
        let weak = Rc::downgrade(self);
        win_actions.connect(ActionId::CommandPalette, move || {
            if let (Some(window), Some(state)) = (target.upgrade(), weak.upgrade()) {
                let titles = state.command_titles();
                // In a composer the palette lists and runs its commands too.
                let composer = composer::focused(&window).map(|composer| composer.action_group());
                palette::present_titled(&window, &prefs.keymap(), composer, &move |id| {
                    titles
                        .iter()
                        .find(|(candidate, _)| *candidate == id)
                        .map(|(_, title)| title.clone())
                });
            }
        });
        let weak = Rc::downgrade(self);
        win_actions.connect(ActionId::AddAccount, move || {
            if let Some(state) = weak.upgrade()
                && let Some(window) = state.window()
            {
                let used: Vec<_> = state
                    .preferences()
                    .map(|prefs| prefs.accounts())
                    .unwrap_or_default()
                    .iter()
                    .filter_map(|account| account.color)
                    .collect();
                setup::open(&window, &state.engine, state.microsoft_available(), &used);
            }
        });
        let weak = Rc::downgrade(self);
        win_actions.connect(ActionId::Refresh, move || {
            if let Some(state) = weak.upgrade() {
                state.check_mail();
            }
        });
        let weak = Rc::downgrade(self);
        win_actions.connect_toggle(ActionId::ToggleSidebar, window.sidebar_shown(), move |on| {
            let Some(state) = weak.upgrade() else {
                return;
            };
            let Some(target) = state.window() else {
                return;
            };
            let in_sidebar = gtk4::prelude::GtkWindowExt::focus(target.window())
                .is_some_and(|focus| focus.is_ancestor(&target.sidebar().root));
            let remembered = target.show_sidebar(on);
            // The focus leaves a sidebar that hides for the list.
            if in_sidebar
                && !target.sidebar_shown()
                && let Some(list) = state.list()
            {
                list.list_view().grab_focus();
            }
            if remembered {
                state.change_layout(|layout| layout.sidebar_hidden = !on);
            }
        });
        let weak = Rc::downgrade(self);
        win_actions.connect_toggle(
            ActionId::ToggleReadingPane,
            !window.reader_hidden(),
            move |on| {
                let Some(state) = weak.upgrade() else {
                    return;
                };
                let Some(target) = state.window() else {
                    return;
                };
                let in_reader = target.focus_in_reader();
                target.set_reader_hidden(!on);
                // The focus leaves a reader that hides for the list.
                if in_reader
                    && !on
                    && let Some(list) = state.list()
                {
                    list.list_view().grab_focus();
                }
                state.change_layout(|layout| layout.reader_hidden = !on);
            },
        );
        let weak = Rc::downgrade(self);
        window.connect_sidebar_shown(move |shown| {
            if let Some(state) = weak.upgrade()
                && let Some(actions) = state.win_actions.borrow().as_ref()
            {
                actions.set_toggle_state(ActionId::ToggleSidebar, shown);
            }
        });
        let weak = Rc::downgrade(self);
        window.connect_banner(move |action| {
            if let Some(state) = weak.upgrade() {
                state.banner_action(action);
            }
        });
        let weak = Rc::downgrade(self);
        win_actions.connect(ActionId::RemoveAccount, move || {
            if let Some(state) = weak.upgrade()
                && let Some(window) = state.window()
            {
                setup::remove::confirm(&window, &state.engine, state.removable_accounts());
            }
        });
        let weak = Rc::downgrade(self);
        win_actions.connect(ActionId::EditAccount, move || {
            if let Some(state) = weak.upgrade() {
                let account = state.list().and_then(|list| {
                    let selected = list
                        .selected_targets()
                        .ok()
                        .and_then(|targets| targets.first().map(|target| target.folder));
                    compose_actions::compose_account(
                        list.scope(),
                        selected,
                        &state.mailbox.folders(),
                    )
                });
                state.edit_account(account);
            }
        });
        let weak = Rc::downgrade(self);
        window.sidebar().connect_reorder(move |order| {
            if let Some(state) = weak.upgrade() {
                state.change_layout(|layout| layout.account_order = order);
            }
        });
        for id in [ActionId::MoveAccountUp, ActionId::MoveAccountDown] {
            let weak = Rc::downgrade(self);
            win_actions.connect(id, move || {
                if let Some(state) = weak.upgrade()
                    && let Some(window) = state.window()
                    && let Some(list) = state.list()
                    && let Some(key) =
                        move_account_key(&list, &loaded_targets(&list), &state.mailbox.folders())
                {
                    window.sidebar().move_account(&key, id);
                }
            });
            win_actions.set_available(id, false);
        }
        let weak = Rc::downgrade(self);
        window.sidebar().connect_edit_account(move |key| {
            if let Some(state) = weak.upgrade() {
                state.edit_account(mailbox::account_for_key(key));
            }
        });
        let weak = Rc::downgrade(self);
        window.sidebar().connect_edit_signature(move |key| {
            if let Some(state) = weak.upgrade()
                && let Some(key) = state.settings_key(key)
            {
                crate::signature_form::present(&state, Some(key.as_str()));
            }
        });
        let weak = Rc::downgrade(self);
        win_actions.connect(ActionId::EditSignature, move || {
            if let Some(state) = weak.upgrade() {
                let key = state.list().and_then(|list| {
                    let selected = list
                        .selected_targets()
                        .ok()
                        .and_then(|targets| targets.first().map(|target| target.folder));
                    let account = compose_actions::compose_account(
                        list.scope(),
                        selected,
                        &state.mailbox.folders(),
                    )?;
                    state
                        .mailbox
                        .accounts()
                        .into_iter()
                        .find(|known| known.id == account)
                        .and_then(|known| known.key)
                });
                crate::signature_form::present(&state, key.as_ref().map(AccountKey::as_str));
            }
        });
        win_actions.set_available(
            ActionId::RemoveAccount,
            !self.removable_accounts().is_empty(),
        );
        win_actions.set_available(ActionId::EditAccount, !self.editable_accounts().is_empty());
        win_actions.set_available(
            ActionId::EditSignature,
            crate::signature_form::applies(self),
        );
        window.set_menu_model(Some(menu::primary_menu(&keymap).upcast_ref()));
        window.set_keymap(&keymap);
        actions::apply_accels(app, &keymap);
        self.install_list(window, &win_actions, &keymap);
        compose_actions::install(self, window, &win_actions);
        crate::go_to::install(self, &win_actions);
        crate::saved_searches::install(self, &win_actions);
        crate::folders::install(self, window, &win_actions);
        crate::older::install_window(self, window, &win_actions);
        crate::rules::install_window(self, window, &win_actions);
        crate::unsubscribe::install_window(self, &win_actions);
        crate::pins::install_window(self, &win_actions);
        for (id, by) in [
            (ActionId::GroupBySender, GroupBy::Sender),
            (ActionId::GroupByDomain, GroupBy::Domain),
            (ActionId::GroupByConversation, GroupBy::Conversation),
            (ActionId::DontGroup, GroupBy::None),
        ] {
            // Toggles shown as one choice (the list's Group by menu ticks the one on): turning
            // one on chooses it; turning the chosen one off leaves it chosen.
            let weak = Rc::downgrade(self);
            win_actions.connect_toggle(id, by == GroupBy::None, move |on| {
                let Some(state) = weak.upgrade() else {
                    return;
                };
                if let Some(list) = state.list()
                    && on
                {
                    list.set_group_by(by);
                    state.change_layout(|layout| layout.group_by = by);
                }
                state.refresh_commands();
            });
        }
        self.win_actions.replace(Some(win_actions));
    }

    /// The message list (ML-026) in the window's list slot. It shows the folder picked in the
    /// sidebar, which the store fills and keeps current; its keys move and open the selection.
    fn install_list(self: &Rc<Self>, window: &Window, win_actions: &ActionSet, keymap: &Keymap) {
        let list = MessageList::new(self.mailbox.clone());
        // Known to the state before anything below runs: the handlers look it up there.
        self.list.replace(Some(list.clone()));
        list.set_first_rows(self.first_rows.clone());
        list.install_keys(keymap);
        list.set_quick_tooltips(quick_tooltips(keymap));
        window.set_list(list.widget());
        GtkWindowExt::set_focus(window.window(), Some(list.list_view()));
        list.keep_focus(window.window());
        self.install_triage(window, &list, win_actions);
        crate::message_menu::install(self, &list);

        // The window's handlers find the window and the list through the state, never by a
        // clone of their own: a clone would keep a window closed into background mode alive.
        for (id, run) in [
            (
                ActionId::NextMessage,
                MessageList::select_next as fn(&MessageList),
            ),
            (ActionId::PreviousMessage, MessageList::select_previous),
            (ActionId::OpenMessage, MessageList::open_selected),
            (ActionId::Search, MessageList::focus_search),
        ] {
            let weak = Rc::downgrade(self);
            win_actions.connect(id, move || {
                if let Some(list) = weak.upgrade().and_then(|state| state.list()) {
                    run(&list);
                }
            });
        }
        let weak = Rc::downgrade(self);
        list.connect_message_opened(move |message| {
            if let Some(state) = weak.upgrade()
                && let Some(pane) = state.window()
                && !compose_actions::open_if_draft(&state, &pane, message)
            {
                pane.show_pane(Pane::Reader);
            }
        });
        let weak = Rc::downgrade(self);
        list.connect_message_selected(move |id| {
            if let Some(state) = weak.upgrade() {
                state.leave_opened(Some(id));
                state.set_has_selection(true);
                state.refresh_commands();
            }
        });
        let weak = Rc::downgrade(self);
        list.connect_selection_cleared(move || {
            if let Some(state) = weak.upgrade() {
                // The messages' selection goes when the list turns to its groups; a group
                // selected there keeps its page and its commands.
                if state
                    .list()
                    .is_some_and(|list| list.selected_group().is_some())
                {
                    state.refresh_commands();
                    return;
                }
                state.leave_opened(None);
                state.set_has_selection(false);
                if let Some(shown) = state.window()
                    && shown.reader_page() == "batch"
                {
                    shown.clear_reader();
                }
                state.refresh_commands();
            }
        });
        let weak = Rc::downgrade(self);
        list.connect_batch_selected(move |count| {
            if let Some(state) = weak.upgrade() {
                state.leave_opened(None);
                if state.reader_shows.take().is_some()
                    && let Some(reader) = state.reader()
                {
                    reader.clear();
                    reader.set_position(None);
                }
                if let Some(shown) = state.window() {
                    shown.show_batch(count);
                }
                state.set_has_selection(true);
                state.refresh_commands();
            }
        });
        let weak = Rc::downgrade(self);
        list.connect_group_selected(move |group| {
            let Some(state) = weak.upgrade() else {
                return;
            };
            if let Some(list) = state.list()
                && list.selected_conversation().is_some()
            {
                state.conversation_selected(&list);
                return;
            }
            if state.reader_for_conversation.replace(false) && group.is_none() {
                state.leave_opened(None);
                if state.reader_shows.take().is_some()
                    && let Some(reader) = state.reader()
                {
                    reader.clear();
                    reader.set_position(None);
                }
                if let Some(shown) = state.window() {
                    shown.clear_reader();
                }
            }
            if group.is_some() {
                state.leave_opened(None);
                if state.reader_shows.take().is_some()
                    && let Some(reader) = state.reader()
                {
                    reader.clear();
                    reader.set_position(None);
                }
            }
            if let Some(shown) = state.window() {
                match group {
                    Some(group) => shown.show_group(&group.name, group.count, group.unread),
                    None if shown.reader_page() == "batch" => shown.clear_reader(),
                    None => {}
                }
            }
            state.set_has_selection(group.is_some());
            state.refresh_commands();
        });
        let weak = Rc::downgrade(self);
        list.connect_search_changed(move |search| {
            let Some(heading) = weak.upgrade().and_then(|state| state.window()) else {
                return;
            };
            match search {
                Some(search) => heading.set_list_heading(&tr!("app-search-heading"), &search.subtitle()),
                None => {
                    let (title, subtitle) = heading
                        .sidebar()
                        .heading(&heading.selected_folder())
                        .unwrap_or_default();
                    heading.set_list_heading(&title, &subtitle);
                }
            }
        });

        // A folder (not All Inboxes) is synced now and kept current while it is shown (ML-042);
        // at the end of its first-sync window the list asks for older mail (ML-043).
        let weak = Rc::downgrade(self);
        window.connect_folder_selected(move |_, key| {
            let Some(state) = weak.upgrade() else {
                return;
            };
            let scope = state.mailbox.scope_for_key(key);
            if let Some(ViewScope::Folder(folder)) = scope {
                state.folder_opened(folder);
            }
            if let Some(shown) = state.list() {
                shown.show(scope);
            }
        });
        let weak = Rc::downgrade(self);
        list.connect_older_wanted(move |folder| {
            if let Some(state) = weak.upgrade() {
                state.older_wanted(folder);
            }
        });
        if self.mailbox.is_ready() {
            self.fill_sidebar(window, &list);
        }
        // The reader's WebKit engine is created after the first frame: it isn't needed to show
        // the list, and creating it inside the window build cost startup time (M1, live). It
        // takes the keymap current by then, since `settings_changed` only updates a reader
        // that exists. A window built again from background mode waits for its own first frame.
        let weak = Rc::downgrade(self);
        let built = window.window().downgrade();
        self.run_after_window_frame(window, move || {
            if let Some(state) = weak.upgrade()
                && let Some(prefs) = state.preferences()
                && let (Some(target), Some(shown)) = (state.window(), state.list())
                && built.upgrade().as_ref() == Some(target.window())
            {
                state.install_reader(&target, &shown, &prefs.keymap());
            }
        });
    }

    /// The mail actions (ML-052 to ML-055): the registry's commands on the list's selection,
    /// the rows' quick actions and the sidebar's Mark Folder as Read, through a
    /// [`triage::Controller`] over the store's op queue ([`OpsBackend`]); toasts for its
    /// notices.
    fn install_triage(self: &Rc<Self>, window: &Window, list: &MessageList, actions: &ActionSet) {
        let directory: Rc<dyn Directory> = self.mailbox.clone();
        let controller = Controller::new(
            Rc::new(OpsBackend::new(self.mailbox.clone())),
            directory,
            self.engine.clone(),
        );
        let weak = Rc::downgrade(self);
        controller.connect_notice(move |notice| {
            if let Some(state) = weak.upgrade() {
                state.show_notice(notice, true);
            }
        });
        let weak = Rc::downgrade(self);
        controller.connect_changed(move || {
            if let Some(state) = weak.upgrade() {
                if state.triage().is_some_and(|triage| triage.can_undo()) {
                    outbox::forget_last();
                    crate::rules::forget_last();
                }
                state.refresh_commands();
            }
        });
        let weak = Rc::downgrade(self);
        controller.connect_answered(move || {
            if let Some(state) = weak.upgrade() {
                state.queue_pending_count();
            }
        });
        for id in triage::COMMANDS {
            let weak = Rc::downgrade(self);
            actions.connect(id, move || {
                if let Some(state) = weak.upgrade() {
                    state.triage_command(id);
                }
            });
        }
        let weak = Rc::downgrade(self);
        actions.connect(ActionId::MarkFolderRead, move || {
            if let Some(state) = weak.upgrade()
                && let Some(list) = state.list()
                && list.query().is_empty()
            {
                state.mark_read(list.scope());
            }
        });
        // Empty Trash follows the folder the list shows, as Mark Folder as Read does. It ships
        // with no key (ADR-017); a key the user binds fires only where the list shows a `\Trash`,
        // since `refresh_commands` disables the action everywhere else and a disabled GAction
        // takes neither an accelerator nor a scoped key. The folder row's menu still reaches it
        // directly, wherever the list is.
        let weak = Rc::downgrade(self);
        actions.connect(ActionId::EmptyTrash, move || {
            if let Some(state) = weak.upgrade()
                && let Some(folder) = state.shown_trash()
            {
                state.empty_folder(folder);
            }
        });
        let weak = Rc::downgrade(self);
        actions.connect(ActionId::Select, move || {
            if let Some(list) = weak.upgrade().and_then(|state| state.list()) {
                list.toggle_selection();
            }
        });
        let weak = Rc::downgrade(self);
        actions.connect(ActionId::Undo, move || {
            if let Some(state) = weak.upgrade()
                && !outbox::undo_last(&state)
                && !crate::rules::undo_last(&state)
                && let Some(triage) = state.triage()
            {
                triage.undo(None);
            }
        });
        // Escape leaves the select mode wherever the focus is, as it does in the list: on the
        // batch page, or nowhere once a button there went insensitive under it. Text fields and
        // dialogs take their Escape first.
        let escape = gtk4::EventControllerKey::new();
        let weak = Rc::downgrade(self);
        escape.connect_key_pressed(move |_, key, _, modifiers| {
            match weak.upgrade().and_then(|state| state.list()) {
                Some(target)
                    if key == gtk4::gdk::Key::Escape
                        && modifiers.is_empty()
                        && target.is_select_mode() =>
                {
                    target.leave_select_mode();
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        window.window().add_controller(escape);
        let weak = Rc::downgrade(self);
        list.connect_quick_action(move |id, target| {
            if let Some(state) = weak.upgrade() {
                state.mark_started();
                state.triage_targets(id, vec![target]);
            }
        });
        let weak = Rc::downgrade(self);
        list.connect_conversation_dot(move |key, unread| {
            if let Some(state) = weak.upgrade() {
                state.conversation_dot(key, unread);
            }
        });
        let (applies, activate) = (Rc::downgrade(self), Rc::downgrade(self));
        window.sidebar().connect_mark_read(
            move |key| {
                applies.upgrade().is_some_and(|state| {
                    let scope = state.mailbox.scope_for_key(key);
                    state.unread_in(scope) > 0
                })
            },
            move |key| {
                if let Some(state) = activate.upgrade() {
                    let scope = state.mailbox.scope_for_key(key);
                    state.mark_read(scope);
                }
            },
        );
        crate::saved_searches::connect(self, window);
        let (applies, activate) = (Rc::downgrade(self), Rc::downgrade(self));
        window.sidebar().connect_empty_trash(
            move |key| {
                applies
                    .upgrade()
                    .is_some_and(|state| state.trash_folder(key).is_some())
            },
            move |key| {
                if let Some(state) = activate.upgrade() {
                    state.empty_trash(key);
                }
            },
        );
        // Once per process: a window built again from background mode uses the same listener,
        // as the store has no way to drop one.
        if !self.triage_listening.replace(true) {
            let weak = Rc::downgrade(self);
            self.mailbox.connect_event(move |_| {
                if let Some(state) = weak.upgrade() {
                    state.refresh_commands();
                    state.queue_pending_count();
                }
            });
        }
        // Mark Folder as Read follows the folder shown, also when no selection changes with it.
        let weak = Rc::downgrade(self);
        window.connect_folder_selected(move |_, _| {
            let weak = weak.clone();
            glib::idle_add_local_once(move || {
                if let Some(state) = weak.upgrade() {
                    state.refresh_commands();
                }
            });
        });
        self.triage.replace(Some(controller));
        self.queue_pending_count();
    }

    /// Counts the ops waiting for a server, for the offline banner's "3 waiting", a moment
    /// after the last action, Undo or change event: one read per account with a server, on the
    /// store's reader, the replies awaited on the main loop.
    fn queue_pending_count(self: &Rc<Self>) {
        if self.pending_queued.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        glib::timeout_add_local_once(PENDING_COUNT_DELAY, move || {
            let Some(state) = weak.upgrade() else {
                return;
            };
            state.pending_queued.set(false);
            let Some(triage) = state.triage() else {
                return;
            };
            let backend = triage.backend();
            let counts: Vec<_> = state
                .mailbox
                .accounts()
                .into_iter()
                .filter(|account| account.key.is_some())
                .map(|account| backend.pending(account.id))
                .collect();
            let weak = Rc::downgrade(&state);
            glib::spawn_future_local(async move {
                let mut total = 0;
                for count in counts {
                    total += count.await.unwrap_or(0);
                }
                let Some(state) = weak.upgrade() else {
                    return;
                };
                if state.pending_ops.replace(total) != total {
                    state.update_banner();
                }
                // An op the server carried out without changing what is shown (a flag the
                // overlay showed already) makes no change event: count again while any wait.
                if total > 0 && !state.pending_recheck.replace(true) {
                    let weak = Rc::downgrade(&state);
                    glib::timeout_add_local_once(PENDING_RECHECK, move || {
                        if let Some(state) = weak.upgrade() {
                            state.pending_recheck.set(false);
                            state.queue_pending_count();
                        }
                    });
                }
            });
        });
    }

    /// The ops waiting for a server, as last counted.
    #[cfg(feature = "test-hooks")]
    pub fn pending_ops(&self) -> u32 {
        self.pending_ops.get()
    }

    /// The mail actions, once there is a window.
    pub fn triage(&self) -> Option<Controller> {
        self.triage.borrow().clone()
    }

    /// Whether a message shown in the reader is marked read; the self-test switches it.
    #[cfg(feature = "test-hooks")]
    pub fn set_mark_read_on_open(&self, on: bool) {
        self.mark_read_on_open.set(on);
    }

    /// When the last mail command's handler ran, and the window's frame counter then.
    #[cfg(feature = "test-hooks")]
    pub fn triage_started(&self) -> Option<(Instant, i64)> {
        self.triage_started.get()
    }

    fn mark_started(&self) {
        let frame = self
            .window()
            .and_then(|window| window.window().frame_clock())
            .map_or(0, |clock| clock.frame_counter());
        self.triage_started.set(Some((Instant::now(), frame)));
    }

    /// A triage command on the selected messages; selected rows far down a range load first.
    fn triage_command(self: &Rc<Self>, id: ActionId) {
        self.mark_started();
        let Some(list) = self.list() else {
            return;
        };
        if list.selected_group().is_some() {
            self.group_command(id);
            return;
        }
        if id == ActionId::MoveTo {
            self.open_move_to(&list);
            return;
        }
        match list.selected_targets() {
            Ok(targets) => self.triage_targets(id, targets),
            Err(_) => {
                let held = list.hold_selection();
                let weak = Rc::downgrade(self);
                glib::spawn_future_local(async move {
                    let targets = list.wait_targets(held).await;
                    let Some(state) = weak.upgrade() else {
                        return;
                    };
                    match targets {
                        Ok(targets) => state.triage_targets(id, targets),
                        Err(why) => state.show_notice(
                            &Notice::plain(match why {
                                NoTargets::Changed => tr!("app-selection-changed"),
                                NoTargets::NotLoaded => tr!("app-selection-not-loaded"),
                            }),
                            true,
                        ),
                    }
                });
            }
        }
    }

    /// The reader shows the conversation selected in Group by Conversation (issue #4), as it
    /// shows a selected message's: from the message it was given for the conversation, its
    /// newest here. The same conversation selected again (its mail read again, new mail in it)
    /// stays as it is shown.
    fn conversation_selected(self: &Rc<Self>, list: &MessageList) {
        let Some(id) = list.conversation_message() else {
            return;
        };
        self.reader_for_conversation.set(true);
        if self.reader_shows.get() != Some(id) {
            self.leave_opened(Some(id));
            if let (Some(reader), Some(window)) = (self.reader(), self.window()) {
                if self.reader_shows.replace(Some(id)).is_none() {
                    window.set_reader(&reader.widget());
                }
                reader.show_next(id);
            }
        }
        self.update_position();
        self.set_has_selection(true);
        self.refresh_commands();
    }

    /// A mail command on the selected group (issue #25): all of its mail in the view, read
    /// again from the store, the selection then on the next group. On a conversation (issue
    /// #4), Star takes only its newest message here, as one would star the latest reply.
    pub(crate) fn group_command(self: &Rc<Self>, id: ActionId) {
        let Some(list) = self.list() else {
            return;
        };
        let conversation = list.selected_conversation().is_some();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let targets = list.fresh_group_targets().await.map(|mut targets| {
                if conversation && id == ActionId::Star {
                    targets.truncate(1);
                }
                targets
            });
            let Some(state) = weak.upgrade() else {
                return;
            };
            match targets {
                Some(targets) if targets.is_empty() => {}
                Some(targets) if id == ActionId::MoveTo => state.pick_folder(targets),
                Some(targets) => state.triage_targets(id, targets),
                None => state.show_notice(
                    &Notice::plain(
                        if conversation {
                            tr!("app-conversation-not-loaded")
                        } else {
                            tr!("app-sender-not-loaded")
                        },
                    ),
                    true,
                ),
            }
        });
    }

    fn triage_targets(&self, id: ActionId, targets: Vec<Target>) {
        let (Some(triage), Some(list)) = (self.triage(), self.list()) else {
            return;
        };
        let action = match id {
            ActionId::Archive => Triage::Archive,
            ActionId::Delete => Triage::Delete,
            ActionId::Junk => Triage::Junk,
            ActionId::Star => triage::star_action(&targets),
            ActionId::MarkRead => Triage::Read(true),
            ActionId::MarkUnread => Triage::Read(false),
            _ => return,
        };
        if matches!(action, Triage::Read(_)) {
            self.forget_read_on_leave(&targets);
        }
        let conversation = list.selected_conversation().is_some();
        advance(&list, &targets);
        if conversation && !matches!(action, Triage::Star(_)) {
            triage.queue_conversation(action, targets);
        } else {
            triage.queue(action, targets, Origin::User);
        }
    }

    /// A message marked read or unread by hand isn't marked read again when it leaves the
    /// reader.
    fn forget_read_on_leave(&self, targets: &[Target]) {
        self.read_on_leave
            .borrow_mut()
            .1
            .retain(|pending| targets.iter().all(|target| target.id != pending.id));
    }

    /// A click on a conversation's dot (issue #66): Mark as Read on all of its messages in the
    /// view while one is unread, else Mark as Unread, as the command does on the selected
    /// conversation, without selecting it.
    fn conversation_dot(self: &Rc<Self>, key: String, unread: bool) {
        let Some(list) = self.list() else {
            return;
        };
        self.mark_started();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let targets = list.group_targets_of(key.clone()).await;
            let Some(state) = weak.upgrade() else {
                return;
            };
            let (Some(triage), Some(targets)) = (state.triage(), targets) else {
                state.show_notice(&Notice::plain(tr!("app-conversation-not-loaded")), true);
                return;
            };
            if targets.is_empty() {
                return;
            }
            state.forget_read_on_leave(&targets);
            if list.selected_conversation().is_some_and(|group| group.key == key) {
                list.advance_group();
            }
            triage.queue_conversation(Triage::Read(unread), targets);
        });
    }

    /// Move to…: the picker over the account's folders; insensitive across accounts.
    fn open_move_to(self: &Rc<Self>, list: &MessageList) {
        if let Ok(targets) = list.selected_targets() {
            self.pick_folder(targets);
        }
    }

    fn pick_folder(self: &Rc<Self>, targets: Vec<Target>) {
        let Some(window) = self.window() else {
            return;
        };
        let folders = self.mailbox.folders();
        let Ok(choices) = triage::move_choices(&targets, &folders) else {
            return;
        };
        if choices.is_empty() {
            return;
        }
        let weak = Rc::downgrade(self);
        let count = targets.len() as u32;
        move_to::present(window.window(), &choices, &folders, count, move |folder| {
            if let Some(state) = weak.upgrade() {
                state.move_targets(folder, targets.clone());
            }
        });
    }

    fn move_targets(&self, folder: FolderId, targets: Vec<Target>) {
        let (Some(triage), Some(list)) = (self.triage(), self.list()) else {
            return;
        };
        self.mark_started();
        let conversation = list.selected_conversation().is_some();
        advance(&list, &targets);
        if conversation {
            triage.queue_conversation(Triage::MoveTo(folder), targets);
        } else {
            triage.queue(Triage::MoveTo(folder), targets, Origin::User);
        }
    }

    /// The folders Mark Folder as Read marks for what the list shows, and its name: a folder,
    /// or every account's Inbox for All Inboxes.
    fn read_folders(&self, scope: Option<ViewScope>) -> (Vec<FolderId>, String) {
        let folders = self.mailbox.folders();
        match scope {
            Some(ViewScope::Folder(id)) => (
                vec![id],
                folders
                    .iter()
                    .find(|folder| folder.id == id)
                    .map(triage::folder_title)
                    .unwrap_or_default(),
            ),
            Some(ViewScope::UnifiedInbox) => (
                folders
                    .iter()
                    .filter(|folder| folder.role == FolderRole::Inbox)
                    .map(|folder| folder.id)
                    .collect(),
                tr!("app-all-inboxes"),
            ),
            None => (Vec::new(), String::new()),
        }
    }

    /// Unread messages the sidebar counts for what `scope` shows.
    fn unread_in(&self, scope: Option<ViewScope>) -> u32 {
        let (ids, _) = self.read_folders(scope);
        self.mailbox
            .folders()
            .iter()
            .filter(|folder| ids.contains(&folder.id))
            .map(|folder| folder.unread)
            .sum()
    }

    fn mark_read(&self, scope: Option<ViewScope>) {
        let Some(triage) = self.triage() else {
            return;
        };
        let (folders, name) = self.read_folders(scope);
        if !folders.is_empty() {
            self.mark_started();
            triage.mark_folders_read(folders, name);
        }
    }

    /// The `\Trash` folder of the sidebar row `key`, `None` for every other row — All Inboxes,
    /// an account's heading, and any folder that isn't one. Each account's own Trash has its own
    /// row and its own id, so this is always one account's folder, never several.
    fn trash_folder(&self, key: &str) -> Option<Folder> {
        let ViewScope::Folder(id) = self.mailbox.scope_for_key(key)? else {
            return None;
        };
        self.mailbox
            .folder(id)
            .filter(|folder| folder.role == FolderRole::Trash)
    }

    /// The `\Trash` the list shows, `None` for anything else — All Inboxes, search results (the
    /// scope stays the folder while a search in it shows), and any folder that isn't one. The
    /// list's scope names one folder, so this is always one account's.
    fn shown_trash(&self) -> Option<Folder> {
        let list = self.list()?;
        let ViewScope::Folder(id) = list.scope()? else {
            return None;
        };
        if !list.query().is_empty() {
            return None;
        }
        self.mailbox
            .folder(id)
            .filter(|folder| folder.role == FolderRole::Trash)
    }

    /// Empty Trash: deletes for good every message of the account's `\Trash`, including the mail
    /// of it below its sync window the store never downloaded, so the folder stays empty when it
    /// is opened again — and one account's folder only, since every account has a Trash of its own.
    fn empty_trash(&self, key: &str) {
        if let Some(folder) = self.trash_folder(key) {
            self.empty_folder(folder);
        }
    }

    /// Empties `folder`, the `\Trash` the user pointed at: its row's menu, or the one the list
    /// shows (a `keys.toml` key). Names the account and queues the op.
    fn empty_folder(&self, folder: Folder) {
        let Some(triage) = self.triage() else {
            return;
        };
        let account = self
            .mailbox
            .accounts()
            .into_iter()
            .find(|account| account.id == folder.account)
            .map(|account| account.name)
            .unwrap_or_else(|| tr!("app-the-account"));
        self.mark_started();
        triage.empty_trash(folder.id, account);
    }

    /// Commands' titles where they differ from the registry's, for the palette.
    pub(crate) fn command_titles(&self) -> Vec<(ActionId, String)> {
        let Some(list) = self.list() else {
            return Vec::new();
        };
        let targets = loaded_targets(&list);
        let folders = self.mailbox.folders();
        let reply_all = compose_actions::reply_kind(self) == ReplyKind::ReplyAll;
        triage::COMMANDS
            .into_iter()
            .map(|id| (id, triage::availability(id, &targets, &folders).title))
            .filter(|(id, title)| *title != id.title())
            .map(|(id, title)| (id, title.to_owned()))
            .chain(crate::rules::titles(self))
            .chain(crate::open_with::titles(self))
            .chain(reply_all.then(|| (ActionId::Reply, ActionId::ReplyAll.title().to_owned())))
            .collect()
    }

    /// Enables the mail commands where they apply to the selection, with their titles and
    /// reasons in the reader's toolbar and on the batch page (ML-052).
    pub(crate) fn refresh_commands(&self) {
        let (Some(list), Some(window)) = (self.list(), self.window()) else {
            return;
        };
        let actions = self.win_actions.borrow();
        let Some(actions) = actions.as_ref() else {
            return;
        };
        let keymap = self
            .preferences()
            .map(|prefs| prefs.keymap())
            .unwrap_or_default();
        let targets = loaded_targets(&list);
        let folders = self.mailbox.folders();
        let current = move_account_key(&list, &targets, &folders);
        for id in [ActionId::MoveAccountUp, ActionId::MoveAccountDown] {
            actions.set_available(
                id,
                current
                    .as_ref()
                    .is_some_and(|key| window.sidebar().can_move_account(key, id)),
            );
        }
        let reader = self.reader();
        for id in triage::COMMANDS {
            let availability = triage::availability(id, &targets, &folders);
            actions.set_applies(id, availability.enabled());
            if let Some(reader) = &reader {
                reader.set_command(id, &availability.title, availability.reason.as_deref());
            }
            window.batch_page().set_command(
                id,
                &availability.title,
                &reader::tooltip(&keymap, id, &availability.title, availability.reason.as_deref()),
            );
        }
        let one = matches!(list.reported(), Selected::One(_));
        let open_with = (1..=sealwax_domain::open_with::MAX_ENTRIES).filter_map(ActionId::open_with);
        for id in [
            ActionId::OpenMessage,
            ActionId::Print,
            ActionId::ShowOriginal,
            ActionId::SaveMessage,
        ]
        .into_iter()
        .chain(open_with)
        {
            actions.set_applies(id, one);
        }
        actions.set_applies(ActionId::Select, list.model().total() > 0);
        actions.set_applies(
            ActionId::MarkFolderRead,
            list.query().is_empty() && self.unread_in(list.scope()) > 0,
        );
        // Empty Trash applies only to a `\Trash` the list shows: a user-bound key is disabled
        // everywhere else, so it can't fire, and the batch page and toolbar say why (ADR-015).
        actions.set_applies(ActionId::EmptyTrash, self.shown_trash().is_some());
        let undo = self.triage().is_some_and(|triage| triage.can_undo())
            || outbox::can_undo()
            || crate::rules::can_undo();
        actions.set_applies(ActionId::Undo, undo);
        compose_actions::refresh(actions, &list, &targets, &folders);
        crate::folders::refresh(self, actions);
        crate::older::refresh(self, actions);
        crate::rules::refresh(self, actions);
        actions.set_applies(
            ActionId::Unsubscribe,
            crate::unsubscribe::applies(self).is_ok(),
        );
        crate::pins::refresh(self, actions);
        let group_by = list.group_by();
        for (id, by) in [
            (ActionId::GroupBySender, GroupBy::Sender),
            (ActionId::GroupByDomain, GroupBy::Domain),
            (ActionId::GroupByConversation, GroupBy::Conversation),
            (ActionId::DontGroup, GroupBy::None),
        ] {
            actions.set_toggle_state(id, group_by == by);
        }
    }

    /// Shows `notice` as a toast; with `replaces`, it takes the last action's toast's place
    /// (ADR-015: only the last action is undoable from the toast).
    fn show_notice(self: &Rc<Self>, notice: &Notice, replaces: bool) {
        let toast = adw::Toast::builder()
            .title(notice.text.as_str())
            .use_markup(false)
            .timeout(notice.shown.as_millis().div_ceil(1000).max(1) as u32)
            .priority(adw::ToastPriority::High)
            .build();
        if let Some(batch) = notice.undo {
            toast.set_button_label(Some(&tr!("app-undo")));
            let weak = Rc::downgrade(self);
            toast.connect_button_clicked(move |_| {
                if let Some(state) = weak.upgrade()
                    && let Some(triage) = state.triage()
                {
                    triage.undo(Some(batch));
                }
            });
            // An Undo that dies with the window must not outlive it: libadwaita keeps a hovered
            // or focused toast up past its own timeout (see `Notice::undo_expires`), and the
            // store refuses the Undo once the op has run. Retire the button as the window ends;
            // the toast itself stays readable.
            if notice.undo_expires {
                let toast = toast.clone();
                let weak = Rc::downgrade(self);
                glib::timeout_add_local_once(notice.shown, move || {
                    if let Some(state) = weak.upgrade() {
                        state.retire_toast_button(&toast);
                    }
                });
            }
        }
        self.show_toast(&toast, replaces);
    }

    /// Hides `toast`'s button once what it offered has run out (an Undo whose window ended),
    /// while the toast stays to be read: libadwaita keeps a hovered or focused toast up past
    /// its own timeout. When the button held the keyboard focus (Tab reaches it), GTK would
    /// move the focus on to the window's first button, so it goes back to the list, whose keys
    /// (`z` among them) keep working.
    pub fn retire_toast_button(&self, toast: &adw::Toast) {
        let focus = self
            .window()
            .and_then(|window| gtk4::prelude::GtkWindowExt::focus(window.window()))
            .filter(|focus| focus.is_mapped());
        toast.set_button_label(None::<&str>);
        if focus.is_some_and(|focus| !focus.is_mapped())
            && let Some(list) = self.list()
        {
            list.take_focus();
        }
    }

    /// Shows `toast` in the main window; with `replaces`, it takes the last action's toast's
    /// place (M6: the outbox's Undo-send toast is the last action's too).
    pub fn show_toast(&self, toast: &adw::Toast, replaces: bool) {
        let Some(window) = self.window() else {
            return;
        };
        if replaces && let Some(previous) = self.toast.take() {
            previous.dismiss();
        }
        window.add_toast(toast.clone());
        if replaces {
            self.toast.replace(Some(toast.clone()));
        }
    }

    /// The reader showed message bodies of the selected message's conversation (ML-057): the
    /// unread ones are read now, or in the Unread view once the selection leaves the message, or
    /// when a hidden reader is shown ([`MARK_READ_ON_OPEN`]).
    fn messages_opened(&self, opened: &Opened) {
        if !self.mark_read_on_open.get() || self.reader_shows.get() != Some(opened.selected) {
            return;
        }
        let targets: Vec<Target> = opened
            .messages
            .iter()
            .filter(|message| !message.flags.is_seen())
            .map(|message| Target {
                id: message.id,
                folder: message.folder,
                flags: message.flags,
            })
            .collect();
        if targets.is_empty() {
            return;
        }
        let visible = self
            .reader()
            .is_some_and(|reader| reader.widget().is_mapped());
        if visible {
            self.read_opened(opened.selected, targets);
        } else {
            self.read_when_shown.borrow_mut().extend(targets);
        }
    }

    /// The reader came on screen (one pane at a time): the messages it showed are read now.
    fn reader_mapped(&self) {
        let waiting = self.read_when_shown.take();
        if let Some(selected) = self.reader_shows.get()
            && !waiting.is_empty()
        {
            self.read_opened(selected, waiting);
        }
    }

    fn read_opened(&self, selected: MessageId, targets: Vec<Target>) {
        let (Some(list), Some(triage)) = (self.list(), self.triage()) else {
            return;
        };
        if list.filter() == ViewFilter::Unread {
            let mut leave = self.read_on_leave.borrow_mut();
            leave.0 = Some(selected);
            leave.1.extend(targets);
        } else {
            triage.queue(Triage::Read(true), targets, Origin::Opened);
        }
    }

    /// The selection left the message shown in the Unread view: what it opened is read now.
    fn leave_opened(&self, now: Option<MessageId>) {
        self.read_when_shown.borrow_mut().clear();
        let opened_for = self.read_on_leave.borrow().0;
        if now.is_some() && now == opened_for {
            return;
        }
        let (_, targets) = self.read_on_leave.replace((None, Vec::new()));
        if !targets.is_empty()
            && let Some(triage) = self.triage()
        {
            triage.queue(Triage::Read(true), targets, Origin::Opened);
        }
    }

    /// Starts the engine on the open store and attaches it to the app's link. Once
    /// `accounts.toml` has been read, the engine gets its accounts and syncs them.
    pub fn start_engine(self: &Rc<Self>, options: &EngineOptions) {
        if self.engine_service.borrow().is_some() || self.quitting.get() {
            return;
        }
        let (Some(store), Some(blobs)) = (self.mailbox.shared_store(), self.mailbox.blobs()) else {
            tracing::warn!("the engine needs the store, which isn't open");
            return;
        };
        let engine = match engine::start(
            &self.config.app_id,
            &self.config.dirs,
            store,
            blobs,
            options,
            self.microsoft_client_id(),
        ) {
            Ok(engine) => engine,
            Err(error) => {
                tracing::error!("the engine could not start: {error}");
                return;
            }
        };
        self.engine.attach(engine.commands(), engine.events());
        self.engine_service.replace(Some(engine));
        tracing::info!("engine started");
        self.send_storage();
        self.send_accounts();
    }

    /// Hands `config.toml`'s `[storage]` to the engine this application started, once the file
    /// has been read: the disk cap is enforced as soon as it arrives.
    fn send_storage(&self) {
        let Some(prefs) = self.preferences().filter(|prefs| prefs.is_loaded()) else {
            return;
        };
        if self.engine_service.borrow().is_none() {
            return;
        }
        let storage = prefs.config().storage;
        if self.engine.send(Command::Storage { storage }).is_err() {
            tracing::warn!("the engine stopped listening");
        }
    }

    /// Hands the Microsoft client ID in use to the engine this application started.
    fn send_microsoft_client(&self) {
        if self.engine_service.borrow().is_none() {
            return;
        }
        let client_id = self.microsoft_client_id();
        if self
            .engine
            .send(Command::MicrosoftClient { client_id })
            .is_err()
        {
            tracing::warn!("the engine stopped listening");
        }
    }

    /// Reads `layout.toml` off the GTK thread; the first window waits up to `SETTINGS_WAIT`
    /// for it, so its panes start at the widths they were dragged to.
    fn read_layout(self: &Rc<Self>) {
        let path = self.config.dirs.layout_file();
        let weak = Rc::downgrade(self);
        let (sender, receiver) = async_channel::bounded(1);
        glib::spawn_future_local(async move {
            let layout = gio::spawn_blocking(move || sealwax_infrastructure::layout::read(&path))
                .await
                .unwrap_or_default();
            if let Some(state) = weak.upgrade() {
                state.apply_layout(layout);
            }
            let _ = sender.send(()).await;
        });
        self.hold_first_window(async move {
            if mailbox::with_timeout(receiver.recv(), SETTINGS_WAIT)
                .await
                .is_none()
            {
                tracing::debug!("the first window stopped waiting for its layout");
            }
        });
    }

    /// The remembered layout on the window and in the sidebar's model.
    fn apply_layout(&self, layout: Layout) {
        self.mailbox.set_account_order(&layout.account_order);
        self.mailbox
            .set_collapsed(layout.collapsed.iter().cloned().collect());
        self.mailbox
            .set_more_open(layout.more_open.iter().cloned().collect());
        self.mailbox
            .set_folded(layout.folded.clone().into_iter().collect());
        self.mailbox.set_view(layout.view.clone());
        if let Some(window) = self.window() {
            window.set_pane_widths(
                layout
                    .sidebar_width
                    .map_or(window::SIDEBAR_WIDTH, f64::from),
                layout.list_width.map_or(window::LIST_WIDTH, f64::from),
            );
            window.set_sidebar_hidden(layout.sidebar_hidden);
            self.apply_reader_hidden(&window, layout.reader_hidden);
        }
        if let Some(list) = self.list() {
            list.set_group_by(layout.group_by);
        }
        self.layout.replace(Some(layout));
        self.refresh_commands();
        crate::saved_searches::show(self);
    }

    /// The remembered reading pane on the window, with the menu's check mark.
    fn apply_reader_hidden(&self, window: &Window, hidden: bool) {
        window.set_reader_hidden(hidden);
        if let Some(actions) = self.win_actions.borrow().as_ref() {
            actions.set_toggle_state(ActionId::ToggleReadingPane, !hidden);
        }
    }

    /// Changes the remembered layout with `change` and writes it off the GTK thread.
    fn change_layout(&self, change: impl FnOnce(&mut Layout)) {
        let mut layout = self.layout.borrow().clone().unwrap_or_default();
        change(&mut layout);
        self.mailbox.set_account_order(&layout.account_order);
        self.mailbox
            .set_collapsed(layout.collapsed.iter().cloned().collect());
        self.mailbox
            .set_more_open(layout.more_open.iter().cloned().collect());
        self.mailbox
            .set_folded(layout.folded.clone().into_iter().collect());
        self.mailbox.set_view(layout.view.clone());
        self.layout.replace(Some(layout.clone()));
        let Some(first) = self.layout_writes.borrow_mut().offer(layout) else {
            return;
        };
        let writes = self.layout_writes.clone();
        let path = self.config.dirs.layout_file();
        glib::spawn_future_local(async move {
            let mut next = Some(first);
            while let Some(layout) = next {
                let path = path.clone();
                let written = gio::spawn_blocking(move || {
                    sealwax_infrastructure::layout::write(&path, &layout)
                })
                .await;
                if let Ok(Err(error)) = written {
                    tracing::warn!(%error, "the window's layout can't be saved");
                }
                next = writes.borrow_mut().finished();
            }
        });
    }

    /// The window's dragged widths, folded accounts and the view it shows go into the
    /// remembered layout.
    fn remember_layout(self: &Rc<Self>, window: &Window) {
        let weak = Rc::downgrade(self);
        window.connect_folder_selected(move |_, key| {
            let Some(state) = weak.upgrade() else {
                return;
            };
            // Before layout.toml is read, writing it would drop what it holds.
            let Some(remembered) = state
                .layout
                .borrow()
                .as_ref()
                .map(|layout| layout.view.clone())
            else {
                return;
            };
            let view = state.mailbox.view_of_key(key);
            if view != remembered {
                state.change_layout(|layout| layout.view = view);
            }
        });
        if let Some(layout) = self.layout.borrow().as_ref() {
            window.set_pane_widths(
                layout
                    .sidebar_width
                    .map_or(window::SIDEBAR_WIDTH, f64::from),
                layout.list_width.map_or(window::LIST_WIDTH, f64::from),
            );
            window.set_sidebar_hidden(layout.sidebar_hidden);
            self.apply_reader_hidden(window, layout.reader_hidden);
        }
        if let (Some(list), Some(by)) = (
            self.list(),
            self.layout.borrow().as_ref().map(|layout| layout.group_by),
        ) {
            list.set_group_by(by);
        }
        let weak = Rc::downgrade(self);
        window.connect_pane_widths(move |sidebar, list| {
            if let Some(state) = weak.upgrade() {
                state.change_layout(|layout| {
                    let width = |width: f64, default: f64| {
                        (width != default).then_some(width.round() as u32)
                    };
                    layout.sidebar_width = width(sidebar, window::SIDEBAR_WIDTH);
                    layout.list_width = width(list, window::LIST_WIDTH);
                });
            }
        });
        let weak = Rc::downgrade(self);
        window
            .sidebar()
            .connect_collapsed(move |account, collapsed| {
                let Some(state) = weak.upgrade() else {
                    return;
                };
                if let Some(key) = state.settings_key(account) {
                    state.change_layout(|layout| {
                        layout.set_collapsed(&key, collapsed);
                    });
                }
            });
        let weak = Rc::downgrade(self);
        window.sidebar().connect_more(move |account, open| {
            let Some(state) = weak.upgrade() else {
                return;
            };
            if let Some(key) = state.settings_key(account) {
                state.change_layout(|layout| {
                    layout.set_more_open(&key, open);
                });
            }
        });
        let weak = Rc::downgrade(self);
        window.sidebar().connect_folded(move |folder, folded| {
            let Some(state) = weak.upgrade() else {
                return;
            };
            let Some(ViewScope::Folder(id)) = state.mailbox.scope_for_key(folder) else {
                return;
            };
            let Some(folder) = state.mailbox.folder(id) else {
                return;
            };
            let key = state
                .mailbox
                .accounts()
                .into_iter()
                .find(|known| known.id == folder.account)
                .and_then(|known| known.key);
            if let Some(key) = key {
                state.change_layout(|layout| {
                    layout.set_folded(&key, &folder.name, folded);
                });
            }
        });
    }

    /// A folder renamed in Sealwax: its fold and its subfolders' follow it in the remembered
    /// layout, so the sidebar shows them as the user left them.
    pub(crate) fn folder_renamed(
        &self,
        account: AccountId,
        old: &str,
        new: &str,
        delimiter: Option<char>,
    ) {
        let key = self
            .mailbox
            .accounts()
            .into_iter()
            .find(|known| known.id == account)
            .and_then(|known| known.key);
        let Some(key) = key else {
            return;
        };
        self.change_layout(|layout| {
            layout.rename_folded(&key, old, new, delimiter);
            layout.rename_searched(&key, old, new, delimiter);
        });
    }

    /// Remove Account and Edit Account are available while there is an account to offer.
    fn update_account_commands(&self) {
        if let Some(actions) = self.win_actions.borrow().as_ref() {
            actions.set_available(
                ActionId::RemoveAccount,
                !self.removable_accounts().is_empty(),
            );
            actions.set_available(ActionId::EditAccount, !self.editable_accounts().is_empty());
            actions.set_available(
                ActionId::EditSignature,
                crate::signature_form::applies(self),
            );
        }
    }

    /// The accounts Edit Account offers: those both `accounts.toml` and the store list, with
    /// their label and colour as the file has them, in the sidebar's order.
    fn editable_accounts(&self) -> Vec<Editable> {
        let listed = self
            .preferences()
            .map(|prefs| prefs.accounts())
            .unwrap_or_default();
        self.mailbox
            .sidebar_accounts()
            .iter()
            .filter_map(|account| {
                let key = account.key.as_ref()?;
                let settings = listed.iter().find(|settings| &settings.key == key)?;
                Some(Editable {
                    key: key.clone(),
                    address: settings.address.clone(),
                    label: settings.label.clone(),
                    color: settings.color,
                    first_sync: settings.first_sync,
                    pop3: matches!(
                        settings.receive,
                        sealwax_domain::account::Receive::Pop3(_)
                    ),
                })
            })
            .collect()
    }

    /// The `accounts.toml` key of the account the sidebar calls `sidebar_key` (`account-2`).
    fn settings_key(&self, sidebar_key: &str) -> Option<AccountKey> {
        let id = mailbox::account_for_key(sidebar_key)?;
        self.mailbox
            .accounts()
            .into_iter()
            .find(|known| known.id == id)
            .and_then(|known| known.key)
    }

    /// Edit Account, at `account` when it is one the dialog offers, else at the first.
    fn edit_account(&self, account: Option<AccountId>) {
        let Some(window) = self.window() else {
            return;
        };
        let accounts = self.editable_accounts();
        let key = account.and_then(|id| {
            self.mailbox
                .accounts()
                .into_iter()
                .find(|known| known.id == id)
                .and_then(|known| known.key)
        });
        let chosen = accounts
            .iter()
            .position(|editable| Some(&editable.key) == key.as_ref())
            .unwrap_or_default();
        setup::edit::open(&window, &self.engine, accounts, chosen);
    }

    /// The accounts Remove Account offers: those `accounts.toml` lists, so not the local
    /// accounts of fixtures and self-tests.
    fn removable_accounts(&self) -> Vec<Removable> {
        let known = self.mailbox.accounts();
        let listed = self
            .preferences()
            .map(|prefs| prefs.accounts())
            .unwrap_or_default();
        known
            .iter()
            .filter_map(|account| {
                Some(Removable {
                    key: account.key.clone()?,
                    name: account.name.clone(),
                    address: account.address.clone(),
                    pop3: pop3::receives_by_pop3(account.id, &known, &listed),
                })
            })
            .collect()
    }

    /// Hands the accounts from `accounts.toml` to the engine this application started. Their
    /// states come from the engine: an account whose sync starts or restarts reports syncing,
    /// and one already running keeps its state (M3: `Accounts` no longer syncs every account
    /// again).
    fn send_accounts(&self) {
        if !self.accounts_read.get() || self.engine_service.borrow().is_none() {
            return;
        }
        let Some(prefs) = self.preferences() else {
            return;
        };
        let accounts = prefs.accounts();
        if self.engine.send(Command::Accounts { accounts }).is_err() {
            tracing::warn!("the engine stopped listening");
        }
    }

    /// Stops the engine before the store closes: its connections end and its writes finish.
    fn stop_engine(&self) {
        self.engine_events.take();
        let Some(engine) = self.engine_service.take() else {
            return;
        };
        self.engine.detach();
        let started = Instant::now();
        engine.stop();
        tracing::info!(
            ms = started.elapsed().as_secs_f64() * 1000.0,
            "engine stopped"
        );
    }

    /// The engine without a first frame (ML-084). When Sealwax starts with no main window
    /// (`--background`, or a `mailto:` link or `--compose` opening a composer alone), the
    /// engine starts once the store is open and the settings are read, with the watch on resume
    /// and the network, so mail syncs and notifications come without a window. A main window
    /// shown later finds it running and never starts a second one.
    pub fn start_engine_without_window(self: &Rc<Self>) {
        let Some(options) = self.config.engine.clone() else {
            return;
        };
        if self.engine_service.borrow().is_some() || self.engine_pending.replace(true) {
            return;
        }
        let ready = self.mailbox.wait_ready();
        let prefs = self.preferences();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            ready.await;
            if let Some(prefs) = prefs {
                prefs.ready(ENGINE_SETTINGS_WAIT).await;
            }
            let Some(state) = weak.upgrade() else {
                return;
            };
            state.engine_pending.set(false);
            if state.engine_service.borrow().is_some() {
                return;
            }
            state.start_engine(&options);
            state.watch_desktop();
            if state.engine_service.borrow().is_some() {
                let accounts = state
                    .preferences()
                    .filter(|_| state.accounts_read.get())
                    .map_or(0, |prefs| prefs.accounts().len());
                tracing::info!(
                    ms = state.launched.elapsed().as_secs_f64() * 1000.0,
                    accounts,
                    accounts_sent = state.accounts_read.get(),
                    "engine started without a window"
                );
            }
        });
    }

    /// The main window closed (into background mode, or before Quit): what only it used goes
    /// with it, so the window, its list and its reader are freed (their views back in the
    /// reader's pool) and a window built again costs no more memory. A message the reader left
    /// to be marked read on leaving is left now.
    fn main_window_closed(&self) {
        self.leave_opened(None);
        self.window.replace(None);
        self.list.replace(None);
        self.reader.replace(None);
        self.reader_shows.set(None);
        self.toast.replace(None);
        self.win_actions.replace(None);
    }

    /// Runs `hook` once `window` has painted its first frame: the first window's with
    /// [`Self::run_after_first_frame`], a window built later (from background mode) after its
    /// own, so its first frame waits for nothing it doesn't show.
    fn run_after_window_frame(&self, window: &Window, hook: impl FnOnce() + 'static) {
        if self.first_frame.get().is_none() {
            self.run_after_first_frame(hook);
            return;
        }
        let hook: Rc<RefCell<Option<Hook>>> = Rc::new(RefCell::new(Some(Box::new(hook))));
        let mapped: Rc<RefCell<Option<glib::SignalHandlerId>>> = Rc::default();
        let handler = window.window().connect_map(glib::clone!(
            #[strong]
            mapped,
            move |window| {
                if let Some(handler) = mapped.take() {
                    window.disconnect(handler);
                }
                let Some(clock) = window.frame_clock() else {
                    if let Some(hook) = hook.take() {
                        hook();
                    }
                    return;
                };
                let painted: Rc<RefCell<Option<glib::SignalHandlerId>>> = Rc::default();
                let hook = hook.clone();
                let handler = clock.connect_after_paint(glib::clone!(
                    #[strong]
                    painted,
                    move |clock| {
                        if let Some(handler) = painted.take() {
                            clock.disconnect(handler);
                        }
                        if let Some(hook) = hook.take() {
                            glib::idle_add_local_once(hook);
                        }
                    }
                ));
                painted.replace(Some(handler));
            }
        ));
        mapped.replace(Some(handler));
    }

    /// Runs `hook` once the first window's first frame is painted, or at once if it already is.
    pub(crate) fn run_after_first_frame(&self, hook: impl FnOnce() + 'static) {
        if self.first_frame.get().is_some() {
            hook();
        } else {
            self.after_first_frame.borrow_mut().push(Box::new(hook));
        }
    }

    /// The reader (ML-027) shows the list's selection, with its place in the list ("n of N")
    /// and previous and next. Clearing goes reader first, then the window: the other order
    /// moves GTK's focus through a view already back in the pool.
    fn install_reader(self: &Rc<Self>, window: &Window, list: &MessageList, keymap: &Keymap) {
        let Some(theme) = self.theme() else {
            return;
        };
        let source: Rc<dyn MessageSource> = self.mailbox.clone();
        let reader = Reader::new(source, theme, keymap, &self.config.dirs.cache);
        if let Some(prefs) = self.preferences() {
            reader.set_conversation_order(prefs.config().reader.conversation_order);
            reader.set_default_reply(prefs.config().reader.reply);
        }
        reader.connect_engine(&self.engine);
        reader.prewarm();
        window.set_reader_toolbar(&reader.toolbar());
        // The batch page stands in for the reader: the Reader scope's keys work there too.
        reader
            .keys()
            .attach(&window.batch_page().widget, gtk4::PropagationPhase::Bubble);

        let weak = Rc::downgrade(self);
        list.connect_message_selected(move |id| {
            let Some(state) = weak.upgrade() else {
                return;
            };
            let (Some(reader), Some(target)) = (state.reader(), state.window()) else {
                return;
            };
            if state.reader_shows.replace(Some(id)).is_none() {
                target.set_reader(&reader.widget());
            }
            reader.show_next(id);
            state.update_position();
        });
        let weak = Rc::downgrade(self);
        list.connect_reloaded(move || {
            if let Some(state) = weak.upgrade() {
                state.update_position();
            }
        });
        let weak = Rc::downgrade(self);
        list.connect_selection_cleared(move || {
            let Some(state) = weak.upgrade() else {
                return;
            };
            if state.reader_shows.take().is_some() {
                if let Some(reader) = state.reader() {
                    reader.clear();
                    reader.set_position(None);
                }
                if let Some(target) = state.window() {
                    target.clear_reader();
                }
            }
        });
        if let Some(id) = list.selected() {
            self.reader_shows.set(Some(id));
            window.set_reader(&reader.widget());
            reader.show(id);
        }
        let weak = Rc::downgrade(self);
        reader.connect_previous(move || {
            if let Some(list) = weak.upgrade().and_then(|state| state.list()) {
                list.select_previous();
            }
        });
        let weak = Rc::downgrade(self);
        reader.connect_next(move || {
            if let Some(list) = weak.upgrade().and_then(|state| state.list()) {
                list.select_next();
            }
        });
        let weak = Rc::downgrade(self);
        reader.connect_opened(move |opened| {
            if let Some(state) = weak.upgrade() {
                state.messages_opened(opened);
            }
        });
        let weak = Rc::downgrade(self);
        reader.widget().connect_map(move |_| {
            if let Some(state) = weak.upgrade() {
                state.reader_mapped();
            }
        });
        if !self.reader_listening.replace(true) {
            let weak = Rc::downgrade(self);
            self.mailbox.connect_event(move |event| {
                if let Some(state) = weak.upgrade() {
                    crate::part_cache::forget(&event.removed);
                    state.update_position();
                    if let Some(reader) = state.reader() {
                        reader.store_changed(event);
                    }
                }
            });
        }
        if let Some(actions) = self.win_actions.borrow().as_ref() {
            crate::reader::commands::connect(actions, &reader);
        }
        compose_actions::connect_reader(&reader, window);
        crate::unsubscribe::connect_reader(self, &reader);
        self.reader.replace(Some(reader));
        crate::open_with::apply(self);
        self.refresh_commands();
    }

    /// "n of N" for the message the reader shows; new mail above it moves it.
    fn update_position(&self) {
        let (Some(reader), Some(list), Some(id)) =
            (self.reader(), self.list(), self.reader_shows.get())
        else {
            return;
        };
        let position = list.position(id).map(|(n, total)| Position {
            index: n.saturating_sub(1),
            total,
        });
        reader.set_position(position);
    }

    /// The store's accounts and folders in the window's sidebar; with no account, the first
    /// window waits no longer for rows.
    fn fill_sidebar(&self, window: &Window, list: &MessageList) {
        if let Some(error) = self.mailbox.error()
            && !self.store_warned.replace(true)
        {
            window.add_toast(crate::window::plain_toast(&tr!(
                "app-store-not-opened",
                error = error.as_str()
            )));
        }
        let model = self.mailbox.sidebar_model();
        let was_welcome = window.is_welcome();
        let has_accounts = !model.accounts.is_empty();
        if !has_accounts {
            self.first_rows.open();
        }
        window.set_sidebar(model);
        list.refresh_heading();
        // `install_list` runs while the window's content stack is still on `welcome`, so GTK
        // ignores its initial focus request. Put focus in the list as soon as the mail view
        // becomes active, without stealing it from an open dialog or composer.
        if was_welcome
            && has_accounts
            && window.window().visible_dialog().is_none()
            && composer::focused(window.window()).is_none()
        {
            GtkWindowExt::set_focus(window.window(), Some(list.list_view()));
        }
    }

    /// Whether a message is selected, for the commands that act on one.
    fn set_has_selection(&self, has_selection: bool) {
        if let Some(actions) = self.win_actions.borrow().as_ref() {
            actions.set_has_selection(has_selection);
        }
    }

    /// Preferences and Customize Shortcuts: the file, created with its defaults when missing,
    /// in the default text editor; the outcome as a toast.
    fn open_settings(&self, file: SettingsFile) {
        let (Some(prefs), Some(window)) = (self.preferences(), self.window()) else {
            return;
        };
        let path = prefs.path(file);
        glib::spawn_future_local(async move {
            let message = preferences::open_in_editor(window.window(), path, file).await;
            window.add_toast(crate::window::plain_toast(&message));
        });
    }

    fn show_shortcuts(self: &Rc<Self>) {
        let (Some(prefs), Some(window)) = (self.preferences(), self.window()) else {
            return;
        };
        let state = self.clone();
        shortcuts::present(window.window(), &prefs.keymap(), &move |id| {
            state.is_available(id)
        });
    }

    /// The window, built on the first request.
    fn window_or_new(self: &Rc<Self>, app: &SealwaxApplication) -> Window {
        if let Some(window) = self.window() {
            return window;
        }
        let window = Window::new(app.upcast_ref(), self.config.tiling);
        // Known to the state before its handlers are installed: they look it up there.
        self.window.replace(Some(window.clone()));
        self.install_window(app, &window);
        composer::keep_drafts_on_close(window.window());
        self.remember_layout(&window);
        self.update_banner();
        window
    }

    /// Shows the window. The first time, after the gate (if any), with the first frame logged.
    fn present(self: &Rc<Self>, window: &Window) {
        self.activations.set(self.activations.get() + 1);
        // The window is the application's from here on and keeps it running.
        self.unasked.take();
        if window.window().is_visible() {
            window.present();
            return;
        }
        match self.present_gate.take() {
            Some(gate) => {
                let state = self.clone();
                let window = window.clone();
                glib::spawn_future_local(async move {
                    gate.await;
                    state.show(&window);
                });
            }
            None => self.show(window),
        }
    }

    fn show(&self, window: &Window) {
        self.hidden.take();
        if let Some(started) = self.started.take() {
            let exec_ns = std::env::var(config::EXEC_NS_ENV)
                .ok()
                .and_then(|value| value.parse::<i64>().ok());
            if std::env::var_os(config::START_FULLSCREEN_ENV).is_some_and(|value| value == "1") {
                window.window().fullscreen();
            }
            log_first_frame(
                window.window(),
                started,
                exec_ns,
                self.first_frame.clone(),
                self.after_first_frame.clone(),
            );
        }
        window.present();
        if let Some(hook) = self.on_first_window.take() {
            hook(window.clone());
        }
    }
}

/// A `mailto:` link to write a message from (PRD C8): its safe fields go to a composer window
/// (`domain::mailto` drops `attach` and the rest); only the request's kind is logged.
fn compose(app: &SealwaxApplication, uri: &str) {
    match mailto::parse(uri) {
        Ok(mailto) => composer::open(app, ComposeRequest::Mailto(mailto)),
        Err(error) => tracing::warn!("{error}"),
    }
}

/// The rows' quick actions' tooltips, with their keys.
/// The tooltips of a row's quick actions and of its dot (Mark as Read or Unread), with keys.
fn quick_tooltips(keymap: &Keymap) -> Vec<(ActionId, String)> {
    Quick::ALL
        .into_iter()
        .map(Quick::action)
        .chain([ActionId::MarkRead, ActionId::MarkUnread])
        .map(|id| (id, reader::tooltip(keymap, id, &id.title(), None)))
        .collect()
}

/// A folder identifies its account. In All Inboxes only a single message gives a clear target.
fn move_account_key(
    list: &MessageList,
    targets: &[Target],
    folders: &[sealwax_domain::model::Folder],
) -> Option<String> {
    let selected = match targets {
        [target] => Some(target.folder),
        _ => None,
    };
    compose_actions::compose_account(list.scope(), selected, folders).map(mailbox::account_key)
}

/// The selected messages whose rows are loaded.
/// What the mail commands act on now: the selected group's mail, or the selected messages
/// whose rows are loaded.
fn loaded_targets(list: &MessageList) -> Vec<Target> {
    if list.selected_group().is_some() {
        return list.group_targets().unwrap_or_default();
    }
    list.selected_positions()
        .into_iter()
        .filter_map(|position| list.target_at(position))
        .collect()
}

/// The selection moves on past what a command takes out of the view: to the next group for a
/// group's mail, else past the messages.
fn advance(list: &MessageList, targets: &[Target]) {
    if list.selected_group().is_some() {
        list.advance_group();
    } else {
        let ids: Vec<MessageId> = targets.iter().map(|target| target.id).collect();
        list.advance_after(&ids);
    }
}

/// Resolves once both futures have, polling them together.
async fn both(first: impl Future<Output = ()>, second: impl Future<Output = ()>) {
    let mut first = Box::pin(first);
    let mut second = Box::pin(second);
    let (mut first_done, mut second_done) = (false, false);
    std::future::poll_fn(|context| {
        first_done = first_done || first.as_mut().poll(context).is_ready();
        second_done = second_done || second.as_mut().poll(context).is_ready();
        if first_done && second_done {
            std::task::Poll::Ready(())
        } else {
            std::task::Poll::Pending
        }
    })
    .await;
}

/// Logs `first-frame <ms since process start>` after the first paint that follows `window`
/// mapping, and records when it was. The CI smoke run greps for it.
fn log_first_frame(
    window: &adw::ApplicationWindow,
    started: Instant,
    exec_ns: Option<i64>,
    painted: Rc<Cell<Option<Instant>>>,
    after: Rc<RefCell<Vec<Hook>>>,
) {
    let on_map = Rc::new(RefCell::new(None));
    let handler = window.connect_map(glib::clone!(
        #[strong]
        on_map,
        move |window| {
            if let Some(handler) = on_map.take() {
                window.disconnect(handler);
            }
            let Some(clock) = window.frame_clock() else {
                tracing::warn!("mapped window has no frame clock; first-frame not measured");
                return;
            };
            let on_paint = Rc::new(RefCell::new(None));
            let painted = painted.clone();
            let after = after.clone();
            let handler = clock.connect_after_paint(glib::clone!(
                #[strong]
                on_paint,
                move |clock| {
                    if let Some(handler) = on_paint.take() {
                        clock.disconnect(handler);
                    }
                    painted.set(Some(Instant::now()));
                    let ms = started.elapsed().as_secs_f64() * 1000.0;
                    tracing::info!("first-frame {ms:.1}");
                    if let Some(exec_ns) = exec_ns {
                        let since = (glib::monotonic_time() * 1000 - exec_ns) as f64 / 1e6;
                        tracing::info!("first-frame-from-exec {since:.1}");
                    }
                    let hooks = std::mem::take(&mut *after.borrow_mut());
                    if !hooks.is_empty() {
                        glib::idle_add_local_once(move || {
                            for hook in hooks {
                                hook();
                            }
                        });
                    }
                }
            ));
            on_paint.replace(Some(handler));
        }
    ));
    on_map.replace(Some(handler));
}
