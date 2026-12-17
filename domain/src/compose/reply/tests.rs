use super::*;
use crate::compose::clean::QUOTE_STYLE;
use proptest::prelude::*;

fn senders() -> Vec<Identity> {
    vec![
        Identity {
            name: "Ada Lovelace".into(),
            address: "ada@example.test".into(),
            signature: Some("Ada".into()),
            signature_html: None,
        },
        Identity {
            name: "Ada at the board".into(),
            address: "board@example.test".into(),
            signature: None,
            signature_html: None,
        },
    ]
}

fn emails(list: &[Address]) -> Vec<&str> {
    list.iter().map(|a| a.email.as_str()).collect()
}

/// A message from Marius to Ada and Bob, Cc the board alias and Carol, with a Reply-To.
const MESSAGE: &str = "From: Marius Dahl <marius@example.test>\r\n\
Reply-To: Marius at home <marius@home.example.test>\r\n\
To: Ada Lovelace <ADA@example.test>, Bob <bob@example.test>\r\n\
Cc: board@example.test, Carol <carol@example.test>, bob@EXAMPLE.test\r\n\
Subject: SV: =?utf-8?q?M=C3=B8te?= i morgen\r\n\
Date: Sun, 04 Oct 2026 07:50:00 +0200\r\n\
Message-ID: <m3@example.test>\r\n\
In-Reply-To: <m2@example.test>\r\n\
References: <m1@example.test> <m2@example.test>\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"outer\"\r\n\
\r\n\
--outer\r\n\
Content-Type: multipart/alternative; boundary=\"alt\"\r\n\
\r\n\
--alt\r\n\
Content-Type: text/plain; charset=utf-8; format=flowed\r\n\
\r\n\
Hei Ada, \r\n\
dette er en lang linje.\r\n\
--alt\r\n\
Content-Type: multipart/related; boundary=\"rel\"\r\n\
\r\n\
--rel\r\n\
Content-Type: text/html; charset=utf-8\r\n\
\r\n\
<html><body><p onclick=\"x()\">Hei <b>Ada</b></p><script>alert(1)</script>\
<img src=\"cid:logo@example.test\"><img src=\"cid:missing@example.test\">\
<img src=\"https://images.example.test/remote.png\"></body></html>\r\n\
--rel\r\n\
Content-Type: image/png\r\n\
Content-ID: <logo@example.test>\r\n\
Content-Disposition: inline; filename=\"logo.png\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
iVBORw0KGgo=\r\n\
--rel--\r\n\
--alt--\r\n\
--outer\r\n\
Content-Type: application/pdf; name=\"rapport.pdf\"\r\n\
Content-Disposition: attachment; filename=\"rapport.pdf\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
JVBERi0xLjQK\r\n\
--outer\r\n\
Content-Type: application/pgp-signature; name=\"signature.asc\"\r\n\
\r\n\
-----BEGIN PGP SIGNATURE-----\r\n\
--outer--\r\n";

#[test]
fn parses_the_original() {
    let original = Original::parse(MESSAGE.as_bytes());
    assert_eq!(original.headers.subject, "SV: Møte i morgen");
    assert_eq!(
        original.date,
        Some(QuotedDate {
            utc: 1_791_093_000,
            offset_minutes: 120
        })
    );
    assert_eq!(
        original.text.as_deref(),
        Some("Hei Ada, dette er en lang linje.")
    );
    assert!(original.html.as_deref().unwrap().contains("<script>"));
    let types: Vec<&str> = original
        .parts
        .iter()
        .map(|p| p.mime_type.as_str())
        .collect();
    assert_eq!(
        types,
        ["image/png", "application/pdf", "application/pgp-signature"]
    );
    let printed = format!("{original:?}");
    assert!(
        !printed.contains("Ada") && !printed.contains("Marius"),
        "{printed}"
    );
    assert_eq!(Original::parse(b""), Original::default());
}

#[test]
fn reply_goes_to_reply_to_from_the_alias_it_was_sent_to() {
    let original = Original::parse(MESSAGE.as_bytes());
    let reply = plan(&original, ReplyKind::Reply, &senders());
    assert_eq!(emails(&reply.to), ["marius@home.example.test"]);
    assert!(reply.cc.is_empty());
    assert_eq!(reply.sender.address, "ada@example.test", "To before Cc");
    assert_eq!(reply.subject, "Re: Møte i morgen");
    assert_eq!(reply.in_reply_to.as_deref(), Some("m3@example.test"));
    assert_eq!(
        reply.references,
        ["m1@example.test", "m2@example.test", "m3@example.test"]
    );
    let mut to_board = original.clone();
    to_board.headers.to.remove(0);
    let reply = plan(&to_board, ReplyKind::Reply, &senders());
    assert_eq!(reply.sender.address, "board@example.test");
    assert_eq!(reply.sender.name, "Ada at the board");
}

#[test]
fn reply_all_leaves_out_every_own_address() {
    let original = Original::parse(MESSAGE.as_bytes());
    let reply = plan(&original, ReplyKind::ReplyAll, &senders());
    assert_eq!(
        emails(&reply.to),
        ["marius@home.example.test", "bob@example.test"]
    );
    assert_eq!(emails(&reply.cc), ["carol@example.test"]);
    let mut no_reply_to = original.clone();
    no_reply_to.headers.reply_to.clear();
    let reply = plan(&no_reply_to, ReplyKind::ReplyAll, &senders());
    assert_eq!(
        emails(&reply.to),
        ["marius@example.test", "bob@example.test"]
    );
}

#[test]
fn replying_to_own_mail_goes_to_its_recipients() {
    let mut original = Original::parse(MESSAGE.as_bytes());
    original.headers.from = vec![Address::new("Ada", "board@example.test")];
    original.headers.reply_to.clear();
    let reply = plan(&original, ReplyKind::Reply, &senders());
    assert_eq!(emails(&reply.to), ["ADA@example.test", "bob@example.test"]);
    assert_eq!(reply.sender.address, "board@example.test");
    let all = plan(&original, ReplyKind::ReplyAll, &senders());
    assert_eq!(emails(&all.to), ["bob@example.test"]);
    assert_eq!(emails(&all.cc), ["carol@example.test"]);
    original.headers.to = vec![Address::new("", "ada@example.test")];
    original.headers.cc.clear();
    let to_self = plan(&original, ReplyKind::ReplyAll, &senders());
    assert_eq!(emails(&to_self.to), ["ada@example.test"], "a note to self");
}

#[test]
fn own_mail_with_a_reply_to_elsewhere_is_answered_there() {
    // A website's form: from and to the owner, the visitor in Reply-To.
    let mut original = Original::parse(MESSAGE.as_bytes());
    original.headers.from = vec![Address::new("Shop", "board@example.test")];
    original.headers.to = vec![Address::new("", "Board@example.test")];
    original.headers.cc.clear();
    original.headers.reply_to = vec![Address::new("Visitor", "visitor@example.test")];
    for kind in [ReplyKind::Reply, ReplyKind::ReplyAll] {
        let reply = plan(&original, kind, &senders());
        assert_eq!(emails(&reply.to), ["visitor@example.test"], "{kind:?}");
        assert!(reply.cc.is_empty());
        assert_eq!(reply.sender.address, "board@example.test");
    }
    let mine: Vec<String> = senders().into_iter().map(|own| own.address).collect();
    assert_eq!(
        emails(&everyone(&original.headers, &mine)),
        ["visitor@example.test"]
    );

    original
        .headers
        .to
        .push(Address::new("", "bob@example.test"));
    original.headers.cc = vec![Address::new("", "carol@example.test")];
    let reply = plan(&original, ReplyKind::Reply, &senders());
    assert_eq!(emails(&reply.to), ["visitor@example.test"]);
    let all = plan(&original, ReplyKind::ReplyAll, &senders());
    assert_eq!(
        emails(&all.to),
        ["visitor@example.test", "bob@example.test"]
    );
    assert_eq!(emails(&all.cc), ["carol@example.test"]);

    // One that only names the user, or no one a reply can reach, changes nothing.
    for reply_to in ["ADA@example.test", "undisclosed"] {
        original.headers.reply_to = vec![Address::new("", reply_to)];
        let reply = plan(&original, ReplyKind::Reply, &senders());
        assert_eq!(
            emails(&reply.to),
            ["Board@example.test", "bob@example.test"],
            "{reply_to}"
        );
    }
}

#[test]
fn the_quote_is_cleaned_and_keeps_its_inline_image() {
    let original = Original::parse(MESSAGE.as_bytes());
    let reply = plan(&original, ReplyKind::Reply, &senders());
    assert!(reply.quote_html.starts_with(&format!(
        "<div>On Sun 4 Oct 2026 at 07:50, Marius Dahl wrote:</div><blockquote type=\"cite\" style=\"{QUOTE_STYLE}\">"
    )));
    assert!(reply.quote_html.contains("<p>Hei <b>Ada</b></p>"));
    assert!(
        reply
            .quote_html
            .contains("<img src=\"cid:logo@example.test\">")
    );
    assert!(
        reply
            .quote_html
            .contains("<img src=\"https://images.example.test/remote.png\">")
    );
    for gone in ["onclick", "script", "alert", "missing@"] {
        assert!(!reply.quote_html.contains(gone), "{gone}");
    }
    assert_eq!(
        reply.quote_text,
        "On Sun 4 Oct 2026 at 07:50, Marius Dahl wrote:\n> Hei Ada, dette er en lang linje."
    );
    assert_eq!(reply.parts.len(), 1);
    assert_eq!(
        reply.parts[0].content_id.as_deref(),
        Some("logo@example.test")
    );
    let part = draft_part(&reply.parts[0], BlobKey([1; 32]));
    assert_eq!(
        (
            part.name.as_str(),
            part.mime_type.as_str(),
            part.content_id.as_deref()
        ),
        ("logo.png", "image/png", Some("logo@example.test"))
    );
}

#[test]
fn forward_carries_the_attachments() {
    let original = Original::parse(MESSAGE.as_bytes());
    let forward = plan(&original, ReplyKind::Forward, &senders());
    assert!(forward.to.is_empty() && forward.cc.is_empty());
    assert_eq!(forward.subject, "Fwd: SV: Møte i morgen");
    assert_eq!(
        forward.in_reply_to, None,
        "a forward starts a conversation of its own"
    );
    assert!(forward.references.is_empty());
    let parts: Vec<(&str, Option<&str>)> = forward
        .parts
        .iter()
        .map(|p| (p.mime_type.as_str(), p.content_id.as_deref()))
        .collect();
    assert_eq!(
        parts,
        [
            ("image/png", Some("logo@example.test")),
            ("application/pdf", None)
        ]
    );
    assert!(forward.quote_html.starts_with(
        "<div>---------- Forwarded message ----------</div><div>From: Marius Dahl &lt;marius@example.test&gt;</div>\
         <div>Date: Sun 4 Oct 2026 at 07:50 +0200</div><div>Subject: SV: Møte i morgen</div>"
    ));
    assert!(!forward.quote_html.contains("<blockquote"));
    assert!(
        forward
            .quote_text
            .contains("\nCc: board@example.test, Carol <carol@example.test>, bob@EXAMPLE.test\n")
    );
}

/// An original from Marius whose HTML (with an inline image) is exactly `length` bytes long.
fn sized_original(length: usize, text: Option<&str>) -> Original {
    let start = "<p>Hei <b>Ada</b></p><img src=\"cid:logo@example.test\"><p>";
    let end = "</p><p>slutt</p>";
    let html = format!(
        "{start}{}{end}",
        "x".repeat(length - start.len() - end.len())
    );
    assert_eq!(html.len(), length);
    Original {
        headers: Headers {
            from: vec![Address::new("Marius Dahl", "marius@example.test")],
            to: vec![Address::new("", "ada@example.test")],
            subject: "Stor".into(),
            ..Headers::default()
        },
        date: None,
        html: Some(html),
        text: text.map(str::to_owned),
        parts: vec![Attachment {
            part: 2,
            name: Some("logo.png".into()),
            size: 8,
            mime_type: "image/png".into(),
            content_id: Some("logo@example.test".into()),
            inline: true,
        }],
    }
}

/// M9 (F14): HTML up to the parse limit is quoted as cleaned HTML, as before; a larger original
/// is quoted as its text (its plain part when it has one), and a forward carries its inline
/// image as an attachment instead.
#[test]
fn an_original_over_256_kib_of_html_is_quoted_as_text() {
    let within = sized_original(message::HTML_PARSE_LIMIT, None);
    let reply = plan(&within, ReplyKind::Reply, &senders());
    assert!(reply.quote_html.contains("<p>Hei <b>Ada</b></p>"));
    assert!(
        reply
            .quote_html
            .contains("<img src=\"cid:logo@example.test\">")
    );
    assert_eq!(reply.parts.len(), 1);

    let over = sized_original(message::HTML_PARSE_LIMIT + 1, None);
    let reply = plan(&over, ReplyKind::Reply, &senders());
    assert!(reply.quote_html.starts_with(&format!(
        "<div>Marius Dahl wrote:</div><blockquote type=\"cite\" style=\"{QUOTE_STYLE}\"><div>Hei Ada</div>"
    )));
    for gone in ["<b>", "<p>", "<img"] {
        assert!(!reply.quote_html.contains(gone), "{gone}");
    }
    assert!(
        reply
            .quote_text
            .starts_with("Marius Dahl wrote:\n> Hei Ada\n")
    );
    assert!(reply.parts.is_empty(), "the quote shows no image");
    let forward = plan(&over, ReplyKind::Forward, &senders());
    assert!(!forward.quote_html.contains("<img"));
    let parts: Vec<(&str, Option<&str>, bool)> = forward
        .parts
        .iter()
        .map(|p| (p.mime_type.as_str(), p.content_id.as_deref(), p.inline))
        .collect();
    assert_eq!(parts, [("image/png", None, false)]);

    let with_text = sized_original(message::HTML_PARSE_LIMIT + 1, Some("Hei Ada,\n<ren tekst>"));
    let reply = plan(&with_text, ReplyKind::Reply, &senders());
    assert!(
        reply
            .quote_html
            .contains("<div>Hei Ada,</div><div>&lt;ren tekst&gt;</div></blockquote>")
    );
    assert_eq!(
        reply.quote_text,
        "Marius Dahl wrote:\n> Hei Ada,\n> <ren tekst>"
    );
}

#[test]
fn plain_text_originals_are_escaped() {
    let raw = "From: bob@example.test\r\nTo: ada@example.test\r\nSubject: x\r\n\r\n<b>not markup</b>\r\n> quoted\r\n";
    let original = Original::parse(raw.as_bytes());
    let reply = plan(&original, ReplyKind::Reply, &senders());
    assert!(
        reply
            .quote_html
            .contains("<div>&lt;b&gt;not markup&lt;/b&gt;</div><div>&gt; quoted</div>")
    );
    assert_eq!(
        reply.quote_text,
        "bob@example.test wrote:\n> <b>not markup</b>\n>> quoted"
    );
    assert_eq!(reply.in_reply_to, None);
    assert!(reply.references.is_empty());
}

#[test]
fn references_are_trimmed_keeping_the_root() {
    let headers = Headers {
        message_id: Some("new@example.test".into()),
        references: (0..40).map(|n| format!("r{n}@example.test")).collect(),
        ..Headers::default()
    };
    let (in_reply_to, references) = threading(&headers);
    assert_eq!(in_reply_to.as_deref(), Some("new@example.test"));
    assert_eq!(references.len(), MAX_REFERENCES);
    assert_eq!(references[0], "r0@example.test");
    assert_eq!(references[1], "r22@example.test");
    assert_eq!(references.last().unwrap(), "new@example.test");
    let only_in_reply_to = Headers {
        message_id: Some("b@example.test".into()),
        in_reply_to: vec!["a@example.test".into()],
        ..Headers::default()
    };
    assert_eq!(
        threading(&only_in_reply_to).1,
        ["a@example.test", "b@example.test"]
    );
}

#[test]
fn subjects_get_one_prefix() {
    for (subject, reply, forward) in [
        ("Møte", "Re: Møte", "Fwd: Møte"),
        ("Re: Møte", "Re: Møte", "Fwd: Re: Møte"),
        (
            "RE: SV: AW: Antw: Re[2]: Møte",
            "Re: Møte",
            "Fwd: RE: SV: AW: Antw: Re[2]: Møte",
        ),
        ("Fwd: Møte", "Re: Fwd: Møte", "Fwd: Møte"),
        (
            "VS: WG: Fw: FWD: Møte",
            "Re: VS: WG: Fw: FWD: Møte",
            "Fwd: Møte",
        ),
        ("Re:Møte", "Re: Møte", "Fwd: Re:Møte"),
        (
            "Regarding: Møte",
            "Re: Regarding: Møte",
            "Fwd: Regarding: Møte",
        ),
        ("", "Re:", "Fwd:"),
        ("Re:", "Re:", "Fwd: Re:"),
        ("Hi\r\nBcc: x", "Re: Hi Bcc: x", "Fwd: Hi Bcc: x"),
    ] {
        assert_eq!(reply_subject(subject), reply, "{subject}");
        assert_eq!(forward_subject(subject), forward, "{subject}");
    }
}

#[test]
fn forwarding_several_messages_names_the_first_and_counts_the_rest() {
    assert_eq!(
        forward_subjects("Fwd: Kvartalstall", 1),
        "Fwd: Kvartalstall"
    );
    assert_eq!(
        forward_subjects("Kvartalstall", 3),
        "Fwd: Kvartalstall and 2 more"
    );
    assert_eq!(forward_subjects("", 2), "Fwd: 2 messages");
    assert_eq!(forward_subjects("x", 0), "Fwd: x");
}

#[test]
fn the_draft_carries_the_plan() {
    let original = Original::parse(MESSAGE.as_bytes());
    let reply = plan(&original, ReplyKind::ReplyAll, &senders());
    let draft = reply.draft(
        AccountId(3),
        MessageId(9),
        "new@example.test".into(),
        "<div>Takk!</div>",
        Vec::new(),
    );
    assert_eq!(draft.from, Address::new("Ada Lovelace", "ada@example.test"));
    assert_eq!(draft.to, reply.to);
    assert_eq!(
        draft.source,
        Some(DraftSource {
            message: MessageId(9),
            kind: ReplyKind::ReplyAll
        })
    );
    assert!(draft.html.starts_with(
        "<div>Takk!</div><div><br></div><div class=\"sw-signature\"><div>--&nbsp;</div><div>Ada</div></div><div><br></div><div>On Sun"
    ));
    assert_eq!(reply.html(""), reply.html("  ").replace("  ", ""));
    let printed = format!("{reply:?}");
    assert!(
        !printed.contains("Ada") && !printed.contains("Møte"),
        "{printed}"
    );
}

proptest! {
    #[test]
    fn prefixes_are_added_once(subject in "((Re|RE|Sv|AW|Fwd|VS|x)(\\[[0-9]\\])?: ?){0,4}[a-zæø ]{0,12}") {
        let once = reply_subject(&subject);
        prop_assert_eq!(reply_subject(&once), once.clone());
        prop_assert!(once.starts_with("Re:"));
        let forwarded = forward_subject(&subject);
        prop_assert_eq!(forward_subject(&forwarded), forwarded.clone());
    }

    #[test]
    fn reply_all_never_includes_the_user(
        to in prop::collection::vec("(ada|board|bob|carol|dan)@example\\.test", 0..5),
        cc in prop::collection::vec("(ADA|board|bob|eve)@Example\\.test", 0..5),
    ) {
        let headers = Headers {
            from: vec![Address::new("", "marius@example.test")],
            to: to.iter().map(|e| Address::new("", e.clone())).collect(),
            cc: cc.iter().map(|e| Address::new("", e.clone())).collect(),
            ..Headers::default()
        };
        let original = Original { headers, ..Original::default() };
        let reply = plan(&original, ReplyKind::ReplyAll, &senders());
        let all: Vec<&Address> = reply.to.iter().chain(&reply.cc).collect();
        for address in &all {
            prop_assert!(!identity::is_own(&senders(), &address.email));
        }
        let keys: Vec<_> = all.iter().map(|a| crate::address::AddressKey::of(&a.email)).collect();
        let mut unique = keys.clone();
        unique.sort();
        unique.dedup();
        prop_assert_eq!(keys.len(), unique.len());
        prop_assert_eq!(reply.to.first().map(|a| a.email.as_str()), Some("marius@example.test"));
    }
}

#[test]
fn the_quick_reply_answers_the_latest_message_from_someone_else() {
    let mine = vec!["Me@Example.test".to_owned()];
    let target = |messages: &[(u8, &'static str, bool)], mine: &[String]| {
        let own = |email: &str| mine.iter().any(|own| crate::address::same(own, email));
        reply_target(messages, |m| is_own_message([m.1], &[], own), |m| m.2).map(|m| m.0)
    };
    let conversation = [
        (1, "kari@example.test", false),
        (2, "ola@example.test", false),
        (3, "me@example.test", false),
    ];
    assert_eq!(target(&conversation, &mine), Some(2));
    assert_eq!(target(&conversation, &[]), Some(3));
    let with_draft = [
        (1, "kari@example.test", false),
        (2, "kari@example.test", true),
    ];
    assert_eq!(target(&with_draft, &mine), Some(1));
    let own = [(1, "me@example.test", false), (2, "ME@example.test", false)];
    assert_eq!(target(&own, &mine), Some(2));
    assert_eq!(target(&[(1, "kari@example.test", true)], &mine), None);
    assert_eq!(target(&[], &mine), None);
}

#[test]
fn everyone_is_reply_alls_to_then_cc_without_the_user() {
    let headers = Headers {
        from: vec![Address::new("Kari", "kari@example.test")],
        to: vec![
            Address::new("", "me@example.test"),
            Address::new("Ola", "ola@example.test"),
        ],
        cc: vec![Address::new("Per", "per@example.test")],
        ..Headers::default()
    };
    let all = everyone(&headers, &["me@example.test".to_owned()]);
    assert_eq!(
        emails(&all),
        ["kari@example.test", "ola@example.test", "per@example.test"]
    );
}
