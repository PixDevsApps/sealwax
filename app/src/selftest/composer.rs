//! Self-test commands for the composer (M6: ML-067, ML-071, ML-072, ML-079), a card docked in
//! the main window since the user's UI tweak of 2026-10-08, against the app's own composer, on
//! the store's backend (the app's) or, after `composer-backend stand-in`, phase A's in-memory
//! stand-in, whose records the `sent`, `saves`, `stored` … checks read; the `db`, `outbox` and
//! `open-drafts` checks read the store. Keys and typing go through Broadway as real key presses
//! to the main window (`broadway.rs`); `composer-insert` types through the editor's helper
//! instead. Toolbar buttons are clicked with `emit_clicked`. Every name, address and message is
//! fictional; the canary listens on 127.0.0.1 only.
//!
//! | Command | What it does |
//! | --- | --- |
//! | `composer-backend store\|stand-in` | The backend new composers use |
//! | `composer-store-message plans\|elsewhere inbox\|drafts` | Stores that fictional message whole in the first account's folder of that role, under its name |
//! | `composer-open new\|reply\|reply-all\|forward\|server-draft [NAME]` | Opens a composer for that request; NAME a stored message (message 1 without) |
//! | `composer-open mailto URI`, `quick-reply TEXT`, `quick-reply-to NAME TEXT`, `draft N\|last` | The same with what the request carries (`last`: the draft `composer-close` closed last) |
//! | `composer-wait` | Waits until the newest composer's body is loaded |
//! | `composer-pick N` | Later commands act on composer N (0 the oldest); the newest by default |
//! | `composer-insert TEXT` | Types TEXT at the caret through the helper (`insertText`) |
//! | `composer-nest N HTML` | HTML at the end of the body, inside N quotes of one `div` each, with "after it" below |
//! | `composer-type TEXT` | Types TEXT as key presses, a character at a time |
//! | `composer-key KEY [COUNT]` | Presses KEY (a GTK accelerator) COUNT times |
//! | `composer-focus body\|to\|cc\|bcc\|subject` | Puts the keyboard focus there (the body: until its page has the focus and has drawn two frames) |
//! | `composer-body HTML` | Replaces the body (as a paste of the editor's own content would) |
//! | `composer-caret start\|end\|TEXT` | Puts the caret there (before TEXT) |
//! | `composer-select TEXT` | Selects TEXT in the body |
//! | `composer-click NAME` | Clicks the button NAME (`composer-bold`, `composer-send`, a chip's remove…) |
//! | `composer-pointer NAME [X Y]` | A real click (Broadway's) on the widget NAME in the main window, in its middle or X, Y px from its top left (`composer-title`, `composer-backdrop`…) |
//! | `composer-action NAME` | Activates `win.NAME` on the card (its own `win` group) |
//! | `composer-style TAG` | Picks a paragraph style (`p`, `h1`, `h2`, `h3`, `pre`) |
//! | `composer-link URL\|- apply\|remove\|cancel` | Answers the open link dialog |
//! | `composer-discard-answer discard\|cancel` | Answers the open discard dialog |
//! | `composer-pgp-keys` | Makes the PGP keys `app/src/selftest/pgp.rs` describes in the run's keyring |
//! | `composer-pick-key N\|cancel` | Answers the key picker: the Nth key, then Use This Key |
//! | `composer-clipboard html\|text\|image\|hostile TEXT` | Puts that on the clipboard (`hostile` builds S7's paste with the canary's URLs) |
//! | `composer-canary` | Starts a local HTTP canary on 127.0.0.1 |
//! | `composer-make-file PATH BYTES` | Writes a file of BYTES bytes under `$TMP` |
//! | `composer-attach PATH…` | Attach File… with the chooser answering PATH… |
//! | `composer-drop body\|window PATH…` | Takes PATH… as files dropped over the body or elsewhere |
//! | `composer-drop-image NAME` | Drops a small PNG named NAME inside the page (the helper's drop path) |
//! | `composer-remove-attachment N` | Clicks attachment card N's × |
//! | `composer-suggestion N` | Clicks suggestion N |
//! | `composer-limit BYTES\|none` | The stand-in's submission limit |
//! | `composer-slow-prepare MS` | The stand-in takes MS to prepare a draft |
//! | `composer-identity LABEL NAME ADDRESS` | An identity every account can send from |
//! | `composer-from N` | Picks sender N on the From chip |
//! | `composer-close` | Closes the card as its Close button does |
//! | `composer-leave-answer unsaved\|saving stay\|retry\|go` | Answers the open dialog of a card, window or Quit that can't save |
//! | `composer-hold-files on\|off` | Files and images wait before they are stored, or go on |
//! | `composer-hold-read MS\|fail\|off` | Reading the body takes MS more, fails, or works again |
//! | `composer-insert-behind TEXT` | Inserts TEXT once the page is free, without waiting for it |
//! | `composer-quick-text NAME TEXT` | The quick reply to the stored message NAME holds TEXT |
//! | `composer-quick-draft NAME` | The newest closed reply to NAME is the draft `last` |
//! | `composer-crash` | Ends the page's web process, as a crash would |
//! | `composer-store-copy` | Stores the newest composer's draft as a message in the first account's Drafts folder, as its upload would, under the name `copy` |
//! | `composer-save-all [behind]` | Saves every open draft as Quit does; with `behind` the script goes on meanwhile |
//! | `composer-remember` | The newest composer's draft is the draft `last` |
//! | `composer-edit-for MS EVERY` | Types a character through the helper every EVERY ms for MS ms |
//! | `composer-measure-attach PATH` | Attaches PATH and reports how long the GTK thread went without a turn |
//! | `composer-typing N` | Types N characters as key presses and reports key → change (Broadway's; informational) |
//! | `composer-screenshot PATH` | Renders the main window, the card in it, to PATH |
//! | `composer-old-forward signature\|file\|same-file` | The last draft closed becomes a forward as 1.8.1 saved one whose message is gone since: the styled signature's part has the type of then, and holds the signature or another file's text; `same-file`: a file of no known type that holds what the signature does |
//! | `assert-composer count N` | Open composers |
//! | `assert-composer state open\|minimized\|expanded` | The card's state in the dock |
//! | `assert-composer bounds X,Y,W,H` | The card's rectangle in the dock, in px |
//! | `assert-composer backdrop BOOL` | The backdrop of an expanded card shows |
//! | `assert-composer loaded\|spell BOOL` | The body is loaded; spell checking is on |
//! | `assert-composer labelled` | Every control of the card has an accessible name, and icon-only ones a tooltip |
//! | `assert-composer theme` | The body's background is the theme's |
//! | `assert-composer eval SCRIPT VALUE` | SCRIPT, run in the helper's world, gives VALUE |
//! | `assert-composer stored ID FIELD TEXT` | The stand-in's draft ID holds TEXT in FIELD |
//! | `assert-composer db current\|last\|N FIELD TEXT` | The store's draft holds TEXT in FIELD: `to`, `cc`, `bcc`, `subject`, `from`, `html`, `in-reply-to`, `references`, `message-id`, `parts`, `inline`, `attached`, `open`, `sending`, `account` (its name), `pgp` (`sign`, `encrypt`, `sign,encrypt` or `none`, then ` +address=FINGERPRINT` per picked key) |
//! | `assert-composer db-gone current\|last\|N` | The store has no such draft |
//! | `assert-composer outbox N`, `open-drafts N` | The store's outbox entries; drafts marked open |
//! | `composer-type-log PATH EVERY COUNT` | Types a letter through the helper every EVERY ms, COUNT times, logging `index unix-ms` after a `pid` line (the kill -9 harness) |
//! | `composer-write-text PATH` | Writes the draft's id and the body's text to PATH (the kill -9 harness) |
//! | `assert-composer title\|subject\|from\|style TEXT` | The header's title, the subject, the sender's address, the style menu |
//! | `assert-composer senders A,B` | The From chip's choices, by address, in order |
//! | `assert-composer chips FIELD A,B\|none` | The valid recipients of `to`, `cc` or `bcc` |
//! | `assert-composer invalid FIELD N` | Error chips in FIELD |
//! | `assert-composer entry FIELD TEXT` | What FIELD's entry holds |
//! | `assert-composer html-has\|html-lacks TEXT` | The serialised body contains TEXT, or not |
//! | `assert-composer pressed NAME BOOL` | Toolbar button NAME shows as pressed |
//! | `assert-composer enabled ACTION BOOL` | `win.ACTION` is enabled |
//! | `assert-composer shown NAME BOOL` | Widget NAME is on screen |
//! | `assert-composer focus body\|to\|cc\|bcc\|subject` | Where the keyboard focus is |
//! | `assert-composer suggestions N`, `selected N` | Suggestions shown, the selected one |
//! | `assert-composer attachments N`, `attachment N name\|size TEXT` | The footer's cards |
//! | `assert-composer parts N` | Inline images in the draft |
//! | `assert-composer warning TEXT\|none` | The footer's warning (the size, missing attachments) contains TEXT |
//! | `assert-composer problem TEXT` | The card has no draft and says why: TEXT is in it |
//! | `assert-composer keys TEXT\|none` | The line about the recipients' keys contains TEXT (ADR-032) |
//! | `assert-composer active NAME BOOL` | The toggle NAME (`composer-sign`, `composer-encrypt`) is on |
//! | `assert-composer saved BOOL` | "Draft saved HH:MM" shows |
//! | `assert-composer saves N` | At least N saves so far |
//! | `assert-composer save-lag MS` | Every edit was followed by a save within MS ms |
//! | `assert-composer sent\|discarded\|closed N` | What the stand-in recorded |
//! | `assert-composer last-sent FIELD TEXT` | The last sent draft's to, cc, bcc, subject, from or html contains TEXT |
//! | `assert-composer ran NAMES\|none` | The commands the card ran since the last check |
//! | `assert-composer canary N`, `refused N`, `remote N` | Canary hits; what the view refused; non-local loads |
//! | `assert-composer cid-served N` | At least N `cid:` images served |
//! | `assert-composer undo\|redo BOOL` | WebKit has something to undo or redo |
//! | `assert-composer toast TEXT` | A toast containing TEXT shows |
//! | `assert-composer dialog link\|discard\|pick-key BOOL` | That dialog is open |
//! | `assert-composer link-address TEXT` | What the link dialog's address field holds |

use super::script::boolean;
use super::{Harness, StepResult, broadway, equal, number};
use crate::composer::{self, ComposeRequest, Composer};
use gtk4 as gtk;
use gtk4::glib::translate::IntoGlib;
use gtk4::prelude::*;
use gtk4::{gdk, glib};
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_domain::compose::ReplyKind;
use sealwax_domain::model::{DraftId, MessageId};
use sealwax_ui_model::actions::ActionId;
use std::cell::{Cell, RefCell};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The commands this module adds to the script format, with their argument counts.
pub(super) const COMMANDS: &[(&str, usize, usize)] = &[
    ("composer-open", 1, 3),
    ("composer-pgp-keys", 0, 0),
    ("composer-pick-key", 1, 1),
    ("composer-backend", 1, 1),
    ("composer-store-message", 2, 2),
    ("composer-type-log", 3, 3),
    ("composer-write-text", 1, 1),
    ("composer-wait", 0, 0),
    ("composer-pick", 1, 1),
    ("composer-insert", 1, 1),
    ("composer-nest", 2, 2),
    ("composer-type", 1, 1),
    ("composer-key", 1, 2),
    ("composer-focus", 1, 1),
    ("composer-body", 1, 1),
    ("composer-caret", 1, 1),
    ("composer-select", 1, 1),
    ("composer-click", 1, 1),
    ("composer-pointer", 1, 3),
    ("composer-action", 1, 1),
    ("composer-style", 1, 1),
    ("composer-link", 2, 2),
    ("composer-discard-answer", 1, 1),
    ("composer-leave-answer", 2, 2),
    ("composer-hold-files", 1, 1),
    ("composer-clipboard", 1, 2),
    ("composer-canary", 0, 0),
    ("composer-make-file", 2, 2),
    ("composer-attach", 1, usize::MAX),
    ("composer-drop", 2, usize::MAX),
    ("composer-drop-image", 1, 1),
    ("composer-remove-attachment", 1, 1),
    ("composer-suggestion", 1, 1),
    ("composer-limit", 1, 1),
    ("composer-identity", 3, 3),
    ("composer-slow-prepare", 1, 1),
    ("composer-from", 1, 1),
    ("composer-close", 0, 0),
    ("composer-hold-read", 1, 1),
    ("composer-insert-behind", 1, 1),
    ("composer-quick-text", 2, 2),
    ("composer-quick-draft", 1, 1),
    ("composer-crash", 0, 0),
    ("composer-store-copy", 0, 0),
    ("composer-old-forward", 1, 1),
    ("composer-save-all", 0, 1),
    ("composer-remember", 0, 0),
    ("composer-edit-for", 2, 2),
    ("composer-measure-attach", 1, 1),
    ("composer-typing", 1, 1),
    ("composer-screenshot", 1, 1),
    ("assert-composer", 1, 4),
];

const WAIT: Duration = Duration::from_secs(15);

/// A 4×3 PNG, for pasted and dropped images.
const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x03, 0x08, 0x02, 0x00, 0x00, 0x00, 0xb4, 0x0d, 0xb1,
    0xfe, 0x00, 0x00, 0x00, 0x15, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
    0x1f, 0x88, 0x19, 0x18, 0xa0, 0x34, 0x03, 0x58, 0x04, 0x00, 0x76, 0x2e, 0x0b, 0xf5, 0x9d, 0xc6,
    0x81, 0x89, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

/// The window whose key and button releases are counted, and the counter.
type Watched = (glib::WeakRef<gtk::Window>, Rc<Cell<u64>>);

struct Canary {
    port: u16,
    hits: Arc<Mutex<Vec<String>>>,
}

thread_local! {
    static PICKED: Cell<Option<usize>> = const { Cell::new(None) };
    /// The stand-in is the backend (`composer-backend stand-in`); the app starts on the store.
    static STAND_IN_ACTIVE: Cell<bool> = const { Cell::new(false) };
    /// Messages `composer-store-message` stored, by name.
    static MESSAGES: RefCell<Vec<(String, MessageId)>> = const { RefCell::new(Vec::new()) };
    /// The draft of the composer `composer-close` closed last, or `composer-remember` named.
    static LAST_ID: Cell<Option<DraftId>> = const { Cell::new(None) };
    /// While `composer-hold-files on` keeps files from being stored.
    static HELD_FILES: RefCell<Option<async_channel::Sender<()>>> = const { RefCell::new(None) };
    static CANARY: RefCell<Option<Canary>> = const { RefCell::new(None) };
    static RAN_SEEN: Cell<usize> = const { Cell::new(0) };
    static RELEASES: RefCell<Option<Watched>> = const { RefCell::new(None) };
}

pub(super) fn handles(command: &str) -> bool {
    COMMANDS.iter().any(|(name, _, _)| *name == command)
}

fn composer() -> Result<Composer, String> {
    let composers = composer::composers();
    let picked = PICKED.with(Cell::get);
    let found = match picked {
        Some(index) => composers.get(index).cloned(),
        None => composers.last().cloned(),
    };
    found.ok_or_else(|| "there is no composer".to_owned())
}

fn stand_in() -> Result<Rc<composer::stand_in::StandIn>, String> {
    composer::stand_in().ok_or_else(|| "the stand-in backend isn't in use".to_owned())
}

fn setup_stand_in() -> Result<Rc<composer::stand_in::StandIn>, String> {
    composer::stand_in().ok_or_else(|| "the stand-in backend isn't in use".to_owned())
}

pub(super) async fn step(harness: &Harness, command: &str, args: &[String]) -> StepResult {
    let arg = |index: usize| args[index].as_str();
    match command {
        "composer-open" => {
            let named = |name: Option<&String>| match name {
                None => Ok(MessageId(1)),
                Some(name) => message_named(name),
            };
            let reply = |kind| -> Result<ComposeRequest, String> {
                Ok(ComposeRequest::Reply {
                    message: named(args.get(1))?,
                    kind,
                })
            };
            let request = match (arg(0), args.get(1).map(String::as_str), args.get(2)) {
                ("new", None, None) => ComposeRequest::New { account: None },
                ("reply", _, None) => reply(ReplyKind::Reply)?,
                ("reply-all", _, None) => reply(ReplyKind::ReplyAll)?,
                ("forward", _, None) => reply(ReplyKind::Forward)?,
                ("server-draft", _, None) => ComposeRequest::ServerDraft(named(args.get(1))?),
                ("quick-reply", Some(text), None) => ComposeRequest::QuickReply {
                    message: MessageId(1),
                    text: text.to_owned(),
                    kind: ReplyKind::Reply,
                },
                ("quick-reply-to", Some(name), Some(text)) => ComposeRequest::QuickReply {
                    message: message_named(name)?,
                    text: text.to_owned(),
                    kind: ReplyKind::Reply,
                },
                ("mailto", Some(uri), None) => ComposeRequest::Mailto(
                    sealwax_domain::mailto::parse(uri).map_err(|error| error.to_string())?,
                ),
                ("draft", Some("last"), None) => ComposeRequest::Draft(
                    LAST_ID
                        .with(Cell::get)
                        .ok_or("no composer was closed yet")?,
                ),
                ("draft", Some(id), None) => ComposeRequest::Draft(DraftId(number(id)? as i64)),
                _ => return Err("composer-open: unknown request".to_owned()),
            };
            PICKED.with(|picked| picked.set(None));
            composer::open(&harness.app, request);
            harness.wait_until_settled().await;
            Ok(())
        }
        "composer-wait" => {
            let started = Instant::now();
            loop {
                if let Ok(composer) = composer()
                    && composer.is_loaded()
                {
                    break;
                }
                if started.elapsed() > WAIT {
                    return Err("the composer's body never loaded".to_owned());
                }
                glib::timeout_future(Duration::from_millis(20)).await;
            }
            settle(harness).await;
            Ok(())
        }
        "composer-pick" => {
            let index = number(arg(0))?;
            PICKED.with(|picked| picked.set(Some(index)));
            Ok(())
        }
        "composer-nest" => {
            let depth = number(arg(0))?;
            let html = format!(
                "{}{}{}<div>after it</div>",
                "<blockquote><div>".repeat(depth),
                arg(1),
                "</div></blockquote>".repeat(depth)
            );
            composer()?
                .editor()
                .eval(&format!(
                    "document.body.insertAdjacentHTML('beforeend', {})",
                    literal(&html)
                ))
                .await?;
            Ok(())
        }
        "composer-insert" => {
            composer()?.editor().insert_text(arg(0)).await;
            settle(harness).await;
            Ok(())
        }
        "composer-type" => {
            let composer = composer()?;
            let watch = releases(&composer);
            for character in arg(0).chars() {
                let keysym = gdk::unicode_to_keyval(u32::from(character));
                broadway::key(keysym, 0).map_err(|error| error.to_string())?;
            }
            delivered(watch, arg(0).chars().count() as u64).await;
            settle(harness).await;
            Ok(())
        }
        "composer-key" => {
            let composer = composer()?;
            let times = args.get(1).map_or(Ok(1), |count| number(count))?;
            for _ in 0..times {
                let watch = releases(&composer);
                press(arg(0))?;
                delivered(watch, 1).await;
            }
            settle(harness).await;
            Ok(())
        }
        "composer-focus" => {
            let composer = composer()?;
            if let Some(window) = composer.window() {
                window.present();
            }
            focus_target(&composer, arg(0))?.grab_focus();
            if arg(0) == "body" {
                page_focused(&composer).await?;
            }
            settle(harness).await;
            Ok(())
        }
        "composer-body" => {
            let composer = composer()?;
            composer.editor().set_content(arg(0)).await;
            settle(harness).await;
            Ok(())
        }
        "composer-caret" => {
            let composer = composer()?;
            let script = match arg(0) {
                "start" => "sealwaxComposer.caretAtStart()".to_owned(),
                "end" => "sealwaxComposer.caretAtEnd()".to_owned(),
                text => format!("sealwaxComposer.caretAt({}, 0)", literal(text)),
            };
            run_true(&composer, &script).await?;
            composer.editor().view().grab_focus();
            settle(harness).await;
            Ok(())
        }
        "composer-select" => {
            let composer = composer()?;
            run_true(
                &composer,
                &format!("sealwaxComposer.selectText({})", literal(arg(0))),
            )
            .await?;
            composer.editor().view().grab_focus();
            settle(harness).await;
            Ok(())
        }
        "composer-click" => {
            let composer = composer()?;
            let widget = composer
                .widget(arg(0))
                .ok_or_else(|| format!("no widget named {}", arg(0)))?;
            if let Some(menu) = widget.downcast_ref::<gtk::MenuButton>() {
                menu.popup();
            } else if let Some(button) = widget.downcast_ref::<gtk::Button>() {
                if !button.is_sensitive() {
                    return Err(format!("{} is insensitive", arg(0)));
                }
                button.emit_clicked();
            } else {
                return Err(format!("{} is not a button", arg(0)));
            }
            settle(harness).await;
            Ok(())
        }
        "composer-pointer" => {
            let widget = harness.widget(arg(0))?;
            let at = match (args.get(1), args.get(2)) {
                (Some(x), Some(y)) => Some((number(x)? as f64, number(y)? as f64)),
                _ => None,
            };
            super::triage::click_at(harness, &widget, at).await?;
            settle(harness).await;
            Ok(())
        }
        "composer-action" => {
            let composer = composer()?;
            WidgetExt::activate_action(composer.root(), &format!("win.{}", arg(0)), None)
                .map_err(|_| format!("no action win.{}", arg(0)))?;
            settle(harness).await;
            Ok(())
        }
        "composer-style" => {
            let composer = composer()?;
            WidgetExt::activate_action(
                composer.root(),
                "composer.style",
                Some(&arg(0).to_variant()),
            )
            .map_err(|_| "no style action".to_owned())?;
            settle(harness).await;
            Ok(())
        }
        "composer-link" => {
            let dialog = dialog(&composer()?, "composer-link-dialog")?;
            if arg(0) != "-" {
                let entry = dialog
                    .extra_child()
                    .and_downcast::<gtk::Entry>()
                    .ok_or("the link dialog has no entry")?;
                entry.set_text(arg(0));
            }
            respond(&dialog, arg(1))?;
            settle(harness).await;
            Ok(())
        }
        "composer-pgp-keys" => super::pgp::composer_keys(),
        "composer-pick-key" => {
            let dialog = dialog(&composer()?, "composer-pick-key-dialog")?;
            if arg(0) == "cancel" {
                respond(&dialog, "cancel")?;
            } else {
                let name = format!("composer-key-{}", arg(0));
                let mut found = None;
                if let Some(child) = dialog.extra_child() {
                    super::collect(&child, &mut |widget| {
                        if widget.widget_name() == name.as_str() {
                            found = widget.clone().downcast::<gtk::CheckButton>().ok();
                        }
                    });
                }
                found
                    .ok_or_else(|| format!("the picker has no {name}"))?
                    .set_active(true);
                respond(&dialog, "use")?;
            }
            settle(harness).await;
            Ok(())
        }
        "composer-discard-answer" => {
            let dialog = dialog(&composer()?, "composer-discard-dialog")?;
            respond(&dialog, arg(0))?;
            settle(harness).await;
            Ok(())
        }
        "composer-leave-answer" => {
            let name = format!("composer-{}-dialog", arg(0));
            let dialog = harness
                .window()?
                .window()
                .visible_dialog()
                .and_downcast::<adw::AlertDialog>()
                .filter(|dialog| dialog.widget_name() == name)
                .ok_or_else(|| format!("{name} isn't open"))?;
            respond(&dialog, arg(1))?;
            settle(harness).await;
            Ok(())
        }
        "composer-hold-files" => {
            let held = (arg(0) == "on").then(composer::attachments::hold);
            HELD_FILES.with(|files| files.replace(held));
            settle(harness).await;
            Ok(())
        }
        "composer-clipboard" => set_clipboard(arg(0), args.get(1).map(String::as_str)),
        "composer-canary" => start_canary(),
        "composer-make-file" => {
            let path = scratch(harness, arg(0))?;
            let size = number(arg(1))?;
            let bytes: Vec<u8> = (0..size).map(|index| (index * 31 % 251) as u8).collect();
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            std::fs::write(&path, bytes).map_err(|error| error.to_string())
        }
        "composer-attach" => {
            let composer = composer()?;
            let paths = args
                .iter()
                .map(|path| scratch(harness, path))
                .collect::<Result<Vec<_>, _>>()?;
            composer::answer_chooser(paths);
            WidgetExt::activate_action(composer.root(), "win.attach-file", None)
                .map_err(|_| "no attach action".to_owned())?;
            settle(harness).await;
            Ok(())
        }
        "composer-drop" => {
            let composer = composer()?;
            let paths = args[1..]
                .iter()
                .map(|path| scratch(harness, path))
                .collect::<Result<Vec<_>, _>>()?;
            composer.drop_files(paths, arg(0) == "body");
            settle(harness).await;
            Ok(())
        }
        "composer-drop-image" => {
            let composer = composer()?;
            let data = glib::base64_encode(TINY_PNG);
            run_true(
                &composer,
                &format!(
                    "sealwaxComposer.testDrop({}, 'image/png', {})",
                    literal(arg(0)),
                    literal(&data)
                ),
            )
            .await?;
            settle(harness).await;
            Ok(())
        }
        "composer-remove-attachment" => {
            let composer = composer()?;
            let card = composer
                .tray()
                .cards()
                .get(number(arg(0))?)
                .cloned()
                .ok_or("no such attachment")?;
            let remove = card
                .last_child()
                .and_downcast::<gtk::Button>()
                .ok_or("the card has no remove button")?;
            remove.emit_clicked();
            settle(harness).await;
            Ok(())
        }
        "composer-suggestion" => {
            let composer = composer()?;
            let index = number(arg(0))?;
            let field = ["to", "cc", "bcc"]
                .into_iter()
                .filter_map(|name| composer.field(name))
                .find(|field| field.suggestions_open())
                .ok_or("no suggestions are open")?;
            let row = field
                .suggestion_rows()
                .get(index)
                .cloned()
                .ok_or("no such suggestion")?;
            row.emit_activate();
            settle(harness).await;
            Ok(())
        }
        "composer-slow-prepare" => {
            let takes = Duration::from_millis(number(arg(0))? as u64);
            setup_stand_in()?.set_prepare_takes(takes);
            Ok(())
        }
        "composer-limit" => {
            let limit = match arg(0) {
                "none" => None,
                bytes => Some(number(bytes)? as u64),
            };
            if STAND_IN_ACTIVE.with(Cell::get) {
                setup_stand_in()?.set_limit(limit);
            } else {
                composer::store_backend()
                    .ok_or("the store backend isn't set")?
                    .set_limit(limit);
            }
            Ok(())
        }
        "composer-backend" => {
            match arg(0) {
                "stand-in" => {
                    composer::use_stand_in(&harness.app);
                    STAND_IN_ACTIVE.with(|active| active.set(true));
                }
                "store" => {
                    composer::use_store(&harness.app);
                    STAND_IN_ACTIVE.with(|active| active.set(false));
                }
                other => return Err(format!("use stand-in or store, not {other}")),
            }
            Ok(())
        }
        "composer-store-message" => store_message(harness, arg(0), arg(1)).await,
        "composer-type-log" => {
            type_log(
                harness,
                arg(0),
                Duration::from_millis(number(arg(1))? as u64),
                number(arg(2))?,
            )
            .await
        }
        "composer-write-text" => {
            let composer = composer()?;
            let text = composer
                .editor()
                .eval("sealwaxComposer.text()")
                .await?
                .to_str()
                .to_string();
            let path = scratch(harness, arg(0))?;
            let id = composer.id().map_or(0, |id| id.0);
            std::fs::write(&path, format!("{id}\n{text}")).map_err(|error| error.to_string())?;
            println!(
                "  # draft {id}: {} characters recovered",
                text.trim().chars().count()
            );
            Ok(())
        }
        "composer-identity" => {
            setup_stand_in()?.add_identity(arg(0), arg(1), arg(2));
            Ok(())
        }
        "composer-from" => {
            composer()?.select_sender(number(arg(0))?);
            settle(harness).await;
            Ok(())
        }
        "composer-close" => {
            let composer = composer()?;
            LAST_ID.with(|last| last.set(composer.id()));
            composer.close();
            settle(harness).await;
            Ok(())
        }
        "composer-hold-read" => {
            let before = match args[0].as_str() {
                "off" => String::new(),
                "fail" => "throw new Error('held');".to_owned(),
                ms => format!(
                    "const end = Date.now() + {}; while (Date.now() < end) {{}}",
                    number(ms)?
                ),
            };
            composer()?
                .editor()
                .eval(&format!(
                    "(() => {{ const own = sealwaxComposer; own.read ??= own.serialize; \
                     own.serialize = (domain) => {{ {before} return own.read(domain); }}; \
                     return true; }})()"
                ))
                .await?;
            Ok(())
        }
        "composer-insert-behind" => {
            composer()?
                .editor()
                .eval_detached(&format!("sealwaxComposer.insertText({})", literal(arg(0))));
            Ok(())
        }
        "composer-quick-text" => {
            crate::compose_actions::quick_text(message_named(arg(0))?, arg(1));
            Ok(())
        }
        "composer-quick-draft" => {
            let store = harness.state.mailbox().shared_store().ok_or("no store")?;
            let found = store.reply_draft(message_named(arg(0))?).recv().await;
            let found = found.map_err(|error| error.to_string())?;
            LAST_ID.with(|last| last.set(found.map(|draft| draft.id)));
            Ok(())
        }
        "composer-crash" => {
            webkit6::prelude::WebViewExt::terminate_web_process(composer()?.editor().view());
            glib::timeout_future(Duration::from_millis(300)).await;
            Ok(())
        }
        "composer-store-copy" => {
            let id = draft_named("current")?;
            let store = harness.state.mailbox().shared_store().ok_or("no store")?;
            let stored = store.draft(id).recv().await;
            let stored = stored.map_err(|error| error.to_string())?.ok_or("gone")?;
            COPY.with(|copy| copy.replace(stored.draft.message_id));
            store_message(harness, "copy", "drafts").await
        }
        "composer-old-forward" => old_forward(harness, arg(0)).await,
        "composer-save-all" => {
            if args.first().is_some_and(|how| how == "behind") {
                glib::spawn_future_local(async {
                    composer::save_all().await;
                });
            } else {
                composer::save_all().await;
            }
            settle(harness).await;
            Ok(())
        }
        "composer-remember" => {
            let id = composer()?.id();
            LAST_ID.with(|last| last.set(id));
            Ok(())
        }
        "composer-edit-for" => {
            let composer = composer()?;
            let total = Duration::from_millis(number(arg(0))? as u64);
            let every = Duration::from_millis(number(arg(1))? as u64);
            let started = Instant::now();
            let mut typed = 0;
            while started.elapsed() < total {
                composer.editor().insert_text("a").await;
                typed += 1;
                glib::timeout_future(every).await;
            }
            println!("  # typed {typed} characters over {} ms", total.as_millis());
            Ok(())
        }
        "composer-measure-attach" => measure_attach(harness, arg(0)).await,
        "composer-typing" => typing(harness, number(arg(0))?).await,
        "composer-screenshot" => {
            let composer = composer()?;
            let path = Path::new(arg(0));
            let window = composer.window().ok_or("the composer is in no window")?;
            super::screenshot::capture(&window, path)?;
            println!("  # {}", super::normalise(path).display());
            Ok(())
        }
        "assert-composer" => check(harness, args).await,
        other => Err(format!("unknown command {other}")),
    }
}

async fn settle(harness: &Harness) {
    harness.wait_until_settled().await;
    glib::timeout_future(Duration::from_millis(30)).await;
    harness.wait_until_settled().await;
}

fn literal(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

async fn run_true(composer: &Composer, script: &str) -> StepResult {
    let value = composer.editor().eval(script).await?;
    if value.to_boolean() {
        Ok(())
    } else {
        Err(format!("{script} found nothing"))
    }
}

fn scratch(harness: &Harness, path: &str) -> Result<PathBuf, String> {
    let path = super::normalise(Path::new(path));
    if path.starts_with(&harness.root) {
        Ok(path)
    } else {
        Err(format!(
            "{} is outside the scratch directory",
            path.display()
        ))
    }
}

/// Waits until the body's page has the focus and has drawn two frames since: an edit made by
/// script in the moment after the focus moves can miss WebKit's undo stack
/// (`composer-editing`'s first Undo check failed 6 of 48 runs so).
async fn page_focused(composer: &Composer) -> StepResult {
    let editor = composer.editor();
    let started = Instant::now();
    let mut asked = false;
    loop {
        let script = if asked {
            "window.sealwaxFramesAfterFocus === 2"
        } else {
            "document.hasFocus() && (window.sealwaxFramesAfterFocus = 0, \
             requestAnimationFrame(() => requestAnimationFrame(() => \
             { window.sealwaxFramesAfterFocus = 2; })), true)"
        };
        if editor.eval(script).await?.to_boolean() {
            if asked {
                return Ok(());
            }
            asked = true;
        }
        if started.elapsed() > Duration::from_secs(5) {
            return Err("the body's page never took the focus".into());
        }
        glib::timeout_future(Duration::from_millis(10)).await;
    }
}

fn focus_target(composer: &Composer, name: &str) -> Result<gtk::Widget, String> {
    Ok(match name {
        "body" => composer.editor().view().clone().upcast(),
        "subject" => composer.subject().clone().upcast(),
        field => composer
            .field(field)
            .ok_or_else(|| format!("no field {field}"))?
            .entry()
            .clone()
            .upcast(),
    })
}

fn focus_name(composer: &Composer) -> String {
    let Some(focus) = composer
        .window()
        .and_then(|window| gtk::prelude::GtkWindowExt::focus(&window))
    else {
        return "none".to_owned();
    };
    for name in ["body", "subject", "to", "cc", "bcc"] {
        if let Ok(target) = focus_target(composer, name)
            && (focus == target || focus.is_ancestor(&target))
        {
            return name.to_owned();
        }
    }
    format!("{} {}", focus.type_().name(), focus.widget_name())
}

/// A draft's Sign and Encrypt for the checks: `sign`, `encrypt`, `sign,encrypt` or `none`,
/// then each picked key as `+address=FINGERPRINT`.
fn protection_text(protection: &sealwax_domain::compose::protect::Protection) -> String {
    let mut text = match (protection.sign, protection.encrypt) {
        (true, true) => "sign,encrypt".to_owned(),
        (true, false) => "sign".to_owned(),
        (false, true) => "encrypt".to_owned(),
        (false, false) => "none".to_owned(),
    };
    for (address, fingerprint) in &protection.picked {
        text.push_str(&format!(" +{address}={fingerprint}"));
    }
    text
}

fn dialog(composer: &Composer, name: &str) -> Result<adw::AlertDialog, String> {
    composer
        .window()
        .and_then(|window| window.visible_dialog())
        .and_downcast::<adw::AlertDialog>()
        .filter(|dialog| dialog.widget_name() == name)
        .ok_or_else(|| format!("{name} is not open"))
}

fn respond(dialog: &adw::AlertDialog, response: &str) -> StepResult {
    if !dialog.has_response(response) {
        return Err(format!("the dialog has no response {response}"));
    }
    if !dialog.is_response_enabled(response) {
        return Err(format!("the dialog's {response} is disabled"));
    }
    dialog.emit_by_name::<()>("response", &[&response]);
    dialog.force_close();
    Ok(())
}

/// Presses `spec` (a GTK accelerator) with the keysym already chosen.
fn press(spec: &str) -> StepResult {
    let (keyval, mods) =
        gtk::accelerator_parse(spec).ok_or_else(|| format!("GTK can't parse the key {spec}"))?;
    let mut state = 0;
    let mut keyval = keyval;
    if mods.contains(gdk::ModifierType::SHIFT_MASK) {
        state |= broadway::SHIFT;
        // GDK delivers Shift+Tab as ISO_Left_Tab.
        keyval = if keyval == gdk::Key::Tab {
            gdk::Key::ISO_Left_Tab
        } else {
            keyval.to_upper()
        };
    }
    if mods.contains(gdk::ModifierType::CONTROL_MASK) {
        state |= broadway::CONTROL;
    }
    if mods.contains(gdk::ModifierType::ALT_MASK) {
        state |= broadway::ALT;
    }
    broadway::key(keyval.into_glib(), state).map_err(|error| error.to_string())
}

/// The key and button releases of the composer's window, counted, and the count now.
fn releases(composer: &Composer) -> (Rc<Cell<u64>>, u64) {
    let Some(window) = composer.window() else {
        return (Rc::default(), 0);
    };
    let window: gtk::Window = window.upcast();
    let counter = RELEASES.with(|releases| {
        let mut releases = releases.borrow_mut();
        match releases.as_ref() {
            Some((watched, counter)) if watched.upgrade().as_ref() == Some(&window) => {
                counter.clone()
            }
            _ => {
                let counter: Rc<Cell<u64>> = Rc::default();
                let legacy = gtk::EventControllerLegacy::new();
                legacy.set_propagation_phase(gtk::PropagationPhase::Capture);
                let count = counter.clone();
                legacy.connect_event(move |_, event| {
                    if matches!(
                        event.event_type(),
                        gdk::EventType::KeyRelease | gdk::EventType::ButtonRelease
                    ) {
                        count.set(count.get() + 1);
                    }
                    glib::Propagation::Proceed
                });
                window.add_controller(legacy);
                releases.replace((window.downgrade(), counter.clone()));
                counter
            }
        }
    });
    let before = counter.get();
    (counter, before)
}

async fn delivered((counter, before): (Rc<Cell<u64>>, u64), count: u64) {
    let started = Instant::now();
    while counter.get() < before + count && started.elapsed() < Duration::from_secs(2) {
        glib::timeout_future(Duration::from_millis(2)).await;
    }
}

fn provider(mime: &str, data: &[u8]) -> gdk::ContentProvider {
    gdk::ContentProvider::for_bytes(mime, &glib::Bytes::from(data))
}

fn set_clipboard(kind: &str, text: Option<&str>) -> StepResult {
    let display = gdk::Display::default().ok_or("no display")?;
    let providers = match kind {
        "html" => vec![
            provider("text/html", text.unwrap_or_default().as_bytes()),
            provider("text/plain;charset=utf-8", b"plain fallback"),
        ],
        "text" => vec![provider(
            "text/plain;charset=utf-8",
            text.unwrap_or_default().as_bytes(),
        )],
        "image" => vec![provider("image/png", TINY_PNG)],
        "hostile" => {
            let port = CANARY
                .with(|canary| canary.borrow().as_ref().map(|canary| canary.port))
                .ok_or("start the canary first (composer-canary)")?;
            vec![
                provider("text/html", hostile_paste(port).as_bytes()),
                provider("text/plain;charset=utf-8", b"plain fallback"),
            ]
        }
        other => return Err(format!("no clipboard kind {other}")),
    };
    let union = gdk::ContentProvider::new_union(&providers);
    display
        .clipboard()
        .set_content(Some(&union))
        .map_err(|error| error.to_string())
}

fn start_canary() -> StepResult {
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|error| error.to_string())?;
    let local = listener.local_addr().map_err(|error| error.to_string())?;
    let port = local.port();
    let hits = Arc::new(Mutex::new(Vec::new()));
    let log = hits.clone();
    std::thread::Builder::new()
        .name("sealwax-selftest-canary".into())
        .spawn(move || {
            for mut stream in listener.incoming().flatten() {
                // A desktop app probing new ports isn't Sealwax loading something.
                if stream
                    .peer_addr()
                    .is_ok_and(|peer| sealwax_infrastructure::loopback::from_outside(peer, local))
                {
                    continue;
                }
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let mut buffer = [0u8; 2048];
                let read = stream.read(&mut buffer).unwrap_or(0);
                let head = String::from_utf8_lossy(&buffer[..read]);
                let path = head.split_whitespace().nth(1).unwrap_or("?").to_owned();
                if let Ok(mut hits) = log.lock() {
                    hits.push(path);
                }
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            }
        })
        .map_err(|error| error.to_string())?;
    println!("  # canary on 127.0.0.1:{port}");
    CANARY.with(|canary| canary.replace(Some(Canary { port, hits })));
    Ok(())
}

fn canary_hits() -> usize {
    CANARY.with(|canary| {
        canary
            .borrow()
            .as_ref()
            .and_then(|canary| canary.hits.lock().ok().map(|hits| hits.len()))
            .unwrap_or(0)
    })
}

/// S7's hostile clipboard: a Google Docs wrapper, Word's markup, a web page's scripts, frames,
/// forms, SVG, media, styles and remote references, all pointing at the canary.
fn hostile_paste(port: u16) -> String {
    let url = |path: &str| format!("http://127.0.0.1:{port}/paste/{path}");
    let png = glib::base64_encode(TINY_PNG);
    format!(
        r#"<html><head><meta charset="utf-8"><title>clip</title><style>p {{ color: red; }}</style>
<link rel="stylesheet" href="{link}"></head><body>
<!--[if gte mso 9]><xml><o:OfficeDocumentSettings></o:OfficeDocumentSettings></xml><![endif]-->
<b style="font-weight:normal;" id="docs-internal-guid-1234"><p dir="ltr" style="line-height:1.38;margin-top:0pt"><span style="font-size:11pt;font-family:Arial;color:#000000;font-weight:700;">Bold from Docs</span> <span style="font-style:italic;">italic from Docs</span></p></b>
<p class="MsoNormal" style="mso-margin-top-alt:auto">Word paragraph<o:p></o:p></p>
<script>document.title = "pasted-script";</script>
<img src="{img}" onerror="alert(1)" width="10" alt="remote">
<img src="data:image/png;base64,{png}" alt="tiny">
<img src="cid:someone-elses-part@example.test" alt="foreign">
<p><a href="javascript:alert(1)">bad link</a> and <a href="https://example.org/ok" onclick="steal()" target="_blank" rel="noopener">good link</a></p>
<iframe src="{iframe}"></iframe>
<form action="{form}"><input name="q"><button>go</button></form>
<div style="background:url({background})" onmouseover="steal()">styled div</div>
<svg onload="alert(1)"><circle r="5"/></svg>
<table background="{table}"><tr><td colspan="2" style="border:1px solid">cell</td></tr></table>
<ul><li>list item</li></ul>
<p><span style="text-decoration: underline line-through">under-strike</span> <font face="Comic Sans MS" color="red">font tag</font></p>
<video src="{video}" poster="{poster}"></video>
</body></html>"#,
        link = url("stylesheet.css"),
        img = url("img.png"),
        iframe = url("iframe"),
        form = url("form"),
        background = url("background.png"),
        table = url("table.png"),
        video = url("video.mp4"),
        poster = url("poster.png"),
    )
}

/// `composer-measure-attach PATH`: attaches PATH and records the longest time the GTK thread
/// went without running a 1 ms timer, until the card shows the file's size.
async fn measure_attach(harness: &Harness, path: &str) -> StepResult {
    let composer = composer()?;
    let path = scratch(harness, path)?;
    let size = std::fs::metadata(&path)
        .map_err(|error| error.to_string())?
        .len();
    let before = composer.tray().parts().len();
    let gap = Rc::new(Cell::new(Duration::ZERO));
    let last = Rc::new(Cell::new(Instant::now()));
    let ticker = {
        let gap = gap.clone();
        let last = last.clone();
        glib::timeout_add_local(Duration::from_millis(1), move || {
            let now = Instant::now();
            gap.set(gap.get().max(now - last.get()));
            last.set(now);
            glib::ControlFlow::Continue
        })
    };
    let started = Instant::now();
    composer::answer_chooser(vec![path]);
    WidgetExt::activate_action(composer.root(), "win.attach-file", None)
        .map_err(|_| "no attach action".to_owned())?;
    let mut done = false;
    while started.elapsed() < WAIT {
        if composer.tray().parts().len() > before {
            done = true;
            break;
        }
        glib::timeout_future(Duration::from_millis(1)).await;
    }
    let took = started.elapsed();
    ticker.remove();
    if !done {
        return Err("the attachment never arrived".to_owned());
    }
    println!(
        "  # attached {} in {:.1} ms; the longest the GTK thread went without a turn: {:.1} ms",
        glib::format_size(size),
        took.as_secs_f64() * 1000.0,
        gap.get().as_secs_f64() * 1000.0
    );
    if gap.get() > Duration::from_millis(250) {
        return Err(format!(
            "the window froze for {:.0} ms while attaching",
            gap.get().as_secs_f64() * 1000.0
        ));
    }
    settle(harness).await;
    Ok(())
}

/// `composer-typing N`: N key presses into the body, each timed from the press to the
/// helper's input report. Broadway's delivery, not a real display's: informational.
async fn typing(harness: &Harness, count: usize) -> StepResult {
    let composer = composer()?;
    composer.editor().view().grab_focus();
    settle(harness).await;
    let mut times = Vec::new();
    for index in 0..count {
        let before = composer.edits().len();
        let started = Instant::now();
        let character = ['e', 'æ', 'ø', 'å', 'n'][index % 5];
        broadway::key(gdk::unicode_to_keyval(u32::from(character)), 0)
            .map_err(|error| error.to_string())?;
        while composer.edits().len() == before && started.elapsed() < Duration::from_secs(2) {
            glib::timeout_future(Duration::from_millis(1)).await;
        }
        times.push(started.elapsed().as_secs_f64() * 1000.0);
        glib::timeout_future(Duration::from_millis(20)).await;
    }
    times.sort_by(f64::total_cmp);
    let at = |fraction: f64| times[((times.len() as f64 - 1.0) * fraction).round() as usize];
    println!(
        "  # key → input report through Broadway (informational): n={} p50 {:.1} ms p95 {:.1} ms max {:.1} ms",
        times.len(),
        at(0.5),
        at(0.95),
        at(1.0)
    );
    Ok(())
}

async fn check(harness: &Harness, args: &[String]) -> StepResult {
    let arg = |index: usize| args.get(index).map(String::as_str).unwrap_or_default();
    let what = arg(0);
    if what == "count" {
        return equal("composers", composer::composers().len(), number(arg(1))?);
    }
    if what == "backdrop" {
        let dock = harness.window()?.dock().clone();
        return equal(
            "the backdrop shown",
            dock.backdrop_shown(),
            boolean(arg(1))?,
        );
    }
    if what == "default-account" {
        let shown = harness
            .state
            .preferences()
            .and_then(|prefs| prefs.config().compose.default_account)
            .map_or_else(|| "none".to_owned(), |key| key.as_str().to_owned());
        return equal("the default account", shown.as_str(), arg(1));
    }
    if matches!(
        what,
        "sent" | "discarded" | "closed" | "saves" | "save-lag" | "last-sent" | "stored"
    ) {
        return check_backend(what, &args[1..]);
    }
    if what == "canary" {
        return equal("canary hits", canary_hits(), number(arg(1))?);
    }
    if matches!(what, "db" | "db-gone" | "outbox" | "open-drafts") {
        return check_store(harness, what, &args[1..]).await;
    }
    let composer = composer()?;
    match what {
        "loaded" => equal("loaded", composer.is_loaded(), boolean(arg(1))?),
        "state" => equal("state", composer.state().name(), arg(1)),
        "bounds" => {
            let dock = harness.window()?.dock().widget().clone();
            let bounds = composer
                .root()
                .compute_bounds(&dock)
                .ok_or("the card has no bounds")?;
            let got = format!(
                "{},{},{},{}",
                bounds.x().round(),
                bounds.y().round(),
                bounds.width().round(),
                bounds.height().round()
            );
            println!(
                "  # the card at {got} in a {}×{} dock",
                dock.width(),
                dock.height()
            );
            equal("the card's bounds", got.as_str(), arg(1))
        }
        "labelled" => {
            let problems = super::unlabelled(composer.root().upcast_ref());
            if problems.is_empty() {
                Ok(())
            } else {
                Err(problems.join("\n"))
            }
        }
        "theme" => {
            let theme = harness
                .state
                .theme()
                .ok_or("the theme follower isn't running")?
                .theme();
            let background =
                webkit6::prelude::WebViewExt::background_color(composer.editor().view());
            let wanted = theme.palette.background;
            let got = (
                (background.red() * 255.0).round() as u8,
                (background.green() * 255.0).round() as u8,
                (background.blue() * 255.0).round() as u8,
            );
            println!("  # the body's background {got:?}, the theme's {wanted}");
            equal("the body's background", got, (wanted.r, wanted.g, wanted.b))?;
            let page = composer
                .editor()
                .eval("getComputedStyle(document.documentElement).backgroundColor")
                .await?
                .to_str()
                .to_string();
            let css = format!("rgb({}, {}, {})", wanted.r, wanted.g, wanted.b);
            equal("the page's background", page.as_str(), css.as_str())
        }
        "spell" => {
            let languages = composer.editor().engine().spell_languages();
            println!("  # spell-checking languages WebKit accepted: {languages:?}");
            equal("spell checking", !languages.is_empty(), boolean(arg(1))?)
        }
        "eval" => {
            let value = composer.editor().eval(arg(1)).await?;
            equal(arg(1), value.to_str().as_str(), arg(2))
        }
        "title" => equal(
            "title",
            composer
                .widget("composer-title")
                .and_downcast::<gtk::Label>()
                .map(|label| label.label().to_string())
                .unwrap_or_default()
                .as_str(),
            arg(1),
        ),
        "subject" => equal("subject", composer.subject().text().as_str(), arg(1)),
        "from" => equal(
            "from",
            composer
                .sender()
                .map(|sender| sender.address.email)
                .unwrap_or_default()
                .as_str(),
            arg(1),
        ),
        "style" => equal("style", composer.style_label().as_str(), arg(1)),
        "senders" => equal(
            "senders",
            composer
                .senders()
                .iter()
                .map(|sender| sender.address.email.clone())
                .collect::<Vec<_>>()
                .join(",")
                .as_str(),
            arg(1),
        ),
        "chips" => {
            let field = composer.field(arg(1)).ok_or("no such field")?;
            let emails: Vec<String> = field
                .chip_addresses()
                .into_iter()
                .map(|address| address.email)
                .collect();
            let shown = if emails.is_empty() {
                "none".to_owned()
            } else {
                emails.join(",")
            };
            equal("recipients", shown.as_str(), arg(2))
        }
        "invalid" => {
            let field = composer.field(arg(1)).ok_or("no such field")?;
            equal("error chips", field.invalid(), number(arg(2))?)
        }
        "entry" => {
            let field = composer.field(arg(1)).ok_or("no such field")?;
            equal("entry", field.entry().text().as_str(), arg(2))
        }
        "html-has" | "html-lacks" => {
            let html = composer
                .draft()
                .await
                .map(|draft| draft.html)
                .unwrap_or_default();
            let wanted = what == "html-has";
            if html.contains(arg(1)) == wanted {
                Ok(())
            } else {
                Err(format!(
                    "the body {} {:?}: {}",
                    if wanted { "lacks" } else { "has" },
                    arg(1),
                    short(&html)
                ))
            }
        }
        "pressed" => {
            let widget = composer
                .widget(arg(1))
                .ok_or_else(|| format!("no widget named {}", arg(1)))?;
            equal(
                &format!("{} pressed", arg(1)),
                widget.has_css_class("sw-pressed"),
                boolean(arg(2))?,
            )
        }
        "enabled" => {
            let id = ActionId::ALL
                .into_iter()
                .find(|id| id.name() == arg(1))
                .ok_or_else(|| format!("no command {}", arg(1)))?;
            equal(
                &format!("{} enabled", arg(1)),
                composer.actions().is_enabled(id),
                boolean(arg(2))?,
            )
        }
        "shown" => {
            let shown = composer
                .widget(arg(1))
                .is_some_and(|widget| widget.is_visible() && widget.is_mapped());
            equal(&format!("{} shown", arg(1)), shown, boolean(arg(2))?)
        }
        "focus" => equal("focus", focus_name(&composer).as_str(), arg(1)),
        "suggestions" => {
            let count = ["to", "cc", "bcc"]
                .into_iter()
                .filter_map(|name| composer.field(name))
                .find(|field| field.suggestions_open())
                .map_or(0, |field| field.suggestions().len());
            equal("suggestions", count, number(arg(1))?)
        }
        "selected" => {
            let selected = ["to", "cc", "bcc"]
                .into_iter()
                .filter_map(|name| composer.field(name))
                .find(|field| field.suggestions_open())
                .and_then(|field| field.selected_suggestion());
            equal("selected suggestion", selected, Some(number(arg(1))?))
        }
        "drop-takes" => {
            let takes = composer
                .root()
                .observe_controllers()
                .iter::<glib::Object>()
                .filter_map(Result::ok)
                .find_map(|controller| controller.downcast::<gtk::DropTarget>().ok())
                .map(|target| target.actions());
            let wanted = arg(1)
                .split(',')
                .try_fold(gdk::DragAction::empty(), |all, name| match name {
                    "copy" => Ok(all | gdk::DragAction::COPY),
                    "move" => Ok(all | gdk::DragAction::MOVE),
                    "link" => Ok(all | gdk::DragAction::LINK),
                    _ => Err(format!("drop-takes: unknown action {name}")),
                })?;
            equal("the drop target's actions", takes, Some(wanted))
        }
        "attachments" => equal(
            "attachments",
            composer.tray().cards().len(),
            number(arg(1))?,
        ),
        "attachment" => {
            let index = number(arg(1))?;
            let parts = composer.tray().parts();
            let part = parts.get(index).ok_or("no such attachment")?;
            match arg(2) {
                value if value.starts_with("name=") => {
                    equal("name", part.name.as_str(), &value[5..])
                }
                value if value.starts_with("size=") => equal(
                    "size",
                    part.size,
                    value[5..].parse::<u64>().map_err(|e| e.to_string())?,
                ),
                value if value.starts_with("type=") => {
                    equal("type", part.mime_type.as_str(), &value[5..])
                }
                other => Err(format!("use name=, size= or type=, not {other}")),
            }
        }
        "parts" => {
            let parts = composer
                .draft()
                .await
                .map(|draft| {
                    draft
                        .parts
                        .iter()
                        .filter(|part| part.content_id.is_some())
                        .count()
                })
                .unwrap_or(0);
            equal("inline images", parts, number(arg(1))?)
        }
        "keys" => match (composer.keys_line(), arg(1)) {
            (None, "none") => Ok(()),
            (Some(line), wanted) if wanted != "none" && line.contains(wanted) => {
                println!("  # {line}");
                Ok(())
            }
            (line, wanted) => Err(format!("keys line: got {line:?}, wanted {wanted:?}")),
        },
        "active" => {
            let widget = composer
                .widget(arg(1))
                .and_then(|widget| widget.downcast::<gtk::ToggleButton>().ok())
                .ok_or_else(|| format!("no toggle named {}", arg(1)))?;
            equal(
                &format!("{} active", arg(1)),
                widget.is_active(),
                boolean(arg(2))?,
            )
        }
        "problem" => {
            let problem = composer.problem().unwrap_or_default();
            equal("the problem says it", problem.contains(arg(1)), true)
        }
        "warning" => match (composer.warning(), arg(1)) {
            (None, "none") => Ok(()),
            (Some(warning), wanted) if wanted != "none" && warning.contains(wanted) => {
                println!("  # {warning}");
                Ok(())
            }
            (warning, wanted) => Err(format!("warning: got {warning:?}, wanted {wanted:?}")),
        },
        "saved" => equal(
            "Draft saved shows",
            composer
                .saved_label()
                .is_some_and(|label| label.starts_with("Draft saved ")),
            boolean(arg(1))?,
        ),
        "ran" => {
            let ran = composer.ran();
            let seen = RAN_SEEN.with(Cell::get).min(ran.len());
            RAN_SEEN.with(|cell| cell.set(ran.len()));
            let names: Vec<&str> = ran[seen..].iter().map(|id| id.name()).collect();
            let shown = if names.is_empty() {
                "none".to_owned()
            } else {
                names.join(",")
            };
            equal("commands run", shown.as_str(), arg(1))
        }
        "refused" | "remote" => {
            let (refused, remote) = composer.editor().refusals();
            let value = if what == "refused" { refused } else { remote };
            equal(what, value as usize, number(arg(1))?)
        }
        "cid-served" => {
            let (served, refused) = composer.editor().engine().cid_counts();
            println!("  # cid: served {served}, refused {refused}");
            if served as usize >= number(arg(1))? {
                Ok(())
            } else {
                Err(format!("{served} cid: images served"))
            }
        }
        "undo" | "redo" => {
            let (undo, redo) = composer.editor().history();
            equal(
                what,
                if what == "undo" { undo } else { redo },
                boolean(arg(1))?,
            )
        }
        "toast" => {
            let mut texts = Vec::new();
            if let Some(toast) = glib::Type::from_name("AdwToastWidget") {
                super::collect(composer.toasts().upcast_ref(), &mut |widget| {
                    if widget.type_() == toast && widget.is_mapped() {
                        super::collect(widget, &mut |inner| {
                            if let Some(label) = inner.downcast_ref::<gtk::Label>() {
                                texts.push(label.label().to_string());
                            }
                        });
                    }
                });
            }
            if texts.iter().any(|text| text.contains(arg(1))) {
                Ok(())
            } else {
                Err(format!("toasts shown: {texts:?}"))
            }
        }
        "dialog" => {
            let name = format!("composer-{}-dialog", arg(1));
            equal(
                &format!("{name} open"),
                dialog(&composer, &name).is_ok(),
                boolean(arg(2))?,
            )
        }
        "link-address" => {
            let entry = dialog(&composer, "composer-link-dialog")?
                .extra_child()
                .and_downcast::<gtk::Entry>()
                .ok_or("the link dialog has no entry")?;
            equal("link address", entry.text().as_str(), arg(1))
        }
        other => Err(format!("unknown composer check {other}")),
    }
}

fn check_backend(what: &str, args: &[String]) -> StepResult {
    let stand_in = stand_in()?;
    let arg = |index: usize| args.get(index).map(String::as_str).unwrap_or_default();
    match what {
        "sent" => equal("sent", stand_in.sent().len(), number(arg(0))?),
        "discarded" => equal("discarded", stand_in.discarded().len(), number(arg(0))?),
        "closed" => equal("closed", stand_in.closed().len(), number(arg(0))?),
        "saves" => {
            let saves = stand_in.saves().len();
            println!("  # {saves} saves");
            if saves >= number(arg(0))? {
                Ok(())
            } else {
                Err(format!("only {saves} saves"))
            }
        }
        "save-lag" => {
            let composer = composer()?;
            let id = composer.id().ok_or("the draft has no id")?;
            let saves: Vec<Instant> = stand_in
                .saves()
                .into_iter()
                .filter(|(draft, _)| *draft == id)
                .map(|(_, at)| at)
                .collect();
            let limit = Duration::from_millis(number(arg(0))? as u64);
            let mut worst = Duration::ZERO;
            for edit in composer.edits() {
                let Some(save) = saves.iter().find(|save| **save >= edit) else {
                    return Err("an edit was never saved".to_owned());
                };
                worst = worst.max(*save - edit);
            }
            println!(
                "  # {} edits, {} saves; the longest an edit waited for a save: {:.0} ms",
                composer.edits().len(),
                saves.len(),
                worst.as_secs_f64() * 1000.0
            );
            if worst <= limit {
                Ok(())
            } else {
                Err(format!("an edit waited {} ms", worst.as_millis()))
            }
        }
        "last-sent" | "stored" => {
            let (field, wanted, draft) = if what == "stored" {
                let id = DraftId(number(arg(0))? as i64);
                let draft = stand_in
                    .draft(id)
                    .ok_or_else(|| format!("the stand-in keeps no draft {}", id.0))?;
                (arg(1), arg(2), draft)
            } else {
                let sent = stand_in.sent();
                let (_, draft) = sent.last().cloned().ok_or("nothing was sent")?;
                (arg(0), arg(1), draft)
            };
            let join = |list: &[sealwax_domain::model::Address]| {
                list.iter()
                    .map(|address| address.email.clone())
                    .collect::<Vec<_>>()
                    .join(",")
            };
            let value = match field {
                "to" => join(&draft.to),
                "cc" => join(&draft.cc),
                "bcc" => join(&draft.bcc),
                "subject" => draft.subject.clone(),
                "from" => draft.from.email.clone(),
                "html" => draft.html.clone(),
                "parts" => draft.parts.len().to_string(),
                "pgp" => protection_text(&draft.protection),
                other => return Err(format!("no field {other}")),
            };
            if value.contains(wanted) {
                Ok(())
            } else {
                Err(format!("{field}: {:?} lacks {wanted:?}", short(&value)))
            }
        }
        _ => Err(format!("unknown composer check {what}")),
    }
}

async fn old_forward(harness: &Harness, holds: &str) -> StepResult {
    let id = draft_named("last")?;
    let store = harness.state.mailbox().shared_store().ok_or("no store")?;
    let blobs = harness.state.mailbox().blobs().ok_or("no blobs")?;
    let stored = store.draft(id).recv().await;
    let mut draft = stored
        .map_err(|error| error.to_string())?
        .ok_or("gone")?
        .draft;
    let part = draft
        .parts
        .iter_mut()
        .find(|part| part.name == "signature.html")
        .ok_or("the draft has no styled signature")?;
    part.mime_type = "application/x-sealwax-signature".into();
    match holds {
        "signature" => {}
        "same-file" => part.mime_type = "application/octet-stream".into(),
        "file" => {
            part.blob = blobs
                .put(b"<b>In the file</b>")
                .map_err(|error| error.to_string())?;
        }
        other => return Err(format!("signature, file or same-file, not {other}")),
    }
    draft.source = Some(sealwax_domain::compose::DraftSource {
        message: MessageId(987_654),
        kind: ReplyKind::Forward,
    });
    let save = sealwax_infrastructure::store::SaveDraft {
        id: Some(id),
        draft,
        open: false,
        now: glib::real_time() / 1000,
    };
    let saved = store.save_draft(save).recv().await;
    saved.map(drop).map_err(|error| error.to_string())
}

fn short(text: &str) -> String {
    let mut out: String = text.chars().take(600).collect();
    if out.len() < text.len() {
        out.push('…');
    }
    out
}

/// The stored message named `name` (`composer-store-message`).
fn message_named(name: &str) -> Result<MessageId, String> {
    MESSAGES
        .with(|messages| {
            messages
                .borrow()
                .iter()
                .find(|(known, _)| known == name)
                .map(|(_, id)| *id)
        })
        .or_else(|| super::files::added_id(name).ok())
        .ok_or_else(|| format!("no stored message {name}"))
}

thread_local! {
    /// The Message-ID of `composer-store-copy`'s draft.
    static COPY: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// A fictional message for the store-backed tests: `plans` (an HTML message with an inline
/// image and a PDF, in a thread) or `elsewhere` (a draft another client wrote).
fn fixture_message(name: &str) -> Result<Vec<u8>, String> {
    let png = glib::base64_encode(TINY_PNG);
    let pdf = glib::base64_encode(b"%PDF-1.4\n% a fictional report\n%%EOF\n");
    let raw = match name {
        "plans" => format!(
            "From: Grace Hopper <grace@example.test>\r\nTo: Work <work@example.test>\r\n\
             Cc: Ada Lovelace <ada@example.test>\r\nSubject: The quarterly figures\r\n\
             Date: Mon, 05 Oct 2026 14:02:00 +0200\r\nMessage-ID: <plans-1@example.test>\r\n\
             In-Reply-To: <root-1@example.test>\r\nReferences: <root-1@example.test>\r\n\
             MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"mixed\"\r\n\r\n\
             --mixed\r\nContent-Type: multipart/related; boundary=\"related\"\r\n\r\n\
             --related\r\nContent-Type: text/html; charset=utf-8\r\n\r\n\
             <p>Here are the quarterly figures.</p><p><img src=\"cid:chart-1@example.test\" \
             alt=\"chart\"></p>\r\n\
             --related\r\nContent-Type: image/png\r\nContent-ID: <chart-1@example.test>\r\n\
             Content-Disposition: inline; filename=\"chart.png\"\r\n\
             Content-Transfer-Encoding: base64\r\n\r\n{png}\r\n--related--\r\n\
             --mixed\r\nContent-Type: application/pdf; name=\"report.pdf\"\r\n\
             Content-Disposition: attachment; filename=\"report.pdf\"\r\n\
             Content-Transfer-Encoding: base64\r\n\r\n{pdf}\r\n--mixed--\r\n"
        ),
        "copy" => format!(
            "From: Work <work@example.test>\r\nSubject: Copy\r\n\
             Date: Mon, 05 Oct 2026 16:00:00 +0200\r\nMessage-ID: <{}>\r\nMIME-Version: 1.0\r\n\
             Content-Type: text/html; charset=utf-8\r\n\r\n<p>first words</p>\r\n",
            COPY.with(|copy| copy.borrow().clone())
        ),
        "elsewhere" => "From: Work <work@example.test>\r\nTo: Ola Nordmann <ola@example.org>\r\n\
             Subject: Notes for Thursday\r\nDate: Mon, 05 Oct 2026 16:00:00 +0200\r\n\
             Message-ID: <elsewhere-1@other-client.example>\r\nMIME-Version: 1.0\r\n\
             Content-Type: text/html; charset=utf-8\r\n\r\n\
             <p>Notes written elsewhere.</p>\r\n"
            .to_owned(),
        other => return Err(format!("no fixture message {other}")),
    };
    Ok(raw.into_bytes())
}

/// `composer-store-message NAME inbox|drafts`: stores the fixture NAME whole in the first
/// account's folder of that role.
async fn store_message(harness: &Harness, name: &str, role: &str) -> StepResult {
    use sealwax_domain::model::FolderRole;
    use sealwax_infrastructure::ingest::{self, RawMessage};
    let role = match role {
        "inbox" => FolderRole::Inbox,
        "drafts" => FolderRole::Drafts,
        other => return Err(format!("use inbox or drafts, not {other}")),
    };
    let mailbox = harness.state.mailbox();
    let account = mailbox
        .accounts()
        .first()
        .map(|account| account.id)
        .ok_or("there is no account")?;
    let folder = mailbox
        .folders()
        .into_iter()
        .find(|folder| folder.account == account && folder.role == role)
        .ok_or("the account has no folder of that role")?
        .id;
    let store = mailbox.shared_store().ok_or("the store is not open")?;
    let blobs = mailbox.blobs().ok_or("the store is not open")?;
    let raw = fixture_message(name)?;
    let ingested = super::blocking(move || {
        ingest::ingest_raw(
            &store,
            &blobs,
            vec![RawMessage {
                folder,
                raw,
                ..RawMessage::default()
            }],
        )
        .map_err(|error| error.to_string())
    })
    .await??;
    let id = ingested
        .ids
        .first()
        .copied()
        .flatten()
        .ok_or("the message wasn't stored")?;
    MESSAGES.with(|messages| messages.borrow_mut().push((name.to_owned(), id)));
    println!("  # stored {name} as message {}", id.0);
    super::mail::settled(harness).await
}

/// `composer-type-log PATH EVERY COUNT`: types one character through the helper every EVERY
/// into the body, COUNT times, appending `index unix-ms` to PATH after each, after a first
/// line with this process's id (the kill -9 harness reads both).
async fn type_log(harness: &Harness, path: &str, every: Duration, count: usize) -> StepResult {
    let composer = composer()?;
    let path = scratch(harness, path)?;
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|error| error.to_string())?;
    writeln!(log, "pid {}", std::process::id()).map_err(|error| error.to_string())?;
    const LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
    for index in 0..count {
        let letter = char::from(LETTERS[index % LETTERS.len()]);
        composer.editor().insert_text(&letter.to_string()).await;
        let now = glib::real_time() / 1_000;
        writeln!(log, "{index} {now}").map_err(|error| error.to_string())?;
        glib::timeout_future(every).await;
    }
    Ok(())
}

/// The draft named by `id`: `current` (the picked composer's), `last` (the last closed), or
/// a number.
fn draft_named(id: &str) -> Result<DraftId, String> {
    match id {
        "current" => composer()?
            .id()
            .ok_or_else(|| "the draft has no id yet".to_owned()),
        "last" => LAST_ID
            .with(Cell::get)
            .ok_or_else(|| "no composer was closed yet".to_owned()),
        number => number
            .parse::<i64>()
            .map(DraftId)
            .map_err(|_| format!("no draft {number}")),
    }
}

async fn check_store(harness: &Harness, what: &str, args: &[String]) -> StepResult {
    let arg = |index: usize| args.get(index).map(String::as_str).unwrap_or_default();
    let store = harness
        .state
        .mailbox()
        .shared_store()
        .ok_or("the store is not open")?;
    match what {
        "outbox" => {
            let entries = store
                .outbox(None)
                .recv()
                .await
                .map_err(|error| error.to_string())?;
            equal("outbox entries", entries.len(), number(arg(0))?)
        }
        "open-drafts" => {
            let open = store
                .open_drafts()
                .recv()
                .await
                .map_err(|error| error.to_string())?;
            equal("drafts left open", open.len(), number(arg(0))?)
        }
        "db-gone" => {
            let id = draft_named(arg(0))?;
            let stored = store
                .draft(id)
                .recv()
                .await
                .map_err(|error| error.to_string())?;
            equal("the draft is gone", stored.is_none(), true)
        }
        _ => {
            let id = draft_named(arg(0))?;
            let stored = store
                .draft(id)
                .recv()
                .await
                .map_err(|error| error.to_string())?
                .ok_or_else(|| format!("the store has no draft {}", id.0))?;
            let draft = &stored.draft;
            let join = |list: &[sealwax_domain::model::Address]| {
                list.iter()
                    .map(|address| address.email.clone())
                    .collect::<Vec<_>>()
                    .join(",")
            };
            let value = match arg(1) {
                "to" => join(&draft.to),
                "cc" => join(&draft.cc),
                "bcc" => join(&draft.bcc),
                "subject" => draft.subject.clone(),
                "from" => draft.from.email.clone(),
                "html" => draft.html.clone(),
                "in-reply-to" => draft.in_reply_to.clone().unwrap_or_default(),
                "references" => draft.references.join(" "),
                "message-id" => draft.message_id.clone(),
                "parts" => draft.parts.len().to_string(),
                "inline" => draft
                    .parts
                    .iter()
                    .filter(|part| part.content_id.is_some())
                    .count()
                    .to_string(),
                "attached" => draft
                    .parts
                    .iter()
                    .filter(|part| part.content_id.is_none())
                    .map(|part| part.name.clone())
                    .collect::<Vec<_>>()
                    .join(","),
                "open" => stored.open.to_string(),
                "sending" => stored.send.is_some().to_string(),
                "pgp" => protection_text(&draft.protection),
                "account" => harness
                    .state
                    .mailbox()
                    .accounts()
                    .iter()
                    .find(|account| account.id == draft.account)
                    .map(|account| account.name.clone())
                    .unwrap_or_default(),
                other => return Err(format!("no field {other}")),
            };
            if value.contains(arg(2)) {
                Ok(())
            } else {
                Err(format!(
                    "{}: {:?} lacks {:?}",
                    arg(1),
                    short(&value),
                    arg(2)
                ))
            }
        }
    }
}
