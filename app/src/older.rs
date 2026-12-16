//! Load Older Mail… (issue #59, ADR-035): older mail of a folder, or of every folder of an
//! account that syncs, back to a day or the whole folder, fetched by the engine in the
//! background. From the palette (on the folder shown), a folder row's menu (that folder) and an
//! account heading's menu (the account). A dialog asks how far back, then sends
//! `Command::LoadOlderTo`; the account's heading shows how far it has come in place of its
//! status word, and Stop Loading Older Mail (the same menus, and the palette) ends it. A toast
//! says when an account's loads end. POP3 accounts hold all their mail already: nothing to load.

use crate::application::AppState;
use crate::engine_link::Subscription;
use crate::triage::folder_title;
use crate::window::Window;
use gtk4 as gtk;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_domain::model::{AccountId, FolderId};
use sealwax_engine::api::{Command, Event, OlderScope, OlderState, OlderTo};
use sealwax_infrastructure::store::ViewScope;
use sealwax_ui_model::actions::ActionId;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The commands this module runs.
pub(crate) const COMMANDS: [ActionId; 2] =
    [ActionId::LoadOlderMail, ActionId::StopLoadingOlderMail];

/// The day the dialog proposes: a year back.
const PROPOSED_DAYS: i64 = 365;

/// A folder's load as the engine last reported it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Load {
    account: AccountId,
    stored: u32,
    total: u32,
}

/// What an account's loads came to once they all ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Ended {
    stored: u32,
    stopped: bool,
}

/// The loads that run, by folder, and what the ended ones of accounts still loading stored.
#[derive(Debug, Default)]
struct Loads {
    running: HashMap<FolderId, Load>,
    ended: HashMap<AccountId, Ended>,
}

impl Loads {
    /// Takes in an `OlderProgress`. Returns the account's total once its last load ended.
    fn report(
        &mut self,
        account: AccountId,
        folder: FolderId,
        stored: u32,
        total: u32,
        state: OlderState,
    ) -> Option<Ended> {
        match state {
            OlderState::Running => {
                self.running.insert(
                    folder,
                    Load {
                        account,
                        stored,
                        total,
                    },
                );
                None
            }
            OlderState::Done | OlderState::Stopped => {
                self.running.remove(&folder);
                let ended = self.ended.entry(account).or_default();
                ended.stored = ended.stored.saturating_add(stored);
                ended.stopped |= state == OlderState::Stopped;
                if self.loading(account) {
                    None
                } else {
                    self.ended.remove(&account)
                }
            }
        }
    }

    fn loading(&self, account: AccountId) -> bool {
        self.running.values().any(|load| load.account == account)
    }

    /// How far the account's loads have come, in per cent: below 100 while one runs, `None`
    /// when none does. Folders that ended count as done.
    fn percent(&self, account: AccountId) -> Option<u8> {
        if !self.loading(account) {
            return None;
        }
        let done = self.ended.get(&account).map_or(0, |ended| ended.stored);
        let (stored, total) = self
            .running
            .values()
            .filter(|load| load.account == account)
            .fold(
                (u64::from(done), u64::from(done)),
                |(stored, total), load| {
                    let stored = stored + u64::from(load.stored);
                    (stored, total + u64::from(load.total.max(load.stored)))
                },
            );
        let percent = (stored * 100).checked_div(total).unwrap_or(0);
        Some(percent.min(99) as u8)
    }
}

thread_local! {
    static LOADS: RefCell<Loads> = RefCell::default();
    /// The engine's progress, followed while the application runs.
    static EVENTS: RefCell<Option<Subscription>> = const { RefCell::new(None) };
}

/// What a command acts on, from a sidebar key: a folder's, or an account heading's.
fn scope_of_key(state: &AppState, key: &str) -> Result<OlderScope, String> {
    if let Some(account) = crate::mailbox::account_for_key(key) {
        return Ok(OlderScope::Account(account));
    }
    match state.mailbox().scope_for_key(key) {
        Some(ViewScope::Folder(folder)) => Ok(OlderScope::Folder(folder)),
        _ => Err(tr!("folder-why-not-folder")),
    }
}

fn account_of(state: &AppState, scope: OlderScope) -> Option<AccountId> {
    match scope {
        OlderScope::Account(account) => Some(account),
        OlderScope::Folder(folder) => state.mailbox().folder(folder).map(|found| found.account),
    }
}

fn loading(scope: OlderScope) -> bool {
    LOADS.with(|loads| {
        let loads = loads.borrow();
        match scope {
            OlderScope::Folder(folder) => loads.running.contains_key(&folder),
            OlderScope::Account(account) => loads.loading(account),
        }
    })
}

/// Whether `id` applies to `scope`, or why not.
fn applies_to(state: &AppState, id: ActionId, scope: OlderScope) -> Result<(), String> {
    let account = account_of(state, scope).ok_or_else(|| tr!("folder-why-gone"))?;
    let context =
        crate::folders::context(state, account).ok_or_else(|| tr!("folder-why-no-account"))?;
    if context.local {
        return Err(tr!("older-why-pop3"));
    }
    match id {
        ActionId::LoadOlderMail => Ok(()),
        ActionId::StopLoadingOlderMail if loading(scope) => Ok(()),
        ActionId::StopLoadingOlderMail => Err(tr!("older-why-not-loading")),
        _ => Err(tr!("folder-why-not-folder")),
    }
}

/// Whether `id` applies to what the sidebar key `key` names, or why not.
pub(crate) fn applies(state: &AppState, id: ActionId, key: &str) -> Result<(), String> {
    applies_to(state, id, scope_of_key(state, key)?)
}

/// Runs `id` on what the sidebar key `key` names.
pub(crate) fn run(state: &Rc<AppState>, id: ActionId, key: &str) {
    let Ok(scope) = scope_of_key(state, key) else {
        return;
    };
    if applies_to(state, id, scope).is_err() {
        return;
    }
    match id {
        ActionId::LoadOlderMail => {
            if let Some(window) = state.window() {
                ask(state, &window, scope);
            }
        }
        ActionId::StopLoadingOlderMail => stop(state, scope),
        _ => {}
    }
}

/// Sends `StopLoadingOlder`; the engine's answer ends the load.
fn stop(state: &AppState, scope: OlderScope) {
    if state
        .engine()
        .send(Command::StopLoadingOlder { scope })
        .is_err()
    {
        tracing::warn!("the engine stopped listening");
    }
}

/// The folder or account as the dialog names it.
fn scope_name(state: &AppState, scope: OlderScope) -> String {
    match scope {
        OlderScope::Folder(folder) => state
            .mailbox()
            .folder(folder)
            .as_ref()
            .map(folder_title)
            .unwrap_or_default(),
        OlderScope::Account(account) => account_name(state, account),
    }
}

fn account_name(state: &AppState, account: AccountId) -> String {
    state
        .mailbox()
        .accounts()
        .into_iter()
        .find(|known| known.id == account)
        .map(|known| known.name)
        .unwrap_or_default()
}

/// Midnight, local time, at the start of the day `days` before today.
fn days_ago(days: i64) -> Option<glib::DateTime> {
    let today = glib::DateTime::now_local().ok()?;
    let day = today.add_days(-(days as i32)).ok()?;
    glib::DateTime::from_local(day.year(), day.month(), day.day_of_month(), 0, 0, 0.0).ok()
}

/// The oldest year the dialog offers.
const FIRST_YEAR: i32 = 1970;

/// The day the dialog asks for: a day, a month by its name and a year, each with its name for
/// screen readers (GtkCalendar's arrows have none).
struct DayChoice {
    root: gtk::Box,
    day: gtk::SpinButton,
    month: gtk::DropDown,
    year: gtk::SpinButton,
}

impl DayChoice {
    fn new(proposed: Option<&glib::DateTime>) -> Self {
        let this_year = glib::DateTime::now_local().map_or(FIRST_YEAR, |now| now.year());
        let root = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        root.add_css_class("sw-load-older-day");
        // A caption over each part names it for screen readers too: a drop-down otherwise
        // takes its name from the month it shows.
        let part = |widget: &gtk::Widget, name: &str, text: &str| {
            widget.set_widget_name(name);
            let caption = gtk::Label::new(Some(text));
            caption.set_xalign(0.0);
            caption.add_css_class("caption");
            caption.add_css_class("dim-label");
            caption.set_mnemonic_widget(Some(widget));
            widget.update_property(&[gtk::accessible::Property::Label(text)]);
            let column = gtk::Box::new(gtk::Orientation::Vertical, 2);
            column.append(&caption);
            column.append(widget);
            root.append(&column);
        };
        let day = gtk::SpinButton::with_range(1.0, 31.0, 1.0);
        let months: Vec<String> = (1..=12)
            .map(|month| {
                glib::DateTime::from_local(2001, month, 1, 0, 0, 0.0)
                    .map_or_else(|_| month.to_string(), |first| crate::dates::month(&first))
            })
            .collect();
        let months: Vec<&str> = months.iter().map(String::as_str).collect();
        let month = gtk::DropDown::from_strings(&months);
        let year = gtk::SpinButton::with_range(f64::from(FIRST_YEAR), f64::from(this_year), 1.0);
        if let Some(proposed) = proposed {
            day.set_value(f64::from(proposed.day_of_month()));
            month.set_selected(proposed.month().saturating_sub(1) as u32);
            year.set_value(f64::from(proposed.year()));
        }
        part(day.upcast_ref(), "load-older-day", &tr!("older-dialog-day"));
        part(
            month.upcast_ref(),
            "load-older-month",
            &tr!("older-dialog-month"),
        );
        part(
            year.upcast_ref(),
            "load-older-year",
            &tr!("older-dialog-year"),
        );
        DayChoice {
            root,
            day,
            month,
            year,
        }
    }

    /// Midnight, local time, at the start of the day chosen; a day past the month's end is
    /// its last (31 February is 28 or 29 February).
    fn start(&self) -> Option<i64> {
        let year = self.year.value_as_int();
        let month = self.month.selected() as i32 + 1;
        (1..=self.day.value_as_int()).rev().find_map(|day| {
            glib::DateTime::from_local(year, month, day, 0, 0, 0.0)
                .ok()
                .map(|start| start.to_unix())
        })
    }
}

/// How far back the dialog asks for: the day chosen, or the whole folder.
fn chosen(all: &gtk::CheckButton, day: &DayChoice) -> OlderTo {
    match day.start() {
        Some(start) if !all.is_active() => OlderTo::Since(start),
        _ => OlderTo::All,
    }
}

/// Asks how far back to load `scope`'s older mail, then sends `LoadOlderTo`.
fn ask(state: &Rc<AppState>, window: &Window, scope: OlderScope) {
    let name = scope_name(state, scope);
    let body = match scope {
        OlderScope::Folder(_) => tr!("older-dialog-body-folder", folder = name.as_str()),
        OlderScope::Account(_) => tr!("older-dialog-body-account", account = name.as_str()),
    };
    let dialog = adw::AlertDialog::builder()
        .heading(tr!("older-dialog-heading"))
        .body(body)
        .close_response("cancel")
        .default_response("load")
        .build();
    dialog.set_widget_name("load-older");
    dialog.add_response("cancel", &tr!("dialog-cancel"));
    dialog.add_response("load", &tr!("older-dialog-load"));
    dialog.set_response_appearance("load", adw::ResponseAppearance::Suggested);

    let content = gtk::Box::new(gtk::Orientation::Vertical, 6);
    content.add_css_class("sw-load-older");
    let since = gtk::CheckButton::with_label(&tr!("older-dialog-since"));
    since.set_widget_name("load-older-since");
    since.set_active(true);
    let day = DayChoice::new(days_ago(PROPOSED_DAYS).as_ref());
    let all = gtk::CheckButton::with_label(&tr!("older-dialog-all"));
    all.set_widget_name("load-older-all");
    all.set_group(Some(&since));
    let shown = day.root.downgrade();
    since.connect_toggled(move |since| {
        if let Some(day) = shown.upgrade() {
            day.set_sensitive(since.is_active());
        }
    });
    content.append(&since);
    content.append(&day.root);
    content.append(&all);
    dialog.set_extra_child(Some(&content));
    dialog.set_property("focus-widget", &since);

    let weak = Rc::downgrade(state);
    dialog.connect_response(None, move |_, response| {
        if response != "load" {
            return;
        }
        let to = chosen(&all, &day);
        if let Some(state) = weak.upgrade() {
            start(&state, scope, to);
        }
    });
    dialog.present(Some(window.window()));
}

/// Sends `LoadOlderTo` and says it started.
fn start(state: &AppState, scope: OlderScope, to: OlderTo) {
    let engine = state.engine();
    let text = if engine.send(Command::LoadOlderTo { scope, to }).is_ok() {
        tr!("older-started")
    } else {
        tr!("setup-no-engine-title")
    };
    if let Some(window) = state.window() {
        window.toasts().add_toast(crate::window::plain_toast(&text));
    }
}

/// Takes in the engine's `OlderProgress`: the account's heading and the commands follow, and a
/// toast says when the account's last load ended.
fn progress(
    state: &Rc<AppState>,
    account: AccountId,
    folder: FolderId,
    stored: u32,
    total: u32,
    phase: OlderState,
) {
    let (ended, percent) = LOADS.with(|loads| {
        let mut loads = loads.borrow_mut();
        let ended = loads.report(account, folder, stored, total, phase);
        (ended, loads.percent(account))
    });
    state.mailbox().set_older(account, percent);
    state.refresh_commands();
    let Some(ended) = ended else {
        return;
    };
    let name = account_name(state, account);
    let text = if ended.stopped {
        tr!(
            "older-stopped",
            account = name.as_str(),
            count = ended.stored
        )
    } else {
        tr!("older-done", account = name.as_str(), count = ended.stored)
    };
    tracing::info!(
        account = account.0,
        stored = ended.stored,
        stopped = ended.stopped,
        "older mail loaded"
    );
    if let Some(window) = state.window() {
        window.toasts().add_toast(crate::window::plain_toast(&text));
    }
}

/// The folder the list shows, as the palette's commands take it.
fn shown_folder(state: &AppState) -> Option<String> {
    let window = state.window()?;
    let key = window.selected_folder();
    matches!(
        state.mailbox().scope_for_key(&key),
        Some(ViewScope::Folder(_))
    )
    .then_some(key)
}

/// Listens to the engine's progress, once per process.
pub(crate) fn install(state: &Rc<AppState>) {
    let weak = Rc::downgrade(state);
    let subscription = state.engine().subscribe(move |event| {
        if let Event::OlderProgress {
            account,
            folder,
            stored,
            total,
            state: phase,
        } = event
            && let Some(state) = weak.upgrade()
        {
            progress(&state, *account, *folder, *stored, *total, *phase);
        }
    });
    EVENTS.with(|events| events.replace(Some(subscription)));
}

/// Connects the commands on the main window's action set (on the folder shown) and in the
/// sidebar's menus.
pub(crate) fn install_window(
    state: &Rc<AppState>,
    window: &Window,
    actions: &crate::actions::ActionSet,
) {
    for id in COMMANDS {
        let weak = Rc::downgrade(state);
        actions.connect(id, move || {
            if let Some(state) = weak.upgrade()
                && let Some(key) = shown_folder(&state)
            {
                run(&state, id, &key);
            }
        });
    }
    let (applies_to, activate) = (Rc::downgrade(state), Rc::downgrade(state));
    window.sidebar().connect_older_commands(
        move |id, key| match applies_to.upgrade() {
            Some(state) => applies(&state, id, key),
            None => Err(tr!("folder-why-closing")),
        },
        move |id, key| {
            if let Some(state) = activate.upgrade() {
                run(&state, id, key);
            }
        },
    );
}

/// Whether each command applies to the folder shown.
pub(crate) fn refresh(state: &AppState, actions: &crate::actions::ActionSet) {
    let key = shown_folder(state);
    for id in COMMANDS {
        let applies = key
            .as_deref()
            .is_some_and(|key| applies(state, id, key).is_ok());
        actions.set_applies(id, applies);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: AccountId = AccountId(1);
    const B: AccountId = AccountId(2);

    #[test]
    fn an_accounts_loads_add_up_and_end_together() {
        let mut loads = Loads::default();
        assert_eq!(loads.percent(A), None);
        assert_eq!(
            loads.report(A, FolderId(1), 0, 0, OlderState::Running),
            None
        );
        assert_eq!(loads.percent(A), Some(0));
        loads.report(A, FolderId(2), 0, 0, OlderState::Running);
        loads.report(B, FolderId(3), 10, 100, OlderState::Running);
        loads.report(A, FolderId(1), 500, 1_000, OlderState::Running);
        assert_eq!(loads.percent(A), Some(50));
        assert_eq!(loads.percent(B), Some(10));
        assert_eq!(
            loads.report(A, FolderId(1), 1_000, 1_000, OlderState::Done),
            None,
            "folder 2 still loads"
        );
        loads.report(A, FolderId(2), 250, 1_000, OlderState::Running);
        // 1,000 done and 250 of 1,000: 1,250 of 2,000.
        assert_eq!(loads.percent(A), Some(62));
        assert_eq!(
            loads.report(A, FolderId(2), 300, 1_000, OlderState::Stopped),
            Some(Ended {
                stored: 1_300,
                stopped: true
            })
        );
        assert_eq!(loads.percent(A), None);
        assert_eq!(loads.percent(B), Some(10));
        assert_eq!(
            loads.report(B, FolderId(3), 120, 100, OlderState::Running),
            None
        );
        assert_eq!(
            loads.percent(B),
            Some(99),
            "more than counted: never 100 while it runs"
        );
        assert_eq!(
            loads.report(B, FolderId(3), 120, 100, OlderState::Done),
            Some(Ended {
                stored: 120,
                stopped: false
            })
        );
    }
}
