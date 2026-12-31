# Sealwax user guide

Synced: 2026-10-12

This guide is for people who use Sealwax every day. It describes Sealwax 1.0. Every address and name in the examples is fictional.

- [Installing](#installing)
- [First start and adding an account](#first-start-and-adding-an-account)
- [The window](#the-window)
- [Reading mail](#reading-mail)
- [Triage: archive, delete, move, undo](#triage-archive-delete-move-undo)
- [Folders: new, rename, delete](#folders-new-rename-delete)
- [Writing mail](#writing-mail)
- [Search](#search)
- [Notifications and background mode](#notifications-and-background-mode)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Theme, fonts and corners](#theme-fonts-and-corners)
- [Settings files](#settings-files)
- [Backup and moving to another computer](#backup-and-moving-to-another-computer)
- [Privacy and security](#privacy-and-security)
- [Troubleshooting](#troubleshooting)
- [Getting help](#getting-help)
- [Removing Sealwax and its data](#removing-sealwax-and-its-data)

## Installing

[INSTALL.md](../INSTALL.md) explains every step in plain words: installing Sealwax with one command, updating and uninstalling it, and building it from source.

Sealwax is made for Omarchy 4 (Arch Linux, Hyprland), and also runs on other Linux desktops with GTK 4 and a Secret Service such as gnome-keyring. On other Linux systems the Flatpak is the easy way ([INSTALL.md](../INSTALL.md#on-other-linux-systems-flatpak)); it updates with `flatpak update` or your software centre, so its menu has no Check for Updates….

**Updating.** **Check for Updates…** in the main menu (or the palette) asks GitHub which Sealwax release is the latest and says whether you have it. When a newer one is out, click **Update Now**: Sealwax downloads it and checks that it is signed with Sealwax's release key, your computer asks for its password in a window of its own (Sealwax never sees the password), and once the new version is installed Sealwax starts again by itself. You can close the dialog meanwhile; Check for Updates… then shows how far it got, and the dialog comes back by itself if something goes wrong. While you're writing a message, Sealwax asks first (**Restart Now** or **Later**); what you wrote is saved and opens again. Update Now is there when Sealwax was installed with the package from INSTALL.md (version 1.9.2 or later) and the computer has polkit. **Update in a terminal instead** shows the command that does the same, with a **Copy Command** button: paste it into a terminal, press Enter and type your computer's password when asked, then quit Sealwax (Ctrl+Q) and start it again. Sealwax never checks or downloads by itself.

## First start and adding an account

Start Sealwax from the app launcher, or type `sealwax` in a terminal. Only one Sealwax runs at a time: starting it again shows the window of the one that runs.

With no account yet, the window shows **No accounts yet** and an **Add an account** button, which opens the setup assistant over the window. To bring everything over from another computer instead, see [Backup and moving to another computer](#backup-and-moving-to-another-computer). Later, **Add Account** in the main menu (the menu button at the end of the message list's bar) or in the command palette (F1) opens it again.

### The setup assistant

1. **Email address** and **Your name** (the name the people you write to see); **Account name**, what Sealwax calls the account in the sidebar ("Work", "Personal"; left empty, the address); and **Colour**, one of eight muted colours for the account's heading in the sidebar, or none. The assistant offers the first colour no other account has; Left and Right move between the colours. Then **Next**.
2. **Looking up your provider…** Sealwax finds the server settings itself. It checks, side by side: its built-in list of the big providers, your domain's own HTTPS autoconfig, Mozilla's ISPDB (only the domain is sent), your domain's DNS records (MX and SRV), and finally a few likely server names over TLS. The search stops after 10 seconds at most.
3. **The settings found**, then either a password field or **Sign in with Microsoft**. When the settings came only from your mail provider's servers rather than your own domain, the assistant shows them for you to confirm, with the username. Where a provider gives you an account name that isn't your address, the assistant asks for it.
4. **Checking your login with the server…** Sealwax logs in to the incoming server (IMAP or POP3) and the outgoing server (SMTP) before it saves anything. If the login to settings it found is refused, it tries once more with the other usual username (your full address, or only the part before the @).
5. **Done.** A toast says "Added" and your address, the account's folders appear in the sidebar and its mail starts to sync.

Enter goes to the next step; Escape goes back a step and closes the assistant on the first one. When a login fails, the assistant says why, what to do next and which settings it tried.

Sealwax can't yet send from an address with letters such as ö or é before the @, so the assistant doesn't add one. An account written by hand in `accounts.toml` with such an address still gets its mail, but Sealwax can't send from that address.

The account's settings go into `accounts.toml` ([Settings files](#settings-files)); the password or sign-in token goes into your keyring, never into a file.

### Outlook.com, Hotmail and Microsoft 365: Sign in with Microsoft

Outlook.com and Microsoft 365 accept only Microsoft sign-in for mail apps, so for these addresses the assistant shows **Sign in with Microsoft**:

1. Sealwax opens Microsoft's sign-in page in your default browser and shows "Waiting for the browser…" with **Cancel**. If you closed the tab too soon, **Open the sign-in page again** opens it again.
2. Sign in and approve Sealwax. Sealwax never sees your password; it keeps a sign-in token in your keyring. Your address is not put in the sign-in link.
3. A work or school account may need its organization's admin to approve Sealwax first ([below](#work-or-school-microsoft-accounts)). The browser then shows "Need admin approval" and doesn't come back: after a minute the assistant says "Still waiting for Microsoft." If you leave Microsoft's page without approving, it says "The sign-in was declined".
4. If the Microsoft account you signed in with isn't the address you typed, the assistant asks first ("Not the address you typed"): **Send from** the address you signed in with, or **Keep** the address you typed. Microsoft refuses mail from an address your account isn't allowed to send from, so keep the typed one only if it's an alias or a shared mailbox you may send from. **Back** signs in again.

**The client ID.** Sign in with Microsoft needs a Microsoft client ID: the registration that identifies Sealwax to Microsoft. Sealwax's packages carry one, so with an installed package there is nothing to set up. A build from source has one only if it was given one when it was compiled; you can also give your own in `config.toml`, which wins over a built-in one and applies as soon as you save the file:

```toml
[oauth.microsoft]
client_id = "00000000-0000-0000-0000-000000000000"
```

Without a client ID the assistant says "Microsoft sign-in isn't available in this build of Sealwax yet." and how to set one. [OAUTH-SETUP.md](OAUTH-SETUP.md) shows how to register a client ID in Microsoft Entra. The ID isn't a secret (Microsoft's client for desktop apps is public, and Sealwax keeps no client secret), but keep your own registration out of public repositories.

When Microsoft ends the session later, a banner says that the account "needs you to sign in again", with **Sign in**. A Microsoft account is always an IMAP account in Sealwax; POP3 with Sign in with Microsoft isn't supported.

### Work or school Microsoft accounts

Many organizations don't let their people approve an app themselves when Microsoft hasn't verified its publisher yet, and Sealwax's publisher isn't verified yet. Signing in with such an account, the browser shows Microsoft's **Need admin approval** page instead of coming back to Sealwax, and after a minute the assistant says "Still waiting for Microsoft." Nothing is wrong with your account or with Sealwax: your organization has to approve Sealwax once, and then you sign in as usual. **Cancel** the sign-in meanwhile.

Ask your IT admin to approve Sealwax for your organization (in Microsoft's words, to grant admin consent to it). If Microsoft's page offers to request approval, send that request. Tell the admin what Sealwax asks for: to read and manage your mail over IMAP and send mail over SMTP as you (`IMAP.AccessAsUser.All`, `SMTP.Send`), to stay signed in (`offline_access`), and your name and sign-in name (`openid`, `profile`). The admin needs Sealwax's client ID: it's in the address of Microsoft's sign-in page, after `client_id=`. [OAUTH-SETUP.md](OAUTH-SETUP.md) shows the admin how to approve it. Once approved, choose **Sign in with Microsoft** again.

Personal Microsoft accounts (Outlook.com, Hotmail, Live) aren't affected: you approve Sealwax yourself on Microsoft's page.

### Gmail: with an app password

There is no Sign in with Google, and Gmail isn't on the assistant's own provider list, but Gmail works with an app password, made in your Google account with 2-Step Verification on. The assistant finds Gmail's servers through Mozilla's database; paste the app password into **Password**, spaces and all. Gmail's IMAP is always on, so the assistant leaves out the database's out-of-date "Turn on IMAP" note for Gmail (Sealwax 0.4.0 still showed it; it can be skipped). [GMAIL.md](GMAIL.md) shows every step with pictures. Google Workspace accounts work the same way where the organization's admin allows app passwords and IMAP (not tested).

### iCloud, Fastmail, Yahoo and other app-password providers

Several providers let mail apps in only with an app password, made in the provider's web settings. For iCloud (an app-specific password, with two-factor authentication on), Fastmail, Yahoo, AOL, Yandex and Mail.ru, the assistant names the field **App password** and links the provider's page. For an iCloud address on your own domain, it asks for the username.

Some providers need IMAP turned on in their web settings first (GMX, WEB.DE, mail.com, Zoho and Yandex among them); the assistant says "Turn on IMAP in … settings first." with a link.

Tuta has no IMAP. The assistant says so instead of trying.

### Proton Mail: through Proton Mail Bridge

Proton Mail lets mail apps in only through [Proton Mail Bridge](https://proton.me/mail/bridge), a program that runs on your computer. Install Bridge, sign in to it, and leave it running. Then add your Proton address in Sealwax. The assistant fills in Bridge's settings (127.0.0.1, IMAP on port 1143 and SMTP on port 1025, both with STARTTLS) and asks for the **Bridge password**: the one Bridge shows for the address, not your Proton password. If you changed Bridge's ports or its security, use **Set up manually** with what Bridge shows.

Bridge makes its own certificate, which your system doesn't trust, so the first check stops there. The assistant then shows **Trust this server's certificate?** with the certificate's SHA-256 fingerprint. **Trust and Sign In** checks again and saves the account, and Sealwax accepts that one certificate from Bridge from then on, and no other. **Don't Trust** shows why the check failed. Only a server on this computer (`localhost`, `127.0.0.1` or `::1`) can be trusted this way.

To compare the fingerprint first, ask Bridge for it in a terminal while it runs:

```bash
openssl s_client -connect 127.0.0.1:1143 -starttls imap </dev/null 2>/dev/null | openssl x509 -noout -fingerprint -sha256
```

If Bridge's certificate changes later (after reinstalling it, say), Sealwax stops connecting and the banner says so. Put the new fingerprint from that command in the `certificate` lines of the account's `[account.imap]` and `[account.smtp]` in `accounts.toml` ([below](#accountstoml)), then choose **Retry**.

### Manual settings

**Set up manually** (at the bottom of the assistant) shows every setting:

- **Incoming mail:** IMAP or POP3;
- the incoming server's name, port and security (TLS, or STARTTLS);
- the SMTP server's name, port and security;
- the username, and the password.

The standard ports are filled in for you: IMAP 993 with TLS or 143 with STARTTLS; POP3 995 or 110; SMTP 465 or 587. **Check settings** logs in to both servers before the account is saved. There is no setting without encryption: Sealwax never connects or sends a password without TLS. A server whose certificate your system doesn't trust (a self-signed certificate) can be added only when it runs on this computer, like [Proton Mail Bridge](#proton-mail-through-proton-mail-bridge): the assistant shows its certificate for you to trust. A server elsewhere needs a certificate your system trusts.

### POP3 accounts

Choose **POP3** under **Incoming mail** in the manual settings. (Looking up a provider always proposes IMAP.) While POP3 is chosen the assistant says: "Sealwax downloads new mail to folders on this computer and leaves it on the server. To delete it there after some days, set delete_after_days in accounts.toml."

What a POP3 account does:

- **Local folders.** Its Inbox, Sent, Drafts, Junk, Trash and Archive exist only on this computer. Archive, delete, junk, move, read and star work as for IMAP accounts, on this computer only.
- **On the server.** By default, downloaded mail stays on the server and Sealwax never deletes it there. To change that, edit the account's `[account.pop3]` table in `accounts.toml`: `delete_after_days = 30` deletes a message there 30 days after it was downloaded (1 to 3650 days), and `leave_on_server = false` deletes each message there as soon as it is downloaded.
- **Checking.** Sealwax checks a POP3 server when it starts, every 5 minutes, after a reconnect and when you press Refresh (F5 or Ctrl+Alt+R). It downloads the newest mail first. The first download of an account sends no notifications.
- **Read and unread** are kept by Sealwax on this computer: POP3 can't tell the server.
- **A message over 100 MiB** isn't downloaded: it stays on the server and its row shows only its header. So does one that turns out more than twice as large as the server said.
- **Copies of your sent mail and your drafts** are kept in the local folders, not on the server.
- **The server must support UIDL.** Without it the assistant says "This POP3 server can't keep track of messages": use IMAP if the provider offers it. "The mailbox is busy" means another mail app is downloading from the same mailbox, or the server wants a pause between sign-ins.
- **Removing a POP3 account** deletes its local folders for good, with its sent mail, its drafts and any mail the server no longer has.

### More accounts, removing an account, a password typed again

- **Add Account** (main menu, palette) adds another account. **All Inboxes** at the top of the sidebar shows the Inboxes of every account together.
- **Remove Account** (main menu, palette) asks which account and whether, then deletes the account's mail stored on this computer, its password or token in the keyring and its entry in `accounts.toml`. For an IMAP account the mail on the server stays.
- **Editing `accounts.toml` by hand:** an account whose entry you delete by hand is only detached: it stops syncing and leaves the sidebar, but its local mail and its password stay until the entry comes back or you remove the account in Sealwax.
- **Reorder accounts** by dragging an account heading onto another heading in the sidebar. The dragged account takes that position, and the others shift to make room. You can also right-click a heading and choose **Move Account Up** or **Move Account Down**. In the command palette these commands move the current folder's account. In All Inboxes, select one message to choose its account. Sealwax remembers the order in `layout.toml`. The compact sidebar and **Go to Account 1** through **Go to Account 9** follow it. All Inboxes stays at the top.
- **Edit Account** (main menu, palette, or a right click on the account's heading in the sidebar) changes what Sealwax calls the account and its colour: **Account name** (empty shows the address) and **Colour**, and, for an IMAP account, how far back its mail reaches: **Sync mail from** 90 days (the default), 1 year or All mail ([Older mail](#older-mail)); then **Save**. The name people see on your mail stays. Sealwax writes them as `label`, `color` and `first_sync` on the account's entry in `accounts.toml` ([below](#accountstoml)), which you can also edit by hand; the sidebar follows as soon as the file is saved.
- **A password that stops working** (you changed it, or revoked an app password): a banner says the account "needs you to sign in again", with **Type the password again**. The assistant opens at the password; Sealwax checks the new one on both servers before it keeps it ("Password accepted for …").

## The window

![Sealwax's window in a dark Omarchy theme: folders, the message list and a conversation, with fictional mail](../tools/progress/public/m6-reply-conversation-matte-black-square-2026-10-06.png)

Three panes, left to right:

- **The sidebar:** **New message** at the top; **All Inboxes**; each account with its Inbox, Drafts, Sent, Archive, Junk and Trash and their unread counts, its other folders under **More folders** (other mail programs' housekeeping folders are left out: Outlook's Sync Issues and, on Outlook.com and Microsoft 365, Notes and Outbox; Mailspring's folder while it is empty); at the bottom a summary of the accounts and a button that opens `config.toml`. Click an account's heading (or press Enter, Space, Left or Right on it) to fold its folders away under it; folded, the heading shows the account's unread count. Sealwax remembers which accounts are folded, and the view you last had: a new window opens on it, All Inboxes or a folder, as long as it still exists. Subfolders show indented under their folder by their own name, the Inbox's under the Inbox; a folder with subfolders has an arrow that folds them away (or press Left on it, and Right to open them again); folded, its count adds the unread mail in its subfolders to its own, so none goes unseen, and opened again each folder counts its own. Sealwax remembers the folds too, as it remembers whether **More folders** is open: the sidebar comes back as you left it, also after you rename a folder ([Folders](#folders-new-rename-delete)).
- **The message list:** the search field, the filter chips **All**, **Unread**, **Starred** and **Attachments**, then the messages in sections: Today, Yesterday, This week, This month, Older (in an Inbox, [Pinned](#pinned-senders) first when you have pinned senders). A row shows the sender, the time, the subject, a two-line preview, and marks for unread, starred, attachments and the size of the conversation. The **main menu** button is at the end of the list's bar.
- **The reader:** the selected message's conversation ([Reading mail](#reading-mail)).

The layout follows the window's width, so it works tiled:

| Window width | Layout |
| --- | --- |
| 1280 px or more | Sidebar, list and reader |
| 900–1279 px | A narrow rail of icons and counts instead of the sidebar |
| Under 900 px | One pane at a time, with a back button |

**Drag the borders** between the sidebar and the list, and between the list and the reader, to make a pane wider or narrower; double-click a border to put its default width back. The sidebar takes 160 to 360 px and the list 280 to 640 px, and the reader always keeps room for its toolbar. Sealwax remembers the widths. The message in the reader fills the reader's width up to 1,200 px.

**The list on its own.** If you'd rather see only the list and open a message when you want to read it, choose **Toggle Reading Pane** in the main menu, under Toggle Sidebar (the command palette has it too). The list then takes the reader's room beside the folders, in a window of any width, and the main menu's button moves to the start of the list's bar, before the folder's name. Enter or a double click opens the selected message in the list's place (`o` and `l` open it too), and Escape, `u` or the back button at the start of its toolbar goes back to the list; the main menu's button is beside the back button there, so the menu is at hand either way. A message is marked read when you open it, not when you select it. Choose Toggle Reading Pane again to put the reader back beside the list; the menu shows a check mark while it is there. Sealwax remembers the choice for the next window. The command has no key; `keys.toml` can give it one (`toggle-reading-pane`).

On Hyprland the window has no title bar; on other desktops the window controls sit at the ends of the pane bars.

**Account status.** Each account's heading has its name (the account name you gave it, else its address), a dot and a word: synced, syncing…, offline, sending off, mailbox full, partly synced, needs sign-in, needs adding again or bad certificate; while older mail loads, "older mail 25%" in place of synced. An account with a colour shows its name and its synced dot in that colour; a dot that warns stays the warning's colour. A state that needs you shows as a **banner** across the top of the window, the most important first: no keyring, a certificate that no longer verifies, a sign-in or password needed, an account to add again, sending turned off, a message that may have been sent, a sent message missing from the Sent folder, a full mailbox, folders that aren't up to date, offline. Short results (archived, sent, saved) show as **toasts** at the bottom.

**What syncs.** Sealwax keeps a copy of your mail on this computer, so the list shows at once and works offline. New mail in the Inbox arrives as soon as the server reports it (IMAP IDLE); the account's other folders are checked every couple of minutes, and **Refresh** (F5, Ctrl+Alt+R or the main menu) checks every account now. A folder's first sync keeps its last 90 days of mail (at least 200 messages, at most 5,000), or what the account's **Sync mail from** says (a year, or all mail: Edit Account, `first_sync` in [accounts.toml](#accountstoml)); scroll to the end of the list, grouped or not, to load older messages, 200 at a time ("Loading older messages…"), or use **Load Older Mail…** ([below](#older-mail)) to go further back. Inbox, Sent, Drafts, Archive, Junk and Trash sync by themselves; another folder syncs once you have opened it. The unread counts are the server's, including mail older than what the list holds.

**The command palette** (F1 or Ctrl+Shift+P) lists every command that is available right now; type to filter, Enter runs the selected one, Escape closes it. **Keyboard Shortcuts** (`?`, `h` or Ctrl+?) lists every key and where it works.

### Older mail

**Load Older Mail…** brings a folder's older mail onto this computer, back to a day or all of it, so the list shows it and search finds it. Right-click a folder in the sidebar (or press Menu or Shift+F10 on it) for that folder, right-click an account's heading for every folder of the account that has synced, or choose it in the palette for the folder the list shows. Choose **Back to this day** (a year back at first; set the day, the month and the year) or **All mail**, then **Load**.

- It loads in the background, the same way as scrolling to the end of the list: each message's headers and preview, and the whole message when you open it. Sealwax's other work (new mail, the folder you open, sending) goes first.
- The account's heading shows how far it has come ("older mail 25%"), and a toast says when it is done: "Work: 300 older messages loaded".
- **Stop Loading Older Mail** (in the same menus while it runs, and the palette) stops it; what has come in stays. Quitting Sealwax, or a change to the account (in Edit Account or its entry in `accounts.toml`), stops it too; choose Load Older Mail… again to go on from where it stopped.
- It loads only while the account is connected; a lost connection picks it up again when the account reconnects.
- A POP3 account has all its mail on this computer already, so the command doesn't apply there. Gmail's All Mail is left out of an account's load, since it holds the other folders' mail again; load it from its own menu.
- Neither command has a key; `keys.toml` can give them one (`load-older-mail`, `stop-loading-older-mail`).

To have more mail from the start, set the account's **Sync mail from** in Edit Account: **90 days** (the default), **1 year** or **All mail**. Folders that synced before fill in back to the new choice in the background, with the same progress.

## Reading mail

**Conversations.** Selecting a message shows its whole conversation in the reader, oldest first; set `conversation_order = "newest-first"` under `[reader]` in `config.toml` to have the latest message on top, with the quick reply above it. The selected message, unread ones and the latest are expanded as cards; the others are one-line rows that a click, Enter or Space expands. A conversation of over 100 messages folds its middle ("N earlier messages"). **Expand All Messages** and **Collapse All Messages** are in the reader's More menu and the palette. `n` and `p` move to the next and previous message in the conversation, down and up the screen. A message the reader shows is marked read. A card's details button shows From, Reply-To, To, Cc, the full date and the mailing list.

**HTML mail.** No script in a message ever runs. Plain text and simple HTML take your theme's colours and fonts. A styled message, such as a newsletter or a receipt, keeps its own design on a light "paper" card, and a message with its own dark design shows it under a dark theme. When the design is a column narrower than the reader, the space beside it takes your theme's background instead. To read styled mail in dark colours under a dark theme, set `dark_styled_mail = true` under `[appearance]` in `config.toml` ([Theme, fonts and corners](#theme-fonts-and-corners)). A message designed wider than the reader is shrunk to fit it, to 60 % of its size at the least; a wider one than that scrolls sideways. Printing isn't affected.

**Remote images.** Images and other content from the internet are hidden until you allow them, so a sender can't tell when or where you opened a message. Each message's banner says "Images are hidden so the sender can't tell you opened this.":

- **Show images** loads them for this message until Sealwax quits.
- **Always for this sender** loads them in every message from this address from now on; such a message shows "Images from this sender are always shown." with **Hide**, which forgets the sender.

Allowed images load only over HTTPS and without cookies. A forged From address can borrow a listed sender's permission; the images then tell the forger that you opened the message, which is what remote images always tell.

**Attachments.** Each attachment has a card with its type, name and size, **Open** and **Save**; **Download all** saves every one into a folder. Open copies the file into a private folder and opens it with your default app for its type. A program, script, launcher or installer, or a file whose name hides its type, has a warning sign and only **Save**: "Sealwax won't open this file: it can run programs on your computer. Save it only if you trust the sender." In a large message the attachments download when you ask for them ("Downloading…", with Cancel, and Retry after a failure).

**Links.** Pointing at a link, or moving the keyboard focus to it, shows its real address at the bottom-left of the reader. When a link's text names another domain than the one it opens, or its address hides a name before an @, the reader warns ("The link text and its target differ") and asks "Open this link?" with Cancel as the default. Links open in your browser, never inside Sealwax.

**Print, Show Original, Save as .eml.** **Print…** (Ctrl+P) opens the print dialog with the message and a header (subject, From, To, Cc, Date). **Show Original** (Ctrl+U) shows the message's raw source (its first 512 KiB) with **Save as .eml…**. **Save as .eml…** (Ctrl+S) saves the whole message as a file, suggesting its subject as the name.

**Open With.** Hand the message to a program of your own, such as a document archive or a script that files it: list the program in `config.toml` ([Open With commands](#open-with-commands)), and **Open With** and its name appear in the reader's **More** menu and the palette. The program gets a copy of the message as the server has it, the same file Save as .eml saves. Not in the Flatpak.

**Encrypted and signed mail (PGP).** Sealwax reads PGP mail with your own GnuPG: your keyring, your gpg-agent and its passphrase prompt (pinentry), hardware keys included. Sealwax keeps no keys and no passphrases. An encrypted message is decrypted when you open it, with "Encrypted · decrypted with your key" above it; its attachments open and save as usual. The decrypted text is never saved: not on disk, not in the server's copy, not in search (so searching doesn't find words inside encrypted mail), and replies don't quote it. When it can't be decrypted, the reader says why: none of your secret keys can open it, or the passphrase was cancelled (with **Try Again**). Show Original and Save as .eml give the message as it came, encrypted.

A signed message has a line above it. **"Signed by Ada Lovelace <ada@example.com> · checked"** means the signature is good and your keyring vouches for the key with the sender's address on it: for that address itself, not only for another name on the same key. Anything less says what's missing: "key not verified" (the signature is good, but you haven't certified the key in GnuPG: check its fingerprint with the sender, then sign it with `gpg --lsign-key`), "not by the sender", "the key isn't in your keyring", "expired", "revoked", or "The signature doesn't match: the message may have been changed". The warnings have a warning sign. Sealwax never fetches keys from a keyserver by itself; import them with GnuPG. In a clear-signed text (the signature at the end of the text itself), only the signed part is shown under the line; anything written around it isn't signed, so it's left out, with "Content outside the signed part isn't shown" under the line. The same goes for text and attachments added beside the signed part of any other signed message. Show Original shows the whole message.

Without GnuPG installed, an encrypted message says to install it and signatures show "Signed · not checked". In the Flatpak, Sealwax can't reach your GnuPG keyring, so it reads no PGP; use the Arch package for that. S/MIME is shown but not decrypted or checked. To send signed or encrypted mail, see [Writing mail](#writing-mail).

**Attached messages.** **Open** on an attached email (a `.eml` attachment, such as a message forwarded as an attachment or the `postacert.eml` inside an Italian certified email, PEC) shows it in the reader: its sender, text and attachments, which open and save as usual. A bar above it says "Attached message" with its name and **Back**; Back, or Escape, goes back to the message it came in. An attached message inside it opens the same way. Remote images stay hidden as in any message. Reply and the list's commands act on the message you selected in the list, not on the attached one; to reply to the attached message's sender, save it and open it in your mail. **Save** still saves the `.eml` file.

## Grouping mail by sender or domain

**Group by Sender** and **Group by Domain** (in the **Group by** menu, the button with a list icon at the end of the filter chips, or the command palette) show the folder, or All Inboxes, as one row per sender, or per domain, newest first: an avatar (a sender's is the one their messages have; a domain's shows the domain's initials, `K` for `klatring.example`), the sender's name, their address or domain, how many messages and how many unread, the newest message's time and its subject. The groups are under the same date headings as the plain list (Today, Yesterday, This week, This month, Older), each by its newest message; in the Inbox and All Inboxes the pinned groups that come first are under **Pinned** above them. Grouping by domain counts `news@shop.example` and `orders@mail.shop.example` as `shop.example`. The chips work on the groups too: Unread shows only the senders with unread mail. **Don't Group** goes back to the plain list, and Sealwax remembers your choice for the next start.

Open a row with Enter or a double click to see that sender's mail as a list, with the reader beside it; the search field shows what it found it with (`sender:news@shop.example` or `domain:shop.example`), which you can also type yourself. Escape goes back to the groups. From All Inboxes, an opened group shows that sender's mail in every folder but Trash and Junk.

**Acting on a whole group.** Select a row (click it, or move to it with the arrow keys) and the mail commands act on all of that sender's mail in what the list shows: Archive (`e`), Delete (`#`), Move to Junk (`!`), Move to… (`v`), Star (`s`), Mark as Read (`Shift+I`) and Mark as Unread (`Shift+U`), from their keys, the toolbar, the palette or the buttons the reader shows for the group. With a chip on, only the mail it shows: with Unread, Archive takes the sender's unread mail and leaves the rest. Undo brings it back, as for messages, and the selection goes on to the next sender. **Unsubscribe…** on a group leaves the sender's list, and its dialog can archive or delete their messages here at the same time ("Their 12 messages here: Keep, Archive or Delete").

## Conversations as one row

**Group by Conversation** shows the folder, or All Inboxes, as one row per conversation instead of one row per message, so a long back and forth takes one row. Choose it in the **Group by** menu, the button with a list icon at the end of the filter chips (All, Unread, Starred, Attachments), or from the command palette; the menu ticks the way the list is grouped now, and the button is filled while the list is grouped. A conversation's row looks like a message's, from its newest message here: the sender, the time, the subject and the start of the text, with the number of messages in the conversation beside the time (your own replies in Sent count too, as the reader shows them). The blue dot and bold text mean something in it is unread; the star means one of its messages here is starred, the paper clip that one has attachments. The newest conversations come first, under the same date headings as the plain list.

Select a row and the reader shows the whole conversation, its unread messages opened and marked read, as when you select one of its messages. `j` and `k` (or the arrow keys) go from conversation to conversation, and `n` and `p` from message to message inside it. New mail in the conversation you're reading joins it there.

**What the commands act on.** With a conversation selected, Archive (`e`), Delete (`#`), Move to Junk (`!`), Move to… (`v`), Mark as Read and Mark as Unread act on all of its messages *in what the list shows*: the folder, or All Inboxes. Archiving a conversation in the Inbox moves its messages out of the Inbox; your replies stay in Sent. The toast says what was done, for example "Archived 3 messages of the conversation", with **Undo**. **Star** (`s`) stars only the newest message, and **Reply**, **Reply All** and **Forward** answer the newest message, or the one you're on in the reader.

The chips choose conversations: **Unread** shows the conversations with something unread, but the row and the commands still take the whole conversation, so Archive never leaves half of it behind. A search shows matching messages one per row, as always; Escape comes back to the conversations. **Don't Group** goes back to one row per message, and Sealwax remembers your choice for the next start. In a folder with more than 5,000 conversations, the newest 5,000 are listed, and a line under the list says to search for older mail.

## Pinned senders

Some mail mustn't get lost in the rest: a bill, a school, a club. **Pin Sender** keeps a sender's mail at the top of the Inbox, in a **Pinned** section above Today, and **Pin Domain** does it for everyone who writes from that domain (`trener@klatring.example` and `leder@post.klatring.example` are both `klatring.example`). Both are in the message's right-click menu, the reader's ⋮ menu and the command palette; on a group of Group by Sender or Domain they pin that group.

A new pin lasts **until read**: an unread message from them waits at the top, and once you've read it, it goes back to its date. To keep their mail at the top whether you've read it or not, for as long as it's in the Inbox, choose **Keep Pinned** in the toast that comes after pinning, or **Always** in Pinned Senders…. Archive or delete a pinned message and it leaves the section like any other.

- The section is in every Inbox and in All Inboxes, shows the newest 10 pinned messages, and follows the chips: with Unread, only the unread ones. A pinned sender's older mail stays in its date.
- Every message from a pinned sender, in any folder or search, shows a pin beside the sender's name.
- In **Group by Sender** or **Group by Domain**, the pinned senders or domains come first in the Inbox and All Inboxes, with a pin on their row, by the same rule: always, or while they have unread mail. A pinned domain also brings its senders first in Group by Sender, and a pinned sender brings its domain's group first in Group by Domain. **Unpin Sender** on a domain's group takes off the domain's pin and those of the senders in it.
- **Unpin Sender** (the same menus, on one of their messages) takes the pin off, sender and domain; the toast's Undo puts it back.
- **Pinned Senders…** in the main menu lists every pin, with how long its mail stays at the top (**Until read** or **Always**) and a button that unpins it.

Pins are kept on this computer, for all accounts; your mail server and your other mail apps don't see them. To make a sender stand out on your phone too, a [rule](#rules) can star their mail.

## Unsubscribing

Newsletters and other mailing lists usually say how to leave them in a hidden header (List-Unsubscribe). For such a message, the reader shows an **Unsubscribe** link in the message's header, beside the date; **Unsubscribe…** is also in the message's right-click menu, the reader's ⋮ menu and the command palette. `is:subscription` finds all such mail: search for it, select the results (click the first and Shift+click the last) and choose Unsubscribe… once for all of them.

A dialog lists each sender once, with how Sealwax will unsubscribe, and nothing happens until you choose **Unsubscribe**:

- **One click:** the sender asked for it (RFC 8058), so Sealwax tells the sender's web server directly, naming the server in the dialog. The request carries nothing about you but the address in the link the sender gave.
- **By email:** Sealwax sends the short message the sender asked for, from the account the newsletter came to. The dialog shows the whole message: the address, the subject and the text. It goes to one address only, without your signature; when a sender names several, Sealwax uses another way it offers, or none. It waits in the outbox for a few seconds, so Undo works as for any message you send.
- **On the sender's page:** the sender only offers a web page. **Open Page** opens it in your browser; finish there.

A toast says how it went. Sealwax remembers whom you unsubscribed from, and the dialog says so if their mail keeps coming. Mail you already have stays where it is; a sender may take a few days to stop. A sender can't tell you opened the dialog: Sealwax contacts nobody until you choose Unsubscribe or Open Page.

## Triage: archive, delete, move, undo

| Command | Keys | What it does |
| --- | --- | --- |
| Archive | `e`, `y` | Moves to the account's Archive folder (or, where a server has no Archive but an All Mail folder, into that); unavailable where an account has neither |
| Delete | `#`, Delete | Moves to the Trash; in the Trash (or without one) deletes for good |
| Move to Junk | `!`, Ctrl+J | Moves to Junk; in Junk it is **Not Junk** and moves back to the Inbox |
| Move to… | `v`, Ctrl+Shift+V | Opens a folder picker: type to filter, Up and Down, Enter moves, Escape closes |
| Star or Unstar | `s` | Stars the messages, or unstars them when all are starred |
| Mark as Read, Mark as Unread | Shift+I, Shift+U | Also a click on a message's unread dot (below) |
| Mark Folder as Read | — | A right-click on a folder in the sidebar (or Menu, or Shift+F10), or the palette |
| Empty Trash | — | A right-click on an account's Trash folder in the sidebar (or Menu, or Shift+F10); it is that folder's menu's first item, and it is on no other |
| Load Older Mail…, Stop Loading Older Mail | — | A right-click on a folder or an account's heading in the sidebar, or the palette ([Older mail](#older-mail)) |
| Undo | `z`, Ctrl+Z | Undoes the last action |

The same commands are buttons in the reader's toolbar, and hovering a row shows archive, delete and star for that row. A button that doesn't apply says why in its tooltip ("already archived", "the account has no Junk folder").

**Marking read with the mouse.** Click the blue dot at the start of an unread message's row to mark it read without opening it; the dot goes away. A read message shows a ring there while the pointer is over its row: click it to mark the message unread again. The whole strip at the row's left edge, beside the avatar, takes the click, and its tooltip says what the click does ("Mark as Read (Shift+I)"). It acts on that message alone and leaves the selection as it is, as Shift+I and Shift+U do on a selected message; like them, it shows no toast, and clicking again reverses it. Ctrl+click and Shift+click there still select. In **Group by Conversation** the dot works the same on a conversation's row, for all of its messages in the list, as Mark as Read and Mark as Unread do on a selected conversation: a toast says how many messages it marked, with **Undo**. A sender's or domain's group (Group by Sender or Domain) has no dot to click.

**Undo.** An action that moves messages or changes several shows a toast, such as "Archived 3 messages", with **Undo** for 7 seconds. `z` or Ctrl+Z undoes the last action while it still can be, also after the toast has gone. Deleting for good waits for those 7 seconds before it reaches the server, so it can be undone too.

**Empty Trash.** An account's Trash folder has **Empty Trash** on its sidebar row's menu, first there and nowhere else: it deletes that folder's messages for good, here and on the server, including the mail older than what the list holds that Sealwax never downloaded. The folder is still empty when you open it again. The toast names the account, since every account has its own Trash; emptying one leaves the others alone. **Undo** stands for the usual 7 seconds; after that, the toast says what can't be brought back.

**Several messages.** Ctrl+click adds a message, Shift+click selects a range, and Shift with `j`/`k` or Down/Up extends the selection from the keyboard. `x` or Space selects the message under the cursor and turns the list into a select mode with checkboxes, where `j`/`k` move without changing the selection. Every command applies to every selected message; the reader shows how many are selected, with buttons. Escape leaves the select mode. Move to… can't move messages between accounts.

**Offline.** Every action shows at once, on this computer, and waits for the server when it can't be reached. The offline banner counts what waits ("3 waiting") and Sealwax sends it when the network is back. If a server refuses a change, a toast says so and the messages are back where they were.

## Folders: new, rename, delete

Right-click a folder in the sidebar (or press Menu or Shift+F10 on it) for **New Subfolder…**, **Rename Folder…** and **Delete Folder…**; right-click an account's heading for **New Folder…** at the top of the account. The palette's **New Folder…**, **Rename Folder…** and **Delete Folder…** act on the folder the list shows. None has a key; `keys.toml` can give them one (`new-folder`, `rename-folder`, `delete-folder`).

- **Names.** Type the folder's name and press Enter or **Create** (**Rename**). Sealwax checks the name as you type and says why one can't be used: it is empty, it holds the character that separates folders on that account (`/` or `.`), `*` or `%`, or a line break, a folder beside it has that name already (whatever the case), or it is a name Sealwax hides (Sync Issues, and on Outlook.com and Microsoft 365 Notes and Outbox, at the top of the account; Mailspring). Names may have any other letters, æ, ø, å and emoji included.
- **Special folders** (Inbox, Drafts, Sent, Archive, Junk, Trash) keep their names and places: they can't be renamed or deleted, and neither can a folder that holds one. They can have subfolders. Some servers mark a folder as one that can't have subfolders; New Subfolder is then unavailable, and its tooltip says why.
- **Where a new folder goes.** New Subfolder makes it under the folder; New Folder at the top of the account, or, on servers that keep every folder under the Inbox, under the Inbox.
- **Renaming** a folder renames the folders under it too. Its messages stay, already downloaded, and an open folder stays open.
- **Deleting** asks first: "Delete “Kunder” and everything in it?", with how many subfolders and messages go. **The server deletes them for good**; Cancel is the default. A deleted folder that was shown leaves the list at the account's Inbox.
- **Online only.** An IMAP account's folders change on its server, so the account must be connected: offline, the dialog says so and sends nothing. A POP3 account's folders are on this computer and change at once.
- **The result** shows as a toast: "Created “Reiser”", or why not, a server's refusal in the server's own words. Sealwax subscribes to the folders it makes and renames, so other mail programs that show only subscribed folders see them too.

Move to… shows a subfolder by its own name with the folders above it beside it ("Acme" · "Kunder / 2026").

## Rules

Rules sort new mail for you: move it to a folder, copy it, mark it read, star it, send it to Junk or bring it back from Junk. Each account has its own rules. Sealwax runs them itself, on the mail that arrives in the account's Inbox and Junk while Sealwax runs (background mode keeps it running with the window closed), so they work with every account, Outlook.com and POP3 accounts included. Rules see a message's headers (From, To, Subject, List-Id and the rest), not its text.

**Mail that arrives in Junk** only meets the never-junk list: mail from a sender on it goes back to the Inbox, and nothing else happens to it. Your own rules and the always-junk list act on the mail that arrives in the Inbox, so no rule of yours (a Not junk action included) takes spam out of Junk. Applying the rules to Junk does the same: only never-junk senders' mail comes back.

**The message menu.** Right-click a message (or press Menu or Shift+F10 on it) for **Reply**, **Reply All** and **Forward** (**Reply All**, **Reply to Sender** and **Forward** with `reply = "all"`); **Archive**, **Delete**, **Move to…** and **Move to Junk** (**Not Junk** in Junk); **Mark as Read** or **Unread** and **Star** or **Unstar**; and the rules' commands: **Create Rule from Message…**, **Always Junk Messages from** *the sender* and **Never Junk Messages from** *the sender*. A message you right-click that isn't selected is selected first; one in a selection acts with all the selected messages.

**Always junk and never junk.** *Always Junk Messages from* puts the sender's address on the account's always-junk list and moves the messages to Junk at once; mail from that address goes to Junk from now on. *Never Junk Messages from* puts it on the never-junk list and brings the messages back from Junk to the Inbox; mail from that address that lands in Junk (your provider's spam filter put it there) comes back to the Inbox. The toast says what happened, and **Undo** (or `z`) takes back both the move and the list. An address on one list leaves the other.

**The Rules dialog.** **Rules…** in the main menu or the palette shows the rules of the account the list shows; right-click an account's heading for that account's. Every change is saved at once.

- **New Rule** opens the editor: a name, "If all / any of the following", conditions and actions. A condition reads From, To, Cc, To or Cc, Subject, List-Id, Reply-To, any header by its name ("A header…") or the size, and compares it: contains, doesn't contain, is, isn't, begins with, ends with, or matches (`*` for any text, `?` for one character). "From is" compares the address alone (`kari@example.test`); "From contains" reads the name too. With no condition the rule acts on every message. Actions: Move to folder, Copy to folder, Mark as read, Star, Move to Junk, Not junk, Delete (to the Trash: rules never delete for good), and Stop processing more rules. **Save** stays unavailable until the rule is complete, and says what is missing.
- **A rule you save runs at once on the mail already in the account's Inbox**, alone: a new rule, or one whose conditions or actions you changed (not one that is switched off). What it moves leaves the Inbox and shows only where it went; a toast in the dialog says so ("Moved 2 messages from Inbox to Kunder", or "No message in Inbox matches “Kunder”"), with **Undo**, which `z` and Ctrl+Z in the main window also do while it is your last action. The moves reach the server after a few seconds, as your own moves do.
- **Create Rule from Message…** fills a new rule in from the message: "From is" its sender, or "List-Id contains" its list for mail from a mailing list, and a move to a folder for you to choose.
- Each rule shows its name and what it does in one line, an on/off switch, **Move Up** and **Move Down** (rules run in order; Stop ends the run), **Edit** and **Delete** (with Undo).
- **Always junk** and **Never junk** list the senders, each with a remove button, and a field to add an address, or a domain for every address at it (`example.test`).
- **Apply to Folder…** runs the rules now on every message a folder holds; so does **Apply Rules to This Folder** in a folder's right-click menu or the palette (on the folder the list shows). A toast says how many messages the rules changed, with **Undo**. Apart from a rule you just saved, rules don't run on the mail an account had when it was set up unless you apply them.

**The file.** An account's rules are a Sieve script (RFC 5228, the standard language for mail filters, which Dovecot, Fastmail, Roundcube and others use), `~/.config/sealwax/rules/<key>.sieve` (the account's `key` in `accounts.toml`), written in Roundcube's form (`# rule:[Name]` above each rule). You can edit it in a text editor; Sealwax reads it again at the next new mail, and the dialog shows what it recognises. Parts it doesn't recognise as rules show as "Written by hand" and run as written; the dialog then says "Edited by hand" and has **Open File**. Sealwax runs `require`, `if`/`elsif`/`else`, `stop`, `keep`, `fileinto` (with `:copy`), `discard`, `addflag`/`setflag`/`removeflag`, and the tests `address`, `header`, `exists`, `size`, `allof`, `anyof`, `not`, `true`, `false`, `hasflag` and `environment` (`imap.mailbox`); a script that uses anything else, or doesn't parse, runs nothing. Then a banner says "Rules in *account* can't run" with the line, the column and what is wrong, and **Open File**; it goes when the file is fixed. If the file changes in a text editor while the Rules dialog is open, the dialog shows the file again instead of writing over it.

**Folders.** Renaming a folder in Sealwax takes the rules that file into it along; deleting one leaves them, and a rule filing into a missing folder leaves the message where it is (the dialog marks the folder "missing").

The rules' commands have no keys; `keys.toml` can give them one (`edit-rules`, `new-rule-from-message`, `junk-sender`, `trust-sender`, `apply-rules`).

## Writing mail

**The composer.** **New message** (or `c`, Ctrl+N) opens a composer at the bottom right of the main window, over the mail, as in Gmail. It has:

- the **From** chip: every account's address and its other identities. A new message starts from the account the list shows (in All Inboxes, the account `[compose]` `default_account` names in `config.toml`, else the selected message's, else the first account's); picking another account's address sends it through that account, which then keeps the draft and its Sent copy;
- **To**, with **Cc** and **Bcc** buttons to add those fields; recipients become chips, and suggestions come from the addresses in your mail, people you have written to first;
- **Subject**;
- a formatting toolbar (one Tab stop, with Left, Right, Home and End moving between its buttons): paragraph style (Paragraph, Heading 1–3, Preformatted), bold, italic, underline, strikethrough, bulleted and numbered lists, link, quote, indent, outdent, clear formatting and undo;
- the body;
- attachments, "Draft saved" with the time, and **Send** (Ctrl+Enter).

The buttons at the right of its header **minimize** it to a bar at the bottom of the window (it shows the subject; click the bar to open it again), **expand** it to a larger card in the middle of the window (click beside it, or **Shrink**, to put it back), and **close** it, keeping the draft (**Close Composer**, Ctrl+W, does the same from the keyboard). You can have several open at once: each new one opens to the left of the others, and the oldest minimize when there is no more room. In a narrow window the composer fills the window. While you write, the window's own shortcuts still work: Ctrl+N starts another message, and the command palette (Ctrl+Shift+P or F1) also lists the composer's commands. Minimizing or closing the composer puts the keyboard focus back where it was. Without a Sealwax window open (a `mailto:` link, `sealwax --compose`), the window opens with the composer in it. Closing the window keeps every draft in it.

Pasted text keeps simple formatting and loses the rest; **Paste as Plain Text** (Ctrl+Shift+V) pastes it without any. **Link…** (Ctrl+K) on a selected web or email address fills in the address for you, so Enter links it. Spell checking works when `hunspell` and a hunspell dictionary for your language are installed (`sudo pacman -S hunspell hunspell-en_us`, for example); the languages come from your locale.

**Reply, Reply All, Forward.** `r` (Ctrl+R), `a` (Ctrl+Shift+R) and `f` (Ctrl+L), or the three buttons on each expanded message's card. They answer the message you are on in the reader. Reply answers the sender, or the message's Reply-To address when it has one (mailing lists and support desks often set one); replying to a message you sent answers the people you sent it to. A message from your own address with someone else in Reply-To, as a website's contact form often sends, is answered to them. Reply All answers the same, plus everyone else the message went to (its Cc stays Cc), except you. A reply goes out from the address the message was sent to, when that is one of your identities. A message's header shows whom it went to besides you: "to me, Tomas Berg and 2 others".

**Reply All by default.** Set `reply = "all"` under `[reader]` in `config.toml` to have Reply (`r`, Ctrl+R, the first button on a card and the quick reply) answer everyone, as Reply All does; a message sent to you alone is answered as before. The card's second button is then **Reply to Sender**, which answers the sender alone; it is in the palette and the message menu too, without a key (`keys.toml` can give it one: `reply-sender`).

**Quick reply.** Under a conversation there is a plain-text box, "Reply to" and a name. Ctrl+Enter sends; **Open Reply in Composer** (Ctrl+Shift+E) moves what you typed into a full composer. What you type is saved as a draft, so it is there again after a restart.

**Drafts.** Sealwax saves a draft while you type, at most a few seconds behind you, and keeps a copy in the account's Drafts folder on the server (on this computer only for POP3 accounts). Closing the composer keeps the draft; a new message closed before you put anything in it is thrown away. A file or image that is still being added is waited for. If a file can't be added or the draft can't be saved, the composer opens again and says so; when you close the window or quit, Sealwax stays open and asks whether to keep editing, try again or go without it. **Discard Draft** deletes it, and asks first when there is something to lose. A message in a Drafts folder opens in the composer with Enter, `o` or a double click, or **Edit draft** on its card.

**Attachments.** **Attach File…** in the composer's header, or drag files onto the composer. An image pasted into the text goes into the message itself. Sealwax knows how large a message your outgoing server takes: a message that is too large shows a warning and isn't sent ("Not sent: … is more than this account's server takes").

**Forward as Attachment.** In the message menu (right-click a message), the reader's **More** menu and the palette: a new message with the selected messages attached whole, as `.eml` files named after their subjects, so the recipient gets them exactly as they came, headers and attachments included. It works on several selected messages at once; the subject is the first message's, with "and 2 more" for the others. Only the server's original is attached: when a message Sealwax keeps only as its text can't be downloaded (offline), it says so and attaches nothing. It has no key; `keys.toml` can give it one (`forward-as-attachment`).

**Identities and signatures** are set in `accounts.toml` ([below](#accountstoml)): `signature` on an account, and an `[[account.identity]]` table for each other address the account sends from, with its own name and signature. A signature is plain text, put under what you write after a `-- ` line.

**HTML signatures.** The easy way: right-click the account's name in the sidebar and choose **Signature…** (it is in the palette too). It makes a simple designed signature: your picture at the left (a photo, shown round, or a logo), your name in bold, your title and company in grey and the icons of your social profiles (LinkedIn, X, GitHub, Instagram, Facebook, YouTube) as links, then a thin line and your address, phone, email and website, each after a small grey icon. It sets no text colour but that grey and no background, so it reads in light and dark mail alike: the text takes the colour of the reader's mail program. Fill in what you want (every field is optional), choose a picture (PNG, JPEG or GIF, up to 1 MB), and check the preview, which shows it as light and as dark mail; **Save** makes the signature and every new message from that address has it. In the composer it can't be edited: change it in the form. An account that sends from several addresses lets you pick the address at the top. **Remove Signature** stops using it (its files stay). The form keeps what you typed, so it opens with it next time; a signature you wrote by hand is never overwritten: the form makes its own file and uses that instead.

For a signature the form can't make, write it as an HTML file in Sealwax's signatures folder, `~/.config/sealwax/signatures/`, with its images beside it, and name the file with `signature_html` on the account or identity:

```text
~/.config/sealwax/signatures/work/signature.html
~/.config/sealwax/signatures/work/logo.png
```

```toml
signature_html = "work/signature.html"
```

In the file, an image names its file the way a web page does, `<img src="logo.png" alt="Acme">`, relative to the HTML file; Sealwax sends each image inside the message (as an inline part), never as a link or a path on your computer. When you start a message, reply or forward, the composer shows the signature as it will be sent, under what you write and above the quoted message, and changing **From** puts the other address's signature in its place.

- **What it keeps,** for a file you write yourself, is what the composer itself can write: bold, italic, underline, strikethrough, links (web and `mailto:`), lists, tables and line breaks. Colours, fonts, sizes and other styles are left out, and so are scripts, forms and anything that would load from the internet, including images on a web address.
- **Images:** PNG, JPEG or GIF files of at most 1 MB each, at most ten, in the HTML file's own folder or below it. The file itself can be at most 256 KB.
- **The plain-text part** of the message is made from the HTML, as for the rest of what you write.
- **When it can't be used** (the file or an image is missing, an image is something else than PNG, JPEG or GIF, or a path leads outside the folder), a notice says why and the plain `signature` is used instead, if there is one. Nothing broken is ever sent.
- **Drafts** keep the signature as it was put in, images included, so changing the file later changes new messages only. The quick reply under a conversation, which is plain text, uses the plain `signature`.

**Sending.** Send closes the composer and the main window shows "Message queued" with **Undo** for 7 seconds (`z` and Ctrl+Z work too); Undo puts the draft back in a composer. Then "Message sent". Without a network, the message waits in the outbox and goes when the network is back. A copy goes into the Sent folder, unless the server files one itself (Outlook.com and Microsoft 365 do).

- **Sent at most once.** If Sealwax stopped, the connection broke, or the server's answer couldn't be read while a message was going out, Sealwax can't know whether the server got it, and the banner says which of these happened, naming the message by its subject, account and time ("“Quarterly report” from Work (today at 14:32)"). Instead of sending it again by itself, it shows a banner, "A message may have been sent", with **Choose…**: Send Again, It Was Sent, Back to Drafts or Later. Look in your Sent folder, or ask a recipient, before you send it again.
- **A sent message is never dropped because the Sent folder won't take it.** If the mailbox is full, the server refuses the copy or the account has no Sent folder, the message has still been sent, and Sealwax keeps it on this computer and tries again every half hour. The banner "A sent message isn't in your Sent folder" says which it is, and **Choose…** offers Try Saving Again (only the copy is saved; the message isn't sent again), Save to a File… (as `.eml`), Don't Keep It or Later. When several messages wait, **Next Message** goes through them. They are still there after Sealwax has been closed and opened again.
- **A large message you forward or edit** (over about 10 MB) is downloaded whole first, since Sealwax keeps only its text on this computer. If that doesn't work, a forward asks first: it names the files it can't include, and **Cancel** makes no draft while **Forward Without Files** goes on without them. A draft written in another mail program doesn't open until Sealwax is online, so editing it can't lose its attachments.
- **A send that failed for good** (the server refused a recipient, for example) shows a toast that says why; the message is back in your drafts, and **Open** opens it. If Sealwax stopped while it was preparing a message to send, the message comes back the same way the next time Sealwax starts, and isn't sent until you send it again.

Outgoing mail carries no name of your computer and no Bcc header, and Sealwax adds no "sent with" field.

**Signed and encrypted mail (PGP).** The composer's **Sign** and **Encrypt** buttons, beside Attach File… (also **Sign Message** and **Encrypt Message** in the palette, with no keys by default), sign and encrypt with your own GnuPG, as reading does: your keyring and gpg-agent, passphrases through pinentry, hardware keys included. The message goes as PGP/MIME, which other PGP mail programs read.

- **Encrypt** needs a key in your keyring for every recipient: a key with their address that isn't expired, revoked, disabled or marked as not to be trusted. Keys you haven't verified are used too, and the line under the fields names those recipients ("Key not verified: …"), so you can check the fingerprint with them. When an address has a verified key and unverified ones, the verified one is used; when it has several unverified ones, Send asks which ("Which key for …?"), and the draft remembers your choice. A recipient without a key stops the send, and the composer names them; Sealwax never sends in plain text by itself, so turning Encrypt off is your own step. Your own key is added, so you can read your Sent copy. Bcc recipients are hidden recipients: the message doesn't name their keys.
- **Sign** uses your secret key for the From address. If you have more than one, name the one to use as `pgp_key` in [accounts.toml](#accountstoml).
- **The Subject stays readable**, as most mail programs do by default; the text and the attachments are encrypted.
- **Drafts:** while Encrypt is on, the draft stays on this computer: it isn't saved in the server's Drafts folder, and a copy saved there before is removed. Turn Encrypt off, and it's saved there again.
- **When it starts on:** off for a new message, unless the account's `pgp_sign` or `pgp_encrypt` says otherwise. A reply to an encrypted message starts with Encrypt on (and Sign, if the message was signed); so does the quick reply, which says so if a key is missing.
- **Signing asks for your passphrase** when the message goes out, after the 7 seconds of Undo, unless gpg-agent still holds it. If you cancel, the message isn't sent and comes back to your drafts.
- **Attach My Public Key** (the palette) attaches your public key, as `OpenPGP_0x….asc`, so a recipient can encrypt to you.

It needs GnuPG installed. In the Flatpak, Sealwax can't reach your keyring, so the buttons can't be used; use the Arch package for PGP.

**`mailto:` links.** `sealwax mailto:someone@example.com` opens a composer with the link's address, subject and text; links in your browser do the same once Sealwax is the default mail app. **Make Sealwax the Default Mail App…** (in the palette) says what it changes and how to undo it, and asks first; only an installed Sealwax can be the default. Attachments named in a `mailto:` link are always ignored. `sealwax --compose` opens a new message.

## Search

Press `/` or Ctrl+F (or click the search field) and type: the results follow every key. Escape ends the search. The chips filter the results too.

| Operator | Finds | Example |
| --- | --- | --- |
| `from:` | The sender's name or address | `from:anna` |
| `sender:` | Mail from exactly this address | `sender:news@shop.example` |
| `domain:` | Mail from this domain or any of its subdomains | `domain:shop.example` |
| `to:` | A recipient's name or address | `to:team@example.com` |
| `subject:` | Words in the subject | `subject:invoice` |
| `has:attachment` | Messages with attachments | `has:attachment` |
| `is:unread`, `is:read`, `is:starred` | Unread, read or starred messages | `is:unread` |
| `is:subscription` | Newsletters and other mail you can unsubscribe from | `is:subscription` |
| `before:` | Sent before a day | `before:2026-10-01` |
| `after:` | Sent on or after a day | `after:2026-09-01` |

- **Words and phrases:** plain words are searched in the subject, the sender and recipients, the text and the attachments' names. `"quoted words"` must appear together. The last word you are typing counts as the start of a word until you type a space.
- **Leaving things out:** `-word`, `-"a phrase"`, `-has:attachment` and `-is:unread` exclude; `-before:` reads as `after:`.
- **Days** are local days, written `2026-10-01`, `2026/10/01`, `1.10.2026`, `2026-10` (its first day) or `2026` (1 January).
- **Letters:** æ and ø are found whether you type them or not (`blabaersyltetoy` finds "blåbærsyltetøy"). `has:attachments` and `is:flagged` work as aliases.

**Suggestions** open under the field as you type: the operator that two letters start, the values of `has:` and `is:`, people from your contacts after `from:` and `to:`, and days after `before:` and `after:`. Down with no suggestions open lists every operator. Down and Up choose, Tab takes the chosen suggestion (or the first), Enter takes a chosen one and otherwise goes to the results, and Escape closes the suggestions (a second Escape ends the search).

**Where it searches.** In a folder, a search covers that folder, and a row under the chips offers **Search in** that folder or **All folders**. In All Inboxes it covers every folder. A search of every folder leaves out Trash and Junk (search inside them to find their mail).

**Saved searches.** While a search runs, **Save Search…** (in the palette, no key; `keys.toml` can give it one: `save-search`) keeps it under a name, the query by default, in a **Searches** section of the sidebar under All Inboxes. Clicking it shows its folder and runs the search again: a search of one folder runs there, and a search of every folder, or one made from All Inboxes, runs from All Inboxes. Right-click a saved search (or press Menu or Shift+F10 on it) to **Rename Search…** or **Remove Search**. Up to 50 are kept, in `layout.toml` with the window's layout ([where Sealwax keeps things](#where-sealwax-keeps-things)); they follow a folder you rename. Saved searches show in the full sidebar, not in the narrow one.

**What it searches.** Search runs on this computer, over the mail Sealwax has stored: every synced message's headers and preview, and the full text of messages that have been downloaded (Inbox mail from the last 14 days downloads in the background; other messages when you open them; text past the first 256 KiB of a message isn't indexed). Searching on the server comes in a later version. **Rebuild Search Index** (in the palette) indexes the stored mail again; search keeps working while it runs.

## Notifications and background mode

**New-mail notifications.** New unread mail in an Inbox shows a desktop notification with the sender as its title and the subject as its text. None shows while Sealwax's window is focused on that Inbox or on All Inboxes. Up to three show one by one within 30 seconds; more become one notification, "N new messages", naming the senders. A click opens the message in Sealwax, with a new window if none is open. A notification goes away when its message is read, moved or deleted anywhere. Archive and Mark Read buttons show only where the notification server shows buttons; Omarchy's doesn't. The first sync of an account sends none; mail that arrived while Sealwax wasn't running is notified when it starts.

In `config.toml`, `[notifications] show = "count"` shows only "New mail" and how many messages came, never a sender or subject; `enabled = false` turns notifications off. Omarchy's notification server keeps recent notifications in `~/.local/state/omarchy/notifications/`, so the count mode keeps senders and subjects out of that folder too.

**Background mode.** Closing the window leaves Sealwax running, so mail keeps syncing and notifications keep coming. The first time, a notification says "Sealwax keeps running" and how to quit. Starting Sealwax again (the launcher, a key binding, `sealwax`, a notification) shows a new window at once.

- To **quit**, press Ctrl+Q in a Sealwax window, choose Quit in the main menu, or run `pkill -TERM -x sealwax`. Open drafts are saved first.
- To make closing the window quit, set `enabled = false` under `[background]` in `config.toml`.

**Start Sealwax at Login** (a check item in the main menu, and in the palette) asks first, then writes `~/.config/autostart/io.github.pixdevsapps.Sealwax.desktop`, which runs `sealwax --background` at login: Sealwax starts without a window, so mail syncs from the start. Turning it off deletes that file. A change takes effect at your next login. `sealwax --background` does the same by hand.

**The unread count for other programs.** While Sealwax runs, with or without a window, it keeps the number of unread messages in your Inboxes, the folders under them and your own folders in `$XDG_RUNTIME_DIR/sealwax/unread.json`, and removes the file when it quits; Sent, Drafts, Archive, Junk and Trash, and the folders under them, aren't counted. (All Inboxes in the sidebar still counts the Inboxes alone, so the bar's number can be larger.) A bar widget or a script can show it without reading your mail and without starting Sealwax. `sealwax --unread` prints the number, and exits 1 when Sealwax isn't running. The file also gives each account's number, by the account's label (an account without one is "Account 2", never its address), and each of its folders with unread mail, with the folder's key: `sealwax --folder KEY` (`folder-42`, say, or `all-inboxes`) opens Sealwax on that folder. For Omarchy's bar there is a widget in [`contrib/omarchy-plugin`](https://github.com/PixDevsApps/sealwax/tree/main/contrib/omarchy-plugin): Sealwax's icon with the number beside it, nothing at 0; a click lists the folders with unread mail by account, a click on one opens Sealwax there, and a right click opens Sealwax ([issue #17](https://github.com/PixDevsApps/sealwax/issues/17)). [INSTALL.md](https://github.com/PixDevsApps/sealwax/blob/main/INSTALL.md#unread-count-in-omarchys-bar-optional) has the one line that adds it to the bar. In the Flatpak the file is in `$XDG_RUNTIME_DIR/app/io.github.pixdevsapps.Sealwax/`.

On Omarchy you can open Sealwax with a key binding (SUPER+SHIFT+E, say) and add it to the Omarchy menu: [INTEGRATIONS.md](INTEGRATIONS.md#hyprland) has snippets to paste into your own Hyprland and menu files (Sealwax never edits them itself; the snippets are not tried on a live desktop yet).

## Keyboard shortcuts

Where a key works depends on the key:

- **One-key shortcuts** of message commands (`e`, `j`, `#` …) work while the message list or the reader has the keyboard focus. Those of window commands (`c`, `/`, the `g` sequences, `?`, `h`) work anywhere in the **panes**: the sidebar, the list, the reader and their bars. Text fields and the composer keep their letters.
- **Keys with Ctrl or Alt, and F-keys,** of window commands (Compose's Ctrl+N, Search's Ctrl+F, the palette, Refresh, Quit) work anywhere in the window. The message commands' Ctrl keys (Ctrl+J, Ctrl+R …) work in the list and the reader.
- **The composer's keys** all use Ctrl.
- **Two-key sequences** such as `g` then `i`: the second key must follow within 1.5 seconds; a mistyped sequence does nothing.

Every key works on the US and Norwegian layouts without AltGr, none uses Super (it belongs to Hyprland), every key that needs Shift for its symbol (`#`, `/`, `!`, `?`) has an alternative without one, and every F-key has an alternative.

The full keymap, with each command's name in `keys.toml` (a test keeps this table identical to the keys Sealwax installs):

<!-- keymap table: generated from the registry -->
| Category | Command | Keys | Keys work | `keys.toml` name |
| --- | --- | --- | --- | --- |
| Navigation | Next Message | j, Down | j: list and reader; Down: the list's own | `next-message` |
| Navigation | Previous Message | k, Up | k: list and reader; Up: the list's own | `previous-message` |
| Navigation | Next Message in Conversation | n | list and reader | `next-in-conversation` |
| Navigation | Previous Message in Conversation | p | list and reader | `previous-in-conversation` |
| Navigation | Scroll Message Down | d | list and reader | `scroll-message-down` |
| Navigation | Scroll Message Up | Shift+D | list and reader | `scroll-message-up` |
| Navigation | Open Message | Enter, o, l | list | `open-message` |
| Navigation | Back to List | Escape, u | reader | `back-to-list` |
| Navigation | Search | /, Ctrl+F | /: panes; Ctrl+F: anywhere | `search` |
| Navigation | Save Search… | — |  | `save-search` |
| Navigation | Rename Search… | — |  | `rename-search` |
| Navigation | Remove Search | — |  | `remove-search` |
| Navigation | Go to Inbox | g then i | panes | `go-to-inbox` |
| Navigation | Go to Starred | g then s | panes | `go-to-starred` |
| Navigation | Go to Sent | g then t | panes | `go-to-sent` |
| Navigation | Go to Drafts | g then d | panes | `go-to-drafts` |
| Navigation | Go to All Inboxes | g then a | panes | `go-to-all-inboxes` |
| Navigation | Go to Folder… | g then f | panes | `go-to-folder` |
| Navigation | Go to Account 1 | g then 1 | panes | `go-to-account-1` |
| Navigation | Go to Account 2 | g then 2 | panes | `go-to-account-2` |
| Navigation | Go to Account 3 | g then 3 | panes | `go-to-account-3` |
| Navigation | Go to Account 4 | g then 4 | panes | `go-to-account-4` |
| Navigation | Go to Account 5 | g then 5 | panes | `go-to-account-5` |
| Navigation | Go to Account 6 | g then 6 | panes | `go-to-account-6` |
| Navigation | Go to Account 7 | g then 7 | panes | `go-to-account-7` |
| Navigation | Go to Account 8 | g then 8 | panes | `go-to-account-8` |
| Navigation | Go to Account 9 | g then 9 | panes | `go-to-account-9` |
| Messages | Archive | e, y | list and reader | `archive` |
| Messages | Delete | #, Delete | list and reader | `delete` |
| Messages | Move to Junk | !, Ctrl+J | list and reader | `junk` |
| Messages | Move to… | v, Ctrl+Shift+V | list and reader | `move-to` |
| Messages | Star or Unstar | s | list and reader | `star` |
| Messages | Mark as Read | Shift+I | list and reader | `mark-read` |
| Messages | Mark as Unread | Shift+U | list and reader | `mark-unread` |
| Messages | Mark Folder as Read | — |  | `mark-folder-read` |
| Messages | Empty Trash | — |  | `empty-trash` |
| Messages | New Folder… | — |  | `new-folder` |
| Messages | Rename Folder… | — |  | `rename-folder` |
| Messages | Delete Folder… | — |  | `delete-folder` |
| Messages | Load Older Mail… | — |  | `load-older-mail` |
| Messages | Stop Loading Older Mail | — |  | `stop-loading-older-mail` |
| Messages | Select | x, Space | list | `select` |
| Messages | Undo | z, Ctrl+Z | list and reader | `undo` |
| Messages | Print… | Ctrl+P | list and reader | `print` |
| Messages | Show Original | Ctrl+U | list and reader | `show-original` |
| Messages | Save as .eml… | Ctrl+S | list and reader | `save-message` |
| Messages | Open With 1 | — |  | `open-with-1` |
| Messages | Open With 2 | — |  | `open-with-2` |
| Messages | Open With 3 | — |  | `open-with-3` |
| Messages | Open With 4 | — |  | `open-with-4` |
| Messages | Open With 5 | — |  | `open-with-5` |
| Messages | Open With 6 | — |  | `open-with-6` |
| Messages | Open With 7 | — |  | `open-with-7` |
| Messages | Open With 8 | — |  | `open-with-8` |
| Messages | Open With 9 | — |  | `open-with-9` |
| Messages | Unsubscribe… | — |  | `unsubscribe` |
| Messages | Pin Sender | — |  | `pin-sender` |
| Messages | Pin Domain | — |  | `pin-domain` |
| Messages | Unpin Sender | — |  | `unpin-sender` |
| Compose | Compose | c, Ctrl+N | c: panes; Ctrl+N: anywhere | `compose` |
| Compose | Reply | r, Ctrl+R | list and reader | `reply` |
| Compose | Reply All | a, Ctrl+Shift+R | list and reader | `reply-all` |
| Compose | Reply to Sender | — |  | `reply-sender` |
| Compose | Forward | f, Ctrl+L | list and reader | `forward` |
| Compose | Forward as Attachment | — |  | `forward-as-attachment` |
| Compose | Send | Ctrl+Enter | composer | `send` |
| Compose | Edit Draft | — |  | `edit-draft` |
| Compose | Quick Reply | — |  | `quick-reply` |
| Compose | Open Reply in Composer | Ctrl+Shift+E | reader | `reply-in-composer` |
| Compose | Attach File… | — |  | `attach-file` |
| Compose | Sign Message | — |  | `sign-message` |
| Compose | Encrypt Message | — |  | `encrypt-message` |
| Compose | Attach My Public Key | — |  | `attach-public-key` |
| Compose | Add Cc and Bcc | — |  | `show-cc-bcc` |
| Compose | Discard Draft | — |  | `discard-draft` |
| Compose | Close Composer | Ctrl+W | composer | `close-composer` |
| Compose | Bold | Ctrl+B | composer | `bold` |
| Compose | Italic | Ctrl+I | composer | `italic` |
| Compose | Underline | Ctrl+U | composer | `underline` |
| Compose | Strikethrough | — |  | `strikethrough` |
| Compose | Bulleted List | — |  | `bulleted-list` |
| Compose | Numbered List | — |  | `numbered-list` |
| Compose | Link… | Ctrl+K | composer | `insert-link` |
| Compose | Quote | — |  | `quote` |
| Compose | Indent | — |  | `indent` |
| Compose | Outdent | — |  | `outdent` |
| Compose | Clear Formatting | — |  | `clear-formatting` |
| Compose | Undo Typing | Ctrl+Z | composer | `composer-undo` |
| Compose | Redo Typing | Ctrl+Shift+Z, Ctrl+Y | composer | `composer-redo` |
| Compose | Paste as Plain Text | Ctrl+Shift+V | composer | `paste-as-text` |
| View | Expand All Messages | — |  | `expand-all` |
| View | Collapse All Messages | — |  | `collapse-all` |
| View | Show Images | — |  | `show-images` |
| View | Always Show Images from This Sender | — |  | `always-show-images` |
| View | Refresh | Ctrl+Alt+R, F5 | anywhere | `refresh` |
| View | Toggle Sidebar | Ctrl+Shift+S, F9 | anywhere | `toggle-sidebar` |
| View | Toggle Reading Pane | — |  | `toggle-reading-pane` |
| View | Command Palette | Ctrl+Shift+P, F1 | anywhere | `command-palette` |
| View | Group by Sender | — |  | `group-by-sender` |
| View | Group by Domain | — |  | `group-by-domain` |
| View | Group by Conversation | — |  | `group-by-conversation` |
| View | Don't Group | — |  | `dont-group` |
| General | Add Account | — |  | `add-account` |
| General | Edit Account | — |  | `edit-account` |
| General | Move Account Up | — |  | `move-account-up` |
| General | Move Account Down | — |  | `move-account-down` |
| General | Signature… | — |  | `edit-signature` |
| General | Remove Account | — |  | `remove-account` |
| General | Keyboard Shortcuts | ?, h, Ctrl+? | ?, h: panes; Ctrl+?: anywhere | `shortcuts` |
| General | Preferences (config.toml) | Ctrl+, | anywhere | `preferences` |
| General | Customize Shortcuts (keys.toml) | — |  | `customize-shortcuts` |
| General | Language… | — |  | `language` |
| General | Rebuild Search Index | — |  | `rebuild-search-index` |
| General | Start Sealwax at Login | — |  | `start-at-login` |
| General | Export Backup… | — |  | `export-backup` |
| General | Restore from a Backup… | — |  | `restore-backup` |
| General | Make Sealwax the Default Mail App… | — |  | `default-mail-app` |
| General | User Guide | — |  | `user-guide` |
| General | Contact Support… | — |  | `contact-support` |
| General | Report an Issue | — |  | `report-issue` |
| General | About Sealwax | — |  | `about` |
| General | Check for Updates… | — |  | `check-for-updates` |
| General | Quit | Ctrl+Q | anywhere | `quit` |
| General | Pinned Senders… | — |  | `pinned-senders` |
| Rules | Rules… | — |  | `edit-rules` |
| Rules | Create Rule from Message… | — |  | `new-rule-from-message` |
| Rules | Always Junk Messages from Sender | — |  | `junk-sender` |
| Rules | Never Junk Messages from Sender | — |  | `trust-sender` |
| Rules | Apply Rules to This Folder | — |  | `apply-rules` |
<!-- end of the keymap table -->

"—" means the command has no key: the palette, a menu or a button reaches it, and `keys.toml` can give it one.

**Going places.** Go to Inbox, Sent and Drafts (`g` then `i`, `t`, `d`) show that folder of the account the list shows (in All Inboxes, the selected message's account, else the first); Go to Inbox in All Inboxes stays there. Go to Starred (`g` then `s`) turns on the **Starred** chip, as there is no Starred folder. Back to List (Escape or `u` in the reader) puts the keyboard focus in the message list, and in the one-pane layout shows the list, as the reader's back button does. Go to All Inboxes (`g` then `a`) shows every account's Inbox together, and Go to Account 1 to 9 (`g` then `1` to `9`) shows that account's Inbox, counting the accounts as the sidebar lists them. **Go to Folder…** (`g` then `f`) opens a picker over every account's folders, All Inboxes first, each folder with its account beside it when you have more than one: type to filter, Up and Down, Enter shows the folder, Escape closes.

**Reading from the list.** Scroll Message Down and Up (`d` and Shift+D) move the open message half a screen, from the list or the reader, so you can read on without leaving the list; `j` and `k` still move between messages. `l` opens the message, as Enter and `o` do.

**Hiding the folders.** Toggle Sidebar (Ctrl+Shift+S or F9, or the main menu) hides the folder list, so the message list and the message get its room; the list's bar then has its own **New** button. Press it again to bring the folders back. Sealwax remembers it for the next window. In a narrow window, where one pane shows at a time, it goes to the folders and back to the list.

**Moving with Tab.** Tab and Shift+Tab go through the window from left to right: the sidebar (the new-message button, the folder list, `config.toml`), the list's bar, the message list, the reader's toolbar and the conversation, then round again. The folder list and the message list are one stop each: Up and Down move inside them. In a message, Tab goes from link to link (in a plain-text message too: the link is selected, its address shows at the bottom of the reader, and Enter opens it), then on to the "…" that shows quoted text. An open composer comes after the reader in that order: From, Attach, Discard, Minimize, Expand, Close, To, and on to Send. The formatting toolbar is one stop: Left, Right, Home and End move inside it. In the composer, Tab in the message moves on to **Send** and Shift+Tab back to the toolbar, instead of typing a tab. A dialog keeps Tab inside it, and Escape closes it.

**The list's own keys,** which `keys.toml` can't change: Up and Down move the selection; Shift with Up, Down, `j` or `k` extends it; Escape leaves the select mode; Menu or Shift+F10 opens the menu of the message under the cursor. On a folder in the sidebar, Menu or Shift+F10 opens its menu, and on a folder with subfolders Left folds them away and Right opens them.

**Customizing keys.** **Customize Shortcuts (keys.toml)** (main menu, palette) opens `~/.config/sealwax/keys.toml` in your text editor, creating it with every command and its default keys commented out. A line names a command and lists its keys, which replace the defaults; `[]` leaves it without a key:

```toml
archive = ["e", "<Control>e"]
go-to-inbox = ["g i"]
quit = []
```

Keys are GTK accelerators: modifiers `<Control>`, `<Shift>`, `<Alt>`; keys `a`–`z`, `0`–`9`, `F1`–`F35`, `Return`, `Escape`, `Delete`, `space`, `Up`, `Page_Down` and so on, and symbols by name (`numbersign` for #, `slash`, `exclam`, `question`, `comma`). Two keys separated by a space are a sequence. Sealwax applies the file when you save it and checks it first by the rules above: a key that needs AltGr, uses Super, belongs to another command where both work, or is a text field's own key is refused with its line and column, and then nothing in the file is applied until it is fixed. Menus, tooltips, the palette and the Keyboard Shortcuts dialog show the keys in use.

## Theme, fonts and corners

Sealwax follows your **live Omarchy theme**. Its colours come from the current theme, light or dark, and change while Sealwax runs when you switch themes. The sidebar, list and toolbars use the Omarchy font (the one `omarchy font set` chooses) at the size `omarchy display text size` sets; message text uses your sans-serif font at a comfortable reading size.

| Dark (matte-black, square corners) | Light (catppuccin-latte, corners 8 px) |
| --- | --- |
| ![The window in a dark theme with square corners](../tools/progress/public/m6-reply-conversation-matte-black-square-2026-10-06.png) | ![The window in a light theme with rounded corners](../tools/progress/public/m6-reply-conversation-catppuccin-latte-rounded-2026-10-06.png) |

- **Corners** follow Hyprland's window rounding (`decoration:rounding`): square on a stock Omarchy, rounded where your Hyprland rounds windows. `corner_radius` in `config.toml` sets a number of pixels instead.
- **Fonts:** `chrome_font = "sans"` puts the sidebar, list and toolbars in the sans-serif font; `reading_font = "mono"` puts message text in the monospace font.
- **Dark styled mail:** newsletters, receipts and other mail with a design of its own keep it on a light card. `dark_styled_mail = true` shows them in dark colours when your theme is dark: light backgrounds turn dark, dark text turns light, colours keep their hue, and text stays readable against what's behind it. Images keep their colours, so a dark logo made for a white page can be hard to see. A message with its own dark design shows that one. A light theme keeps the light card. The change applies to an open message as soon as you save the file, and it's off unless you turn it on.
- **Outside Omarchy** Sealwax uses one of two built-in palettes, light or dark, following the desktop's dark-style preference; corners follow Hyprland when it runs, and are square elsewhere unless `corner_radius` says otherwise.
- **Avatars** are initials on a colour from the theme. Sealwax never fetches pictures (no Gravatar, BIMI or favicons).
- **Account colours** are the one colour you choose rather than the theme: eight fixed, muted hues. Their lightness follows the theme, so an account's name reads as well on a light theme as on a dark one.

## Language

Sealwax's menus, buttons, messages and dates follow your desktop's language when Sealwax has it, and are in English otherwise. Sealwax speaks English, Norwegian Bokmål (`nb`), Simplified Chinese (`zh-CN`) and French (`fr`).

- **Choosing one:** **Language…** in the main menu (or the palette) lists **System**, with the language your desktop gives Sealwax now, and every language Sealwax has. Choose one and **Save**: Sealwax writes it into `config.toml` as `language` under `[appearance]`, keeping the rest of the file, and uses it **from its next start** (Quit with Ctrl+Q and start it again; closing the window isn't enough while Sealwax runs in the background).
- **System** follows `LANGUAGE`, `LC_ALL`, `LC_MESSAGES` and `LANG`, as other programs do; on Omarchy, `omarchy language` sets them. A language Sealwax doesn't have yet gives English.
- **GTK's own words** (in file choosers, for example) follow the language you choose too.
- **Not translated:** your mail, keys (Ctrl+R), the search words (`from:`, `is:unread`), command names in `keys.toml`, and the settings files and their comments. A reply's "On … wrote:" line and a forward's header lines stay in English for now, and so do a few detailed error reasons (a mistake in a settings file, a rules script's error).
- **Dates** use the language's month and weekday names; the clock is always 24-hour.
- **Helping translate:** see [CONTRIBUTING.md](../CONTRIBUTING.md#translating).

## Settings files

Sealwax has no settings window: its settings are three plain files in `~/.config/sealwax/` (`$XDG_CONFIG_HOME/sealwax/`). None of them ever holds a password or token.

- **Opening them:** **Preferences (config.toml)** (in the main menu, with Ctrl+comma, or with the button at the bottom of the sidebar) opens `config.toml` in your default text editor, and **Customize Shortcuts (keys.toml)** opens `keys.toml`; a missing file is created with every setting commented out, so it changes nothing until you uncomment a line. Open `accounts.toml` yourself; the setup assistant writes it.
- **Applying them:** Sealwax applies a file as soon as you save it. A file with a mistake isn't applied at all: a toast names the mistake with its line and column ("config.toml not applied: line 2, column 15: …"), and the previous settings stay until the file is fixed. A mistake found while Sealwax starts, before its window shows, is only written to the log ([Troubleshooting](#troubleshooting)).

### config.toml

| Section | Setting | Default | Values |
| --- | --- | --- | --- |
| `[appearance]` | `corner_radius` | `"auto"` | `"auto"` (Hyprland's rounding; 0 outside Hyprland) or whole pixels from 0 to 64 |
| | `chrome_font` | `"omarchy"` | `"omarchy"` (the Omarchy font) or `"sans"` |
| | `reading_font` | `"sans"` | `"sans"` or `"mono"` |
| | `dark_styled_mail` | `false` | `true`: mail with a design of its own shows in dark colours under a dark theme ([above](#theme-fonts-and-corners)) |
| | `language` | `"system"` | `"system"` follows the desktop. Choose `"en"`, `"nb"`, `"zh-CN"` or `"fr"` to set the [language](#language) from the next start. |
| `[oauth.microsoft]` | `client_id` | the build's, if any | The Microsoft client ID for Sign in with Microsoft ([above](#outlookcom-hotmail-and-microsoft-365-sign-in-with-microsoft)) |
| `[storage]` | `cache_size` | `"2 GiB"` | Disk space for downloaded messages: a size such as `"2 GiB"` or `"500 MB"` (at least 100 MiB), or `"unlimited"`. When it is full, the messages opened longest ago keep only their headers and preview, and download again when opened. POP3 mail and drafts are never removed this way |
| | `prefetch_days` | `14` | Inbox mail from this many days downloads in the background, so it opens without waiting; 0 to 365, 0 turns it off |
| `[notifications]` | `enabled` | `true` | `true` or `false` |
| | `show` | `"sender-and-subject"` | `"sender-and-subject"` or `"count"` |
| `[background]` | `enabled` | `true` | `true`: closing the window keeps Sealwax running; `false`: closing the window quits |
| `[reader]` | `conversation_order` | `"oldest-first"` | `"oldest-first"`, or `"newest-first"` for the latest message on top |
| | `reply` | `"sender"` | `"sender"`, or `"all"`: Reply answers everyone the message went to, as Reply All does |
| `[compose]` | `default_account` | none | An account's `key` from `accounts.toml`, like `"work"`: a new message from All Inboxes is written from that account, whatever message is selected; without it, from the selected message's account |
| `[[open_with]]` | `name`, `command` | none | A program the reader's More menu and the palette offer as "Open With" and the name ([below](#open-with-commands)) |

For example:

```toml
[appearance]
corner_radius = 8

[notifications]
show = "count"
```

#### Open With commands

Each `[[open_with]]` table adds **Open With** and its name to the reader's **More** menu (after Save as .eml…) and to the palette. Choosing it hands the message the reader shows to your program ([issue #39](https://github.com/PixDevsApps/sealwax/issues/39)):

```toml
[[open_with]]
name = "Archive"
command = ["my-archiver", "--import", "{file}"]

[[open_with]]
name = "Summarise"
command = ["/home/you/bin/summarise", "--input={file}", "--window"]
```

- **`name`** is shown after "Open With": at most 40 characters, a different one for each table (upper and lower case count as the same).
- **`command`** is the program, then its arguments, each in its own quotes. Sealwax starts it directly, without a shell: nothing in it is split at spaces, and `~`, `$HOME`, `*`, `|`, `>` and `;` mean nothing special. Where `"{file}"` is written, in one or more arguments, it becomes the path of the message's file; it may be part of an argument, as in `--input={file}`, and a command without it is a mistake. A program given by its name is looked for in the `PATH` Sealwax was started with; give the full path of one that isn't there (not `~/bin/…`). To use a shell's features, make the program a script.
- **The file** is the message as the server has it, the same bytes as Save as .eml…; a large message Sealwax keeps only as its text is downloaded first. It's named after the subject (`Invoice #2041.eml`), readable by you alone, in a folder of its own under `$XDG_RUNTIME_DIR/io.github.pixdevsapps.Sealwax/open-with/`. Sealwax doesn't wait for the program, because many programs pass the file to a window that is already open and exit at once, so the file stays until Sealwax next starts, which empties the folder; your session also empties it when you log out. Copy the file if you want to keep it.
- **What you see:** the command works on the one message the reader shows; with several selected it's greyed out. When the program can't be started, a toast says why ("Open With Archive didn't start: Sealwax can't find the program “my-archiver”…"). The program's own output and errors are discarded, and Sealwax doesn't report whether it succeeded: test the command in a terminal first.
- **Keys:** Open With has no key. `keys.toml` can give the first table one as `open-with-1`, the second `open-with-2`, and so on, up to 9 tables.
- **Saving the file applies it**, as for every setting: the menu and the palette follow at once.
- **Not in the Flatpak:** there Sealwax runs in a sandbox and can't start programs installed on your system, so it offers no Open With commands; the tables are read but not shown.

### keys.toml

Command names and their keys, as in [Customizing keys](#keyboard-shortcuts). Only the commands you list change.

### accounts.toml

The setup assistant adds and removes accounts here, keeping your comments and layout; you can also edit it by hand. Each account is an `[[account]]` table:

```toml
[[account]]
key = "work"                  # the account's name in the keyring and the store; keep it
name = "Ada Lovelace"         # your name as the people you write to see it
address = "ada@example.com"
label = "Work"                # what Sealwax calls the account; the address by default
color = "sage"                # its colour in the sidebar
signature = """
Ada Lovelace
Analytical Engines Ltd."""

[account.imap]
host = "imap.example.com"

[account.smtp]
host = "smtp.example.com"
port = 587
security = "starttls"

[[account.identity]]
name = "Ada at the board"
address = "board@example.com"
```

| Table | Setting | Default | Meaning |
| --- | --- | --- | --- |
| `[[account]]` | `key` | — (required) | The account's stable name: 1 to 40 of `a`–`z`, `0`–`9`, `-` and `_`. The assistant makes a random one |
| | `name` | — (required) | Your name as the people you write to see it |
| | `address` | — (required) | The account's email address |
| | `label` | the address | What Sealwax calls the account: the sidebar, banners and menus |
| | `color` | none | The account's colour in the sidebar: `"rose"`, `"clay"`, `"olive"`, `"sage"`, `"teal"`, `"slate"`, `"iris"` or `"mauve"`. Each is a fixed hue whose lightness Sealwax sets so it reads on your theme, light or dark |
| | `first_sync` | `"90 days"` | How far back the account's folders reach when they first sync: `"90 days"` (200 to 5,000 messages per folder), `"1 year"` (at least 200, however many a year holds) or `"all"`. A longer choice fills in the folders synced before ([Older mail](#older-mail)). Not for POP3 |
| | `username` | the address | The login name, when it isn't the address |
| | `auth` | `"password"` | `"password"` (a password or app password, kept in the keyring) or `"microsoft"` (Sign in with Microsoft) |
| | `signature` | none | Plain text put under your messages after a `-- ` line; at most 10,000 characters |
| | `signature_html` | none | An HTML signature's file in `~/.config/sealwax/signatures/`, such as `"work/signature.html"`; used in place of `signature` when it can be read ([HTML signatures](#writing-mail)) |
| | `pgp_sign` | `false` | `true`: a new message starts with Sign on ([signed and encrypted mail](#writing-mail)) |
| | `pgp_encrypt` | `false` | `true`: a new message starts with Encrypt on |
| | `pgp_key` | your one key for the address | The full fingerprint (40 hexadecimal digits, spaces allowed) of the secret key that signs mail from the account's own address, when you have more than one; identities use the key with their address |
| `[account.imap]` | `host` | — (required) | The IMAP server |
| | `port` | 993 with `"tls"`, 143 with `"starttls"` | |
| | `security` | `"tls"` | `"tls"` or `"starttls"`; there is no setting without encryption |
| | `certificate` | none | Only for a server on this computer (`localhost`, `127.0.0.1`, `::1`), such as Proton Mail Bridge: the SHA-256 fingerprint (`"AB:CD:…"`) of the one certificate it is trusted with, which the assistant writes when you trust it. `[account.pop3]` and `[account.smtp]` take it too |
| `[account.pop3]` | `host` | — (required) | The POP3 server, in place of `[account.imap]`: an account has one of the two |
| | `port` | 995 with `"tls"`, 110 with `"starttls"` | |
| | `security` | `"tls"` | `"tls"` or `"starttls"` |
| | `leave_on_server` | `true` | `true` keeps downloaded mail on the server; `false` deletes it there once downloaded |
| | `delete_after_days` | none (mail stays) | Deletes mail on the server this many days after its download, 1 to 3650; only with `leave_on_server = true` |
| `[account.smtp]` | `host` | — (required) | The outgoing server |
| | `port` | 465 with `"tls"`, 587 with `"starttls"` | |
| | `security` | `"tls"` | `"tls"` or `"starttls"` |
| `[[account.identity]]` | `address` | — (required) | Another address the account sends from |
| | `name` | the account's name | |
| | `signature` | none | That identity's signature |
| | `signature_html` | none | That identity's HTML signature, as for an account |

A line that looks like a password, secret or token is a mistake anywhere in the file: those live only in the keyring.

## Backup and moving to another computer

Sealwax can put everything it has on this computer into one encrypted file. Keep it as a backup, or open it on another computer to go on there. Nothing goes online: the file is only where you save it. A backup made with the package opens in the Flatpak, and the other way round.

### Export Backup…

1. Choose **Export Backup…** in the main menu's Settings section, or in the palette (F1).
2. Type a passphrase twice. It needs at least 12 characters; a few unrelated words work well. **Nobody can open the backup without it, and Sealwax can't recover it**, so keep it somewhere safe.
3. **Choose Where…** and save the file, for example on a USB disk. A disk with FAT32, as many USB sticks have, can't hold a file over 4 GB.

You can close the dialog and go on using Sealwax while it works; **Export Backup…** shows it again. Saving over an older backup keeps the older one until the new one is whole. If a settings file, or the rules or signatures folder, can't be read, or `accounts.toml` has a mistake, there is no backup, and the dialog says which file to look at.

| In the backup | Not in the backup |
| --- | --- |
| The mail stored on this computer, with its attachments, and your drafts | Passwords, sign-ins and GnuPG keys |
| Messages waiting to be sent | Mail that is only on the server: it is downloaded as usual afterwards |
| Accounts, rules, signatures, saved searches, `config.toml` and `keys.toml` | Start Sealwax at Login and the default mail app |

Every backup is a whole one. To keep it current, export a new one now and then.

### Restore from a Backup…

A backup can only be restored while Sealwax has **no account**, as on a new computer; it never mixes with mail that is already there. If you only tried Sealwax out on that computer, remove its accounts first (**Remove Account**).

1. Install Sealwax and start it. Choose **Add an account**, then **Restore from a Backup…** under the first step's fields. The palette has it too.
2. Choose the file, type its passphrase and press **Open Backup**. The whole file is checked; nothing on the computer is changed yet.
3. **What's in the Backup** shows when it was made, its accounts with their mail servers, how much mail it holds and what to know. Look at the servers, since they get your passwords when you type them again.
4. Press **Restore**. Sealwax restarts with your mail. Each account asks for its password or sign-in again.

Good to know:

- **Open With commands** in the backup's settings run programs, so the page lists them and they stay switched off unless you turn on **Keep these commands**. Left off, they are at the end of `config.toml` as comments; remove the `# ` before the lines of one to use it.
- **Messages that were waiting to be sent are never sent by themselves**, because the other computer may have sent them since. The banner across the top of the window asks about each one, as [after a send that was cut off](#writing-mail). One that wasn't ready to send yet is among your drafts, with a note in the composer.
- **Changes the mail server never got** (read, starred, moved or deleted while you were offline) aren't made later. The mail looks as it did on the server.
- **POP3:** if an account deletes mail from its server and you go on using it on both computers, each gets only some of the mail.
- **Settings files that were there already** are kept beside the new ones, such as `config.toml.before-restore`. Delete them when you don't need them.
- **This is a copy, not a sync.** Two computers don't follow each other's drafts, rules and settings afterwards.

**"The Restore Isn't Finished"** in a window of its own means that Sealwax couldn't move the restored files into place when it started. It doesn't open a half-restored profile. Nothing is lost: correct what the window says, such as a full disk, and press **Try Again**.

**Opening the file without Sealwax:** it is a tar archive encrypted in the [age](https://age-encryption.org) format, so `age -d sealwax-2026-12-15.tar.age | tar x` should unpack it (not tried with the `age` tool yet). Each message is a plain file in `blobs/`.

## Privacy and security

Sealwax talks only to the servers your mail needs, and keeps each message sealed. This is everything it sends, and where:

| Who | What Sealwax sends there | When |
| --- | --- | --- |
| Your mail servers | Your login (over TLS only) and the mail you send, move and delete | Always |
| Microsoft | Your sign-in, in your browser (your address isn't put in the sign-in link); Sealwax renews its sign-in token | Microsoft accounts only |
| Your domain's own HTTPS autoconfig | Your full address | While adding an account |
| Mozilla's ISPDB, DNS, and likely mail server names | Only your domain name; a TLS check of the servers, without your address | While adding an account |
| Servers that hold a message's images | Your IP address and the time, as for any web page | Only for a message or sender you allowed |
| A mailing list's web server | The one-click request from the list's own link, to the server the dialog names; it sees your IP address | Only when you choose Unsubscribe for such a list |
| Your browser | A link you chose to open, and the online user guide | When you open it |
| Your desktop's notification server | A new message's sender and subject (only a count with `show = "count"`) | New mail, unless notifications are off |
| GitHub (`api.github.com`) | A request for Sealwax's latest release, with nothing about you in it; GitHub sees your IP address | Only when you choose Check for Updates… |
| GitHub (`github.com` and the host it sends release files from) | The download of the new version and its signature, with nothing about you in it; GitHub sees your IP address | Only when you click Update Now |

Nothing else: **no telemetry**, no automatic update checks, no read receipts, no avatar lookups.

- **Messages stay sealed.** No script in a message ever runs; nothing from the internet loads until you allow it; links open only in your browser, with a warning when a link's text doesn't match its address; attachments that can run programs are never opened.
- **Passwords and sign-in tokens** are kept only in your keyring (the Secret Service: gnome-keyring on Omarchy), never in a file, the store or a log. Without a keyring, Sealwax keeps them in memory until it quits and says so in a banner ("No keyring found").
- **On this computer,** your mail is stored under `~/.local/share/sealwax/` in files only you can read. Sealwax doesn't encrypt them itself; full-disk encryption, if you use it, protects them when the computer is off.
- **A backup** ([Export Backup…](#export-backup)) is always encrypted with your passphrase and holds no password and no sign-in.
- **Outgoing mail** carries no name of your computer and no Bcc header. Every connection to a mail server uses TLS; Sealwax refuses a server that offers none.
- **Logs** never contain message text, subjects, addresses, folder names, search text, tokens or protocol traces.

[SECURITY.md](SECURITY.md) has the threat model and the rules in full, and its known limitations.

### Giving your keyring a password

Omarchy creates a keyring with no password ("Default keyring", in `~/.local/share/keyrings/`), so it unlocks without asking. Its file is stored **unencrypted**: any program running as you, or anyone with a copy of the file, can read the passwords in it, and only full-disk encryption protects it when the computer is off. Sealwax can't change this; you can give the keyring a password, which gnome-keyring then uses to encrypt it:

1. Install Seahorse, GNOME's keyring manager: `sudo pacman -S seahorse`.
2. Open **Passwords and Keys**, find **Default keyring** under Passwords, open its menu (right-click) and choose **Change Password**.
3. Leave the old password empty and set a new one.

What changes: Omarchy's login doesn't unlock gnome-keyring with your password (its SDDM setup has no keyring step for password logins, and autologin has no password to give), so nothing unlocks the keyring at login any more. The first app that needs a secret in each session (Sealwax, when it connects to your accounts) makes gnome-keyring ask for the keyring password once. Until you type it, Sealwax can't log in to your accounts. To go back, set an empty password the same way.

These steps haven't been tested yet, and the menu names aren't checked against the current Seahorse.

## Troubleshooting

### The log

Sealwax writes a plain-text log of what it does, never with message content, addresses, subjects, folder names or tokens.

- **An installed Sealwax** is started through the session bus, so its log goes to your user journal:
  ```sh
  journalctl --user -t sealwax              # everything Sealwax logged
  journalctl --user -t sealwax -f           # follow it while you reproduce a problem
  ```
- **More detail:** the `RUST_LOG` variable sets the level (`error`, `warn`, `info`, the default, `debug`, `trace`; per crate, for example `RUST_LOG=sealwax_engine=debug`). For the installed Sealwax, which the bus starts, set it in your user session, quit Sealwax (Ctrl+Q) and start it again:
  ```sh
  systemctl --user set-environment RUST_LOG=debug
  # quit Sealwax with Ctrl+Q, then start it again; afterwards:
  systemctl --user unset-environment RUST_LOG
  ```
  This route is not tried yet. The protocol libraries stay at warnings whatever `RUST_LOG` says, so a debug log carries no protocol traces.
- **A development build** runs in the terminal and logs there, and keeps its own folders (`sealwax-devel` in place of `sealwax`), away from your real mail ([INSTALL.md](../INSTALL.md#for-developers-build-from-source)).

### Where Sealwax keeps things

| What | Where |
| --- | --- |
| Settings (`config.toml`, `keys.toml`, `accounts.toml`) | `~/.config/sealwax/` |
| Each account's rules (`rules/<key>.sieve`) | `~/.config/sealwax/rules/` |
| HTML signatures and their images | `~/.config/sealwax/signatures/` |
| Your mail: the store (`store.sqlite`) and message files (`blobs/`) | `~/.local/share/sealwax/` |
| Small state (the window's layout and the saved searches in `layout.toml`, the background notice, unfinished account changes) | `~/.local/state/sealwax/` |
| Cache (the reader's content filters, which Sealwax makes again) | `~/.cache/sealwax/` |
| Attachments you opened (emptied at the next start and at logout) | `$XDG_RUNTIME_DIR/io.github.pixdevsapps.Sealwax/attachments/` |
| Messages handed to Open With commands (emptied at the next start and at logout) | `$XDG_RUNTIME_DIR/io.github.pixdevsapps.Sealwax/open-with/` |
| The unread count for other programs, while Sealwax runs | `$XDG_RUNTIME_DIR/sealwax/unread.json` |
| Passwords and sign-in tokens | Your keyring, as items with `application` = `io.github.pixdevsapps.Sealwax` |
| Start Sealwax at Login, when on | `~/.config/autostart/io.github.pixdevsapps.Sealwax.desktop` |
| The default mail app, when chosen | The `x-scheme-handler/mailto` line in `~/.config/mimeapps.list` |

The folders follow `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_STATE_HOME` and `XDG_CACHE_HOME` when they are set.

**In the Flatpak** the same folders are inside `~/.var/app/io.github.pixdevsapps.Sealwax/`: `config/sealwax/`, `data/sealwax/`, `.local/state/sealwax/` and `cache/sealwax/`. Passwords and tokens are kept in an encrypted keyring file in `data/keyrings/`, locked with a key from your desktop's secret portal, Start at Login is asked of the desktop (GNOME and KDE offer it, Omarchy doesn't), and Sealwax doesn't make itself the default mail app: choose it in your system's settings.

### Common problems

- **"… not applied: line …, column …"** A settings file has a mistake; the toast names it. Fix the line and save; the previous settings stay meanwhile. A mistake at startup shows only in the log.
- **"Sealwax stopped connecting to …"** The server's certificate no longer verifies, and Sealwax never signs in to a server it can't verify. A network that inspects secure connections (some workplace and hotel networks) can cause it: try another network, then **Retry**. **Details** shows why and the account's servers. Only a server on this computer can be trusted with its own certificate: for Proton Mail Bridge, see [Proton Mail](#proton-mail-through-proton-mail-bridge).
- **"You're offline" or "Can't reach your mail server(s)"** Sealwax shows the mail it has, keeps your changes and messages ("3 waiting") and sends them when the network is back. It reconnects by itself when the network returns or the computer wakes; Refresh (F5) checks at once.
- **"… needs you to sign in again"** The password stopped working: **Type the password again** (if you revoked an app password, make a new one first). For a Microsoft account: **Sign in**.
- **"No keyring found"** No Secret Service answered. Passwords stay in memory until Sealwax quits. Make sure gnome-keyring (or another Secret Service) runs, then quit Sealwax with Ctrl+Q and start it again.
- **"Couldn't save the password"** while adding an account: the keyring refused it; make sure it runs and is unlocked.
- **"Some folders in … aren't up to date"** The server keeps refusing a folder, or sends something for it that Sealwax can't read. The account is connected and its other folders still work, so reading, sending and changing folders go on. Sealwax tries again by itself; **Try Again** checks now, as Refresh (F5) does. The banner goes away once the folder syncs.
- **"…'s mailbox is full"** The server has no room: new mail may bounce and changes can't be saved there. Delete mail you don't need, or ask your provider for more space.
- **"Microsoft sign-in isn't available in this build of Sealwax yet."** Set a client ID ([above](#outlookcom-hotmail-and-microsoft-365-sign-in-with-microsoft)).
- **"Still waiting for Microsoft."** The browser didn't come back from Microsoft's sign-in page. If it shows "Need admin approval", your organization must approve Sealwax first ([above](#work-or-school-microsoft-accounts)); otherwise finish signing in there, or **Open the sign-in page again**. Sealwax stops waiting after 5 minutes.
- **"Sending is turned off for this account"** Microsoft 365 turned off SMTP AUTH, the way mail apps send, for your mailbox or your whole organization; Microsoft does this by default for many organizations. Sealwax can't add an account it can't send from. Ask your IT admin to turn on SMTP AUTH (Microsoft calls it "Authenticated SMTP") for your mailbox, then sign in again. If it is turned off after you added the account, the account says "sending off" and a banner says "Sending is turned off for" the account: your messages wait in the outbox, and Sealwax sends them once the admin turns it on.
- **"<account> must be added again"** or **"This account's server isn't Microsoft's"** A Microsoft account added with Sealwax 1.0.2 or earlier can have a server saved that isn't one of Microsoft's, and Sealwax gives your Microsoft sign-in only to Microsoft's servers, so the account doesn't connect. Remove it (Remove Account) and add it again: Sealwax then uses the servers your sign-in is checked on.
- **"A message may have been sent"** See [Sending](#writing-mail).
- **"A sent message isn't in your Sent folder"** See [Sending](#writing-mail).
- **A message is in your webmail but not in Sealwax.** If the server's description of a message is one Sealwax can't read, Sealwax leaves that message out so the rest of the folder and new mail still arrive; the log says "a message's headers couldn't be read". Read that message in your webmail. Sealwax tries it again the next time it starts.
- **Old mail is missing.** The first sync keeps the last 90 days of each folder; scroll to the end of the list to load older mail, or use **Load Older Mail…** on the folder's or the account's menu to load back to a day or all of it ([Older mail](#older-mail)).
- **Search misses a message** you know is there: in all folders, Trash and Junk are left out; a message whose text isn't downloaded is found by its headers and preview only. **Rebuild Search Index** (palette) indexes the stored mail again.
- **Closing the window didn't quit Sealwax.** That is background mode: Ctrl+Q quits ([above](#notifications-and-background-mode)).
- **After an update, Sealwax still behaves like the old version.** The old one is still running in the background: quit it with Ctrl+Q (or `pkill -TERM -x sealwax`) and start Sealwax again. (Update Now does this by itself, unless you chose **Later**.)
- **Update Now says "Your computer didn't allow the install".** No program on your desktop could ask for the password (polkit's agent), or your account isn't allowed to install software. Use the command under **Update in a terminal instead**.

### Starting over

To start from scratch: remove every account in Sealwax (Remove Account), quit with Ctrl+Q, then delete Sealwax's folders as in [Removing Sealwax and its data](#removing-sealwax-and-its-data), keeping the package installed. Removing the accounts first also deletes their keyring items.

## Getting help

The main menu's **Help** submenu, above **Check for Updates…**, has these; the palette has the same commands.

- **User Guide** opens this guide on the web, at [pixdevs.com/guides/sealwax](https://pixdevs.com/guides/sealwax/).
- **Contact Support…** shows Sealwax's support address, **support@pixdevs.com**, and a few lines about your Sealwax: its version, how it was installed (package, Flatpak or built from source), your Linux system, desktop and the GTK, libadwaita and WebKitGTK versions, and how many accounts it has. They say nothing about your mail, your addresses or your servers. Each has a **Copy** button. With an account added, **Write to Support** opens a new message to support with those lines in it; write what happened and what you expected above them, and send it as any other message. Nothing is sent until you send it.
- **Can't add an account?** The setup assistant's problems, and the note when Microsoft's sign-in waits, have a **Get help from Sealwax's support** button that opens Contact Support. Copy the address and the lines, and write from your webmail or another mail app.
- **Report an Issue** opens a new issue on Sealwax's GitHub page, if you have a GitHub account: a bug, or an idea for Sealwax.
- **About Sealwax** shows the version, the guide, support, and the same lines under Troubleshooting → Debugging Information.

If you use GitHub, you can also [open an issue](https://github.com/PixDevsApps/sealwax/issues). A security problem goes privately to the [security policy](../SECURITY.md)'s address instead.

## Removing Sealwax and its data

1. **In Sealwax:** remove each account (Remove Account), which deletes its local mail and its keyring items. Turn **Start Sealwax at Login** off if you turned it on. If Sealwax is the default mail app, make another app the default, for example `xdg-mime default <app>.desktop x-scheme-handler/mailto`.
2. **Quit** with Ctrl+Q.
3. **Uninstall the app:** `sudo pacman -R sealwax` ([INSTALL.md](../INSTALL.md#uninstall-sealwax)).
4. **Delete Sealwax's folders:**
   ```sh
   rm -rf ~/.config/sealwax ~/.local/share/sealwax ~/.local/state/sealwax ~/.cache/sealwax
   ```
5. **Leftovers,** only if you skipped step 1: `~/.config/autostart/io.github.pixdevsapps.Sealwax.desktop`; the `x-scheme-handler/mailto` line naming `io.github.pixdevsapps.Sealwax.desktop` in `~/.config/mimeapps.list`; and the keyring items, which `secret-tool clear application io.github.pixdevsapps.Sealwax` deletes (`secret-tool` comes with libsecret; not tried here). A development build's keyring items use `io.github.pixdevsapps.Sealwax.Devel`.

Uninstalling doesn't touch mail on your servers. A POP3 account's local folders (its sent mail, its drafts and mail the server no longer has) are gone once its folders are deleted.
