//! The composer (M6, ML-067): a card for each draft, docked at the main window's bottom right
//! as Gmail's composer (the user's UI tweak, 2026-10-08; a window of its own for each draft
//! since M6's start). [`open`] is the one way in: the main window's Compose, Reply, Reply All,
//! Forward and Edit Draft, the quick reply's expansion, `mailto:` links, and drafts reopened
//! after a restart or an Undo send. With no main window shown it shows one first.
//!
//! Everything a card needs from outside goes through [`backend::Backend`]: the store's
//! ([`use_store`], at startup; a self-test build may pick its in-memory stand-in). Quit, and the
//! main window closing, save every open draft and quick reply first and ask when one can't be
//! ([`ready_to_leave`]); a signal's Quit doesn't ask ([`save_all`]).

pub(crate) mod attachments;
pub(crate) mod backend;
pub(crate) mod card;
pub mod editor;
mod js;
pub(crate) mod recipients;
#[cfg(feature = "test-hooks")]
pub mod stand_in;
pub(crate) mod store_backend;

use crate::application::SealwaxApplication;
use crate::test_hooks::{self, Log};
use backend::Backend;
#[cfg(feature = "test-hooks")]
pub use card::Ending;
pub(crate) use card::{Composer, Held, Unkept};
#[cfg(feature = "test-hooks")]
use stand_in::StandIn;
use gtk4 as gtk;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_domain::compose::ReplyKind;
use sealwax_domain::mailto::Mailto;
use sealwax_domain::model::{AccountId, DraftId, MessageId};
use std::cell::{Cell, RefCell};
use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;
use store_backend::StoreBackend;

/// What a composer starts from.
#[derive(Clone)]
pub enum ComposeRequest {
    /// A new message from `account`: the one the list shows, or the first account.
    New { account: Option<AccountId> },
    /// A reply, reply all or forward of a stored message.
    Reply { message: MessageId, kind: ReplyKind },
    /// A reply to `message` that starts with what the quick reply under its conversation holds
    /// (ML-068): plain text, typed by the user. `kind` is Reply, or Reply All when Reply answers
    /// everyone (`[reader] reply = "all"`, issue #8).
    QuickReply {
        message: MessageId,
        text: String,
        kind: ReplyKind,
    },
    /// A `mailto:` link (PRD C8): its safe fields only (`domain::mailto`).
    Mailto(Mailto),
    /// A draft the store keeps: reopened after a restart, after Undo send, or after a send
    /// failed.
    Draft(DraftId),
    /// A message in a Drafts folder, written in Sealwax or elsewhere (Edit Draft).
    ServerDraft(MessageId),
    /// A new message with these messages attached whole (Forward as Attachment).
    ForwardAsAttachment(Vec<MessageId>),
}

/// The request's kind only: what it carries is the user's mail.
impl fmt::Debug for ComposeRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ComposeRequest::New { account } => write!(f, "New({account:?})"),
            ComposeRequest::Reply { message, kind } => write!(f, "Reply({message}, {kind:?})"),
            ComposeRequest::QuickReply { message, kind, .. } => {
                write!(f, "QuickReply({message}, {kind:?})")
            }
            ComposeRequest::Mailto(_) => f.write_str("Mailto"),
            ComposeRequest::Draft(draft) => write!(f, "Draft({draft})"),
            ComposeRequest::ServerDraft(message) => write!(f, "ServerDraft({message})"),
            ComposeRequest::ForwardAsAttachment(messages) => {
                write!(f, "ForwardAsAttachment({})", messages.len())
            }
        }
    }
}

/// How long Quit and the closing window wait for the open drafts to be saved before they ask
/// whether to go anyway; a Quit that can't ask goes.
pub(crate) const SAVE_ON_QUIT: Duration = Duration::from_secs(3);

thread_local! {
    static REQUESTS: Log<ComposeRequest> = const { Log::new() };
    static OPEN: RefCell<Vec<Composer>> = const { RefCell::new(Vec::new()) };
    static BACKEND: RefCell<Option<Rc<dyn Backend>>> = const { RefCell::new(None) };
    #[cfg(feature = "test-hooks")]
    static STAND_IN: RefCell<Option<Rc<StandIn>>> = const { RefCell::new(None) };
    static STORE: RefCell<Option<Rc<StoreBackend>>> = const { RefCell::new(None) };
    #[cfg(feature = "test-hooks")]
    static CHOOSER: RefCell<Option<Vec<PathBuf>>> = const { RefCell::new(None) };
    static KEYS_FOLLOWED: Cell<bool> = const { Cell::new(false) };
    /// [`ready_to_leave`] is at it.
    static LEAVING: Cell<bool> = const { Cell::new(false) };
    /// The cards as they are while they are kept before the window or Sealwax goes.
    static HELD: RefCell<Vec<Held>> = const { RefCell::new(Vec::new()) };
}

/// Opens a composer card for `request` in the main window, shown first if it isn't, and puts
/// the keyboard focus in it. The card shows at once; the backend fills it.
pub(crate) fn open(app: &SealwaxApplication, request: ComposeRequest) {
    open_card(app, request, true);
}

fn open_card(app: &SealwaxApplication, request: ComposeRequest, focus: bool) {
    tracing::info!(kind = ?request, "compose requested");
    if test_hooks::recording() {
        REQUESTS.with(|requests| requests.push(request.clone()));
    }
    follow_keys(app);
    let state = app.state();
    let window = match state.window() {
        Some(window) => window,
        None => {
            state.show_main_window(app);
            let Some(window) = state.window() else {
                tracing::warn!("composer: no main window to dock in");
                return;
            };
            window
        }
    };
    if let Some(composer) = showing(&request) {
        composer.show(focus);
        return;
    }
    let backend = backend(app);
    let composer = Composer::open(app, window.dock(), backend, request, focus);
    OPEN.with(|open| open.borrow_mut().push(composer));
}

/// The card that already has the draft `request` asks for, or is getting it: a second card on it
/// would save its own text over this one's.
fn showing(request: &ComposeRequest) -> Option<Composer> {
    composers()
        .into_iter()
        .find(|composer| match request {
            ComposeRequest::Draft(id) => composer.id() == Some(*id),
            ComposeRequest::ServerDraft(message) => composer.getting() == Some(*message),
            _ => false,
        })
        .filter(|composer| !composer.is_closing())
}

/// Every request [`open`] was given while a self-test records (`test_hooks`), oldest first.
#[cfg(feature = "test-hooks")]
pub(crate) fn requests() -> Vec<ComposeRequest> {
    REQUESTS.with(Log::entries)
}

/// The composers open now, oldest first.
pub(crate) fn composers() -> Vec<Composer> {
    OPEN.with(|open| open.borrow().clone())
}

/// Whether a composer is open.
pub(crate) fn is_open() -> bool {
    OPEN.with(|open| !open.borrow().is_empty())
}

/// The composer holding the keyboard focus of `window`.
pub(crate) fn focused(window: &impl IsA<gtk::Window>) -> Option<Composer> {
    let focus = gtk::prelude::GtkWindowExt::focus(window.as_ref())?;
    composers()
        .into_iter()
        .find(|composer| composer.holds(&focus))
}

/// Makes `backend` the one new composers use (phase B: the store and the engine).
pub(crate) fn set_backend(backend: Rc<dyn Backend>) {
    BACKEND.with(|current| current.replace(Some(backend)));
}

/// The in-memory stand-in, when it is the backend in use.
#[cfg(feature = "test-hooks")]
pub fn stand_in() -> Option<Rc<StandIn>> {
    STAND_IN.with(|stand_in| stand_in.borrow().clone())
}

/// Makes the in-memory stand-in the backend (self-tests that check its records).
#[cfg(feature = "test-hooks")]
pub fn use_stand_in(app: &SealwaxApplication) -> Rc<StandIn> {
    let stand_in = StandIn::new(&app.state());
    STAND_IN.with(|current| current.replace(Some(stand_in.clone())));
    set_backend(stand_in.clone());
    stand_in
}

/// Makes the store's backend the one new composers use: the app does at startup.
pub(crate) fn use_store(app: &SealwaxApplication) -> Rc<StoreBackend> {
    let store = StoreBackend::new(&app.state());
    STORE.with(|current| current.replace(Some(store.clone())));
    set_backend(store.clone());
    store
}

/// The store's backend, when the app set it.
#[cfg(feature = "test-hooks")]
pub(crate) fn store_backend() -> Option<Rc<StoreBackend>> {
    STORE.with(|store| store.borrow().clone())
}

/// Reopens the drafts whose composers were open when Sealwax last stopped (a crash, a kill, a
/// logout): after the first frame, once the store is ready, open in the dock but leaving the
/// keyboard focus where it is. Drafts a composer shows already are left alone.
pub(crate) fn reopen_drafts(app: &SealwaxApplication) {
    let ready = app.state().mailbox().wait_ready();
    let app = app.downgrade();
    gtk4::glib::spawn_future_local(async move {
        ready.await;
        let Some(app) = app.upgrade() else {
            return;
        };
        let Some(store) = app.state().mailbox().shared_store() else {
            return;
        };
        let Ok(open_ids) = store.open_drafts().recv().await else {
            tracing::warn!("composer: the drafts left open couldn't be read");
            return;
        };
        let shown: Vec<DraftId> = composers().iter().filter_map(Composer::id).collect();
        let reopened: Vec<DraftId> = open_ids
            .into_iter()
            .filter(|id| !shown.contains(id))
            .collect();
        if !reopened.is_empty() {
            tracing::info!(
                drafts = reopened.len(),
                "composer: reopening drafts left open"
            );
        }
        for id in reopened {
            open_card(&app, ComposeRequest::Draft(id), false);
        }
    });
}

/// The backend in use. The quick reply prepares, saves and queues its replies through it too
/// (M6 phase B). Startup sets the store's ([`use_store`]); should anything ask first, it is
/// made then, so a draft never goes anywhere but the store (only a self-test picks the
/// in-memory stand-in, with [`use_stand_in`]).
pub(crate) fn backend(app: &SealwaxApplication) -> Rc<dyn Backend> {
    if let Some(backend) = BACKEND.with(|current| current.borrow().clone()) {
        return backend;
    }
    tracing::warn!("composer: a backend was asked for before startup set one; using the store");
    use_store(app)
}

/// Self-tests: the next Attach File… takes `paths` instead of asking the file chooser.
#[cfg(feature = "test-hooks")]
pub fn answer_chooser(paths: Vec<PathBuf>) {
    CHOOSER.with(|chooser| chooser.replace(Some(paths)));
}

#[cfg(feature = "test-hooks")]
fn chooser_answer() -> Option<Vec<PathBuf>> {
    CHOOSER.with(|chooser| chooser.take())
}

#[cfg(not(feature = "test-hooks"))]
fn chooser_answer() -> Option<Vec<PathBuf>> {
    None
}

/// Forgets a card that went.
fn forget(root: &gtk::Box) {
    OPEN.with(|open| open.borrow_mut().retain(|composer| composer.root() != root));
}

/// Whether something written may not be in the store yet: a card is open, or a quick reply's
/// last words aren't saved.
pub(crate) fn is_writing() -> bool {
    is_open() || crate::compose_actions::is_quick_unsaved()
}

/// What is about to go, with what is written in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leave {
    /// One card.
    Card,
    /// The main window.
    Window,
    /// Sealwax.
    Quit,
}

/// The user's answer when a draft couldn't be saved, or still isn't.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Stay,
    Retry,
    /// Go without it.
    Go,
}

/// Whether the window is closing, or Sealwax quitting, as far as the drafts go.
pub(crate) fn is_leaving() -> bool {
    LEAVING.get()
}

/// Lets nothing more reach any card until [`let_go`].
fn hold_all() {
    let held = composers().iter().map(Composer::hold).collect();
    HELD.with(|cards| cards.replace(held));
}

fn let_go() {
    drop(HELD.take());
}

/// Waits until every card and quick reply is saved, before `window` goes, and asks the user
/// when one can't be or it takes long. Whether to go on, with [`save_all`]: the cards take
/// nothing more then. If not, everything is as it was.
pub(crate) async fn ready_to_leave(window: &adw::ApplicationWindow, leave: Leave) -> bool {
    if LEAVING.replace(true) {
        return false;
    }
    let ready = loop {
        hold_all();
        match keep_or_ask(window, leave).await {
            Answer::Retry => {}
            answer => break answer == Answer::Go,
        }
    };
    if !ready {
        let_go();
    }
    LEAVING.set(false);
    ready
}

async fn keep_or_ask(window: &adw::ApplicationWindow, leave: Leave) -> Answer {
    enum Step {
        Kept(Result<(), Stuck>),
        Answered(Answer),
    }
    let (steps, next) = async_channel::unbounded();
    let kept = steps.clone();
    let keeping = glib::spawn_future_local(async move {
        let _ = kept.send(Step::Kept(keep_all().await)).await;
    });
    let step = match crate::mailbox::with_timeout(next.recv(), SAVE_ON_QUIT).await {
        Some(step) => step,
        None => {
            let dialog = still_saving(leave);
            dialog.connect_response(None, move |_, answer| {
                let _ = steps.try_send(Step::Answered(answered(answer)));
            });
            dialog.present(Some(window));
            let step = next.recv().await;
            dialog.force_close();
            step
        }
    };
    match step {
        Ok(Step::Kept(Ok(()))) => Answer::Go,
        Ok(Step::Kept(Err(Stuck { card, why }))) => {
            if let Some(card) = &card {
                card.show(true);
            }
            match why {
                // The card says which.
                Unkept::Files => Answer::Stay,
                Unkept::Draft => ask_unsaved(window, leave).await,
            }
        }
        Ok(Step::Answered(answer)) => {
            // The cards can be written in again; a save under way still ends.
            keeping.abort();
            answer
        }
        Err(_) => Answer::Stay,
    }
}

/// What keeps the window or Sealwax from going.
struct Stuck {
    /// `None` for a quick reply.
    card: Option<Composer>,
    why: Unkept,
}

/// Keeps what the cards and the quick replies hold, or the first that couldn't be.
async fn keep_all() -> Result<(), Stuck> {
    for card in composers() {
        if let Err(why) = card.keep().await {
            let card = Some(card);
            return Err(Stuck { card, why });
        }
    }
    // Again while there is more: a quick reply can be written in meanwhile.
    while crate::compose_actions::is_quick_unsaved() {
        if !crate::compose_actions::keep_quick_texts().await {
            return Err(Stuck {
                card: None,
                why: Unkept::Draft,
            });
        }
    }
    Ok(())
}

fn answered(response: &str) -> Answer {
    match response {
        "retry" => Answer::Retry,
        "go" => Answer::Go,
        _ => Answer::Stay,
    }
}

fn leave_anyway(dialog: &adw::AlertDialog, leave: Leave) {
    let label = match leave {
        Leave::Card => return,
        Leave::Window => tr!("composer-unsaved-close"),
        Leave::Quit => tr!("composer-unsaved-quit"),
    };
    dialog.add_response("go", &label);
    dialog.set_response_appearance("go", adw::ResponseAppearance::Destructive);
}

fn still_saving(leave: Leave) -> adw::AlertDialog {
    let dialog = adw::AlertDialog::builder()
        .heading(tr!("composer-saving-heading"))
        .body(tr!("composer-saving-body"))
        .default_response("stay")
        .close_response("stay")
        .build();
    dialog.set_widget_name("composer-saving-dialog");
    dialog.add_response("stay", &tr!("composer-saving-stay"));
    leave_anyway(&dialog, leave);
    dialog
}

/// Says that a draft couldn't be saved and is still where it was written.
pub(crate) async fn ask_unsaved(parent: &impl IsA<gtk::Widget>, leave: Leave) -> Answer {
    let dialog = adw::AlertDialog::builder()
        .heading(tr!("composer-unsaved-heading"))
        .body(tr!("composer-unsaved-body"))
        .default_response("stay")
        .close_response("stay")
        .build();
    dialog.set_widget_name("composer-unsaved-dialog");
    dialog.add_response("stay", &tr!("composer-unsaved-stay"));
    leave_anyway(&dialog, leave);
    dialog.add_response("retry", &tr!("composer-unsaved-retry"));
    answered(&dialog.choose_future(Some(parent)).await)
}

/// Saves every open draft and quick reply and lets the cards go; Quit waits for it (at most
/// [`SAVE_ON_QUIT`]) before it destroys the windows.
pub(crate) async fn save_all() {
    hold_all();
    let saving = async {
        // Again while there is more: a card can be opened, and a quick reply written in, meanwhile.
        loop {
            hold_all();
            // All at once: one that takes long doesn't keep the others from being saved.
            let cards: Vec<_> = composers()
                .into_iter()
                .map(|composer| {
                    glib::spawn_future_local(async move { composer.save_and_release().await })
                })
                .collect();
            let kept = crate::compose_actions::keep_quick_texts().await;
            for card in cards {
                let _ = card.await;
            }
            let opened = composers().iter().any(|composer| !composer.is_closing());
            if !opened && !(kept && crate::compose_actions::is_quick_unsaved()) {
                break;
            }
        }
    };
    if crate::mailbox::with_timeout(saving, SAVE_ON_QUIT).await.is_none() {
        tracing::warn!("composer: stopped waiting for the drafts to be saved");
    }
    let_go();
}

/// The main window closing (into background mode, or for good) first saves the drafts its
/// cards hold and lets them go, and stays open when the user would rather have it so
/// ([`ready_to_leave`]); Quit has saved them already.
pub(crate) fn keep_drafts_on_close(window: &adw::ApplicationWindow) {
    let ready = Rc::new(Cell::new(false));
    window.connect_close_request(move |window| {
        if ready.get() || !is_writing() {
            return glib::Propagation::Proceed;
        }
        let hold = window.application().map(|app| app.hold());
        let (target, ready) = (window.downgrade(), ready.clone());
        glib::spawn_future_local(async move {
            if let Some(window) = target.upgrade()
                && ready_to_leave(&window, Leave::Window).await
            {
                save_all().await;
                ready.set(true);
                window.close();
                ready.set(false);
            }
            drop(hold);
        });
        glib::Propagation::Stop
    });
    // A window destroyed without closing (Quit has saved the drafts) has let its cards go by
    // then.
    window.connect_destroy(|window| {
        for composer in composers() {
            if composer.window().is_none_or(|docked| &docked == window) {
                composer.release();
            }
        }
    });
}

/// `keys.toml` changes reach every open composer.
fn follow_keys(app: &SealwaxApplication) {
    if KEYS_FOLLOWED.with(|followed| followed.replace(true)) {
        return;
    }
    let Some(prefs) = app.state().preferences() else {
        KEYS_FOLLOWED.with(|followed| followed.set(false));
        return;
    };
    let weak = Rc::downgrade(&prefs);
    prefs.connect_changed(move |update| {
        if !update.keymap_changed {
            return;
        }
        if let Some(prefs) = weak.upgrade() {
            let keymap = prefs.keymap();
            for composer in composers() {
                composer.update_keys(&keymap);
            }
        }
    });
}
