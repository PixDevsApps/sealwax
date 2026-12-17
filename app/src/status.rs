//! What the window's banner shows (ML-048; DESIGN.md "Feedback"): the states the engine reports
//! for the accounts, the keyring, and the desktop's network, most important first. The banner
//! shows the first and counts the rest.
//!
//! The order, a proposal for the M3 gate: no keyring, then each account whose certificate
//! changed, each that needs a sign-in, each that must be added again (a Microsoft account with
//! a server that isn't Microsoft's), each whose sending is turned off (issue #21), each send
//! that may have gone out (M6, oldest first, a proposal for the M6 gate), each account whose
//! mailbox is full (in the sidebar's order), each with folders that keep failing to sync, then
//! offline. Offline is one entry: when the desktop has no network, or when every account's
//! server is out of reach; a single unreachable account shows only in the sidebar.

use crate::setup::Again;
use crate::setup::form::security_name;
use crate::window::{AccountStatus, Attention, Window};
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_domain::account::{AccountKey, AccountSettings, AuthMethod, Endpoint, Receive};

/// An account as the banner needs it: the store's name and the engine's state for it, and its
/// `accounts.toml` entry.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Account<'a> {
    pub name: &'a str,
    pub status: AccountStatus,
    pub settings: &'a AccountSettings,
}

/// A banner entry, and the account its buttons act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub attention: Attention,
    pub account: Option<AccountKey>,
}

/// Everything waiting, most important first. `keyring_missing`: the engine fell back to memory
/// and the banner wasn't dismissed; `network`: the desktop reports a network; `pending`: the
/// changes and sends waiting for a server, which the offline entry counts; `sends`: the sends
/// that need the user, as [`crate::outbox`] orders them.
pub(crate) fn queue(
    accounts: &[Account<'_>],
    keyring_missing: bool,
    network: bool,
    pending: u32,
    sends: Vec<Attention>,
) -> Vec<Waiting> {
    let mut waiting = Vec::new();
    let mut sends = sends.into_iter();
    if keyring_missing {
        waiting.push(Waiting {
            attention: Attention::NoKeyring,
            account: None,
        });
    }
    let kinds = [
        AccountStatus::CertificateChanged,
        AccountStatus::NeedsSignIn,
        AccountStatus::AddAgain,
        AccountStatus::SendingOff,
        AccountStatus::QuotaFull,
        AccountStatus::Partial,
    ];
    for kind in kinds {
        if kind == AccountStatus::QuotaFull {
            waiting.extend(sends.by_ref().map(|attention| Waiting {
                attention,
                account: None,
            }));
        }
        for account in accounts.iter().filter(|account| account.status == kind) {
            let name = account.name.to_owned();
            let attention = match kind {
                AccountStatus::CertificateChanged => Attention::CertificateChanged {
                    name,
                    host: account.settings.incoming.host.clone(),
                },
                AccountStatus::NeedsSignIn => Attention::SignIn {
                    name,
                    browser: matches!(account.settings.auth, AuthMethod::OAuth(_)),
                },
                AccountStatus::AddAgain => Attention::AddAgain { name },
                AccountStatus::SendingOff => Attention::SendingOff { name },
                AccountStatus::Partial => Attention::Partial { name },
                _ => Attention::QuotaFull { name },
            };
            waiting.push(Waiting {
                attention,
                account: Some(account.settings.key.clone()),
            });
        }
    }
    let unreachable = !accounts.is_empty()
        && accounts
            .iter()
            .all(|account| account.status == AccountStatus::Offline);
    if !network || unreachable {
        waiting.push(Waiting {
            attention: Attention::Offline {
                network: !network,
                accounts: accounts.len(),
                waiting: pending,
            },
            account: None,
        });
    }
    waiting
}

/// The certificate banner's Details: why Sealwax stopped, what to do, and the account's
/// servers. Only a server on this computer can be trusted with its own certificate, which the
/// assistant pins when the account is added (issue #9); a new one goes into `accounts.toml` by
/// hand. Retry reconnects.
pub(crate) fn certificate_details(window: &Window, again: &Again, retry: impl Fn() + 'static) {
    let (heading, body) = details_text(again);
    let dialog = adw::AlertDialog::builder()
        .heading(heading)
        .body(body)
        .close_response("close")
        .default_response("retry")
        .build();
    dialog.set_widget_name("certificate-details");
    dialog.add_response("close", &tr!("status-details-close"));
    dialog.add_response("retry", &tr!("status-details-retry"));
    dialog.set_response_appearance("retry", adw::ResponseAppearance::Suggested);
    dialog.connect_response(None, move |_, response| {
        if response == "retry" {
            retry();
        }
    });
    dialog.present(Some(window.window()));
}

fn details_text(again: &Again) -> (String, String) {
    let server = |what: String, endpoint: &Endpoint| {
        tr!(
            "status-server-line",
            what = what,
            host = endpoint.host.as_str(),
            port = endpoint.port.to_string(),
            security = security_name(endpoint.security)
        )
    };
    let heading = tr!("status-details-heading", name = again.name.as_str());
    let pinned = [&again.incoming, &again.smtp]
        .into_iter()
        .find(|endpoint| endpoint.pinned().is_some());
    let imap = server(incoming_name(again.receive), &again.incoming);
    let smtp = server(tr!("status-server-smtp"), &again.smtp);
    let body = match pinned {
        Some(endpoint) => tr!(
            "status-details-pinned",
            host = endpoint.host.as_str(),
            imap = imap,
            smtp = smtp
        ),
        None => tr!(
            "status-details-unverified",
            host = again.incoming.host.as_str(),
            imap = imap,
            smtp = smtp
        ),
    };
    (heading, body)
}

fn incoming_name(receive: Receive) -> String {
    match receive {
        Receive::Imap => tr!("status-server-imap"),
        Receive::Pop3(_) => tr!("status-server-pop3"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outbox::Cause;
    use sealwax_domain::account::{Endpoint, OAuthProvider, Security};
    use sealwax_engine::api::SentCopyProblem;

    fn settings(key: &str, auth: AuthMethod) -> AccountSettings {
        let endpoint = |host: &str| Endpoint {
            host: host.to_owned(),
            port: 993,
            security: Security::Tls,
            certificate: None,
        };
        AccountSettings {
            key: AccountKey::parse(key).unwrap(),
            name: key.to_owned(),
            label: None,
            color: None,
            address: format!("{key}@example.test"),
            incoming: endpoint(&format!("imap.{key}.example.test")),
            receive: sealwax_domain::account::Receive::Imap,
            smtp: endpoint(&format!("smtp.{key}.example.test")),
            username: key.to_owned(),
            auth,
            signature: None,
            signature_html: None,
            identities: Vec::new(),
            pgp: Default::default(),
            first_sync: Default::default(),
        }
    }

    fn shown(waiting: &[Waiting]) -> Vec<String> {
        waiting
            .iter()
            .map(|entry| {
                let kind = match &entry.attention {
                    Attention::NoKeyring => "keyring",
                    Attention::CertificateChanged { .. } => "certificate",
                    Attention::SignIn { browser: true, .. } => "sign-in",
                    Attention::SignIn { browser: false, .. } => "password",
                    Attention::AddAgain { .. } => "add-again",
                    Attention::SendingOff { .. } => "sending",
                    Attention::QuotaFull { .. } => "quota",
                    Attention::Partial { .. } => "partial",
                    Attention::UncertainSend { .. } => "uncertain",
                    Attention::SentCopy { .. } => "sent-copy",
                    Attention::RulesFailed { .. } => "rules",
                    Attention::Offline { network: true, .. } => "offline",
                    Attention::Offline { .. } => "unreachable",
                };
                match &entry.account {
                    Some(key) => format!("{kind}:{key}"),
                    None => kind.to_owned(),
                }
            })
            .collect()
    }

    #[test]
    fn the_most_important_comes_first_and_accounts_keep_the_sidebars_order() {
        let microsoft = AuthMethod::OAuth(OAuthProvider::Microsoft);
        let listed = [
            settings("anne", AuthMethod::Password),
            settings("kari", microsoft),
            settings("ola", AuthMethod::Password),
            settings("per", AuthMethod::Password),
            settings("siri", AuthMethod::Password),
            settings("tor", AuthMethod::Password),
            settings("una", microsoft),
        ];
        let states = [
            AccountStatus::QuotaFull,
            AccountStatus::NeedsSignIn,
            AccountStatus::NeedsSignIn,
            AccountStatus::CertificateChanged,
            AccountStatus::Offline,
            AccountStatus::SendingOff,
            AccountStatus::AddAgain,
        ];
        let accounts: Vec<Account<'_>> = listed
            .iter()
            .zip(states)
            .map(|(settings, status)| Account {
                name: &settings.name,
                status,
                settings,
            })
            .collect();
        assert_eq!(
            shown(&queue(&accounts, true, false, 0, Vec::new())),
            [
                "keyring",
                "certificate:per",
                "sign-in:kari",
                "password:ola",
                "add-again:una",
                "sending:tor",
                "quota:anne",
                "offline"
            ]
        );
        // Sends that may have gone out: after the sign-ins and the sending turned off, before
        // the full mailboxes.
        let sends = vec![
            Attention::UncertainSend {
                what: "anne".to_owned(),
                cause: Cause::Unknown,
            },
            Attention::SentCopy {
                what: "ola".to_owned(),
                problem: Some(SentCopyProblem::NoFolder),
            },
        ];
        assert_eq!(
            shown(&queue(&accounts, false, false, 2, sends)),
            [
                "certificate:per",
                "sign-in:kari",
                "password:ola",
                "add-again:una",
                "sending:tor",
                "uncertain",
                "sent-copy",
                "quota:anne",
                "offline"
            ]
        );
        assert_eq!(
            shown(&queue(&accounts, false, true, 0, Vec::new())),
            [
                "certificate:per",
                "sign-in:kari",
                "password:ola",
                "add-again:una",
                "sending:tor",
                "quota:anne"
            ],
            "one unreachable account shows only in the sidebar"
        );
        assert_eq!(
            queue(&accounts, false, true, 0, Vec::new())[0].attention,
            Attention::CertificateChanged {
                name: "per".to_owned(),
                host: "imap.per.example.test".to_owned(),
            }
        );
    }

    #[test]
    fn folders_that_fail_come_after_a_full_mailbox_and_are_not_offline() {
        let listed = [
            settings("anne", AuthMethod::Password),
            settings("ola", AuthMethod::Password),
            settings("per", AuthMethod::Password),
        ];
        let shown_for = |states: [AccountStatus; 3]| {
            let accounts: Vec<Account<'_>> = listed
                .iter()
                .zip(states)
                .map(|(settings, status)| Account {
                    name: &settings.name,
                    status,
                    settings,
                })
                .collect();
            shown(&queue(&accounts, false, true, 0, Vec::new()))
        };
        use AccountStatus::{Offline, Partial, QuotaFull, Synced};
        assert_eq!(
            shown_for([Partial, QuotaFull, Partial]),
            ["quota:ola", "partial:anne", "partial:per"]
        );
        assert_eq!(
            shown_for([Offline, Partial, Offline]),
            ["partial:ola"],
            "a server still answers"
        );
        assert!(shown_for([Synced, Offline, Synced]).is_empty());
    }

    #[test]
    fn offline_when_the_network_is_gone_or_no_server_answers() {
        let listed = [
            settings("anne", AuthMethod::Password),
            settings("ola", AuthMethod::Password),
        ];
        let accounts = |states: [AccountStatus; 2]| -> Vec<Account<'_>> {
            listed
                .iter()
                .zip(states)
                .map(|(settings, status)| Account {
                    name: &settings.name,
                    status,
                    settings,
                })
                .collect()
        };
        let offline = accounts([AccountStatus::Offline, AccountStatus::Offline]);
        assert_eq!(
            shown(&queue(&offline, false, true, 0, Vec::new())),
            ["unreachable"]
        );
        assert_eq!(
            queue(&offline, false, true, 0, Vec::new())[0].attention,
            Attention::Offline {
                network: false,
                accounts: 2,
                waiting: 0,
            }
        );
        assert_eq!(
            shown(&queue(&offline, false, false, 0, Vec::new())),
            ["offline"]
        );
        assert_eq!(
            queue(&offline, false, false, 3, Vec::new())[0].attention,
            Attention::Offline {
                network: true,
                accounts: 2,
                waiting: 3,
            }
        );
        let synced = accounts([AccountStatus::Synced, AccountStatus::Syncing]);
        assert!(queue(&synced, false, true, 0, Vec::new()).is_empty());
        assert_eq!(
            shown(&queue(&synced, false, false, 0, Vec::new())),
            ["offline"]
        );
        assert_eq!(shown(&queue(&[], false, false, 0, Vec::new())), ["offline"]);
        assert!(
            queue(&[], false, true, 0, Vec::new()).is_empty(),
            "no account, no server"
        );
        assert_eq!(shown(&queue(&[], true, true, 0, Vec::new())), ["keyring"]);
    }

    #[test]
    fn a_pinned_server_s_details_say_how_to_trust_a_new_certificate() {
        let account = settings("proton", AuthMethod::Password);
        let bridge = Endpoint {
            host: "127.0.0.1".to_owned(),
            port: 1143,
            security: Security::StartTls,
            certificate: Some(sealwax_domain::account::CertificatePin([1; 32])),
        };
        let again = Again {
            key: account.key.clone(),
            name: "Proton".to_owned(),
            address: account.address.clone(),
            incoming: bridge.clone(),
            receive: account.receive,
            smtp: Endpoint {
                port: 1025,
                ..bridge
            },
        };
        let (_, body) = details_text(&again);
        assert!(body.contains("127.0.0.1 no longer shows the certificate you trusted for it"));
        assert!(body.contains("certificate line in accounts.toml"));
        assert!(body.ends_with(
            "Incoming mail (IMAP): 127.0.0.1, port 1143, STARTTLS\n\
             Outgoing mail (SMTP): 127.0.0.1, port 1025, STARTTLS"
        ));
    }

    #[test]
    fn the_details_name_the_servers_and_offer_no_way_to_trust() {
        let account = settings("work", AuthMethod::Password);
        let again = Again {
            key: account.key.clone(),
            name: "Work".to_owned(),
            address: account.address.clone(),
            incoming: account.incoming.clone(),
            receive: account.receive,
            smtp: Endpoint {
                port: 587,
                security: Security::StartTls,
                ..account.smtp.clone()
            },
        };
        let (heading, body) = details_text(&again);
        assert_eq!(heading, "Why Sealwax stopped connecting to Work");
        assert!(body.contains("imap.work.example.test's no longer verifies"));
        assert!(body.ends_with(
            "Incoming mail (IMAP): imap.work.example.test, port 993, TLS\n\
             Outgoing mail (SMTP): smtp.work.example.test, port 587, STARTTLS"
        ));
        assert!(!body.to_lowercase().contains("trust it"));
        // A POP3 account's incoming server is named as POP3's (M8).
        let pop3 = Again {
            incoming: Endpoint {
                host: "pop.work.example.test".to_owned(),
                port: 995,
                security: Security::Tls,
                certificate: None,
            },
            receive: Receive::Pop3(sealwax_domain::account::Pop3Policy::default()),
            ..again
        };
        let (_, body) = details_text(&pop3);
        assert!(body.contains("pop.work.example.test's no longer verifies"));
        assert!(body.ends_with(
            "Incoming mail (POP3): pop.work.example.test, port 995, TLS\n\
             Outgoing mail (SMTP): smtp.work.example.test, port 587, STARTTLS"
        ));
    }
}
