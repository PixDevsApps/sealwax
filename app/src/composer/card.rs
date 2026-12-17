//! One composer card (ML-067, ML-071, ML-072, ML-079): the approved mock's "New message" frame,
//! docked in the main window as Gmail's composer (the user's UI tweak, 2026-10-08; a window of its
//! own before). The header has the title, the From chip, Attach and Discard, then Minimize, Expand
//! and Close (Close Composer, Ctrl+W); then the To row with the Cc and Bcc buttons (their fields
//! hidden until asked for), the subject, the formatting toolbar that follows the editor's state,
//! the body, and the footer with the attachments, "Draft saved" and Send. The card's own `win.`
//! actions run the registry's Composer commands (they hide the main window's of the same names
//! inside it), and the Composer scope's keys reach them from the fields (bubble phase, so entries
//! keep their own keys) and from the body (capture phase, before WebKit: Ctrl+B and Ctrl+I toggle
//! once, and Ctrl+Z is the editor's undo).
//!
//! The card shows at once; the draft fills it when the backend has prepared it. It is saved
//! 1.5 s after the typing stops and at least every 4 s while it goes on (PRD C5: at most 5 s
//! behind), and when the card closes; the card hides at once and goes when what was still being
//! added to it has come and that last save is done, holding the application. When either fails
//! it comes back and says so.

use super::attachments::{self, Added, Tray};
use super::backend::{Backend, Local, Prepared, Refusal, Sender, id_domain};
use super::editor::{BlockState, Editor, EditorEngine, EditorEvent, InlineImage};
use super::recipients::{LABEL_WIDTH, RecipientField};
use super::{Answer, ComposeRequest, Leave, chooser_answer};
use crate::actions::{self, ActionSet, ScopedShortcuts};
use crate::application::SealwaxApplication;
use crate::test_hooks::Log;
use crate::theme::ListenerId;
use crate::window::dock::{CardState, Dock, WeakDock};
use crate::window::panes::{classed, icon, icon_button, named};
use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::{gdk, gio, glib};
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_ui_model::actions::{ActionId, Scope};
use sealwax_domain::compose::protect::{Problem, Protection};
use sealwax_domain::compose::{Draft, DraftPart, identity, mime};
use sealwax_ui_model::keymap::Keymap;
use sealwax_domain::model::{AccountId, DraftId, MessageId};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

/// The draft is saved this long after the last edit…
pub(crate) const IDLE_SAVE: Duration = Duration::from_millis(1500);
/// …and at most this long after the first unsaved one (PRD C5: at most 5 s behind).
pub(crate) const MAX_BEHIND: Duration = Duration::from_secs(4);

/// The formatting toolbar after the style menu: the registry's commands and their icons, a
/// separator before each group.
const FORMAT_GROUPS: [&[(ActionId, &[&str])]; 2] = [
    &[
        (ActionId::Bold, &["format-text-bold-symbolic"]),
        (ActionId::Italic, &["format-text-italic-symbolic"]),
        (ActionId::Underline, &["format-text-underline-symbolic"]),
        (
            ActionId::Strikethrough,
            &["format-text-strikethrough-symbolic"],
        ),
    ],
    &[
        (ActionId::BulletedList, &["view-list-bullet-symbolic"]),
        (ActionId::NumberedList, &["view-list-ordered-symbolic"]),
        (ActionId::InsertLink, &["insert-link-symbolic"]),
        (
            ActionId::Quote,
            &[
                "format-quote-symbolic",
                "quotation-symbolic",
                "mail-reply-sender-symbolic",
            ],
        ),
        (ActionId::Indent, &["format-indent-more-symbolic"]),
        (ActionId::Outdent, &["format-indent-less-symbolic"]),
        (
            ActionId::ClearFormatting,
            &[
                "format-text-remove-formatting-symbolic",
                "edit-clear-all-symbolic",
            ],
        ),
    ],
];

/// The paragraph styles: WebKit's FormatBlock tags, in the menu's order.
pub(crate) const STYLES: [&str; 5] = ["p", "h1", "h2", "h3", "pre"];

/// The menu's name for a paragraph style: Paragraph for a tag that isn't one of [`STYLES`].
fn style_name(tag: &str) -> String {
    match tag {
        "h1" => tr!("composer-style-heading-1"),
        "h2" => tr!("composer-style-heading-2"),
        "h3" => tr!("composer-style-heading-3"),
        "pre" => tr!("composer-style-preformatted"),
        _ => tr!("composer-style-paragraph"),
    }
}

/// Whether a composer runs `id`: the Keyboard Shortcuts dialog lists its commands as built
/// though the main window's action set doesn't run them.
pub(crate) fn runs(id: ActionId) -> bool {
    COMMANDS.contains(&id)
}

/// Every command a composer runs. Compose and the command palette are the main window's, whose
/// keys work in a card too.
const COMMANDS: [ActionId; 22] = [
    ActionId::Send,
    ActionId::AttachFile,
    ActionId::SignMessage,
    ActionId::EncryptMessage,
    ActionId::AttachPublicKey,
    ActionId::ShowCcBcc,
    ActionId::DiscardDraft,
    ActionId::CloseComposer,
    ActionId::Bold,
    ActionId::Italic,
    ActionId::Underline,
    ActionId::Strikethrough,
    ActionId::BulletedList,
    ActionId::NumberedList,
    ActionId::InsertLink,
    ActionId::Quote,
    ActionId::Indent,
    ActionId::Outdent,
    ActionId::ClearFormatting,
    ActionId::ComposerUndo,
    ActionId::ComposerRedo,
    ActionId::PasteAsText,
];

/// The commands that need the editor page loaded.
const EDITING: [ActionId; 14] = [
    ActionId::Bold,
    ActionId::Italic,
    ActionId::Underline,
    ActionId::Strikethrough,
    ActionId::BulletedList,
    ActionId::NumberedList,
    ActionId::InsertLink,
    ActionId::Quote,
    ActionId::Indent,
    ActionId::Outdent,
    ActionId::ClearFormatting,
    ActionId::ComposerUndo,
    ActionId::ComposerRedo,
    ActionId::PasteAsText,
];

/// How the card ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Open,
    /// Closed; the draft is kept.
    Closed,
    Sent,
    Discarded,
}

/// A composer card.
#[derive(Clone)]
pub(crate) struct Composer {
    inner: Rc<Inner>,
}

struct Widgets {
    header: gtk::Box,
    title: gtk::Label,
    /// Hidden while the card is minimized: the From chip and its dot, Attach and Discard.
    header_tools: Vec<gtk::Widget>,
    minimize: gtk::Button,
    expand: gtk::Button,
    close: gtk::Button,
    from: gtk::MenuButton,
    from_label: gtk::Label,
    from_list: gtk::ListBox,
    to: Rc<RecipientField>,
    cc: Rc<RecipientField>,
    bcc: Rc<RecipientField>,
    cc_bcc: gtk::Box,
    cc_button: gtk::Button,
    bcc_button: gtk::Button,
    subject: gtk::Entry,
    style: gtk::MenuButton,
    style_label: gtk::Label,
    format: Vec<(ActionId, gtk::Button)>,
    body: gtk::Stack,
    loading: gtk::Label,
    problem: gtk::Label,
    tray: Rc<Tray>,
    /// Sign and Encrypt (ADR-032).
    sign: gtk::ToggleButton,
    encrypt: gtk::ToggleButton,
    /// What the keyring says about the recipients' keys while Encrypt is on.
    keys: gtk::Label,
    warning: gtk::Label,
    saved: gtk::Label,
    toasts: adw::ToastOverlay,
}

/// Where the body of a collected draft comes from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Body {
    /// Read from the page just now.
    Read,
    /// As the draft was opened: the page isn't loaded yet, so nothing was typed.
    Opening,
    /// As last read: the page didn't answer this time.
    Kept,
    /// As last read: the page's process has ended, and what was typed since is lost.
    Lost,
}

/// What ends the card, or may: Send, Discard or Close has it until this is dropped.
struct Claim(Rc<Inner>);

impl Drop for Claim {
    fn drop(&mut self) {
        self.0.claimed.set(false);
        self.0.waiting.take();
        if self.0.ending.get() == Ending::Open {
            self.0.schedule();
        }
    }
}

/// What the card holds is being sent, or kept before it goes: nothing reaches its fields and its
/// text until every one of these is dropped (a refused send, a window that stays).
pub(crate) struct Held(Rc<Inner>);

impl Held {
    fn new(inner: &Rc<Inner>) -> Self {
        inner.held.set(inner.held.get() + 1);
        inner.root.set_can_target(false);
        Self(inner.clone())
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let others = self.0.held.get() - 1;
        self.0.held.set(others);
        self.0.root.set_can_target(others == 0);
    }
}

/// Why a card that should go keeps its draft: [`Composer::keep`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unkept {
    /// Files or images couldn't be added; the card has said which.
    Files,
    /// The draft couldn't be saved: the words are only in the card.
    Draft,
}

/// Something on its way into the draft, counted in `what` until this is dropped.
struct Coming {
    inner: Weak<Inner>,
    what: fn(&Inner) -> &Cell<usize>,
}

impl Coming {
    fn new(inner: &Rc<Inner>, what: fn(&Inner) -> &Cell<usize>) -> Self {
        what(inner).set(what(inner).get() + 1);
        Self {
            inner: Rc::downgrade(inner),
            what,
        }
    }
}

impl Drop for Coming {
    fn drop(&mut self) {
        if let Some(inner) = self.inner.upgrade() {
            let count = (self.what)(&inner);
            count.set(count.get().saturating_sub(1));
            inner.waiting.take();
        }
    }
}

/// The card waits for what is still being added to it: what couldn't be added is said when this
/// is dropped, once the card is back, and not in a card that is hidden.
struct Gathering<'a>(&'a Inner);

impl<'a> Gathering<'a> {
    fn new(inner: &'a Inner) -> Self {
        inner.not_added.replace(Some(Vec::new()));
        Self(inner)
    }
}

impl Drop for Gathering<'_> {
    fn drop(&mut self) {
        for text in self.0.not_added.take().unwrap_or_default() {
            self.0.toast(&text);
        }
    }
}

struct Inner {
    app: glib::WeakRef<SealwaxApplication>,
    root: gtk::Box,
    dock: WeakDock,
    state: Cell<CardState>,
    /// The title the request gave ("New message", "Reply to …").
    request_title: RefCell<String>,
    /// Where the focus was outside the card when it took it: it goes back there.
    return_focus: RefCell<Option<glib::WeakRef<gtk::Widget>>>,
    /// The card takes the focus when its body is ready.
    focus_on_ready: Cell<bool>,
    /// A message started now: its sender's HTML signature goes in when the body is ready.
    html_signature_due: Cell<bool>,
    /// A designed signature's hidden part (issue #6): its styled HTML, which the MIME builder
    /// puts in place of the signature the editor shows.
    styled_signature: RefCell<Option<DraftPart>>,
    widgets: Widgets,
    editor: Editor,
    backend: Rc<dyn Backend>,
    group: gio::SimpleActionGroup,
    actions: ActionSet,
    shortcuts: Vec<ScopedShortcuts>,
    keymap: RefCell<Keymap>,
    id: Cell<Option<DraftId>>,
    account: Cell<AccountId>,
    /// The prepared draft: what the window doesn't edit (Message-ID, threading, source).
    base: RefCell<Option<Draft>>,
    senders: RefCell<Vec<Sender>>,
    sender: Cell<usize>,
    /// The right-hand side of new Content-IDs, fixed when the draft opens.
    domain: RefCell<String>,
    limit: Cell<Option<u64>>,
    /// The body is loaded: edits from here on count.
    loaded: Cell<bool>,
    /// The body and its images' Content-IDs as last read from the page: what is left of them
    /// once the page's process has ended.
    last_body: RefCell<Option<(String, Vec<String>)>>,
    /// The page's process ended: what was typed since `last_body` is lost.
    stopped: Cell<bool>,
    /// The Drafts-folder message the draft is made from, until it is there.
    getting: Cell<Option<MessageId>>,
    /// The names of a forward's attachments that couldn't be had.
    dirty: Cell<bool>,
    first_dirty: Cell<Option<Instant>>,
    /// When the body or a field last changed; `None` while the draft is untouched.
    last_edit: Cell<Option<Instant>>,
    /// When each edit happened, kept only while a self-test records (`test_hooks`).
    edits: Log<Instant>,
    saving: Cell<bool>,
    /// Send, Discard or the closing of the card is under way: one at a time, and no save by
    /// the timer meanwhile.
    claimed: Cell<bool>,
    /// Who waits for the running save, the claim, or what is being added: dropped when any of
    /// them is done, to look again.
    waiting: RefCell<Vec<async_channel::Sender<()>>>,
    /// Counts the edits, so that what was read is known to be what the card holds.
    edited: Cell<u64>,
    timer: RefCell<Option<glib::SourceId>>,
    ending: Cell<Ending>,
    closing: Cell<bool>,
    /// How many [`Held`] have the card.
    held: Cell<usize>,
    /// The card's last save for a closing window or Quit runs; it goes on when they stop
    /// waiting for it.
    leaving: Cell<bool>,
    ran: RefCell<Vec<ActionId>>,
    theme_listener: Cell<Option<ListenerId>>,
    /// Images taken from the clipboard or a drop, by the helper's token, not yet stored.
    adopting: RefCell<HashSet<String>>,
    /// What is being got ready outside the tray, which counts its own: images for the body, the
    /// user's key ([`Coming`]).
    files: Cell<usize>,
    /// HTML signatures being read and put into the body.
    signatures: Cell<usize>,
    /// While the card waits to go: what couldn't be added meanwhile ([`Gathering`]).
    not_added: RefCell<Option<Vec<String>>>,
    /// Files were added before the editor was there to count it as an edit.
    given: Cell<bool>,
    /// The card's resources are let go (`finish`).
    released: Cell<bool>,
    /// A new draft: closed before anything was typed, it is discarded rather than kept.
    fresh: Cell<bool>,
    /// The draft came back from a backup's outbox ([`Prepared::restored`]): the footer says so.
    restored: Cell<bool>,
    /// The keys line's latest lookup; an older one's answer is dropped.
    keys_lookup: Cell<u64>,
}

impl Composer {
    /// Builds the card for `request` in `dock`, shows it at once and fills it when the draft is
    /// ready; with `focus` the card takes the keyboard focus then.
    pub(crate) fn open(
        app: &SealwaxApplication,
        dock: &Dock,
        backend: Rc<dyn Backend>,
        request: ComposeRequest,
        focus: bool,
    ) -> Composer {
        let state = app.state();
        let theme_controller = state.theme();
        let theme = theme_controller
            .as_ref()
            .map(|controller| controller.theme())
            .unwrap_or_else(|| {
                Rc::new(sealwax_ui_model::theme::Theme::new(
                    &sealwax_ui_model::theme::ThemeInputs::builtin(
                        sealwax_ui_model::theme::Mode::from_dark(
                            adw::StyleManager::default().is_dark(),
                        ),
                    ),
                    &sealwax_ui_model::theme::ThemeOptions::default(),
                ))
            });
        let keymap = state
            .preferences()
            .map(|prefs| prefs.keymap())
            .unwrap_or_default();
        let engine = EditorEngine::shared(&state.config().dirs.cache);
        engine.set_blobs(backend.blobs());
        let editor = Editor::new(&engine, &theme);
        let (root, widgets) = build(&editor, &keymap);
        let group = gio::SimpleActionGroup::new();
        let actions = actions::install_composer_actions(&group);
        root.insert_action_group("win", Some(&group));
        let card_keys = ScopedShortcuts::new(Scope::Composer, &keymap);
        card_keys.attach(&root, gtk::PropagationPhase::Bubble);
        let body_keys = ScopedShortcuts::new(Scope::Composer, &keymap);
        body_keys.attach(editor.view(), gtk::PropagationPhase::Capture);
        let return_focus = dock
            .widget()
            .root()
            .and_downcast::<gtk::Window>()
            .and_then(|window| gtk::prelude::GtkWindowExt::focus(&window))
            .map(|widget| widget.downgrade());
        let inner = Rc::new(Inner {
            app: app.downgrade(),
            root,
            dock: dock.downgrade(),
            state: Cell::new(CardState::Open),
            request_title: RefCell::new(tr!("composer-new-message")),
            return_focus: RefCell::new(return_focus),
            focus_on_ready: Cell::new(focus),
            html_signature_due: Cell::new(false),
            styled_signature: RefCell::new(None),
            widgets,
            editor,
            backend,
            group,
            actions,
            shortcuts: vec![card_keys, body_keys],
            keymap: RefCell::new(keymap),
            id: Cell::new(None),
            account: Cell::new(AccountId::default()),
            base: RefCell::new(None),
            senders: RefCell::new(Vec::new()),
            sender: Cell::new(0),
            domain: RefCell::new(String::new()),
            limit: Cell::new(None),
            loaded: Cell::new(false),
            last_body: RefCell::new(None),
            stopped: Cell::new(false),
            getting: Cell::new(None),
            dirty: Cell::new(false),
            first_dirty: Cell::new(None),
            last_edit: Cell::new(None),
            edits: Log::new(),
            saving: Cell::new(false),
            claimed: Cell::new(false),
            waiting: RefCell::new(Vec::new()),
            edited: Cell::new(0),
            timer: RefCell::new(None),
            ending: Cell::new(Ending::Open),
            closing: Cell::new(false),
            held: Cell::new(0),
            leaving: Cell::new(false),
            ran: RefCell::new(Vec::new()),
            theme_listener: Cell::new(None),
            adopting: RefCell::new(HashSet::new()),
            files: Cell::new(0),
            signatures: Cell::new(0),
            not_added: RefCell::new(None),
            given: Cell::new(false),
            released: Cell::new(false),
            fresh: Cell::new(false),
            restored: Cell::new(false),
            keys_lookup: Cell::new(0),
        });
        if let Some(controller) = theme_controller {
            let weak = Rc::downgrade(&inner);
            let id = controller.connect_changed(move |theme| {
                if let Some(inner) = weak.upgrade() {
                    inner.editor.set_theme(theme);
                }
            });
            inner.theme_listener.set(Some(id));
        }
        inner.connect();
        let weak = Rc::downgrade(&inner);
        dock.add(&inner.root, move |state| {
            if let Some(inner) = weak.upgrade() {
                inner.apply_state(state);
            }
        });
        if focus {
            inner.take_focus();
        }
        let starting = inner.clone();
        glib::spawn_future_local(async move { starting.start(request).await });
        Composer { inner }
    }

    /// The card.
    pub(crate) fn root(&self) -> &gtk::Box {
        &self.inner.root
    }

    /// The window the card is docked in.
    pub(crate) fn window(&self) -> Option<adw::ApplicationWindow> {
        self.inner.window()
    }

    /// Whether `widget` is inside the card.
    pub(crate) fn holds(&self, widget: &gtk::Widget) -> bool {
        widget.is_ancestor(&self.inner.root)
            || widget == self.inner.root.upcast_ref::<gtk::Widget>()
    }

    /// The card's `win.` actions: the palette runs the Composer commands there.
    pub(crate) fn action_group(&self) -> gio::ActionGroup {
        self.inner.group.clone().upcast()
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn state(&self) -> CardState {
        self.inner.state.get()
    }

    /// Closes the card as its Close button does: the draft is kept (discarded when nothing was
    /// typed into a new one).
    #[cfg(feature = "test-hooks")]
    pub(crate) fn close(&self) {
        self.inner.close();
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn editor(&self) -> &Editor {
        &self.inner.editor
    }

    pub(crate) fn id(&self) -> Option<DraftId> {
        self.inner.id.get()
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn is_loaded(&self) -> bool {
        self.inner.loaded.get()
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn tray(&self) -> &Rc<Tray> {
        &self.inner.widgets.tray
    }

    /// The recipient row `to`, `cc` or `bcc`.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn field(&self, name: &str) -> Option<&Rc<RecipientField>> {
        let widgets = &self.inner.widgets;
        match name {
            "to" => Some(&widgets.to),
            "cc" => Some(&widgets.cc),
            "bcc" => Some(&widgets.bcc),
            _ => None,
        }
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn subject(&self) -> &gtk::Entry {
        &self.inner.widgets.subject
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn sender(&self) -> Option<Sender> {
        self.inner
            .senders
            .borrow()
            .get(self.inner.sender.get())
            .cloned()
    }

    /// Who the From chip offers, in its order.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn senders(&self) -> Vec<Sender> {
        self.inner.senders.borrow().clone()
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn select_sender(&self, index: usize) {
        if let Some(popover) = self.inner.widgets.from.popover() {
            popover.popdown();
        }
        self.inner.choose_sender(index);
    }

    /// What the line about the recipients' keys says, when it shows.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn keys_line(&self) -> Option<String> {
        let keys = &self.inner.widgets.keys;
        keys.is_visible().then(|| keys.label().to_string())
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn warning(&self) -> Option<String> {
        let warning = &self.inner.widgets.warning;
        warning.is_visible().then(|| warning.label().to_string())
    }

    /// Why the card has no draft, when it says so.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn problem(&self) -> Option<String> {
        let widgets = &self.inner.widgets;
        let shown = widgets.body.visible_child_name().as_deref() == Some("problem");
        shown.then(|| widgets.problem.label().to_string())
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn saved_label(&self) -> Option<String> {
        let saved = &self.inner.widgets.saved;
        saved.is_visible().then(|| saved.label().to_string())
    }

    /// When each edit (of the body or a field) happened, while a self-test records.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn edits(&self) -> Vec<Instant> {
        self.inner.edits.entries()
    }

    /// The commands this window ran, oldest first.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn ran(&self) -> Vec<ActionId> {
        self.inner.ran.borrow().clone()
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn actions(&self) -> &ActionSet {
        &self.inner.actions
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn style_label(&self) -> String {
        self.inner.widgets.style_label.label().to_string()
    }

    /// The Drafts-folder message the card is being filled from, until it has its draft.
    pub(crate) fn getting(&self) -> Option<MessageId> {
        self.inner.getting.get()
    }

    /// Whether the card is on its way out: closing, sent or discarded.
    pub(crate) fn is_closing(&self) -> bool {
        self.inner.closing.get() || self.inner.ending.get() != Ending::Open
    }

    /// Shows the card, out of the corner when it is minimized; with `focus` it takes the
    /// keyboard focus.
    pub(crate) fn show(&self, focus: bool) {
        if self.inner.state.get() == CardState::Minimized {
            self.inner.change_state(CardState::Open, focus);
        } else if focus {
            self.inner.take_focus();
        }
    }

    /// A named widget of the card.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn widget(&self, name: &str) -> Option<gtk::Widget> {
        let mut found = None;
        find(self.inner.root.upcast_ref(), name, &mut found);
        found
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn toasts(&self) -> &adw::ToastOverlay {
        &self.inner.widgets.toasts
    }

    /// The draft as it would be saved now.
    #[cfg(feature = "test-hooks")]
    pub(crate) async fn draft(&self) -> Option<Draft> {
        self.inner.collect().await.map(|(draft, _)| draft)
    }

    /// Takes `paths` as files dropped on the card: over the body, images go inline.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn drop_files(&self, paths: Vec<PathBuf>, over_body: bool) {
        self.inner.drop_files(paths, over_body);
    }

    /// Takes the keys of `keymap` (keys.toml changed).
    pub(crate) fn update_keys(&self, keymap: &Keymap) {
        for shortcuts in &self.inner.shortcuts {
            shortcuts.update(keymap);
        }
        self.inner.keymap.replace(keymap.clone());
    }

    /// Lets the card's resources go without saving: its window is gone.
    pub(crate) fn release(&self) {
        self.inner.destroyed();
    }

    /// Keeps the card as it is until the answer is dropped.
    pub(crate) fn hold(&self) -> Held {
        Held::new(&self.inner)
    }

    /// Waits for what is still being added and saves the draft, for a card that is about to go
    /// and may stay: `Ok` when all it holds is in its draft. Nothing reaches its fields
    /// meanwhile.
    pub(crate) async fn keep(&self) -> Result<(), Unkept> {
        let inner = &self.inner;
        let _claim = inner.claim_next().await;
        if inner.ending.get() != Ending::Open {
            return Ok(());
        }
        let _held = Held::new(inner);
        inner.keep().await
    }

    /// Saves the draft now and lets the card go: for Quit, and for its window closing. Asked
    /// again while it does, it waits for the same save: a slow one is still the last.
    pub(crate) async fn save_and_release(&self) {
        let inner = &self.inner;
        if inner.ending.get() != Ending::Open {
            return;
        }
        if !inner.leaving.replace(true) {
            let inner = inner.clone();
            glib::spawn_future_local(async move {
                inner.leave().await;
                inner.leaving.set(false);
                inner.waiting.take();
            });
        }
        inner.wait_while(&inner.leaving).await;
    }
}

#[cfg(feature = "test-hooks")]
fn find(widget: &gtk::Widget, name: &str, found: &mut Option<gtk::Widget>) {
    if found.is_some() {
        return;
    }
    if widget.widget_name() == name {
        *found = Some(widget.clone());
        return;
    }
    if let Some(popover) = widget
        .downcast_ref::<gtk::MenuButton>()
        .and_then(|button| button.popover())
    {
        find(popover.upcast_ref(), name, found);
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        find(&current, name, found);
        child = current.next_sibling();
    }
}

fn separator() -> gtk::Separator {
    classed(
        gtk::Separator::new(gtk::Orientation::Vertical),
        &["sw-composer-separator"],
    )
}

fn key_text(keymap: &Keymap, id: ActionId) -> String {
    keymap
        .shown(id)
        .first()
        .map(|binding| binding.display())
        .unwrap_or_default()
}

fn build(editor: &Editor, keymap: &Keymap) -> (gtk::Box, Widgets) {
    // The header: the title, the From chip, Attach and Discard, then Minimize, Expand and Close.
    let title = named(
        classed(
            gtk::Label::builder()
                .label(tr!("composer-new-message"))
                .build(),
            &["sw-composer-title"],
        ),
        "composer-title",
    );
    let dot = classed(gtk::Label::new(Some("·")), &["sw-composer-dot"]);
    let from_caption = classed(
        gtk::Label::new(Some(&tr!("composer-from"))),
        &["sw-composer-from-caption"],
    );
    let from_label = classed(
        gtk::Label::builder()
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(48)
            .build(),
        &["sw-composer-from-label"],
    );
    let from_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(6)
        .build();
    from_box.append(&from_caption);
    from_box.append(&from_label);
    from_box.append(&gtk::Image::from_icon_name("pan-down-symbolic"));
    let from_list = classed(
        gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .build(),
        &["sw-composer-from-list"],
    );
    from_list.update_property(&[gtk::accessible::Property::Label(&tr!("composer-senders"))]);
    let from = named(
        classed(
            gtk::MenuButton::builder()
                .child(&from_box)
                .popover(
                    &gtk::Popover::builder()
                        .child(&from_list)
                        .has_arrow(false)
                        .build(),
                )
                .tooltip_text(tr!("composer-send-from"))
                .valign(gtk::Align::Center)
                .sensitive(false)
                .build(),
            &["sw-composer-from"],
        ),
        "composer-from",
    );
    from.update_property(&[gtk::accessible::Property::Label(&tr!("composer-send-from"))]);
    let attach = named(
        icon_button(
            &["mail-attachment-symbolic", "paperclip-symbolic"],
            &ActionId::AttachFile.title(),
        ),
        "composer-attach",
    );
    attach.set_action_name(Some(&ActionId::AttachFile.detailed_name()));
    let toggle = |icons: &[&str], label: &str, name: &str| {
        let button = named(
            classed(
                gtk::ToggleButton::builder()
                    .child(&icon(icons))
                    .tooltip_text(label)
                    .valign(gtk::Align::Center)
                    .build(),
                &["sw-icon-button"],
            ),
            name,
        );
        button.update_property(&[gtk::accessible::Property::Label(label)]);
        button
    };
    let sign = toggle(
        &["document-edit-symbolic", "emblem-ok-symbolic"],
        &ActionId::SignMessage.title(),
        "composer-sign",
    );
    let encrypt = toggle(
        &[
            "channel-secure-symbolic",
            "security-high-symbolic",
            "changes-prevent-symbolic",
        ],
        &ActionId::EncryptMessage.title(),
        "composer-encrypt",
    );
    let discard = named(
        icon_button(&["user-trash-symbolic"], &ActionId::DiscardDraft.title()),
        "composer-discard",
    );
    discard.set_action_name(Some(&ActionId::DiscardDraft.detailed_name()));
    let minimize = named(
        icon_button(
            &["window-minimize-symbolic", "go-down-symbolic"],
            &tr!("composer-minimize"),
        ),
        "composer-minimize",
    );
    let expand = named(
        icon_button(&["view-fullscreen-symbolic"], &tr!("composer-expand")),
        "composer-expand",
    );
    let close = named(
        icon_button(&["window-close-symbolic"], &tr!("composer-save-and-close")),
        "composer-close",
    );
    close.set_tooltip_text(Some(&crate::reader::tooltip(
        keymap,
        ActionId::CloseComposer,
        &tr!("composer-save-and-close"),
        None,
    )));
    let header_end = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .build();
    header_end.append(&sign);
    header_end.append(&encrypt);
    header_end.append(&attach);
    header_end.append(&discard);
    let divider = separator();
    let header = classed(
        gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .build(),
        &["sw-composer-header"],
    );
    header.append(&title);
    header.append(&dot);
    header.append(&from);
    header.append(&gtk::Box::builder().hexpand(true).build());
    header.append(&header_end);
    header.append(&divider);
    header.append(&minimize);
    header.append(&expand);
    header.append(&close);
    let header_tools = vec![
        dot.upcast(),
        from.clone().upcast(),
        header_end.upcast(),
        divider.upcast(),
    ];

    // The fields.
    let to = RecipientField::new(
        &tr!("composer-field-to"),
        &tr!("composer-field-to-recipients"),
        "composer-to",
    );
    let cc = RecipientField::new(
        &tr!("composer-field-cc"),
        &tr!("composer-field-cc-recipients"),
        "composer-cc",
    );
    let bcc = RecipientField::new(
        &tr!("composer-field-bcc"),
        &tr!("composer-field-bcc-recipients"),
        "composer-bcc",
    );
    let cc_button = named(
        classed(
            gtk::Button::builder()
                .label(tr!("composer-field-cc"))
                .tooltip_text(tr!("composer-field-cc-recipients"))
                .valign(gtk::Align::Center)
                .build(),
            &["sw-composer-ccbcc"],
        ),
        "composer-cc-button",
    );
    let bcc_button = named(
        classed(
            gtk::Button::builder()
                .label(tr!("composer-field-bcc"))
                .tooltip_text(tr!("composer-field-bcc-recipients"))
                .valign(gtk::Align::Center)
                .build(),
            &["sw-composer-ccbcc"],
        ),
        "composer-bcc-button",
    );
    let cc_bcc = named(
        gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(2)
            .valign(gtk::Align::Center)
            .build(),
        "composer-ccbcc",
    );
    cc_bcc.append(&cc_button);
    cc_bcc.append(&bcc_button);
    to.append_end(&cc_bcc);
    cc.widget().set_visible(false);
    bcc.widget().set_visible(false);
    let subject = named(
        classed(
            gtk::Entry::builder().hexpand(true).has_frame(false).build(),
            &["sw-composer-subject"],
        ),
        "composer-subject",
    );
    subject.update_property(&[gtk::accessible::Property::Label(&tr!("composer-subject"))]);
    let subject_row = classed(
        gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .build(),
        &["sw-composer-row"],
    );
    subject_row.append(&classed(
        gtk::Label::builder()
            .label(tr!("composer-subject"))
            .xalign(0.0)
            .width_request(LABEL_WIDTH)
            .build(),
        &["sw-composer-field-label"],
    ));
    subject_row.append(&subject);
    let fields = classed(
        gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .build(),
        &["sw-composer-fields"],
    );
    fields.append(to.widget());
    fields.append(cc.widget());
    fields.append(bcc.widget());
    fields.append(&subject_row);

    // The toolbar.
    let style_label = gtk::Label::new(Some(&tr!("composer-style-paragraph")));
    let style_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(6)
        .build();
    style_box.append(&style_label);
    style_box.append(&gtk::Image::from_icon_name("pan-down-symbolic"));
    let styles = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();
    let style_popover = classed(
        gtk::Popover::builder()
            .child(&styles)
            .has_arrow(false)
            .build(),
        &["menu", "sw-composer-styles"],
    );
    for tag in STYLES {
        let button = named(
            classed(
                gtk::Button::builder().label(style_name(tag)).build(),
                &["flat", "sw-composer-style"],
            ),
            &format!("composer-style-{tag}"),
        );
        if let Some(label) = button.child().and_downcast::<gtk::Label>() {
            label.set_xalign(0.0);
        }
        button.set_action_name(Some("composer.style"));
        button.set_action_target_value(Some(&tag.to_variant()));
        styles.append(&button);
    }
    let style = named(
        classed(
            gtk::MenuButton::builder()
                .child(&style_box)
                .popover(&style_popover)
                .tooltip_text(tr!("composer-paragraph-style"))
                .build(),
            &["sw-composer-style-button"],
        ),
        "composer-style",
    );
    style.update_property(&[gtk::accessible::Property::Label(&tr!("composer-paragraph-style"))]);
    let toolbar = classed(
        gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .accessible_role(gtk::AccessibleRole::Toolbar)
            .build(),
        &["sw-composer-toolbar"],
    );
    toolbar.append(&style);
    let mut format = Vec::new();
    for group in FORMAT_GROUPS {
        toolbar.append(&separator());
        for (id, icons) in group {
            let button = named(
                classed(
                    gtk::Button::builder()
                        .child(&icon(icons))
                        .tooltip_text(crate::reader::tooltip(keymap, *id, &id.title(), None))
                        .focus_on_click(false)
                        .build(),
                    &["sw-icon-button", "sw-composer-format"],
                ),
                &format!("composer-{}", id.name()),
            );
            button.update_property(&[gtk::accessible::Property::Label(&id.title())]);
            button.set_action_name(Some(&id.detailed_name()));
            toolbar.append(&button);
            format.push((*id, button));
        }
    }
    toolbar.append(&gtk::Box::builder().hexpand(true).build());
    let undo_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(6)
        .build();
    undo_box.append(&gtk::Label::new(Some(&tr!("composer-undo"))));
    undo_box.append(&classed(
        gtk::Label::new(Some(&key_text(keymap, ActionId::ComposerUndo))),
        &["sw-composer-key-hint"],
    ));
    let undo = named(
        classed(
            gtk::Button::builder()
                .child(&undo_box)
                .tooltip_text(crate::reader::tooltip(
                    keymap,
                    ActionId::ComposerUndo,
                    &ActionId::ComposerUndo.title(),
                    None,
                ))
                .focus_on_click(false)
                .build(),
            &["flat", "sw-composer-undo"],
        ),
        "composer-undo",
    );
    undo.set_action_name(Some(&ActionId::ComposerUndo.detailed_name()));
    toolbar.append(&undo);
    format.push((ActionId::ComposerUndo, undo));
    let mut toolbar_items: Vec<gtk::Widget> = Vec::with_capacity(1 + format.len());
    toolbar_items.push(style.clone().upcast());
    toolbar_items.extend(format.iter().map(|(_, button)| button.clone().upcast()));
    install_toolbar_navigation(&toolbar, &style_popover, toolbar_items);

    // The body: blank while the draft is prepared, the editor, or why it can't open.
    let problem = classed(
        gtk::Label::builder()
            .wrap(true)
            .justify(gtk::Justification::Center)
            .valign(gtk::Align::Center)
            .build(),
        &["sw-composer-problem"],
    );
    let loading = named(
        classed(
            gtk::Label::builder()
                .wrap(true)
                .justify(gtk::Justification::Center)
                .valign(gtk::Align::Center)
                .build(),
            &["sw-composer-problem"],
        ),
        "composer-loading",
    );
    let body = gtk::Stack::builder().vexpand(true).hexpand(true).build();
    body.add_named(&loading, Some("loading"));
    body.add_named(editor.view(), Some("editor"));
    body.add_named(&problem, Some("problem"));
    body.set_visible_child_name("loading");

    // The footer.
    let tray = Tray::new();
    let keys = named(
        classed(
            gtk::Label::builder()
                .wrap(true)
                .xalign(0.0)
                .visible(false)
                .build(),
            &["sw-composer-keys", "sw-small", "sw-secondary"],
        ),
        "composer-keys",
    );
    let warning = named(
        classed(
            gtk::Label::builder()
                .wrap(true)
                .xalign(0.0)
                .visible(false)
                .build(),
            &["sw-composer-warning"],
        ),
        "composer-warning",
    );
    let saved = named(
        classed(
            gtk::Label::builder().visible(false).build(),
            &["sw-composer-saved"],
        ),
        "composer-saved",
    );
    let send_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .build();
    send_box.append(&classed(
        gtk::Label::new(Some(&tr!("composer-send"))),
        &["sw-composer-send-label"],
    ));
    send_box.append(&classed(
        gtk::Label::new(Some(&key_text(keymap, ActionId::Send))),
        &["sw-composer-send-key"],
    ));
    let send = named(
        classed(
            gtk::Button::builder()
                .child(&send_box)
                .tooltip_text(crate::reader::tooltip(
                    keymap,
                    ActionId::Send,
                    &ActionId::Send.title(),
                    None,
                ))
                .valign(gtk::Align::Center)
                .build(),
            &["sw-composer-send"],
        ),
        "composer-send",
    );
    send.update_property(&[gtk::accessible::Property::Label(&tr!("composer-send"))]);
    send.set_action_name(Some(&ActionId::Send.detailed_name()));
    let footer = classed(
        gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .build(),
        &["sw-composer-footer"],
    );
    footer.append(tray.widget());
    footer.append(&saved);
    footer.append(&send);
    let bottom = classed(
        gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .build(),
        &["sw-composer-bottom"],
    );
    bottom.append(&keys);
    bottom.append(&warning);
    bottom.append(&footer);

    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .vexpand(true)
        .build();
    content.append(&fields);
    content.append(&toolbar);
    content.append(&body);
    content.append(&bottom);
    let toasts = adw::ToastOverlay::new();
    toasts.set_child(Some(&content));
    toasts.set_vexpand(true);
    let root = named(
        classed(
            gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .accessible_role(gtk::AccessibleRole::Group)
                .overflow(gtk::Overflow::Hidden)
                .build(),
            &["sw-composer"],
        ),
        "composer",
    );
    root.append(&header);
    root.append(&toasts);
    let widgets = Widgets {
        header,
        title,
        header_tools,
        minimize,
        expand,
        close,
        from,
        from_label,
        from_list,
        to,
        cc,
        bcc,
        cc_bcc,
        cc_button,
        bcc_button,
        subject,
        style,
        style_label,
        format,
        body,
        loading,
        problem,
        tray,
        sign,
        encrypt,
        keys,
        warning,
        saved,
        toasts,
    };
    (root, widgets)
}

impl Inner {
    fn connect(self: &Rc<Self>) {
        for id in COMMANDS {
            let weak = Rc::downgrade(self);
            self.actions.connect(id, move || {
                if let Some(inner) = weak.upgrade() {
                    inner.ran.borrow_mut().push(id);
                    inner.run(id);
                }
            });
        }
        for id in EDITING {
            self.actions.set_applies(id, false);
        }
        self.actions.set_applies(ActionId::Send, false);
        self.let_write(false);

        let styles = gio::SimpleActionGroup::new();
        let style = gio::SimpleAction::new("style", Some(glib::VariantTy::STRING));
        let weak = Rc::downgrade(self);
        style.connect_activate(move |_, value| {
            if let (Some(inner), Some(tag)) = (
                weak.upgrade(),
                value.and_then(|value| value.get::<String>()),
            ) {
                inner.widgets.style.popdown();
                inner.set_style(&tag);
            }
        });
        styles.add_action(&style);
        self.root.insert_action_group("composer", Some(&styles));

        let weak = Rc::downgrade(self);
        self.widgets.minimize.connect_clicked(move |_| {
            if let Some(inner) = weak.upgrade() {
                let state = if inner.state.get() == CardState::Minimized {
                    CardState::Open
                } else {
                    CardState::Minimized
                };
                inner.change_state(state, true);
            }
        });
        let weak = Rc::downgrade(self);
        self.widgets.expand.connect_clicked(move |_| {
            if let Some(inner) = weak.upgrade() {
                let state = if inner.state.get() == CardState::Expanded {
                    CardState::Open
                } else {
                    CardState::Expanded
                };
                inner.change_state(state, true);
            }
        });
        let weak = Rc::downgrade(self);
        self.widgets.cc_button.connect_clicked(move |_| {
            if let Some(inner) = weak.upgrade() {
                inner.show_cc_bcc(Some(CcFocus::Cc));
            }
        });
        let weak = Rc::downgrade(self);
        self.widgets.bcc_button.connect_clicked(move |_| {
            if let Some(inner) = weak.upgrade() {
                inner.show_cc_bcc(Some(CcFocus::Bcc));
            }
        });
        let weak = Rc::downgrade(self);
        self.widgets.close.connect_clicked(move |_| {
            if let Some(inner) = weak.upgrade() {
                inner.close();
            }
        });
        // A click on a minimized card's header opens it; its buttons take their own clicks.
        let click = gtk::GestureClick::new();
        let weak = Rc::downgrade(self);
        click.connect_released(move |gesture, _, _, _| {
            if let Some(inner) = weak.upgrade()
                && inner.state.get() == CardState::Minimized
            {
                gesture.set_state(gtk::EventSequenceState::Claimed);
                inner.change_state(CardState::Open, true);
            }
        });
        self.widgets.header.add_controller(click);
        // Escape stops at the card: the main window's own (leaving the select mode) is the
        // list's business.
        let escape = gtk::EventControllerKey::new();
        escape.connect_key_pressed(|_, key, _, modifiers| {
            if key == gdk::Key::Escape && modifiers.is_empty() {
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        self.root.add_controller(escape);
        let hold = gtk::EventControllerKey::new();
        hold.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(self);
        hold.connect_key_pressed(move |_, _, _, _| {
            let held = weak.upgrade().is_some_and(|inner| inner.held.get() > 0);
            match held {
                true => glib::Propagation::Stop,
                false => glib::Propagation::Proceed,
            }
        });
        self.root.add_controller(hold);

        let weak = Rc::downgrade(self);
        self.editor.set_handler(move |event| {
            if let Some(inner) = weak.upgrade() {
                inner.editor_event(event);
            }
        });
        for (button, sign) in [(&self.widgets.sign, true), (&self.widgets.encrypt, false)] {
            let weak = Rc::downgrade(self);
            button.connect_toggled(move |button| {
                if let Some(inner) = weak.upgrade() {
                    inner.set_protection(sign, button.is_active());
                }
            });
        }
        for field in [&self.widgets.to, &self.widgets.cc, &self.widgets.bcc] {
            let weak = Rc::downgrade(self);
            field.connect_changed(move || {
                if let Some(inner) = weak.upgrade() {
                    inner.field_changed();
                    inner.refresh_keys();
                }
            });
            let backend = self.backend.clone();
            let weak = Rc::downgrade(self);
            field.set_query(move |query| {
                let account = weak
                    .upgrade()
                    .map(|inner| inner.account.get())
                    .unwrap_or_default();
                backend.recipients(account, query)
            });
        }
        let weak = Rc::downgrade(self);
        self.widgets.subject.connect_changed(move |_| {
            if let Some(inner) = weak.upgrade() {
                inner.show_title();
                inner.field_changed();
            }
        });
        let weak = Rc::downgrade(self);
        self.widgets.tray.connect_changed(move || {
            if let Some(inner) = weak.upgrade() {
                inner.given.set(true);
                inner.waiting.take();
                inner.update_size();
                inner.field_changed();
            }
        });
        let weak = Rc::downgrade(self);
        self.widgets.from_list.connect_row_activated(move |_, row| {
            if let (Some(inner), Ok(index)) = (weak.upgrade(), usize::try_from(row.index())) {
                if let Some(popover) = inner.widgets.from.popover() {
                    popover.popdown();
                }
                inner.choose_sender(index);
            }
        });

        // MOVE as well as COPY: Hyprland up to 0.57.2 gives every drop from a file manager MOVE
        // only, and a COPY-only target turned it down (#42). Either way the file is copied.
        let drop = gtk::DropTarget::new(
            gdk::FileList::static_type(),
            gdk::DragAction::COPY | gdk::DragAction::MOVE,
        );
        drop.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(self);
        drop.connect_drop(move |_, value, x, y| {
            let Some(inner) = weak.upgrade() else {
                return false;
            };
            let Ok(files) = value.get::<gdk::FileList>() else {
                return false;
            };
            let paths: Vec<PathBuf> = files.files().iter().filter_map(gio::File::path).collect();
            if paths.is_empty() {
                return false;
            }
            let over_body = inner
                .editor
                .view()
                .compute_bounds(&inner.root)
                .is_some_and(|bounds| {
                    bounds.contains_point(&gtk::graphene::Point::new(x as f32, y as f32))
                });
            inner.drop_files(paths, over_body);
            true
        });
        self.root.add_controller(drop);
    }

    fn window(&self) -> Option<adw::ApplicationWindow> {
        self.root.root().and_downcast::<adw::ApplicationWindow>()
    }

    /// The header's title: the request's, or, while the card is minimized to it, the subject
    /// once there is one (what the window's title said before cards). The card is named so.
    fn show_title(&self) {
        let subject = self.widgets.subject.text();
        let request = self.request_title.borrow().clone();
        let title = if self.state.get() == CardState::Minimized && !subject.trim().is_empty() {
            subject.to_string()
        } else {
            request.clone()
        };
        self.widgets.title.set_label(&title);
        let name = if subject.trim().is_empty() {
            request
        } else {
            subject.to_string()
        };
        self.root
            .update_property(&[gtk::accessible::Property::Label(&name)]);
    }

    /// Asks the dock for `state`; `user` when the user asked, so the focus follows.
    fn change_state(self: &Rc<Self>, state: CardState, user: bool) {
        if self.ending.get() != Ending::Open {
            return;
        }
        let Some(dock) = self.dock.upgrade() else {
            return;
        };
        dock.set_state(&self.root, state);
        if user && state != CardState::Minimized {
            self.take_focus();
        }
    }

    /// What the dock put the card in: a minimized card shows its header only.
    fn apply_state(&self, state: CardState) {
        self.state.set(state);
        if state == CardState::Minimized {
            self.give_back_focus();
        }
        let minimized = state == CardState::Minimized;
        self.widgets.toasts.set_visible(!minimized);
        for tool in &self.widgets.header_tools {
            tool.set_visible(!minimized);
        }
        let (icons, label): (&[&str], String) = if minimized {
            (&["go-up-symbolic"], tr!("composer-restore"))
        } else {
            (
                &["window-minimize-symbolic", "go-down-symbolic"],
                tr!("composer-minimize"),
            )
        };
        set_icon(&self.widgets.minimize, icons, &label);
        let (icons, label): (&[&str], String) = if state == CardState::Expanded {
            (&["view-restore-symbolic"], tr!("composer-shrink"))
        } else {
            (&["view-fullscreen-symbolic"], tr!("composer-expand"))
        };
        set_icon(&self.widgets.expand, icons, &label);
        for (class, on) in [
            ("sw-composer-minimized", minimized),
            ("sw-composer-expanded", state == CardState::Expanded),
        ] {
            if on {
                self.root.add_css_class(class);
            } else {
                self.root.remove_css_class(class);
            }
        }
        self.show_title();
    }

    /// Puts the focus in the card: the To field while it is empty, else the body.
    fn take_focus(&self) {
        if self.state.get() == CardState::Minimized {
            return;
        }
        if let Some(window) = self.window() {
            let focus = gtk::prelude::GtkWindowExt::focus(&window);
            if focus
                .as_ref()
                .is_none_or(|focus| !focus.is_ancestor(&self.root))
            {
                self.return_focus
                    .replace(focus.map(|focus| focus.downgrade()));
            }
        }
        if !self.loaded.get() || self.widgets.to.is_empty() {
            self.widgets.to.entry().grab_focus();
        } else {
            self.editor.view().grab_focus();
        }
    }

    /// The focus leaves the card for where it was before it came in, while that is still on
    /// screen; else the main window finds it a place (the list).
    fn give_back_focus(&self) {
        let Some(window) = self.window() else {
            return;
        };
        let inside = gtk::prelude::GtkWindowExt::focus(&window)
            .is_some_and(|focus| focus.is_ancestor(&self.root));
        if !inside {
            return;
        }
        let back = self
            .return_focus
            .borrow()
            .as_ref()
            .and_then(glib::WeakRef::upgrade)
            .filter(|widget| {
                !widget.is_ancestor(&self.root) && widget.is_mapped() && widget.is_sensitive()
            });
        match back {
            Some(widget) if widget.grab_focus() => {}
            _ => gtk::prelude::GtkWindowExt::set_focus(&window, None::<&gtk::Widget>),
        }
    }

    async fn start(self: Rc<Self>, request: ComposeRequest) {
        match request {
            ComposeRequest::Reply { .. } | ComposeRequest::QuickReply { .. } => {
                self.widgets.loading.set_label(&tr!("composer-getting-message"));
            }
            ComposeRequest::ServerDraft(message) => {
                self.getting.set(Some(message));
                self.widgets.loading.set_label(&tr!("composer-getting-message"));
            }
            ComposeRequest::New { .. } => self.fresh.set(true),
            _ => {}
        }
        let prepared = self.prepare(request).await;
        self.getting.set(None);
        let Some(prepared) = prepared else {
            return;
        };
        let filter = self.editor.engine().filter().await;
        let prepared = match (prepared, filter) {
            (Err(problem), _) => {
                self.show_problem(&problem);
                return;
            }
            (Ok(_), None) => {
                self.show_problem(&tr!("composer-unsafe-filter"));
                return;
            }
            (Ok(_), Some(_)) if !crate::webview::web_views_allowed().await => {
                self.show_problem(&tr!("composer-unsafe-sandbox"));
                return;
            }
            (Ok(prepared), Some(filter)) => {
                self.editor.engine().set_blobs(self.backend.blobs());
                self.editor.load(&filter);
                prepared
            }
        };
        self.fill(prepared);
        let account = self.account.get();
        let limit = self.backend.submission_limit(account).await;
        self.limit.set(limit);
        self.update_size();
    }

    /// The draft for `request`; `None` when this card is gone: another one has the draft, or the
    /// user won't forward the message without the files it lacks. A card just closed may still
    /// be saving the draft: then it is read again once that card has.
    async fn prepare(self: &Rc<Self>, request: ComposeRequest) -> Option<Result<Prepared, String>> {
        loop {
            let card = self.clone();
            let ask = Box::new(move |names| -> Local<bool> {
                Box::pin(async move { !card.released.get() && card.forward_without(names).await })
            });
            let prepared = match self.backend.prepare(request.clone(), ask).await {
                Ok(Some(prepared)) => prepared,
                Ok(None) => {
                    if !self.released.get() {
                        self.ending.set(Ending::Closed);
                        self.finish();
                    }
                    return None;
                }
                Err(problem) => return Some(Err(problem)),
            };
            let id = prepared.id;
            let other = || {
                super::composers()
                    .into_iter()
                    .find(|other| other.id() == Some(id) && !Rc::ptr_eq(&other.inner, self))
            };
            match other() {
                None => {
                    // At once, so that a third card finds this one.
                    self.id.set(Some(id));
                    return Some(Ok(prepared));
                }
                Some(open) if !open.is_closing() => {
                    let focus = self.holds_focus();
                    self.ending.set(Ending::Closed);
                    self.finish();
                    open.show(focus);
                    return None;
                }
                Some(_) => {
                    while other().is_some_and(|other| other.is_closing()) {
                        glib::timeout_future(Duration::from_millis(20)).await;
                    }
                }
            }
        }
    }

    /// Whether to forward the message without the files `names`, which couldn't be had.
    async fn forward_without(&self, names: Vec<String>) -> bool {
        let dialog = adw::AlertDialog::builder()
            .heading(tr!("composer-lacking-heading"))
            .body(tr!(
                "composer-lacking-body",
                names = names.join("\n"),
                count = names.len()
            ))
            .default_response("cancel")
            .close_response("cancel")
            .build();
        dialog.set_widget_name("composer-lacking-dialog");
        dialog.add_response("cancel", &tr!("composer-lacking-cancel"));
        dialog.add_response("forward", &tr!("composer-lacking-forward"));
        dialog.choose_future(Some(&self.root)).await == "forward"
    }

    fn show_problem(&self, problem: &str) {
        self.widgets.problem.set_label(problem);
        self.widgets.body.set_visible_child_name("problem");
    }

    fn fill(self: &Rc<Self>, prepared: Prepared) {
        let Prepared {
            id,
            draft,
            senders,
            title,
            fresh,
            restored,
        } = prepared;
        self.html_signature_due.set(fresh);
        self.restored.set(restored);
        self.id.set(Some(id));
        self.account.set(draft.account);
        self.request_title.replace(title);
        *self.domain.borrow_mut() = id_domain(&draft.from.email);
        let own = |sender: &Sender| sender.account == draft.account;
        let index = senders
            .iter()
            .position(|sender| {
                own(sender) && sealwax_domain::address::same(&sender.address.email, &draft.from.email)
            })
            .or_else(|| senders.iter().position(own))
            .unwrap_or(0);
        while let Some(row) = self.widgets.from_list.row_at_index(0) {
            self.widgets.from_list.remove(&row);
        }
        for (position, sender) in senders.iter().enumerate() {
            let label = gtk::Label::builder()
                .label(sender_text(sender))
                .xalign(0.0)
                .build();
            let row = gtk::ListBoxRow::builder().child(&label).build();
            row.set_widget_name(&format!("composer-from-{position}"));
            self.widgets.from_list.append(&row);
        }
        self.widgets.from.set_sensitive(!senders.is_empty());
        self.senders.replace(senders);
        self.sender.set(index);
        self.show_sender();
        self.widgets.to.set_addresses(&draft.to);
        self.widgets.cc.set_addresses(&draft.cc);
        self.widgets.bcc.set_addresses(&draft.bcc);
        if !draft.cc.is_empty() || !draft.bcc.is_empty() {
            self.show_cc_bcc(None);
        }
        self.widgets.subject.set_text(&draft.subject);
        self.show_title();
        let (styled, parts): (Vec<DraftPart>, Vec<DraftPart>) = draft
            .parts
            .iter()
            .cloned()
            .partition(|part| identity::is_styled_signature(&draft, part));
        // One of an earlier version's type is saved as this version's.
        let styled = styled.into_iter().next().map(|part| DraftPart {
            mime_type: identity::STYLED_SIGNATURE_TYPE.to_owned(),
            ..part
        });
        self.styled_signature.replace(styled);
        let (inline, attached): (Vec<DraftPart>, Vec<DraftPart>) = parts
            .into_iter()
            .partition(|part| part.content_id.is_some());
        for part in inline {
            if let Some(content_id) = part.content_id {
                self.editor.add_part(
                    content_id,
                    InlineImage {
                        mime_type: part.mime_type,
                        blob: part.blob,
                        size: part.size,
                        name: part.name,
                    },
                );
            }
        }
        self.widgets.tray.set_parts(&attached);
        let protection = draft.protection.clone();
        self.base.replace(Some(draft));
        self.show_protection(&protection);
        self.actions.set_applies(ActionId::Send, true);
        self.let_write(true);
    }

    /// Whether the fields take anything: not before the draft is in them, which would replace it.
    fn let_write(&self, on: bool) {
        for field in [&self.widgets.to, &self.widgets.cc, &self.widgets.bcc] {
            field.entry().set_editable(on);
        }
        self.widgets.subject.set_editable(on);
        self.actions.set_applies(ActionId::AttachFile, on);
    }

    // Signing and encrypting (ADR-032).

    /// The toggles as `protection` has them, and whether GnuPG is there to use them; the
    /// draft isn't changed.
    fn show_protection(self: &Rc<Self>, protection: &Protection) {
        let available = crate::pgp::shared().is_some();
        for (button, on, id) in [
            (&self.widgets.sign, protection.sign, ActionId::SignMessage),
            (&self.widgets.encrypt, protection.encrypt, ActionId::EncryptMessage),
        ] {
            // Set before the handler can see it: `set_protection` finds no change.
            button.set_active(on);
            button.set_sensitive(available || on);
            let tooltip = if available {
                id.title()
            } else {
                crate::pgp::unavailable()
            };
            button.set_tooltip_text(Some(&tooltip));
        }
        self.actions.set_applies(ActionId::SignMessage, available);
        self.actions.set_applies(ActionId::EncryptMessage, available);
        self.actions.set_applies(ActionId::AttachPublicKey, available);
        self.refresh_keys();
    }

    /// Sign (`sign`) or Encrypt turned on or off.
    fn set_protection(self: &Rc<Self>, sign: bool, on: bool) {
        let changed = match self.base.borrow_mut().as_mut() {
            Some(base) => {
                let flag = if sign {
                    &mut base.protection.sign
                } else {
                    &mut base.protection.encrypt
                };
                std::mem::replace(flag, on) != on
            }
            None => false,
        };
        if changed {
            self.changed();
            self.refresh_keys();
        }
    }

    fn protection(&self) -> Protection {
        self.base
            .borrow()
            .as_ref()
            .map(|base| base.protection.clone())
            .unwrap_or_default()
    }

    /// The account's `pgp_key` when sending from its own address.
    fn configured_key(&self) -> Option<String> {
        self.senders
            .borrow()
            .get(self.sender.get())
            .and_then(|sender| sender.pgp_key.clone())
    }

    /// Looks the recipients' keys up again while Encrypt is on, and says what is missing or
    /// unverified under the fields.
    fn refresh_keys(self: &Rc<Self>) {
        let lookup = self.keys_lookup.get() + 1;
        self.keys_lookup.set(lookup);
        if !self.protection().encrypt || crate::pgp::shared().is_none() {
            self.widgets.keys.set_visible(false);
            return;
        }
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let Some(inner) = weak.upgrade() else {
                return;
            };
            let Some(draft) = inner.collect_fields() else {
                return;
            };
            let from = draft.from.email.clone();
            let configured = inner.configured_key();
            drop(inner);
            let outcome = crate::pgp::plan(draft, configured).await;
            let Some(inner) = weak.upgrade() else {
                return;
            };
            if inner.keys_lookup.get() != lookup {
                return;
            }
            match crate::pgp::keys_line(&outcome, &from) {
                Some(line) => {
                    inner.widgets.keys.set_label(&line);
                    inner.widgets.keys.set_visible(true);
                }
                None => inner.widgets.keys.set_visible(false),
            }
        });
    }

    /// The draft's addresses and protection as the fields hold them now, without the body.
    fn collect_fields(&self) -> Option<Draft> {
        let base = self.base.borrow().clone()?;
        let from = self
            .senders
            .borrow()
            .get(self.sender.get())
            .map(|sender| sender.address.clone())
            .unwrap_or_else(|| base.from.clone());
        Some(Draft {
            from,
            to: self.widgets.to.addresses(),
            cc: self.widgets.cc.addresses(),
            bcc: self.widgets.bcc.addresses(),
            ..base
        })
    }

    /// Asks the user which key to encrypt to for each address with several, in turn; the
    /// picks go into the draft. `false` when the user cancelled.
    async fn pick_keys(
        self: &Rc<Self>,
        choices: Vec<(String, Vec<sealwax_domain::compose::protect::Candidate>)>,
    ) -> bool {
        for (address, candidates) in choices {
            let Some(fingerprint) = self.pick_key(&address, &candidates).await else {
                return false;
            };
            if let Some(base) = self.base.borrow_mut().as_mut() {
                base.protection.pick(&address, &fingerprint);
            }
            self.changed();
        }
        true
    }

    /// One address's key, from the user: `None` when they cancelled.
    async fn pick_key(
        &self,
        address: &str,
        candidates: &[sealwax_domain::compose::protect::Candidate],
    ) -> Option<String> {
        let list = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(6)
            .build();
        let mut group: Option<gtk::CheckButton> = None;
        let mut buttons = Vec::new();
        for (at, candidate) in candidates.iter().enumerate() {
            let label = format!(
                "{}\n{}",
                candidate.user_id,
                crate::pgp::grouped(&candidate.fingerprint)
            );
            let button = gtk::CheckButton::builder().label(&label).build();
            button.set_widget_name(&format!("composer-key-{at}"));
            if let Some(first) = &group {
                button.set_group(Some(first));
            } else {
                button.set_active(true);
                group = Some(button.clone());
            }
            list.append(&button);
            buttons.push((button, candidate.fingerprint.clone()));
        }
        let dialog = adw::AlertDialog::builder()
            .heading(tr!("composer-pick-key-heading", address = address))
            .body(tr!("composer-pick-key-body"))
            .extra_child(&list)
            .default_response("use")
            .close_response("cancel")
            .build();
        dialog.set_widget_name("composer-pick-key-dialog");
        dialog.add_response("cancel", &tr!("dialog-cancel"));
        dialog.add_response("use", &tr!("composer-pick-key-use"));
        dialog.set_response_appearance("use", adw::ResponseAppearance::Suggested);
        let window = self.window();
        let answer = dialog.choose_future(window.as_ref()).await;
        (answer == "use")
            .then(|| {
                buttons
                    .iter()
                    .find(|(button, _)| button.is_active())
                    .map(|(_, fingerprint)| fingerprint.clone())
            })
            .flatten()
    }

    /// Attaches the user's public key (Attach My Public Key).
    async fn attach_public_key(self: Rc<Self>) {
        let Some(blobs) = self.backend.blobs() else {
            self.toast(&tr!("composer-key-store-closed"));
            return;
        };
        let Some(from) = self.collect_fields().map(|draft| draft.from.email) else {
            return;
        };
        let _coming = Coming::new(&self, |inner| &inner.files);
        let (fingerprint, key) =
            match crate::pgp::own_public_key(from, self.configured_key()).await {
                Ok(found) => found,
                Err(why) => {
                    self.not_added(why);
                    return;
                }
            };
        let name = sealwax_domain::compose::protect::public_key_name(&fingerprint);
        self.add_file(
            &name,
            attachments::add_bytes(blobs, name.clone(), "application/pgp-keys".to_owned(), key),
        );
    }

    fn show_sender(&self) {
        let senders = self.senders.borrow();
        if let Some(sender) = senders.get(self.sender.get()) {
            self.widgets.from_label.set_label(&sender_text(sender));
        }
    }

    fn choose_sender(self: &Rc<Self>, index: usize) {
        let Some(sender) = self.senders.borrow().get(index).cloned() else {
            return;
        };
        if index == self.sender.get() || self.held.get() > 0 {
            return;
        }
        self.sender.set(index);
        self.show_sender();
        if let Some(base) = self.base.borrow_mut().as_mut() {
            if !super::store_backend::same_domain(&base.message_id, &sender.address.email) {
                base.message_id = super::store_backend::message_id(&sender.address.email);
            }
            // Another account's sender: the draft goes with it (issue #7).
            base.account = sender.account;
        }
        if self.account.replace(sender.account) != sender.account {
            let weak = Rc::downgrade(self);
            let limit = self.backend.submission_limit(sender.account);
            glib::spawn_future_local(async move {
                let limit = limit.await;
                if let Some(inner) = weak.upgrade()
                    && inner.account.get() == sender.account
                {
                    inner.limit.set(limit);
                    inner.update_size();
                }
            });
        }
        let signature = sender
            .signature
            .as_deref()
            .and_then(sealwax_domain::compose::identity::signature)
            .map(|signature| signature.html)
            .unwrap_or_default();
        self.styled_signature.replace(None);
        self.editor.eval_detached(&format!(
            "sealwaxComposer.setSignature({})",
            super::js::literal(&signature)
        ));
        self.changed();
        self.refresh_keys();
        self.insert_html_signature(index);
    }

    /// A draft opened again with a designed signature shows it styled, from its hidden part.
    fn show_styled_signature(self: &Rc<Self>) {
        let (Some(part), Some(blobs)) =
            (self.styled_signature.borrow().clone(), self.backend.blobs())
        else {
            return;
        };
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let read = gio::spawn_blocking(move || blobs.get(&part.blob)).await;
            let Some(inner) = weak.upgrade() else {
                return;
            };
            if let Ok(Ok(data)) = read
                && let Ok(styled) = String::from_utf8(data)
            {
                inner.editor.eval_detached(&format!(
                    "sealwaxComposer.setStyledSignature({})",
                    super::js::literal(&styled)
                ));
            }
        });
    }

    /// The HTML signature of the sender in place `index` (issue #6), once it is read, in place
    /// of the plain one; when it can't be used, the plain one stays and a toast says why.
    fn insert_html_signature(self: &Rc<Self>, index: usize) {
        let Some(sender) = self.senders.borrow().get(index).cloned() else {
            return;
        };
        let Some(path) = sender.signature_html.clone() else {
            return;
        };
        let read = self
            .backend
            .html_signature(path, id_domain(&sender.address.email));
        let coming = Coming::new(self, |inner| &inner.signatures);
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let _coming = coming;
            let read = read.await;
            let Some(inner) = weak.upgrade() else {
                return;
            };
            if inner.sender.get() != index {
                return;
            }
            match read {
                Ok(signature) => {
                    for (content_id, image) in signature.images {
                        inner.editor.add_part(content_id, image);
                    }
                    let script = match signature.styled {
                        Some((styled, part)) => {
                            inner.styled_signature.replace(Some(part));
                            format!(
                                "sealwaxComposer.setStyledSignature({})",
                                super::js::literal(&styled)
                            )
                        }
                        None => {
                            inner.styled_signature.replace(None);
                            format!(
                                "sealwaxComposer.setSignature({})",
                                super::js::literal(&signature.block.html)
                            )
                        }
                    };
                    let _ = inner.editor.eval(&script).await;
                    inner.changed();
                }
                Err(why) => {
                    let text = if sender.signature.is_some() {
                        tr!("composer-signature-failed-plain", why = why)
                    } else {
                        tr!("composer-signature-failed-none", why = why)
                    };
                    inner.toast(&text);
                }
            }
        });
    }

    fn editor_event(self: &Rc<Self>, event: EditorEvent) {
        match event {
            EditorEvent::Ready => {
                let inner = self.clone();
                glib::spawn_future_local(async move { inner.ready().await });
            }
            EditorEvent::Input => self.changed(),
            EditorEvent::State(state) => self.show_state(&state),
            EditorEvent::History { undo, redo } => {
                if self.loaded.get() {
                    self.actions.set_applies(ActionId::ComposerUndo, undo);
                    self.actions.set_applies(ActionId::ComposerRedo, redo);
                }
            }
            EditorEvent::Image {
                token,
                mime_type,
                data,
                name,
            } => self.store_image(token, mime_type, data, name),
            EditorEvent::File {
                name,
                mime_type,
                data,
            } => {
                let Some(blobs) = self.backend.blobs() else {
                    self.not_added(tr!("composer-attachments-store-closed"));
                    return;
                };
                self.add_file(
                    &name.clone(),
                    attachments::add_base64(blobs, name, mime_type, data),
                );
            }
            EditorEvent::Transfer { kind, mode, stats } => {
                tracing::debug!(
                    kind,
                    mode,
                    handlers = stats.as_ref().map_or(0, |stats| stats.handlers),
                    remote = stats.as_ref().map_or(0, |stats| stats.remote),
                    "composer: a paste or drop was cleaned"
                );
            }
            EditorEvent::Reading => {
                self.waiting.take();
            }
            EditorEvent::NotRead { name, problem } => {
                tracing::info!("composer: {problem}");
                self.not_added(if name.is_empty() {
                    tr!("composer-image-failed")
                } else {
                    tr!("composer-attach-failed", name = name)
                });
            }
            EditorEvent::Crashed { reading } => {
                self.loaded.set(false);
                self.stopped.set(true);
                if reading {
                    self.not_added(tr!("composer-editor-stopped"));
                } else {
                    self.toast(&tr!("composer-editor-stopped"));
                }
                self.waiting.take();
            }
        }
    }

    async fn ready(self: Rc<Self>) {
        let html = self
            .base
            .borrow()
            .as_ref()
            .map(|draft| draft.html.clone())
            .unwrap_or_default();
        if !self.editor.set_content(&html).await {
            tracing::warn!("composer: the page didn't take the draft's body");
            return;
        }
        self.widgets.body.set_visible_child_name("editor");
        self.loaded.set(true);
        for id in EDITING {
            self.actions.set_applies(id, true);
        }
        let (undo, redo) = self.editor.history();
        self.actions.set_applies(ActionId::ComposerUndo, undo);
        self.actions.set_applies(ActionId::ComposerRedo, redo);
        if !self.widgets.to.is_empty() {
            let _ = self.editor.eval("sealwaxComposer.caretAtStart()").await;
        }
        // Unless the user went elsewhere while the draft was prepared.
        if self.focus_on_ready.get() && self.holds_focus() {
            self.take_focus();
        }
        if self.html_signature_due.replace(false) {
            self.insert_html_signature(self.sender.get());
        } else {
            self.show_styled_signature();
        }
    }

    /// Whether the keyboard focus is in the card, or nowhere in its window.
    fn holds_focus(&self) -> bool {
        self.window().is_some_and(|window| {
            gtk::prelude::GtkWindowExt::focus(&window)
                .is_none_or(|focus| focus.is_ancestor(&self.root))
        })
    }

    fn show_state(&self, state: &BlockState) {
        for (id, button) in &self.widgets.format {
            let pressed = match id {
                ActionId::Bold => state.bold,
                ActionId::Italic => state.italic,
                ActionId::Underline => state.underline,
                ActionId::Strikethrough => state.strikethrough,
                ActionId::BulletedList => state.bulleted,
                ActionId::NumberedList => state.numbered,
                ActionId::InsertLink => !state.link.is_empty(),
                ActionId::Quote => state.quote,
                ActionId::Indent => state.indent,
                _ => continue,
            };
            if pressed {
                button.add_css_class("sw-pressed");
            } else {
                button.remove_css_class("sw-pressed");
            }
        }
        self.widgets
            .style_label
            .set_label(&style_name(&state.block));
    }

    fn run(self: &Rc<Self>, id: ActionId) {
        // These three see to it themselves.
        let ends = [ActionId::Send, ActionId::DiscardDraft, ActionId::CloseComposer];
        if self.held.get() > 0 && !ends.contains(&id) {
            return;
        }
        let editor = &self.editor;
        match id {
            ActionId::Send => {
                self.send();
                return;
            }
            ActionId::AttachFile => {
                let inner = self.clone();
                glib::spawn_future_local(async move { inner.attach().await });
                return;
            }
            ActionId::ShowCcBcc => {
                self.show_cc_bcc(Some(CcFocus::Cc));
                return;
            }
            ActionId::SignMessage => {
                let button = &self.widgets.sign;
                button.set_active(!button.is_active());
                return;
            }
            ActionId::EncryptMessage => {
                let button = &self.widgets.encrypt;
                button.set_active(!button.is_active());
                return;
            }
            ActionId::AttachPublicKey => {
                let inner = self.clone();
                glib::spawn_future_local(async move { inner.attach_public_key().await });
                return;
            }
            ActionId::DiscardDraft => {
                let inner = self.clone();
                glib::spawn_future_local(async move { inner.discard().await });
                return;
            }
            ActionId::CloseComposer => {
                self.close();
                return;
            }
            ActionId::InsertLink => {
                let inner = self.clone();
                glib::spawn_future_local(async move { inner.insert_link().await });
                return;
            }
            ActionId::PasteAsText => {
                self.paste_text();
                return;
            }
            ActionId::Bold => editor.command("Bold"),
            ActionId::Italic => editor.command("Italic"),
            ActionId::Underline => editor.command("Underline"),
            ActionId::Strikethrough => editor.command("Strikethrough"),
            ActionId::BulletedList => editor.command("InsertUnorderedList"),
            ActionId::NumberedList => editor.command("InsertOrderedList"),
            ActionId::Quote if editor.block().quote => editor.command("Outdent"),
            ActionId::Quote => editor.command_with("FormatBlock", "blockquote"),
            ActionId::Indent => editor.command("Indent"),
            ActionId::Outdent => editor.command("Outdent"),
            ActionId::ClearFormatting => editor.command("RemoveFormat"),
            ActionId::ComposerUndo => editor.command(webkit6::EDITING_COMMAND_UNDO),
            ActionId::ComposerRedo => editor.command(webkit6::EDITING_COMMAND_REDO),
            _ => return,
        }
        editor.view().grab_focus();
    }

    fn set_style(&self, tag: &str) {
        if STYLES.contains(&tag) {
            self.editor.command_with("FormatBlock", tag);
            self.editor.view().grab_focus();
        }
    }

    fn show_cc_bcc(&self, focus: Option<CcFocus>) {
        self.widgets.cc.widget().set_visible(true);
        self.widgets.bcc.widget().set_visible(true);
        self.widgets.cc_bcc.set_visible(false);
        match focus {
            Some(CcFocus::Cc) => {
                self.widgets.cc.entry().grab_focus();
            }
            Some(CcFocus::Bcc) => {
                self.widgets.bcc.entry().grab_focus();
            }
            None => {}
        }
    }

    fn toast(&self, text: &str) {
        self.widgets.toasts.add_toast(crate::window::plain_toast(text));
    }

    /// Says that a file or an image couldn't be added: now, or when the card that waits for it
    /// to go stays.
    fn not_added(&self, text: String) {
        match &mut *self.not_added.borrow_mut() {
            Some(texts) => texts.push(text),
            None => self.toast(&text),
        }
    }

    // Autosave.

    /// A field or the attachments changed, perhaps before the body has loaded.
    fn field_changed(self: &Rc<Self>) {
        if self.base.borrow().is_some() {
            self.note_change();
        }
    }

    fn changed(self: &Rc<Self>) {
        if self.loaded.get() {
            self.note_change();
        }
    }

    /// The body or a field changed: save at most `MAX_BEHIND` after the first unsaved change,
    /// and `IDLE_SAVE` after the last.
    fn note_change(self: &Rc<Self>) {
        if self.ending.get() != Ending::Open {
            return;
        }
        self.edited.set(self.edited.get() + 1);
        let now = Instant::now();
        self.edits.push(now);
        self.last_edit.set(Some(now));
        if self.first_dirty.get().is_none() {
            self.first_dirty.set(Some(now));
        }
        self.dirty.set(true);
        self.schedule();
    }

    fn schedule(self: &Rc<Self>) {
        if self.saving.get() || self.claimed.get() || !self.dirty.get() {
            return;
        }
        let (Some(first), Some(last)) = (self.first_dirty.get(), self.last_edit.get()) else {
            return;
        };
        let due = (last + IDLE_SAVE).min(first + MAX_BEHIND);
        let wait = due.saturating_duration_since(Instant::now());
        self.cancel_timer();
        let weak = Rc::downgrade(self);
        let source = glib::timeout_add_local_once(wait, move || {
            if let Some(inner) = weak.upgrade() {
                inner.timer.replace(None);
                glib::spawn_future_local(async move {
                    if !inner.claimed.get() {
                        inner.save().await;
                    }
                });
            }
        });
        self.timer.replace(Some(source));
    }

    fn cancel_timer(&self) {
        if let Some(source) = self.timer.take() {
            source.remove();
        }
    }

    /// Saves the draft as it is now; returns whether the backend kept it. The save runs to its
    /// end whether or not the caller goes on waiting for it.
    async fn save(self: &Rc<Self>) -> bool {
        let Some(id) = self.id.get() else {
            return false;
        };
        if self.saving.replace(true) {
            return false;
        }
        let inner = self.clone();
        let saved = glib::spawn_future_local(async move { inner.save_now(id).await });
        saved.await.unwrap_or(false)
    }

    async fn save_now(self: &Rc<Self>, id: DraftId) -> bool {
        self.dirty.set(false);
        self.first_dirty.set(None);
        let saved = match self.collect().await {
            Some((draft, Body::Kept)) => {
                // What the rest of the card holds is saved; the body is tried again.
                let since = Instant::now();
                self.dirty.set(true);
                if self.first_dirty.get().is_none() {
                    self.first_dirty.set(Some(since));
                }
                self.last_edit.set(Some(since));
                let kept = self.backend.save(id, draft).await;
                kept.and(Err("the editor didn't answer".to_owned()))
            }
            Some((draft, _)) => self.backend.save(id, draft).await,
            None => Err("nothing to save".to_owned()),
        };
        self.saving.set(false);
        self.waiting.take();
        match &saved {
            Ok(()) => {
                let time = glib::DateTime::now_local()
                    .and_then(|now| now.format("%H:%M"))
                    .map(|time| time.to_string())
                    .unwrap_or_default();
                self.widgets
                    .saved
                    .set_label(&tr!("composer-draft-saved", time = time));
                self.widgets.saved.set_visible(true);
            }
            Err(problem) => {
                tracing::warn!("composer: the draft could not be saved: {problem}");
                self.widgets.saved.set_label(&tr!("composer-draft-not-saved"));
                self.widgets.saved.set_visible(true);
            }
        }
        if self.dirty.get() && self.ending.get() == Ending::Open {
            self.schedule();
        }
        saved.is_ok()
    }

    async fn wait_while(&self, busy: &Cell<bool>) {
        self.wait_until(|| !busy.get()).await;
    }

    async fn wait_until(&self, done: impl Fn() -> bool) {
        while !done() {
            let (sender, done) = async_channel::bounded(1);
            self.waiting.borrow_mut().push(sender);
            // Nothing is sent: the sender is dropped when what runs is done.
            let _ = done.recv().await;
        }
    }

    /// The claim, unless Send, Discard or Close has it.
    fn claim(self: &Rc<Self>) -> Option<Claim> {
        if self.claimed.replace(true) {
            return None;
        }
        self.cancel_timer();
        Some(Claim(self.clone()))
    }

    /// The claim once nothing else has it; the card may have ended by then.
    async fn claim_next(self: &Rc<Self>) -> Claim {
        loop {
            self.wait_while(&self.claimed).await;
            if let Some(claim) = self.claim() {
                return claim;
            }
        }
    }

    async fn leave(self: &Rc<Self>) {
        let _claim = self.claim_next().await;
        if self.ending.get() != Ending::Open {
            return;
        }
        if self.is_adding() {
            // The words first: whoever waits for this may not wait for the files too.
            self.save_last().await;
        }
        let _ = self.files_in().await;
        self.save_last().await;
        if let Some(id) = self.id.get() {
            self.backend.close(id);
        }
        self.ending.set(Ending::Closed);
        self.finish();
    }

    /// Whether files, images or a signature are still on their way into the draft.
    fn is_adding(&self) -> bool {
        self.is_adding_files() || self.signatures.get() > 0
    }

    fn is_adding_files(&self) -> bool {
        self.widgets.tray.busy() > 0 || self.files.get() > 0 || self.editor.is_reading()
    }

    /// Waits until nothing is still being added; `Err` when some of it couldn't be, which the
    /// card has said then.
    async fn files_in(&self) -> Result<(), Unkept> {
        let gathering = Gathering::new(self);
        self.editor.caught_up().await;
        while self.is_adding() {
            self.wait_until(|| !self.is_adding()).await;
            // What was read in the page may have become an image to store.
            self.editor.caught_up().await;
        }
        let failed = self.not_added.borrow().as_ref().is_some_and(|texts| !texts.is_empty());
        drop(gathering);
        if failed { Err(Unkept::Files) } else { Ok(()) }
    }

    /// Everything the card holds is in its draft, or why not.
    async fn keep(self: &Rc<Self>) -> Result<(), Unkept> {
        if self.base.borrow().is_none() {
            // Nothing was prepared, and nothing is written before ([`Inner::let_write`]).
            return Ok(());
        }
        self.files_in().await?;
        if self.save_last().await {
            Ok(())
        } else {
            Err(Unkept::Draft)
        }
    }

    /// The last save, before the card goes, with what was typed while an earlier one ran.
    async fn save_last(self: &Rc<Self>) -> bool {
        self.wait_while(&self.saving).await;
        loop {
            let before = self.edited.get();
            let saved = self.save().await;
            if !saved || self.edited.get() == before {
                return saved;
            }
        }
    }

    /// The draft as the window holds it now, and where its body comes from.
    async fn collect(&self) -> Option<(Draft, Body)> {
        let base = self.base.borrow().clone()?;
        let domain = self.domain.borrow().clone();
        // Before the body is loaded the page holds nothing, and nothing can be typed.
        let read = if self.loaded.get() {
            self.editor.serialize(&domain).await
        } else {
            None
        };
        let source = match &read {
            Some(_) => Body::Read,
            None if self.stopped.get() => Body::Lost,
            None if self.loaded.get() => Body::Kept,
            None => Body::Opening,
        };
        let (html, cids) = match read {
            Some(serialized) => {
                let body = (serialized.html, serialized.cids);
                self.last_body.replace(Some(body.clone()));
                body
            }
            None if self.last_body.borrow().is_some() => {
                self.last_body.borrow().clone().unwrap_or_default()
            }
            None => {
                let cids = base
                    .parts
                    .iter()
                    .filter_map(|part| part.content_id.clone())
                    .collect();
                (base.html.clone(), cids)
            }
        };
        let mut parts = self.widgets.tray.parts();
        if let Some(part) = self.styled_signature.borrow().clone() {
            parts.push(part);
        }
        let images = self.editor.parts();
        let mut seen = HashSet::new();
        for cid in cids {
            if !seen.insert(cid.clone()) {
                continue;
            }
            if let Some(image) = images.get(&cid) {
                let name = if image.name.is_empty() {
                    let extension = image
                        .mime_type
                        .rsplit('/')
                        .next()
                        .unwrap_or("png")
                        .replace("jpeg", "jpg");
                    format!("image-{}.{extension}", seen.len())
                } else {
                    image.name.clone()
                };
                parts.push(DraftPart {
                    name: sealwax_domain::attachment::safe_file_name(Some(&name), &image.mime_type),
                    mime_type: image.mime_type.clone(),
                    size: image.size,
                    blob: image.blob,
                    content_id: Some(cid),
                });
            }
        }
        let from = self
            .senders
            .borrow()
            .get(self.sender.get())
            .map(|sender| sender.address.clone())
            .unwrap_or_else(|| base.from.clone());
        let draft = Draft {
            from,
            to: self.widgets.to.addresses(),
            cc: self.widgets.cc.addresses(),
            bcc: self.widgets.bcc.addresses(),
            subject: self.widgets.subject.text().to_string(),
            html,
            parts,
            ..base
        };
        Some((draft, source))
    }

    // Images and attachments.

    fn store_image(self: &Rc<Self>, token: String, mime_type: String, data: String, name: String) {
        if !self.adopting.borrow_mut().insert(token.clone()) {
            return;
        }
        let coming = Coming::new(self, |inner| &inner.files);
        let blobs = self.backend.blobs();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let _coming = coming;
            let stored = match blobs {
                Some(blobs) => {
                    attachments::gate().await;
                    let stored = gio::spawn_blocking(move || {
                        let bytes = glib::base64_decode(&data);
                        let size = bytes.len() as u64;
                        blobs.put(&bytes).map(|blob| (blob, size)).ok()
                    });
                    stored
                        .await
                        .ok()
                        .flatten()
                        .ok_or_else(|| tr!("composer-image-failed"))
                }
                None => Err(tr!("composer-images-store-closed")),
            };
            let Some(inner) = weak.upgrade() else {
                return;
            };
            inner.adopting.borrow_mut().remove(&token);
            match stored {
                Ok((blob, size)) => {
                    let content_id = format!("{token}@{}", inner.domain.borrow());
                    inner.editor.add_part(
                        content_id.clone(),
                        InlineImage {
                            mime_type,
                            blob,
                            size,
                            name,
                        },
                    );
                    inner.editor.adopt(&token, &content_id).await;
                    inner.update_size();
                    inner.changed();
                }
                Err(why) => {
                    inner.editor.forget_image(&token).await;
                    inner.not_added(why);
                    inner.changed();
                }
            }
        });
    }

    async fn attach(self: Rc<Self>) {
        let paths = match chooser_answer() {
            Some(paths) => paths,
            None => {
                let dialog = gtk::FileDialog::builder()
                    .title(tr!("composer-attach-files"))
                    .modal(true)
                    .build();
                let window = self.window();
                let Ok(files) = dialog.open_multiple_future(window.as_ref()).await else {
                    return;
                };
                (0..files.n_items())
                    .filter_map(|index| files.item(index).and_downcast::<gio::File>())
                    .filter_map(|file| file.path())
                    .collect()
            }
        };
        self.attach_paths(paths);
    }

    fn attach_paths(self: &Rc<Self>, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        let Some(blobs) = self.backend.blobs() else {
            self.toast(&tr!("composer-attachments-store-closed"));
            return;
        };
        for path in paths {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.add_file(&name, attachments::add_path(blobs.clone(), path));
        }
    }

    /// A card for the file `name` while `adding` stores it.
    fn add_file(self: &Rc<Self>, name: &str, adding: Local<Added>) {
        let weak = Rc::downgrade(self);
        self.widgets.tray.add(name, adding, move |name, _| {
            if let Some(inner) = weak.upgrade() {
                inner.not_added(tr!("composer-attach-failed", name = name));
            }
        });
    }

    /// Files dropped on the window: images over the body go inline, everything else is
    /// attached.
    fn drop_files(self: &Rc<Self>, paths: Vec<PathBuf>, over_body: bool) {
        if self.base.borrow().is_none() {
            return;
        }
        let images = over_body
            && self.loaded.get()
            && paths.iter().all(|path| {
                let name = path.to_string_lossy();
                let (content_type, _) = gio::content_type_guess(Some(name.as_ref()), None);
                gio::content_type_get_mime_type(&content_type).is_some_and(|mime| {
                    matches!(
                        mime.as_str(),
                        "image/png" | "image/jpeg" | "image/gif" | "image/webp"
                    )
                })
            });
        if !images {
            self.attach_paths(paths);
            return;
        }
        let Some(blobs) = self.backend.blobs() else {
            self.toast(&tr!("composer-images-store-closed"));
            return;
        };
        for path in paths {
            let weak = Rc::downgrade(self);
            let adding = attachments::add_path(blobs.clone(), path);
            let coming = Coming::new(self, |inner| &inner.files);
            glib::spawn_future_local(async move {
                let _coming = coming;
                let added = adding.await;
                let Some(inner) = weak.upgrade() else {
                    return;
                };
                match added {
                    Ok(part) => {
                        let token = glib::uuid_string_random().replace('-', "");
                        let content_id = format!("{token}@{}", inner.domain.borrow());
                        inner.editor.add_part(
                            content_id.clone(),
                            InlineImage {
                                mime_type: part.mime_type,
                                blob: part.blob,
                                size: part.size,
                                name: part.name.clone(),
                            },
                        );
                        let script = format!(
                            "sealwaxComposer.insertImage({}, {})",
                            super::js::literal(&content_id),
                            super::js::literal(&part.name)
                        );
                        if inner.editor.eval(&script).await.is_err() {
                            inner.not_added(tr!("composer-image-failed"));
                        }
                        inner.update_size();
                    }
                    Err(_) => inner.not_added(tr!("composer-image-failed")),
                }
            });
        }
    }

    /// The encoded size against the account's limit: a warning in the footer when over, else
    /// one that a restored draft may have been sent already.
    fn update_size(&self) {
        let size = self.size();
        let over = self.limit.get().filter(|limit| size > *limit);
        match over {
            Some(limit) => {
                self.widgets.warning.set_label(&tr!(
                    "composer-too-large-warning",
                    size = glib::format_size(size).to_string(),
                    limit = glib::format_size(limit).to_string()
                ));
                self.widgets.warning.set_visible(true);
            }
            None => {
                let restored = self.restored.get();
                let text = restored.then(|| tr!("composer-restored-warning"));
                self.widgets.warning.set_label(&text.unwrap_or_default());
                self.widgets.warning.set_visible(restored);
            }
        }
    }

    fn size(&self) -> u64 {
        let mut parts = self.widgets.tray.parts();
        parts.extend(self.editor.parts().into_values().map(|image| DraftPart {
            name: image.name,
            mime_type: image.mime_type,
            size: image.size,
            blob: image.blob,
            content_id: None,
        }));
        let draft = Draft {
            subject: self.widgets.subject.text().to_string(),
            parts,
            ..Draft::default()
        };
        mime::estimate(&draft)
    }

    // Send, discard and close.

    fn send(self: &Rc<Self>) {
        let Some(id) = self.id.get() else {
            return;
        };
        if self.ending.get() != Ending::Open || self.closing.get() {
            return;
        }
        // One Send at a time: a second could queue again what Undo has just taken back.
        let Some(claim) = self.claim() else {
            return;
        };
        // From here, not from when the task runs: what goes out is what the card holds now.
        let held = Held::new(self);
        let inner = self.clone();
        glib::spawn_future_local(async move {
            let (_claim, _held) = (claim, held);
            inner.send_held(id).await;
        });
    }

    async fn send_held(self: &Rc<Self>, id: DraftId) {
        self.wait_while(&self.saving).await;
        let Some(draft) = self.to_send().await else {
            return;
        };
        match self.backend.send(id, draft).await {
            Ok(()) => {
                self.ending.set(Ending::Sent);
                self.finish();
            }
            Err(Refusal(reason)) => self.toast(&reason),
        }
    }

    /// The draft Send queues: checked, and checked again when the card changed meanwhile (the
    /// keys picked for it, a signature that came late).
    /// `None` when something is in the way; a toast has said what.
    async fn to_send(self: &Rc<Self>) -> Option<Draft> {
        loop {
            let edited = self.edited.get();
            let draft = self.checked().await?;
            if self.edited.get() == edited {
                return Some(draft);
            }
        }
    }

    async fn checked(self: &Rc<Self>) -> Option<Draft> {
        let fields = [&self.widgets.to, &self.widgets.cc, &self.widgets.bcc];
        for field in fields {
            field.commit();
        }
        if fields.iter().any(|field| field.invalid() > 0) {
            self.toast(&tr!("composer-fix-address"));
            return None;
        }
        if fields.iter().all(|field| field.addresses().is_empty()) {
            self.toast(&tr!("composer-add-recipient"));
            self.widgets.to.entry().grab_focus();
            return None;
        }
        self.wait_until(|| self.signatures.get() == 0).await;
        let (draft, body) = self.collect().await?;
        // Asked after the body is read: the page has said by then what it is still reading.
        if self.is_adding_files() {
            self.toast(&tr!("composer-wait-attachments"));
            return None;
        }
        match body {
            Body::Read => {}
            Body::Lost => {
                // The end of the text may be missing.
                self.toast(&tr!("composer-not-sent-stopped"));
                return None;
            }
            Body::Kept | Body::Opening => {
                self.toast(&tr!("composer-not-sent-not-ready"));
                return None;
            }
        }
        if !sealwax_domain::address::is_sendable(&draft.from.email) {
            self.toast(&tr!("composer-from-unsendable"));
            return None;
        }
        let size = mime::estimate(&draft);
        if let Some(limit) = self.limit.get().filter(|limit| size > *limit) {
            self.update_size();
            self.toast(&tr!(
                "composer-not-sent-too-large",
                size = glib::format_size(size).to_string(),
                limit = glib::format_size(limit).to_string()
            ));
            return None;
        }
        let draft = if draft.protection.any() {
            match crate::pgp::plan(draft.clone(), self.configured_key()).await {
                Ok(_) => draft,
                Err(Problem::Choose(choices)) => {
                    if !self.pick_keys(choices).await {
                        return None;
                    }
                    // An edit: checked again with the picks, which may leave another problem.
                    draft
                }
                Err(problem) => {
                    self.toast(&crate::pgp::problem_text(&problem, &draft.from.email));
                    return None;
                }
            }
        } else {
            draft
        };
        if self.stopped.get() {
            self.toast(&tr!("composer-not-sent-stopped"));
            return None;
        }
        Some(draft)
    }

    async fn discard(self: Rc<Self>) {
        let Some(id) = self.id.get() else {
            self.finish();
            return;
        };
        if self.ending.get() != Ending::Open || self.closing.get() {
            return;
        }
        let Some(_claim) = self.claim() else {
            return;
        };
        self.wait_while(&self.saving).await;
        let empty = self.editor.is_empty().await
            && [&self.widgets.to, &self.widgets.cc, &self.widgets.bcc]
                .iter()
                .all(|field| field.is_empty())
            && self.widgets.subject.text().trim().is_empty()
            && self.widgets.tray.parts().is_empty()
            && !self.is_adding_files();
        if !empty {
            let dialog = adw::AlertDialog::builder()
                .heading(tr!("composer-discard-heading"))
                .body(tr!("composer-discard-body"))
                .default_response("cancel")
                .close_response("cancel")
                .build();
            dialog.set_widget_name("composer-discard-dialog");
            dialog.add_response("cancel", &tr!("dialog-cancel"));
            dialog.add_response("discard", &tr!("composer-discard-confirm"));
            dialog.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
            let answer = dialog.choose_future(Some(&self.root)).await;
            if answer != "discard" {
                return;
            }
        }
        if let Err(problem) = self.backend.discard(id).await {
            tracing::warn!("composer: the draft could not be discarded: {problem}");
            self.toast(&tr!("composer-discard-failed"));
            return;
        }
        self.ending.set(Ending::Discarded);
        self.finish();
    }

    async fn insert_link(self: Rc<Self>) {
        let current = self.editor.block().link;
        let suggested = if current.is_empty() {
            selected_link_target(&self.editor.selected_text().await).unwrap_or_default()
        } else {
            String::new()
        };
        self.link_dialog(current, suggested);
    }

    /// `current` is the link under the caret, if any; `suggested` prefills a new link's address.
    fn link_dialog(self: &Rc<Self>, current: String, suggested: String) {
        let address = if current.is_empty() {
            &suggested
        } else {
            &current
        };
        let entry = gtk::Entry::builder()
            .text(address)
            .placeholder_text("https://example.org/")
            .activates_default(true)
            .build();
        entry.update_property(&[gtk::accessible::Property::Label(&tr!("composer-link-address"))]);
        let dialog = adw::AlertDialog::builder()
            .heading(if current.is_empty() {
                tr!("composer-link-insert")
            } else {
                tr!("composer-link-edit")
            })
            .body(tr!("composer-link-body"))
            .extra_child(&entry)
            .default_response("apply")
            .close_response("cancel")
            .build();
        dialog.set_widget_name("composer-link-dialog");
        dialog.add_response("cancel", &tr!("dialog-cancel"));
        if !current.is_empty() {
            dialog.add_response("remove", &tr!("composer-link-remove"));
        }
        dialog.add_response("apply", &tr!("composer-link-apply"));
        dialog.set_response_appearance("apply", adw::ResponseAppearance::Suggested);
        let valid = |text: &str| link_target(text).is_some();
        dialog.set_response_enabled("apply", valid(address));
        let target = dialog.downgrade();
        entry.connect_changed(move |entry| {
            if let Some(dialog) = target.upgrade() {
                dialog.set_response_enabled("apply", valid(&entry.text()));
            }
        });
        let weak = Rc::downgrade(self);
        dialog.connect_response(None, move |_, response| {
            let Some(inner) = weak.upgrade() else {
                return;
            };
            let editor = inner.editor.clone();
            let text = entry.text().to_string();
            let response = response.to_owned();
            glib::spawn_future_local(async move {
                match response.as_str() {
                    "apply" => {
                        if let Some(url) = link_target(&text) {
                            if !editor.block().link.is_empty() {
                                editor.select_link().await;
                            }
                            let _ = editor
                                .eval(&format!(
                                    "sealwaxComposer.link({})",
                                    super::js::literal(&url)
                                ))
                                .await;
                        }
                    }
                    "remove" => {
                        let selected = editor.select_link().await;
                        if selected {
                            editor.command("Unlink");
                        }
                    }
                    _ => {}
                }
                editor.view().grab_focus();
            });
        });
        dialog.present(Some(&self.root));
    }

    fn paste_text(self: &Rc<Self>) {
        let focused = self
            .window()
            .and_then(|window| gtk::prelude::GtkWindowExt::focus(&window))
            .filter(|widget| widget.is_ancestor(&self.root));
        if let Some(text) = focused.and_then(|widget| widget.downcast::<gtk::Text>().ok()) {
            text.emit_paste_clipboard();
            return;
        }
        let clipboard = self.root.clipboard();
        let editor = self.editor.clone();
        glib::spawn_future_local(async move {
            if let Ok(Some(text)) = clipboard.read_text_future().await {
                editor.insert_text(&text).await;
            }
        });
    }

    /// The Close button: the card hides at once and goes once its files are in and its draft is
    /// saved, or discarded when nothing was put into a new one. When that fails it comes back.
    fn close(self: &Rc<Self>) {
        if self.ending.get() != Ending::Open || self.closing.replace(true) {
            return;
        }
        self.give_back_focus();
        self.root.set_visible(false);
        let hold = self.app.upgrade().map(|app| app.hold());
        let inner = self.clone();
        glib::spawn_future_local(async move {
            let kept = inner.close_kept().await;
            if let Err(why) = kept {
                inner.closing.set(false);
                inner.root.set_visible(true);
                // Quit or the closing window asks for itself.
                if why == Unkept::Draft
                    && !super::is_leaving()
                    && super::ask_unsaved(&inner.root, Leave::Card).await == Answer::Retry
                {
                    inner.close();
                }
            }
            drop(hold);
        });
    }

    async fn close_kept(self: &Rc<Self>) -> Result<(), Unkept> {
        let _claim = self.claim_next().await;
        if self.ending.get() != Ending::Open {
            // A Send or Discard that was under way ended the card.
            return Ok(());
        }
        self.editor.caught_up().await;
        let untouched = self.fresh.get()
            && self.last_edit.get().is_none()
            && !self.given.get()
            && !self.is_adding_files();
        match self.id.get() {
            Some(id) if untouched => {
                if self.backend.discard(id).await.is_err() {
                    self.backend.close(id);
                }
            }
            Some(id) => {
                self.keep().await?;
                self.backend.close(id);
            }
            None => {}
        }
        self.ending.set(Ending::Closed);
        self.finish();
        Ok(())
    }

    /// Lets the card go: its draft was sent, discarded or saved and closed.
    fn finish(&self) {
        self.give_back_focus();
        self.destroyed();
        if let Some(dock) = self.dock.upgrade() {
            dock.remove(&self.root);
        }
    }

    /// Lets the card's resources go: when it finishes, or when its window goes first.
    fn destroyed(&self) {
        if self.released.replace(true) {
            return;
        }
        self.cancel_timer();
        if self.ending.get() == Ending::Open {
            self.ending.set(Ending::Closed);
        }
        if let (Some(id), Some(app)) = (self.theme_listener.take(), self.app.upgrade())
            && let Some(controller) = app.state().theme()
        {
            controller.disconnect(id);
        }
        self.editor.release();
        super::forget(&self.root);
    }
}

/// Which newly revealed recipient field takes keyboard focus.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CcFocus {
    Cc,
    Bcc,
}

/// Makes the formatting toolbar one Tab stop, with Left, Right, Home and End moving between its
/// sensitive controls (matching the colour swatches and WAI-ARIA's toolbar pattern).
fn install_toolbar_navigation(
    toolbar: &gtk::Box,
    style_popover: &gtk::Popover,
    items: Vec<gtk::Widget>,
) {
    let active = Rc::new(Cell::new(0usize));
    let weak_items: Rc<Vec<glib::WeakRef<gtk::Widget>>> =
        Rc::new(items.iter().map(ObjectExt::downgrade).collect());
    let set_active = Rc::new({
        let weak_items = weak_items.clone();
        let active = active.clone();
        move |index: usize, grab: bool| {
            active.set(index);
            for (i, item) in weak_items.iter().enumerate() {
                if let Some(item) = item.upgrade() {
                    set_toolbar_item_focusable(&item, i == index);
                    if grab && i == index {
                        focus_toolbar_item(&item);
                    }
                }
            }
        }
    });
    set_active(0, false);

    for (index, item) in items.iter().enumerate() {
        let weak_items = weak_items.clone();
        let active_ref = active.clone();
        let set_active_ref = set_active.clone();
        item.connect_sensitive_notify(move |widget| {
            if active_ref.get() == index
                && !widget.is_sensitive()
                && let Some(fallback) = first_sensitive_toolbar_item(&weak_items)
            {
                let had_focus = widget.has_focus()
                    || widget
                        .focus_child()
                        .is_some_and(|child| child.has_focus());
                set_active_ref(fallback, had_focus);
            }
        });
    }

    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let popover = style_popover.downgrade();
    let weak_items_ref = weak_items.clone();
    let active_ref = active.clone();
    let set_active_ref = set_active.clone();
    keys.connect_key_pressed(move |_, key, _, modifiers| {
        if modifiers.intersects(
            gdk::ModifierType::CONTROL_MASK
                | gdk::ModifierType::ALT_MASK
                | gdk::ModifierType::SUPER_MASK,
        ) {
            return glib::Propagation::Proceed;
        }
        if popover
            .upgrade()
            .is_some_and(|popover| popover.is_visible())
        {
            return glib::Propagation::Proceed;
        }
        let target = match key {
            gdk::Key::Right | gdk::Key::KP_Right => {
                step_toolbar_item(&weak_items_ref, active_ref.get(), true)
            }
            gdk::Key::Left | gdk::Key::KP_Left => {
                step_toolbar_item(&weak_items_ref, active_ref.get(), false)
            }
            gdk::Key::Home | gdk::Key::KP_Home => first_sensitive_toolbar_item(&weak_items_ref),
            gdk::Key::End | gdk::Key::KP_End => last_sensitive_toolbar_item(&weak_items_ref),
            _ => return glib::Propagation::Proceed,
        };
        if let Some(next) = target {
            set_active_ref(next, true);
        }
        glib::Propagation::Stop
    });
    toolbar.add_controller(keys);
}

fn toolbar_focus_target(widget: &gtk::Widget) -> Option<gtk::Widget> {
    if widget.is::<gtk::MenuButton>() {
        let mut child = widget.first_child();
        while let Some(current) = child {
            if current.is::<gtk::ToggleButton>() {
                return Some(current);
            }
            child = current.next_sibling();
        }
        None
    } else {
        Some(widget.clone())
    }
}

fn set_toolbar_item_focusable(widget: &gtk::Widget, focusable: bool) {
    if let Some(target) = toolbar_focus_target(widget) {
        target.set_focusable(focusable);
    }
}

fn focus_toolbar_item(widget: &gtk::Widget) {
    if let Some(target) = toolbar_focus_target(widget) {
        target.grab_focus();
    }
}

fn is_toolbar_item_ready(item: &glib::WeakRef<gtk::Widget>) -> bool {
    item.upgrade()
        .is_some_and(|widget| widget.is_visible() && widget.is_sensitive())
}

fn first_sensitive_toolbar_item(items: &[glib::WeakRef<gtk::Widget>]) -> Option<usize> {
    items.iter().position(is_toolbar_item_ready)
}

fn last_sensitive_toolbar_item(items: &[glib::WeakRef<gtk::Widget>]) -> Option<usize> {
    items.iter().rposition(is_toolbar_item_ready)
}

fn step_toolbar_item(
    items: &[glib::WeakRef<gtk::Widget>],
    from: usize,
    forward: bool,
) -> Option<usize> {
    let count = items.len();
    for step in 1..=count {
        let index = if forward {
            (from + step) % count
        } else {
            (from + count - step) % count
        };
        if is_toolbar_item_ready(&items[index]) {
            return Some(index);
        }
    }
    None
}

/// Puts `icons` on an icon-only `button`, named `label`.
fn set_icon(button: &gtk::Button, icons: &[&str], label: &str) {
    button.set_child(Some(&icon(icons)));
    button.set_tooltip_text(Some(label));
    button.update_property(&[gtk::accessible::Property::Label(label)]);
}

fn sender_text(sender: &Sender) -> String {
    if sender.label.is_empty() || sender.label == sender.address.email {
        sender.address.email.clone()
    } else {
        format!("{} · {}", sender.label, sender.address.email)
    }
}

/// The link a user typed, if it is one Sealwax writes: http(s) or mailto. A bare address
/// becomes `mailto:`, a bare host `https://`.
pub(crate) fn link_target(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() || text.chars().any(char::is_whitespace) {
        return None;
    }
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return (text.len() > lower.find("://")? + 3).then(|| text.to_owned());
    }
    if let Some(address) = lower.strip_prefix("mailto:") {
        return sealwax_domain::address::is_sendable(address.split('?').next()?)
            .then(|| text.to_owned());
    }
    if lower.contains(':') {
        return None;
    }
    if sealwax_domain::address::is_sendable(text) {
        return Some(format!("mailto:{text}"));
    }
    let host = text.split('/').next()?;
    (host.contains('.') && !host.starts_with('.') && !host.ends_with('.'))
        .then(|| format!("https://{text}"))
}

/// The address to prefill in the link dialog when the selected text already looks like one.
/// Explicit http(s)/mailto links and email addresses pass as in [`link_target`]; a bare domain
/// also needs valid host labels and an alphabetic (or punycode) TLD, so prose such as `v1.2` or
/// `3.14` leaves the field empty.
pub(crate) fn selected_link_target(text: &str) -> Option<String> {
    let target = link_target(text)?;
    let trimmed = text.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("https://")
        || lower.starts_with("http://")
        || lower.starts_with("mailto:")
        || sealwax_domain::address::is_sendable(trimmed)
    {
        return Some(target);
    }
    let authority = trimmed.split(['/', '?', '#']).next()?;
    let host = authority.split(':').next()?;
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 {
        return None;
    }
    let valid_labels = labels.iter().all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
    });
    let tld = labels.last().copied().unwrap_or_default();
    let valid_tld = (tld.len() >= 2 && tld.chars().all(|ch| ch.is_ascii_alphabetic()))
        || (tld.len() > 4
            && tld.to_ascii_lowercase().starts_with("xn--")
            && tld[4..]
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-'));
    (valid_labels && valid_tld).then_some(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_web_or_mail_addresses_only() {
        assert_eq!(
            link_target("https://example.org/a"),
            Some("https://example.org/a".into())
        );
        assert_eq!(
            link_target("HTTP://example.org"),
            Some("HTTP://example.org".into())
        );
        assert_eq!(
            link_target("mailto:ola@example.org"),
            Some("mailto:ola@example.org".into())
        );
        assert_eq!(
            link_target("ola@example.org"),
            Some("mailto:ola@example.org".into())
        );
        assert_eq!(
            link_target("example.org/page"),
            Some("https://example.org/page".into())
        );
        for bad in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "data:text/html,x",
            "ftp://example.org",
            "https://",
            "not a link",
            "",
            "mailto:nobody",
        ] {
            assert_eq!(link_target(bad), None, "{bad}");
        }
    }

    #[test]
    fn selected_text_prefills_urls_domains_and_addresses_only() {
        assert_eq!(
            selected_link_target("https://example.net"),
            Some("https://example.net".into())
        );
        assert_eq!(
            selected_link_target("https://example.net/docs?q=1#top"),
            Some("https://example.net/docs?q=1#top".into())
        );
        assert_eq!(
            selected_link_target("http://example.org"),
            Some("http://example.org".into())
        );
        assert_eq!(
            selected_link_target("example.net"),
            Some("https://example.net".into())
        );
        assert_eq!(
            selected_link_target("  docs.example.net/api  "),
            Some("https://docs.example.net/api".into())
        );
        assert_eq!(
            selected_link_target("example.xn--vermgensberater-ctb"),
            Some("https://example.xn--vermgensberater-ctb".into())
        );
        assert_eq!(
            selected_link_target("ola@example.org"),
            Some("mailto:ola@example.org".into())
        );
        assert_eq!(
            selected_link_target("mailto:ola@example.org"),
            Some("mailto:ola@example.org".into())
        );
        for empty in [
            "plans",
            "v1.2",
            "3.14",
            "foo..bar.com",
            "-bad.com",
            "bad-.com",
            "hello world",
            "javascript:alert(1)",
            "file:///etc/passwd",
            "",
        ] {
            assert_eq!(selected_link_target(empty), None, "{empty}");
        }
    }

    #[test]
    fn saves_stay_within_five_seconds() {
        assert!(MAX_BEHIND + Duration::from_millis(500) <= Duration::from_secs(5));
        assert!(IDLE_SAVE < MAX_BEHIND);
    }
}
