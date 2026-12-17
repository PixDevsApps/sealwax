//! Replying from the reader (M6: ML-068, ML-069; DESIGN.md "Reader" and "Composer", the approved
//! mock). Each expanded card's header ends with Reply, Reply all and Forward (a draft's card with
//! Edit draft instead), acting on that card's message. Under the conversation sits the quick
//! reply: a bordered box saying whom it answers ("Reply to Tomas Berg"), a plain-text area
//! ("Write a reply…"), the hint "Expand to the full composer with Ctrl+Shift+E" and Send
//! (Ctrl+Enter). It answers the latest message of the conversation that isn't the user's own
//! ([`reply_target`]); once it holds text it keeps answering that message whatever arrives.
//!
//! What is typed is kept per message it answers while Sealwax runs, so selecting another message
//! and coming back finds it again (phase B saves it as a draft). The box is the Composer scope:
//! Ctrl+Enter runs `win.send`, the reader's own keys stop at its edge (a text field keeps its
//! letters, and Ctrl+Z, Ctrl+J or Ctrl+R never reach the mail commands from it), except Open
//! Reply in Composer (Ctrl+Shift+E); Escape gives the focus back to the conversation. Every
//! window opens through [`ComposeRequest`]s the app hands to `composer::open`; the quick reply's
//! Send goes through a seam the app sets ([`Reader::set_quick_send`]).

use super::memory::is_attached;
use super::conversation::{Entry, Item, Page};
use super::{Inner, Reader, tooltip};
use crate::composer::ComposeRequest;
use crate::window::panes::icon;
use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::{gdk, glib};
use sealwax_ui_model::actions::ActionId;
use sealwax_domain::compose::ReplyKind;
use sealwax_domain::compose::reply as compose_reply;
use sealwax_ui_model::keymap::Keymap;
use sealwax_domain::model::{Address, FolderId, FolderRole, MessageId};
use sealwax_infrastructure::store::ConversationMessage;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
#[cfg(any(test, feature = "test-hooks"))]
use std::fmt;
use std::rc::Rc;

/// The text area's placeholder (the mock's).
pub(super) fn placeholder() -> String {
    tr!("reader-quick-placeholder")
}

/// A card button's accessible label, looked up when the button is made.
type Label = fn() -> String;

/// A card button: the command it stands for, its icons and its accessible label.
type Spec = (ActionId, &'static [&'static str], Label);

const REPLY_ICONS: &[&str] = &["mail-reply-sender-symbolic"];
const REPLY_ALL_ICONS: &[&str] = &["mail-reply-all-symbolic", "mail-reply-sender-symbolic"];

/// The cards' buttons (the mock's "Reply", "Reply all", "Forward"). When Reply answers everyone
/// (`all`, issue #8) the first is Reply as "Reply all", the second Reply to Sender.
fn replies(all: bool) -> [Spec; 3] {
    let forward: Spec = (
        ActionId::Forward,
        &["mail-forward-symbolic"][..],
        || tr!("reader-card-forward"),
    );
    if all {
        [
            (ActionId::Reply, REPLY_ALL_ICONS, || tr!("reader-card-reply-all")),
            (ActionId::ReplySender, REPLY_ICONS, || {
                tr!("reader-card-reply-sender")
            }),
            forward,
        ]
    } else {
        [
            (ActionId::Reply, REPLY_ICONS, || tr!("reader-card-reply")),
            (ActionId::ReplyAll, REPLY_ALL_ICONS, || {
                tr!("reader-card-reply-all")
            }),
            forward,
        ]
    }
}

/// A draft's card offers Edit draft instead: replying to one's own unsent draft makes no sense.
fn edit() -> Spec {
    (
        ActionId::EditDraft,
        &["document-edit-symbolic", "mail-message-new-symbolic"],
        || tr!("reader-card-edit-draft"),
    )
}

/// A card button's accessible label.
fn button_label(action: ActionId, all: bool) -> String {
    replies(all)
        .into_iter()
        .chain([edit()])
        .find(|(id, _, _)| *id == action)
        .map_or_else(|| action.title(), |(_, _, label)| label())
}

/// The quick reply's label when it answers `everyone`: "Reply to Tomas Berg and 2 others";
/// `None` for no one.
pub(super) fn reply_all_label(everyone: &[Address]) -> Option<String> {
    let name = everyone.first()?.display_name();
    Some(match everyone.len() - 1 {
        0 => tr!("reader-quick-reply-to", name = name),
        rest => tr!(
            "reader-quick-reply-to-others",
            name = name,
            rest = rest
        ),
    })
}

/// The message a quick reply answers (`compose::reply::reply_target`), drafts being the
/// messages in a Drafts folder.
pub(super) fn reply_target(messages: &[ConversationMessage], mine: &[String]) -> Option<MessageId> {
    compose_reply::reply_target(
        messages,
        |message| is_mine(message, mine),
        |message| message.role == FolderRole::Drafts,
    )
    .map(|message| message.summary.id)
}

fn is_mine(message: &ConversationMessage, mine: &[String]) -> bool {
    let own = |email: &str| {
        mine.iter()
            .any(|address| sealwax_domain::address::same(address, email))
    };
    compose_reply::is_own_message(
        [message.summary.sender_email.as_str()],
        &message.reply_to,
        own,
    )
}

/// "Reply to Tomas Berg": whom Reply answers (`compose::reply::recipients`), the Reply-To's
/// addresses or the sender, by name, else by address; just "Reply" for the user's own message,
/// whose reply goes to its recipients, which the conversation doesn't hold.
pub(super) fn reply_label(message: &ConversationMessage, mine: &[String]) -> String {
    if is_mine(message, mine) {
        return tr!("reader-quick-reply");
    }
    let sendable = message
        .reply_to
        .iter()
        .filter(|address| sealwax_domain::address::is_sendable(&address.email));
    let reply_to = sealwax_domain::compose::address::dedupe(sendable.cloned());
    if let Some(label) = reply_all_label(&reply_to) {
        return label;
    }
    let summary = &message.summary;
    let name = summary.sender_name.trim();
    let name = if name.is_empty() {
        summary.sender_email.trim()
    } else {
        name
    };
    if name.is_empty() {
        tr!("reader-quick-reply")
    } else {
        tr!("reader-quick-reply-to", name = name)
    }
}

/// "Expand to the full composer with Ctrl+Shift+E", with the keys in use.
pub(super) fn expand_hint(keymap: &Keymap) -> String {
    let keys = keymap.display(ActionId::ReplyInComposer);
    if keys.is_empty() {
        tr!("reader-quick-expand")
    } else {
        tr!("reader-quick-expand-keys", keys = keys.as_str())
    }
}

/// What the window's commands need to know of the quick reply on screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct QuickState {
    /// A conversation with a quick reply is on screen.
    pub shown: bool,
    /// It holds text to send.
    pub has_text: bool,
}

/// The quick reply on screen, for checks. `Debug` leaves the text out: it is the user's mail.
#[cfg(any(test, feature = "test-hooks"))]
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct QuickReport {
    pub target: MessageId,
    pub label: String,
    pub text: String,
    pub focused: bool,
    pub send_sensitive: bool,
}

#[cfg(any(test, feature = "test-hooks"))]
impl fmt::Debug for QuickReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QuickReport")
            .field("target", &self.target)
            .field("text_len", &self.text.len())
            .field("focused", &self.focused)
            .field("send_sensitive", &self.send_sensitive)
            .finish()
    }
}

type ComposeListener = Rc<dyn Fn(ComposeRequest)>;
type MessageListener = Rc<dyn Fn(MessageId)>;
type StateListener = Rc<dyn Fn(QuickState)>;
/// A future that resolves on the GTK thread.
pub(crate) type Local<T> = std::pin::Pin<Box<dyn std::future::Future<Output = T>>>;
/// Sends a quick reply's text as a reply to the message; `true` when it was taken (queued), so
/// the box empties, `false` to keep the text (it was refused, and the app said why).
pub(super) type QuickSend = Rc<dyn Fn(MessageId, String) -> Local<bool>>;
/// Hears every change of a quick reply's text, with the message it answers (to keep it as a
/// draft).
type TextListener = Rc<dyn Fn(MessageId, &str)>;
/// Finds what a quick reply held for a message in an earlier session (its draft).
pub(super) type QuickFinder = Rc<dyn Fn(MessageId) -> Local<Option<String>>>;
/// The addresses the account of a folder sends from.
type OwnAddresses = Box<dyn Fn(FolderId) -> Vec<String>>;

thread_local! {
    /// The messages whose quick reply is on its way to the send seam: one at a time each, also
    /// when the conversation, or a new window, shows it again meanwhile.
    static SENDING: RefCell<HashSet<MessageId>> = RefCell::default();
}

fn is_sending(message: MessageId) -> bool {
    SENDING.with_borrow(|sending| sending.contains(&message))
}

/// The reader's side of replying: the quick replies' texts, and where requests go.
#[derive(Default)]
pub(super) struct Quick {
    /// What each message's quick reply holds, while it holds anything.
    texts: RefCell<HashMap<MessageId, String>>,
    on_compose: RefCell<Vec<ComposeListener>>,
    on_unsubscribe: RefCell<Vec<MessageListener>>,
    send: RefCell<Option<QuickSend>>,
    on_state: RefCell<Vec<StateListener>>,
    state: Cell<QuickState>,
    on_text: RefCell<Vec<TextListener>>,
    finder: RefCell<Option<QuickFinder>>,
    own: RefCell<Option<OwnAddresses>>,
}

/// One conversation's quick reply.
pub(super) struct QuickReply {
    pub root: gtk::Box,
    label: gtk::Label,
    view: gtk::TextView,
    placeholder: gtk::Label,
    hint: gtk::Label,
    send: gtk::Button,
    send_keys: gtk::Label,
    target: Cell<MessageId>,
    /// Its text is on its way to the send seam: Send waits, the text stays put.
    sending: Cell<bool>,
}

impl QuickReply {
    fn new(target: MessageId, label: &str, text: &str, keymap: &Keymap) -> Rc<Self> {
        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["sw-quick-reply"])
            .build();
        root.set_widget_name("quick-reply");
        let heading = gtk::Label::builder()
            .label(label)
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["sw-small", "sw-secondary", "sw-quick-reply-label"])
            .build();
        heading.set_widget_name("quick-reply-label");
        root.append(&heading);
        let view = gtk::TextView::builder()
            .wrap_mode(gtk::WrapMode::WordChar)
            .accepts_tab(false)
            .hexpand(true)
            .css_classes(["sw-reading", "sw-quick-reply-text"])
            .build();
        view.set_widget_name("quick-reply-text");
        view.buffer().set_text(text);
        view.update_property(&[
            gtk::accessible::Property::Label(label),
            gtk::accessible::Property::Placeholder(&placeholder()),
            gtk::accessible::Property::MultiLine(true),
        ]);
        let placeholder = gtk::Label::builder()
            .label(placeholder())
            .xalign(0.0)
            .halign(gtk::Align::Start)
            .valign(gtk::Align::Start)
            .can_target(false)
            .visible(text.is_empty())
            .css_classes(["sw-reading", "sw-secondary", "sw-quick-reply-placeholder"])
            .build();
        placeholder.set_widget_name("quick-reply-placeholder");
        placeholder.set_accessible_role(gtk::AccessibleRole::Presentation);
        let area = gtk::Overlay::builder().child(&view).build();
        area.add_overlay(&placeholder);
        root.append(&area);
        let hint = gtk::Label::builder()
            .label(expand_hint(keymap))
            .xalign(0.0)
            .css_classes(["sw-small", "sw-secondary"])
            .build();
        let expand = gtk::Button::builder()
            .child(&hint)
            .halign(gtk::Align::Start)
            .valign(gtk::Align::Center)
            .action_name(ActionId::ReplyInComposer.detailed_name())
            .css_classes(["flat", "sw-quick-reply-expand"])
            .build();
        expand.set_widget_name("quick-reply-expand");
        let spacer = gtk::Box::builder().hexpand(true).build();
        let send_title = gtk::Label::builder()
            .label(tr!("reader-quick-send"))
            .css_classes(["sw-strong"])
            .build();
        let send_keys = gtk::Label::builder()
            .css_classes(["sw-quick-reply-send-keys"])
            .build();
        let send_box = gtk::Box::builder().spacing(8).build();
        send_box.append(&send_title);
        send_box.append(&send_keys);
        let send = gtk::Button::builder()
            .child(&send_box)
            .valign(gtk::Align::Center)
            .action_name(ActionId::Send.detailed_name())
            .css_classes(["sw-quick-reply-send"])
            .build();
        send.set_widget_name("quick-reply-send");
        send.update_property(&[gtk::accessible::Property::Label(&tr!("reader-quick-send-label"))]);
        let row = gtk::Box::builder()
            .spacing(8)
            .css_classes(["sw-quick-reply-actions"])
            .build();
        row.append(&expand);
        row.append(&spacer);
        row.append(&send);
        root.append(&row);
        root.update_property(&[gtk::accessible::Property::Label(&tr!("reader-quick-label"))]);
        let quick = Rc::new(Self {
            root,
            label: heading,
            view,
            placeholder,
            hint,
            send,
            send_keys,
            target: Cell::new(target),
            sending: Cell::new(false),
        });
        quick.update_keys(keymap);
        quick
    }

    pub(super) fn target(&self) -> MessageId {
        self.target.get()
    }

    pub(super) fn text(&self) -> String {
        let buffer = self.view.buffer();
        buffer
            .text(&buffer.start_iter(), &buffer.end_iter(), false)
            .to_string()
    }

    fn has_text(&self) -> bool {
        !self.text().trim().is_empty()
    }

    fn set_text(&self, text: &str) {
        self.view.buffer().set_text(text);
    }

    fn set_sending(&self, sending: bool) {
        self.sending.set(sending);
        self.view.set_editable(!sending);
    }

    fn retarget(&self, target: MessageId, label: &str, text: &str) {
        self.target.set(target);
        self.set_label(label);
        self.set_text(text);
    }

    fn set_label(&self, label: &str) {
        self.label.set_label(label);
        self.view
            .update_property(&[gtk::accessible::Property::Label(label)]);
    }

    fn update_keys(&self, keymap: &Keymap) {
        self.hint.set_label(&expand_hint(keymap));
        let keys = keymap.display(ActionId::Send);
        self.send_keys.set_label(&keys);
        self.send_keys.set_visible(!keys.is_empty());
        self.send
            .set_tooltip_text(Some(&tooltip(keymap, ActionId::Send, &tr!("reader-quick-send-tooltip"), None)));
    }

    fn is_focused(&self) -> bool {
        self.view.has_focus()
    }
}

/// The messages of `page`, oldest first, folded ones included.
fn page_messages(page: &Page) -> Vec<ConversationMessage> {
    let mut messages = Vec::new();
    for entry in &page.entries {
        match entry {
            Entry::Message(item) => messages.push(item.message.clone()),
            Entry::Fold(fold) => messages.extend(fold.messages.iter().cloned()),
        }
    }
    messages
}

/// Whether `event` is one of `triggers`' keys.
fn matches(event: &gdk::Event, triggers: &[gtk::ShortcutTrigger]) -> bool {
    triggers
        .iter()
        .any(|trigger| trigger.trigger(event, false) == gdk::KeyMatch::Exact)
}

/// The scoped keys of `id` in `keymap`, as GTK triggers.
fn triggers(keymap: &Keymap, id: ActionId) -> Vec<gtk::ShortcutTrigger> {
    keymap
        .scoped(id)
        .iter()
        .filter_map(|binding| binding.single())
        .filter_map(|key| gtk::ShortcutTrigger::parse_string(&key.canonical()))
        .collect()
}

impl Reader {
    /// Runs `listener` with every composer window the reader asks for: a card's Reply, Reply
    /// all, Forward or Edit draft, and the quick reply's expansion. The app opens them
    /// (`composer::open`).
    pub fn connect_compose(&self, listener: impl Fn(ComposeRequest) + 'static) {
        self.inner
            .quick
            .on_compose
            .borrow_mut()
            .push(Rc::new(listener));
    }

    /// Runs `listener` with the message whose card's Unsubscribe link was clicked (issue #14).
    pub fn connect_unsubscribe(&self, listener: impl Fn(MessageId) + 'static) {
        self.inner
            .quick
            .on_unsubscribe
            .borrow_mut()
            .push(Rc::new(listener));
    }

    /// What the quick reply's Send does with its text (M6 phase B: prepared as a reply, saved
    /// and queued with Undo send). Without one, Send keeps the text.
    pub fn set_quick_send(&self, send: impl Fn(MessageId, String) -> Local<bool> + 'static) {
        self.inner.quick.send.replace(Some(Rc::new(send)));
    }

    /// The quick reply to `message` was sent with `text`, or (`taken` is false) wasn't, perhaps
    /// from a window that has closed since.
    pub(crate) fn quick_reply_sent(&self, message: MessageId, text: &str, taken: bool) {
        self.inner.quick_reply_sent(message, text, taken);
    }

    /// Runs `listener` with every change of a quick reply's text and the message it answers
    /// (the app keeps it as a draft at most 5 s behind the typing).
    pub fn connect_quick_text(&self, listener: impl Fn(MessageId, &str) + 'static) {
        self.inner
            .quick
            .on_text
            .borrow_mut()
            .push(Rc::new(listener));
    }

    /// Where a quick reply that holds nothing this session looks for what it held before (its
    /// draft, after a restart).
    pub fn set_quick_finder(&self, finder: impl Fn(MessageId) -> Local<Option<String>> + 'static) {
        self.inner.quick.finder.replace(Some(Rc::new(finder)));
    }

    /// Where a reply to a message in a folder looks for the addresses its account sends from:
    /// the account's own and its identities'.
    pub fn set_own_addresses(&self, own: impl Fn(FolderId) -> Vec<String> + 'static) {
        self.inner.quick.own.replace(Some(Box::new(own)));
    }

    /// Puts `text` back in the quick reply that answers `message` (Undo send): in the box when
    /// it shows, and for when the conversation shows again. `false` when the quick reply holds
    /// another text by now: it keeps that one.
    pub fn restore_quick_reply(&self, message: MessageId, text: &str) -> bool {
        self.inner.restore_quick_reply(message, text)
    }

    /// Runs `listener` when the quick reply on screen comes or goes, or gets or loses its text.
    pub fn connect_quick_state(&self, listener: impl Fn(QuickState) + 'static) {
        self.inner
            .quick
            .on_state
            .borrow_mut()
            .push(Rc::new(listener));
    }

    pub fn quick_state(&self) -> QuickState {
        self.inner.quick.state.get()
    }

    /// The quick reply on screen, for checks.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn quick_reply(&self) -> Option<QuickReport> {
        let quick = self.inner.shown_quick()?;
        Some(QuickReport {
            target: quick.target(),
            label: quick.label.label().to_string(),
            text: quick.text(),
            focused: quick.is_focused(),
            send_sensitive: quick.send.is_sensitive(),
        })
    }

    /// Quick Reply: the focus goes into the quick reply, scrolled into view.
    pub fn focus_quick_reply(&self) {
        self.inner.focus_quick_reply();
    }

    /// Open Reply in Composer (Ctrl+Shift+E): what the quick reply holds goes to a composer
    /// window as a reply to its message, and the box empties.
    pub fn expand_quick_reply(&self) {
        self.inner.expand_quick_reply();
    }

    /// Send (Ctrl+Enter) from the quick reply: its text goes to the send seam; the box empties
    /// once the seam took it.
    pub fn send_quick_reply(&self) {
        self.inner.send_quick_reply();
    }

    /// The message of the shown conversation the user is on, for Reply, Reply All and Forward:
    /// the one whose row or card holds the focus, else the one Next or Previous Message in
    /// Conversation last reached, else the selected one.
    pub fn current_message(&self) -> Option<MessageId> {
        self.inner.current_message()
    }
}

impl Inner {
    /// The Unsubscribe link at the end of message `id`'s card header, before the details
    /// button, for a message with a List-Unsubscribe (issue #14).
    pub(super) fn unsubscribe_link(self: &Rc<Self>, header: &gtk::Button, id: MessageId) {
        let Some(actions) = super::page::header_actions(header) else {
            return;
        };
        let link = gtk::Button::builder()
            .label(tr!("reader-unsubscribe"))
            .valign(gtk::Align::Center)
            .tooltip_text(tr!("reader-unsubscribe-tooltip"))
            .css_classes(["flat", "sw-small", "sw-card-unsubscribe"])
            .build();
        link.set_widget_name("reader-card-unsubscribe");
        let weak = Rc::downgrade(self);
        link.connect_clicked(move |_| {
            if let Some(inner) = weak.upgrade() {
                let listeners = inner.quick.on_unsubscribe.borrow().clone();
                for listener in listeners {
                    listener(id);
                }
            }
        });
        actions.prepend(&link);
    }

    fn compose(&self, request: ComposeRequest) {
        let listeners = self.quick.on_compose.borrow().clone();
        for listener in listeners {
            listener(request.clone());
        }
    }

    /// The buttons at the end of message `id`'s card header: Reply, Reply all and Forward, or
    /// Edit draft for a draft. `header` is the card's sender block.
    pub(super) fn reply_buttons(
        self: &Rc<Self>,
        header: &gtk::Button,
        id: MessageId,
        draft: bool,
    ) -> Vec<(ActionId, gtk::Button)> {
        let Some(row) = super::page::header_actions(header) else {
            return Vec::new();
        };
        let all = self.reply_all.get();
        let specs: Vec<Spec> = if draft {
            vec![edit()]
        } else {
            replies(all).to_vec()
        };
        let keymap = self.keymap.borrow().clone();
        specs
            .into_iter()
            .map(|(action, icons, label)| {
                let label = label();
                let button = gtk::Button::builder()
                    .child(&icon(icons))
                    .valign(gtk::Align::Center)
                    .tooltip_text(tooltip(&keymap, action, &label, None))
                    .css_classes(["flat", "sw-icon-button", "sw-card-reply"])
                    .build();
                button.set_widget_name(&format!("reader-card-{}", action.name()));
                button.update_property(&[gtk::accessible::Property::Label(&label)]);
                let request = move || match action {
                    ActionId::ReplyAll => ComposeRequest::Reply {
                        message: id,
                        kind: ReplyKind::ReplyAll,
                    },
                    ActionId::Reply if all => ComposeRequest::Reply {
                        message: id,
                        kind: ReplyKind::ReplyAll,
                    },
                    ActionId::Forward => ComposeRequest::Reply {
                        message: id,
                        kind: ReplyKind::Forward,
                    },
                    ActionId::EditDraft => ComposeRequest::ServerDraft(id),
                    _ => ComposeRequest::Reply {
                        message: id,
                        kind: ReplyKind::Reply,
                    },
                };
                let weak = Rc::downgrade(self);
                button.connect_clicked(move |_| {
                    if let Some(inner) = weak.upgrade() {
                        inner.compose(request());
                    }
                });
                row.append(&button);
                (action, button)
            })
            .collect()
    }

    /// `keys.toml` changed: the cards' buttons and the quick reply name the new keys.
    pub(super) fn update_reply_keys(&self, keymap: &Keymap) {
        self.keymap.replace(keymap.clone());
        self.composer_keys.update(keymap);
        for pages in [&self.shown, &self.pending] {
            if let Some(page) = pages.borrow().as_ref() {
                for item in page.items() {
                    for (action, button) in item.card.iter().flat_map(|card| &card.replies) {
                        let label = button_label(*action, self.reply_all.get());
                        button.set_tooltip_text(Some(&tooltip(keymap, *action, &label, None)));
                    }
                }
                if let Some(quick) = &page.quick {
                    quick.update_keys(keymap);
                }
            }
        }
    }

    /// The quick reply of the conversation on screen.
    fn shown_quick(&self) -> Option<Rc<QuickReply>> {
        self.shown
            .borrow()
            .as_ref()
            .and_then(|page| page.quick.clone())
    }

    /// The user's addresses as a reply to a message in `folder` knows them, so that the quick
    /// reply answers and names whom the reply goes to.
    pub(super) fn own_addresses(&self, folder: FolderId) -> Vec<String> {
        let own = self.quick.own.borrow();
        let own = own.as_ref().map(|own| own(folder)).unwrap_or_default();
        if own.is_empty() {
            return self.mine.borrow().clone();
        }
        own
    }

    /// The same for the conversation on page `key`, which is one account's.
    fn page_addresses(&self, key: u64) -> Vec<String> {
        let folder = self.with_page(key, |page| {
            let messages = page_messages(page);
            messages.first().map(|message| message.summary.folder)
        });
        match folder.flatten() {
            Some(folder) => self.own_addresses(folder),
            None => self.mine.borrow().clone(),
        }
    }

    /// Puts a quick reply under page `key`'s conversation, answering [`reply_target`], with
    /// what it held for that message.
    pub(super) fn attach_quick_reply(self: &Rc<Self>, key: u64) {
        let mine = self.page_addresses(key);
        let target = self
            .with_page(key, |page| {
                if page.quick.is_some() || page.missing || is_attached(page.selected) {
                    return None;
                }
                let messages = page_messages(page);
                let target = reply_target(&messages, &mine)?;
                let message = messages
                    .into_iter()
                    .find(|message| message.summary.id == target)?;
                Some((target, message))
            })
            .flatten();
        let Some((target, message)) = target else {
            return;
        };
        let text = self
            .quick
            .texts
            .borrow()
            .get(&target)
            .cloned()
            .unwrap_or_default();
        let keymap = self.keymap.borrow().clone();
        let (label, known) = self.quick_label(key, target, &message, &mine);
        let quick = QuickReply::new(target, &label, &text, &keymap);
        quick.set_sending(is_sending(target));
        if !known {
            self.label_quick_reply_later(&quick);
        }
        self.wire_quick_reply(key, &quick);
        self.with_page(key, |page| {
            if page.newest_first {
                // Under the heading, by the newest message.
                page.root
                    .insert_child_after(&quick.root, page.root.first_child().as_ref());
            } else {
                page.root.append(&quick.root);
            }
            page.quick = Some(quick.clone());
        });
        if self.is_shown(key) {
            self.quick_changed();
        }
        if text.is_empty() {
            self.find_quick_text(&quick);
        }
    }

    /// Asks the finder for what the quick reply held before; it fills the box if it is still
    /// empty and answers the same message.
    fn find_quick_text(self: &Rc<Self>, quick: &Rc<QuickReply>) {
        let Some(finder) = self.quick.finder.borrow().clone() else {
            return;
        };
        let target = quick.target();
        let found = finder(target);
        let weak = Rc::downgrade(quick);
        let inner = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let (Some(text), Some(quick), Some(inner)) =
                (found.await, weak.upgrade(), inner.upgrade())
            else {
                return;
            };
            if quick.target() == target && quick.text().is_empty() && !text.is_empty() {
                inner.quick.texts.borrow_mut().insert(target, text.clone());
                quick.set_text(&text);
            }
        });
    }

    fn restore_quick_reply(&self, message: MessageId, text: &str) -> bool {
        let shown = self.shown_quick().filter(|quick| quick.target() == message);
        let held = match &shown {
            Some(quick) => quick.text(),
            None => {
                let texts = self.quick.texts.borrow();
                texts.get(&message).cloned().unwrap_or_default()
            }
        };
        if !held.trim().is_empty() && held != text {
            return false;
        }
        match shown {
            Some(quick) if held != text => quick.set_text(text),
            _ => {
                let mut texts = self.quick.texts.borrow_mut();
                texts.insert(message, text.to_owned());
                drop(texts);
                self.quick_text_is(message, text);
            }
        }
        true
    }

    /// Tells the listeners what the quick reply to `message` holds.
    fn quick_text_is(&self, message: MessageId, text: &str) {
        let listeners = self.quick.on_text.borrow().clone();
        for listener in listeners {
            listener(message, text);
        }
    }

    /// The quick replies that answer `message`, on the conversation shown and the one coming.
    fn quicks_of(&self, message: MessageId) -> Vec<Rc<QuickReply>> {
        [&self.shown, &self.pending]
            .into_iter()
            .filter_map(|page| page.borrow().as_ref().and_then(|page| page.quick.clone()))
            .filter(|quick| quick.target() == message)
            .collect()
    }

    fn wire_quick_reply(self: &Rc<Self>, key: u64, quick: &Rc<QuickReply>) {
        let weak = Rc::downgrade(self);
        let shown = Rc::downgrade(quick);
        quick.view.buffer().connect_changed(move |_| {
            if let (Some(inner), Some(quick)) = (weak.upgrade(), shown.upgrade()) {
                inner.quick_text_changed(key, &quick);
            }
        });
        self.composer_keys
            .attach(&quick.root, gtk::PropagationPhase::Capture);
        // With nothing to send, Send's keys do nothing (GtkTextView would take Ctrl+Enter as a
        // new line).
        let empty = gtk::EventControllerKey::new();
        empty.set_propagation_phase(gtk::PropagationPhase::Capture);
        empty.set_name(Some("sealwax-quick-reply-send"));
        let weak = Rc::downgrade(self);
        let shown = Rc::downgrade(quick);
        empty.connect_key_pressed(move |controller, _, _, _| {
            let (Some(inner), Some(quick), Some(event)) =
                (weak.upgrade(), shown.upgrade(), controller.current_event())
            else {
                return glib::Propagation::Proceed;
            };
            let send = triggers(&inner.keymap.borrow(), ActionId::Send);
            if matches(&event, &send) && !quick.has_text() {
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        quick.root.add_controller(empty);
        // The reader's keys stop at the box's edge: what the text area didn't take (Escape,
        // Ctrl+Z with nothing to undo, Ctrl+J, Ctrl+R…) never reaches a mail command. Open Reply
        // in Composer passes; Escape gives the focus back to the conversation.
        let guard = gtk::EventControllerKey::new();
        guard.set_name(Some("sealwax-quick-reply-guard"));
        let weak = Rc::downgrade(self);
        guard.connect_key_pressed(move |controller, key, _, state| {
            let (Some(inner), Some(event)) = (weak.upgrade(), controller.current_event()) else {
                return glib::Propagation::Proceed;
            };
            if key == gdk::Key::Escape && state.is_empty() {
                inner.leave_quick_reply();
                return glib::Propagation::Stop;
            }
            let expand = triggers(&inner.keymap.borrow(), ActionId::ReplyInComposer);
            if matches(&event, &expand) {
                return glib::Propagation::Proceed;
            }
            let model = inner.keys.model();
            let ours = (0..model.n_items())
                .filter_map(|index| model.item(index).and_downcast::<gtk::Shortcut>())
                .filter_map(|shortcut| shortcut.trigger())
                .any(|trigger| trigger.trigger(&event, false) == gdk::KeyMatch::Exact);
            if ours {
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        quick.root.add_controller(guard);
    }

    fn quick_text_changed(&self, key: u64, quick: &QuickReply) {
        let text = quick.text();
        quick.placeholder.set_visible(text.is_empty());
        {
            let mut texts = self.quick.texts.borrow_mut();
            if text.is_empty() {
                texts.remove(&quick.target());
            } else {
                texts.insert(quick.target(), text.clone());
            }
        }
        self.quick_text_is(quick.target(), &text);
        if self.is_shown(key) {
            self.quick_changed();
            if quick.is_focused()
                && let Some(viewport) = quick
                    .root
                    .ancestor(gtk::Viewport::static_type())
                    .and_downcast::<gtk::Viewport>()
            {
                viewport.scroll_to(&quick.root, None);
            }
        }
    }

    /// Tells the listeners what the quick reply on screen is now, when that changed.
    pub(super) fn quick_changed(&self) {
        let state = self
            .shown_quick()
            .map_or(QuickState::default(), |quick| QuickState {
                shown: true,
                has_text: quick.has_text() && !quick.sending.get(),
            });
        if self.quick.state.replace(state) == state {
            return;
        }
        let listeners = self.quick.on_state.borrow().clone();
        for listener in listeners {
            listener(state);
        }
    }

    /// The shown conversation changed in place: an empty quick reply follows the message it
    /// should answer now (a reply arrived); one with text keeps its message.
    pub(super) fn retarget_quick_reply(self: &Rc<Self>, key: u64) {
        let has_quick = self
            .with_page(key, |page| page.quick.is_some())
            .unwrap_or(false);
        if !has_quick {
            self.attach_quick_reply(key);
            return;
        }
        let mine = self.page_addresses(key);
        let change = self
            .with_page(key, |page| {
                let quick = page.quick.clone()?;
                if quick.has_text() {
                    return None;
                }
                let messages = page_messages(page);
                let target = reply_target(&messages, &mine)?;
                if target == quick.target() {
                    return None;
                }
                let message = messages
                    .into_iter()
                    .find(|message| message.summary.id == target)?;
                Some((quick, target, message))
            })
            .flatten();
        if let Some((quick, target, message)) = change {
            let text = self
                .quick
                .texts
                .borrow()
                .get(&target)
                .cloned()
                .unwrap_or_default();
            let (label, known) = self.quick_label(key, target, &message, &mine);
            quick.retarget(target, &label, &text);
            if !known {
                self.label_quick_reply_later(&quick);
            }
        }
        if self.is_shown(key) {
            self.quick_changed();
        }
    }

    /// The quick reply's label for `target` on page `key`: whom it answers, by Reply's setting.
    /// `false` when Reply answers everyone and the target's card, which knows them, isn't
    /// loaded: the label names the sender until [`Inner::label_quick_reply_later`] knows more.
    fn quick_label(
        &self,
        key: u64,
        target: MessageId,
        message: &ConversationMessage,
        mine: &[String],
    ) -> (String, bool) {
        let sender = reply_label(message, mine);
        if !self.reply_all.get() {
            return (sender, true);
        }
        let everyone = self
            .with_page(key, |page| {
                page.item(target)
                    .and_then(|item| item.card.as_ref())
                    .map(|card| card.everyone.clone())
            })
            .flatten();
        match everyone {
            Some(everyone) => (reply_all_label(&everyone).unwrap_or(sender), true),
            None => (sender, false),
        }
    }

    /// Reads whom the quick reply's target's Reply All answers and names them in its label.
    fn label_quick_reply_later(self: &Rc<Self>, quick: &Rc<QuickReply>) {
        let target = quick.target();
        let Some(reads) = self.store.read(target) else {
            return;
        };
        let weak = Rc::downgrade(quick);
        let inner = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let detail = reads
                .detail
                .recv()
                .await
                .ok()
                .and_then(|versioned| versioned.value);
            let (Some(detail), Some(quick), Some(inner)) =
                (detail, weak.upgrade(), inner.upgrade())
            else {
                return;
            };
            if quick.target() != target || !inner.reply_all.get() {
                return;
            }
            let mine = inner.own_addresses(detail.summary.folder);
            if let Some(label) = reply_all_label(&compose_reply::everyone(&detail.headers, &mine)) {
                quick.set_label(&label);
            }
        });
    }

    fn focus_quick_reply(&self) {
        let Some(quick) = self.shown_quick() else {
            return;
        };
        quick.view.grab_focus();
        if let Some(viewport) = quick
            .root
            .ancestor(gtk::Viewport::static_type())
            .and_downcast::<gtk::Viewport>()
        {
            viewport.scroll_to(&quick.root, None);
        }
    }

    /// What the quick reply holds goes to a composer window; with nothing typed, a plain reply.
    fn expand_quick_reply(&self) {
        let Some(quick) = self.shown_quick() else {
            return;
        };
        if is_sending(quick.target()) {
            return;
        }
        let (message, text) = (quick.target(), quick.text());
        let kind = if self.reply_all.get() {
            ReplyKind::ReplyAll
        } else {
            ReplyKind::Reply
        };
        let request = if text.trim().is_empty() {
            ComposeRequest::Reply { message, kind }
        } else {
            ComposeRequest::QuickReply {
                message,
                text,
                kind,
            }
        };
        quick.set_text("");
        self.compose(request);
    }

    fn send_quick_reply(self: &Rc<Self>) {
        let Some(quick) = self.shown_quick() else {
            return;
        };
        if !quick.has_text() || is_sending(quick.target()) {
            return;
        }
        let Some(send) = self.quick.send.borrow().clone() else {
            tracing::warn!("reader: the quick reply has nowhere to send to; its text stays");
            return;
        };
        let (target, text) = (quick.target(), quick.text());
        SENDING.with_borrow_mut(|sending| sending.insert(target));
        for quick in self.quicks_of(target) {
            quick.set_sending(true);
        }
        self.quick_changed();
        let taken = send(target, text.clone());
        let inner = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let taken = taken.await;
            SENDING.with_borrow_mut(|sending| sending.remove(&target));
            if let Some(inner) = inner.upgrade() {
                inner.quick_reply_sent(target, &text, taken);
            }
        });
    }

    /// The quick reply to `target` was sent with `text`, or (`taken` is false) wasn't: its box
    /// can be written in again, and is empty once its text is gone.
    fn quick_reply_sent(&self, target: MessageId, text: &str, taken: bool) {
        let quicks = self.quicks_of(target);
        for quick in &quicks {
            quick.set_sending(false);
            if taken && quick.text() == text {
                quick.set_text("");
            }
        }
        if taken && quicks.is_empty() {
            let mut texts = self.quick.texts.borrow_mut();
            let sent = texts.get(&target).is_none_or(|held| *held == text);
            if sent {
                texts.remove(&target);
            }
            drop(texts);
            if sent {
                self.quick_text_is(target, "");
            }
        }
        self.quick_changed();
    }

    /// Escape in the quick reply: the focus goes to the message it answers, else the selected
    /// one.
    fn leave_quick_reply(&self) {
        let shown = self.shown.borrow();
        let Some(page) = shown.as_ref() else {
            return;
        };
        let target = page.quick.as_ref().map(|quick| quick.target());
        let focus = [target, Some(page.selected)]
            .into_iter()
            .flatten()
            .filter_map(|id| page.item(id))
            .find_map(|item| match &item.card {
                Some(card) => card.focus_target(),
                None => Some(item.row.clone().upcast()),
            });
        drop(shown);
        match focus {
            Some(widget) => {
                widget.grab_focus();
            }
            None => {
                self.stage.grab_focus();
            }
        }
    }

    fn current_message(&self) -> Option<MessageId> {
        let shown = self.shown.borrow();
        let page = shown.as_ref().filter(|page| !page.missing)?;
        let focus = self.stage.root().and_then(|root| root.focus());
        if let Some(focus) = focus
            && let Some(item) = page.items().find(|item| focus.is_ancestor(&item.slot))
        {
            return Some(item.id());
        }
        let ids: Vec<MessageId> = page.items().map(Item::id).collect();
        Some(
            page.current
                .filter(|id| ids.contains(id))
                .unwrap_or(page.selected),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sealwax_domain::model::{Flags, Headers, MessageSummary, ThreadId};

    fn message(id: i64, from: &str, role: FolderRole) -> ConversationMessage {
        ConversationMessage {
            summary: MessageSummary {
                id: MessageId(id),
                folder: FolderId(1),
                thread: ThreadId(1),
                sender_name: String::new(),
                sender_email: from.into(),
                subject: "Hyttetur".into(),
                snippet: String::new(),
                date: id,
                flags: Flags::SEEN,
                has_attachments: false,
                thread_count: 1,
                subscription: false,
                pinned: false,
            },
            reply_to: Vec::new(),
            role,
            copies: Vec::new(),
        }
    }

    #[test]
    fn reply_all_names_everyone_but_the_user() {
        let mine = vec!["Alex@example.test".to_owned()];
        let headers = Headers {
            from: vec![Address::new("Tomas Berg", "tomas@example.test")],
            to: vec![
                Address::new("Alex", "alex@example.test"),
                Address::new("Leah Kim", "leah@example.test"),
            ],
            cc: vec![
                Address::new("", "sana@example.test"),
                Address::new("Leah", "LEAH@example.test"),
            ],
            ..Headers::default()
        };
        let everyone = compose_reply::everyone(&headers, &mine);
        let emails: Vec<&str> = everyone.iter().map(|a| a.email.as_str()).collect();
        assert_eq!(
            emails,
            [
                "tomas@example.test",
                "leah@example.test",
                "sana@example.test"
            ]
        );
        assert_eq!(
            reply_all_label(&everyone).as_deref(),
            Some("Reply to Tomas Berg and 2 others")
        );
        assert_eq!(
            reply_all_label(&everyone[..2]).as_deref(),
            Some("Reply to Tomas Berg and 1 other")
        );
        let alone = Headers {
            from: vec![Address::new("Tomas Berg", "tomas@example.test")],
            to: vec![Address::new("", "alex@example.test")],
            ..Headers::default()
        };
        assert_eq!(
            reply_all_label(&compose_reply::everyone(&alone, &mine)).as_deref(),
            Some("Reply to Tomas Berg")
        );
        assert_eq!(reply_all_label(&[]), None);
    }

    #[test]
    fn the_cards_first_button_is_whom_reply_answers() {
        let ids = |all| replies(all).map(|(id, _, _)| id);
        assert_eq!(
            ids(false),
            [ActionId::Reply, ActionId::ReplyAll, ActionId::Forward]
        );
        assert_eq!(
            ids(true),
            [ActionId::Reply, ActionId::ReplySender, ActionId::Forward]
        );
        assert_eq!(button_label(ActionId::Reply, false), "Reply");
        assert_eq!(button_label(ActionId::Reply, true), "Reply all");
        assert_eq!(button_label(ActionId::ReplySender, true), "Reply to sender");
        assert_eq!(button_label(ActionId::EditDraft, true), "Edit draft");
    }

    #[test]
    fn the_quick_reply_answers_the_latest_message_not_the_users_own() {
        let mine = vec!["alex@example.test".to_owned()];
        let inbox = FolderRole::Inbox;
        let conversation = [
            message(1, "ingrid@example.test", inbox),
            message(2, "tomas@example.test", inbox),
            message(3, "Alex@Example.test", FolderRole::Sent),
        ];
        assert_eq!(reply_target(&conversation, &mine), Some(MessageId(2)));
        // A draft is never answered, the user's own or not.
        let with_draft = [
            message(1, "ingrid@example.test", inbox),
            message(2, "sana@example.test", FolderRole::Drafts),
        ];
        assert_eq!(reply_target(&with_draft, &mine), Some(MessageId(1)));
        // Only the user's own messages: the latest of them.
        let own = [
            message(1, "alex@example.test", FolderRole::Sent),
            message(2, "alex@example.test", FolderRole::Sent),
            message(3, "alex@example.test", FolderRole::Drafts),
        ];
        assert_eq!(reply_target(&own, &mine), Some(MessageId(2)));
        let drafts = [message(1, "alex@example.test", FolderRole::Drafts)];
        assert_eq!(reply_target(&drafts, &mine), None);
        assert_eq!(reply_target(&[], &mine), None);
        // A contact form's message, from the user's own address with the visitor in Reply-To,
        // was received; with the user's own in Reply-To it was sent.
        let form = |reply_to: &str| {
            let mut form = message(3, "alex@example.test", inbox);
            form.reply_to = vec![Address::new("Visitor", reply_to)];
            [message(1, "ingrid@example.test", inbox), form]
        };
        let target = reply_target(&form("visitor@example.test"), &mine);
        assert_eq!(target, Some(MessageId(3)));
        let target = reply_target(&form("ALEX@example.test"), &mine);
        assert_eq!(target, Some(MessageId(1)));
        // From an identity of the account's, or answered at one: the user's own as well.
        let both = [mine.clone(), vec!["support@example.test".to_owned()]].concat();
        let target = reply_target(&form("support@example.test"), &both);
        assert_eq!(target, Some(MessageId(1)));
        let support = [
            message(1, "ingrid@example.test", inbox),
            message(2, "support@example.test", FolderRole::Sent),
        ];
        assert_eq!(reply_target(&support, &both), Some(MessageId(1)));
        // Without the user's addresses, the latest.
        assert_eq!(reply_target(&conversation, &[]), Some(MessageId(3)));
    }

    #[test]
    fn labels_name_whom_the_reply_goes_to() {
        let mine = vec!["alex@example.test".to_owned()];
        let mut received = message(1, "tomas@example.test", FolderRole::Inbox);
        assert_eq!(reply_label(&received, &mine), "Reply to tomas@example.test");
        received.summary.sender_name = "Tomas Berg".into();
        assert_eq!(reply_label(&received, &mine), "Reply to Tomas Berg");
        received.summary.sender_email = "alex@example.test".into();
        assert_eq!(reply_label(&received, &mine), "Reply");
        let twice = |email: &str| Address::new("Visitor", email);
        received.reply_to = vec![twice("visitor@example.test"), twice("Visitor@Example.test")];
        assert_eq!(reply_label(&received, &mine), "Reply to Visitor");
        // The Reply-To is whom the reply goes to, whoever the message is from.
        received.reply_to = vec![Address::new("Visitor", "visitor@example.test")];
        assert_eq!(reply_label(&received, &mine), "Reply to Visitor");
        received.summary.sender_email = "noreply@example.test".into();
        assert_eq!(reply_label(&received, &mine), "Reply to Visitor");
        let nobody = message(2, "", FolderRole::Inbox);
        assert_eq!(reply_label(&nobody, &mine), "Reply");
    }

    #[test]
    fn the_hint_names_the_keys_in_use() {
        let keymap = Keymap::default();
        assert_eq!(
            expand_hint(&keymap),
            "Expand to the full composer with Ctrl+Shift+E"
        );
        let unbound = Keymap::with_overrides([(ActionId::ReplyInComposer, Vec::new())]);
        assert_eq!(expand_hint(&unbound), "Expand to the full composer");
    }

    #[test]
    fn a_report_prints_no_text() {
        let report = QuickReport {
            target: MessageId(4),
            label: "Reply to Tomas Berg".into(),
            text: "See you Friday".into(),
            focused: true,
            send_sensitive: true,
        };
        let printed = format!("{report:?}");
        assert!(
            !printed.contains("Friday") && !printed.contains("Tomas"),
            "{printed}"
        );
    }
}
