//! Sync policy (ML-041, ML-043): which folders the engine keeps current by itself, how far back
//! a folder's first sync reaches, and the state a failure leaves an account in (ML-048). Pure
//! functions; the engine applies them.

use crate::account::LoginFailure;
use crate::model::FolderRole;

/// What the account pass does with a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    /// Kept current: first sync, then a pass whenever STATUS shows a change.
    Sync,
    /// Only the server's STATUS counts, until the user opens it.
    Counts,
    /// Nothing: the folder can't hold messages.
    Skip,
}

/// What the policy knows about a folder.
#[derive(Clone, Copy, Debug)]
pub struct Facts<'a> {
    pub role: FolderRole,
    /// LIST attributes as the server sent them.
    pub attributes: &'a [String],
    pub selectable: bool,
    /// The folder was synced before (it has a UIDVALIDITY), for example because the user opened
    /// it.
    pub synced_before: bool,
}

/// The roles that sync without being opened.
pub const SYNCED_ROLES: [FolderRole; 6] = [
    FolderRole::Inbox,
    FolderRole::Sent,
    FolderRole::Drafts,
    FolderRole::Archive,
    FolderRole::Junk,
    FolderRole::Trash,
];

/// INBOX and the role folders sync by themselves, and so does every folder synced before
/// (opened by the user once). Other folders show their STATUS counts until opened. A folder with
/// `\All` (Gmail's All Mail, which holds every other folder's messages again) never syncs by
/// itself, even after it was opened.
pub fn plan(facts: Facts<'_>) -> Plan {
    let all = facts.role == FolderRole::All
        || facts
            .attributes
            .iter()
            .any(|attribute| attribute.eq_ignore_ascii_case("\\All"));
    if !facts.selectable {
        Plan::Skip
    } else if all {
        Plan::Counts
    } else if SYNCED_ROLES.contains(&facts.role) || facts.synced_before {
        Plan::Sync
    } else {
        Plan::Counts
    }
}

/// How far back a folder's first sync reaches (ML-043). The first sync keeps the newest
/// messages, UID-contiguous from a floor up: everything that arrived within `days`, capped at
/// `max` messages, and at least `min` however old, so a folder with little recent mail isn't
/// empty. Older mail loads on request, `older` messages at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub days: u32,
    pub max: u32,
    pub min: u32,
}

impl Window {
    /// The proposal: 90 days, at most 5,000 and at least 200 messages per folder.
    pub const DEFAULT: Window = Window {
        days: 90,
        max: 5_000,
        min: 200,
    };

    /// No limit: the whole folder.
    pub const ALL: Window = Window {
        days: u32::MAX,
        max: u32::MAX,
        min: u32::MAX,
    };

    /// Keeps every one of `count` messages whatever their age.
    pub fn keeps_all(self, count: usize) -> bool {
        self.min as usize >= count
    }

    /// The oldest UID worth asking SEARCH SINCE about: the `max`-th newest.
    pub fn cap(self, uids: &[u32]) -> Option<u32> {
        let keep = (self.max as usize).min(uids.len());
        uids.len()
            .checked_sub(keep)
            .and_then(|first| uids.get(first))
            .copied()
    }

    /// Where the window starts (Unix seconds), counted back from `now`.
    pub fn since(self, now: i64) -> i64 {
        now.saturating_sub(i64::from(self.days).saturating_mul(86_400))
    }

    /// The lowest UID to keep. `uids` are the folder's UIDs below `top` in ascending order, and
    /// `first_recent` the lowest of them that arrived within `days`. Everything from it up is
    /// kept, then the count is held between `min` and `max`. An empty folder's floor is `top`.
    pub fn floor(self, uids: &[u32], first_recent: Option<u32>, top: u32) -> u32 {
        let total = uids.len();
        let recent =
            first_recent.map_or(0, |first| total - uids.partition_point(|&uid| uid < first));
        let keep = recent
            .min(self.max as usize)
            .max(self.min as usize)
            .min(total);
        match keep {
            0 => top,
            keep => uids[total - keep],
        }
    }
}

impl Default for Window {
    fn default() -> Self {
        Window::DEFAULT
    }
}

/// Older messages fetched per `LoadOlder` (the proposal).
pub const OLDER_BATCH: u32 = 200;

/// Older messages fetched per step of Load Older Mail… (issue #59, ADR-035): larger than a
/// scroll's batch, small enough that other work on the connection waits only one step.
pub const OLDER_TO_BATCH: u32 = 500;

/// How far back an account's mail reaches (issue #59, ADR-035): `first_sync` in
/// `accounts.toml`. A folder's first sync keeps this much; the longer choices also bring the
/// older mail into folders synced before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FirstSync {
    /// [`Window::DEFAULT`]: 90 days, 200 to 5,000 messages per folder.
    #[default]
    Recent,
    /// A year's mail, however much, and at least 200 messages.
    Year,
    /// Everything the server has.
    All,
}

impl FirstSync {
    pub const ALL: [FirstSync; 3] = [FirstSync::Recent, FirstSync::Year, FirstSync::All];

    /// The first-sync window.
    pub const fn window(self) -> Window {
        match self {
            FirstSync::Recent => Window::DEFAULT,
            FirstSync::Year => Window {
                days: 365,
                max: u32::MAX,
                min: Window::DEFAULT.min,
            },
            FirstSync::All => Window::ALL,
        }
    }

    /// How far back the folders synced before are filled in, counting back from `now` (Unix
    /// seconds): `None` for the default, which leaves them as they are.
    pub fn reach(self, now: i64) -> Option<OlderTo> {
        match self {
            FirstSync::Recent => None,
            FirstSync::Year => Some(OlderTo::Since(self.window().since(now))),
            FirstSync::All => Some(OlderTo::All),
        }
    }

    /// The value in `accounts.toml`.
    pub const fn name(self) -> &'static str {
        match self {
            FirstSync::Recent => "90 days",
            FirstSync::Year => "1 year",
            FirstSync::All => "all",
        }
    }

    /// A value from `accounts.toml`: the names, case and spaces aside.
    pub fn from_name(name: &str) -> Option<Self> {
        let squeezed: String = name
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|choice| choice.name() == squeezed)
    }
}

/// How far back Load Older Mail… goes (issue #59, ADR-035).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OlderTo {
    /// Everything that arrived from this moment on (Unix seconds; the server compares dates
    /// only, in its own time zone).
    Since(i64),
    /// The whole folder.
    All,
}

impl OlderTo {
    /// Whether this reaches at least as far back as `other`.
    pub fn covers(self, other: OlderTo) -> bool {
        match (self, other) {
            (OlderTo::All, _) => true,
            (OlderTo::Since(_), OlderTo::All) => false,
            (OlderTo::Since(mine), OlderTo::Since(theirs)) => mine <= theirs,
        }
    }
}

/// Where an account's sync stands (ML-048).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncStatus {
    /// Logging in, or a pass is running.
    Syncing,
    /// The last pass finished: the account matches the server and waits for changes.
    Synced,
    /// The account is connected, but a folder of it keeps failing to sync; the others go on.
    Partial,
    /// The server can't be reached; the engine tries again by itself.
    Offline(LoginFailure),
    /// The server refused the account's password or token: the user types a password again or
    /// signs in again.
    NeedsSignIn(LoginFailure),
    /// The server's certificate no longer verifies.
    CertificateChanged,
    /// The server says the mailbox is full.
    QuotaFull,
}

impl SyncStatus {
    /// The state a failed login or sync leaves an account in.
    pub fn from_failure(failure: LoginFailure) -> Self {
        match failure {
            LoginFailure::WrongPassword
            | LoginFailure::AppPasswordRequired
            | LoginFailure::ImapDisabled
            | LoginFailure::SmtpAuthDisabled
            | LoginFailure::OAuthRequired
            | LoginFailure::SignInDeclined
            | LoginFailure::ServerNotMicrosoft => SyncStatus::NeedsSignIn(failure),
            LoginFailure::Certificate => SyncStatus::CertificateChanged,
            LoginFailure::NoTls
            | LoginFailure::Unreachable
            | LoginFailure::Timeout
            | LoginFailure::NoUidl
            | LoginFailure::Busy
            | LoginFailure::Keyring
            | LoginFailure::Other => SyncStatus::Offline(failure),
        }
    }

    /// The failure behind a failed state.
    pub fn failure(self) -> Option<LoginFailure> {
        match self {
            SyncStatus::Offline(failure) | SyncStatus::NeedsSignIn(failure) => Some(failure),
            SyncStatus::CertificateChanged => Some(LoginFailure::Certificate),
            SyncStatus::Syncing
            | SyncStatus::Synced
            | SyncStatus::Partial
            | SyncStatus::QuotaFull => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(role: FolderRole, attributes: &[String], synced_before: bool) -> Facts<'_> {
        Facts {
            role,
            attributes,
            selectable: true,
            synced_before,
        }
    }

    #[test]
    fn role_folders_and_folders_synced_before_sync_by_themselves() {
        for role in SYNCED_ROLES {
            assert_eq!(plan(facts(role, &[], false)), Plan::Sync, "{role:?}");
        }
        assert_eq!(plan(facts(FolderRole::Other, &[], false)), Plan::Counts);
        assert_eq!(plan(facts(FolderRole::Other, &[], true)), Plan::Sync);
        let flagged = ["\\Flagged".to_owned()];
        assert_eq!(
            plan(facts(FolderRole::Other, &flagged, false)),
            Plan::Counts
        );
    }

    #[test]
    fn all_mail_never_syncs_by_itself_and_containers_never() {
        assert_eq!(plan(facts(FolderRole::All, &[], true)), Plan::Counts);
        let all = ["\\HasNoChildren".to_owned(), "\\ALL".to_owned()];
        assert_eq!(plan(facts(FolderRole::Archive, &all, true)), Plan::Counts);
        let container = Facts {
            selectable: false,
            ..facts(FolderRole::Inbox, &[], true)
        };
        assert_eq!(plan(container), Plan::Skip);
    }

    #[test]
    fn the_window_keeps_recent_mail_between_min_and_max() {
        let window = Window {
            days: 90,
            max: 5,
            min: 2,
        };
        let uids = [3, 4, 7, 8, 9, 12, 15, 20];
        assert_eq!(window.floor(&uids, Some(8), 21), 8, "recent mail: 8 and up");
        assert_eq!(
            window.floor(&uids, Some(4), 21),
            8,
            "capped at the 5 newest"
        );
        assert_eq!(window.floor(&uids, Some(20), 21), 15, "at least 2");
        assert_eq!(
            window.floor(&uids, None, 21),
            15,
            "nothing recent: the 2 newest"
        );
        assert_eq!(
            window.floor(&uids, Some(10), 21),
            12,
            "UID-contiguous from the first"
        );
        assert_eq!(window.floor(&[], None, 21), 21, "an empty folder");
        assert_eq!(window.floor(&[5], None, 6), 5);
        assert_eq!(window.cap(&uids), Some(8));
        assert_eq!(window.cap(&[]), None);
    }

    #[test]
    fn the_whole_folder_and_the_default() {
        let uids: Vec<u32> = (1..=10_000).collect();
        assert!(Window::ALL.keeps_all(uids.len()));
        assert_eq!(Window::ALL.floor(&uids, None, 10_001), 1);
        assert!(Window::ALL.since(1_790_000_000) < 0);
        assert!(!Window::DEFAULT.keeps_all(uids.len()));
        assert!(Window::DEFAULT.keeps_all(200));
        assert_eq!(Window::DEFAULT.floor(&uids, Some(1), 10_001), 5_001);
        assert_eq!(Window::DEFAULT.floor(&uids, None, 10_001), 9_801);
        assert_eq!(Window::DEFAULT.since(90 * 86_400 + 5), 5);
        assert_eq!(Window::default(), Window::DEFAULT);
    }

    #[test]
    fn first_sync_choices_and_their_reach() {
        assert_eq!(FirstSync::default(), FirstSync::Recent);
        assert_eq!(FirstSync::Recent.window(), Window::DEFAULT);
        assert_eq!(FirstSync::All.window(), Window::ALL);
        let year = FirstSync::Year.window();
        assert_eq!((year.days, year.max, year.min), (365, u32::MAX, 200));
        let now = 1_790_000_000;
        assert_eq!(FirstSync::Recent.reach(now), None);
        assert_eq!(
            FirstSync::Year.reach(now),
            Some(OlderTo::Since(now - 365 * 86_400))
        );
        assert_eq!(FirstSync::All.reach(now), Some(OlderTo::All));
        for choice in FirstSync::ALL {
            assert_eq!(FirstSync::from_name(choice.name()), Some(choice));
        }
        assert_eq!(FirstSync::from_name(" 1   Year "), Some(FirstSync::Year));
        assert_eq!(FirstSync::from_name("ALL"), Some(FirstSync::All));
        assert_eq!(FirstSync::from_name("2 years"), None);
        assert_eq!(FirstSync::from_name(""), None);
    }

    #[test]
    fn older_to_covers_what_reaches_less_far() {
        assert!(OlderTo::All.covers(OlderTo::All));
        assert!(OlderTo::All.covers(OlderTo::Since(5)));
        assert!(!OlderTo::Since(5).covers(OlderTo::All));
        assert!(OlderTo::Since(5).covers(OlderTo::Since(5)));
        assert!(OlderTo::Since(5).covers(OlderTo::Since(9)));
        assert!(!OlderTo::Since(9).covers(OlderTo::Since(5)));
    }

    #[test]
    fn a_failure_leaves_the_state_the_user_can_act_on() {
        assert_eq!(
            SyncStatus::from_failure(LoginFailure::WrongPassword),
            SyncStatus::NeedsSignIn(LoginFailure::WrongPassword)
        );
        assert_eq!(
            SyncStatus::from_failure(LoginFailure::Certificate),
            SyncStatus::CertificateChanged
        );
        assert_eq!(
            SyncStatus::from_failure(LoginFailure::Timeout),
            SyncStatus::Offline(LoginFailure::Timeout)
        );
        assert_eq!(
            SyncStatus::CertificateChanged.failure(),
            Some(LoginFailure::Certificate)
        );
        assert_eq!(SyncStatus::QuotaFull.failure(), None);
        assert_eq!(SyncStatus::Partial.failure(), None);
    }
}
