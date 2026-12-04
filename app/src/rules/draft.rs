//! The rule editor's state (ADR-020, docs/m9/rules-app.md): what its rows hold while the user
//! types, turned into a [`Rule`] for `domain::sieve` when every row is complete. Pure, so the
//! editor's checks are tested without a display.

use sealwax_domain::sieve::{Action, Condition, Field, Match, Operator, Reason, Rule};

/// What a condition row reads: a header, or the message's size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FieldChoice {
    From,
    To,
    Cc,
    ToOrCc,
    Subject,
    ListId,
    ReplyTo,
    /// A header by name, typed beside it.
    Header,
    Size,
}

impl FieldChoice {
    /// In the order the field menu lists them.
    pub(crate) const ALL: [FieldChoice; 9] = [
        FieldChoice::From,
        FieldChoice::To,
        FieldChoice::Cc,
        FieldChoice::ToOrCc,
        FieldChoice::Subject,
        FieldChoice::ListId,
        FieldChoice::ReplyTo,
        FieldChoice::Header,
        FieldChoice::Size,
    ];

    pub(crate) fn label(self) -> String {
        match self {
            FieldChoice::From => tr!("rules-field-from"),
            FieldChoice::To => tr!("rules-field-to"),
            FieldChoice::Cc => tr!("rules-field-cc"),
            FieldChoice::ToOrCc => tr!("rules-field-to-or-cc"),
            FieldChoice::Subject => tr!("rules-field-subject"),
            FieldChoice::ListId => tr!("rules-field-list-id"),
            FieldChoice::ReplyTo => tr!("rules-field-reply-to"),
            FieldChoice::Header => tr!("rules-field-header"),
            FieldChoice::Size => tr!("rules-field-size"),
        }
    }

    fn of(field: &Field) -> FieldChoice {
        match field {
            Field::From => FieldChoice::From,
            Field::To => FieldChoice::To,
            Field::Cc => FieldChoice::Cc,
            Field::ToOrCc => FieldChoice::ToOrCc,
            Field::Subject => FieldChoice::Subject,
            Field::ListId => FieldChoice::ListId,
            Field::ReplyTo => FieldChoice::ReplyTo,
            Field::Header(_) => FieldChoice::Header,
        }
    }
}

/// The operators of a text condition, in the order the operator menu lists them.
pub(crate) const OPERATORS: [Operator; 7] = [
    Operator::Contains,
    Operator::NotContains,
    Operator::Is,
    Operator::IsNot,
    Operator::BeginsWith,
    Operator::EndsWith,
    Operator::Matches,
];

pub(crate) fn operator_label(operator: Operator) -> String {
    match operator {
        Operator::Contains => tr!("rules-operator-contains"),
        Operator::NotContains => tr!("rules-operator-not-contains"),
        Operator::Is => tr!("rules-operator-is"),
        Operator::IsNot => tr!("rules-operator-is-not"),
        Operator::BeginsWith => tr!("rules-operator-begins-with"),
        Operator::EndsWith => tr!("rules-operator-ends-with"),
        Operator::Matches => tr!("rules-operator-matches"),
    }
}

/// The unit a size is typed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SizeUnit {
    Bytes,
    Kilobytes,
    Megabytes,
}

impl SizeUnit {
    pub(crate) const ALL: [SizeUnit; 3] =
        [SizeUnit::Bytes, SizeUnit::Kilobytes, SizeUnit::Megabytes];

    pub(crate) fn label(self) -> String {
        match self {
            SizeUnit::Bytes => tr!("rules-unit-bytes"),
            SizeUnit::Kilobytes => tr!("rules-unit-kb"),
            SizeUnit::Megabytes => tr!("rules-unit-mb"),
        }
    }

    /// Bytes in one unit; Sieve's K and M are 1,024 and 1,024² (RFC 5228 section 2.4.1).
    fn bytes(self) -> u64 {
        match self {
            SizeUnit::Bytes => 1,
            SizeUnit::Kilobytes => 1 << 10,
            SizeUnit::Megabytes => 1 << 20,
        }
    }

    /// `bytes` in the largest unit that divides it.
    pub(crate) fn split(bytes: u64) -> (u64, SizeUnit) {
        for unit in [SizeUnit::Megabytes, SizeUnit::Kilobytes] {
            if bytes != 0 && bytes.is_multiple_of(unit.bytes()) {
                return (bytes / unit.bytes(), unit);
            }
        }
        (bytes, SizeUnit::Bytes)
    }
}

/// What an action row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ActionChoice {
    MoveTo,
    CopyTo,
    MarkRead,
    Star,
    MoveToJunk,
    NotJunk,
    Delete,
    Stop,
}

impl ActionChoice {
    /// In the order the action menu lists them.
    pub(crate) const ALL: [ActionChoice; 8] = [
        ActionChoice::MoveTo,
        ActionChoice::CopyTo,
        ActionChoice::MarkRead,
        ActionChoice::Star,
        ActionChoice::MoveToJunk,
        ActionChoice::NotJunk,
        ActionChoice::Delete,
        ActionChoice::Stop,
    ];

    pub(crate) fn label(self) -> String {
        match self {
            ActionChoice::MoveTo => tr!("rules-choice-move-to"),
            ActionChoice::CopyTo => tr!("rules-choice-copy-to"),
            ActionChoice::MarkRead => tr!("rules-choice-mark-read"),
            ActionChoice::Star => tr!("rules-choice-star"),
            ActionChoice::MoveToJunk => tr!("rules-choice-junk"),
            ActionChoice::NotJunk => tr!("rules-choice-not-junk"),
            ActionChoice::Delete => tr!("rules-choice-delete"),
            ActionChoice::Stop => tr!("rules-choice-stop"),
        }
    }

    /// Whether the row also chooses a folder.
    pub(crate) fn takes_folder(self) -> bool {
        matches!(self, ActionChoice::MoveTo | ActionChoice::CopyTo)
    }

    fn of(action: &Action) -> (ActionChoice, Option<String>) {
        match action {
            Action::MoveTo(folder) => (ActionChoice::MoveTo, Some(folder.clone())),
            Action::CopyTo(folder) => (ActionChoice::CopyTo, Some(folder.clone())),
            Action::MarkRead => (ActionChoice::MarkRead, None),
            Action::Star => (ActionChoice::Star, None),
            Action::MoveToJunk => (ActionChoice::MoveToJunk, None),
            Action::NotJunk => (ActionChoice::NotJunk, None),
            Action::Delete => (ActionChoice::Delete, None),
            Action::Stop => (ActionChoice::Stop, None),
        }
    }
}

/// A condition row as typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DraftCondition {
    pub field: FieldChoice,
    /// The header's name, for [`FieldChoice::Header`].
    pub header: String,
    pub operator: Operator,
    pub value: String,
    /// For [`FieldChoice::Size`]: over (true) or under.
    pub over: bool,
    pub size: String,
    pub unit: SizeUnit,
}

impl Default for DraftCondition {
    fn default() -> Self {
        Self {
            field: FieldChoice::From,
            header: String::new(),
            operator: Operator::Contains,
            value: String::new(),
            over: true,
            size: String::new(),
            unit: SizeUnit::Megabytes,
        }
    }
}

/// An action row as chosen; `folder` is a folder's full name, `None` until one is chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DraftAction {
    pub choice: ActionChoice,
    pub folder: Option<String>,
}

/// The editor's rule, row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Draft {
    pub name: String,
    pub enabled: bool,
    pub matching: Match,
    pub conditions: Vec<DraftCondition>,
    pub actions: Vec<DraftAction>,
}

/// Why the editor can't save yet, in its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Problem {
    NoAction,
    NoFolder,
    NoHeaderName,
    BadHeaderName,
    NoValue,
    BadSize,
}

impl Problem {
    pub(crate) fn text(self) -> String {
        match self {
            Problem::NoAction => tr!("rules-problem-no-action"),
            Problem::NoFolder => tr!("rules-problem-no-folder"),
            Problem::NoHeaderName => tr!("rules-problem-no-header-name"),
            Problem::BadHeaderName => tr!("rules-problem-bad-header-name"),
            Problem::NoValue => tr!("rules-problem-no-value"),
            Problem::BadSize => tr!("rules-problem-bad-size"),
        }
    }
}

impl Default for Draft {
    /// A new rule: one empty condition and one move to a folder not chosen yet.
    fn default() -> Self {
        Self {
            name: String::new(),
            enabled: true,
            matching: Match::All,
            conditions: vec![DraftCondition::default()],
            actions: vec![DraftAction {
                choice: ActionChoice::MoveTo,
                folder: None,
            }],
        }
    }
}

impl Draft {
    /// The rows of an existing rule.
    pub(crate) fn from_rule(rule: &Rule) -> Draft {
        let conditions = rule
            .conditions
            .iter()
            .map(|condition| match condition {
                Condition::Field {
                    field,
                    operator,
                    value,
                } => DraftCondition {
                    field: FieldChoice::of(field),
                    header: match field {
                        Field::Header(name) => name.clone(),
                        _ => String::new(),
                    },
                    operator: *operator,
                    value: value.clone(),
                    ..DraftCondition::default()
                },
                Condition::SizeOver(bytes) | Condition::SizeUnder(bytes) => {
                    let (amount, unit) = SizeUnit::split(*bytes);
                    DraftCondition {
                        field: FieldChoice::Size,
                        over: matches!(condition, Condition::SizeOver(_)),
                        size: amount.to_string(),
                        unit,
                        ..DraftCondition::default()
                    }
                }
            })
            .collect();
        let actions = rule
            .actions
            .iter()
            .map(|action| {
                let (choice, folder) = ActionChoice::of(action);
                DraftAction { choice, folder }
            })
            .collect();
        Draft {
            name: rule.name.clone(),
            enabled: rule.enabled,
            matching: rule.matching,
            conditions,
            actions,
        }
    }

    /// Create Rule from Message: From is the sender's address, or List-Id contains the list's
    /// identifier when the message came from a list; a move to a folder not chosen yet. The
    /// name is the list's identifier, else the sender's name, else the address.
    pub(crate) fn from_message(sender: &str, sender_name: &str, list_id: Option<&str>) -> Draft {
        let list_id = list_id.map(str::trim).filter(|id| !id.is_empty());
        let (name, condition) = match list_id {
            Some(id) => (
                id.to_owned(),
                DraftCondition {
                    field: FieldChoice::ListId,
                    operator: Operator::Contains,
                    value: id.to_owned(),
                    ..DraftCondition::default()
                },
            ),
            None => {
                let name = sender_name.trim();
                (
                    if name.is_empty() { sender } else { name }.to_owned(),
                    DraftCondition {
                        field: FieldChoice::From,
                        operator: Operator::Is,
                        value: sender.to_owned(),
                        ..DraftCondition::default()
                    },
                )
            }
        };
        Draft {
            name,
            conditions: vec![condition],
            ..Draft::default()
        }
    }

    /// The rule, or the first thing that keeps it from being saved.
    pub(crate) fn to_rule(&self) -> Result<Rule, Problem> {
        if self.actions.is_empty() {
            return Err(Problem::NoAction);
        }
        let mut conditions = Vec::with_capacity(self.conditions.len());
        for row in &self.conditions {
            let field = match row.field {
                FieldChoice::Size => {
                    let amount: u64 = row.size.trim().parse().map_err(|_| Problem::BadSize)?;
                    let bytes = amount
                        .checked_mul(row.unit.bytes())
                        .ok_or(Problem::BadSize)?;
                    conditions.push(if row.over {
                        Condition::SizeOver(bytes)
                    } else {
                        Condition::SizeUnder(bytes)
                    });
                    continue;
                }
                FieldChoice::From => Field::From,
                FieldChoice::To => Field::To,
                FieldChoice::Cc => Field::Cc,
                FieldChoice::ToOrCc => Field::ToOrCc,
                FieldChoice::Subject => Field::Subject,
                FieldChoice::ListId => Field::ListId,
                FieldChoice::ReplyTo => Field::ReplyTo,
                FieldChoice::Header => {
                    let name = row.header.trim();
                    if name.is_empty() {
                        return Err(Problem::NoHeaderName);
                    }
                    Field::Header(name.to_ascii_lowercase())
                }
            };
            if row.value.trim().is_empty() {
                return Err(Problem::NoValue);
            }
            conditions.push(Condition::Field {
                field,
                operator: row.operator,
                value: row.value.trim().to_owned(),
            });
        }
        let mut actions = Vec::with_capacity(self.actions.len());
        for row in &self.actions {
            let folder = || row.folder.clone().ok_or(Problem::NoFolder);
            actions.push(match row.choice {
                ActionChoice::MoveTo => Action::MoveTo(folder()?),
                ActionChoice::CopyTo => Action::CopyTo(folder()?),
                ActionChoice::MarkRead => Action::MarkRead,
                ActionChoice::Star => Action::Star,
                ActionChoice::MoveToJunk => Action::MoveToJunk,
                ActionChoice::NotJunk => Action::NotJunk,
                ActionChoice::Delete => Action::Delete,
                ActionChoice::Stop => Action::Stop,
            });
        }
        let rule = Rule {
            name: self.name.trim().to_owned(),
            enabled: self.enabled,
            matching: self.matching,
            conditions,
            actions,
        };
        rule.validate().map_err(|reason| match reason {
            Reason::HeaderName => Problem::BadHeaderName,
            Reason::Folder | Reason::Sender => Problem::NoFolder,
        })?;
        Ok(rule)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn condition(field: FieldChoice, operator: Operator, value: &str) -> DraftCondition {
        DraftCondition {
            field,
            operator,
            value: value.to_owned(),
            ..DraftCondition::default()
        }
    }

    #[test]
    fn a_new_rule_waits_for_a_value_and_a_folder() {
        let mut draft = Draft::default();
        assert_eq!(draft.to_rule().err(), Some(Problem::NoValue));
        draft.conditions[0].value = "kari@example.test".to_owned();
        assert_eq!(draft.to_rule().err(), Some(Problem::NoFolder));
        draft.actions[0].folder = Some("INBOX.Kunder".to_owned());
        let rule = draft.to_rule().unwrap();
        assert!(
            rule.actions == [Action::MoveTo("INBOX.Kunder".to_owned())],
            "the folder's full name"
        );
        assert!(rule.enabled);
        draft.actions.clear();
        assert_eq!(draft.to_rule().err(), Some(Problem::NoAction));
    }

    #[test]
    fn headers_and_sizes_are_checked() {
        let mut draft = Draft {
            conditions: vec![DraftCondition {
                field: FieldChoice::Header,
                value: "YES".to_owned(),
                ..DraftCondition::default()
            }],
            actions: vec![DraftAction {
                choice: ActionChoice::MoveToJunk,
                folder: None,
            }],
            ..Draft::default()
        };
        assert_eq!(draft.to_rule().err(), Some(Problem::NoHeaderName));
        draft.conditions[0].header = "X Spam".to_owned();
        assert_eq!(draft.to_rule().err(), Some(Problem::BadHeaderName));
        draft.conditions[0].header = " X-Spam-Flag ".to_owned();
        let rule = draft.to_rule().unwrap();
        assert!(matches!(
            &rule.conditions[0],
            Condition::Field { field: Field::Header(name), value, .. }
                if name == "x-spam-flag" && value == "YES"
        ));
        draft.conditions = vec![DraftCondition {
            field: FieldChoice::Size,
            size: "5,5".to_owned(),
            ..DraftCondition::default()
        }];
        assert_eq!(draft.to_rule().err(), Some(Problem::BadSize));
        draft.conditions[0].size = "5".to_owned();
        assert!(matches!(
            draft.to_rule().unwrap().conditions[0],
            Condition::SizeOver(5_242_880)
        ));
        draft.conditions[0].over = false;
        draft.conditions[0].unit = SizeUnit::Kilobytes;
        assert!(matches!(
            draft.to_rule().unwrap().conditions[0],
            Condition::SizeUnder(5_120)
        ));
        draft.conditions[0].size = u64::MAX.to_string();
        assert_eq!(draft.to_rule().err(), Some(Problem::BadSize));
        draft.conditions.clear();
        assert!(
            draft.to_rule().unwrap().conditions.is_empty(),
            "no condition: every message"
        );
    }

    #[test]
    fn rules_come_back_row_for_row() {
        let rule = Rule {
            name: "Kunder".to_owned(),
            enabled: false,
            matching: Match::Any,
            conditions: vec![
                Condition::Field {
                    field: Field::From,
                    operator: Operator::Contains,
                    value: "kari@example.test".to_owned(),
                },
                Condition::Field {
                    field: Field::Header("x-priority".to_owned()),
                    operator: Operator::Is,
                    value: "1".to_owned(),
                },
                Condition::SizeUnder(1_500),
                Condition::SizeOver(3 << 20),
            ],
            actions: vec![
                Action::MarkRead,
                Action::CopyTo("Arkiv".to_owned()),
                Action::MoveTo("INBOX.Kunder".to_owned()),
                Action::Stop,
            ],
        };
        let draft = Draft::from_rule(&rule);
        assert_eq!(draft.conditions[1].field, FieldChoice::Header);
        assert_eq!(draft.conditions[1].header, "x-priority");
        assert_eq!(
            (draft.conditions[2].size.as_str(), draft.conditions[2].unit),
            ("1500", SizeUnit::Bytes)
        );
        assert_eq!(
            (draft.conditions[3].size.as_str(), draft.conditions[3].unit),
            ("3", SizeUnit::Megabytes)
        );
        assert!(draft.to_rule().unwrap() == rule, "the same rule back");
    }

    #[test]
    fn a_message_gives_its_sender_or_its_list() {
        let draft = Draft::from_message("kari@example.test", "Kari Nordmann", None);
        assert_eq!(draft.name, "Kari Nordmann");
        assert_eq!(
            draft.conditions,
            [condition(
                FieldChoice::From,
                Operator::Is,
                "kari@example.test"
            )]
        );
        assert_eq!(draft.actions[0].choice, ActionChoice::MoveTo);
        assert_eq!(
            draft.actions[0].folder, None,
            "the folder is the user's to choose"
        );
        assert_eq!(draft.to_rule().err(), Some(Problem::NoFolder));
        let unnamed = Draft::from_message("kari@example.test", " ", None);
        assert_eq!(unnamed.name, "kari@example.test");
        let list = Draft::from_message("news@example.test", "News", Some("news.example.test"));
        assert_eq!(list.name, "news.example.test");
        assert_eq!(
            list.conditions,
            [condition(
                FieldChoice::ListId,
                Operator::Contains,
                "news.example.test"
            )]
        );
    }

    #[test]
    fn every_choice_has_a_label() {
        for field in FieldChoice::ALL {
            assert!(!field.label().is_empty());
        }
        for operator in OPERATORS {
            assert!(!operator_label(operator).is_empty());
        }
        for action in ActionChoice::ALL {
            assert!(!action.label().is_empty());
        }
        assert_eq!(SizeUnit::split(0), (0, SizeUnit::Bytes));
        assert_eq!(SizeUnit::split(2048), (2, SizeUnit::Kilobytes));
    }
}
