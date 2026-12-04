//! Encrypted and signed mail (ML-064; #32, ADR-030; SECURITY.md "PGP"). With GnuPG, PGP mail
//! is decrypted through the user's keyring and gpg-agent and PGP signatures are checked; the
//! quiet line above the body says what was found, and says "checked" only when the signature
//! is good and the keyring vouches for the key's user ID with the sender's address. Under a
//! clear-signed or inline encrypted text, only what GnuPG checked or decrypted is shown, with a
//! line saying when text around it was left out. A body that can't be shown is replaced by a
//! notice and its ciphertext is never shown; the signature parts stay out of the attachment
//! cards (`prepare`). S/MIME is neither decrypted nor checked.

use super::prepare::LeftOut;
use crate::window::panes::icon;
use gtk4 as gtk;
use gtk4::prelude::*;
use sealwax_domain::pgp::Verdict;
use sealwax_domain::reading::{Encryption, SignatureKind};

/// How every notice in place of an encrypted body starts, in English, for the checks (the
/// notices come from the catalog: `protection-*`).
#[cfg(any(test, feature = "test-hooks"))]
pub const ENCRYPTED: &str = "This message is encrypted.";
/// The quiet line on a signed message that isn't checked, in English, for the checks.
#[cfg(any(test, feature = "test-hooks"))]
pub const SIGNED: &str = "Signed · not checked";

/// A body that can't be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreadable {
    /// Not decrypted: S/MIME, or PGP without GnuPG.
    Encrypted(Encryption),
    /// None of the secret keys in the user's keyring is one it was encrypted to.
    NoSecretKey,
    /// GnuPG tried and failed: cancelled, a wrong passphrase, damaged data.
    DecryptFailed,
    /// S/MIME signed data with the content inside the signature.
    SignedOpaque,
}

impl Unreadable {
    /// Trying again may work: the passphrase was cancelled, or the agent wasn't reachable.
    pub(super) fn retry(self) -> bool {
        self == Unreadable::DecryptFailed
    }
}

/// A message's signature, as far as the reader can tell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Signature {
    /// S/MIME, or PGP without GnuPG (`gnupg` is false).
    NotChecked { kind: SignatureKind, gnupg: bool },
    Checked(Verdict),
}

/// What the notice says (printing uses it too).
pub(super) fn text(unreadable: Unreadable) -> String {
    match unreadable {
        Unreadable::Encrypted(Encryption::Smime) => tr!("protection-encrypted-smime"),
        Unreadable::Encrypted(_) if sealwax_infrastructure::sandbox::is_flatpak() => {
            tr!("protection-encrypted-flatpak")
        }
        Unreadable::Encrypted(_) => tr!("protection-encrypted-no-gnupg"),
        Unreadable::NoSecretKey => tr!("protection-encrypted-no-key"),
        Unreadable::DecryptFailed => tr!("protection-encrypted-failed"),
        Unreadable::SignedOpaque => tr!("protection-signed-opaque"),
    }
}

/// The notice in place of an unreadable body.
pub(super) fn notice(unreadable: Unreadable) -> gtk::Box {
    let row = gtk::Box::builder()
        .spacing(10)
        .css_classes(["sw-reader-notice", "sw-reader-protected"])
        .build();
    row.set_widget_name("reader-protected");
    let image = icon(&[
        "channel-secure-symbolic",
        "security-high-symbolic",
        "dialog-password-symbolic",
    ]);
    image.set_valign(gtk::Align::Start);
    row.append(&image);
    let label = gtk::Label::builder()
        .label(text(unreadable))
        .xalign(0.0)
        .wrap(true)
        .hexpand(true)
        .css_classes(["sw-secondary"])
        .build();
    row.append(&label);
    row
}

/// The line, its tooltip, and whether it warns.
fn signature_text(signature: &Signature) -> (String, String, bool) {
    match signature {
        Signature::NotChecked {
            kind: SignatureKind::Smime | SignatureKind::SmimeOpaque,
            ..
        } => (
            tr!("protection-signed-not-checked"),
            tr!("protection-signed-smime-tooltip"),
            false,
        ),
        Signature::NotChecked { gnupg: false, .. } => (
            tr!("protection-signed-not-checked"),
            if sealwax_infrastructure::sandbox::is_flatpak() {
                tr!("protection-signed-flatpak-tooltip")
            } else {
                tr!("protection-signed-no-gnupg-tooltip")
            },
            false,
        ),
        Signature::NotChecked { gnupg: true, .. } => (
            tr!("protection-signed-not-checked"),
            tr!("protection-signed-partial-tooltip"),
            false,
        ),
        Signature::Checked(verdict) => match verdict {
            Verdict::Checked { signer } => (
                tr!("protection-signed-checked", signer = signer.as_str()),
                tr!("protection-signed-checked-tooltip"),
                false,
            ),
            Verdict::KeyNotVerified { signer } => (
                tr!("protection-signed-unverified", signer = signer.as_str()),
                tr!("protection-signed-unverified-tooltip"),
                false,
            ),
            Verdict::OtherSigner { signer } => (
                tr!("protection-signed-other", signer = signer.as_str()),
                tr!("protection-signed-other-tooltip"),
                true,
            ),
            Verdict::KeyDistrusted { signer } => (
                tr!("protection-signed-distrusted", signer = signer.as_str()),
                tr!("protection-signed-distrusted-tooltip"),
                true,
            ),
            Verdict::Bad => (
                tr!("protection-signed-bad"),
                tr!("protection-signed-bad-tooltip"),
                true,
            ),
            Verdict::Expired { signer } => (
                tr!("protection-signed-expired", signer = signer.as_str()),
                tr!("protection-signed-expired-tooltip"),
                false,
            ),
            Verdict::Revoked { signer } => (
                tr!("protection-signed-revoked", signer = signer.as_str()),
                tr!("protection-signed-revoked-tooltip"),
                true,
            ),
            Verdict::MissingKey { key } => (
                tr!("protection-signed-missing-key"),
                tr!("protection-signed-missing-key-tooltip", key = key.as_str()),
                false,
            ),
            Verdict::Error => (
                tr!("protection-signed-error"),
                tr!("protection-signed-error-tooltip"),
                false,
            ),
        },
    }
}

/// The quiet line on a signed message.
pub(super) fn signature_note(signature: &Signature) -> gtk::Box {
    let (text, tooltip, warns) = signature_text(signature);
    let row = gtk::Box::builder()
        .spacing(6)
        .tooltip_text(&tooltip)
        .css_classes(["sw-small", "sw-secondary", "sw-reader-signed"])
        .build();
    if warns {
        row.add_css_class("sw-alert");
    }
    row.set_widget_name("reader-signed");
    row.append(&icon(if warns {
        &["dialog-warning-symbolic"]
    } else {
        &["emblem-ok-symbolic", "object-select-symbolic"]
    }));
    let label = gtk::Label::builder()
        .label(&text)
        .xalign(0.0)
        .wrap(true)
        .build();
    row.append(&label);
    row.update_property(&[gtk::accessible::Property::Label(&tr!(
        "protection-note-label",
        text = text.as_str(),
        tooltip = tooltip.as_str()
    ))]);
    row
}

/// The line on a message shown decrypted, in English, for the checks.
#[cfg(any(test, feature = "test-hooks"))]
pub const DECRYPTED: &str = "Encrypted · decrypted with your key";

pub(super) fn decrypted_note() -> gtk::Box {
    let decrypted = tr!("protection-decrypted");
    let tooltip = tr!("protection-decrypted-tooltip");
    let row = gtk::Box::builder()
        .spacing(6)
        .tooltip_text(&tooltip)
        .css_classes(["sw-small", "sw-secondary", "sw-reader-signed"])
        .build();
    row.set_widget_name("reader-decrypted");
    row.append(&icon(&[
        "channel-secure-symbolic",
        "security-high-symbolic",
        "dialog-password-symbolic",
    ]));
    row.append(&gtk::Label::new(Some(&decrypted)));
    row.update_property(&[gtk::accessible::Property::Label(&tr!(
        "protection-note-label",
        text = decrypted.as_str(),
        tooltip = tooltip.as_str()
    ))]);
    row
}

/// What the line under a signed or decrypted text says when text around it isn't shown.
pub(super) fn left_out_text(left_out: LeftOut) -> String {
    match left_out {
        LeftOut::Unsigned => tr!("protection-left-out-unsigned"),
        LeftOut::Unencrypted => tr!("protection-left-out-unencrypted"),
    }
}

pub(super) fn left_out_note(left_out: LeftOut) -> gtk::Box {
    let text = left_out_text(left_out);
    let tooltip = tr!("protection-left-out-tooltip");
    let row = gtk::Box::builder()
        .spacing(6)
        .tooltip_text(&tooltip)
        .css_classes(["sw-small", "sw-secondary", "sw-reader-signed"])
        .build();
    row.set_widget_name("reader-left-out");
    row.append(&icon(&["dialog-information-symbolic"]));
    let label = gtk::Label::builder()
        .label(&text)
        .xalign(0.0)
        .wrap(true)
        .build();
    row.append(&label);
    row.update_property(&[gtk::accessible::Property::Label(&tr!(
        "protection-note-label",
        text = text.as_str(),
        tooltip = tooltip.as_str()
    ))]);
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_checked_signature_says_checked() {
        let checked = |verdict: Verdict| signature_text(&Signature::Checked(verdict)).0;
        let signer = || "Ada <ada@example.com>".to_owned();
        assert!(checked(Verdict::Checked { signer: signer() }).ends_with("· checked"));
        for verdict in [
            Verdict::KeyNotVerified { signer: signer() },
            Verdict::OtherSigner { signer: signer() },
            Verdict::KeyDistrusted { signer: signer() },
            Verdict::Bad,
            Verdict::Expired { signer: signer() },
            Verdict::Revoked { signer: signer() },
            Verdict::MissingKey { key: "AB".into() },
            Verdict::Error,
        ] {
            assert!(!checked(verdict).ends_with("· checked"));
        }
        assert!(
            signature_text(&Signature::Checked(Verdict::Bad)).2,
            "a bad signature warns"
        );
    }

    #[test]
    fn the_checks_words_are_the_catalogs() {
        assert_eq!(tr!("protection-signed-not-checked"), SIGNED);
        assert_eq!(tr!("protection-decrypted"), DECRYPTED);
    }

    #[test]
    fn every_encrypted_notice_starts_alike() {
        for unreadable in [
            Unreadable::Encrypted(Encryption::PgpMime),
            Unreadable::Encrypted(Encryption::Smime),
            Unreadable::NoSecretKey,
            Unreadable::DecryptFailed,
        ] {
            assert!(text(unreadable).starts_with(ENCRYPTED));
        }
    }
}
