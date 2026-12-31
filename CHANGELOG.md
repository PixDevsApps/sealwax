# What's new in Sealwax

Each release, newest first, in plain words. [INSTALL.md](INSTALL.md) says how to install, update and uninstall Sealwax.

## 1.10.0 — 2026-12-31

- **Reorder accounts** ([#70](https://github.com/PixDevsApps/sealwax/issues/70)) by dragging one sidebar heading onto another, or choose **Move Account Up** or **Move Account Down** from the heading's menu or the command palette. Sealwax remembers the order.
- Updated the libraries Sealwax uses to clean HTML, convert it to plain text and communicate over D-Bus to include their latest security fixes.

## 1.9.4 — 2026-12-22

Signature… opens for the right account.

- **Signature… opens for the account you right-click:** with several accounts, it always opened for the first one in `accounts.toml`, and saving there replaced that account's signature. If you made a signature from another account's right-click menu, check the first account's signature, and make the other account's again.

## 1.9.3 — 2026-12-19

Sealwax speaks French.

- **French** ([PR #69](https://github.com/PixDevsApps/sealwax/pull/69), thanks @sbriat, who translated all of it): choose **Français** in **Language…**, or leave it on **System** with a French desktop (`fr_FR`, `fr_BE`, `fr_CA`, `fr_CH` or plain `fr`). In `config.toml` it's `language = "fr"`. Sentences that say which key to press use the names on a French keyboard (Échap, Entrée, Maj); shortcuts such as Ctrl+Shift+P are written as before.

## 1.9.2 — 2026-12-18

Updating takes one click now.

- **Update Now:** when Check for Updates… finds a new version, one click downloads it, checks that it is signed with Sealwax's release key, and installs it; your computer asks for its password in its own window, and Sealwax starts again by itself. You can close the dialog while it works. The terminal command is still there, under **Update in a terminal instead**. It works from this version on: the update to this version itself is done with the command, as before.
- **Releases are signed:** each release's package now comes with a signature (`sealwax-x86_64.pkg.tar.zst.sig`), made with the same key as Sealwax's Flatpak repository.

## 1.9.1 — 2026-12-17

Sealwax opens again when background mode is off.

- **Sealwax opens with background mode off** ([issue #67](https://github.com/PixDevsApps/sealwax/issues/67), thanks @MartinPerssonDK-AI): started from a launcher or a terminal, it could quit at once without showing its window.
- **The last characters of a message aren't cut off:** in some messages the last one or two characters of the text, or of an attached file, were missing.

## 1.9.0 — 2026-12-17

Fewer ways to lose a word or a message, after a full check of the code.

- **Your words are safer in the composer:** a message is sent as it was when you pressed Send. If Sealwax can't read the text you're writing, it says so and keeps the window open instead of saving or sending an old version. A draft opens in one window only. Closing a draft, the window or Sealwax waits until your text, files and images are saved, and asks if they can't be.
- **Undo send** brings the message back for good, also right after you quit or lose power. If you wrote something else in the quick reply meanwhile, the undone reply opens in a window of its own.
- **Sent messages aren't lost when the Sent folder won't take them:** Sealwax keeps the copy until it's saved. When several wait, you can go through them all, also after a restart.
- **A forward that can't have all its files** asks first, with their names.
- **One folder that can't be synced** no longer shows the whole account as offline. A notice says that some folders aren't up to date and offers Try Again.
- **Moving messages** to another folder deletes the originals only when the server has confirmed the copies.
- **A command on several messages** does nothing if the selection changed while it was getting ready.
- **Backups:** Export stops, and says why, when the settings have a mistake that would keep the backup from being restored, or when a folder it needs can't be read.
- **Unsubscribe by email** shows the whole message before it's sent, and goes to one address only.
- **New mail keeps coming** when a server refuses one message or one folder, and a passing refusal isn't taken for a wrong password.
- **Text attachments** (calendar files, CSV, source code) are saved and forwarded exactly as they came.
- **Replying to a contact form's message** goes to the person who filled it in.
- **Long lines and very large messages** no longer freeze the window.
- **A crash when a window opened,** caused by the toolkit's icon cache, is worked around.
- **Security:** several fixes for messages made to mislead or overload a mail program.

## 1.8.1 — 2026-12-16

Sealwax finds your passwords again when the keyring restarts.

- **Mail keeps working when the keyring restarts:** if the keyring service (gnome-keyring on Omarchy) crashed and came back while Sealwax was running, Sealwax couldn't read any password or sign-in until you restarted it. Messages couldn't be downloaded, **Retry** didn't help, and an account that lost its connection stayed offline. Now Sealwax connects to the keyring again by itself.
- **The message says when it's the keyring:** if your password or sign-in can't be read, for example because the keyring is locked, the message you open says so instead of only that it couldn't be downloaded. So does Sealwax when a new password or sign-in can't be saved.

## 1.8.0 — 2026-12-16

An encrypted backup, and a way to move Sealwax to another computer.

- **Back up Sealwax, or move it to another computer** ([issue #54](https://github.com/PixDevsApps/sealwax/issues/54)): **Export Backup…** in the main menu puts your mail, drafts, accounts, rules, signatures and settings into one file, encrypted with a passphrase you choose. On the other computer, **Restore from a Backup…** in the setup assistant shows what is in the file and then puts it in place; Sealwax restarts with your mail. Passwords aren't in the file, so each account asks for its own again, and nothing that was waiting to be sent goes out without asking you. A backup can be restored only while Sealwax has no account, and works between the package and the Flatpak. Sealwax can't recover a forgotten passphrase. The [user guide](docs/USER_GUIDE.md#backup-and-moving-to-another-computer) has the steps.
- **Wide newsletters fit the reader** ([issue #60](https://github.com/PixDevsApps/sealwax/issues/60), thanks @Infinifar): a message designed wider than the reading pane is shrunk to fit it, instead of being cut off at the right edge. It's never shrunk below 60 % of its size, so the text stays readable; a design wider than that scrolls sideways. Make the window wider and the message grows back to its own size. Printing isn't affected.
- **Messages about a mistake in a settings file can be read again:** when the text had something like `<Control>` in it, or a toast named an account such as "Smith & Co", the toast at the bottom came up empty.
- **Security updates:** the libraries Sealwax uses for sending mail, for JSON and for its network connections (lettre 0.11.26, serde_json 1.0.157, tokio 1.54.2), with fixes for published advisories.

## 1.7.5 — 2026-12-13

Avatars on sender and domain groups.

- **Group by Sender** now shows the same avatar as the sender's messages. **Group by Domain** shows a coloured avatar with the domain's initials. Thanks to @Infinifar for the suggestion in [issue #66](https://github.com/PixDevsApps/sealwax/issues/66).

## 1.7.4 — 2026-12-10

The unread dot works in Group by Conversation too.

- **The dot works in Group by Conversation too** ([issue #66](https://github.com/PixDevsApps/sealwax/issues/66), thanks @Infinifar): in 1.7.3 a click on the unread dot did nothing when the list was grouped by conversation. Now it marks all of the conversation's messages in the list read, or unread again, as Mark as Read and Mark as Unread do on a selected conversation, with a toast and **Undo**. Groups by sender or domain have no dot to click.

## 1.7.3 — 2026-12-10

Mark a message read from its dot, and a selected address fills in the link dialog.

- **Mark a message read from its dot** ([issue #66](https://github.com/PixDevsApps/sealwax/issues/66), thanks @Infinifar): click the blue dot at the start of an unread message's row to mark it read without opening it. A read message shows a ring there while the pointer is over its row; click it to mark the message unread again. The click acts on that message alone, leaves the selection as it is, and the right-click menu stays as it was.
- **Ctrl+K fills in a selected address** ([PR #63](https://github.com/PixDevsApps/sealwax/pull/63), thanks @eliasfaltin): select a web address, a domain such as `example.net` or an email address in a message you're writing and press Ctrl+K (or **Link…**): the dialog opens with the address already filled in, so Enter links it. Anything else selected opens it empty as before, and a file name such as `report.pdf` is never linked without asking.
- **Keyboard Shortcuts says where the window keys work:** since 1.7.2, `c`, `/`, the `g` keys, `?` and `h` also work in the sidebar and the panes' bars, but **Keyboard Shortcuts** (`?`) and the user guide's table still said "in the message list and the reader". Both now say "in the sidebar, the message list and the reader", and the comments in a new `keys.toml` say the same.

## 1.7.2 — 2026-12-09

Keyboard and composer fixes from @eliasfaltin.

- **`c` and the other window keys work from the sidebar** ([PR #62](https://github.com/PixDevsApps/sealwax/pull/62), thanks @eliasfaltin): New Message (`c`), Search (`/`), the go-to keys (`g` then `i`, `s`, `t`, `d`), Keyboard Shortcuts (`h`, `?`) now also work while the folder list or a pane's bar has the focus, not only in the message list and the reader. Text fields and the composer keep their letters. Sealwax also starts with the focus in the message list, so `c` and `j` work at once.
- **The formatting toolbar is one Tab stop** ([PR #61](https://github.com/PixDevsApps/sealwax/pull/61), thanks @eliasfaltin): Tab from the subject reaches the message in two presses instead of thirteen; inside the toolbar, Left, Right, Home and End move between its buttons.
- **Separate Cc and Bcc buttons** ([PR #64](https://github.com/PixDevsApps/sealwax/pull/64), thanks @eliasfaltin): beside To, **Cc** and **Bcc** each show both fields and put you in the one you clicked.

## 1.7.1 — 2026-12-08

The reader fits narrow windows.

- **Nothing is cut off at the reader's right edge** ([issue #60](https://github.com/PixDevsApps/sealwax/issues/60), thanks @Infinifar): in a narrow window, or with a larger text size, a message's header no longer pushes the reader wider than the window. When there isn't room beside the sender, **Unsubscribe**, the details button, **Reply**, **Reply All** and **Forward** go on a line of their own under it, and the sender's name shows in full. Where the folders, the list and the reader don't fit side by side, the window shows one pane at a time sooner, as it does below 900 px.
- A newsletter designed wider than the reader is still cut off at the reader's edge; fitting such designs to the reader is being looked at separately.

## 1.7.0 — 2026-12-06

Older mail back to the day you choose, or all of it.

- **Load Older Mail…** ([issue #59](https://github.com/PixDevsApps/sealwax/issues/59), thanks @niksabaldun): right-click a folder in the sidebar, or an account's heading for all its folders, and choose **Load Older Mail…** (it's in the command palette too). Pick a day, or **All mail**, and Sealwax brings that mail in from the server in the background, so the list shows it and search finds it by sender, subject and preview; a message downloads in full when you open it. The account's heading shows how far it has come ("older mail 25%"), **Stop Loading Older Mail** in the same menus stops it and keeps what came in, and a toast says when it's done.
- **How far back an account syncs:** **Sync mail from** in Edit Account is 90 days (as before), 1 year or All mail, for IMAP accounts. Choosing a longer range also fills in the folders that already synced. In `accounts.toml` it's `first_sync = "1 year"` or `"all"`.

## 1.6.9 — 2026-12-05

Two fixes, both found and fixed by @lama7.

- **Signed and encrypted messages are sent** ([#50](https://github.com/PixDevsApps/sealwax/issues/50), [PR #57](https://github.com/PixDevsApps/sealwax/pull/57), thanks @lama7): since sending them came in 1.6.1, every signed or encrypted message was refused before it reached the server, and came back to your drafts saying the server refused it. GnuPG's signature and encrypted text now use the same line ends as the rest of the message.
- **A message that couldn't be sent gets its copy in the Drafts folder** ([#49](https://github.com/PixDevsApps/sealwax/issues/49), [PR #58](https://github.com/PixDevsApps/sealwax/pull/58), thanks @lama7): when the server refuses a message for good, it goes back to your drafts, and now its copy goes to the account's Drafts folder on the server too, as when you close a draft yourself. Encrypted drafts still stay off the server.

## 1.6.8 — 2026-12-04

Sealwax speaks Simplified Chinese.

- **Simplified Chinese** ([PR #56](https://github.com/PixDevsApps/sealwax/pull/56), thanks @Infinifar, who translated all of it): choose **简体中文** in **Language…**, or leave it on **System** with a Simplified Chinese desktop (`zh_CN`, `zh_SG`, or plain `zh`). Traditional Chinese locales (`zh_TW`, `zh_HK`) stay in English for now. In `config.toml` it's `language = "zh-CN"`.

## 1.6.7 — 2026-12-04

Sealwax speaks your language: English or Norwegian Bokmål, with more welcome. Older mail loads in a grouped list, and connections to your mail servers use post-quantum encryption where the server offers it.

- **Choose Sealwax's language** ([issue #52](https://github.com/PixDevsApps/sealwax/issues/52)): **Language…** in the main menu chooses the language of Sealwax's menus and messages, or **System** to follow your desktop's language (on Omarchy, what `omarchy language` sets); it's saved as `language` under `[appearance]` in `config.toml` and used from Sealwax's next start. Sealwax speaks English and Norwegian Bokmål: all of its own words and its dates come from a translation catalog, and translations into other languages are welcome ([CONTRIBUTING.md](CONTRIBUTING.md#translating)).
- **Older mail loads in a grouped list** ([issue #55](https://github.com/PixDevsApps/sealwax/issues/55), thanks @niksabaldun, who found the cause): grouped by conversation, sender or domain, scrolling to the end of a folder never loaded its older mail, so a folder whose first sync kept only its newest messages stayed that way. The end of a folder's groups now loads the next older messages as the plain list does, with "Loading older messages…" under the groups. A folder with more than 5,000 groups shows the newest 5,000 and doesn't load more; search finds older mail there.
- **Post-quantum encryption to your mail servers:** Sealwax's connections now use the hybrid post-quantum key exchange `X25519MLKEM768` wherever the server offers it, so mail and passwords recorded in transit today can't be decrypted later by a quantum computer; servers without it connect as before. The TLS library gets its cryptography from AWS-LC instead of *ring* (rustls 0.23.48, [ADR-034](docs/DECISIONS.md#adr-034--tls-crypto-from-aws-lc-rs-with-post-quantum-key-exchange-2026-12-04)).
- **The sidebar's footer** wraps to a second line instead of cutting its words short, and **the reader's date** is never cut short (a long sender name is, first).
- **Updated libraries:** the TLS library Sealwax connects to mail servers with (rustls 0.23.48), its URL reader (url 2.5.9) and a list of certificate authorities that a library Sealwax links carries for other systems (webpki-root-certs 1.0.12; on Linux, Sealwax trusts the system's own list). The updates clear published advisories, none of which reached Sealwax; [SECURITY.md](docs/SECURITY.md) lists what was checked.

## 1.6.6 — 2026-12-03

Mail with a dark design of its own is readable under a dark theme.

- **Dark-mode mail is readable under a dark theme** ([PR #47](https://github.com/PixDevsApps/sealwax/pull/47), thanks @eliasfaltin, who found the cause and wrote the fix): a message with a dark design of its own, such as a bank alert or a calendar invitation, could show white text on a white page when it left its background to the mail program. It now sits on the theme's dark background, as its sender designed it. Messages without a dark design keep the light page.

## 1.6.5 — 2026-11-25

Mail sent through Rackspace is no longer refused as spam.

- **Mail sent through Rackspace is no longer refused as spam** ([PR #44](https://github.com/PixDevsApps/sealwax/pull/44), thanks @jaredmoody, who found the cause and wrote the fix): Rackspace's mail server turned down every message Sealwax sent with "detected sending high likelyhood spam", because of the form of the Message-ID, the unique name each message carries. Sealwax now writes it in the form most mail programs use. A draft or a message waiting in the Outbox from before keeps the one it has; write it again as a new message if Rackspace refused it.

## 1.6.4 — 2026-11-23

You can choose the account a new message from All Inboxes starts from.

- **Choose the account a new message from All Inboxes starts from** ([issue #43](https://github.com/PixDevsApps/sealwax/issues/43), thanks @ocewers): set `default_account` under `[compose]` in `config.toml` to an account's `key` from `accounts.toml`, and New Message in All Inboxes is written from that account and its signature, whichever message is selected, or none. You can still change From in the message. Replies, forwards and new messages from one account's folder keep the account they have; without the setting, All Inboxes still uses the selected message's account.

## 1.6.3 — 2026-11-21

The bar counts the unread mail in your folders, and a click shows where it is.

- **The bar counts the unread mail in your folders, and shows where it is:** the number in Omarchy's bar now takes in the folders under your Inboxes and your own folders, not only the Inboxes, so mail your server files into a folder is counted too; Sent, Drafts, Archive, Junk and Trash are left out. A click on the icon lists each folder with unread mail and how many, by account, and a click on a folder opens Sealwax on it; a right click opens Sealwax. To get the list, run the widget's install line again ([INSTALL.md](INSTALL.md#unread-count-in-omarchys-bar-optional)); the widget you have shows the new number without it. `sealwax --unread` counts the same way, and `sealwax --folder` opens a folder for scripts.

## 1.6.2 — 2026-11-19

Files dragged onto the composer are attached again on Hyprland.

- **Files dragged onto the composer are attached again on Hyprland** ([issue #42](https://github.com/PixDevsApps/sealwax/issues/42), thanks @ocewers): a file dragged from Nautilus or another file manager was turned down by the composer, and over the message's text it went in as its `file://` address. Hyprland up to 0.57.2 offers such a drop only as a move, and the composer took only copies; it now takes both, and the file is always copied, never moved. Images dropped over the text still go into the message itself.

## 1.6.1 — 2026-11-18

Send signed and encrypted mail with your own GnuPG, and two fixes to how PGP signatures are checked.

- **Send signed and encrypted mail** ([issue #32](https://github.com/PixDevsApps/sealwax/issues/32), thanks @mlamoure, who also answered how it should work): **Sign** and **Encrypt** in the composer, with your own GnuPG keyring and gpg-agent, as PGP/MIME. Encrypt needs a key in your keyring for every recipient and never falls back to plain text; unverified keys are used and named under the fields, a verified key is preferred, and when someone has several unverified keys you pick one. Bcc recipients' keys aren't named on the message, and your own key is added so you can read your Sent copy. While Encrypt is on, the draft stays on your computer, not in the server's Drafts folder. A reply to an encrypted message starts encrypted; `pgp_sign`, `pgp_encrypt` and `pgp_key` in `accounts.toml` set an account's defaults and its signing key. **Attach My Public Key** attaches your key. The Subject stays readable. Not in the Flatpak, which can't reach your keyring.
- **Two fixes to PGP signature checking** ([issue #32](https://github.com/PixDevsApps/sealwax/issues/32), thanks @mlamoure, who found and reported both): "Signed by NAME · checked" could appear for a user ID that nobody certified, when someone added it to a key you had certified for its own user ID; now the user ID with the sender's address must itself be valid in your keyring, otherwise the line says "key not verified". And text written around a clear-signed block was shown under the signature line as if it were signed; now only the text GnuPG checked is shown there, and a line says "Text outside the signed part isn't shown" (Show Original has the whole message). The same line appears when an inline encrypted message had text around it. GnuPG's status lines now come through a pipe of their own, apart from its log.

## 1.6.0 — 2026-11-18

Read PGP mail with your own GnuPG, open attached emails in the reader, and hand a message to a program of your own.

- **PGP mail** ([issue #32](https://github.com/PixDevsApps/sealwax/issues/32), thanks @mlamoure): encrypted messages are decrypted when you open them, with your GnuPG keyring and gpg-agent, so your keys stay where they are (hardware keys too) and passphrases go through pinentry; Sealwax keeps no keys. The decrypted text is never saved, searched or quoted in a reply, and its attachments open and save as usual. Signatures are checked: "Signed by NAME · checked" only when the signature is good, your keyring vouches for the key and it is the sender's; otherwise the line says what's missing, and warns when the message may have been changed. Needs GnuPG installed; the Flatpak can't reach your keyring and reads no PGP. Sending signed or encrypted mail comes in a later release.
- **Attached emails open in the reader** ([issue #40](https://github.com/PixDevsApps/sealwax/issues/40), thanks @neuromante): **Open** on an attached `.eml` (a message forwarded as an attachment, or the `postacert.eml` of an Italian certified email, PEC) shows it in Sealwax, with its own attachments, under a bar with **Back**; Escape goes back too. It's shown as safely as any message: no scripts, remote images held back.
- **Open With** ([issue #39](https://github.com/PixDevsApps/sealwax/issues/39), thanks @neuromante): hand the message you're reading to a program of your own, such as a document archive, a script that files the message, or an assistant that summarises it. List each program in `config.toml` as an `[[open_with]]` table with a `name` and a `command`, where `"{file}"` stands for the message's file; **Open With** and the name then appear in the reader's **More** menu and in the palette. The program gets a copy of the message exactly as the server has it, the same file Save as .eml saves, readable by you alone; Sealwax starts it directly, without a shell, and empties the folder the copies are in when it next starts. Nothing is shown until you add one. Not in the Flatpak, whose sandbox can't start programs on your system. The user guide has an example.

## 1.5.3 — 2026-11-17

A security release: lettre 0.11.24, and a stricter check of the server's answer to a sent message.

- **lettre 0.11.24, the library Sealwax sends mail with**, out on 17 November with security fixes. Sealwax had carried its own copy of lettre since 0.4.7 to read the long replies Microsoft 365 sends and, since 1.0.3, to hold a server's reply to a bounded size and time; those fixes are now lettre's own, one of them from Sealwax's report ([GHSA-pmvc-x69f-5p9f](https://github.com/lettre/lettre/security/advisories/GHSA-pmvc-x69f-5p9f)), so the copy is gone. Of lettre's other fixes, one reached Sealwax: a line of only spaces in the server's list of the features it supports crashed the account's background work, which started again after a pause with the account shown offline meanwhile, and the message stayed in the outbox ([GHSA-23wm-4vvw-r7p2](https://github.com/lettre/lettre/security/advisories/GHSA-23wm-4vvw-r7p2)); on port 587 that list comes before the connection is encrypted, so anyone on the network path could send it. Sealwax already guarded against the others in its own code: replies slipped in before encryption on port 587, and a message with a bare line break being read as commands.
- **A server's answer to a sent message is checked more strictly:** an answer of the kind that can only belong to another command (a 3xx) now leaves the send uncertain, so Sealwax asks you to check your Sent folder, where before it was taken as sent.

## 1.5.2 — 2026-11-17

Conversations as one row in the list.

- **Group by Conversation** ([issue #4](https://github.com/PixDevsApps/sealwax/issues/4), thanks @ocewers): choose it in the new **Group by** menu at the end of the filter chips (the button with a list icon), where Group by Sender and Group by Domain are now too, or in the command palette. Each conversation takes one row, from its newest message: the sender, time, subject and preview, how many messages the conversation has, and whether anything in it is unread. Select a row to read the whole conversation. Archive, Delete, Move and Mark as Read act on the conversation's messages in the folder you're looking at (your replies stay in Sent), and the toast says so; Star marks the newest message. **Don't Group** goes back, and the choice is remembered.

## 1.5.1 — 2026-11-16

Mail sends through IONOS again.

- **Sending through IONOS** ([issue #38](https://github.com/PixDevsApps/sealwax/issues/38), thanks @YenZi): messages from an IONOS mailbox (`smtp.ionos.de`) stayed in the outbox, retried every few minutes, and never went out. After the secure connection is made, Sealwax asks the server a second time which features it supports, to learn the largest message it takes; IONOS refuses the repeated question. Sealwax now carries on with what the server named the first time, and the login and the send go ahead. Only the size limit stays unknown for such a server, so a message that's too large is refused by the server when it's sent instead of in the composer.

## 1.5.0 — 2026-11-16

Go to any folder, forward messages as attachments, save searches, see your unread mail in the bar, and sign with an HTML signature.

- **Go to Folder…** (`g` then `f`): a picker over every account's folders, All Inboxes first. Type a few letters, then Enter shows the folder ([issue #12](https://github.com/PixDevsApps/sealwax/issues/12)).
- **Forward as Attachment:** in the message menu, the reader's **More** menu and the palette. It attaches the selected messages whole, as `.eml` files named after their subjects, so the recipient gets them exactly as they came; select several to forward them together.
- **Saved searches:** while a search runs, **Save Search…** (in the palette) keeps it in a new **Searches** section of the sidebar, and a click runs it again. Right-click one to rename or remove it.
- **Your unread count in the bar** ([issue #17](https://github.com/PixDevsApps/sealwax/issues/17)): while Sealwax runs, it shares the number of unread messages in your Inboxes in a small file, so other programs can show it without reading your mail. `sealwax --unread` prints it. A widget for Omarchy's bar is in [`contrib/omarchy-plugin`](contrib/omarchy-plugin): Sealwax's icon with the number beside it, and a click that opens Sealwax.
- **HTML signatures** ([issue #6](https://github.com/PixDevsApps/sealwax/issues/6)): a signature with your name, title, company, phone, website and logo. Right-click the account in the sidebar and choose **Signature…**: fill in the form, choose a logo, check the preview and save. You can also write your own HTML file in `~/.config/sealwax/signatures/` and name it with `signature_html` in `accounts.toml`. Its images go inside the message, never as links. Changing **From** changes the signature, and if the file or an image can't be used, a notice says why and your plain signature is used instead. The user guide has the details.
- **Tidier inside:** addresses are compared the same way everywhere, so `Kari@Example.com` and `kari@example.com` are one person in every check, and an address with international letters in its domain matches its ASCII form. The keyboard's and the window's code moved into a part of their own.

## 1.4.2 — 2026-11-16

Up-to-date building blocks, and easier to find.

- **Updated libraries:** the database library (rusqlite 0.43) and the HTML cleaner Sealwax uses when you reply to or forward an HTML message (ammonia 4.1.9). Both updates clear published advisories, none of which reached Sealwax: it uses your system's SQLite, not the copy the advisory was about, and its HTML cleaner keeps no SVG, MathML or style element. [SECURITY.md](docs/SECURITY.md) lists what was checked.
- **SQLite 3.45.3 or later:** the package now asks for it (3.43 before). Arch Linux and Omarchy have had a newer one for a long time; the Flatpak brings its own.
- **Easier to find:** software centres and app launchers find Sealwax by words such as Outlook, Microsoft 365, Gmail, offline, keyboard and privacy, and its website link is now [Sealwax's page](https://pixdevs.com/omarchy/sealwax/). The user guide stays under **Help → User Guide**.

## 1.4.1 — 2026-11-14

An Undo that could no longer undo is gone from the toast.

- **Undo leaves the toast when its time is up** ([PR #37](https://github.com/PixDevsApps/sealwax/pull/37), thanks @lama7): after **Empty Trash**, or **Delete** in an account's Trash, the toast's **Undo** stands for 7 seconds. A toast stays on screen for as long as the pointer rests on it or the keyboard focus is in it, though, and it went on showing **Undo** after those seconds, when the messages were already deleted for good and Undo could only say that they can't be brought back. The button now goes when its time is up, and the toast stays to be read. Nothing more was ever deleted than you asked for.
- **The keyboard stays with the list:** if **Undo** itself had the keyboard focus when it went, the focus returns to the message list, so its keys keep working.
- **The same after Send:** "Message queued" also kept its **Undo** on screen after the 7 seconds, where a click did nothing at all. It goes too, and the message is sent as before.
- **Other toasts keep their Undo** (archive, move, junk, star, read): those can be undone after the 7 seconds too.

## 1.4.0 — 2026-11-14

Empty Trash.

- **Empty Trash** ([PR #35](https://github.com/PixDevsApps/sealwax/pull/35), thanks @lama7): right-click an account's Trash folder in the sidebar (or press Menu or Shift+F10 on it) and choose **Empty Trash**, the first item there. It deletes the folder's messages for good, here and on the server, including the older mail Sealwax never downloaded, so the folder is still empty when you open it again. Mail you deleted a moment before, still on its way to the Trash, goes too.
- **Nothing asks first:** **Undo** in the toast stands for the usual 7 seconds, as when you delete from the Trash. The toast names the account, since every account has its own Trash, and emptying one leaves the others alone.
- **A key, if you want one:** Empty Trash has no key, but you can give it one in `keys.toml` (`empty-trash`). The key works only while the list shows a Trash folder, not while it shows search results.
- **On a mail server without UIDPLUS**, which can't delete chosen messages alone, emptying the Trash also removes any message another mail program left marked as deleted there.

## 1.3.2 — 2026-11-13

Help, also without a GitHub account.

- **Help in the main menu:** a new **Help** submenu, which opens as you point at it, with **User Guide**, which opens the [online user guide](https://pixdevs.com/guides/sealwax/), **Contact Support…**, **Report an Issue**, which opens a new issue on GitHub, and **About Sealwax**. **Check for Updates…** keeps its own place below it. The command palette has all four too.
- **Contact Support…** shows Sealwax's support address, **support@pixdevs.com**, and a few lines that help find a problem: Sealwax's version, how it was installed, your Linux system and desktop, and how many accounts it has. Nothing about your mail, addresses or servers is in them. Copy either with one click, or, once you have an account, choose **Write to Support** to start the message in Sealwax with those lines in it; nothing is sent until you send it.
- **Can't add an account?** When the setup assistant can't sign in, or Microsoft's sign-in seems stuck, a **Get help from Sealwax's support** button opens the same dialog, so you can write from your webmail.
- **About Sealwax** shows the version, the guide, support and the licence, with the same lines under Troubleshooting.
- **Software centres** now link to the online guide, and Sealwax's description there names the support address.

## 1.3.1 — 2026-11-12

The list on its own, without the reading pane.

- **Hide the reading pane** ([#34](https://github.com/PixDevsApps/sealwax/issues/34)): **Toggle Reading Pane**, in the main menu under Toggle Sidebar and in the command palette, shows the message list on its own beside the folders, in a window of any width. Enter or a double click opens a message in the list's place, and Escape or the back button goes back to the list. The main menu's button moves to the start of the bar, so it is at hand in the list and in a message. A message is marked read when you open it, not when you select it. Sealwax remembers the choice, and the reader beside the list stays the default ([user guide](docs/USER_GUIDE.md#the-window)).
- **The keyboard stays in the list when the window changes width:** when Sealwax's window got narrower or wider past 1280 or 900 px, as it does when a tiling desktop puts another window beside it, the list's keys (`j`, `k`, Enter and the others) stopped working until you clicked a message. The list, or the message you were reading, now keeps the keyboard.
- **One folder the server won't report on no longer hides the rest:** when a mail server refuses to give one folder's message counts, Sealwax lists that folder without them and carries on. Before, the account showed no folders at all. This concerns servers that report on folders one at a time.
- **A build from source prints no warnings:** the eight that came from the two libraries Sealwax carries its own copies of are gone. They were harmless.
- **The Flatpak's install command** now starts from the latest release on GitHub ([INSTALL.md](INSTALL.md#on-other-linux-systems-flatpak)). The Flatpak and its updates come from the same repository as before, and the command 1.3.0 gave keeps working.

## 1.3.0 — 2026-11-11

Sealwax as a Flatpak, for Linux systems other than Omarchy.

- **Install Sealwax on Fedora, Ubuntu, Mint and other Linux systems** with one command, from Sealwax's own Flatpak repository, and get its updates with `flatpak update` or your software centre ([INSTALL.md](INSTALL.md#on-other-linux-systems-flatpak)). The Flatpak follows your system's light or dark style. On Omarchy the package stays the better way: the Flatpak reads Omarchy's theme and Hyprland's corners, but not Omarchy's font, and Start at Login can't work there. Sealwax isn't on Flathub ([why](docs/DECISIONS.md#adr-027--a-flatpak-from-sealwaxs-own-repository-2026-11-11)).
- **Software centres can describe Sealwax:** both packages now carry its AppStream information, with a summary, screenshots and these release notes.
- **No needless reconnect at start:** when the system first says there's no network and corrects itself a moment later, as Flatpak's network monitor does, Sealwax no longer reconnects every account.

## 1.2.2 — 2026-11-11

A security update. Please update.

- **A mail server can't keep Sealwax busy with one long reply:** Sealwax read a long reply again from its start every time another 4 KiB of it arrived, so a reply of a few megabytes without attachments (a long list of flags or search results) could take seconds of processor time, and a server, or anyone on the network before the connection is encrypted, could send one after another. Now Sealwax reads each reply once, when all of it has arrived. And a reply Sealwax can't read no longer makes a copy of itself several times its size in memory ([GHSA-p76c-f9r4-p56x](https://github.com/PixDevsApps/sealwax/security/advisories/GHSA-p76c-f9r4-p56x)).

## 1.2.1 — 2026-11-09

Folders with a backslash or a quote in their name.

- **A folder with `\` or `"` in its name no longer stops the account syncing** ([issue #31](https://github.com/PixDevsApps/sealwax/issues/31), [PR #33](https://github.com/PixDevsApps/sealwax/pull/33), thanks @mlamoure): Sealwax read such a name from the server with its escapes still in it and escaped it again when asking about the folder, so the server didn't know the name. One such folder was enough to leave the whole account empty, as on a Proton Mail Bridge account with a backslash in a folder name. Sealwax now reads the name as the server meant it, and the folder syncs.
- **Certificate checks refuse the distrusted emSign intermediates:** the library that checks mail servers' certificates is updated to `rustls-webpki` 0.103.16 (RUSTSEC-2026-0382).
- **Building from source on ARM needs no edit** ([issue #30](https://github.com/PixDevsApps/sealwax/issues/30)): the package recipe now lists `aarch64`. There's no ARM package to download, and the project hasn't built or run Sealwax on ARM itself.

## 1.2.0 — 2026-11-07

The message list keeps its place.

- **The list no longer jumps** ([issue #29](https://github.com/PixDevsApps/sealwax/issues/29)): in Group by Sender and Group by Domain, new mail, a message read or anything else that changed the groups could throw the selected group to the top of the window, and the arrow keys then went on from near the top of the list. Deleting or archiving a group put the next one at the top as well, and in the plain list the message after a deleted one showed a row lower than the one that went. Now the selected row stays where it is on screen, the arrow keys go on from it, and the row that comes after one you delete takes its place. The list scrolls only to show a row that is out of view.

## 1.1.9 — 2026-11-05

A smoother switch between messages.

- **No white flash when moving to the next message:** going from one message to the next, a newsletter, receipt or other styled message showed a blank white page for a moment, and now and then a glimpse of a message read earlier, before its content came. Now the next message comes on screen as it looks.

## 1.1.8 — 2026-11-05

Dates in Group by, a fix for pinning senders with capitals beyond A–Z, and Sealwax's own tests out of the installed program.

- **Dates in Group by** ([issue #26](https://github.com/PixDevsApps/sealwax/issues/26)): in Group by Sender and Group by Domain each group's row now shows when its newest message came, the way the plain list shows a message's time, next to its counts. And the groups are under the plain list's date headings (Today, Yesterday, This week, This month, Older) by their newest message, with the pinned groups that come first under Pinned above them.
- **Pinning a sender whose address has capitals beyond A–Z works:** pinning a group in Group by Sender for an address such as `ÅSE@example.no` never matched its mail, and the message's menu kept offering Pin Sender. Searching `sender:` for such an address, typed as it is written, found nothing either. Now both match.
- **A quick reply's text isn't kept after it is sent:** for its own tests, Sealwax kept the text of every quick reply, and every `mailto:` link it was handed, in memory for as long as it ran (in the background, that's until you log out). Now nothing is kept unless a test asks for it.
- **Tests out of the installed program:** Sealwax's own tests (the scripts that drive its window, their sample mail and a stand-in for the mail store) were built into the program you install. They're now in a separate test build, so the installed `sealwax` holds none of them, and `sealwax --help` no longer lists `--self-test`.

## 1.1.7 — 2026-11-03

Two fixes, and a pointer for NixOS.

- **Mail servers that speak only the newest IMAP (IMAP4rev2) sync:** such a server answers every search with a newer kind of reply that Sealwax couldn't read, so no folder came. Now Sealwax reads it.
- **No stray "Loading older messages…" under Group by:** while the list asked the server for older mail, that line stayed at the bottom of the window after switching to Group by Sender or Domain, where it meant nothing. Now it shows only over the plain list.
- **Sealwax on NixOS:** INSTALL.md now points to an unofficial NixOS recipe a user shared ([issue #11](https://github.com/PixDevsApps/sealwax/issues/11)). The project doesn't maintain or check it.

## 1.1.6 — 2026-11-03

A look that fits in better.

- **Styled mail gets rounded corners:** a newsletter or receipt narrower than the reader sits on your theme's background, and its corners now take the same rounding as the rest of Sealwax (your Hyprland rounding, or `corner_radius` in `config.toml`). Square themes stay square.

## 1.1.5 — 2026-11-03

Two fixes from contributors.

- **Proton Mail Bridge's mail reads fully** ([PR #28](https://github.com/PixDevsApps/sealwax/pull/28), thanks @chrisonline): Bridge describes some messages in a way that breaks the mail standard (an inline part without details, a forwarded message, a file name with a special character), and Sealwax couldn't read that description. Mail still came, read the slower way, but those messages showed no attachment clip and a large one was downloaded whole. Now Sealwax reads Bridge's way too.
- **Moving mail again after an interruption never deletes a different message** ([PR #19](https://github.com/PixDevsApps/sealwax/pull/19), thanks @alauppe): when a move to another folder was cut off (a suspend, a lost connection), Sealwax finished it by looking in that folder for the messages it had already moved, by their Message-ID, and deleted the originals it found there. Another message with the same Message-ID, such as a resent newsletter, could get the original deleted without it ever having been moved. Now Sealwax checks that the two are the same message, size, date and contents, before deleting, and moves it again if they aren't.

## 1.1.4 — 2026-11-01

A fix for pinned senders, and dark colours for styled mail, both from the issues.

- **A pinned sender brings its domain first in Group by Domain** ([issue #26](https://github.com/PixDevsApps/sealwax/issues/26)): in 1.1.3 only a pinned domain moved its group, so changing a sender's pin in Pinned Senders seemed to do nothing there. Now a domain's group comes first, with a pin, while one of its senders is pinned (always, or while that sender's mail is unread), and Unpin Sender on the group takes off its senders' pins too.
- **Pinned Senders no longer opens empty:** when Sealwax's window was ready before its mail, the list of pins wasn't read until the next pin was made, so the dialog sometimes showed nothing.
- **Styled mail in dark colours** ([issue #27](https://github.com/PixDevsApps/sealwax/issues/27)): newsletters and receipts keep their own design on a light card, which is bright under a dark theme. Set `dark_styled_mail = true` under `[appearance]` in `config.toml` and, when your theme is dark, their light backgrounds turn dark and their dark text light, keeping their colours' hues and readable contrast. Images keep their colours; a message with its own dark design shows that one. Off unless you turn it on.

## 1.1.3 — 2026-10-31

A fix for pinned senders, from the first report on 1.1.2.

- **Pinned senders come first in Group by too** ([issue #26](https://github.com/PixDevsApps/sealwax/issues/26)): in Group by Sender or Group by Domain, a pinned sender or domain now comes first in the Inbox and All Inboxes, with a pin on its row: always, if it's pinned that way, or while it has unread mail. In 1.1.2 a pinned domain's group stayed where its newest message put it.

## 1.1.2 — 2026-10-31

One more idea from the issues, for the mail you mustn't miss.

- **Pin the senders you mustn't miss** ([issue #26](https://github.com/PixDevsApps/sealwax/issues/26)): **Pin Sender** or **Pin Domain** on a message (its right-click menu, the reader's ⋮ menu or the command palette) puts that sender's mail in a **Pinned** section at the top of the Inbox and All Inboxes, newest first, with a pin beside their name everywhere. A pin lasts until you've read the message, then it goes back to its date; choose **Keep Pinned** in the toast to keep their mail at the top for as long as it's in the Inbox. **Pinned Senders…** in the main menu lists your pins, to change or remove them. The section shows the newest 10, so the rest of your mail still shows. Pins stay on this computer.

## 1.1.1 — 2026-10-30

One more idea from the issues, for grouped mail.

- **Act on a whole group at once** ([issue #25](https://github.com/PixDevsApps/sealwax/issues/25)): in Group by Sender or Group by Domain, select a sender's row and Archive, Delete, Move to Junk, Move to…, Star, Mark as Read or Mark as Unread act on all of their mail in the folder you're looking at, with the same keys and Undo as for messages. The reader shows the sender's page with those commands as buttons. With the Unread chip on, they take only the unread mail.
- **Unsubscribe from a sender's row:** Unsubscribe… on a group leaves that sender's list, and the dialog can archive or delete their mail here at the same time.

## 1.1.0 — 2026-10-29

Two new features from the issues, and two fixes for new mail.

- **Group your mail by sender or by domain** ([issue #24](https://github.com/PixDevsApps/sealwax/issues/24)): Group by Sender and Group by Domain, in the command palette, show a folder or All Inboxes as one row per sender, or per domain, with how many messages and how many unread. Open a row to see that sender's mail; Escape comes back. The new search words `sender:` and `domain:` do the same from the search field.
- **Unsubscribe from newsletters** ([issue #14](https://github.com/PixDevsApps/sealwax/issues/14)): an Unsubscribe link in the message's header (also in its right-click menu, the reader's ⋮ menu and the palette) leaves a mailing list the way its sender asks: one click to the sender's server, an email, or their page in your browser. A dialog shows each sender and how before anything is sent. `is:subscription` finds every newsletter, so you can select them all and unsubscribe at once. Mail you already have is read once in the background for the header that makes this work.
- **A mail server that turns down new-mail notifications no longer trips up Sealwax:** Sealwax asks the server to tell it at once when new mail arrives. A server that said no without giving a reason made that part of Sealwax stop with an internal error until the account's next check, two minutes later, with new mail found by asking once a minute meanwhile. Now Sealwax treats a no like a lost connection and asks again a little later ([chatmail/async-imap#151](https://github.com/chatmail/async-imap/issues/151)).
- **New mail keeps coming while Sealwax waits to reconnect:** when the connection that brings new mail at once drops and Sealwax waits before making it again, Sealwax now checks the Inbox every minute meanwhile, as it does with servers that don't announce new mail. Before, new mail could wait for the account's next check, up to two minutes. And a connection that worked for a while is made again at once when it drops, instead of after a wait that grew with every drop since Sealwax started.

## 1.0.6 — 2026-10-27

A security update. Please update.

- **A mail server can't fill Sealwax's memory with an answer that never ends:** when Sealwax asked an incoming mail server something, it read the answer until the server said it was done, however long that took, and kept what it was told. A server could keep answering one question until memory ran short. Sealwax now stops far above any honest answer, at two million responses or 256 MiB (1 GiB when downloading messages), drops the connection and connects again a little later ([GHSA-f9g6-hwxr-7v96](https://github.com/PixDevsApps/sealwax/security/advisories/GHSA-f9g6-hwxr-7v96)).
- **A mail server can't make Sealwax set aside memory for data it never sends:** a server says how long a message is before sending it, and Sealwax set aside that much memory at once, up to 512 MiB, on the server's word alone. On port 143, anyone on the network could also say it in the server's place before the connection is encrypted. Now Sealwax takes memory as the message arrives ([GHSA-f9g6-hwxr-7v96](https://github.com/PixDevsApps/sealwax/security/advisories/GHSA-f9g6-hwxr-7v96)).
- **POP3 accounts hold the server to its word:** a message may now be at most about twice the size the server gave for it, and the list of messages at most 128 MiB, and it must keep coming. A server that sends a line now and then can't keep Sealwax waiting any more; Sealwax gives up and tries again later.

## 1.0.5 — 2026-10-26

- **No more waiting on an address that doesn't answer:** a mail server's name often leads to several addresses, usually an IPv6 one first. When the network dropped everything sent to that first address, as a broken IPv6 route does, Sealwax waited on it until its time to connect ran out and said the server didn't answer in time, without trying the others. Sealwax now starts on the next address after a quarter of a second while the first goes on trying, and uses whichever answers first, for incoming and outgoing mail alike.
- **Large messages open even when the server describes them oddly:** Sealwax downloads a message over 10 MB without its attachments, which needs the server's description of how the message is put together. When Sealwax couldn't read that description, the message didn't open, and neither did the other large messages asked for with it. Now such a message is downloaded whole instead, after a moment's reconnect, and the others open as usual.
- **Sending turned off says so:** when a Microsoft 365 admin turns off SMTP AUTH, the way mail apps send, after you added the account, Sealwax used to keep trying to send without telling you why nothing went. Now the account says "sending off" and a banner says "Sending is turned off" for it and that your organization's admin can turn it on. Your messages wait in the outbox and go once it is on again ([issue #21](https://github.com/PixDevsApps/sealwax/issues/21)'s follow-up).
- **A clear word for a Microsoft account to add again:** since 1.0.3, Sealwax gives a Microsoft sign-in only to Microsoft's servers. A Microsoft account added earlier with another server saved for it then showed as offline, or quietly didn't send. Now it says "needs adding again", and a banner says to remove the account and add it again.
- **For people who build Sealwax themselves:** a development build (`cargo run`) now keeps its own folders, `sealwax-devel` beside the installed Sealwax's `sealwax`, so it never opens your real mail or accounts ([INSTALL.md](INSTALL.md#for-developers-build-from-source)).

## 1.0.4 — 2026-10-25

A security update. Please update.

- **A mail server can't make Sealwax quit any more:** when Sealwax fetches new mail, the server describes how each message's parts are nested inside one another. A description nested a few hundred levels deep, under a kilobyte, made Sealwax run out of room and quit at once, and again at each start while the server kept sending it. Anyone on the network could also send one in place of the server's first line on port 143, before the connection is encrypted. Sealwax now stops at 20 levels: such a message shows without its attachment clip. The fix is imap-proto's own, the library Sealwax reads IMAP with, applied to Sealwax's copy until an imap-proto release has it ([GHSA-wv8g-4592-g5r2](https://github.com/PixDevsApps/sealwax/security/advisories/GHSA-wv8g-4592-g5r2)).

## 1.0.3 — 2026-10-24

A security update. Please update.

- **Microsoft sign-in stays with Microsoft:** when you added a Microsoft 365 account on your own domain, Sealwax could save an outgoing mail server that only an unchecked DNS answer named. The first message you sent then gave that server your account's access token, which lets its holder read and send your mail until it expires, usually within about an hour. Your password and the long-lived sign-in were never sent. Sealwax now sends a Microsoft token only to Microsoft's own servers, and a new Microsoft account always uses the servers its sign-in was checked on. If sending from a Microsoft account stops with an error after this update, remove the account and add it again. Reported privately by FieldsFury Labs ([GHSA-vhrm-52f2-v9v3](https://github.com/PixDevsApps/sealwax/security/advisories/GHSA-vhrm-52f2-v9v3)).
- **A hostile mail server can't tie up Sealwax any more:** an outgoing mail server, or anyone on the network before the connection is encrypted on port 587, could make Sealwax fill its memory with a reply line that never ends, or keep a processor busy for seconds with a reply of many short lines. Sealwax now stops reading a reply line at 16 KiB and reads each reply once. The never-ending line was reported privately by FieldsFury Labs ([GHSA-chx5-p5h3-52m5](https://github.com/PixDevsApps/sealwax/security/advisories/GHSA-chx5-p5h3-52m5)); the fix is in Sealwax's copy of lettre, the library it sends mail with, and has been reported to lettre.

## 1.0.2 — 2026-10-24

- **Links open exactly as written:** a link in a message used to reach the browser slightly rewritten, with its encoded characters undone. Most links didn't mind, but a link that carries another link inside it, as sign-in links from a click tracker do, broke and failed to sign in, while the same link pasted into a browser worked ([issue #22](https://github.com/PixDevsApps/sealwax/issues/22)). Sealwax now hands the browser the link unchanged.

## 1.0.1 — 2026-10-23

- **A clear word when Microsoft 365 won't let mail apps send:** many Microsoft 365 organizations have SMTP AUTH, the way mail apps send mail, turned off, for everyone or for some mailboxes. Adding such an account used to end in "The sign-in didn't work" after a sign-in that had worked ([issue #21](https://github.com/PixDevsApps/sealwax/issues/21)). The setup assistant now says "Sending is turned off for this account" and that your organization's admin can turn SMTP AUTH on for your mailbox; then sign in again. The user guide's "Common problems" says the same.

## 1.0.0 — 2026-10-22

Sealwax 1.0: everything in 0.5.1, checked in daily use with real accounts, in a fresh install and on a live desktop ([the 1.0 release notes](docs/RELEASE_NOTES.md)), and these changes:

- **Hide the folder list:** Toggle Sidebar (Ctrl+Shift+S or F9, or the main menu) now works. It hides the folders so the messages get the room, and brings them back; Sealwax remembers it. Before, the command was listed but did nothing.
- **A clearer icon at small sizes:** at 16 and 24 pixels, as in a bar or a file list, the wax seal's @ turned into a blur; those two sizes now show a bold @ on the seal. The larger sizes are unchanged.
- **The other projects' licenses come with Sealwax:** the package now carries the license texts of the libraries Sealwax is built from, in `/usr/share/licenses/sealwax/THIRD-PARTY-LICENSES.txt`, and each release on GitHub has the same file.
- **One message the server describes oddly no longer stops a folder:** when the server's reply about a message is one Sealwax can't read, Sealwax used to drop the connection and try again forever, so no new mail came ([issue #20](https://github.com/PixDevsApps/sealwax/issues/20), a Zoho account). It now asks for less about that message, and if it still can't read it, leaves that one message out and carries on; the log says which command's reply couldn't be read instead of "i/o error".
- **Sealwax names itself when it looks up your provider:** while you add an account, the lookups of your provider's settings now say they come from "Sealwax" instead of a placeholder left from development. They still carry no version and, apart from your domain's own settings server, not your address.

## 0.5.1 — 2026-10-20

- **Check for Updates:** a new item in the main menu, **Check for Updates…**, asks GitHub which Sealwax is the latest and says "You have the latest version", or shows the command that installs the new one, with a **Copy Command** button: paste it into a terminal and press Enter. Sealwax still never checks by itself, only when you choose it.

## 0.5.0 — 2026-10-20

- **Unread mail in folded subfolders shows:** a folder whose subfolders are folded away now counts their unread mail with its own, as Thunderbird does, so you can see there is new mail inside. Open the folder again and each one shows its own count.
- **Read and move around from the keyboard:** `d` and Shift+D scroll the open message half a screen down and up from the message list, so you can read on without leaving the list ([issue #10](https://github.com/PixDevsApps/sealwax/issues/10)); `l` opens the message, as Enter and `o` do. `g` then `a` goes to All Inboxes, and `g` then `1` to `9` to that account's Inbox, in the sidebar's order ([issue #12](https://github.com/PixDevsApps/sealwax/issues/12)). `keys.toml` can change them (`scroll-message-down`, `scroll-message-up`, `go-to-all-inboxes`, `go-to-account-1` …).
- **Ctrl+W closes the composer:** a new command, **Close Composer**, saves the draft and closes the composer as its Close button does, from anywhere in it. `keys.toml` can give it another key (`close-composer`).
- **Moving between messages keeps up on a slow computer:** when you move with `j`/`k`, a click or Previous/Next, the message you left goes from the reader within 150 ms, as a deleted one already did; the next one shows as far as it is ready and fills in. Before, the old message could stay for up to 3 seconds while the next one was prepared.
- **The first message after starting opens sooner:** Sealwax now starts the part that shows messages as soon as its window is up, instead of when you open your first message, so the first one no longer waits for it.
- **Large messages show at once:** a message too large to download whole no longer waits for its pictures from the server before it shows. Its text is there at once and the pictures appear as they arrive.
- **Spell checking needs `hunspell`:** the package now suggests `hunspell` itself as well as a dictionary such as `hunspell-en_us`; a dictionary alone gave no spell checking. If spelling mistakes aren't underlined in the composer, install both: `sudo pacman -S hunspell hunspell-en_us`.
- **A quieter log:** Sealwax no longer sets a WebKit setting that does nothing and logged a warning each time a message was shown.
- **A word when Microsoft sign-in seems stuck:** many work and school organizations must approve Sealwax before their people can sign in, and Microsoft then shows "Need admin approval" and never sends the browser back. After a minute of waiting, the setup assistant now says so and points to the user guide, which explains what to ask your IT admin. Personal Outlook.com accounts aren't affected.

## 0.4.9 — 2026-10-19

- **Images in mail no longer make your computer look up their links:** WebKitGTK 2.54, the engine Sealwax shows mail with, dropped the switch that turned DNS prefetch off. A message whose images you had allowed could then make your computer look up the names it lists, which tells the sender's name servers that the message was opened. Sealwax now blocks those lookups in every message, images allowed or not.
- **Large messages open and answer faster:** a message too large to download whole (Sealwax keeps its text and leaves its attachments on the server) showed its images only after downloading them again each time you opened it. Now they're kept in memory once downloaded, so the message opens at once the next time. Replying to such a message no longer downloads the whole message, attachments and all, before the address and "Re:" appear: the reply is written from the text Sealwax keeps, and only the images the quote shows are downloaded, or taken from memory when you have just read the message. A forward still downloads the whole message, since it carries the attachments.

## 0.4.8 — 2026-10-13

- **Proton Mail through Proton Mail Bridge:** add your Proton address and Sealwax fills in Bridge's settings and asks for the Bridge password. Bridge makes its own certificate, which your system doesn't trust; the setup assistant shows its fingerprint and asks once whether to trust it, and Sealwax then accepts that one certificate from Bridge and no other. Only a server on your own computer can be trusted this way ([issue #9](https://github.com/PixDevsApps/sealwax/issues/9)).

## 0.4.7 — 2026-10-13

- **A clear answer when Microsoft 365 refuses a message:** some Microsoft 365 servers answer a sent message with a very long line, for example when the From address isn't one the mailbox may send as. Sealwax couldn't read such an answer, so it warned that it didn't know whether the message was sent. Now it reads answers up to 16 times longer and says plainly that the server refused the message, or that it was sent ([issue #2](https://github.com/PixDevsApps/sealwax/issues/2)).

## 0.4.6 — 2026-10-12

Two requests from a user ([issue #8](https://github.com/PixDevsApps/sealwax/issues/8)).

- **See who else got a message:** a message sent to you and others now says so in its header, for example "to me, Tomas Berg and 2 others", instead of just "to me".
- **Reply All by default, if you like:** set `reply = "all"` under `[reader]` in `config.toml` to have Reply (`r`), the first reply button and the quick reply answer everyone the message went to. A new **Reply to Sender** command answers the sender alone.

Thanks to [@ocewers](https://github.com/ocewers) for both ideas.

## 0.4.5 — 2026-10-12

- **A deleted message leaves at once:** when you delete, archive or move the message you're reading, it now leaves the reading pane right away, also on slower computers. Before, it could stay there for a second or two while the next message was prepared; now the next message shows at once and its content fills in as it loads.

## 0.4.4 — 2026-10-12

- **Send from any account:** the From menu of a new message now lists every account's addresses, not only one account's; pick another to send through that account ([issue #7](https://github.com/PixDevsApps/sealwax/issues/7)).

## 0.4.3 — 2026-10-11

Two requests from users.

- **Sealwax opens where you left it:** a new window shows the view you last had, All Inboxes or a folder, also after a restart ([issue #5](https://github.com/PixDevsApps/sealwax/issues/5)).
- **Newest message first, if you like:** set `conversation_order = "newest-first"` under `[reader]` in `config.toml` to see a conversation's latest message at the top, with the reply box above it ([issue #3](https://github.com/PixDevsApps/sealwax/issues/3)).

## 0.4.2 — 2026-10-11

Fixes from the first bug report ([issue #2](https://github.com/PixDevsApps/sealwax/issues/2)), about sending with Microsoft 365.

- **Clearer when Sealwax can't tell whether a message was sent:** if the server's answer doesn't arrive or can't be read (as can happen with Microsoft 365), Sealwax now says so, instead of saying that it stopped while sending. As before, it never sends such a message again without asking you. The warning now also names the message: its subject, account and time.
- **Microsoft accounts: a check on the sending address.** If the Microsoft account you sign in with isn't the address you typed, Sealwax asks which one to send from, instead of saving an account whose mail Microsoft would refuse.

## 0.4.1 — 2026-10-11

A small update for Gmail users.

- **Gmail:** Sealwax no longer asks you to turn on IMAP in Gmail's settings, as Gmail always has it on. [GMAIL.md](docs/GMAIL.md) shows, step by step, how to add a Gmail account with an app password.

## 0.4.0 — 2026-10-09

The first public release. Since 0.3.0:

- **Search your mail** on your own computer, with suggestions as you type. Narrow it down with words like `from:`, `to:`, `subject:`, `has:attachment` and `is:unread`.
- **Notifications** for new mail; click one to open the message.
- **Keeps working in the background:** closing the window doesn't stop new mail from arriving. You can also have Sealwax start when you log in.
- **POP3 accounts**, for mail providers that don't offer IMAP. The mail is kept in folders on your computer, and left on the server unless you choose otherwise.
- **Folders:** make new folders and subfolders, rename them and delete them. Subfolders show as a tree you can fold away.
- **Rules** sort your mail for you: move, copy, star, mark as read, move to Junk or delete messages that match what you choose. A new rule tidies the Inbox right away, and you can undo it. Rules use Sieve, the standard language for mail filters.
- **Your accounts, your way:** give each account a name and a colour, change them later with Edit Account, and fold an account away in the sidebar.
- **Drag the borders** between the sidebar, the message list and the message to the widths you like. The reading column is wider than before.
- **Writing a message** happens in the main window: minimise it, expand it, or keep several messages open at once.
- **Easier on the eyes:** a newsletter narrower than the reading pane now sits on your theme's background instead of a wide white or grey page.
- **Tidier folder list:** housekeeping folders made by other mail programs are hidden (Outlook's sync logs, Notes and Outbox on Microsoft accounts, an empty Mailspring folder).
- **A new icon:** the wax seal.
- **Safer:** a security review fixed three problems, and very deeply nested or very large messages can no longer slow Sealwax down or crash it.
- **Easier to use without a mouse or with a screen reader:** every control has a name, and Go to and Back to List help you move around.
- **A user guide** comes with Sealwax, in `/usr/share/doc/sealwax/USER_GUIDE.md`.
- **Gmail is no longer a listed provider**, and Sign in with Google isn't offered. Use Gmail's own app or website.

**Updating from 0.3.0:** the first start converts your mail store to the new format by itself. The change is one way: 0.3.0 can't open the store afterwards.

## 0.3.0 — 2026-10-06

The first version good enough for daily use: add an account, read whole conversations safely, archive, delete, move and star messages (with Undo, also offline), and write, reply to and send mail with drafts and an outbox you can undo. Not released publicly.

## 0.2.0 — 2026-10-06

Triage and offline changes, on the way to 0.3.0. Not released publicly.
