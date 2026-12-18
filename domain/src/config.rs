//! `config.toml` (ADR-009): Sealwax's settings, in `$XDG_CONFIG_HOME/sealwax/`. The file is
//! TOML read with positions, so every mistake is reported with its line and column, and a
//! file with mistakes is not applied at all. Missing settings keep their defaults; a missing
//! file is the defaults. `keys.toml` and `accounts.toml` share its error type and helpers
//! ([`crate::settings_file`]).

use std::ops::Range;

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::account::AccountKey;
use crate::language::{Language, LanguageChoice};
use crate::open_with::{self, OpenWith};
use crate::settings_file::{article, did_you_mean, entries, parse_toml};

pub const CONFIG_FILE: &str = "config.toml";
pub const KEYS_FILE: &str = "keys.toml";

pub use crate::appearance::{
    ChromeFont, CornerRadius, MAX_RADIUS as MAX_CORNER_RADIUS, ReadingFont,
    ThemeOptions as Appearance,
};
pub use crate::settings_file::FileError;

/// An OAuth client registration that overrides the build's (ADR-008, OAUTH-SETUP.md). Only
/// the client ID: Microsoft's client is public, and no settings file holds a secret (ADR-009).
/// The section names are final once M2 builds sign-in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OAuthClient {
    pub client_id: Option<String>,
}

/// `[oauth.microsoft]`; there is no Sign in with Google (ADR-008 amendment, 2026-10-07).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OAuth {
    pub microsoft: OAuthClient,
}

const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * MIB;

/// The disk downloaded messages may use by default (a proposal, ML-044).
pub const DEFAULT_CACHE_SIZE: u64 = 2 * GIB;
/// The smallest `cache_size`: a few large messages must fit.
pub const MIN_CACHE_SIZE: u64 = 100 * MIB;
/// Days of Inbox mail downloaded in the background by default (a proposal, ML-044).
pub const DEFAULT_PREFETCH_DAYS: u32 = 14;
pub const MAX_PREFETCH_DAYS: u32 = 365;

/// `[storage]`: how much of an account's mail is kept on this computer (ML-044).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Storage {
    /// Bytes the downloaded messages may take; `None` for no limit. Past it, the messages
    /// opened or fetched longest ago go back to their headers and preview.
    pub cache_size: Option<u64>,
    /// Inbox messages from the last this many days are downloaded in the background; 0 turns
    /// it off.
    pub prefetch_days: u32,
}

impl Default for Storage {
    fn default() -> Self {
        Self {
            cache_size: Some(DEFAULT_CACHE_SIZE),
            prefetch_days: DEFAULT_PREFETCH_DAYS,
        }
    }
}

/// What a new-mail notification shows (ADR-013 amendment, M7 start).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NotificationContent {
    /// The sender and the subject: the user's choice at M7's start.
    #[default]
    SenderAndSubject,
    /// Only that new mail came, with a count: nothing readable on a shared screen.
    Count,
}

/// `[notifications]`: new-mail notifications (ML-083).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Notifications {
    pub enabled: bool,
    pub content: NotificationContent,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            enabled: true,
            content: NotificationContent::default(),
        }
    }
}

/// `[background]`: closing the window keeps Sealwax running, so sync and notifications go on
/// (ML-084; on by default, ADR-013 amendment, M7 start). Quit stops it either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Background {
    pub enabled: bool,
}

impl Default for Background {
    fn default() -> Self {
        Self { enabled: true }
    }
}

/// `[reader]`: how the reader shows a conversation (issue #3) and whom Reply answers (issue
/// #8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReaderSettings {
    pub conversation_order: ConversationOrder,
    pub reply: DefaultReply,
}

/// The order of a conversation's messages in the reader.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConversationOrder {
    #[default]
    OldestFirst,
    NewestFirst,
}

/// Whom Reply (`r`, Ctrl+R, a card's first reply button, the quick reply) answers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DefaultReply {
    /// The sender (or Reply-To) alone; Reply All answers everyone.
    #[default]
    Sender,
    /// Everyone the message went to, as Reply All does; Reply to Sender answers the sender.
    All,
}

/// `[compose]`: where a new message starts (issue #43).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComposeSettings {
    /// The account a new message from All Inboxes is written from, whatever message is
    /// selected; `None` keeps the selected message's account. An account the settings no
    /// longer list is ignored.
    pub default_account: Option<AccountKey>,
}

/// The settings in `config.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    pub appearance: Appearance,
    /// `[appearance] language`: the language of Sealwax's own words (ADR-033), applied at the
    /// next start.
    pub language: LanguageChoice,
    pub oauth: OAuth,
    pub storage: Storage,
    pub notifications: Notifications,
    pub background: Background,
    pub reader: ReaderSettings,
    pub compose: ComposeSettings,
    /// `[[open_with]]`: commands handed a message's original, in the file's order (issue #39,
    /// ADR-031); empty unless the user writes some.
    pub open_with: Vec<OpenWith>,
}

const APPEARANCE_SETTINGS: [&str; 5] = [
    "corner_radius",
    "chrome_font",
    "reading_font",
    "dark_styled_mail",
    "language",
];
const STORAGE_SETTINGS: [&str; 2] = ["cache_size", "prefetch_days"];
const NOTIFICATION_SETTINGS: [&str; 2] = ["enabled", "show"];
const BACKGROUND_SETTINGS: [&str; 1] = ["enabled"];
const READER_SETTINGS: [&str; 2] = ["conversation_order", "reply"];
const COMPOSE_SETTINGS: [&str; 1] = ["default_account"];
const OPEN_WITH_SETTINGS: [&str; 2] = ["name", "command"];
const SECTIONS: [&str; 8] = [
    "appearance",
    "oauth",
    "storage",
    "notifications",
    "background",
    "reader",
    "compose",
    "open_with",
];
const PROVIDERS: [&str; 1] = ["microsoft"];

/// Where a setting written at the top level belongs.
fn section_of(name: &str) -> Option<&'static str> {
    if APPEARANCE_SETTINGS.contains(&name) {
        Some("[appearance]")
    } else if name == "client_id" {
        Some("[oauth.microsoft]")
    } else if STORAGE_SETTINGS.contains(&name) {
        Some("[storage]")
    } else if name == "enabled" {
        Some("[notifications] or [background]")
    } else if NOTIFICATION_SETTINGS.contains(&name) {
        Some("[notifications]")
    } else if READER_SETTINGS.contains(&name) {
        Some("[reader]")
    } else if COMPOSE_SETTINGS.contains(&name) {
        Some("[compose]")
    } else if OPEN_WITH_SETTINGS.contains(&name) {
        Some("an [[open_with]] table")
    } else {
        None
    }
}

/// A size such as `2 GiB`, `500 MB` or `1.5GB`: decimal units are powers of 1000, binary ones
/// of 1024.
fn size(text: &str) -> Option<u64> {
    let text = text.trim();
    let split = text
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let number: f64 = number.parse().ok()?;
    let scale: u64 = match unit.trim().to_ascii_lowercase().as_str() {
        "b" => 1,
        "kb" => 1000,
        "mb" => 1000 * 1000,
        "gb" => 1000 * 1000 * 1000,
        "tb" => 1000 * 1000 * 1000 * 1000,
        "kib" => 1024,
        "mib" => MIB,
        "gib" => GIB,
        "tib" => 1024 * GIB,
        _ => return None,
    };
    let bytes = number * scale as f64;
    (bytes.is_finite() && bytes >= 0.0 && bytes < u64::MAX as f64).then_some(bytes as u64)
}

/// Collects the mistakes of one `config.toml` read.
struct Reader<'t> {
    text: &'t str,
    errors: Vec<FileError>,
}

impl Reader<'_> {
    fn error(&mut self, span: Range<usize>, message: impl Into<String>) {
        self.errors
            .push(FileError::spanned(self.text, span, message));
    }

    /// The table in `value`, or a mistake that says what `name` should look like.
    fn table<'a, 'i>(
        &mut self,
        value: &'a Spanned<DeValue<'i>>,
        expected: &str,
    ) -> Option<&'a DeTable<'i>> {
        let table = value.get_ref().as_table();
        if table.is_none() {
            self.error(
                value.span(),
                format!("{expected} is a table, like [{expected}]"),
            );
        }
        table
    }

    fn appearance(
        &mut self,
        table: &DeTable<'_>,
        appearance: &mut Appearance,
        language: &mut LanguageChoice,
    ) {
        for (key, value) in entries(table) {
            let name = key.get_ref().as_ref();
            let span = value.span();
            match name {
                "corner_radius" => match corner_radius(value.get_ref()) {
                    Some(radius) => appearance.corner_radius = radius,
                    None => self.error(
                        span,
                        format!(
                            "corner_radius is \"auto\" or a whole number of pixels from 0 to \
                             {MAX_CORNER_RADIUS}, not {}",
                            shown(value.get_ref())
                        ),
                    ),
                },
                "chrome_font" => match value.get_ref().as_str() {
                    Some("omarchy") => appearance.chrome_font = ChromeFont::Omarchy,
                    Some("sans") => appearance.chrome_font = ChromeFont::Sans,
                    _ => self.error(
                        span,
                        format!(
                            "chrome_font is \"omarchy\" or \"sans\", not {}",
                            shown(value.get_ref())
                        ),
                    ),
                },
                "reading_font" => match value.get_ref().as_str() {
                    Some("sans") => appearance.reading_font = ReadingFont::Sans,
                    Some("mono") => appearance.reading_font = ReadingFont::Mono,
                    _ => self.error(
                        span,
                        format!(
                            "reading_font is \"sans\" or \"mono\", not {}",
                            shown(value.get_ref())
                        ),
                    ),
                },
                "dark_styled_mail" => {
                    if let Some(dark) = self.boolean(name, value) {
                        appearance.dark_styled_mail = dark;
                    }
                }
                "language" => match value.get_ref().as_str().and_then(LanguageChoice::from_tag) {
                    Some(choice) => *language = choice,
                    None => self.error(
                        span,
                        format!(
                            "language is {}, not {}",
                            language_choices(),
                            shown(value.get_ref())
                        ),
                    ),
                },
                _ => self.error(
                    key.span(),
                    format!(
                        "unknown setting {name} in [appearance]{}",
                        did_you_mean(name, APPEARANCE_SETTINGS)
                    ),
                ),
            }
        }
    }

    fn oauth(&mut self, table: &DeTable<'_>, oauth: &mut OAuth) {
        for (key, value) in entries(table) {
            let provider = key.get_ref().as_ref();
            let (client, settings): (&mut OAuthClient, &[&str]) = match provider {
                "microsoft" => (&mut oauth.microsoft, &["client_id"]),
                _ => {
                    self.error(
                        key.span(),
                        format!(
                            "unknown provider oauth.{provider}{}; Sealwax signs in with \
                             microsoft",
                            did_you_mean(provider, PROVIDERS)
                        ),
                    );
                    continue;
                }
            };
            let section = format!("oauth.{provider}");
            let Some(table) = self.table(value, &section) else {
                continue;
            };
            for (key, value) in entries(table) {
                let name = key.get_ref().as_ref();
                if !settings.contains(&name) {
                    let hint = if name == "client_secret" {
                        "; Microsoft's client is public and has none, and no settings file \
                         holds a secret"
                            .to_owned()
                    } else {
                        did_you_mean(name, settings.iter().copied())
                    };
                    self.error(
                        key.span(),
                        format!("unknown setting {name} in [{section}]{hint}"),
                    );
                    continue;
                }
                let Some(text) = value.get_ref().as_str() else {
                    self.error(
                        value.span(),
                        format!(
                            "{name} takes a string in quotes, not {}",
                            article(value.get_ref().type_str())
                        ),
                    );
                    continue;
                };
                let text = Some(text.trim().to_owned()).filter(|text| !text.is_empty());
                client.client_id = text;
            }
        }
    }

    fn storage(&mut self, table: &DeTable<'_>, storage: &mut Storage) {
        for (key, value) in entries(table) {
            let name = key.get_ref().as_ref();
            let span = value.span();
            match name {
                "cache_size" => match value.get_ref() {
                    DeValue::String(text) if text.trim().eq_ignore_ascii_case("unlimited") => {
                        storage.cache_size = None;
                    }
                    DeValue::String(text) => match size(text) {
                        Some(bytes) if bytes >= MIN_CACHE_SIZE => {
                            storage.cache_size = Some(bytes);
                        }
                        Some(_) => self.error(
                            span,
                            format!(
                                "cache_size is at least 100 MiB, not {}",
                                shown(value.get_ref())
                            ),
                        ),
                        None => self.error(
                            span,
                            format!(
                                "cache_size is a size such as \"2 GiB\" or \"500 MB\", or \
                                 \"unlimited\", not {}",
                                shown(value.get_ref())
                            ),
                        ),
                    },
                    other => self.error(
                        span,
                        format!(
                            "cache_size is a size in quotes such as \"2 GiB\", not {}",
                            shown(other)
                        ),
                    ),
                },
                "prefetch_days" => match whole_number(value.get_ref())
                    .and_then(|days| u32::try_from(days).ok())
                    .filter(|days| *days <= MAX_PREFETCH_DAYS)
                {
                    Some(days) => storage.prefetch_days = days,
                    None => self.error(
                        span,
                        format!(
                            "prefetch_days is a whole number of days from 0 to \
                             {MAX_PREFETCH_DAYS}, not {}",
                            shown(value.get_ref())
                        ),
                    ),
                },
                _ => self.error(
                    key.span(),
                    format!(
                        "unknown setting {name} in [storage]{}",
                        did_you_mean(name, STORAGE_SETTINGS)
                    ),
                ),
            }
        }
    }
}

impl Reader<'_> {
    /// `true` or `false`, or a mistake.
    fn boolean(&mut self, name: &str, value: &Spanned<DeValue<'_>>) -> Option<bool> {
        match value.get_ref() {
            DeValue::Boolean(on) => Some(*on),
            other => {
                self.error(
                    value.span(),
                    format!("{name} is true or false, not {}", shown(other)),
                );
                None
            }
        }
    }

    fn notifications(&mut self, table: &DeTable<'_>, notifications: &mut Notifications) {
        for (key, value) in entries(table) {
            let name = key.get_ref().as_ref();
            match name {
                "enabled" => {
                    if let Some(on) = self.boolean(name, value) {
                        notifications.enabled = on;
                    }
                }
                "show" => match value.get_ref().as_str() {
                    Some("sender-and-subject") => {
                        notifications.content = NotificationContent::SenderAndSubject;
                    }
                    Some("count") => notifications.content = NotificationContent::Count,
                    _ => self.error(
                        value.span(),
                        format!(
                            "show is \"sender-and-subject\" or \"count\", not {}",
                            shown(value.get_ref())
                        ),
                    ),
                },
                _ => self.error(
                    key.span(),
                    format!(
                        "unknown setting {name} in [notifications]{}",
                        did_you_mean(name, NOTIFICATION_SETTINGS)
                    ),
                ),
            }
        }
    }

    fn background(&mut self, table: &DeTable<'_>, background: &mut Background) {
        for (key, value) in entries(table) {
            let name = key.get_ref().as_ref();
            match name {
                "enabled" => {
                    if let Some(on) = self.boolean(name, value) {
                        background.enabled = on;
                    }
                }
                _ => self.error(
                    key.span(),
                    format!(
                        "unknown setting {name} in [background]{}",
                        did_you_mean(name, BACKGROUND_SETTINGS)
                    ),
                ),
            }
        }
    }

    fn reader(&mut self, table: &DeTable<'_>, reader: &mut ReaderSettings) {
        for (key, value) in entries(table) {
            let name = key.get_ref().as_ref();
            match name {
                "conversation_order" => match value.get_ref().as_str() {
                    Some("oldest-first") => {
                        reader.conversation_order = ConversationOrder::OldestFirst;
                    }
                    Some("newest-first") => {
                        reader.conversation_order = ConversationOrder::NewestFirst;
                    }
                    _ => self.error(
                        value.span(),
                        format!(
                            "conversation_order is \"oldest-first\" or \"newest-first\", not {}",
                            shown(value.get_ref())
                        ),
                    ),
                },
                "reply" => match value.get_ref().as_str() {
                    Some("sender") => reader.reply = DefaultReply::Sender,
                    Some("all") => reader.reply = DefaultReply::All,
                    _ => self.error(
                        value.span(),
                        format!(
                            "reply is \"sender\" or \"all\", not {}",
                            shown(value.get_ref())
                        ),
                    ),
                },
                _ => self.error(
                    key.span(),
                    format!(
                        "unknown setting {name} in [reader]{}",
                        did_you_mean(name, READER_SETTINGS)
                    ),
                ),
            }
        }
    }
}

impl Reader<'_> {
    fn compose(&mut self, table: &DeTable<'_>, compose: &mut ComposeSettings) {
        for (key, value) in entries(table) {
            let name = key.get_ref().as_ref();
            match name {
                "default_account" => match value
                    .get_ref()
                    .as_str()
                    .and_then(|text| AccountKey::parse(text).ok())
                {
                    Some(account) => compose.default_account = Some(account),
                    None => self.error(
                        value.span(),
                        format!(
                            "default_account is an account's key, as `key = ...` in its \
                             [[account]] in accounts.toml, not {}",
                            shown(value.get_ref())
                        ),
                    ),
                },
                _ => self.error(
                    key.span(),
                    format!(
                        "unknown setting {name} in [compose]{}",
                        did_you_mean(name, COMPOSE_SETTINGS)
                    ),
                ),
            }
        }
    }

    /// `[[open_with]]`: every table, each name once, at most [`open_with::MAX_ENTRIES`].
    fn open_with(&mut self, value: &Spanned<DeValue<'_>>, entries_out: &mut Vec<OpenWith>) {
        let tables = value.get_ref().as_array().filter(|array| {
            array
                .iter()
                .all(|element| self.text[element.span()].starts_with("[["))
        });
        let Some(tables) = tables else {
            self.error(
                value.span(),
                "open_with is written as [[open_with]] tables, one per command",
            );
            return;
        };
        for element in tables.iter() {
            let Some(table) = element.get_ref().as_table() else {
                continue;
            };
            let Some(entry) = self.open_with_entry(table, element.span()) else {
                continue;
            };
            if entries_out
                .iter()
                .any(|other| open_with::same_name(&other.name, &entry.name))
            {
                self.error(
                    element.span(),
                    format!(
                        "another [[open_with]] is named \"{}\"; give each one its own name",
                        entry.name
                    ),
                );
            } else if entries_out.len() == open_with::MAX_ENTRIES {
                self.error(
                    element.span(),
                    format!(
                        "Sealwax offers at most {} [[open_with]] commands",
                        open_with::MAX_ENTRIES
                    ),
                );
            } else {
                entries_out.push(entry);
            }
        }
    }

    /// One `[[open_with]]` table, or its mistakes.
    fn open_with_entry(&mut self, table: &DeTable<'_>, span: Range<usize>) -> Option<OpenWith> {
        let before = self.errors.len();
        let mut name = None;
        let mut command = None;
        for (key, value) in entries(table) {
            match key.get_ref().as_ref() {
                "name" => match value.get_ref().as_str() {
                    Some(text) => match open_with::name_problem(text) {
                        Some(problem) => self.error(value.span(), problem),
                        None => name = Some(text.trim().to_owned()),
                    },
                    None => self.error(
                        value.span(),
                        format!(
                            "name takes a string in quotes, not {}",
                            article(value.get_ref().type_str())
                        ),
                    ),
                },
                "command" => command = self.command(value),
                other => self.error(
                    key.span(),
                    format!(
                        "unknown setting {other} in [[open_with]]{}",
                        did_you_mean(other, OPEN_WITH_SETTINGS)
                    ),
                ),
            }
        }
        if !table.contains_key("name") {
            self.error(
                span.clone(),
                "[[open_with]] needs a name, such as name = \"Archive\"",
            );
        }
        if !table.contains_key("command") {
            self.error(
                span,
                "[[open_with]] needs a command, such as command = [\"my-archiver\", \"{file}\"]",
            );
        }
        if self.errors.len() > before {
            return None;
        }
        Some(OpenWith {
            name: name?,
            command: command?,
        })
    }

    /// `command`: a list of strings, the program first, `{file}` in a later one.
    fn command(&mut self, value: &Spanned<DeValue<'_>>) -> Option<Vec<String>> {
        let items = match value.get_ref() {
            DeValue::Array(items) => items,
            DeValue::String(_) => {
                self.error(
                    value.span(),
                    "command is a list with each argument in its own quotes, such as \
                     [\"my-archiver\", \"--import\", \"{file}\"]; Sealwax runs it without a \
                     shell, so it never splits a line into arguments",
                );
                return None;
            }
            other => {
                self.error(
                    value.span(),
                    format!(
                        "command is a list of strings in quotes, such as \
                         [\"my-archiver\", \"{{file}}\"], not {}",
                        shown(other)
                    ),
                );
                return None;
            }
        };
        let mut command = Vec::with_capacity(items.len());
        for (index, item) in items.iter().enumerate() {
            let Some(argument) = item.get_ref().as_str() else {
                self.error(
                    item.span(),
                    format!(
                        "each item of command is a string in quotes, not {}",
                        article(item.get_ref().type_str())
                    ),
                );
                return None;
            };
            if let Some(problem) = open_with::argument_problem(index, argument) {
                self.error(item.span(), problem);
                return None;
            }
            command.push(argument.to_owned());
        }
        if let Some(problem) = open_with::command_problem(&command) {
            self.error(value.span(), problem);
            return None;
        }
        Some(command)
    }
}

fn whole_number(value: &DeValue<'_>) -> Option<i64> {
    match value {
        DeValue::Integer(integer) => i64::from_str_radix(integer.as_str(), integer.radix()).ok(),
        _ => None,
    }
}

fn corner_radius(value: &DeValue<'_>) -> Option<CornerRadius> {
    match value {
        DeValue::String(text) if text == "auto" => Some(CornerRadius::Auto),
        DeValue::Integer(integer) => i64::from_str_radix(integer.as_str(), integer.radix())
            .ok()
            .and_then(|pixels| u32::try_from(pixels).ok())
            .filter(|pixels| *pixels <= MAX_CORNER_RADIUS)
            .map(CornerRadius::Px),
        _ => None,
    }
}

/// A value as a mistake quotes it: a short string in quotes, or its type.
fn shown(value: &DeValue<'_>) -> String {
    match value {
        DeValue::String(text) if text.chars().count() <= 24 => format!("\"{text}\""),
        DeValue::Integer(integer) => integer.as_str().to_owned(),
        other => article(other.type_str()),
    }
}

/// The values `language` takes, quoted: `"system" or "en"`, `"system", "en" or "nb"`.
fn language_choices() -> String {
    let mut tags = vec!["\"system\"".to_owned()];
    tags.extend(
        Language::LISTED
            .iter()
            .map(|language| format!("\"{}\"", language.tag())),
    );
    match tags.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => tags.join(""),
    }
}

impl Config {
    /// Reads `config.toml`. Every mistake is listed, in the order of the file.
    pub fn parse(text: &str) -> Result<Self, Vec<FileError>> {
        let root = parse_toml(text).map_err(|error| vec![error])?;
        let mut config = Self::default();
        let mut reader = Reader {
            text,
            errors: Vec::new(),
        };
        for (key, value) in entries(root.get_ref()) {
            let name = key.get_ref().as_ref();
            match name {
                "appearance" => {
                    if let Some(table) = reader.table(value, name) {
                        reader.appearance(table, &mut config.appearance, &mut config.language);
                    }
                }
                "oauth" => {
                    if let Some(table) = reader.table(value, name) {
                        reader.oauth(table, &mut config.oauth);
                    }
                }
                "storage" => {
                    if let Some(table) = reader.table(value, name) {
                        reader.storage(table, &mut config.storage);
                    }
                }
                "notifications" => {
                    if let Some(table) = reader.table(value, name) {
                        reader.notifications(table, &mut config.notifications);
                    }
                }
                "background" => {
                    if let Some(table) = reader.table(value, name) {
                        reader.background(table, &mut config.background);
                    }
                }
                "reader" => {
                    if let Some(table) = reader.table(value, name) {
                        reader.reader(table, &mut config.reader);
                    }
                }
                "compose" => {
                    if let Some(table) = reader.table(value, name) {
                        reader.compose(table, &mut config.compose);
                    }
                }
                "open_with" => reader.open_with(value, &mut config.open_with),
                _ => match section_of(name) {
                    Some(section) => reader.error(
                        key.span(),
                        format!("{name} belongs in {section}; put it under that line"),
                    ),
                    None => {
                        let tables = value.get_ref().as_array().is_some_and(|array| {
                            !array.is_empty()
                                && array
                                    .iter()
                                    .all(|element| text[element.span()].starts_with("[["))
                        });
                        let kind = if value.get_ref().as_table().is_some() || tables {
                            "section"
                        } else {
                            "setting"
                        };
                        reader.error(
                            key.span(),
                            format!("unknown {kind} {name}{}", did_you_mean(name, SECTIONS)),
                        );
                    }
                },
            }
        }
        if reader.errors.is_empty() {
            Ok(config)
        } else {
            Err(reader.errors)
        }
    }
}

/// `text` with `[appearance] language` set to `choice` (the Language dialog, ADR-033): the
/// commented-out line of the default file is taken in where there is one, and the rest of the
/// file, comments too, stays as it is. A file with mistakes isn't changed, as it isn't applied
/// either; `None` for a missing file starts from the default file.
pub fn set_language(text: Option<&str>, choice: LanguageChoice) -> Result<String, Vec<FileError>> {
    let text = text.map_or_else(default_config_file, str::to_owned);
    let config = Config::parse(&text)?;
    if config.language == choice && text_names_language(&text) {
        return Ok(text);
    }
    let line = format!("language = \"{}\"", choice.tag());
    // The default file's `# language = "system"`, while nothing else sets the language.
    if !text_names_language(&text) {
        let mut in_appearance = false;
        let mut lines: Vec<String> = Vec::new();
        let mut done = false;
        for raw in text.split_inclusive('\n') {
            let trimmed = raw.trim();
            if trimmed.starts_with('[') {
                in_appearance = trimmed == "[appearance]";
            }
            if !done
                && in_appearance
                && trimmed
                    .strip_prefix('#')
                    .map(str::trim_start)
                    .is_some_and(|rest| rest.starts_with("language ="))
            {
                lines.push(format!("{line}{}", &raw[raw.trim_end().len()..]));
                done = true;
            } else {
                lines.push(raw.to_owned());
            }
        }
        let edited: String = lines.concat();
        if done && Config::parse(&edited).is_ok_and(|config| config.language == choice) {
            return Ok(edited);
        }
    }
    let mut document: toml_edit::DocumentMut = text
        .parse()
        .map_err(|_| parse_toml(&text).err().into_iter().collect::<Vec<_>>())?;
    let appearance = document
        .entry("appearance")
        .or_insert_with(|| toml_edit::Item::Table(toml_edit::Table::new()));
    match appearance.as_table_like_mut() {
        Some(table) => {
            table.insert("language", toml_edit::value(choice.tag()));
        }
        None => {
            return Err(vec![FileError::at(&text, 0, "appearance is not a table")]);
        }
    }
    let edited = document.to_string();
    match Config::parse(&edited) {
        Ok(config) if config.language == choice => Ok(edited),
        Ok(_) => Err(vec![FileError::at(
            &text,
            0,
            "the language couldn't be set",
        )]),
        Err(errors) => Err(errors),
    }
}

/// Why a restored file's Open With commands are commented out.
const OPEN_WITH_OFF: &str = "# These Open With commands came with a backup. Sealwax switched them off, because they run\n\
     # programs on this computer. Take away the # before each line of one to use it.\n";
/// Why the whole of a restored file is, when it can't be read as TOML.
const ALL_OFF: &str = "# This file came with a backup and has a mistake in it, so Sealwax switched all of it off.\n\
     # Take away the # before the lines you want, and correct the mistake.\n";

/// `text`, from a backup, with its `[[open_with]]` tables commented out and moved to the end
/// (ADR-036): a command runs a program, so only the user may bring one in. Everything else stays
/// as it is. `None` when there is none, however it is spelt. A file that isn't TOML is commented
/// out whole: it isn't applied as it is either, and one correction could switch on a command
/// nobody was asked about.
pub fn without_open_with(text: &str) -> Option<String> {
    const KEY: &str = "open_with";
    let Ok(mut document) = text.parse::<toml_edit::DocumentMut>() else {
        return Some(all_off(text));
    };
    let commands = document.remove(KEY)?;
    let mut only = toml_edit::DocumentMut::new();
    only.insert(KEY, commands);
    let mut rest = document.to_string();
    if !rest.is_empty() {
        rest.push_str(if rest.ends_with('\n') { "\n" } else { "\n\n" });
    }
    let edited = rest + &commented(OPEN_WITH_OFF, &only.to_string());
    match parse_toml(&edited) {
        Ok(root) if !root.get_ref().contains_key(KEY) => Some(edited),
        _ => Some(all_off(text)),
    }
}

/// `text`, from a backup, commented out whole: for a file that can't be read.
pub fn all_off(text: &str) -> String {
    commented(ALL_OFF, text)
}

fn commented(why: &str, text: &str) -> String {
    // A lone carriage return ends no line in TOML, and isn't allowed in a comment.
    text.trim_matches('\n')
        .lines()
        .fold(why.to_owned(), |mut file, line| {
            file.push_str("# ");
            file.push_str(&line.replace('\r', " "));
            file.push('\n');
            file
        })
}

/// Whether a line outside comments sets `language` (in `[appearance]` or as `appearance.language`).
fn text_names_language(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim_start();
        !line.starts_with('#')
            && (line.starts_with("language") || line.starts_with("appearance.language"))
            && line.contains('=')
    })
}

/// The `config.toml` that Preferences creates: every setting commented out with its default,
/// so the file changes nothing until a line is uncommented.
pub fn default_config_file() -> String {
    let languages = language_choices();
    format!(
        "# Sealwax settings (config.toml). Uncomment a line and change it; Sealwax applies the\n\
         # file when you save it. A mistake is shown with its line and column, and the previous\n\
         # settings stay until the file is fixed.\n\
         \n\
         [appearance]\n\
         # Corners of rows, chips, cards and buttons: \"auto\" follows Hyprland's rounding (0\n\
         # outside Hyprland), or a number of pixels from 0 to {MAX_CORNER_RADIUS}.\n\
         # corner_radius = \"auto\"\n\
         # The sidebar, list and toolbars: \"omarchy\" (the Omarchy font) or \"sans\".\n\
         # chrome_font = \"omarchy\"\n\
         # Message text: \"sans\" or \"mono\".\n\
         # reading_font = \"sans\"\n\
         # Newsletters and other mail with a design of its own keep it on a light card. true\n\
         # shows them in dark colours when your theme is dark.\n\
         # dark_styled_mail = false\n\
         # The language of Sealwax's menus and messages: {languages}; \"system\" follows\n\
         # your desktop's language. Sealwax changes to it when it next starts.\n\
         # language = \"system\"\n\
         \n\
         # Your own OAuth client for Sign in with Microsoft, in place of the one Sealwax was\n\
         # built with (docs/OAUTH-SETUP.md).\n\
         [oauth.microsoft]\n\
         # client_id = \"00000000-0000-0000-0000-000000000000\"\n\
         \n\
         [storage]\n\
         # Disk space for messages downloaded from your accounts: a size such as \"2 GiB\" or\n\
         # \"500 MB\" (at least 100 MiB), or \"unlimited\". When it is full, the messages opened\n\
         # longest ago keep only their headers and preview, and download again when opened.\n\
         # cache_size = \"2 GiB\"\n\
         # Inbox messages from this many days download in the background, so they open\n\
         # without waiting; 0 turns it off.\n\
         # prefetch_days = {DEFAULT_PREFETCH_DAYS}\n\
         \n\
         [notifications]\n\
         # A notification when new mail comes to an inbox: true or false.\n\
         # enabled = true\n\
         # What it shows: \"sender-and-subject\", or \"count\" for only how many new\n\
         # messages came, so nothing can be read on a shared screen.\n\
         # show = \"sender-and-subject\"\n\
         \n\
         [background]\n\
         # Closing the window keeps Sealwax running, so mail still syncs and notifications\n\
         # still come; Quit (Ctrl+Q) stops it. false makes closing the window quit.\n\
         # enabled = true\n\
         \n\
         [reader]\n\
         # The order of a conversation's messages: \"oldest-first\", or \"newest-first\" to show\n\
         # the latest reply at the top.\n\
         # conversation_order = \"oldest-first\"\n\
         # Whom Reply (r, Ctrl+R) answers: \"sender\", or \"all\" to answer everyone the\n\
         # message went to, as Reply All does; Reply to Sender then answers the sender alone.\n\
         # reply = \"sender\"\n\
         \n\
         [compose]\n\
         # The account a new message from All Inboxes is written from, whatever message is\n\
         # selected: the key of one of your accounts, as accounts.toml's key line has it. You\n\
         # can still change From in the message. Without it, the selected message's account.\n\
         # default_account = \"work\"\n\
         \n\
         # Commands the reader's More menu and the palette offer as \"Open With\" and their name\n\
         # (not in the Flatpak). Each is given the path of a file holding the message as the\n\
         # server has it, where \"{{file}}\" is written; it runs without a shell. For each one,\n\
         # copy these three lines without \"# \" at their start:\n\
         # [[open_with]]\n\
         #   name = \"Archive\"\n\
         #   command = [\"my-archiver\", \"--import\", \"{{file}}\"]\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn errors(text: &str) -> Vec<String> {
        Config::parse(text)
            .unwrap_err()
            .into_iter()
            .map(|error| error.to_string())
            .collect()
    }

    #[test]
    fn an_empty_file_is_the_defaults() {
        assert_eq!(Config::parse(""), Ok(Config::default()));
        assert_eq!(Config::parse("# only comments\n"), Ok(Config::default()));
        let defaults = Config::default();
        assert_eq!(defaults.appearance.corner_radius, CornerRadius::Auto);
        assert_eq!(defaults.appearance.chrome_font, ChromeFont::Omarchy);
        assert_eq!(defaults.appearance.reading_font, ReadingFont::Sans);
        assert!(!defaults.appearance.dark_styled_mail);
        assert_eq!(defaults.oauth, OAuth::default());
    }

    #[test]
    fn reads_every_setting() {
        let text = "[appearance]\ncorner_radius = 8\nchrome_font = \"sans\"\n\
                    reading_font = \"mono\"\ndark_styled_mail = true\n\n\
                    [oauth.microsoft]\nclient_id = \" id.example \"\n";
        let config = Config::parse(text).unwrap();
        assert_eq!(
            config.appearance,
            Appearance {
                corner_radius: CornerRadius::Px(8),
                chrome_font: ChromeFont::Sans,
                reading_font: ReadingFont::Mono,
                dark_styled_mail: true,
            }
        );
        assert_eq!(
            config.oauth.microsoft.client_id.as_deref(),
            Some("id.example")
        );
        let config = Config::parse("[oauth.microsoft]\nclient_id = \"\"\n").unwrap();
        assert_eq!(config.oauth.microsoft, OAuthClient::default());
        let config = Config::parse("appearance.corner_radius = \"auto\"\n").unwrap();
        assert_eq!(config.appearance.corner_radius, CornerRadius::Auto);
        let config = Config::parse("[appearance]\ncorner_radius = 0x40\n").unwrap();
        assert_eq!(config.appearance.corner_radius, CornerRadius::Px(64));
    }

    #[test]
    fn mistakes_say_where_they_are() {
        assert_eq!(
            errors("[appearance]\ncorner_radius = 65\n"),
            [
                "line 2, column 17: corner_radius is \"auto\" or a whole number of pixels from 0 \
                 to 64, not 65"
            ]
        );
        assert_eq!(
            errors("[appearance]\ncorner_radius = \"round\"\n"),
            [
                "line 2, column 17: corner_radius is \"auto\" or a whole number of pixels from 0 \
                 to 64, not \"round\""
            ]
        );
        assert_eq!(
            errors("[appearance]\ncorner_radius = -1\n"),
            [
                "line 2, column 17: corner_radius is \"auto\" or a whole number of pixels from 0 \
                 to 64, not -1"
            ]
        );
        assert_eq!(
            errors("[appearance]\nchrome_font = \"serif\"\n"),
            ["line 2, column 15: chrome_font is \"omarchy\" or \"sans\", not \"serif\""]
        );
        assert_eq!(
            errors("[appearance]\nreading_font = true\n"),
            ["line 2, column 16: reading_font is \"sans\" or \"mono\", not a boolean"]
        );
        assert_eq!(
            errors("[appearance]\ncorner_radios = 4\n"),
            [
                "line 2, column 1: unknown setting corner_radios in [appearance]; did you mean \
                 corner_radius?"
            ]
        );
        assert_eq!(
            errors("[apperance]\n"),
            ["line 1, column 2: unknown section apperance; did you mean appearance?"]
        );
        assert_eq!(
            errors("corner_radius = 4\n"),
            ["line 1, column 1: corner_radius belongs in [appearance]; put it under that line"]
        );
        assert_eq!(
            errors("appearance = 3\n"),
            ["line 1, column 14: appearance is a table, like [appearance]"]
        );
        assert_eq!(
            errors("[oauth.yahoo]\n"),
            ["line 1, column 8: unknown provider oauth.yahoo; Sealwax signs in with microsoft"]
        );
        assert_eq!(
            errors("[oauth.microsoft]\nclient_secret = \"x\"\n"),
            [
                "line 2, column 1: unknown setting client_secret in [oauth.microsoft]; \
                 Microsoft's client is public and has none, and no settings file holds a secret"
            ]
        );
        assert_eq!(
            errors("[oauth.microsoft]\nclient_id = 7\n"),
            ["line 2, column 13: client_id takes a string in quotes, not an integer"]
        );
    }

    #[test]
    fn every_mistake_is_listed_in_file_order() {
        let found = errors("zzz = 1\n[appearance]\ncorner_radius = 900\nchrome_font = \"x\"\n");
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found[0].starts_with("line 1, column 1: unknown setting zzz"));
        assert!(found[1].starts_with("line 3,"));
        assert!(found[2].starts_with("line 4,"));
    }

    #[test]
    fn syntax_errors_have_positions() {
        let found = errors("[appearance]\ncorner_radius = \n");
        assert_eq!(found.len(), 1);
        assert!(found[0].starts_with("line 2, column 17:"), "{found:?}");
        let found = errors("[appearance]\nchrome_font = \"unterminated\n");
        assert!(found[0].starts_with("line 2,"), "{found:?}");
        let found = errors("[appearance]\nchrome_font = \"sans\"\nchrome_font = \"sans\"\n");
        assert!(found[0].starts_with("line 3,"), "{found:?}");
    }

    #[test]
    fn language_is_system_or_a_catalog() {
        assert_eq!(Config::default().language, LanguageChoice::System);
        let language = |text: &str| Config::parse(text).unwrap().language;
        assert_eq!(
            language("[appearance]\nlanguage = \"system\"\n"),
            LanguageChoice::System
        );
        assert_eq!(
            language("[appearance]\nlanguage = \"EN\"\n"),
            LanguageChoice::Fixed(Language::English)
        );
        assert_eq!(
            language("[appearance]\nlanguage = \"pseudo\"\n"),
            LanguageChoice::Fixed(Language::Pseudo)
        );
        assert_eq!(
            language("[appearance]\nlanguage = \"nb\"\n"),
            LanguageChoice::Fixed(Language::NorwegianBokmal)
        );
        assert_eq!(
            language("[appearance]\nlanguage = \"zh-CN\"\n"),
            LanguageChoice::Fixed(Language::SimplifiedChinese)
        );
        assert_eq!(
            language("[appearance]\nlanguage = \"fr\"\n"),
            LanguageChoice::Fixed(Language::French)
        );
        assert_eq!(
            errors("[appearance]\nlanguage = \"xx\"\n"),
            [
                "line 2, column 12: language is \"system\", \"en\", \"nb\", \"zh-CN\" or \"fr\", not \"xx\""
            ]
        );
        assert_eq!(
            errors("language = \"en\"\n"),
            ["line 1, column 1: language belongs in [appearance]; put it under that line"]
        );
    }

    #[test]
    fn the_language_dialog_writes_one_line_and_keeps_the_rest() {
        let chosen = LanguageChoice::Fixed(Language::Pseudo);
        // A missing file is the default file with the commented line taken in.
        let written = set_language(None, chosen).unwrap();
        assert!(written.contains("\nlanguage = \"pseudo\"\n"), "{written}");
        assert!(!written.contains("# language ="));
        assert_eq!(Config::parse(&written).unwrap().language, chosen);
        assert_eq!(
            written.lines().count(),
            default_config_file().lines().count()
        );
        // And back: the line is changed where it is.
        let back = set_language(Some(&written), LanguageChoice::System).unwrap();
        assert_eq!(
            Config::parse(&back).unwrap().language,
            LanguageChoice::System
        );
        assert!(back.contains("\nlanguage = \"system\"\n"));
        // A hand-written file keeps its comments and gains the line in [appearance].
        let own =
            "# mine\n[appearance]\ncorner_radius = 4 # round\n\n[storage]\nprefetch_days = 3\n";
        let edited = set_language(Some(own), chosen).unwrap();
        assert!(edited.starts_with("# mine\n[appearance]\ncorner_radius = 4 # round\n"));
        assert!(edited.contains("[storage]\nprefetch_days = 3\n"));
        let config = Config::parse(&edited).unwrap();
        assert_eq!((config.language, config.storage.prefetch_days), (chosen, 3));
        // No [appearance] yet; a dotted key; an inline table.
        for text in [
            "[storage]\nprefetch_days = 3\n",
            "appearance.corner_radius = 2\n",
            "appearance = { corner_radius = 2 }\n",
        ] {
            let edited = set_language(Some(text), chosen).unwrap();
            assert_eq!(Config::parse(&edited).unwrap().language, chosen, "{edited}");
        }
        // A file with mistakes isn't written.
        assert!(set_language(Some("[appearance]\ncorner_radius = 900\n"), chosen).is_err());
        assert!(set_language(Some("[appearance\n"), chosen).is_err());
    }

    #[test]
    fn positions_count_characters() {
        let error = FileError::at("ø = 1\nab", 8, "x");
        assert_eq!((error.line, error.column), (2, 2));
        let error = FileError::at("ø", 1, "inside a character");
        assert_eq!((error.line, error.column), (1, 1));
    }

    #[test]
    fn the_default_file_changes_nothing_and_every_line_is_valid() {
        let file = default_config_file();
        assert_eq!(Config::parse(&file), Ok(Config::default()));
        let uncommented: String = file
            .lines()
            .map(|line| match line.strip_prefix("# ") {
                Some(setting)
                    if setting
                        .split_once(" = ")
                        .is_some_and(|(key, _)| !key.contains(' ')) =>
                {
                    setting
                }
                _ => line,
            })
            .map(|line| format!("{line}\n"))
            .collect();
        let config = Config::parse(&uncommented).unwrap();
        assert_eq!(config.appearance, Appearance::default());
        assert!(config.oauth.microsoft.client_id.is_some());
    }

    #[test]
    fn storage_takes_sizes_with_units_and_days() {
        assert_eq!(Config::default().storage, Storage::default());
        assert_eq!(Storage::default().cache_size, Some(2 * 1024 * 1024 * 1024));
        assert_eq!(Storage::default().prefetch_days, 14);
        let storage = |text: &str| Config::parse(text).unwrap().storage;
        assert_eq!(
            storage("[storage]\ncache_size = \"500 MB\"\nprefetch_days = 0\n"),
            Storage {
                cache_size: Some(500_000_000),
                prefetch_days: 0,
            }
        );
        assert_eq!(
            storage("[storage]\ncache_size = \"1.5GiB\"\n").cache_size,
            Some(1_610_612_736)
        );
        assert_eq!(
            storage("[storage]\ncache_size = \" Unlimited \"\n").cache_size,
            None
        );
        assert_eq!(storage("storage.prefetch_days = 365\n").prefetch_days, 365);
        assert_eq!(
            errors("[storage]\ncache_size = \"50 MiB\"\n"),
            ["line 2, column 14: cache_size is at least 100 MiB, not \"50 MiB\""]
        );
        assert_eq!(
            errors("[storage]\ncache_size = \"lots\"\n"),
            [
                "line 2, column 14: cache_size is a size such as \"2 GiB\" or \"500 MB\", or \
                 \"unlimited\", not \"lots\""
            ]
        );
        assert_eq!(
            errors("[storage]\ncache_size = 2000\n"),
            ["line 2, column 14: cache_size is a size in quotes such as \"2 GiB\", not 2000"]
        );
        assert_eq!(
            errors("[storage]\nprefetch_days = 400\n"),
            ["line 2, column 17: prefetch_days is a whole number of days from 0 to 365, not 400"]
        );
        assert_eq!(
            errors("[storage]\nprefetch_days = -1\n"),
            ["line 2, column 17: prefetch_days is a whole number of days from 0 to 365, not -1"]
        );
        assert_eq!(
            errors("[storage]\nprefech_days = 3\n"),
            [
                "line 2, column 1: unknown setting prefech_days in [storage]; did you mean \
                 prefetch_days?"
            ]
        );
        assert_eq!(
            errors("cache_size = \"1 GiB\"\n"),
            ["line 1, column 1: cache_size belongs in [storage]; put it under that line"]
        );
    }

    #[test]
    fn the_conversation_order() {
        assert_eq!(
            Config::default().reader.conversation_order,
            ConversationOrder::OldestFirst
        );
        let config = Config::parse("[reader]\nconversation_order = \"newest-first\"\n").unwrap();
        assert_eq!(
            config.reader.conversation_order,
            ConversationOrder::NewestFirst
        );
        assert_eq!(
            errors("[reader]\nconversation_order = \"newest\"\n"),
            [
                "line 2, column 22: conversation_order is \"oldest-first\" or \"newest-first\", \
                 not \"newest\""
            ]
        );
        assert_eq!(
            errors("conversation_order = \"newest-first\"\n"),
            ["line 1, column 1: conversation_order belongs in [reader]; put it under that line"]
        );
        assert_eq!(
            errors("[reader]\nconversation_ordr = \"newest-first\"\n"),
            [
                "line 2, column 1: unknown setting conversation_ordr in [reader]; did you mean \
                 conversation_order?"
            ]
        );
    }

    #[test]
    fn the_account_a_new_message_starts_from() {
        assert_eq!(Config::default().compose.default_account, None);
        let config = Config::parse("[compose]\ndefault_account = \"work\"\n").unwrap();
        assert_eq!(
            config.compose.default_account,
            Some(AccountKey::parse("work").unwrap())
        );
        assert_eq!(
            errors("[compose]\ndefault_account = \"Work Mail\"\n"),
            [
                "line 2, column 19: default_account is an account's key, as `key = ...` in its \
                 [[account]] in accounts.toml, not \"Work Mail\""
            ]
        );
        assert_eq!(
            errors("default_account = \"work\"\n"),
            ["line 1, column 1: default_account belongs in [compose]; put it under that line"]
        );
        assert_eq!(
            errors("[compose]\ndefault_acount = \"work\"\n"),
            [
                "line 2, column 1: unknown setting default_acount in [compose]; did you mean \
                 default_account?"
            ]
        );
    }

    #[test]
    fn whom_reply_answers() {
        assert_eq!(Config::default().reader.reply, DefaultReply::Sender);
        let config = Config::parse("[reader]\nreply = \"all\"\n").unwrap();
        assert_eq!(config.reader.reply, DefaultReply::All);
        assert_eq!(
            config.reader.conversation_order,
            ConversationOrder::OldestFirst
        );
        let config = Config::parse("[reader]\nreply = \"sender\"\n").unwrap();
        assert_eq!(config.reader.reply, DefaultReply::Sender);
        assert_eq!(
            errors("[reader]\nreply = \"everyone\"\n"),
            ["line 2, column 9: reply is \"sender\" or \"all\", not \"everyone\""]
        );
        assert_eq!(
            errors("reply = \"all\"\n"),
            ["line 1, column 1: reply belongs in [reader]; put it under that line"]
        );
    }

    #[test]
    fn notifications_and_background_mode() {
        let defaults = Config::default();
        assert!(defaults.notifications.enabled);
        assert_eq!(
            defaults.notifications.content,
            NotificationContent::SenderAndSubject
        );
        assert!(defaults.background.enabled);
        let config = Config::parse(
            "[notifications]\nenabled = false\nshow = \"count\"\n\n[background]\nenabled = false\n",
        )
        .unwrap();
        assert_eq!(
            config.notifications,
            Notifications {
                enabled: false,
                content: NotificationContent::Count,
            }
        );
        assert_eq!(config.background, Background { enabled: false });
        assert_eq!(
            Config::parse("notifications.show = \"sender-and-subject\"\n")
                .unwrap()
                .notifications
                .content,
            NotificationContent::SenderAndSubject
        );
        assert_eq!(
            errors("[notifications]\nshow = \"all\"\n"),
            ["line 2, column 8: show is \"sender-and-subject\" or \"count\", not \"all\""]
        );
        assert_eq!(
            errors("[background]\nenabled = \"yes\"\n"),
            ["line 2, column 11: enabled is true or false, not \"yes\""]
        );
        assert_eq!(
            errors("[background]\nenable = true\n"),
            [
                "line 2, column 1: unknown setting enable in [background]; did you mean \
                 enabled?"
            ]
        );
        assert_eq!(
            errors("[notifications]\nshw = \"count\"\n"),
            ["line 2, column 1: unknown setting shw in [notifications]; did you mean show?"]
        );
        assert_eq!(
            errors("enabled = true\n"),
            [
                "line 1, column 1: enabled belongs in [notifications] or [background]; put it \
                 under that line"
            ]
        );
        assert_eq!(
            errors("[notification]\n"),
            ["line 1, column 2: unknown section notification; did you mean notifications?"]
        );
    }

    #[test]
    fn a_backups_open_with_commands_are_commented_out() {
        assert_eq!(without_open_with(""), None);
        assert_eq!(without_open_with(&default_config_file()), None);
        let text = "# Mine\n[reader]\nreply = \"all\" # yes\n\n# Archive it\n[[open_with]]\nname = \"Archive\"\n\
                    command = [\n  \"my-archiver\",\n  \"{file}\",\n]\n\n[appearance]\ncorner_radius = 4\n\n\
                    [[open_with]]\nname = \"B\"\ncommand = [\"b\", \"{file}\"]";
        let before = Config::parse(text).unwrap();
        assert_eq!(before.open_with.len(), 2);
        let edited = without_open_with(text).unwrap();
        let after = Config::parse(&edited).unwrap();
        assert!(after.open_with.is_empty());
        assert_eq!(
            Config {
                open_with: before.open_with.clone(),
                ..after
            },
            before
        );
        assert!(edited.starts_with("# Mine\n[reader]\nreply = \"all\" # yes\n"));
        // Taking the # away brings them back.
        let (rest, off) = edited.split_once(OPEN_WITH_OFF).unwrap();
        let on: String = off
            .lines()
            .map(|line| format!("{}\n", &line[2..]))
            .collect();
        assert_eq!(Config::parse(&format!("{rest}{on}")).unwrap(), before);
        assert_eq!(without_open_with(&edited), None);

        // Other spellings, with mistakes elsewhere in the file.
        for text in [
            "x = 1\n[[\"open\\u005fwith\"]]\nname = \"A\"\ncommand = [\"a\"]\n",
            "[open_with]\nname = \"A\"\n",
            "open_with = [{ name = \"A\", command = [\"a\"] }]\r\nx = 1\r\n",
            "open_with.name = 1",
        ] {
            let edited = without_open_with(text).unwrap();
            assert!(
                parse_toml(&edited).is_ok_and(|root| !root.get_ref().contains_key("open_with"))
            );
            assert_eq!(
                text.contains("x = 1"),
                edited.lines().any(|line| line == "x = 1")
            );
        }

        // Not TOML: nothing in it applies until the user says so.
        let broken = "[reader\n[[open_with]]\nname = \"A\"\rB\"\n";
        let edited = without_open_with(broken).unwrap();
        assert_eq!(Config::parse(&edited), Ok(Config::default()));
        assert!(edited.contains("\n# [reader\n# [[open_with]]\n"));
    }

    #[test]
    fn open_with_commands_in_the_files_order() {
        assert!(Config::default().open_with.is_empty());
        let config = Config::parse(
            "[[open_with]]\nname = \" Archive \"\ncommand = [\"my-archiver\", \"--import\", \"{file}\"]\n\n\
             [[open_with]]\nname = \"Summarise\"\ncommand = [\"/opt/bin/sum\", \"--in={file}\"]\n",
        )
        .unwrap();
        assert_eq!(
            config.open_with,
            [
                OpenWith {
                    name: "Archive".to_owned(),
                    command: vec!["my-archiver".into(), "--import".into(), "{file}".into()],
                },
                OpenWith {
                    name: "Summarise".to_owned(),
                    command: vec!["/opt/bin/sum".into(), "--in={file}".into()],
                },
            ]
        );
        // Other sections around them are read as before.
        let config = Config::parse(
            "[reader]\nreply = \"all\"\n[[open_with]]\nname = \"A\"\ncommand = [\"a\", \"{file}\"]\n",
        )
        .unwrap();
        assert_eq!(config.reader.reply, DefaultReply::All);
        assert_eq!(config.open_with.len(), 1);
    }

    #[test]
    fn open_with_mistakes_say_where_they_are() {
        assert_eq!(
            errors("[[open_with]]\nname = \"\"\ncommand = [\"a\", \"{file}\"]\n"),
            [
                "line 2, column 8: name can't be empty; it is shown as \"Open With\" and the \
                 name"
            ]
        );
        assert_eq!(
            errors("[[open_with]]\nname = 3\ncommand = [\"a\", \"{file}\"]\n"),
            ["line 2, column 8: name takes a string in quotes, not an integer"]
        );
        assert_eq!(
            errors("[[open_with]]\ncommand = [\"a\", \"{file}\"]\n"),
            ["line 1, column 1: [[open_with]] needs a name, such as name = \"Archive\""]
        );
        assert_eq!(
            errors("[[open_with]]\nname = \"A\"\n"),
            [
                "line 1, column 1: [[open_with]] needs a command, such as command = \
                 [\"my-archiver\", \"{file}\"]"
            ]
        );
        assert_eq!(
            errors("[[open_with]]\nname = \"A\"\ncommand = []\n"),
            [
                "line 3, column 11: command needs at least the program, such as \
                 [\"my-archiver\", \"{file}\"]"
            ]
        );
        assert_eq!(
            errors("[[open_with]]\nname = \"A\"\ncommand = [\"my-archiver\", \"--import\"]\n"),
            [
                "line 3, column 11: command has no \"{file}\"; put it where the message's path \
                 goes, such as [\"my-archiver\", \"{file}\"]"
            ]
        );
        assert_eq!(
            errors("[[open_with]]\nname = \"A\"\ncommand = \"my-archiver {file}\"\n"),
            [
                "line 3, column 11: command is a list with each argument in its own quotes, such \
                 as [\"my-archiver\", \"--import\", \"{file}\"]; Sealwax runs it without a \
                 shell, so it never splits a line into arguments"
            ]
        );
        assert_eq!(
            errors("[[open_with]]\nname = \"A\"\ncommand = [\"a\", 7, \"{file}\"]\n"),
            ["line 3, column 17: each item of command is a string in quotes, not an integer"]
        );
        assert_eq!(
            errors("[[open_with]]\nname = \"A\"\ncommand = [\"\", \"{file}\"]\n"),
            [
                "line 3, column 12: command's first item is the program, and it can't be \
                 empty"
            ]
        );
        assert_eq!(
            errors("[[open_with]]\nname = \"A\"\ncommand = [\"{file}\"]\n"),
            [
                "line 3, column 12: command's first item is the program; put \"{file}\" in a \
                 later item"
            ]
        );
        assert_eq!(
            errors("[[open_with]]\nname = \"A\"\ncomand = [\"a\", \"{file}\"]\n"),
            [
                "line 3, column 1: unknown setting comand in [[open_with]]; did you mean \
                 command?",
                "line 1, column 1: [[open_with]] needs a command, such as command = \
                 [\"my-archiver\", \"{file}\"]"
            ]
        );
        assert_eq!(
            errors("open_with = [\"a\", \"{file}\"]\n"),
            ["line 1, column 13: open_with is written as [[open_with]] tables, one per command"]
        );
        assert_eq!(
            errors("[open_with]\nname = \"A\"\n"),
            ["line 1, column 1: open_with is written as [[open_with]] tables, one per command"]
        );
        assert_eq!(
            errors("command = [\"a\", \"{file}\"]\n"),
            [
                "line 1, column 1: command belongs in an [[open_with]] table; put it under that \
                 line"
            ]
        );
        assert_eq!(
            errors("[[open-with]]\n"),
            ["line 1, column 3: unknown section open-with; did you mean open_with?"]
        );
    }

    #[test]
    fn each_open_with_has_its_own_name_and_there_are_at_most_nine() {
        let entry = |name: &str| {
            format!("[[open_with]]\nname = \"{name}\"\ncommand = [\"a\", \"{{file}}\"]\n")
        };
        let found = errors(&format!("{}{}", entry("Archive"), entry(" archive ")));
        assert_eq!(
            found,
            [
                "line 4, column 1: another [[open_with]] is named \"archive\"; give each one its \
                 own name"
            ]
        );
        let nine: String = (1..=open_with::MAX_ENTRIES)
            .map(|number| entry(&format!("Tool {number}")))
            .collect();
        assert_eq!(Config::parse(&nine).unwrap().open_with.len(), 9);
        let found = errors(&format!("{nine}{}", entry("Tool 10")));
        assert_eq!(
            found,
            ["line 28, column 1: Sealwax offers at most 9 [[open_with]] commands"]
        );
    }

    #[test]
    fn sizes_read_decimal_and_binary_units() {
        assert_eq!(size("2 GiB"), Some(2 * GIB));
        assert_eq!(size("2GB"), Some(2_000_000_000));
        assert_eq!(size("100 mib"), Some(100 * MIB));
        assert_eq!(size("0.5 KB"), Some(500));
        assert_eq!(size("12 B"), Some(12));
        assert_eq!(size("1 TiB"), Some(1024 * GIB));
        for bad in ["", "GiB", "2", "2 GiBs", "1e9 B", "-1 MB", "1..2 MB"] {
            assert_eq!(size(bad), None, "{bad}");
        }
    }
}
