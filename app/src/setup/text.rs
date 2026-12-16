//! What the assistant says (PRD A3, DESIGN.md "Setup assistant"): a plain message for every
//! outcome that says what to do next, and the lines that describe detected settings. Only
//! the screen shows these; nothing here is logged.

use super::form::security_name;
use sealwax_domain::account::{
    CertificatePin, DetectSource, DetectedSettings, Detection, Endpoint, HelpLink, LoginError,
    LoginFailure, Protocol, UnsupportedReason, UsernameForm, is_loopback,
};
use sealwax_engine::api::AccountError;

/// How a notice looks: a problem to fix, or information.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    Problem,
    Info,
}

/// The assistant's alert: a heading, what to do next, and the provider's page when it helps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Notice {
    pub tone: Tone,
    pub title: String,
    pub body: String,
    pub link: Option<HelpLink>,
}

impl Notice {
    fn problem(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            tone: Tone::Problem,
            title: title.into(),
            body: body.into(),
            link: None,
        }
    }

    fn with_link(mut self, link: Option<&HelpLink>) -> Self {
        self.link = link.cloned();
        self
    }
}

/// What the failure message can name: the provider, the servers tried and its help pages.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Context<'a> {
    pub provider: Option<&'a str>,
    /// The incoming server tried: IMAP's, or POP3's (M8).
    pub incoming: &'a Endpoint,
    pub smtp: &'a Endpoint,
    pub app_password: Option<&'a HelpLink>,
    pub enable_imap: Option<&'a HelpLink>,
}

fn server(protocol: Protocol) -> String {
    match protocol {
        Protocol::Imap => tr!("setup-server-imap"),
        Protocol::Smtp => tr!("setup-server-smtp"),
        Protocol::Pop3 => tr!("setup-server-pop3"),
    }
}

/// The provider's name, or the words for an unnamed one at the start of a sentence.
fn provider_or_this(provider: Option<&str>) -> String {
    provider.map_or_else(|| tr!("setup-this-provider"), str::to_owned)
}

/// The provider's name, or the words for an unnamed one in the middle of a sentence.
fn provider_or_yours(provider: Option<&str>) -> String {
    provider.map_or_else(|| tr!("setup-your-provider"), str::to_owned)
}

/// Why a login failed and what to do about it.
pub(crate) fn login_failure(error: &LoginError, context: &Context) -> Notice {
    let endpoint = match error.protocol {
        Protocol::Imap | Protocol::Pop3 => context.incoming,
        Protocol::Smtp => context.smtp,
    };
    let (host, port) = (endpoint.host.as_str(), endpoint.port.to_string());
    let server = server(error.protocol);
    match error.failure {
        LoginFailure::WrongPassword => match context.app_password {
            Some(link) => Notice::problem(
                tr!("setup-wrong-login-title"),
                tr!(
                    "setup-wrong-login-app-password",
                    server = server,
                    provider = provider_or_this(context.provider)
                ),
            )
            .with_link(Some(link)),
            None => Notice::problem(
                tr!("setup-wrong-login-title"),
                tr!("setup-wrong-login", server = server),
            ),
        },
        LoginFailure::AppPasswordRequired => Notice::problem(
            tr!("setup-app-password-required-title"),
            tr!(
                "setup-app-password-required",
                provider = provider_or_this(context.provider)
            ),
        )
        .with_link(context.app_password),
        LoginFailure::ImapDisabled if error.protocol == Protocol::Pop3 => Notice::problem(
            tr!("setup-pop3-off-title"),
            tr!(
                "setup-pop3-off",
                provider = provider_or_yours(context.provider)
            ),
        ),
        LoginFailure::ImapDisabled => Notice::problem(
            tr!("setup-imap-off-title"),
            tr!(
                "setup-imap-off",
                provider = provider_or_yours(context.provider)
            ),
        )
        .with_link(context.enable_imap),
        LoginFailure::SmtpAuthDisabled => Notice::problem(
            tr!("setup-smtp-off-title"),
            tr!("setup-smtp-off", server = server),
        ),
        LoginFailure::OAuthRequired => Notice::problem(
            tr!("setup-oauth-only-title"),
            tr!("setup-oauth-only", server = server),
        ),
        LoginFailure::ServerNotMicrosoft => not_microsoft(&server),
        LoginFailure::SignInDeclined => {
            Notice::problem(tr!("setup-declined-title"), tr!("setup-declined"))
        }
        LoginFailure::NoTls => Notice::problem(
            tr!("setup-no-tls-title"),
            tr!("setup-no-tls", host = host, port = port),
        ),
        LoginFailure::Certificate if is_loopback(host) => Notice::problem(
            tr!("setup-cert-title"),
            tr!("setup-cert-loopback", host = host),
        ),
        LoginFailure::Certificate => {
            Notice::problem(tr!("setup-cert-title"), tr!("setup-cert", host = host))
        }
        LoginFailure::Unreachable => Notice::problem(
            tr!("setup-unreachable-title"),
            tr!("setup-unreachable", host = host, port = port),
        ),
        LoginFailure::Timeout => Notice::problem(
            tr!("setup-timeout-title"),
            tr!("setup-timeout", host = host),
        ),
        LoginFailure::NoUidl => Notice::problem(
            tr!("setup-no-uidl-title"),
            tr!("setup-no-uidl", server = server),
        ),
        LoginFailure::Busy => {
            Notice::problem(tr!("setup-busy-title"), tr!("setup-busy", server = server))
        }
        LoginFailure::Keyring => Notice::problem(tr!("setup-keyring-title"), tr!("setup-keyring")),
        // RFC 2449's IN-USE: a POP3 mailbox takes one session at a time.
        LoginFailure::Other if error.protocol == Protocol::Pop3 => Notice::problem(
            tr!("setup-refused-title"),
            tr!("setup-refused-pop3", server = server),
        ),
        LoginFailure::Other => Notice::problem(
            tr!("setup-refused-title"),
            tr!("setup-refused", server = server),
        ),
    }
}

/// A Microsoft account saved with a server that isn't Microsoft's (before 1.0.3): only adding it
/// again helps, since signing in again checks the same servers.
fn not_microsoft(server: &str) -> Notice {
    Notice::problem(
        tr!("setup-not-microsoft-title"),
        tr!("setup-not-microsoft", server = server),
    )
}

/// Why a browser sign-in (ML-032) failed and what to do about it: each ends in signing in
/// again, which the step's button does, except a server that isn't Microsoft's. `provider` names the account's provider
/// ("Outlook.com") when detection knew it.
pub(crate) fn sign_in_failure(error: &LoginError, provider: Option<&str>) -> Notice {
    let server = server(error.protocol);
    match error.failure {
        LoginFailure::SignInDeclined => {
            Notice::problem(tr!("setup-declined-title"), tr!("setup-declined"))
        }
        LoginFailure::ServerNotMicrosoft => not_microsoft(&server),
        LoginFailure::Timeout => Notice::problem(
            tr!("setup-signin-timeout-title"),
            tr!("setup-signin-timeout"),
        ),
        LoginFailure::WrongPassword => Notice::problem(
            tr!("setup-signin-not-accepted-title"),
            tr!("setup-signin-not-accepted", server = server),
        ),
        LoginFailure::OAuthRequired | LoginFailure::AppPasswordRequired => Notice::problem(
            tr!("setup-signin-refused-title"),
            tr!("setup-signin-refused", server = server),
        ),
        LoginFailure::ImapDisabled => Notice::problem(
            tr!("setup-imap-off-title"),
            tr!(
                "setup-signin-imap-off",
                provider = provider.unwrap_or("Outlook.com")
            ),
        ),
        LoginFailure::SmtpAuthDisabled => Notice::problem(
            tr!("setup-smtp-off-title"),
            tr!("setup-signin-smtp-off", server = server),
        ),
        LoginFailure::Unreachable => Notice::problem(
            tr!("setup-signin-unreachable-title"),
            tr!("setup-signin-unreachable"),
        ),
        LoginFailure::NoTls => Notice::problem(
            tr!("setup-no-tls-title"),
            tr!("setup-signin-no-tls", server = server),
        ),
        LoginFailure::Certificate => Notice::problem(
            tr!("setup-cert-title"),
            tr!("setup-signin-cert", server = server),
        ),
        LoginFailure::Keyring => Notice::problem(
            tr!("setup-signin-keyring-title"),
            tr!("setup-signin-keyring"),
        ),
        LoginFailure::Other | LoginFailure::NoUidl | LoginFailure::Busy => Notice::problem(
            tr!("setup-signin-failed-title"),
            tr!("setup-signin-failed", server = server),
        ),
    }
}

/// The Microsoft account signed in with isn't the address typed (issue #2): which to send from.
pub(crate) fn identity_title() -> String {
    tr!("setup-identity-title")
}

pub(crate) fn identity_body(signed_in: &str, typed: &str) -> String {
    tr!("setup-identity-body", signed_in = signed_in, typed = typed)
}

pub(crate) fn send_from(address: &str) -> String {
    tr!("setup-send-from", address = address)
}

pub(crate) fn keep_address(address: &str) -> String {
    tr!("setup-keep-address", address = address)
}

/// The note under "Waiting for the browser…" once a Microsoft sign-in has waited a minute: an
/// organization that doesn't let its users approve an unverified app leaves its own page open,
/// and the browser never comes back.
pub(crate) fn still_waiting() -> String {
    tr!("setup-still-waiting")
}

/// The note in the Microsoft step while no client ID is in use (ADR-008).
pub(crate) fn microsoft_unavailable() -> String {
    tr!("setup-microsoft-unavailable")
}

/// How to make it available.
pub(crate) fn microsoft_client_id_hint() -> String {
    tr!("setup-microsoft-client-id-hint")
}

/// The note under the manual step's "Incoming mail" while POP3 is chosen (M8): where its mail
/// goes, and that the server keeps it unless `accounts.toml` says otherwise.
pub(crate) fn pop3_note() -> String {
    tr!("setup-pop3-note")
}

/// The toast after an account signed in again.
pub(crate) fn signed_in_again(name: &str) -> String {
    tr!("setup-signed-in-again", name = name)
}

/// Why a password typed again (ML-048) was refused and what to do next. Only the password can
/// be changed on this step, so nothing points at the server settings.
pub(crate) fn password_again_failure(error: &LoginError, context: &Context) -> Notice {
    let endpoint = match error.protocol {
        Protocol::Imap | Protocol::Pop3 => context.incoming,
        Protocol::Smtp => context.smtp,
    };
    let (host, port) = (endpoint.host.as_str(), endpoint.port.to_string());
    let server = server(error.protocol);
    match error.failure {
        LoginFailure::WrongPassword => match context.app_password {
            Some(link) => Notice::problem(
                tr!("setup-wrong-password-title"),
                tr!(
                    "setup-wrong-password-app-password",
                    server = server,
                    provider = provider_or_this(context.provider)
                ),
            )
            .with_link(Some(link)),
            None => Notice::problem(
                tr!("setup-wrong-password-title"),
                tr!("setup-wrong-password", server = server),
            ),
        },
        LoginFailure::OAuthRequired => Notice::problem(
            tr!("setup-oauth-only-title"),
            tr!("setup-oauth-only-again", server = server),
        ),
        LoginFailure::NoTls => Notice::problem(
            tr!("setup-no-tls-title"),
            tr!("setup-again-no-tls", host = host, port = port),
        ),
        LoginFailure::Certificate => Notice::problem(
            tr!("setup-cert-title"),
            tr!("setup-again-cert", host = host),
        ),
        LoginFailure::Unreachable => Notice::problem(
            tr!("setup-unreachable-title"),
            tr!("setup-again-unreachable", host = host, port = port),
        ),
        LoginFailure::Other => Notice::problem(
            tr!("setup-password-not-saved-title"),
            tr!("setup-password-not-saved", server = server),
        ),
        LoginFailure::AppPasswordRequired
        | LoginFailure::ImapDisabled
        | LoginFailure::SmtpAuthDisabled
        | LoginFailure::SignInDeclined
        | LoginFailure::ServerNotMicrosoft
        | LoginFailure::Timeout
        | LoginFailure::NoUidl
        | LoginFailure::Busy
        | LoginFailure::Keyring => login_failure(error, context),
    }
}

/// The toast after a password typed again worked.
pub(crate) fn password_accepted(name: &str) -> String {
    tr!("setup-password-accepted", name = name)
}

/// What detection's dead ends say; `None` for settings that were found.
pub(crate) fn detection(detection: &Detection, domain: &str) -> Option<Notice> {
    Some(match detection {
        Detection::Found(_) => return None,
        Detection::Unsupported {
            provider,
            reason: UnsupportedReason::NoImap,
        } => Notice::problem(
            tr!("setup-unsupported-title", provider = provider.as_str()),
            tr!("setup-unsupported", provider = provider.as_str()),
        ),
        Detection::NoMail => Notice::problem(
            tr!("setup-no-mail-title", domain = domain),
            tr!("setup-no-mail"),
        ),
        Detection::NotFound => Notice {
            tone: Tone::Info,
            title: tr!("setup-not-found-title", domain = domain),
            body: tr!("setup-not-found"),
            link: None,
        },
    })
}

/// The engine isn't attached (or stopped).
pub(crate) fn not_connected() -> Notice {
    Notice::problem(tr!("setup-no-engine-title"), tr!("setup-no-engine"))
}

/// Why saving a checked account failed.
/// Why saving or removing an account failed, as a phrase after "Couldn't remove …: ".
pub(crate) fn account_error_reason(error: &AccountError) -> String {
    match error {
        AccountError::Keyring => tr!("setup-account-why-keyring"),
        AccountError::SettingsFile => tr!("setup-account-why-settings-file"),
        AccountError::Store => tr!("setup-account-why-store"),
        AccountError::Exists => tr!("setup-account-why-exists"),
        AccountError::Missing => tr!("setup-account-why-missing"),
        AccountError::SignInExpired => tr!("setup-account-why-sign-in-expired"),
    }
}

pub(crate) fn account_error(error: &AccountError) -> Notice {
    match error {
        AccountError::Keyring => Notice::problem(tr!("setup-keyring-title"), tr!("setup-keyring")),
        AccountError::SettingsFile => {
            Notice::problem(tr!("setup-save-failed-title"), tr!("setup-settings-file"))
        }
        AccountError::Store => Notice::problem(tr!("setup-save-failed-title"), tr!("setup-store")),
        AccountError::Exists => Notice::problem(tr!("setup-exists-title"), tr!("setup-exists")),
        AccountError::Missing => {
            Notice::problem(tr!("setup-save-failed-title"), tr!("setup-save-missing"))
        }
        AccountError::SignInExpired => {
            Notice::problem(tr!("setup-expired-title"), tr!("setup-expired"))
        }
    }
}

/// A source in the list the assistant shows while it looks.
pub(crate) fn source(source: DetectSource, domain: &str) -> String {
    match source {
        DetectSource::Preset => tr!("setup-source-preset"),
        DetectSource::Autoconfig => tr!("setup-source-autoconfig", domain = domain),
        DetectSource::Ispdb => tr!("setup-source-ispdb"),
        DetectSource::Mx => tr!("setup-source-mx"),
        DetectSource::Srv => tr!("setup-source-srv"),
        DetectSource::Probe => tr!("setup-source-probe"),
    }
}

/// `IMAP mail.example.test · 993 · TLS`, as the mock writes found settings.
pub(crate) fn endpoint(protocol: Protocol, endpoint: &Endpoint) -> String {
    let name = match protocol {
        Protocol::Imap => "IMAP",
        Protocol::Smtp => "SMTP",
        Protocol::Pop3 => "POP3",
    };
    format!(
        "{name} {} · {} · {}",
        endpoint.host,
        endpoint.port,
        security_name(endpoint.security)
    )
}

/// The found settings card: the provider, both servers and the username's form.
pub(crate) fn found(settings: &DetectedSettings, domain: &str) -> [String; 4] {
    let username = match settings.username {
        UsernameForm::Address => tr!("setup-username-address"),
        UsernameForm::LocalPart => tr!("setup-username-local-part"),
        UsernameForm::Other => tr!("setup-username-other"),
    };
    [
        settings
            .provider
            .clone()
            .unwrap_or_else(|| domain.to_owned()),
        endpoint(Protocol::Imap, &settings.imap),
        endpoint(Protocol::Smtp, &settings.smtp),
        username,
    ]
}

/// The note under found settings that only the domain's mail host gave (S4: show and
/// confirm before sending the password).
pub(crate) fn confirm_note(settings: &DetectedSettings) -> String {
    match &settings.provider {
        Some(provider) => tr!("setup-confirm-note-provider", provider = provider.as_str()),
        None => tr!("setup-confirm-note"),
    }
}

/// The password hint for a provider that wants an app password.
pub(crate) fn app_password_hint(provider: Option<&str>) -> String {
    tr!(
        "setup-app-password-hint",
        provider = provider_or_this(provider)
    )
}

/// The password label and hint for a provider reached through its Bridge on this computer
/// (Proton Mail, issue #9).
pub(crate) fn bridge_password() -> String {
    tr!("setup-bridge-password")
}

pub(crate) fn bridge_password_hint(provider: Option<&str>) -> String {
    tr!(
        "setup-bridge-hint",
        provider = provider.map_or_else(|| tr!("setup-the-provider"), str::to_owned)
    )
}

/// The trust step (issue #9): a server on this computer whose certificate the system doesn't
/// trust, such as Proton Mail Bridge's.
pub(crate) fn certificate_title() -> String {
    tr!("setup-certificate-title")
}

pub(crate) fn trust() -> String {
    tr!("setup-trust")
}

pub(crate) fn dont_trust() -> String {
    tr!("setup-dont-trust")
}

pub(crate) fn certificate_body(protocol: Protocol, endpoint: &Endpoint) -> String {
    let host = endpoint.host.as_str();
    let port = endpoint.port.to_string();
    match protocol {
        Protocol::Imap => tr!("setup-certificate-imap", host = host, port = port),
        Protocol::Pop3 => tr!("setup-certificate-pop3", host = host, port = port),
        Protocol::Smtp => tr!("setup-certificate-smtp", host = host, port = port),
    }
}

/// The fingerprint in two lines of 16 bytes, as `openssl x509 -fingerprint -sha256` prints it
/// in one.
pub(crate) fn fingerprint_lines(pin: &CertificatePin) -> String {
    let text = pin.to_string();
    format!("{}\n{}", &text[..47], &text[48..])
}

/// The hint for a provider whose IMAP must be turned on first.
pub(crate) fn enable_imap_hint(provider: Option<&str>) -> String {
    tr!(
        "setup-enable-imap-hint",
        provider = provider_or_yours(provider)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use sealwax_domain::account::{AuthMethod, Security};

    fn endpoint(host: &str, port: u16) -> Endpoint {
        Endpoint {
            host: host.to_owned(),
            port,
            security: Security::Tls,
            certificate: None,
        }
    }

    const FAILURES: [LoginFailure; 14] = [
        LoginFailure::WrongPassword,
        LoginFailure::AppPasswordRequired,
        LoginFailure::ImapDisabled,
        LoginFailure::SmtpAuthDisabled,
        LoginFailure::OAuthRequired,
        LoginFailure::ServerNotMicrosoft,
        LoginFailure::NoTls,
        LoginFailure::Certificate,
        LoginFailure::Unreachable,
        LoginFailure::Timeout,
        LoginFailure::NoUidl,
        LoginFailure::Busy,
        LoginFailure::Keyring,
        LoginFailure::Other,
    ];

    #[test]
    fn every_failure_says_what_to_do_next() {
        let (imap, smtp) = (
            endpoint("imap.example.test", 993),
            endpoint("smtp.example.test", 465),
        );
        let link = HelpLink {
            label: "Create an app password".to_owned(),
            url: "https://example.test/app-passwords".to_owned(),
        };
        let context = Context {
            provider: Some("iCloud"),
            incoming: &imap,
            smtp: &smtp,
            app_password: Some(&link),
            enable_imap: None,
        };
        let mut titles = Vec::new();
        for failure in FAILURES {
            for protocol in [Protocol::Imap, Protocol::Smtp] {
                let notice = login_failure(&LoginError { protocol, failure }, &context);
                assert_eq!(notice.tone, Tone::Problem);
                assert!(notice.body.ends_with('.'), "{failure:?}: {}", notice.body);
                assert!(!notice.title.ends_with('.'), "{failure:?}");
                titles.push(notice.title);
            }
        }
        titles.dedup();
        assert_eq!(titles.len(), FAILURES.len(), "one heading per failure");

        let app_password = login_failure(
            &LoginError {
                protocol: Protocol::Imap,
                failure: LoginFailure::AppPasswordRequired,
            },
            &context,
        );
        assert_eq!(app_password.title, "The server asked for an app password");
        assert!(app_password.body.starts_with("iCloud lets mail apps in"));
        assert_eq!(app_password.link.as_ref(), Some(&link));

        let unreachable = login_failure(
            &LoginError {
                protocol: Protocol::Smtp,
                failure: LoginFailure::Unreachable,
            },
            &context,
        );
        assert!(unreachable.body.contains("smtp.example.test on port 465"));
        let wrong = login_failure(
            &LoginError {
                protocol: Protocol::Smtp,
                failure: LoginFailure::WrongPassword,
            },
            &Context {
                app_password: None,
                provider: None,
                ..context
            },
        );
        assert_eq!(
            wrong.body,
            "The outgoing mail server (SMTP) didn't accept them. Check both, then try again."
        );
        assert_eq!(wrong.link, None);
    }

    #[test]
    fn a_pop3_failure_names_the_pop3_server() {
        let (pop3, smtp) = (
            endpoint("pop.example.test", 995),
            endpoint("smtp.example.test", 465),
        );
        let context = Context {
            provider: None,
            incoming: &pop3,
            smtp: &smtp,
            app_password: None,
            enable_imap: None,
        };
        let mut titles = Vec::new();
        for failure in FAILURES {
            let error = LoginError {
                protocol: Protocol::Pop3,
                failure,
            };
            let notice = login_failure(&error, &context);
            assert_eq!(notice.tone, Tone::Problem);
            assert!(notice.body.ends_with('.'), "{failure:?}: {}", notice.body);
            // Only a server Sealwax can't use as POP3 points to IMAP.
            assert!(
                failure == LoginFailure::NoUidl || !notice.body.contains("IMAP"),
                "{failure:?}: {}",
                notice.body
            );
            // An app password is the account's and the keyring is the computer's, not the server's.
            assert!(
                matches!(
                    failure,
                    LoginFailure::AppPasswordRequired | LoginFailure::Keyring
                ) || notice.body.contains("POP3")
                    || notice.body.contains("pop.example.test"),
                "{failure:?}: {}",
                notice.body
            );
            titles.push(notice.title);
            let again = password_again_failure(&error, &context);
            assert!(
                failure == LoginFailure::NoUidl || !again.body.contains("IMAP"),
                "{failure:?}: {}",
                again.body
            );
        }
        titles.dedup();
        assert_eq!(titles.len(), FAILURES.len(), "one heading per failure");
        let failure = |failure| {
            login_failure(
                &LoginError {
                    protocol: Protocol::Pop3,
                    failure,
                },
                &context,
            )
        };
        assert_eq!(
            failure(LoginFailure::WrongPassword).body,
            "The incoming mail server (POP3) didn't accept them. Check both, then try again."
        );
        let off = failure(LoginFailure::ImapDisabled);
        assert_eq!(off.title, "POP3 is turned off for this account");
        assert_eq!(
            off.body,
            "Turn on POP3 in your provider's web settings, then try again."
        );
        assert!(
            failure(LoginFailure::Unreachable)
                .body
                .contains("Nothing answers at pop.example.test on port 995.")
        );
        assert!(
            failure(LoginFailure::Other)
                .body
                .contains("Another mail app downloading from this mailbox")
        );
        // IMAP's texts stay as they were.
        let imap = login_failure(
            &LoginError {
                protocol: Protocol::Imap,
                failure: LoginFailure::Other,
            },
            &context,
        );
        assert_eq!(
            imap.body,
            "The incoming mail server (IMAP) reported a problem Sealwax doesn't recognise. \
             Check the settings below, or try again later."
        );
        assert!(pop3_note().contains("leaves it on the server"));
    }

    #[test]
    fn every_sign_in_failure_ends_in_signing_in_again() {
        // Microsoft's sign-in reaches IMAP and SMTP, never POP3's failures; a server that isn't
        // Microsoft's ends in adding the account again instead.
        let failures = [LoginFailure::SignInDeclined]
            .into_iter()
            .chain(FAILURES)
            .filter(|failure| {
                !matches!(
                    failure,
                    LoginFailure::NoUidl | LoginFailure::Busy | LoginFailure::ServerNotMicrosoft
                )
            })
            .collect::<Vec<_>>();
        let mut titles = Vec::new();
        for &failure in &failures {
            let notice = sign_in_failure(
                &LoginError {
                    protocol: Protocol::Smtp,
                    failure,
                },
                Some("Outlook.com"),
            );
            assert_eq!(notice.tone, Tone::Problem);
            assert!(notice.body.ends_with('.'), "{failure:?}: {}", notice.body);
            assert!(
                notice.body.to_lowercase().contains("sign in again"),
                "{failure:?}: {}",
                notice.body
            );
            assert_eq!(notice.link, None);
            titles.push(notice.title);
        }
        titles.sort();
        titles.dedup();
        assert_eq!(
            titles.len(),
            failures.len() - 1,
            "one heading per failure; the server's two refusals share one"
        );
        let declined = sign_in_failure(
            &LoginError {
                protocol: Protocol::Imap,
                failure: LoginFailure::SignInDeclined,
            },
            None,
        );
        assert!(declined.body.contains("admin may have to approve it"));
        let smtp_off = sign_in_failure(
            &LoginError {
                protocol: Protocol::Smtp,
                failure: LoginFailure::SmtpAuthDisabled,
            },
            None,
        );
        assert_eq!(smtp_off.title, "Sending is turned off for this account");
        assert!(
            smtp_off
                .body
                .starts_with("The outgoing mail server (SMTP) says Microsoft 365")
        );
        assert!(smtp_off.body.contains("organization's admin"));
        let foreign = sign_in_failure(
            &LoginError {
                protocol: Protocol::Smtp,
                failure: LoginFailure::ServerNotMicrosoft,
            },
            None,
        );
        assert_eq!(foreign.title, "This account's server isn't Microsoft's");
        assert!(
            foreign
                .body
                .starts_with("The outgoing mail server (SMTP) saved")
        );
        assert!(foreign.body.contains("Remove the account and add it again"));
    }

    #[test]
    fn a_password_typed_again_is_refused_without_pointing_at_settings() {
        let (imap, smtp) = (
            endpoint("imap.example.test", 993),
            endpoint("smtp.example.test", 465),
        );
        let link = HelpLink {
            label: "Create an app password".to_owned(),
            url: "https://example.test/app-passwords".to_owned(),
        };
        let context = Context {
            provider: Some("iCloud"),
            incoming: &imap,
            smtp: &smtp,
            app_password: Some(&link),
            enable_imap: None,
        };
        let mut titles = Vec::new();
        for failure in FAILURES {
            for protocol in [Protocol::Imap, Protocol::Smtp] {
                let notice = password_again_failure(&LoginError { protocol, failure }, &context);
                assert_eq!(notice.tone, Tone::Problem);
                assert!(notice.body.ends_with('.'), "{failure:?}: {}", notice.body);
                for settings in ["below", "Check both", "server name"] {
                    assert!(
                        !notice.body.contains(settings),
                        "{failure:?}: {}",
                        notice.body
                    );
                }
                titles.push(notice.title);
            }
        }
        titles.dedup();
        assert_eq!(titles.len(), FAILURES.len(), "one heading per failure");
        let wrong = |context: &Context| {
            password_again_failure(
                &LoginError {
                    protocol: Protocol::Imap,
                    failure: LoginFailure::WrongPassword,
                },
                context,
            )
        };
        assert_eq!(wrong(&context).link.as_ref(), Some(&link));
        assert!(
            wrong(&context)
                .body
                .contains("iCloud needs an app password")
        );
        let plain = wrong(&Context {
            provider: None,
            app_password: None,
            ..context
        });
        assert_eq!(
            plain.body,
            "The incoming mail server (IMAP) didn't accept it. Check it and try again; if you \
             changed it at your provider, type the new one."
        );
        assert_eq!(password_accepted("Ola"), "Password accepted for Ola");
    }

    #[test]
    fn a_server_on_this_computer_asks_for_trust() {
        let bridge = Endpoint {
            security: sealwax_domain::account::Security::StartTls,
            ..endpoint("127.0.0.1", 1143)
        };
        let body = certificate_body(Protocol::Imap, &bridge);
        assert!(body.starts_with(
            "The incoming mail server (IMAP) at 127.0.0.1, port 1143, runs on this computer"
        ));
        let pin = CertificatePin([0xab; 32]);
        let lines = fingerprint_lines(&pin);
        assert_eq!(lines.lines().count(), 2);
        assert_eq!(lines.replace('\n', ":"), pin.to_string());
        let error = LoginError {
            protocol: Protocol::Imap,
            failure: LoginFailure::Certificate,
        };
        let smtp = endpoint("smtp.example.test", 465);
        let context = Context {
            provider: Some("Proton Mail"),
            incoming: &bridge,
            smtp: &smtp,
            app_password: None,
            enable_imap: None,
        };
        assert!(
            login_failure(&error, &context)
                .body
                .starts_with("127.0.0.1 is on this computer")
        );
        assert_eq!(
            bridge_password_hint(Some("Proton Mail")),
            "Start Proton Mail Bridge on this computer, then type the password it shows for \
             this address, not your Proton Mail password."
        );
    }

    #[test]
    fn dead_ends_say_why() {
        assert_eq!(
            detection(&Detection::NoMail, "example.test").unwrap().title,
            "example.test receives no mail"
        );
        let tuta = detection(
            &Detection::Unsupported {
                provider: "Tuta".to_owned(),
                reason: UnsupportedReason::NoImap,
            },
            "example.test",
        )
        .unwrap();
        assert_eq!(tuta.title, "Tuta doesn't work with mail apps");
        let not_found = detection(&Detection::NotFound, "example.test").unwrap();
        assert_eq!(not_found.tone, Tone::Info);
        assert_eq!(not_found.title, "No settings found for example.test");
    }

    #[test]
    fn found_settings_read_as_in_the_mock() {
        let settings = DetectedSettings {
            imap: endpoint("mail.example.test", 993),
            smtp: endpoint("mail.example.test", 465),
            username: UsernameForm::Address,
            second_username: None,
            auth: AuthMethod::Password,
            provider: Some("Fjordpost".to_owned()),
            confirm: false,
            app_password: None,
            enable_imap: None,
            source: DetectSource::Autoconfig,
        };
        assert_eq!(
            found(&settings, "example.test"),
            [
                "Fjordpost",
                "IMAP mail.example.test · 993 · TLS",
                "SMTP mail.example.test · 465 · TLS",
                "Username: your full address",
            ]
        );
        assert_eq!(
            source(DetectSource::Autoconfig, "example.test"),
            "example.test autoconfig"
        );
    }
}
