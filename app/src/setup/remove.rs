//! Remove Account (ML-038): a confirmation that names what goes, then `Command::RemoveAccount`.
//! The engine deletes the account's `accounts.toml` entry, its local mail and its keyring
//! secret; the mail on the server stays. A POP3 account's folders are only on this computer
//! (M8), so the confirmation says what goes for good. A toast reports the result.

use crate::engine_link::{EngineLink, Subscription};
use crate::window::Window;
use gtk4 as gtk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_domain::account::AccountKey;
use sealwax_engine::api::{Command, Event};
use std::cell::RefCell;
use std::rc::Rc;

/// An account that can be removed: one `accounts.toml` lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Removable {
    pub key: AccountKey,
    pub name: String,
    pub address: String,
    /// It receives by POP3 (M8): its folders exist only on this computer.
    pub pop3: bool,
}

impl Removable {
    fn label(&self) -> String {
        if self.name == self.address {
            self.address.clone()
        } else {
            format!("{} — {}", self.name, self.address)
        }
    }

    /// What goes, for this account.
    /// A POP3 account's: what it downloaded may be gone from the server, and its other folders
    /// never were there.
    fn body(&self) -> String {
        if self.pop3 {
            tr!("setup-remove-account-body-pop3")
        } else {
            tr!("setup-remove-account-body")
        }
    }
}

/// Asks which account to remove, and whether, then sends the command.
pub(crate) fn confirm(window: &Window, engine: &EngineLink, accounts: Vec<Removable>) {
    let Some(first) = accounts.first() else {
        return;
    };
    let dialog = adw::AlertDialog::builder()
        .heading(if accounts.len() == 1 {
            tr!("setup-remove-account-title", account = first.label())
        } else {
            tr!("setup-remove-account-title-many")
        })
        .body(first.body())
        .close_response("cancel")
        .default_response("cancel")
        .build();
    dialog.set_widget_name("remove-account");
    dialog.add_response("cancel", &tr!("dialog-cancel"));
    dialog.add_response("remove", &tr!("setup-remove-account-button"));
    dialog.set_response_appearance("remove", adw::ResponseAppearance::Destructive);
    let choice = (accounts.len() > 1).then(|| {
        let labels: Vec<String> = accounts.iter().map(Removable::label).collect();
        let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
        let choice = gtk::DropDown::from_strings(&labels);
        choice.set_widget_name("remove-account-choice");
        choice.update_property(&[gtk::accessible::Property::Label(&tr!(
            "setup-remove-account-choice"
        ))]);
        dialog.set_extra_child(Some(&choice));
        // The body follows the account chosen: a POP3 account loses more.
        let bodies: Vec<String> = accounts.iter().map(Removable::body).collect();
        let shown = dialog.downgrade();
        choice.connect_selected_notify(move |choice| {
            if let (Some(dialog), Some(body)) =
                (shown.upgrade(), bodies.get(choice.selected() as usize))
            {
                dialog.set_body(body);
            }
        });
        choice
    });
    let engine = engine.clone();
    let toasts = window.toasts();
    dialog.connect_response(None, move |_, response| {
        if response != "remove" {
            return;
        }
        let index = choice
            .as_ref()
            .map_or(0, |choice| choice.selected() as usize);
        if let Some(account) = accounts.get(index) {
            send(&engine, &toasts, account.clone());
        }
    });
    dialog.present(Some(window.window()));
}

fn send(engine: &EngineLink, toasts: &adw::ToastOverlay, account: Removable) {
    let request = engine.next_request();
    let command = Command::RemoveAccount {
        request,
        key: account.key.clone(),
    };
    if engine.send(command).is_err() {
        toasts.add_toast(crate::window::plain_toast(&tr!("setup-no-engine-title")));
        return;
    }
    // The subscription lives until the engine answers this request.
    let held: Rc<RefCell<Option<Subscription>>> = Rc::default();
    let toasts = toasts.clone();
    let release = held.clone();
    let subscription = engine.subscribe_reply(move |event| {
        let Event::AccountRemoved {
            request: answered,
            result,
        } = event
        else {
            return;
        };
        if *answered != request {
            return;
        }
        let text = match result {
            Ok(()) => tr!(
                "setup-remove-account-removed",
                address = account.address.as_str()
            ),
            Err(error) => tr!(
                "setup-remove-account-failed",
                address = account.address.as_str(),
                error = super::text::account_error_reason(error)
            ),
        };
        toasts.add_toast(crate::window::plain_toast(&text));
        release.take();
    });
    held.replace(Some(subscription));
}
