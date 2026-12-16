//! What is in the backup, for the user to look at before it becomes their Sealwax. Everything
//! here was written by whoever made the file, so it is shown as plain text, cleaned and cut to a
//! length, and the things that matter for safety have a place of their own: the servers, which
//! get the passwords typed later, and the commands, which would run programs here.

use super::text::{clean, clean_command, mistake};
use crate::backup::paragraph;
use crate::dates;
use crate::search::thousands;
use crate::shortcuts::collect_lists;
use gtk4 as gtk;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_domain::account::{AccountSettings, Endpoint, Receive};
use sealwax_infrastructure::backup::restore::Review;

/// Fills `page` with `review`. Returns the switch that keeps the commands, when there are any.
pub(super) fn fill(page: &gtk::Box, review: &Review) -> Option<adw::SwitchRow> {
    while let Some(child) = page.first_child() {
        page.remove(&child);
    }
    page.append(&paragraph(&made(review), "restore-made"));
    page.append(&paragraph(&amount(review), "restore-amount"));
    if !review.accounts.is_empty() {
        page.append(&accounts(&review.accounts));
    }
    let commands = (!review.open_with.is_empty()).then(|| {
        let (group, keep) = commands(review);
        page.append(&group);
        keep
    });
    page.append(&paragraph(&notes(review).join("\n\n"), "restore-notes"));
    commands
}

/// When it was made, and by which Sealwax: both as the file says.
fn made(review: &Review) -> String {
    let version = clean(&review.sealwax);
    let date = i64::try_from(review.created)
        .ok()
        .and_then(|created| glib::DateTime::from_unix_local(created).ok());
    match date {
        Some(date) => tr!(
            "restore-made",
            date = dates::long_date(&date),
            clock = dates::clock(&date),
            version = version
        ),
        None => tr!("restore-made-unknown", version = version),
    }
}

fn amount(review: &Review) -> String {
    tr!(
        "restore-amount",
        messages = tr!(
            "backup-messages",
            count = review.messages,
            formatted = thousands(review.messages)
        ),
        size = glib::format_size(review.blob_bytes).to_string()
    )
}

fn group(title: String, description: &str, name: &str) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(&title)
        .description(description)
        .build();
    group.set_widget_name(name);
    // libadwaita leaves the rows' list without a name for screen readers.
    let mut lists = Vec::new();
    collect_lists(group.upcast_ref(), &mut lists);
    for list in lists {
        list.update_property(&[gtk::accessible::Property::Label(&title)]);
    }
    group
}

/// A row of plain text that wraps.
fn row(title: &str, subtitle: &str, name: &str) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .use_markup(false)
        .title(title)
        .subtitle(subtitle)
        .build();
    row.set_widget_name(name);
    row
}

fn accounts(accounts: &[AccountSettings]) -> adw::PreferencesGroup {
    let description = tr!("restore-accounts-body");
    let group = group(tr!("restore-accounts"), &description, "restore-accounts");
    for account in accounts {
        let address = clean(&account.address);
        let mut lines = Vec::new();
        if account.label.is_some() {
            lines.push(address);
        }
        lines.push(tr!(
            "restore-account-in",
            server = server(&account.incoming)
        ));
        lines.push(tr!("restore-account-out", server = server(&account.smtp)));
        group.add(&row(
            &clean(account.title()),
            &lines.join("\n"),
            "restore-account",
        ));
    }
    group
}

/// `imap.example.test:993`.
fn server(endpoint: &Endpoint) -> String {
    format!("{}:{}", clean(&endpoint.host), endpoint.port)
}

fn commands(review: &Review) -> (adw::PreferencesGroup, adw::SwitchRow) {
    let description = tr!("restore-commands-body");
    let group = group(tr!("restore-commands"), &description, "restore-commands");
    for command in &review.open_with {
        group.add(&row(
            &clean(&command.name),
            &clean_command(&command.command),
            "restore-command",
        ));
    }
    let keep = adw::SwitchRow::builder()
        .title(tr!("restore-keep-commands"))
        .build();
    keep.set_widget_name("restore-keep-commands");
    group.add(&keep);
    (group, keep)
}

/// Whether mail leaves the server once it is downloaded, so that two computers share it out.
fn deletes_from_server(account: &AccountSettings) -> bool {
    match account.receive {
        Receive::Imap => false,
        Receive::Pop3(policy) => !policy.leave_on_server || policy.delete_after_days.is_some(),
    }
}

/// What to know before pressing Restore, the surprising first.
fn notes(review: &Review) -> Vec<String> {
    let mut notes = Vec::new();
    for unusable in &review.unusable {
        notes.push(tr!(
            "restore-unusable",
            file = clean(&unusable.file.to_string()),
            mistake = mistake(&unusable.errors)
        ));
    }
    if review.missing > 0 {
        notes.push(tr!("restore-missing", count = review.missing));
    }
    if review.held > 0 {
        notes.push(tr!("restore-held", count = review.held));
    }
    if review.back_to_drafts > 0 {
        notes.push(tr!("restore-back-to-drafts", count = review.back_to_drafts));
    }
    for account in review.accounts.iter().filter(|a| deletes_from_server(a)) {
        notes.push(tr!("restore-pop3", account = clean(account.title())));
    }
    notes.push(tr!("restore-passwords"));
    notes.push(tr!("restore-copy"));
    notes.push(tr!("restore-restarts"));
    notes
}
