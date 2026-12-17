//! Unsubscribe (issue #14, ADR-023): the selected messages' lists, one row each in a dialog that
//! says how Sealwax will leave each one, and nothing sent until the user says Unsubscribe. A
//! one-click list gets RFC 8058's POST from the engine; an email list a message from the account
//! the mail came to, through the outbox (Undo send applies); a list with only a web page gets a
//! button that opens it in the browser. Each one done is remembered, and the dialog says so the
//! next time. The lists' addresses never reach a log. On a group of Group by Sender or Domain
//! (issue #25), it leaves the sender's list, from its newest message with the header, and can
//! archive or delete the group's mail here too. On a conversation of Group by Conversation
//! (issue #4), it leaves the list of the conversation's newest message here with the header, as
//! on that message.

use crate::actions::ActionSet;
use crate::application::AppState;
use crate::composer::store_backend::{UNDO_SEND_MS, message_id, now_ms, senders};
use adw::prelude::*;
use gtk4 as gtk;
use gtk4::{gio, glib};
use libadwaita as adw;
use sealwax_domain::account::Identity;
use sealwax_domain::compose;
use sealwax_domain::links;
use sealwax_domain::model::MessageId;
use sealwax_domain::unsubscribe::{self, Method, Methods};
use sealwax_engine::api::{Command, Event, UnsubscribeError};
use sealwax_infrastructure::store::{DraftSaved, SaveDraft, SendQueued, UnsubscribeTarget};
use sealwax_ui_model::actions::ActionId;
use std::rc::Rc;

const DIALOG: &str = "unsubscribe-dialog";

pub(crate) fn install_window(state: &Rc<AppState>, actions: &ActionSet) {
    let weak = Rc::downgrade(state);
    actions.connect(ActionId::Unsubscribe, move || {
        if let Some(state) = weak.upgrade() {
            match state
                .list()
                .filter(|list| list.selected_sender_group().is_some())
            {
                Some(list) => start_group(&state, &list),
                None => start(&state, selected(&state), None),
            }
        }
    });
}

/// A card's Unsubscribe link in the reader acts on that card's message.
pub(crate) fn connect_reader(state: &Rc<AppState>, reader: &crate::reader::Reader) {
    let weak = Rc::downgrade(state);
    reader.connect_unsubscribe(move |id| {
        if let Some(state) = weak.upgrade() {
            start(&state, vec![id], None);
        }
    });
}

/// Whether Unsubscribe applies to the selected messages, or why not.
pub(crate) fn applies(state: &AppState) -> Result<(), String> {
    let list = state.list().ok_or_else(|| tr!("unsubscribe-why-select"))?;
    if list.selected_conversation().is_some() {
        return match (list.group_targets(), list.group_subscription()) {
            (_, Some(_)) => Ok(()),
            (Some(_), None) => Err(tr!("unsubscribe-why-conversation-no-link")),
            (None, None) => Err(tr!("unsubscribe-why-conversation-not-loaded")),
        };
    }
    if list.selected_group().is_some() {
        return match (list.group_targets(), list.group_subscription()) {
            (_, Some(_)) => Ok(()),
            (Some(_), None) => Err(tr!("unsubscribe-why-sender-no-link")),
            (None, None) => Err(tr!("unsubscribe-why-sender-not-loaded")),
        };
    }
    let positions = list.selected_positions();
    if positions.is_empty() {
        return Err(tr!("unsubscribe-why-select"));
    }
    let mut loaded = false;
    for position in positions {
        match list.model().row_at(position) {
            Some(row) if row.subscription => return Ok(()),
            Some(_) => loaded = true,
            None => {}
        }
    }
    Err(if loaded {
        tr!("unsubscribe-why-selected-no-link")
    } else {
        tr!("unsubscribe-why-selected-not-loaded")
    })
}

fn selected(state: &AppState) -> Vec<MessageId> {
    let Some(list) = state.list() else {
        return Vec::new();
    };
    if list.selected_conversation().is_some() {
        return list.group_subscription().into_iter().collect();
    }
    list.selected_positions()
        .into_iter()
        .filter_map(|position| list.model().row_at(position))
        .filter(|row| row.subscription)
        .map(|row| row.id)
        .collect()
}

/// What the dialog can also do with a group's mail here once Unsubscribe is chosen.
struct GroupOffer {
    count: usize,
    actions: Vec<ActionId>,
}

fn start_group(state: &Rc<AppState>, list: &crate::list::MessageList) {
    let (Some(id), Some(targets)) = (list.group_subscription(), list.group_targets()) else {
        return;
    };
    let folders = state.mailbox().folders();
    let actions = [ActionId::Archive, ActionId::Delete]
        .into_iter()
        .filter(|id| crate::triage::availability(*id, &targets, &folders).enabled())
        .collect();
    let offer = GroupOffer {
        count: targets.len(),
        actions,
    };
    start(state, vec![id], Some(offer));
}

fn start(state: &Rc<AppState>, ids: Vec<MessageId>, offer: Option<GroupOffer>) {
    let Some(reply) = state
        .mailbox()
        .store()
        .map(|store| store.unsubscribe_targets(ids))
    else {
        return;
    };
    let weak = Rc::downgrade(state);
    glib::spawn_future_local(async move {
        let targets = reply.recv().await.unwrap_or_default();
        if let Some(state) = weak.upgrade()
            && !targets.is_empty()
        {
            open(&state, targets, offer);
        }
    });
}

/// One list as the dialog shows it.
struct Row {
    target: UnsubscribeTarget,
    methods: Methods,
    /// The address a request by email goes out from: the account's own.
    sender: Option<Identity>,
}

impl Row {
    fn name(&self) -> String {
        let name = self.target.sender_name.trim();
        if name.is_empty() {
            self.target.sender_email.clone()
        } else {
            name.to_owned()
        }
    }

    /// How Unsubscribe leaves this list, as the dialog says it.
    fn how(&self) -> String {
        let host = |uri: &str| {
            links::target(uri)
                .map(|target| links::display_host(&target.host))
                .unwrap_or_else(|| tr!("unsubscribe-host-fallback"))
        };
        match self.methods.best() {
            Some(Method::OneClick) => tr!(
                "unsubscribe-how-one-click",
                host = host(self.methods.one_click.as_deref().unwrap_or_default())
            ),
            Some(Method::Mail) => self.mail(),
            Some(Method::Web) => tr!(
                "unsubscribe-how-web",
                host = host(self.methods.web.as_deref().unwrap_or_default())
            ),
            None => tr!("unsubscribe-how-none"),
        }
    }

    /// The message the list asks for, as it will be sent.
    fn mail(&self) -> String {
        let (Some(mail), Some(sender)) = (&self.methods.mail, &self.sender) else {
            return tr!("unsubscribe-how-none");
        };
        let mut lines = vec![
            tr!(
                "unsubscribe-how-mail",
                address = mail.address.as_str(),
                sender = sender.address.as_str()
            ),
            tr!("unsubscribe-mail-subject", subject = mail.subject.as_str()),
        ];
        if !mail.body.is_empty() {
            lines.push(tr!("unsubscribe-mail-text", text = mail.body.as_str()));
        }
        lines.join("\n")
    }

    /// Unsubscribe in the dialog does it; a web page waits for its own button.
    fn in_app(&self) -> bool {
        match self.methods.best() {
            Some(Method::OneClick) => true,
            Some(Method::Mail) => self.sender.is_some(),
            _ => false,
        }
    }
}

fn open(state: &Rc<AppState>, targets: Vec<UnsubscribeTarget>, offer: Option<GroupOffer>) {
    let Some(window) = state.window() else {
        return;
    };
    let accounts = state.mailbox().accounts();
    let settings = state
        .preferences()
        .map(|prefs| prefs.accounts())
        .unwrap_or_default();
    let rows: Vec<Row> = targets
        .into_iter()
        .map(|target| Row {
            methods: unsubscribe::methods(&target.list_unsubscribe, target.one_click),
            sender: accounts
                .iter()
                .find(|account| account.id == target.account)
                .and_then(|account| senders(account, &settings).into_iter().next()),
            target,
        })
        .collect();
    let heading = match rows.as_slice() {
        [row] => tr!("unsubscribe-heading-one", name = row.name()),
        rows => tr!("unsubscribe-heading-many", count = rows.len()),
    };
    let body = if offer
        .as_ref()
        .is_some_and(|offer| !offer.actions.is_empty())
    {
        tr!("unsubscribe-body-offer")
    } else {
        tr!("unsubscribe-body")
    };
    let dialog = adw::AlertDialog::builder()
        .heading(heading)
        .body(body)
        .close_response("cancel")
        .default_response("unsubscribe")
        .build();
    dialog.set_widget_name(DIALOG);
    dialog.add_response("cancel", &tr!("dialog-cancel"));
    dialog.add_response("unsubscribe", &tr!("unsubscribe-confirm"));
    dialog.set_response_appearance("unsubscribe", adw::ResponseAppearance::Suggested);
    let in_app = rows.iter().any(Row::in_app);
    dialog.set_response_enabled("unsubscribe", in_app);
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    list.set_widget_name("unsubscribe-lists");
    let rows = Rc::new(rows);
    for (index, row) in rows.iter().enumerate() {
        let mut subtitle = row.how();
        if let Some((_, at)) = row.target.unsubscribed
            && let Ok(when) = glib::DateTime::from_unix_local(at)
        {
            subtitle = tr!(
                "unsubscribe-row-done",
                day = crate::dates::long_date(&when),
                how = subtitle.as_str()
            );
        }
        let item = adw::ActionRow::builder()
            .title(glib::markup_escape_text(&row.name()))
            .subtitle(glib::markup_escape_text(&subtitle))
            .build();
        item.set_widget_name(&format!("unsubscribe-list-{index}"));
        if row.methods.best() == Some(Method::Web)
            && let Some(uri) = row.methods.web.clone()
        {
            let button = gtk::Button::builder()
                .label(tr!("unsubscribe-open-page"))
                .valign(gtk::Align::Center)
                .build();
            button.set_widget_name(&format!("unsubscribe-open-{index}"));
            let (weak, rows) = (Rc::downgrade(state), rows.clone());
            button.connect_clicked(move |button| {
                if let Some(state) = weak.upgrade() {
                    open_page(&state, &uri);
                    record(&state, &rows[index].target, Method::Web);
                    button.set_sensitive(false);
                }
            });
            item.add_suffix(&button);
        }
        list.append(&item);
    }
    let then = offer
        .filter(|offer| !offer.actions.is_empty())
        .map(|offer| then_row(&dialog, &offer, in_app));
    if let Some((row, _)) = &then {
        list.append(row);
    }
    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(320)
        .child(&list)
        .build();
    dialog.set_extra_child(Some(&scroller));
    let weak = Rc::downgrade(state);
    dialog.connect_response(None, move |_, response| {
        if response == "unsubscribe"
            && let Some(state) = weak.upgrade()
        {
            if let Some(id) = then
                .as_ref()
                .and_then(|(row, actions)| chosen(row, actions))
            {
                state.group_command(id);
            }
            run(&state, rows.clone());
        }
    });
    dialog.present(Some(window.window()));
}

/// "Their 214 messages here": Keep, Archive or Delete, done when Unsubscribe is chosen. With no
/// list Sealwax can leave itself, Unsubscribe is there for this choice only.
fn then_row(
    dialog: &adw::AlertDialog,
    offer: &GroupOffer,
    in_app: bool,
) -> (adw::ComboRow, Vec<ActionId>) {
    let choices: Vec<String> = std::iter::once(tr!("unsubscribe-then-keep"))
        .chain(offer.actions.iter().map(|id| match id {
            ActionId::Archive => tr!("unsubscribe-then-archive"),
            _ => tr!("unsubscribe-then-delete"),
        }))
        .collect();
    let choices: Vec<&str> = choices.iter().map(String::as_str).collect();
    let title = tr!("unsubscribe-then-title", count = offer.count);
    let row = adw::ComboRow::builder()
        .title(title)
        .model(&gtk::StringList::new(&choices))
        .build();
    row.set_widget_name("unsubscribe-then");
    let dialog = dialog.clone();
    row.connect_selected_notify(move |row| {
        dialog.set_response_enabled("unsubscribe", in_app || row.selected() > 0);
    });
    (row, offer.actions.clone())
}

fn chosen(row: &adw::ComboRow, actions: &[ActionId]) -> Option<ActionId> {
    let index = (row.selected() as usize).checked_sub(1)?;
    actions.get(index).copied()
}

fn open_page(state: &AppState, uri: &str) {
    let window = state.window().map(|window| window.window().clone());
    gtk::UriLauncher::new(uri).launch(window.as_ref(), gio::Cancellable::NONE, |result| {
        if result.is_err() {
            tracing::info!("an unsubscribe page didn't open");
        }
    });
}

fn record(state: &AppState, target: &UnsubscribeTarget, method: Method) {
    if let Some(store) = state.mailbox().store() {
        let _ = store.record_unsubscribed(
            target.account,
            target.key.clone(),
            method,
            glib::real_time() / 1_000_000,
        );
    }
}

/// Unsubscribe from every list the app can leave itself, then a toast with how it went.
fn run(state: &Rc<AppState>, rows: Rc<Vec<Row>>) {
    let weak = Rc::downgrade(state);
    glib::spawn_future_local(async move {
        let (mut done, mut failed) = (0, 0);
        for row in rows.iter().filter(|row| row.in_app()) {
            let Some(state) = weak.upgrade() else {
                return;
            };
            let outcome = match row.methods.best() {
                Some(Method::OneClick) => {
                    let uri = row.methods.one_click.clone().unwrap_or_default();
                    one_click(&state, uri).await.map(|()| Method::OneClick)
                }
                Some(Method::Mail) => by_mail(&state, row).await.map(|()| Method::Mail),
                _ => continue,
            };
            match outcome {
                Ok(method) => {
                    record(&state, &row.target, method);
                    done += 1;
                }
                Err(why) => {
                    tracing::info!(why, "an unsubscribe didn't go through");
                    failed += 1;
                }
            }
        }
        if let Some(state) = weak.upgrade() {
            let text = match (done, failed) {
                (1, 0) => tr!("unsubscribe-toast-one"),
                (done, 0) => tr!("unsubscribe-toast-many", count = done),
                (0, _) => tr!("unsubscribe-toast-failed"),
                (done, failed) => tr!("unsubscribe-toast-some", done = done, failed = failed),
            };
            state.show_toast(&crate::window::plain_toast(&text), false);
        }
    });
}

async fn one_click(state: &AppState, uri: String) -> Result<(), &'static str> {
    let engine = state.engine();
    let request = engine.next_request();
    let (sender, answers) = async_channel::bounded(1);
    let _subscription = engine.subscribe_reply(move |event| {
        if let Event::OneClickUnsubscribed {
            request: answered,
            result,
        } = event
            && *answered == request
        {
            let _ = sender.try_send(*result);
        }
    });
    engine
        .send(Command::OneClickUnsubscribe { request, uri })
        .map_err(|_| "no engine")?;
    match answers.recv().await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(UnsubscribeError::Refused)) => Err("refused"),
        Ok(Err(UnsubscribeError::NotConfirmed)) => Err("not confirmed"),
        Ok(Err(_)) => Err("not reached"),
        Err(_) => Err("no answer"),
    }
}

/// The `mailto:` method as a message from the list's account, the one the dialog showed (so
/// without a signature), queued as the composer queues a
/// send, so Undo send and the outbox's retries apply.
async fn by_mail(state: &AppState, row: &Row) -> Result<(), &'static str> {
    let request = row.methods.mail.as_ref().ok_or("no address")?;
    let sender = Identity {
        signature: None,
        signature_html: None,
        ..row.sender.clone().ok_or("no sender")?
    };
    let account = row.target.account;
    let mut draft = compose::new_draft(account, &sender, message_id(&sender.address));
    request.mailto().fill(&mut draft);
    let store = state.mailbox().shared_store().ok_or("no store")?;
    let saved = store
        .save_draft(SaveDraft {
            id: None,
            draft,
            open: false,
            now: now_ms(),
        })
        .recv()
        .await
        .map_err(|_| "not saved")?;
    let DraftSaved::Saved { id, .. } = saved else {
        return Err("not saved");
    };
    match store
        .queue_send(id, now_ms() + UNDO_SEND_MS)
        .recv()
        .await
        .map_err(|_| "not queued")?
    {
        SendQueued::Queued { account, .. } => {
            let _ = state.engine().send(Command::OutboxQueued { account });
            crate::outbox::queued(state, id, account);
            Ok(())
        }
        _ => Err("not queued"),
    }
}
