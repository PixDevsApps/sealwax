//! The rules' words in the app (ADR-020): a rule's one-line summary for the Rules dialog, the
//! toasts of Apply Rules, Always Junk and Never Junk, and why a rules file can't run. Pure, so
//! each is tested without a display; the user reviews them (docs/m9/rules-app.md).

use super::draft::{SizeUnit, operator_label};
use crate::triage::folder_title;
use sealwax_domain::folders;
use sealwax_domain::model::{Folder, FolderRole};
use sealwax_domain::sieve::{self, Action, Condition, Field, Match, Rule};
use sealwax_engine::api::RulesError;

/// What a folder is called in a rule's words: a role folder by its role's name, another by its
/// path, the folders above it first ("Inbox / Kunder", a role folder above by its role's
/// name); a name the account doesn't have is marked missing (a rule filing into it keeps the
/// message where it is).
pub(crate) fn folder_label(name: &str, folders: &[Folder]) -> String {
    let Some(folder) = folders.iter().find(|folder| folder.name == name) else {
        return tr!("rules-folder-missing", name = name);
    };
    if !matches!(folder.role, FolderRole::Other | FolderRole::All) {
        return folder_title(folder);
    }
    let mut levels = vec![folders::leaf(&folder.name, folder.delimiter).to_owned()];
    let mut current = folder.name.as_str();
    while let Some(parent) = folders::parent(current, folder.delimiter) {
        levels.push(
            folders
                .iter()
                .find(|candidate| candidate.name == parent)
                .filter(|parent| !matches!(parent.role, FolderRole::Other | FolderRole::All))
                .map_or_else(
                    || folders::leaf(parent, folder.delimiter).to_owned(),
                    folder_title,
                ),
        );
        current = parent;
    }
    levels.reverse();
    levels.join(" / ")
}

/// A size in the largest unit that divides it: "5 MB", "300 KB", "1500 bytes".
pub(crate) fn size_text(bytes: u64) -> String {
    let (amount, unit) = SizeUnit::split(bytes);
    let amount = amount.to_string();
    match unit {
        SizeUnit::Bytes => tr!("rules-size-bytes", amount = amount),
        SizeUnit::Kilobytes => tr!("rules-size-kb", amount = amount),
        SizeUnit::Megabytes => tr!("rules-size-mb", amount = amount),
    }
}

fn field_label(field: &Field) -> String {
    match field {
        Field::From => tr!("rules-field-from"),
        Field::To => tr!("rules-field-to"),
        Field::Cc => tr!("rules-field-cc"),
        Field::ToOrCc => tr!("rules-field-to-or-cc"),
        Field::Subject => tr!("rules-field-subject"),
        Field::ListId => tr!("rules-field-list-id"),
        Field::ReplyTo => tr!("rules-field-reply-to"),
        Field::Header(name) => name.clone(),
    }
}

/// One condition: "From contains kari@example.test", "Size over 5 MB".
pub(crate) fn condition_text(condition: &Condition) -> String {
    match condition {
        Condition::Field {
            field,
            operator,
            value,
        } => tr!(
            "rules-condition-field",
            field = field_label(field),
            operator = operator_label(*operator),
            value = value.as_str()
        ),
        Condition::SizeOver(bytes) => tr!("rules-condition-size-over", size = size_text(*bytes)),
        Condition::SizeUnder(bytes) => {
            tr!("rules-condition-size-under", size = size_text(*bytes))
        }
    }
}

/// One action: "Move to Kunder", "Mark as read", "Stop".
pub(crate) fn action_text(action: &Action, folders: &[Folder]) -> String {
    match action {
        Action::MoveTo(folder) => tr!(
            "rules-action-move-to",
            folder = folder_label(folder, folders)
        ),
        Action::CopyTo(folder) => tr!(
            "rules-action-copy-to",
            folder = folder_label(folder, folders)
        ),
        Action::MarkRead => tr!("rules-action-mark-read"),
        Action::Star => tr!("rules-action-star"),
        Action::MoveToJunk => tr!("rules-action-junk"),
        Action::NotJunk => tr!("rules-action-not-junk"),
        Action::Delete => tr!("rules-action-delete"),
        Action::Stop => tr!("rules-action-stop"),
    }
}

/// A rule in one line: its conditions, an arrow, its actions. "From contains kari@example.test
/// → Move to Kunder"; "Every message → Star" for a rule without conditions.
pub(crate) fn summary(rule: &Rule, folders: &[Folder]) -> String {
    let conditions = if rule.conditions.is_empty() {
        tr!("rules-summary-every-message")
    } else {
        rule.conditions
            .iter()
            .map(condition_text)
            .reduce(|left, right| match rule.matching {
                Match::All => tr!("rules-join-and", left = left, right = right),
                Match::Any => tr!("rules-join-or", left = left, right = right),
            })
            .unwrap_or_default()
    };
    let actions = if rule.actions.is_empty() {
        tr!("rules-summary-nothing")
    } else {
        rule.actions
            .iter()
            .map(|action| action_text(action, folders))
            .reduce(|left, right| tr!("rules-join-actions", left = left, right = right))
            .unwrap_or_default()
    };
    tr!("rules-summary", conditions = conditions, actions = actions)
}

/// A rule's name in the dialog; an unnamed rule has none in the file.
pub(crate) fn rule_title(rule: &Rule) -> String {
    if rule.name.trim().is_empty() {
        tr!("rules-unnamed")
    } else {
        rule.name.clone()
    }
}

/// Where a script is wrong, as the editor and the banner say it: "Line 3, column 7: …".
pub(crate) fn script_error(error: &sieve::Error) -> String {
    tr!(
        "rules-script-error",
        line = error.line.to_string(),
        column = error.column.to_string(),
        message = error.message.as_str()
    )
}

/// Why an account's rules can't run, after the account's name in the banner's title.
pub(crate) fn problem_text(error: &RulesError) -> String {
    match error {
        RulesError::Script(error) => script_error(error),
        RulesError::File => tr!("rules-problem-file"),
        RulesError::Store => tr!("rules-problem-store"),
    }
}

/// The banner's title for an account whose rules can't run.
pub(crate) fn failed_title(account: &str) -> String {
    tr!("rules-failed-title", account = account)
}

/// The banner's text under it.
pub(crate) fn failed_body(problem: &str) -> String {
    tr!("rules-failed-body", problem = problem)
}

/// Apply Rules' toast while it runs.
pub(crate) fn applying_text(folder: &str) -> String {
    tr!("rules-applying", folder = folder)
}

/// Apply Rules' toast: what the rules changed in `folder`, or why they didn't run.
pub(crate) fn applied_text(result: &Result<u32, RulesError>, folder: &str) -> String {
    match result {
        Ok(0) => tr!("rules-applied-none", folder = folder),
        Ok(count) => tr!("rules-applied-changed", count = *count, folder = folder),
        Err(error) => tr!("rules-applied-failed", problem = problem_text(error)),
    }
}

/// Where a rule moves the messages it matches, as the sidebar names the folder, Junk or Trash
/// (as the engine plans it: Move to Junk before Move to folder, before Delete); `None` for a
/// rule that leaves them where they are.
pub(crate) fn moved_to(rule: &Rule, folders: &[Folder]) -> Option<String> {
    let has = |wanted: fn(&Action) -> bool| rule.actions.iter().any(wanted);
    if has(|action| matches!(action, Action::MoveToJunk)) {
        return Some(tr!("rules-moved-to-junk"));
    }
    let moved = rule.actions.iter().find_map(|action| match action {
        Action::MoveTo(name) => Some(match folders.iter().find(|folder| folder.name == *name) {
            Some(folder) if matches!(folder.role, FolderRole::Other | FolderRole::All) => {
                folders::leaf(&folder.name, folder.delimiter).to_owned()
            }
            Some(folder) => folder_title(folder),
            None => name.clone(),
        }),
        _ => None,
    });
    moved.or_else(|| {
        has(|action| matches!(action, Action::Delete)).then(|| tr!("rules-moved-to-trash"))
    })
}

/// The toast while a rule just saved runs on the mail already in `folder`.
pub(crate) fn rule_applying_text(name: &str, folder: &str) -> String {
    tr!("rules-rule-applying", name = name, folder = folder)
}

/// What a rule just saved did to the mail already in `folder`, or why it didn't run.
pub(crate) fn rule_applied_text(
    result: &Result<u32, RulesError>,
    name: &str,
    moved_to: Option<&str>,
    folder: &str,
) -> String {
    match (result, moved_to) {
        (Ok(0), _) => tr!("rules-rule-applied-none", name = name, folder = folder),
        (Ok(count), Some(to)) => tr!(
            "rules-rule-applied-moved",
            count = *count,
            folder = folder,
            to = to
        ),
        (Ok(count), None) => tr!(
            "rules-rule-applied-changed",
            name = name,
            count = *count,
            folder = folder
        ),
        (Err(error), _) => tr!(
            "rules-rule-applied-failed",
            name = name,
            problem = problem_text(error)
        ),
    }
}

/// What Always Junk or Never Junk did to the sender's list, as a sentence of its own.
pub(crate) fn listed_text(always: bool, address: &str, changed: bool) -> String {
    match (always, changed) {
        (true, true) => tr!("rules-listed-always", address = address),
        (true, false) => tr!("rules-listed-always-already", address = address),
        (false, true) => tr!("rules-listed-never", address = address),
        (false, false) => tr!("rules-listed-never-already", address = address),
    }
}

/// A command's title in a menu and the palette: "Always Junk Messages from kari@example.test".
pub(crate) fn sender_title(always: bool, address: Option<&str>) -> String {
    match (always, address) {
        (true, Some(address)) => tr!("rules-always-junk-from", address = address),
        (true, None) => tr!("rules-always-junk-from-sender"),
        (false, Some(address)) => tr!("rules-never-junk-from", address = address),
        (false, None) => tr!("rules-never-junk-from-sender"),
    }
}

/// The Rules dialog's title for an account.
pub(crate) fn dialog_title(account: &str) -> String {
    tr!("rules-dialog-title", account = account)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sealwax_domain::model::{AccountId, FolderId};
    use sealwax_domain::sieve::Operator;

    fn folders() -> Vec<Folder> {
        [
            (1, "INBOX", FolderRole::Inbox),
            (2, "Junk", FolderRole::Junk),
            (3, "INBOX.Kunder", FolderRole::Other),
            (4, "INBOX.Kunder.Acme", FolderRole::Other),
        ]
        .into_iter()
        .map(|(id, name, role)| Folder {
            id: FolderId(id),
            account: AccountId(1),
            name: name.to_owned(),
            delimiter: Some('.'),
            role,
            selectable: true,
            inferiors: true,
            total: 0,
            unread: 0,
        })
        .collect()
    }

    fn from_contains(value: &str) -> Condition {
        Condition::Field {
            field: Field::From,
            operator: Operator::Contains,
            value: value.to_owned(),
        }
    }

    #[test]
    fn summaries_say_the_conditions_then_the_actions() {
        let folders = folders();
        let rule = Rule {
            name: "Kunder".to_owned(),
            enabled: true,
            matching: Match::All,
            conditions: vec![from_contains("kari@example.test")],
            actions: vec![Action::MoveTo("INBOX.Kunder".to_owned())],
        };
        assert_eq!(
            summary(&rule, &folders),
            "From contains kari@example.test → Move to Inbox / Kunder"
        );
        assert_eq!(
            folder_label("INBOX.Kunder.Acme", &folders),
            "Inbox / Kunder / Acme"
        );
        let any = Rule {
            matching: Match::Any,
            conditions: vec![
                from_contains("kari@example.test"),
                Condition::Field {
                    field: Field::Header("x-spam-flag".to_owned()),
                    operator: Operator::Is,
                    value: "YES".to_owned(),
                },
                Condition::SizeOver(5 << 20),
            ],
            actions: vec![
                Action::MarkRead,
                Action::CopyTo("INBOX".to_owned()),
                Action::MoveTo("Gone".to_owned()),
                Action::Stop,
            ],
            ..rule.clone()
        };
        assert_eq!(
            summary(&any, &folders),
            "From contains kari@example.test or x-spam-flag is YES or Size over 5 MB → Mark \
             as read, Copy to Inbox, Move to Gone (missing), Stop"
        );
        let every = Rule {
            conditions: Vec::new(),
            actions: vec![Action::Star, Action::NotJunk, Action::Delete],
            ..rule.clone()
        };
        assert_eq!(
            summary(&every, &folders),
            "Every message → Star, Not junk, Delete"
        );
        assert_eq!(rule_title(&rule), "Kunder");
        let unnamed = Rule {
            name: " ".to_owned(),
            ..rule
        };
        assert_eq!(rule_title(&unnamed), "Unnamed rule");
        assert_eq!(size_text(1500), "1500 bytes");
        assert_eq!(size_text(300 << 10), "300 KB");
    }

    #[test]
    fn problems_name_the_line_and_column() {
        let error = sieve::compile("if header :contains \"subject\" \"x\" { fileinto \"A\"; }")
            .err()
            .unwrap();
        let text = problem_text(&RulesError::Script(error.clone()));
        assert!(
            text.starts_with(&format!("Line {}, column {}: ", error.line, error.column)),
            "{text}"
        );
        assert_eq!(failed_title("Work"), "Rules in Work can't run");
        assert_eq!(
            failed_body("Line 3, column 7: unknown command `x`"),
            "Line 3, column 7: unknown command `x`. No rule runs until the rules file is fixed."
        );
        assert_eq!(
            problem_text(&RulesError::File),
            "The rules file can't be read: it must be UTF-8 text of at most 1 MiB"
        );
    }

    #[test]
    fn toasts_count_what_changed() {
        assert_eq!(applied_text(&Ok(0), "Inbox"), "No rule matched in Inbox");
        assert_eq!(
            applied_text(&Ok(1), "Inbox"),
            "Rules changed 1 message in Inbox"
        );
        assert_eq!(
            applied_text(&Ok(4), "Inbox"),
            "Rules changed 4 messages in Inbox"
        );
        assert_eq!(
            applied_text(&Err(RulesError::Store), "Inbox"),
            "The rules didn't run. The mail store couldn't be read"
        );
        assert_eq!(applying_text("Inbox"), "Applying the rules to Inbox…");
        assert_eq!(
            listed_text(true, "kari@example.test", true),
            "Mail from kari@example.test goes to Junk from now on"
        );
        assert_eq!(
            listed_text(false, "kari@example.test", false),
            "Mail from kari@example.test already stays out of Junk"
        );
        assert_eq!(
            sender_title(true, Some("kari@example.test")),
            "Always Junk Messages from kari@example.test"
        );
        assert_eq!(sender_title(false, None), "Never Junk Messages from Sender");
        assert_eq!(dialog_title("Work"), "Rules for Work");
    }

    #[test]
    fn a_rule_just_saved_says_where_it_moved_the_inbox_mail() {
        let folders = folders();
        let rule = |actions: Vec<Action>| Rule {
            name: "Kunder".to_owned(),
            enabled: true,
            matching: Match::All,
            conditions: vec![from_contains("kari@example.test")],
            actions,
        };
        let to = |actions| moved_to(&rule(actions), &folders);
        assert_eq!(
            to(vec![
                Action::MarkRead,
                Action::MoveTo("INBOX.Kunder.Acme".to_owned())
            ]),
            Some("Acme".to_owned())
        );
        assert_eq!(
            to(vec![
                Action::MoveTo("INBOX.Kunder".to_owned()),
                Action::MoveToJunk
            ]),
            Some("Junk".to_owned())
        );
        assert_eq!(to(vec![Action::Delete]), Some("Trash".to_owned()));
        assert_eq!(
            to(vec![
                Action::Delete,
                Action::MoveTo("INBOX.Kunder".to_owned())
            ]),
            Some("Kunder".to_owned()),
            "a fileinto keeps the message filed"
        );
        assert_eq!(
            to(vec![
                Action::Star,
                Action::CopyTo("INBOX.Kunder".to_owned())
            ]),
            None
        );
        assert_eq!(
            rule_applying_text("Kunder", "Inbox"),
            "Applying “Kunder” to Inbox…"
        );
        assert_eq!(
            rule_applied_text(&Ok(3), "Kunder", Some("Kunder"), "Inbox"),
            "Moved 3 messages from Inbox to Kunder"
        );
        assert_eq!(
            to(vec![Action::MoveTo("Junk".to_owned())]),
            Some("Junk".to_owned())
        );
        assert_eq!(
            rule_applied_text(&Ok(1), "Stjerne", None, "Inbox"),
            "“Stjerne” changed 1 message in Inbox"
        );
        assert_eq!(
            rule_applied_text(&Ok(0), "Kunder", Some("Kunder"), "Inbox"),
            "No message in Inbox matches “Kunder”"
        );
        assert_eq!(
            rule_applied_text(&Err(RulesError::Store), "Kunder", None, "Inbox"),
            "“Kunder” didn't run. The mail store couldn't be read"
        );
    }
}
