//! What the words of a refused login say about trying the same login again, for the servers
//! that name no reason in a response code. IMAP, POP3 and SMTP share it.

/// Why a login may work later as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Passing {
    /// Too many logins or connections: the server wants a pause.
    Limit,
    /// A fault on the server's side.
    Fault,
}

/// Words that blame the login itself. They win over the others, so a login the server did
/// refuse is never tried again because its reply also says "try again later".
const BLAMED: &[&str] = &["invalid", "incorrect", "wrong"];
const LIMIT: &[&str] = &[
    "too many",
    "rate limit",
    "number of connections",
    "connection limit",
];
const FAULT: &[&str] = &[
    "try again later",
    "temporar",
    "unavailable",
    "internal error",
    "server error",
];

/// Whether `text` (lower case) names a passing problem, not the username or password.
pub(crate) fn passing(text: &str) -> Option<Passing> {
    let has = |needles: &[&str]| needles.iter().any(|needle| text.contains(needle));
    if has(BLAMED) {
        None
    } else if has(LIMIT) {
        Some(Passing::Limit)
    } else if has(FAULT) {
        Some(Passing::Fault)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passing_problems_are_told_from_a_refused_login() {
        for (text, expected) in [
            (
                "too many simultaneous connections. (failure)",
                Some(Passing::Limit),
            ),
            ("login rate limit hit", Some(Passing::Limit)),
            (
                "maximum number of connections from user+ip exceeded",
                Some(Passing::Limit),
            ),
            ("too many logins, try again later", Some(Passing::Limit)),
            ("temporary authentication failure", Some(Passing::Fault)),
            ("server unavailable. 15", Some(Passing::Fault)),
            ("internal error occurred", Some(Passing::Fault)),
            ("authentication failed", None),
            ("login failed, please try again", None),
            ("invalid login or password, try again later", None),
            ("wrong password given too many times", None),
            ("", None),
        ] {
            assert_eq!(passing(text), expected, "{text}");
        }
    }
}
