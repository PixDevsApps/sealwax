# Sealwax's English catalog (ADR-033): the source of every other language's catalog, and the
# words a translation doesn't have yet. Fluent syntax: https://projectfluent.org/fluent/guide/
#
# Translators: keep each message's id and its { $variables } as they are here, and leave out
# what you haven't translated (English shows for it). Plural forms and word order are yours:
# use a selector, { $count ->  [one] ... *[other] ... }, where your language needs one.
# Not translated: command names in keys.toml and config.toml, keys (Ctrl+R), the search
# words (from:, is:unread), and file names.

## The command registry: the main menu, the command palette and the keyboard shortcuts

category-navigation = Navigation
category-messages = Messages
category-compose = Compose
category-view = View
category-general = General
category-rules = Rules

# The button that opens the main menu: its tooltip and its name for screen readers.
main-menu = Main menu
# The main menu's submenu holding the user guide, support and About.
menu-help = Help

action-next-message = Next Message
action-previous-message = Previous Message
action-next-in-conversation = Next Message in Conversation
action-previous-in-conversation = Previous Message in Conversation
action-scroll-message-down = Scroll Message Down
action-scroll-message-up = Scroll Message Up
action-open-message = Open Message
action-back-to-list = Back to List
action-search = Search
action-save-search = Save Search…
action-rename-search = Rename Search…
action-remove-search = Remove Search
action-go-to-inbox = Go to Inbox
action-go-to-starred = Go to Starred
action-go-to-sent = Go to Sent
action-go-to-drafts = Go to Drafts
action-go-to-all-inboxes = Go to All Inboxes
action-go-to-folder = Go to Folder…
# { $number } is 1 to 9: the account in that place in the sidebar.
action-go-to-account = Go to Account { $number }
action-archive = Archive
action-delete = Delete
action-junk = Move to Junk
action-move-to = Move to…
action-star = Star or Unstar
action-mark-read = Mark as Read
action-mark-unread = Mark as Unread
action-mark-folder-read = Mark Folder as Read
action-empty-trash = Empty Trash
action-new-folder = New Folder…
action-rename-folder = Rename Folder…
action-delete-folder = Delete Folder…
action-load-older-mail = Load Older Mail…
action-stop-loading-older-mail = Stop Loading Older Mail
action-select = Select
action-undo = Undo
action-print = Print…
action-show-original = Show Original
action-save-message = Save as .eml…
# { $number } is 1 to 9: the [[open_with]] entry in that place in config.toml, when it
# has no name to show.
action-open-with-number = Open With { $number }
action-unsubscribe = Unsubscribe…
action-pin-sender = Pin Sender
action-pin-domain = Pin Domain
action-unpin-sender = Unpin Sender
action-compose = Compose
action-reply = Reply
action-reply-all = Reply All
action-reply-sender = Reply to Sender
action-forward = Forward
action-forward-as-attachment = Forward as Attachment
action-send = Send
action-edit-draft = Edit Draft
action-quick-reply = Quick Reply
action-reply-in-composer = Open Reply in Composer
action-attach-file = Attach File…
action-sign-message = Sign Message
action-encrypt-message = Encrypt Message
action-attach-public-key = Attach My Public Key
action-show-cc-bcc = Add Cc and Bcc
action-discard-draft = Discard Draft
action-close-composer = Close Composer
action-bold = Bold
action-italic = Italic
action-underline = Underline
action-strikethrough = Strikethrough
action-bulleted-list = Bulleted List
action-numbered-list = Numbered List
action-insert-link = Link…
action-quote = Quote
action-indent = Indent
action-outdent = Outdent
action-clear-formatting = Clear Formatting
action-composer-undo = Undo Typing
action-composer-redo = Redo Typing
action-paste-as-text = Paste as Plain Text
action-expand-all = Expand All Messages
action-collapse-all = Collapse All Messages
action-show-images = Show Images
action-always-show-images = Always Show Images from This Sender
action-refresh = Refresh
action-toggle-sidebar = Toggle Sidebar
action-toggle-reading-pane = Toggle Reading Pane
action-command-palette = Command Palette
action-group-by-sender = Group by Sender
action-group-by-domain = Group by Domain
action-group-by-conversation = Group by Conversation
action-dont-group = Don't Group
action-add-account = Add Account
action-move-account-up = Move Account Up
action-move-account-down = Move Account Down
action-edit-account = Edit Account
action-edit-signature = Signature…
action-remove-account = Remove Account
action-shortcuts = Keyboard Shortcuts
action-preferences = Preferences (config.toml)
action-customize-shortcuts = Customize Shortcuts (keys.toml)
action-language = Language…
action-rebuild-search-index = Rebuild Search Index
action-start-at-login = Start Sealwax at Login
action-export-backup = Export Backup…
action-restore-backup = Restore from a Backup…
action-default-mail-app = Make Sealwax the Default Mail App…
action-user-guide = User Guide
action-contact-support = Contact Support…
action-report-issue = Report an Issue
action-about = About Sealwax
action-check-for-updates = Check for Updates…
action-quit = Quit
action-pinned-senders = Pinned Senders…
action-edit-rules = Rules…
action-new-rule-from-message = Create Rule from Message…
action-junk-sender = Always Junk Messages from Sender
action-trust-sender = Never Junk Messages from Sender
action-apply-rules = Apply Rules to This Folder

## Mail commands on the selected messages

# Move to Junk's title on mail that is all in a Junk folder.
triage-not-junk = Not Junk
triage-star = Star
triage-unstar = Unstar

## Buttons many dialogs share

dialog-cancel = Cancel
dialog-save = Save

## The Language dialog (Language… in the main menu)

language-heading = Language
language-body = Sealwax's menus and messages change to the language you choose when Sealwax next starts. Mail you receive or write isn't translated.
language-choice = Language
# The first choice: the desktop's language, and the language that is now.
language-system = System ({ $language })
# Shown when the language saved is the one Sealwax shows now.
language-saved = Language saved
language-saved-restart = Sealwax will be in { $language } from its next start
language-file-mistakes = config.toml has mistakes; fix them, then choose the language again
language-not-saved = The language couldn't be saved in config.toml

## The keyboard shortcuts dialog: where a command's keys work, under its title

# $place: panes (a window command's keys: the sidebar, the list, the reader and their bars),
# mail (the message list and the reader), list, reader or composer.
shortcuts-in = { $place ->
    [panes] In the sidebar, the message list and the reader
    [list] In the message list
    [reader] In the reader
    [composer] In the composer
   *[mail] In the message list and the reader
}
# $keys: the keys, such as "j" or "x, space".
shortcuts-keys-in = { $keys } { $place ->
    [panes] in the sidebar, the message list and the reader
    [list] in the message list
    [reader] in the reader
    [composer] in the composer
   *[mail] in the message list and the reader
}
shortcuts-not-available = Not available yet

## The command palette (Ctrl+Shift+P)

palette-placeholder = Type a command
# The search field's name for screen readers.
palette-entry = Command palette
palette-list = Commands
palette-empty = No matching command

## Dates and times (app/src/dates.rs, app/src/reader/format.rs): the names and the order of
## a date's parts. The clock is always 24-hour (14:05), passed as { $time } or { $clock }.

# A weekday's short name, in the message list (Mon) and the reader (Mon 21:10). { $weekday }
# is 1 for Monday to 7 for Sunday.
date-weekday-short = { $weekday ->
    [1] Mon
    [2] Tue
    [3] Wed
    [4] Thu
    [5] Fri
    [6] Sat
   *[7] Sun
}
# A weekday's full name, in the reader's message details (Sunday 4 October 2026, 09:30).
date-weekday = { $weekday ->
    [1] Monday
    [2] Tuesday
    [3] Wednesday
    [4] Thursday
    [5] Friday
    [6] Saturday
   *[7] Sunday
}
# A month's short name (4 Sep). { $month } is 1 for January to 12 for December.
date-month-short = { $month ->
    [1] Jan
    [2] Feb
    [3] Mar
    [4] Apr
    [5] May
    [6] Jun
    [7] Jul
    [8] Aug
    [9] Sep
    [10] Oct
    [11] Nov
   *[12] Dec
}
# A month's full name (4 October 2026).
date-month = { $month ->
    [1] January
    [2] February
    [3] March
    [4] April
    [5] May
    [6] June
    [7] July
    [8] August
    [9] September
    [10] October
    [11] November
   *[12] December
}
# A date this year, short: 4 Sep. { $day } is the day of the month, { $month } a short month
# name (date-month-short).
date-day-month = { $day } { $month }
# A date in another year, short: 4 Sep 2025.
date-day-month-year = { $day } { $month } { $year }
# A date with the month's full name (date-month): 4 October 2026.
date-long = { $day } { $month } { $year }
# A date in numbers, for older mail in the message list: 04.10.2025. { $day } and { $month }
# come with two digits.
date-numeric = { $day }.{ $month }.{ $year }
# The reader's date for a message today: 09:30 (2 h ago). { $ago } is one of date-ago-*.
date-line-today = { $time } ({ $ago })
date-ago-now = just now
date-ago-minutes = { $minutes } min ago
date-ago-hours = { $hours } h ago
# The reader's date for a message yesterday: Yesterday 18:44.
date-line-yesterday = Yesterday { $time }
# Yesterday, alone: a collapsed message's time.
date-yesterday = Yesterday
# The reader's date within the last week: Mon 21:10. { $weekday } is date-weekday-short.
date-line-week = { $weekday } { $time }
# The reader's date earlier this year: 12 Sep, 09:30. { $date } is date-day-month.
date-line-year = { $date }, { $time }
# A date in the future (a wrong clock): 6 Oct 2026, 12:00. { $date } is date-day-month-year.
date-line-future = { $date }, { $time }
# The full date in the reader's message details: Sunday 4 October 2026, 09:30 (+02:00).
# { $weekday } is date-weekday, { $date } is date-long, { $offset } the time zone's offset.
date-full = { $weekday } { $date }, { $time } ({ $offset })

## The reader's header: recipients, attachments (app/src/reader/format.rs)

# The recipients line when the message names no recipient.
reader-to-undisclosed = to undisclosed recipients
# The user, among the recipients: "to me, Leah Kim".
reader-to-me = me
# The recipients line: three names at most, joined with ", ", then how many more.
# { $names } is the list (with reader-to-me first when the user is among them), { $rest }
# how many recipients aren't named.
reader-to = { $rest ->
    [0] to { $names }
    [one] to { $names } and { $rest } other
   *[other] to { $names } and { $rest } others
}
# An attachment card's type badge when the file's type has no short name (else PDF, JPG...).
# At most four letters.
reader-type-file = FILE
# Above the attachment cards.
reader-attachment-count = { $count ->
    [one] { $count } attachment
   *[other] { $count } attachments
}

## The certificate banner's Details dialog (status.rs)

# Button: closes the dialog.
status-details-close = Close
# Button: tries to connect again.
status-details-retry = Retry
# The dialog's heading. { $name } is the account's name.
status-details-heading = Why Sealwax stopped connecting to { $name }
# A line naming a server. { $what } is "Incoming mail (IMAP)" or similar, { $host } the
# server's host name, { $port } its port number, { $security } the connection's security
# (TLS, STARTTLS...).
status-server-line = { $what }: { $host }, port { $port }, { $security }
status-server-imap = Incoming mail (IMAP)
status-server-pop3 = Incoming mail (POP3)
status-server-smtp = Outgoing mail (SMTP)
# The dialog's text for a server on this computer whose certificate was trusted before.
# { $host } is the server's host name; { $imap } and { $smtp } are two lines naming the
# servers. Keep "accounts.toml" and the line breaks (the empty lines) as they are.
status-details-pinned =
    Sealwax checks a server's certificate before it signs in, and { $host } no longer shows the certificate you trusted for it. { $host } is on this computer: the program that serves it, such as Proton Mail Bridge, may have made a new one, for instance after it was reinstalled. Sealwax never signs in to a server it can't verify.

    To trust the new certificate, put its SHA-256 fingerprint in the server's certificate line in accounts.toml (the user guide shows how), then Retry.

    { $imap }
    { $smtp }
# The dialog's text for a server whose certificate doesn't verify. { $host } is the incoming
# server's host name; { $imap } and { $smtp } are two lines naming the servers.
status-details-unverified =
    Sealwax checks a server's certificate before it signs in, and { $host }'s no longer verifies. It may have changed or expired, or a network that inspects secure connections, as some workplace, school and hotel networks do, may stand in between. Sealwax never signs in to a server it can't verify.

    Try another network, then Retry. If it keeps happening, ask your provider about its certificate.

    { $imap }
    { $smtp }

## Desktop notifications for new mail (notify.rs)

# A notification's button: moves the message to the archive. May not be shown by every desktop.
notify-archive = Archive
# A notification's button: marks the message read.
notify-mark-read = Mark Read
# The title of one notification that counts several new messages.
notify-count-title = New mail
# A toast shown when the message of a notification you clicked has been moved or deleted.
notify-gone = The message was moved or deleted
# The title of a notification whose message has no sender name or address.
notify-unknown-sender = Unknown sender
# The body of a notification whose message has no subject.
notify-no-subject = (no subject)
# { $count } is the number of new messages.
notify-new-messages = { $count ->
    [one] { $count } new message
   *[other] { $count } new messages
}
# The senders of new mail, newest first. { $first }, { $second } and { $third } are sender names.
notify-senders-two = { $first } and { $second }
notify-senders-three = { $first }, { $second } and { $third }
# { $others } is "1 other" or "2 others" (the message below).
notify-senders-more = { $first }, { $second }, { $third } and { $others }
# { $count } is the number of other senders, at least 1.
notify-others = { $count ->
    [one] { $count } other
   *[other] { $count } others
}

## Move to… and Go to Folder… (move_to.rs)

# The Move to… picker's title and search field placeholder. { $count } is the number of
# messages being moved.
move-title = { $count ->
    [one] Move { $count } message to…
   *[other] Move { $count } messages to…
}
# Go to Folder…'s title and search field placeholder.
move-go-title = Go to folder…
# The first choice in Go to Folder…: the combined inboxes of all accounts.
move-all-inboxes = All Inboxes
# The folder list's name for screen readers.
move-list = Folders
# Shown when no folder matches what was typed.
move-empty = No matching folder
# What a screen reader says for a folder in Move to…. { $title } is the folder's name and
# { $detail } the server's own name for it, or the folders above it, or its account.
move-spoken-move = Move to { $title }
move-spoken-move-detail = Move to { $title }, { $detail }
# The same in Go to Folder….
move-spoken-go = Go to { $title }
move-spoken-go-detail = Go to { $title }, { $detail }
# A folder's detail line in Go to Folder… when there is more than one account: { $detail } is
# the server's folder name or the folders above it, { $account } the account's name.
move-detail-account = { $detail } — { $account }

## Saved searches (saved_searches.rs)

# The heading of the dialog that asks for a name when you save the search typed.
saved-search-save-heading = Save Search
# A toast. { $count } is the most searches Sealwax keeps.
saved-search-limit = Sealwax keeps up to { $count } searches; remove one first
# A toast, when you open a saved search whose folder was deleted.
saved-search-folder-gone = This search's folder is gone; remove the search or save it again
# The heading of the dialog that renames a saved search. { $name } is its current name.
saved-search-rename-heading = Rename “{ $name }”
# The dialog's button.
saved-search-rename = Rename
# The label of the field for a saved search's name.
saved-search-name = Name

## Folders: New Folder, Rename and Delete (folders.rs)

# Why a folder command is unavailable: shown as the tooltip of its disabled menu item.
folder-why-gone = The folder is gone
folder-why-no-subfolders = This folder can't have subfolders
folder-why-special = Special folders keep their names and places
folder-why-holds-special = It holds a special folder
folder-why-not-folder = Not a folder
folder-why-no-account = The account is gone
folder-why-closing = Sealwax is closing
# The dialog's text for an account that isn't connected. { $name } is the account's name.
folder-offline = { $name } is offline. Its folders can change once it is connected again.
# The dialog's heading. { $account } is the account's name.
folder-new-heading = New Folder in { $account }
# The dialog's heading. { $name } is the parent folder's name.
folder-new-sub-heading = New Subfolder in “{ $name }”
# The dialog's heading. { $name } is the folder's name.
folder-rename-heading = Rename “{ $name }”
# The dialog's buttons.
folder-create = Create
folder-rename = Rename
folder-delete = Delete
# The label of the field for a folder's name.
folder-name = Folder name
# Toasts about a folder change. { $name } and { $old } are folder names, { $why } the reason
# for a failure, such as "the account is offline" (a phrase that follows the colon).
folder-created = Created “{ $name }”
folder-create-failed = Couldn't create “{ $name }”: { $why }
folder-renamed = Renamed “{ $old }” to “{ $name }”
folder-rename-failed = Couldn't rename “{ $old }”: { $why }
folder-deleted = Deleted “{ $name }”
folder-delete-failed = Couldn't delete “{ $name }”: { $why }
folder-no-engine = Not connected to the mail engine
# The delete dialog's heading. { $name } is the folder's name.
folder-delete-heading = Delete “{ $name }” and everything in it?
# What a delete takes. { $place } is "local" for an account whose folders are on this
# computer, otherwise "server". { $name } is the folder's name.
folder-delete-empty = { $place ->
    [local] Sealwax deletes “{ $name }” from this computer for good. It holds no messages.
   *[server] The server deletes “{ $name }” for good. It holds no messages.
}
# { $under } is "its subfolder" or "its 3 subfolders".
folder-delete-subfolders = { $place ->
    [local] Sealwax deletes “{ $name }” and { $under } from this computer for good. They hold no messages.
   *[server] The server deletes “{ $name }” and { $under } for good. They hold no messages.
}
# { $held } is "the message" or "the 14 messages".
folder-delete-messages = { $place ->
    [local] Sealwax deletes “{ $name }” and { $held } in it from this computer, for good.
   *[server] The server deletes “{ $name }” and { $held } in it, for good.
}
folder-delete-all = { $place ->
    [local] Sealwax deletes “{ $name }”, { $under } and { $held } in them from this computer, for good.
   *[server] The server deletes “{ $name }”, { $under } and { $held } in them, for good.
}
# { $count } is the number of subfolders, at least 1.
folder-its-subfolders = { $count ->
    [one] its subfolder
   *[other] its { $count } subfolders
}
# { $count } is the number of messages (0 or more).
folder-the-messages = { $count ->
    [one] the message
   *[other] the { $count } messages
}
# What the name dialog says under the name it can't take. { $delimiter } is the character
# that separates folder levels on the account, such as / or .
folder-name-empty = Type a name for the folder.
folder-name-delimiter = A folder name can't contain “{ $delimiter }”: it separates folders on this account.
folder-name-wildcard = A folder name can't contain “*” or “%”.
folder-name-control = A folder name can't contain a line break.
folder-name-taken = There is a folder with this name here already.
folder-name-hidden = Sealwax hides folders with this name: other mail programs keep their own things in them.
# Why a folder change failed: a phrase after "Couldn't create “Name”: ".
folder-why-name-empty = type a name for the folder
folder-why-name-delimiter = a folder name can't contain “{ $delimiter }”: it separates folders on this account
folder-why-name-wildcard = a folder name can't contain “*” or “%”
folder-why-name-control = a folder name can't contain a line break
folder-why-name-taken = there is a folder with this name here already
folder-why-name-hidden = Sealwax hides folders with this name: other mail programs keep their own things in them
folder-why-offline = the account is offline
folder-why-not-allowed = this folder can't change that way
folder-why-missing = the folder is gone
# { $text } is what the mail server said.
folder-why-refused = the server said “{ $text }”
folder-why-lost = the connection was lost; Sealwax reads the folders again when it reconnects
folder-why-store = the local store failed

## Pinned senders (pins.rs)

# Why Pin Sender, Pin Domain or Unpin Sender is unavailable: the tooltip of its disabled item.
pins-why-select = Select a message
pins-why-unloaded = The selected messages haven't loaded
pins-why-sender-pinned = This sender is pinned
pins-why-group-sender = Group by Sender to pin one sender
pins-why-domain-pinned = This domain is pinned
pins-why-group-domain = Group by Domain to pin a domain
pins-why-group-not-pinned = This group isn't pinned
pins-why-sender-is-pinned = The sender is pinned
pins-why-no-domain = The sender has no domain
pins-why-domain-is-pinned = The domain is pinned
pins-why-sender-not-pinned = The sender isn't pinned
pins-why-not-command = Not a pin command
# { $count } is the number of senders pinned at once, at least 2 here.
pins-n-senders = { $count } senders
# Toasts after pinning. { $who } is the sender's or domain's name, or "3 senders" (above).
pins-pinned = { $who } is pinned
pins-pinned-until-read = { $who } pinned until read
# The toast's button: makes the pin stay after the mail is read.
pins-keep-pinned = Keep Pinned
# Toasts after unpinning. { $key } is the sender's address or domain.
pins-unpinned = { $key } unpinned
# { $count } is the number of pins removed, at least 2 here.
pins-removed = { $count } pins removed
# The toast's button: puts the pins back.
pins-undo = Undo
# The Pinned Senders dialog.
pins-heading = Pinned Senders
pins-description = Their mail comes first in each Inbox and in All Inboxes. Pin a sender or a domain from a message's right-click menu.
pins-none = Nothing is pinned
pins-none-hint = Choose Pin Sender or Pin Domain on a message
# What a pin names: a single sender or a whole domain (the row's second line).
pins-kind-sender = Sender
pins-kind-domain = Domain
# The choices of a drop-down: how long a pinned sender's mail comes first.
pins-until-read = Until read
pins-always = Always
pins-mode-tooltip = How long their mail comes first: until you read it, or as long as it is in the Inbox
# The drop-down's name for screen readers.
pins-mode-label = Keep first
# A button (an icon) that removes a pin: tooltip and name for screen readers.
pins-unpin = Unpin

## The message list's right-click menu (message_menu.rs)

# The menu's name for screen readers.
message-menu-label = Message menu

## Load Older Mail… (older.rs, issue #59)

older-dialog-heading = Load Older Mail
# { $folder } is the folder's name.
older-dialog-body-folder = Sealwax downloads the older mail in { $folder } from the server, in the background: each message's headers and preview, and the whole message when you open it. Stop it from the folder's menu.
# { $account } is the account's name.
older-dialog-body-account = Sealwax downloads the older mail in every folder of { $account } that syncs, in the background: each message's headers and preview, and the whole message when you open it. Stop it from the account's menu.
# A choice, above the day: the mail from the day chosen on.
older-dialog-since = Back to this day
# The captions over the day, the month and the year of that day.
older-dialog-day = Day
older-dialog-month = Month
older-dialog-year = Year
# The other choice: the whole folder.
older-dialog-all = All mail
# The dialog's button.
older-dialog-load = Load
# A toast once the dialog sent the request.
older-started = Loading older mail…
# Toasts when an account's loads end. { $account } is the account's name, { $count } the messages loaded.
older-done = { $count ->
    [one] { $account }: { $count } older message loaded
   *[other] { $account }: { $count } older messages loaded
}
older-stopped = { $count ->
    [one] { $account }: stopped after { $count } older message
   *[other] { $account }: stopped after { $count } older messages
}
# Why the commands don't apply (tooltips).
older-why-pop3 = A POP3 account's mail is all on this computer
older-why-not-loading = No older mail is loading here

## Mail commands: role folder names, toasts, tooltips (triage.rs)

# The names a role folder goes by, wherever Sealwax names one: the sidebar, pickers and toasts.
folder-role-inbox = Inbox
folder-role-drafts = Drafts
folder-role-sent = Sent
folder-role-archive = Archive
folder-role-junk = Junk
folder-role-trash = Trash
# Why a mail command is unavailable: a phrase in the tooltip of its disabled button, in
# lower case.
triage-why-already-read = already read
triage-why-already-unread = already unread
triage-why-no-other-folder = the account has no other folder
triage-why-not-mail-action = not a mail action
triage-why-already-archived = already archived
triage-why-no-archive = the account has no Archive folder
triage-why-no-inbox = the account has no Inbox
triage-why-no-junk = the account has no Junk folder
triage-why-already-there = already there
triage-why-no-folder-for-it = the account has no folder for it
triage-why-folders-gone = the messages' folders are gone
triage-why-several-accounts = the messages are in more than one account
# A number of messages, as the toasts below name them.
triage-messages = { $count ->
    [one] { $count } message
   *[other] { $count } messages
}
# The same, for the messages of a conversation.
triage-conversation-messages = { $count ->
    [one] { $count } message of the conversation
   *[other] { $count } messages of the conversation
}
# Toasts after a mail command. { $n } is the messages it took, as one of the two messages
# above ("3 messages"). { $folder } is a folder's name.
triage-done-read = Marked { $n } as read
triage-done-unread = Marked { $n } as unread
triage-done-star = Starred { $n }
triage-done-unstar = Unstarred { $n }
triage-done-archive = Archived { $n }
triage-done-delete-for-good = Deleted { $n } for good
triage-done-delete-moved = Moved { $n } to the { $folder }
triage-done-delete = Deleted { $n }
triage-done-not-junk = Moved { $n } to the Inbox as not junk
triage-done-junk = Moved { $n } to Junk
triage-done-move = Moved { $n } to { $folder }
# What a toast says when a folder it names is not known any more.
triage-another-folder = another folder
# A toast's sentence and, after it, what the command left alone. { $text } is a sentence
# above and { $left } the sentences below, joined.
triage-done-and-left = { $text }. { $left }
# What a command left alone, and why. { $n } is a number of messages ("3 messages"), { $count }
# the number, { $folder } a folder's name.
triage-left-already-archived = { $count ->
    [one] { $n } was already archived
   *[other] { $n } were already archived
}
triage-left-already-junk = { $count ->
    [one] { $n } was already in Junk
   *[other] { $n } were already in Junk
}
triage-left-already-in = { $count ->
    [one] { $n } was already in { $folder }
   *[other] { $n } were already in { $folder }
}
triage-left-no-archive = { $count ->
    [one] { $n } was left where it was: no Archive folder
   *[other] { $n } were left where they were: no Archive folder
}
triage-left-no-junk = { $count ->
    [one] { $n } was left where it was: no Junk folder
   *[other] { $n } were left where they were: no Junk folder
}
triage-left-no-messages-folder = { $count ->
    [one] { $n } was left where it was: { $folder } takes no messages
   *[other] { $n } were left where they were: { $folder } takes no messages
}
triage-left-gone = { $count ->
    [one] { $n } was already gone
   *[other] { $n } were already gone
}
triage-left-as-was = { $count ->
    [one] { $n } was left as it was
   *[other] { $n } were left as they were
}
# Marking a folder read. { $name } is the folder's name, { $n } the messages ("3 messages").
triage-folder-nothing-unread = Nothing in { $name } was unread
triage-folder-read = Marked { $n } in { $name } as read
# Empty Trash. { $account } is the account's name, { $n } the messages ("3 messages").
triage-trash-empty = { $account }'s Trash is already empty
triage-trash-emptied = Emptied { $account }'s Trash — { $n } deleted for good
# Undo's toast.
triage-undone = Undone
# { $text } is the sentences below that say what Undo couldn't bring back, joined.
triage-undone-and-lost = Undone. { $text }
triage-lost-deleted = { $count ->
    [one] { $n } was deleted for good and can't be brought back
   *[other] { $n } were deleted for good and can't be brought back
}
triage-lost-unknown = { $n } couldn't be found to bring back
triage-lost-read-below = { $n } further back on the server stay read
triage-lost-expunge-below = { $n } further back on the server stay deleted for good
# A toast's sentence followed by an extra sentence. { $lead } says what else happened.
triage-notice-lead = { $text }. { $lead }
triage-store-failed = The change couldn't be saved in the mail store
triage-nothing-to-change = Nothing to change
triage-undo-failed = The change couldn't be undone
# The server refused changes and the messages are back as they were. { $n } is the messages
# ("3 messages"), { $named } is "yes" when { $account } (the account's name) starts the
# sentence, and "no" when it doesn't, so the sentence starts with a capital.

triage-refused-flags = { $count ->
    [one] { $named ->
        [yes] { $account }: the server didn't change { $n }; it's back as it was
       *[no] The server didn't change { $n }; it's back as it was
    }
   *[other] { $named ->
        [yes] { $account }: the server didn't change { $n }; they're back as they were
       *[no] The server didn't change { $n }; they're back as they were
    }
}

triage-refused-move = { $count ->
    [one] { $named ->
        [yes] { $account }: the server didn't move { $n }; it's back where it was
       *[no] The server didn't move { $n }; it's back where it was
    }
   *[other] { $named ->
        [yes] { $account }: the server didn't move { $n }; they're back where they were
       *[no] The server didn't move { $n }; they're back where they were
    }
}

triage-refused-expunge = { $count ->
    [one] { $named ->
        [yes] { $account }: the server didn't delete { $n }; it's back
       *[no] The server didn't delete { $n }; it's back
    }
   *[other] { $named ->
        [yes] { $account }: the server didn't delete { $n }; they're back
       *[no] The server didn't delete { $n }; they're back
    }
}

triage-refused-folder-read = { $count ->
    [one] { $named ->
        [yes] { $account }: the server didn't mark { $n } as read; it's back as it was
       *[no] The server didn't mark { $n } as read; it's back as it was
    }
   *[other] { $named ->
        [yes] { $account }: the server didn't mark { $n } as read; they're back as they were
       *[no] The server didn't mark { $n } as read; they're back as they were
    }
}

triage-refused-copy = { $named ->
    [yes] { $account }: the server didn't copy { $n } where a rule asked
   *[no] The server didn't copy { $n } where a rule asked
}

triage-refused-empty-trash = { $count ->
    [one] { $named ->
        [yes] { $account }: the server didn't delete { $n } further back in the Trash; it's still there
       *[no] The server didn't delete { $n } further back in the Trash; it's still there
    }
   *[other] { $named ->
        [yes] { $account }: the server didn't delete { $n } further back in the Trash; they're still there
       *[no] The server didn't delete { $n } further back in the Trash; they're still there
    }
}

## The application: toasts and headings (application.rs)

# A toast after Retry on the banner.
app-reconnecting = Connecting again…
# A toast after Try Again on the banner about folders that couldn't be synced, and after Try Saving Again for a sent message's copy.
app-trying-again = Trying again…
# The heading above the message list while a search is shown.
app-search-heading = Search
# Toasts when a command's messages couldn't be gathered.
app-selection-not-loaded = Some selected messages didn't load in time; nothing changed
app-conversation-not-loaded = The conversation's mail didn't load; nothing changed
app-sender-not-loaded = The sender's mail didn't load; nothing changed
# A command was still gathering its messages when others were selected.
app-selection-changed = The selection changed. No action was taken.
# The heading of the message list when it shows all accounts' Inboxes.
app-all-inboxes = All Inboxes
# What Empty Trash calls the account when its name is unknown.
app-the-account = the account
# The button of a toast that offers to take the action back.
app-undo = Undo
# A toast. { $error } is the reason, in English (from the mail store).
app-store-not-opened = The mail store could not be opened: { $error }

## Rebuilding the search index, and the notice when the window closes (search.rs, background.rs)

# Toasts of Rebuild Search Index. { $messages } is the number of messages, { $seconds } the time it
# took, a number such as "2.5".
app-index-rebuilding = Rebuilding the search index…
app-index-failed = The search index couldn't be rebuilt
# { $count } is the number of messages and { $formatted } the same number written with
# thousands separators ("1,234").
app-index-messages = { $count ->
    [one] { $count } message
   *[other] { $formatted } messages
}
app-index-rebuilt = Search index rebuilt: { $messages } in { $seconds } s
# The name of an account without a label of its own, in the unread count shared with the
# desktop. { $number } is its place in the sidebar, from 1.
mailbox-account-number = Account { $number }
# A desktop notification when the last window closes and Sealwax keeps running. { $key } is
# the Quit key, such as Ctrl+Q.
app-background-title = Sealwax keeps running
app-background-quit-key = To quit, open Sealwax and press { $key }.
app-background-quit-menu = To quit, open Sealwax and choose Quit in its menu.
# { $quit } is one of the two sentences above. Keep "enabled = false", "[background]" and
# "config.toml" as they are.
app-background-body = Mail keeps syncing and new mail is still notified while the window is closed. { $quit } To quit whenever the window closes, set enabled = false under [background] in config.toml.

## The main window: panes, buttons and empty states (window/mod.rs, window/empty.rs, window/tooltips.rs)

# The name of the folder list (a button that shows it in a narrow window, and the pane's title).
window-folders = Folders
# The compose button's label beside the message list, short.
window-new = New
window-new-message = New message
# A button (an icon) in the reader's toolbar: tooltip and name for screen readers.
window-back-to-list = Back to the list
# The titles of the window's panes, for screen readers and the narrow window's header.
window-page-messages = Messages
window-page-message = Message
window-page-mail = Mail
# An icon button's tooltip. { $label } is its name and { $keys } its shortcut keys, such as "c, Ctrl+N".
window-tooltip-keys = { $label } ({ $keys })
# The empty message list.
empty-folder-title = No messages
empty-folder-description = Messages in this folder appear here.
empty-add-account = Add an account
empty-no-accounts-title = No accounts yet
empty-no-accounts-body = Add your first account. An address and a password, or Microsoft sign-in, is all it takes.
# A hint under the button. { $keys } is the keys of the command palette, such as "Ctrl+Shift+P / F1".
empty-palette-hint = or press { $keys } for every command
empty-palette-hint-unbound = or open the command palette for every command
# The reader before a message is picked.
empty-no-message-title = No message selected
empty-no-message-body = Pick a message in the list to read it here.
# The reader while several messages are selected.
empty-batch-title = No messages selected
empty-batch-hint = Every action here applies to all of them. Escape leaves the select mode.
# { $count } is the number of messages selected.
empty-messages-selected = { $count ->
    [one] { $count } message selected
   *[other] { $count } messages selected
}
# A group's page: the number of messages in it, and with how many are unread.
empty-group-count = { $count ->
    [one] { $count } message
   *[other] { $count } messages
}
# { $count } is the number of messages, { $unread } how many are unread.
empty-group-count-unread = { $count ->
    [one] { $count } message, { $unread } unread
   *[other] { $count } messages, { $unread } unread
}
# { $counted } is one of the two messages above.
empty-group-hint = { $counted }. Every action here applies to all of them; Enter shows them.

## The banner above the window: problems with the keyring, the accounts and the network (window/banner.rs)

# Each state has a title (one line), a body (what happened and what to do) and buttons.
# { $name } is an account's name, { $host } a server's host name.
banner-no-keyring-title = No keyring found
banner-no-keyring-body = Passwords and sign-ins stay in memory until Sealwax quits, so you'll type them again next time. Start a Secret Service such as gnome-keyring to keep them.
banner-certificate-title = Sealwax stopped connecting to { $name }
banner-certificate-body = { $host } shows a certificate that no longer verifies, and Sealwax never signs in to a server it can't verify. A network that inspects secure connections can cause this: try another network, then Retry.
banner-sign-in-title = { $name } needs you to sign in again
banner-sign-in-browser-body = Microsoft ended the session. Sealwax keeps your mail; nothing syncs until you sign in.
banner-sign-in-password-body = The server stopped accepting the password Sealwax has. Sealwax keeps your mail; nothing syncs until you type it again.
banner-add-again-title = { $name } must be added again
banner-add-again-body = A server saved for it isn't one of Microsoft's, and Sealwax gives a Microsoft sign-in only to Microsoft's servers, so it doesn't connect there. Remove the account (Remove Account, in the main menu) and add it again.
banner-sending-off-title = Sending is turned off for { $name }
banner-sending-off-body = Microsoft 365 has SMTP AUTH, which mail apps send with, turned off for this mailbox or its organization, so your messages wait in the outbox. Ask your organization's admin to turn it on for your mailbox; Sealwax tries again by itself.
banner-quota-title = { $name }'s mailbox is full
banner-quota-body = The server has no room for more mail: new messages may bounce, and changes can't be saved. Delete mail you don't need, or ask your provider for more space.
# { $name } is the account's name.
banner-partial-title = Some folders in { $name } aren't up to date
banner-partial-body = Sealwax couldn't sync them. The other folders still work, and Sealwax tries again by itself.
banner-uncertain-title = A message may have been sent
banner-sent-copy-title = A sent message isn't in your Sent folder
banner-offline-title = You're offline
banner-offline-body = Sealwax shows the mail it has and syncs again when the network is back.
banner-offline-waiting-body = Sealwax shows the mail it has, keeps your changes and sends them when the network is back.
banner-unreachable-one-title = Can't reach your mail server
banner-unreachable-title = Can't reach your mail servers
banner-unreachable-body = Sealwax shows the mail it has and tries again by itself. Check your connection, or try another network.
banner-unreachable-waiting-body = Sealwax shows the mail it has, keeps your changes and tries again by itself. Check your connection, or try another network.
# A short label in the offline strip: { $count } is the number of changes waiting for a server.
banner-waiting = { $count } waiting
# The banner's buttons. "Retry" and "Details" belong to the certificate state.
banner-dismiss = Dismiss
banner-details = Details
banner-retry = Retry
banner-try-again = Try Again
banner-sign-in = Sign in
banner-type-password = Type the password again
banner-choose = Choose…
banner-open-file = Open File
# A sentence added after a banner's body when more states wait behind it. { $count } is
# how many, at least 1.
banner-more-sign-in = { $count ->
    [one] { $count } more account needs it too.
   *[other] { $count } more accounts need it too.
}
banner-more-alike = { $count ->
    [one] { $count } more account has the same problem.
   *[other] { $count } more accounts have the same problem.
}
banner-more-problems = { $count ->
    [one] { $count } more problem waits after this one.
   *[other] { $count } more problems wait after this one.
}
# { $body } is a banner's body and { $more } one of the three sentences above.
banner-body-more = { $body } { $more }

## The sidebar (window/sidebar.rs)

# An account's state, in words beside its name in the sidebar (lower case, short).
sidebar-status-synced = synced
sidebar-status-syncing = syncing…
sidebar-status-offline = offline
sidebar-status-needs-sign-in = needs sign-in
sidebar-status-bad-certificate = bad certificate
sidebar-status-add-again = needs adding again
sidebar-status-sending-off = sending off
sidebar-status-quota-full = mailbox full
sidebar-status-partial = partly synced
# While Load Older Mail… runs (issue #59): { $percent } is how far it has come, 0 to 100.
sidebar-status-loading-older = older mail { $percent }%
# The footer's words for the accounts as a whole, after "2 accounts · " (lower case, short).
sidebar-summary-sign-in = sign-in needed
sidebar-summary-add-again = adding again needed
sidebar-summary-all-synced = all synced
# The footer: { $accounts } is "2 accounts" and { $state } one of the words above.
sidebar-summary = { $accounts } · { $state }
sidebar-no-accounts = No accounts
# { $count } is the number of accounts.
sidebar-accounts = { $count ->
    [one] { $count } account
   *[other] { $count } accounts
}
# The list pane's subtitle for All Inboxes: { $unread } is a number, { $accounts } is "2 accounts".
sidebar-unread-accounts = { $unread } unread · { $accounts }
# The list pane's subtitle for a folder: { $count } is "3 unread", { $account } the account's name.
sidebar-count-account = { $count } · { $account }
sidebar-all-inboxes = All Inboxes
# A folder's count in words (accessible labels, the list's subtitle). { $count } is a number.
sidebar-count-drafts = { $count } drafts
sidebar-count-unread = { $count } unread
# What a screen reader says for a folder row. { $name } is the folder's name, { $count } its
# count in words ("3 unread"), or a number for a folded folder whose subfolders have unread mail.
sidebar-folder-count = { $name }, { $count }
sidebar-folder-unread-below = { $name }, { $count } unread with its subfolders
# The narrow sidebar's button for a folder: { $folder } and { $account } are names.
sidebar-rail-folder = { $folder } · { $account }
# What a screen reader says for an account's heading. { $status } is one of the words at the top.
sidebar-account-label = { $name }, { $status }
sidebar-account-label-unread = { $name }, { $status }, { $unread } unread
# A tooltip: why Mark Folder as Read is unavailable.
sidebar-why-nothing-unread = Nothing here is unread
# A folder's context menu item.
sidebar-new-subfolder = New Subfolder…
# The button at the bottom of the sidebar: tooltip and name for screen readers.
sidebar-open-config = Open config.toml
# The heading above the saved searches.
sidebar-searches = Searches
# A saved search's name for screen readers. { $name } is what the user named it.
sidebar-saved-search = Saved search { $name }
# The row that unfolds an account's other folders, and its name for screen readers.
sidebar-more-folders = More folders
sidebar-more-folders-in = More folders in { $account }

## The message list: date sections (list/sections.rs)

# Headings that divide the message list. Shown in capitals by the stylesheet.
list-section-pinned = Pinned
list-section-today = Today
list-section-yesterday = Yesterday
list-section-this-week = This week
list-section-this-month = This month
list-section-older = Older

## The message list: rows, groups and suggestions (list/row.rs, list/groups.rs, list/suggestions.rs)

# What a screen reader says for a message row: these phrases are joined with commas, after
# the sender, the subject and the time ("Unread, Kari, Subject, 10:32, 3 messages, starred").
list-row-unread = Unread
list-row-no-subject = no subject
# { $count } is the number of messages in the conversation, at least 2.
list-row-thread = { $count ->
    [one] { $count } messages
   *[other] { $count } messages
}
list-row-pinned-sender = pinned sender
list-row-starred = starred
list-row-attachments = has attachments
# The name of a row's checkbox, for screen readers.
list-row-selected = Selected
# A tooltip on the pin icon of a message row or a sender's row.
list-pinned-sender = Pinned sender
list-pinned = Pinned
# What the list shows for a message without a subject.
list-no-subject = (no subject)
# The name of the list of groups, for screen readers.
list-groups-senders = Senders
list-groups-conversations = Conversations
# { $counted } is the group's size, such as "12 messages, 3 unread" (below).
list-group-conversation-of = conversation of { $counted }
# What a screen reader says for a sender's row. { $name } is a name, { $key } the address or
# domain, { $counted } the size ("2 messages, 1 unread"), { $time } the time of the newest.
list-group-label = { $name }, { $key }, { $counted }, newest { $time }
list-group-label-pinned = { $name }, { $key }, { $counted }, newest { $time }, pinned
# A group's size. { $count } is the number of messages, { $unread } how many are unread.
list-group-count = { $count ->
    [one] { $count } message
   *[other] { $count } messages
}
list-group-count-unread = { $count ->
    [one] { $count } message, { $unread } unread
   *[other] { $count } messages, { $unread } unread
}
# The search field's suggestion list, for screen readers.
list-suggestions = Search suggestions
# A person suggested in the search field. { $address } is an address, { $count } the number
# of messages with them.
list-suggestion-detail = { $count ->
    [one] { $address } · { $count } message
   *[other] { $address } · { $count } messages
}

## The message list: search, chips, empty states and Group by (list/mod.rs)

# The search field's placeholder. Keep the search words from:, has:attachment and is:unread
# as they are: they are what the search understands.
list-search-placeholder = Search — from: has:attachment is:unread
# The search field's name for screen readers.
list-search-label = Search mail
# The list's subtitle while a search runs, and when it found nothing.
list-searching-all = Searching all folders…
list-searching = Searching…
list-no-results = No results
# { $count } is the number of results.
list-results = { $count ->
    [one] { $count } result
   *[other] { $count } results
}
# { $count } is the number of results shown; more can be fetched.
list-results-more = { $count }+ results
# { $counted } is one of the three messages above.
list-results-everywhere = { $counted } in all folders
# The chips above the list: short.
list-chip-all = All
list-chip-unread = Unread
list-chip-starred = Starred
list-chip-attachments = Attachments
# The row under the search field: where to search. The two chips are the folder shown (named
# by the folder) and "All folders".
list-scope-caption = Search in
list-scope-all = All folders
# A line under the list while older messages load.
list-loading-older = Loading older messages…
# Empty states of the message list: a title and a line of help.
list-empty-nothing-title = No folder
list-empty-nothing = Pick a folder to see its messages.
list-empty-search = No messages match the search.
list-empty-unread-title = No unread messages
list-empty-unread = Everything here is read.
list-empty-starred-title = No starred messages
list-empty-starred = Starred messages appear here.
list-empty-attachments-title = No attachments
list-empty-attachments = Messages with attachments appear here.
list-empty-conversations = Conversations of messages here appear here.
list-empty-senders = Senders of messages here appear here.
# The Group by menu: its name, its choices and the button's tooltip for each.
list-group-by = Group by
list-group-none = Don't Group
list-group-conversation = Conversation
list-group-sender = Sender
list-group-domain = Domain
list-group-tooltip-none = Group by: one row per message
list-group-tooltip-conversation = Group by: conversation
list-group-tooltip-sender = Group by: sender
list-group-tooltip-domain = Group by: domain
# The line under grouped rows. { $count } is a number written with a thousands separator, "5,000".
list-capped-conversations = Only the newest { $count } conversations are listed. Search to find older mail.
list-capped-domains = Only the newest { $count } domains are listed. Search to find older mail.
list-capped-senders = Only the newest { $count } senders are listed. Search to find older mail.


## The reading pane: the toolbar, the conversation and its message cards

# The reading pane's toolbar button that goes to the previous message of the list: its tooltip and its name for screen readers.
reader-previous = Previous message
# The same for the next message.
reader-next = Next message
# The toolbar's menu button with the less common commands: its tooltip and its name for screen readers.
reader-more = More
# Where the open message stands in the list, beside the previous and next buttons. { $number } is its place and { $total } how many there are.
reader-position = { $number } of { $total }
# A button's tooltip when it has keys. { $title } is the command's name and { $keys } the keys, e.g. "Archive (e, y)".
reader-tooltip-keys = { $title } ({ $keys })
# A button's tooltip when the command doesn't apply. { $named } is the tooltip without the reason and { $reason } says why, e.g. "Archive (e, y) — already archived".
reader-tooltip-reason = { $named } — { $reason }

# The heading of a message that has no subject.
reader-no-subject = (No subject)
# A tooltip and a name for screen readers: the button that shows or hides a message's header details (From, To, Date…).
reader-details = Details
reader-details-label = Details
# The labels of the header details, each beside its value. Keep them short.
reader-details-from = From
reader-details-reply-to = Reply to
reader-details-to = To
reader-details-cc = Cc
reader-details-date = Date
reader-details-list = List
# What a screen reader says for an open message's header. { $name } is the sender and { $date } the date.
reader-card-header-label = { $name }, { $date }, expanded
# A name for screen readers: the message text shown as plain text, and the web page that shows a formatted message.
reader-text-label = Message text
reader-body-label = Message body

# The row that stands for earlier messages the conversation hides. { $count } is how many.
reader-fold = { $count ->
    [one] { $count } earlier message
   *[other] { $count } earlier messages
}
# What a screen reader says for that row.
reader-fold-label = { $count ->
    [one] { $count } earlier message, folded; show them
   *[other] { $count } earlier messages, folded; show them
}
# How many messages a conversation holds. { $count } is the number.
reader-conversation-size = { $count ->
    [one] { $count } message
   *[other] { $count } messages
}
# A name for screen readers. { $size } is how many messages, as in "12 messages".
reader-conversation-label = Conversation, { $size }
# Said when a conversation opens. { $size } is how many messages, as in "12 messages", and { $expanded } how many are open.
reader-conversation-announce = Conversation, { $size }, { $expanded } expanded
# What a screen reader says for a closed message in a conversation. { $sender } is who sent it and { $time } when.
reader-row-label = { $sender }, { $time }, collapsed
reader-row-label-unread = { $sender }, { $time }, unread, collapsed

# A notice in place of a message's text.
reader-notice-gone = This message is no longer here.
reader-notice-empty = This message has no text.
reader-notice-not-downloaded = The rest of this message hasn't been downloaded yet.
# A notice while a message is downloading.
reader-downloading = Downloading…
# A button beside a notice, to try again.
reader-retry = Retry
reader-try-again = Try Again
# Above a message shown as text instead of formatted.
reader-text-fallback = This message is shown as text: its formatted view isn't available.
reader-text-no-sandbox = This message is shown as text: in this Flatpak WebKit can't keep its formatted view in a sandbox of its own, so Sealwax doesn't use it.
# Why a message couldn't be downloaded, shown in place of its text.
reader-download-offline = This message couldn't be downloaded: the mail server can't be reached.
reader-download-sign-in = This message couldn't be downloaded: the account needs you to sign in again.
reader-download-gone = This message is no longer on the server.
reader-download-store = This message couldn't be saved on this computer.
reader-download-keyring = This message couldn't be downloaded: Sealwax couldn't read the account's password or sign-in from your keyring. If the keyring is locked, unlock it and try again.
reader-download-other = This message couldn't be downloaded.

# Why the bytes of a message or an attachment aren't there. Each is a fragment that follows "…: " in other messages, in lower case; where the sentence needs a capital, the program capitalizes its first letter.
reader-reason-offline = the mail server can't be reached
reader-reason-sign-in = the account needs you to sign in again
reader-reason-gone = the message is no longer on the server
reader-reason-store = it couldn't be read on this computer
reader-reason-keyring = the account's password or sign-in couldn't be read from your keyring
reader-reason-download = it couldn't be downloaded
reader-reason-not-downloaded = the message hasn't been downloaded yet
reader-reason-unreadable = it couldn't be read from the message
reader-reason-closed = the message is no longer open in the reader

## Quoted text in a message

# The "…" button that shows the quoted text of a reply: its tooltip and its name for screen readers.
reader-quote-show = Show quoted text
reader-quote-hide = Hide quoted text

## A message attached to another message, opened in the reading pane

# The bar above an attached message. { $name } is the attachment's file name.
reader-attached-bar = Attached message · { $name }
# A name for screen readers.
reader-attached-label = Attached message
reader-attached-back = Back
reader-attached-back-tooltip = Back to the message it's attached to
# A message shown briefly at the bottom of the window.
reader-attached-too-deep = That message is nested too deep to open here.

## Links in a message that go somewhere other than they say

# The warning above a link. The first is the title when the link's address is shown as something else, the second when its text and its target differ.
reader-link-disguised-title = The link's address is disguised
reader-link-mismatch-title = The link text and its target differ
# The line under the title. { $shown } is the address the link's text shows. The tags make it bold: keep them.
reader-link-shows = It shows <b>{ $shown }</b>
# { $text } is the text of the link. The tags make it bold: keep them.
reader-link-says = Text says <b>{ $text }</b>
# The same two lines for a screen reader, without tags.
reader-link-shows-plain = It shows { $shown }
reader-link-says-plain = Text says { $text }
# Where the link really goes. { $opens } is the address and { $path } what follows it. The tags make the address bold: keep them.
reader-link-opens = Opens <b>{ $opens }</b>{ $path }
# What a screen reader says on reaching such a link. { $title } and { $said } are the lines above (without tags), { $opens } the address and { $path } what follows it.
reader-link-announce = { $title }. { $said }. Opens { $opens }{ $path }
# The dialog that asks before such a link opens.
reader-link-ask-heading = Open this link?
# { $text } is the link's text and { $target } where it goes. The tags make them bold: keep them.
reader-link-ask-mismatch = The link's text says <b>{ $text }</b>, but it opens <b>{ $target }</b>.
# { $shown } is the address the link's text shows and { $target } where it goes. The tags make them bold: keep them.
reader-link-ask-disguised = The link's address shows <b>{ $shown }</b> first, but it opens <b>{ $target }</b>.
# The dialog's button that opens the link.
reader-link-open = Open

## The quick reply under a conversation

# The text area's placeholder.
reader-quick-placeholder = Write a reply…
# The heading and the name for screen readers of the area that holds the quick reply.
reader-quick-label = Quick reply
# The quick reply's heading when it answers the user's own message.
reader-quick-reply = Reply
# The quick reply's heading. { $name } is who it answers.
reader-quick-reply-to = Reply to { $name }
# The same when it answers several people. { $name } is the first and { $rest } is how many more.
reader-quick-reply-to-others = { $rest ->
    [one] Reply to { $name } and { $rest } other
   *[other] Reply to { $name } and { $rest } others
}
# The button that opens the full composer, without and with its keys. { $keys } are the keys, e.g. Ctrl+Shift+E.
reader-quick-expand = Expand to the full composer
reader-quick-expand-keys = Expand to the full composer with { $keys }
# The quick reply's send button: its visible word, its name for screen readers, and the command's name in its tooltip.
reader-quick-send = Send
reader-quick-send-label = Send
reader-quick-send-tooltip = Send

# The buttons in a message's header: their tooltips and names for screen readers.
reader-card-reply = Reply
reader-card-reply-all = Reply all
reader-card-reply-sender = Reply to sender
reader-card-forward = Forward
reader-card-edit-draft = Edit draft
# The link in a message's header that leaves a mailing list: its text and its tooltip.
reader-unsubscribe = Unsubscribe
reader-unsubscribe-tooltip = Leave this mailing list

## Pictures a message loads from the internet

# A name for screen readers: the bar above a message whose images are hidden.
remote-banner-label = Remote images
remote-banner-text = Images are hidden so the sender can't tell you opened this.
remote-show-images = Show images
remote-always = Always for this sender
remote-no-sender = This message has no sender address
remote-always-tooltip = Load images from this sender without asking, in every message
# The quiet line of a message whose sender's images always load: its name for screen readers, its text, and the button that ends it.
remote-sender-note-label = Remote images
remote-sender-note-text = Images from this sender are always shown.
remote-hide = Hide
remote-hide-tooltip = Hide this sender's images again and ask first

## Attachments

# The button that saves all attachments: its visible words, its tooltip and its name for screen readers.
attachment-download-all = Download all
attachment-download-all-tooltip = Save every attachment into a folder
attachment-download-all-label = Download all
# A size when it is only an estimate. { $size } is the size, e.g. "1.2 MB".
attachment-size-estimate = about { $size }
# Buttons on an attachment's card.
attachment-open = Open
attachment-save = Save
attachment-cancel = Cancel
attachment-retry = Retry
# Names for screen readers of those buttons. { $name } is the file's name.
attachment-open-named = Open { $name }
attachment-save-named = Save { $name }
attachment-cancel-named = Cancel downloading { $name }
attachment-retry-named = Retry downloading { $name }
# What a screen reader says for an attachment. { $name } is the file's name, { $kind } its type, e.g. "PDF", and { $size } its size.
attachment-label = { $name }, { $kind }, { $size }
# The same for an attachment that can't be opened. { $warning } is the sentence that says why.
attachment-danger-label = { $name }, { $kind }, { $size }, can't be opened: { $warning }
attachment-downloading = Downloading…
# The warning on an attachment that Sealwax won't open.
attachment-danger-program = Sealwax won't open this file: it can run programs on your computer. Save it only if you trust the sender.
attachment-danger-disguised = Sealwax won't open this file: its name hides what kind of file it is. Save it only if you trust the sender.
# The title of the dialog that asks where to save an attachment, and the one that asks for the folder for all of them.
attachment-save-title = Save Attachment
attachment-folder-title = Download All Attachments
# A message shown briefly at the bottom of the window. { $name } is the file's name.
attachment-saved = Saved { $name }
# { $error } is why, in the system's words.
attachment-save-failed = Couldn't save it: { $error }
attachment-not-a-message = Couldn't read it as a message. Save it to look at it in another program.
attachment-copy-failed = Couldn't open it: it couldn't be copied on this computer.
# Why an attachment couldn't be downloaded. { $reason } is a sentence that starts with a capital letter and has no full stop, e.g. "The mail server can't be reached".
attachment-download-failed = Couldn't download it. { $reason }.
attachment-get-failed = Couldn't get it. { $reason }.
# What Download All says when it is done. { $place } is the folder's name.
attachment-saved-none = No attachment was saved
# { $saved } is how many were saved, all of them.
attachment-saved-all = { $saved ->
    [one] Saved { $saved } attachment to { $place }
   *[other] Saved { $saved } attachments to { $place }
}
# { $saved } of { $total } were saved.
attachment-saved-some = { $total ->
    [one] Saved { $saved } of { $total } attachment to { $place }
   *[other] Saved { $saved } of { $total } attachments to { $place }
}

## Encrypted and signed mail

# A notice in place of a message that couldn't be decrypted. Each starts with the same sentence.
protection-encrypted-smime = This message is encrypted. Sealwax can't read S/MIME encrypted mail yet.
protection-encrypted-flatpak = This message is encrypted. In the Flatpak, Sealwax can't reach your GnuPG keyring to decrypt it; the Arch package can.
protection-encrypted-no-gnupg = This message is encrypted. Install GnuPG to read it: Sealwax decrypts with your keyring.
protection-encrypted-no-key = This message is encrypted. None of the secret keys in your GnuPG keyring can open it.
protection-encrypted-failed = This message is encrypted. GnuPG couldn't decrypt it: the passphrase was cancelled, or the message is damaged.
# In place of a message whose text is inside its signature.
protection-signed-opaque = This message is signed in a way Sealwax can't open yet, so its text can't be shown.
# The quiet line above a message's text, and its tooltip when it says more. { $signer } is the name and address on the key that signed it.
protection-signed-not-checked = Signed · not checked
protection-signed-smime-tooltip = Sealwax can't check S/MIME signatures yet
protection-signed-flatpak-tooltip = In the Flatpak, Sealwax can't reach your GnuPG keyring
protection-signed-no-gnupg-tooltip = Install GnuPG to check PGP signatures
protection-signed-partial-tooltip = Only part of this message is signed, so the signature isn't checked
protection-signed-checked = Signed by { $signer } · checked
protection-signed-checked-tooltip = The signature is good, and your GnuPG keyring vouches for the key and for the sender's address on it
protection-signed-unverified = Signed by { $signer } · key not verified
protection-signed-unverified-tooltip = The signature is good, but your GnuPG keyring doesn't vouch for the key, or for the sender's address on it. Check the key's fingerprint with the sender, then certify it in GnuPG.
protection-signed-other = Signed by { $signer }, not by the sender
protection-signed-other-tooltip = The signature is good, but the key isn't the sender's address
protection-signed-distrusted = Signed by { $signer } · a key you don't trust
protection-signed-distrusted-tooltip = Your GnuPG keyring says not to trust this key
protection-signed-bad = The signature doesn't match: the message may have been changed
protection-signed-bad-tooltip = GnuPG says the content isn't what was signed
protection-signed-expired = Signed by { $signer } · expired
protection-signed-expired-tooltip = The key or the signature has expired
protection-signed-revoked = Signed by { $signer } · the key is revoked
protection-signed-revoked-tooltip = The key's owner has revoked it: don't rely on this signature
protection-signed-missing-key = Signed · the key isn't in your keyring
# { $key } is the key's identifier.
protection-signed-missing-key-tooltip = Import key { $key } into GnuPG to check the signature
protection-signed-error = Signed · couldn't be checked
protection-signed-error-tooltip = GnuPG couldn't check this signature
# The quiet line on a message shown decrypted, and its tooltip.
protection-decrypted = Encrypted · decrypted with your key
protection-decrypted-tooltip = The decrypted text stays in memory: it isn't saved, searched or quoted in replies
# The line under a signed or decrypted text when text around it isn't shown, and its tooltip.
protection-left-out-unsigned = Content outside the signed part isn't shown
protection-left-out-unencrypted = Text outside the encrypted part isn't shown
protection-left-out-tooltip = Anyone can add words around a signed or encrypted text. Show Original shows the whole message
# What a screen reader says for those lines. { $text } is the line and { $tooltip } its tooltip.
protection-note-label = { $text }. { $tooltip }.

## Print, Show Original and Save as .eml

# The header printed above a message: the subject's stand-in and the labels of its lines. Keep the labels short.
export-no-subject = (No subject)
export-header-from = From
export-header-to = To
export-header-cc = Cc
export-header-date = Date
# A message shown briefly at the bottom of the window. { $error } is why, one of the reasons below.
export-print-failed = Couldn't print the message: { $error }.
# Why printing failed. Each is a fragment that follows "Couldn't print the message: ", in lower case.
export-print-store-closed = the mail store isn't open
export-print-gone = it is no longer here
export-print-no-filter = its formatted view isn't available
export-print-no-view = every message view is in use
export-print-no-sandbox = WebKit can't keep it in a sandbox of its own in this Flatpak
export-print-layout = it couldn't be laid out
export-print-header = its header couldn't be added
export-print-refused = the printer refused it
# Printed in place of a message whose text isn't downloaded.
export-print-not-downloaded = The rest of this message hasn't been downloaded yet.
# The Show Original dialog: its title, the name of its text for screen readers, and what it says while it waits.
export-original-title = Original Message
export-original-text-label = Original message
export-original-reading = Reading the message…
export-original-downloading = Downloading the original message from the server…
# { $reason } is a fragment in lower case, e.g. "the mail server can't be reached".
export-original-failed = The original couldn't be shown: { $reason }.
export-original-retry = Retry
# The dialog's button that saves the message as a file: its words and its tooltip. The second button sits beside the notice that the source is cut.
export-original-save = Save as .eml…
export-original-save-tooltip = Save the message as the server has it
export-original-save-rest = Save as .eml…
# { $shown } is how much of the message is shown and { $total } how big it is, both sizes such as "1.2 MB".
export-original-cut = Showing the first { $shown } of { $total }. Save as .eml to read all of it.
# The title of the dialog that asks where to save the message.
export-save-title = Save Message
# Messages shown briefly at the bottom of the window.
export-save-downloading = Downloading the message from the server…
# { $name } is the file's name.
export-save-done = Saved { $name }
# { $reason } is a fragment in lower case, e.g. "the mail server can't be reached".
export-save-failed-reason = Couldn't save the message: { $reason }.
# { $error } is why, in the system's words.
export-save-failed = Couldn't save the message: { $error }

## Open With: handing a message to another program

# An Open With entry's title in the More menu, the command palette and toasts. { $name } is
# the entry's name from config.toml.
open-with-title = Open With { $name }
open-with-downloading = Downloading the message from the server…
# { $title } is the name of the Open With entry the user set up and { $reason } is why, one of the reasons below.
open-with-not-started = { $title } didn't start: { $reason }.
# { $error } is why, in the system's words.
open-with-write-failed = the message couldn't be written to a file ({ $error })
# { $program } is the program's name or path.
open-with-not-found = Sealwax can't find the program “{ $program }”; give its full path if it isn't in PATH
open-with-denied = “{ $program }” can't be run; check that it is a program and executable
open-with-start-failed = “{ $program }” couldn't be started ({ $error })

## Unsubscribe

# Why Unsubscribe is greyed out: the tooltip of the right-click menu's Unsubscribe item.
unsubscribe-why-select = Select a message
unsubscribe-why-conversation-no-link = This conversation has no unsubscribe link
unsubscribe-why-conversation-not-loaded = The conversation's mail hasn't loaded
unsubscribe-why-sender-no-link = This sender's mail has no unsubscribe link
unsubscribe-why-sender-not-loaded = The sender's mail hasn't loaded
unsubscribe-why-selected-no-link = The selected messages have no unsubscribe link
unsubscribe-why-selected-not-loaded = Some selected messages haven't loaded

# The dialog's heading. { $name } is the sender's name; { $count } is how many senders.
unsubscribe-heading-one = Unsubscribe from { $name }?
unsubscribe-heading-many = { $count ->
    [one] Unsubscribe from { $count } sender?
   *[other] Unsubscribe from { $count } senders?
}
# The dialog's text, when it also offers to do something with the sender's mail and when it doesn't.
unsubscribe-body-offer = Sealwax contacts the sender only when you choose Unsubscribe.
unsubscribe-body = Sealwax contacts each sender only when you choose Unsubscribe. Mail you already have stays where it is.
# The dialog's button that unsubscribes.
unsubscribe-confirm = Unsubscribe
# How Unsubscribe works for one sender. { $host } is the sender's website, or the words "the sender"; { $address } is the mailing list's email address and { $sender } the user's own.
unsubscribe-how-one-click = One click: Sealwax tells { $host }
unsubscribe-how-mail = By email to { $address }, from { $sender }
unsubscribe-how-web = On { $host }'s page, in your browser
unsubscribe-how-none = No way to unsubscribe that Sealwax can use
# Words that stand in for { $host } above when it isn't known.
unsubscribe-host-fallback = the sender
# The message such an email holds, below the line with its address: { $subject } is its subject and { $text } its text, both the mailing list's own words.
unsubscribe-mail-subject = Subject: { $subject }
unsubscribe-mail-text = Text: { $text }
# For a sender already unsubscribed from. { $day } is the date, e.g. "3 December 2026"; { $how } is the line from above.
unsubscribe-row-done = Unsubscribed on { $day }. { $how }
# The button that opens the sender's page in the browser.
unsubscribe-open-page = Open Page
# The choice of what to do with the sender's mail here: its title, and its three answers. { $count } is how many messages.
unsubscribe-then-title = { $count ->
    [one] Their message here
   *[other] Their { $count } messages here
}
unsubscribe-then-keep = Keep
unsubscribe-then-archive = Archive
unsubscribe-then-delete = Delete
# Messages shown briefly at the bottom of the window when it is done. { $count } is how many senders; { $done } how many went through and { $failed } how many didn't.
unsubscribe-toast-one = Unsubscribed
unsubscribe-toast-many = { $count ->
    [one] Unsubscribed from { $count } sender
   *[other] Unsubscribed from { $count } senders
}
unsubscribe-toast-failed = Not unsubscribed: it didn't go through. Try again later.
unsubscribe-toast-some = Unsubscribed from { $done }; { $failed } didn't go through. Try those again later.

## The composer card: header, fields, toolbar and footer (app/src/composer/card.rs)

# The header's title of a message written from scratch; also the card's name for screen readers.
composer-new-message = New message
# The header's title of a reply, a reply to everyone, a forward, and a draft being edited.
composer-title-reply = Reply
composer-title-reply-all = Reply all
composer-title-forward = Forward
composer-title-draft = Draft
# The caption before the sending address in the header; the address follows it.
composer-from = From
# Screen-reader name of the list of addresses the message can be sent from.
composer-senders = Senders
# Tooltip and screen-reader name of the button that chooses the sending address.
composer-send-from = Send from
# Tooltips and screen-reader names of the icon buttons at the right end of the header.
composer-minimize = Minimize
composer-restore = Restore
composer-expand = Expand
composer-shrink = Shrink
composer-save-and-close = Save and close
# The labels of the recipient fields, each one word, shown left of the field.
composer-field-to = To
composer-field-cc = Cc
composer-field-bcc = Bcc
# Screen-reader names of the recipient fields' text entries.
composer-field-to-recipients = To recipients
composer-field-cc-recipients = Cc recipients
composer-field-bcc-recipients = Bcc recipients
# The subject field's label and its screen-reader name.
composer-subject = Subject
# The paragraph styles in the toolbar's menu; the current one is the menu button's label.
composer-style-paragraph = Paragraph
composer-style-heading-1 = Heading 1
composer-style-heading-2 = Heading 2
composer-style-heading-3 = Heading 3
composer-style-preformatted = Preformatted
# Tooltip and screen-reader name of the toolbar's paragraph style menu.
composer-paragraph-style = Paragraph style
# The toolbar's Undo button for typing, a few letters, followed by its key.
composer-undo = Undo
# The footer's Send button, followed by its key.
composer-send = Send
# Shown in the card's body while the message to answer is being fetched.
composer-getting-message = Getting the message…
# Shown in place of the editor when it can't be opened safely.
composer-unsafe-filter = The composer can't open safely: its content filter didn't compile.
composer-unsafe-sandbox = The composer can't open safely: in this Flatpak WebKit can't keep it in a sandbox of its own.
# The footer, right of the Send button: when the draft was last saved. { $time } is the time of day, such as 14:32.
composer-draft-saved = Draft saved { $time }
composer-draft-not-saved = Draft not saved
# The dialog when a draft can't be saved as its card, the window or Sealwax is closed. Nothing has closed yet.
composer-unsaved-heading = Draft wasn't saved
composer-unsaved-body = Sealwax couldn't save what you wrote. It is only here, so this stays open.
composer-unsaved-stay = Keep Editing
composer-unsaved-retry = Try Again
composer-unsaved-close = Close Anyway
composer-unsaved-quit = Quit Anyway
# The dialog when saving takes long as the window or Sealwax is closed; it goes by itself once everything is saved.
composer-saving-heading = Still saving
composer-saving-body = A draft is still being saved, or a file is still being added to it.
composer-saving-stay = Keep Open
# A warning in the footer. { $size } is the message's size and { $limit } the most the server takes, such as 26.2 MB.
composer-too-large-warning = Too large to send: { $size } with attachments; this account's server takes at most { $limit }
# Forwarding a message some of whose files the server didn't give. { $names } are the files' names, one on each line; { $count } is how many.
composer-lacking-heading = Some files couldn't be included
composer-lacking-body =
    { $names }

    { $count ->
        [one] Forward without this file? To include it, forward the message again when Sealwax is online.
       *[other] Forward without these files? To include them, forward the message again when Sealwax is online.
    }
composer-lacking-cancel = Cancel
composer-lacking-forward = Forward Without Files
# In the composer's footer, on a draft that came from a restored backup.
composer-restored-warning = This was waiting to be sent when the backup was made. The other computer may have sent it since.

## Toasts and errors in the composer

# { $name } is a file name.
composer-attach-failed = Couldn't attach { $name }
composer-attachments-store-closed = Attachments can't be added until the mail store is open
composer-images-store-closed = Images can't be added until the mail store is open
composer-key-store-closed = Your key can't be attached until the mail store is open
composer-image-failed = Couldn't add the image
composer-editor-stopped = The editor stopped; the draft as last saved is kept
composer-not-sent-stopped = Not sent: the editor stopped, so the last words may be missing. Close this and open it from Drafts again.
composer-not-sent-not-ready = Not sent: the editor isn't ready. Try again in a moment.
# { $why } says why, in a few words, such as "its images couldn't be stored".
composer-signature-failed-plain = The HTML signature can't be used: { $why }; the plain one is used
composer-signature-failed-none = The HTML signature can't be used: { $why }; the message has none
composer-fix-address = Fix or remove the address marked in red first
composer-add-recipient = Add a recipient first
composer-wait-attachments = Wait until the attachments are added
composer-from-unsendable = Not sent: Sealwax can't send from this From address yet (before the @ it may hold only English letters, digits and symbols such as . _ + -)
# { $size } is the message's size and { $limit } the most the server takes, such as 26.2 MB.
composer-not-sent-too-large = Not sent: { $size } is more than this account's server takes ({ $limit })
composer-discard-failed = The draft couldn't be discarded

## Dialogs of the composer

# The title of the file chooser for attachments.
composer-attach-files = Attach Files
# { $address } is an email address.
composer-pick-key-heading = Which key for { $address }?
composer-pick-key-body = Your GnuPG keyring has more than one key for this address, and hasn't verified any of them. Check the fingerprint with the recipient before you choose.
composer-pick-key-use = Use This Key
composer-discard-heading = Discard this draft?
composer-discard-body = The message and its attachments are deleted.
composer-discard-confirm = Discard
# The dialog for a link's address. The title is Edit Link when the text already holds one.
composer-link-insert = Insert Link
composer-link-edit = Edit Link
composer-link-body = A web address (http or https) or an email address (mailto:).
# Screen-reader name of the dialog's address entry.
composer-link-address = Link address
composer-link-remove = Remove Link
composer-link-apply = Apply

## Recipient chips and suggestions (app/src/composer/recipients.rs)

# { $name } is a recipient's name or address. A tooltip and a screen-reader name of the chip's remove button.
composer-chip-remove = Remove { $name }
# The tooltip of a chip that isn't an address. { $address } is what was typed.
composer-chip-invalid = { $address }: not a valid address
# A suggestion's second line. { $address } is an email address, { $count } the number of messages with it.
composer-suggestion-detail = { $address } · { $count ->
        [one] { $count } message
       *[other] { $count } messages
    }

## Attachments (app/src/composer/attachments.rs)

# Shown where an attachment's size goes while the file is still being read.
composer-attachment-adding = Adding…
composer-attachment-remove = Remove attachment
# { $name } is a file name; a screen-reader name of the attachment's remove button.
composer-attachment-remove-named = Remove { $name }

## The message body (app/src/composer/editor.rs)

# Screen-reader name of the editor.
composer-body = Message body

## Errors from the composer's mail store (app/src/composer/store_backend.rs), shown in the card

composer-error-quitting = Sealwax is quitting
composer-error-store-closed = The mail store isn't open.
composer-error-no-account = There's no account to send from. Add one first.
composer-error-message-unreadable = The message couldn't be read.
composer-error-message-gone = The message is gone.
composer-error-folder-gone = The message's folder is gone.
composer-error-draft-unsaved = The draft couldn't be saved.
composer-error-download-failed = The message couldn't be downloaded. Try again when Sealwax is online.
composer-error-files-unsaved = The message's files couldn't be saved on this computer. Check that the disk isn't full, then try again.
composer-error-no-forward = No message to forward.
composer-error-draft-unreadable = The draft couldn't be read.
composer-error-draft-gone = This draft is gone: it was sent or discarded.
composer-error-draft-sending = This message is being sent; Undo in the main window takes it back.
composer-error-attach-message = The message couldn't be attached.
composer-error-not-a-draft = This message isn't a draft Sealwax can open.
composer-error-send-unsaved = The draft couldn't be saved, so it wasn't sent.
composer-error-send-not-allowed = This draft can't be sent: it is being sent, or gone.
composer-error-queue-failed = The message couldn't be queued.
composer-error-no-server = Not sent: this account has no mail server to send from.
composer-error-already-sending = This message is already being sent.
# Why an HTML signature can't be used, in a few words after "The HTML signature can't be used: ".
composer-signature-store-closed = the mail store isn't open yet
composer-signature-images-failed = its images couldn't be stored
composer-signature-store-failed = it couldn't be stored
composer-signature-file-failed = the file couldn't be read
composer-signature-needs-store = HTML signatures need the mail store

# Why a draft couldn't be saved when a reply typed in the reader is sent, a clause after "The reply wasn't sent. ".
composer-save-store-closed = the mail store isn't open
composer-save-store-failed = the store failed
composer-save-being-sent = the draft is being sent
composer-save-gone = the draft is gone

## Sending a quick reply (app/src/compose_actions.rs)

# The toast when a reply typed in the reader wasn't sent. { $why } says why, in a sentence.
compose-quick-not-sent = The reply wasn't sent. { $why }
compose-quick-choose-key = A recipient has several keys: open the reply in the composer to pick one.
# { $problem } is a sentence about the keys, without its full stop.
compose-quick-pgp-problem = { $problem }.

## Sending, Undo and sends of uncertain outcome (app/src/outbox.rs)

outbox-queued = Message queued
outbox-sent = Message sent
outbox-undone = Sending undone
outbox-undone-quick = Sending undone: the reply is back under its conversation
# The button on the toasts: it takes the sent message back, or opens the message that wasn't sent.
outbox-undo = Undo
outbox-open = Open
outbox-too-late-sent = Too late to undo: the message was sent
outbox-too-late-uncertain = Too late to undo: the message may have been sent
outbox-too-late-sending = Too late to undo: the message is being sent
outbox-not-queued = The message wasn't waiting to be sent
outbox-undo-failed = Sending couldn't be undone
outbox-record-failed = Sealwax couldn't record your answer
outbox-already-dealt = That message was already dealt with
outbox-sending-again = Sending it again
outbox-filed-as-sent = Filed as sent
# The toast when a send failed. { $why } is a clause that follows the colon, such as "the server refused it".
outbox-failed = Your message wasn't sent: { $why }. It's back in your drafts.
outbox-failed-plain = Your message wasn't sent. It's back in your drafts.
# The reasons a send failed, each a clause that goes after "Your message wasn't sent: ".
outbox-why-refused-recipients = the server refused { $count ->
        [one] { $count } recipient
       *[other] { $count } recipients
    }
# { $limit } is a size, such as 26.2 MB.
outbox-why-too-large-limit = it is larger than the server takes ({ $limit })
outbox-why-too-large = it is larger than the server takes
outbox-why-refused = the server refused it
outbox-why-sign-in = the account needs you to sign in again
outbox-why-offline = the mail server can't be reached
outbox-why-interrupted = Sealwax stopped while preparing it
outbox-why-no-gnupg = GnuPG isn't available to sign or encrypt it
outbox-why-own-key-missing = you have no key for the address it's sent from
outbox-why-own-key-unusable = your key for the address it's sent from can't sign or encrypt
# pgp_key and accounts.toml are a setting and a file name: keep them as they are.
outbox-why-own-key-several = you have several keys for the address it's sent from; name one as pgp_key in accounts.toml
outbox-why-missing-keys = { $count ->
        [one] { $count } recipient has no key to encrypt to
       *[other] { $count } recipients have no key to encrypt to
    }
outbox-why-choose-key = a recipient's key needs to be picked
outbox-why-protect-failed = it couldn't be signed or encrypted; the passphrase may have been cancelled

## The question about a send that may have gone out (banner and dialog)

outbox-decide-heading = Was the message sent?
outbox-decide-later = Later
# The dialog's answers, as buttons.
outbox-answer-back-to-drafts = Back to Drafts
outbox-answer-was-sent = It Was Sent
outbox-answer-send-again = Send Again
# { $what } names the message, such as “Quarterly report” from Work (today at 14:32).
outbox-cause-stopped = Sealwax stopped while it was sending { $what }, so the server may have it.
outbox-cause-no-reply = The server didn't answer when Sealwax sent { $what }, so it may have it.
outbox-cause-unreadable-reply = Sealwax couldn't read the server's answer to { $what }, so it can't tell whether the server took it.
outbox-cause-unknown = Sealwax couldn't confirm that { $what } was sent.
# The send came from a backup that was restored on this computer.
outbox-cause-restored = { $what } was waiting to be sent when the backup was made, so the other computer may have sent it since.
# { $cause } is one of the sentences above. The banner's text.
outbox-banner = { $cause } Look in your Sent folder, or ask a recipient, before you send it again.
# { $cause } is one of the sentences above. The dialog's text; it names the three answer buttons.
outbox-decide-body =
    { $cause } Look in your Sent folder, or ask a recipient.

    Send Again sends the same message, which its recipients may then get twice. It Was Sent files it as sent. Back to Drafts opens it, to change or send it later.
# What names a message in those sentences. { $subject } is the subject, { $account } the account's name and { $when } the time, such as "today at 14:32".
outbox-subject-quoted = “{ $subject }”
outbox-subject-none = a message with no subject
outbox-described-account-when = { $subject } from { $account } ({ $when })
outbox-described-account = { $subject } from { $account }
outbox-described-when = { $subject } ({ $when })
# { $clock } is a time of day, such as 14:32; { $day } a date, such as 4 Oct or 04.10.2025.
outbox-when-today = today at { $clock }
outbox-when-yesterday = yesterday at { $clock }
outbox-when-day = on { $day } at { $clock }

## A sent message whose copy isn't in the Sent folder (banner and dialog)

# { $what } names the message, such as “Quarterly report” from Work (today at 14:32).
outbox-copy-no-folder = { $what } was sent, but the account has no Sent folder to keep a copy in.
outbox-copy-quota = { $what } was sent, but the mailbox is too full for a copy of it.
outbox-copy-refused = { $what } was sent, but the server won't take a copy of it.
outbox-copy-unreadable = { $what } was sent, but the copy kept on this computer can't be read.
# The reason isn't known: it failed before Sealwax was last started.
outbox-copy-delayed = { $what } was sent, but its copy hasn't been saved to the Sent folder yet.
# { $cause } is one of the sentences above. The banner's text.
outbox-copy-banner = { $cause } Sealwax keeps trying.
outbox-copy-heading = What about this sent message?
# { $cause } is one of the sentences above. The dialog's text; it names the three answer buttons.
outbox-copy-body =
    { $cause } Its recipients aren't affected. Sealwax keeps the message and tries again every half hour.

    Try Saving Again does it now. It only saves the copy and won't send the message again. Save to a File… keeps a copy where you choose. Don't Keep It deletes the message from this computer, and there may be no other copy.
# The dialog's answers, as buttons.
outbox-copy-try-again = Try Saving Again
outbox-copy-save = Save to a File…
outbox-copy-discard = Don't Keep It
# When several sent messages wait: above the dialog's text, and the button that shows the next of them.
outbox-copy-position = Message { $at } of { $count }
outbox-copy-next = Next Message

## Rules: a rule in one line, and the toasts and banner words of Apply Rules, Always Junk and Never Junk (app/src/rules/text.rs)

# A condition of a rule in the one-line summary. { $field } is a header's name (From, To,
# Subject, or a header the user typed), { $operator } is "contains", "is" and so on, { $value }
# is what the user typed: "From contains kari@example.test".
rules-condition-field = { $field } { $operator } { $value }
# { $size } is a size such as "5 MB": "Size over 5 MB".
rules-condition-size-over = Size over { $size }
rules-condition-size-under = Size under { $size }
# A size in a rule's summary: { $amount } is a whole number.
rules-size-bytes = { $amount } bytes
rules-size-kb = { $amount } KB
rules-size-mb = { $amount } MB
# A folder a rule names that the account doesn't have. { $name } is the folder's name.
rules-folder-missing = { $name } (missing)

# What a rule's field is called in the summary and in the editor's Field menu.
rules-field-from = From
rules-field-to = To
rules-field-cc = Cc
rules-field-to-or-cc = To or Cc
rules-field-subject = Subject
rules-field-list-id = List-Id
rules-field-reply-to = Reply-To
# The Field menu's entry for a header the user names.
rules-field-header = A header…
# The Field menu's entry for the message's size.
rules-field-size = Size

# How a condition compares the field with its value, in the summary and the Operator menu.
rules-operator-contains = contains
rules-operator-not-contains = doesn't contain
rules-operator-is = is
rules-operator-is-not = isn't
rules-operator-begins-with = begins with
rules-operator-ends-with = ends with
rules-operator-matches = matches

# An action in the one-line summary. { $folder } is a folder's name.
rules-action-move-to = Move to { $folder }
rules-action-copy-to = Copy to { $folder }
rules-action-mark-read = Mark as read
rules-action-star = Star
rules-action-junk = Move to Junk
rules-action-not-junk = Not junk
rules-action-delete = Delete
rules-action-stop = Stop

# Two conditions or actions in the summary, joined: { $left } and { $right } are each a
# condition or an action (or the result of an earlier join, for three or more).
rules-join-and = { $left } and { $right }
rules-join-or = { $left } or { $right }
rules-join-actions = { $left }, { $right }
# The summary of a rule: { $conditions } and { $actions } are as above; the arrow reads
# "then".
rules-summary = { $conditions } → { $actions }
# A rule with no conditions in the summary: "Every message → Star".
rules-summary-every-message = Every message
# A rule with no actions in the summary: "From contains kari → nothing".
rules-summary-nothing = nothing
# What a rule without a name is called.
rules-unnamed = Unnamed rule

# Where a Sieve script is wrong: { $line } and { $column } are numbers; { $message } is the
# parser's own English text.
rules-script-error = Line { $line }, column { $column }: { $message }
rules-problem-file = The rules file can't be read: it must be UTF-8 text of at most 1 MiB
rules-problem-store = The mail store couldn't be read
# The banner's title when an account's rules can't run. { $account } is the account's name.
rules-failed-title = Rules in { $account } can't run
# The banner's text. { $problem } is one of the sentences above, without a full stop.
rules-failed-body = { $problem }. No rule runs until the rules file is fixed.

# A toast while Apply Rules runs. { $folder } is a folder's name.
rules-applying = Applying the rules to { $folder }…
rules-applied-none = No rule matched in { $folder }
# { $count } is the number of messages the rules changed.
rules-applied-changed = { $count ->
    [one] Rules changed 1 message in { $folder }
   *[other] Rules changed { $count } messages in { $folder }
}
# { $problem } is a sentence from the list above.
rules-applied-failed = The rules didn't run. { $problem }

# What a just-saved rule does to the mail already in the Inbox. { $name } is the rule's name.
rules-rule-applying = Applying “{ $name }” to { $folder }…
rules-rule-applied-none = No message in { $folder } matches “{ $name }”
# { $count } is the number of messages moved; { $to } is the folder they went to.
rules-rule-applied-moved = { $count ->
    [one] Moved 1 message from { $folder } to { $to }
   *[other] Moved { $count } messages from { $folder } to { $to }
}
rules-rule-applied-changed = { $count ->
    [one] “{ $name }” changed 1 message in { $folder }
   *[other] “{ $name }” changed { $count } messages in { $folder }
}
rules-rule-applied-failed = “{ $name }” didn't run. { $problem }
# The folder's name in "Moved 3 messages from Inbox to Junk".
rules-moved-to-junk = Junk
rules-moved-to-trash = Trash

# Toasts after Always Junk and Never Junk. { $address } is the sender's address.
rules-listed-always = Mail from { $address } goes to Junk from now on
rules-listed-always-already = Mail from { $address } already goes to Junk
rules-listed-never = Mail from { $address } stays out of Junk from now on
rules-listed-never-already = Mail from { $address } already stays out of Junk
# The commands' titles in a menu and the palette. { $address } is the sender's address.
rules-always-junk-from = Always Junk Messages from { $address }
rules-always-junk-from-sender = Always Junk Messages from Sender
rules-never-junk-from = Never Junk Messages from { $address }
rules-never-junk-from-sender = Never Junk Messages from Sender
# The Rules dialog's title. { $account } is the account's name.
rules-dialog-title = Rules for { $account }

## The Rules dialog (app/src/rules/dialog.rs)

# Group headings in the dialog.
rules-dialog-rules = Rules
rules-dialog-always-junk = Always junk
rules-dialog-always-junk-description = Mail from these senders goes to Junk.
rules-dialog-never-junk = Never junk
rules-dialog-never-junk-description = Mail from these senders that arrives in Junk goes back to the Inbox.
# Screen-reader names of the dialog's lists.
rules-dialog-rules-file = Rules file
rules-dialog-rules-list = Rules
rules-dialog-always-junk-list = Always junk
rules-dialog-never-junk-list = Never junk
rules-dialog-apply-list = Apply rules
# A button that adds a rule, and the title of the editor page for one.
rules-dialog-new-rule = New Rule
rules-dialog-edit-rule = Edit Rule
# The notice above the rules when the file can't be read.
rules-dialog-unreadable-title = The rules file can't be read
# { $why } is a sentence without a full stop, such as the script error.
rules-dialog-unreadable-description = { $why }. Fix it in the file, or remove the file to start again.
rules-dialog-hand-edited-title = Edited by hand
rules-dialog-hand-edited-description = Parts of the rules file are Sieve written by hand. They run as written, in their place among the rules; change them in the file.
# A button: opens the rules file in the user's text editor.
rules-dialog-open-file = Open File
# A row that opens the page for running the rules on a folder: its title and its explanation.
rules-dialog-apply-title = Apply to Folder…
rules-dialog-apply-subtitle = Run these rules now on the messages a folder holds
rules-dialog-empty-title = No rules yet
rules-dialog-empty-subtitle = New Rule adds one; Create Rule from Message in a message's menu fills one in from it.
rules-dialog-hand-written-title = Written by hand
# { $count } is the number of lines of hand-written Sieve in the file.
rules-dialog-hand-written-lines = { $count ->
    [one] 1 line of Sieve this dialog doesn't show
   *[other] { $count } lines of Sieve this dialog doesn't show
}
# A rule's switch: its tooltip.
rules-dialog-on-or-off = On or off
# Tooltips and screen-reader names of a rule's icon buttons.
rules-dialog-move-up = Move Up
rules-dialog-move-down = Move Down
rules-dialog-edit = Edit
rules-dialog-delete = Delete
# A sender row for a whole domain: its explanation under the domain.
rules-dialog-whole-domain = Every address at this domain
# A sender row's remove button: its tooltip, and its name for screen readers with the sender.
rules-dialog-remove = Remove
rules-dialog-remove-sender = Remove { $sender }
# The entry under the sender lists: its label.
rules-dialog-add-sender = Add an address or a domain
# A toast. { $typed } is what the user typed.
rules-dialog-not-added = { $typed } isn't an address or a domain, or is listed
# A toast after a rule is deleted, with its Undo button. { $name } is the rule's name.
rules-dialog-deleted = Deleted “{ $name }”
rules-dialog-undo = Undo
# The folder page's list name for screen readers, its title and its explanation.
rules-dialog-folders = Folders
rules-dialog-apply-page-title = Apply Rules to a Folder
rules-dialog-apply-caption = The rules run on every message the folder holds, as if it had just arrived there.
rules-dialog-changed-outside = The rules file changed outside Sealwax; it shows as it is now
rules-dialog-save-failed = The rules couldn't be saved
# The tooltip of the back button on the dialog's pages.
rules-dialog-back = Back

## The rule editor (app/src/rules/editor.rs, draft.rs)

# The name entry's label and its caption; the entry's placeholder is "Unnamed rule".
rules-editor-name = Name
# Headings of the two lists, and their names for screen readers.
rules-editor-conditions = Conditions
rules-editor-actions = Actions
# The sentence "If [all] of the following:" is three pieces around a menu; the first
# and the second are the menu's two items.
rules-editor-if = If
rules-editor-all = all
rules-editor-any = any
rules-editor-of-the-following = of the following:
# The menu's name for screen readers.
rules-editor-all-or-any = All or any
rules-editor-every = No conditions: the rule acts on every message.
rules-editor-save = Save
rules-editor-add-condition = Add Condition
rules-editor-add-action = Add Action
# Names of the controls in a condition row, for screen readers; the header's name and the value
# are also the entries' placeholders.
rules-editor-field = Field
rules-editor-header-name = Header name
rules-editor-operator = Operator
rules-editor-value = Value
rules-editor-over-or-under = Over or under
rules-editor-is-over = is over
rules-editor-is-under = is under
rules-editor-size = Size
rules-editor-unit = Unit
rules-editor-remove-condition = Remove Condition
# The size's units in the Unit menu.
rules-unit-bytes = bytes
rules-unit-kb = KB
rules-unit-mb = MB
# Names of the controls in an action row, for screen readers.
rules-editor-action = Action
rules-editor-folder = Folder
rules-editor-remove-action = Remove Action
# The folder menu's first item, until a folder is chosen.
rules-editor-no-folder = Choose a folder
# What an action does, in the Action menu.
rules-choice-move-to = Move to folder
rules-choice-copy-to = Copy to folder
rules-choice-mark-read = Mark as read
rules-choice-star = Star
rules-choice-junk = Move to Junk
rules-choice-not-junk = Not junk
rules-choice-delete = Delete
rules-choice-stop = Stop processing more rules
# Why Save can't be pressed yet: under the rows and as Save's tooltip.
rules-problem-no-action = Add an action
rules-problem-no-folder = Choose a folder for each move and copy
rules-problem-no-header-name = Type the header's name
rules-problem-bad-header-name = A header's name can't hold spaces, colons or accents
rules-problem-no-value = Type a value for each condition
rules-problem-bad-size = Type the size as a whole number

## Rules in the window (app/src/rules/mod.rs)

# Why a rules command is unavailable: its tooltip, or a toast.
rules-why-closing = Sealwax is closing
rules-why-choose-folder = Choose one folder
rules-why-folder-gone = The folder is gone
rules-why-no-messages = This folder holds no messages
rules-why-only-set-up = Only accounts set up in Sealwax have rules
rules-why-no-list = There is no message list
rules-why-select = Select a message
rules-why-not-loaded = Some selected messages haven't loaded
rules-why-no-sender = The message has no sender's address
rules-why-many-senders = The messages are from more than one sender
rules-why-many-accounts = The messages are in more than one account
rules-why-no-account = No account has rules
rules-why-no-junk = The account has no Junk folder
rules-why-no-inbox = The account has no Inbox
rules-why-not-rules = Not a rules command
# Toasts when Always Junk or Never Junk couldn't change the rules file. { $address } is the
# sender's address.
rules-not-listed-unreadable = { $address } wasn't listed: the rules file can't be read
rules-not-listed-changed = { $address } wasn't listed: the rules file changed meanwhile
rules-not-listed-unsaved = { $address } wasn't listed: the rules file couldn't be saved
# A toast's button: opens the rules file.
rules-open-file = Open File
# A toast's button, and the toasts after Undo.
rules-undo = Undo
rules-undone = Undone
rules-undo-failed = The rules file couldn't be changed back
rules-no-engine = Not connected to the mail engine
# A toast. { $why } is the system's own reason.
rules-open-failed = Couldn't open the rules file: { $why }
# A toast after a folder was renamed. { $folder } is the folder's new name.
rules-rename-not-followed = Rules that file into “{ $folder }” still name it: the rules file can't be changed

## Keyboard shortcut file problems (ui-model/src/keymap.rs): shown when keys.toml has mistakes

# What can't take a key. Used in "never reaches Sealwax: { $by } takes it".
keymap-grabber-input-method = fcitx5's input method switch
keymap-grabber-unicode-entry = fcitx5's Unicode entry
keymap-grabber-preedit = fcitx5's embedded preedit switch
keymap-grabber-system = the system
keymap-grabber-window-switching = window switching
keymap-grabber-screenshot = Omarchy's screenshot
keymap-grabber-screen-recording = Omarchy's screen recording
keymap-grabber-virtual-terminals = virtual terminal switching
# The keyboard layouts the checks know.
keymap-layout-us = US
keymap-layout-norwegian = Norwegian
# One layout, or two: "on the US layout", "on the US and Norwegian layouts".
keymap-layouts-one = { $name } layout
keymap-layouts-two = { $first } and { $second } layouts

# What is wrong with one key. { $key } is the key as the user wrote it in keys.toml, in
# quotes; { $layout } is a layout's name.
keymap-fault-super = “{ $key }” uses Super, which belongs to Hyprland
keymap-fault-altgr = “{ $key }” needs AltGr on the { $layout } layout; pick a key both the US and the Norwegian layout type without it
keymap-fault-missing = “{ $key }” is not on the { $layout } layout
keymap-fault-shifted-symbol = “{ $key }” adds Shift to a digit or a symbol, which types another symbol; write the symbol itself, like question for ?
keymap-fault-one-key-in-composer = “{ $key }” has no Ctrl or Alt; the composer keeps its letters, so its keys need Ctrl or Alt (F-keys are the exception)
keymap-fault-grabbed = “{ $key }” never reaches Sealwax: { $by } takes it
keymap-fault-focus-key = “{ $key }” moves the keyboard focus or opens a menu
keymap-fault-text-key = “{ $key }” is a text field's or the composer's own key, and a key with Ctrl of a command that works anywhere would take it from them

# A mistake in keys.toml. { $name } is an action's name in keys.toml; { $written } is a key as
# written.
# { $hint } is empty, or a suggestion that starts with "; ".
keymap-unknown-action = unknown action { $name }{ $hint }
keymap-hint-without-group = ; write it without its group, as { $name }
keymap-not-a-list = { $name } takes a list of keys in brackets, like { $name } = ["<Control>k"]
# { $found } is what was there instead, with its article: "an integer".
keymap-not-a-string = a key is a string in quotes, like "e" or "<Control>e", not { $found }
keymap-not-a-key = “{ $written }” is not a key; keys look like e, <Shift>i, <Control>r, F5 or g i
keymap-too-many-keys = “{ $written }” has more than two keys; a sequence is two, like g i
keymap-listed-twice = “{ $written }” is listed twice for { $name }
# { $owner } is a command's title; { $line } is a line number.
keymap-taken-line = “{ $written }” is also given to { $owner } on line { $line }
keymap-taken-list-key = “{ $written }” is the message list's own key for { $title }; pick another key
keymap-taken = “{ $written }” is already { $owner }'s key ({ $name }); unbind it first with { $name } = []
keymap-prefix-starts-with = “{ $written }” starts with { $first }, which is { $owner }'s key ({ $name }); a key can't also start a sequence
keymap-prefix-sequence = “{ $written }” starts { $owner }'s sequence { $sequence } ({ $name }); pick another key
keymap-only-f-keys = { $name } would only have F-keys, which many keyboards send as media keys unless Fn is held; add a key without one
# { $layouts } is "US layout" or "US and Norwegian layouts".
keymap-no-unshifted = every key of { $name } needs Shift for its symbol on the { $layouts }; add one that doesn't, such as a letter or a key with Ctrl

# The same mistakes when keys.toml can't say where they are. { $action } is an action's name;
# { $problem } is a sentence from the list above.
keymap-problem-key = { $action }: { $problem }
keymap-problem-taken = { $action }: “{ $key }” is also { $other }
keymap-problem-taken-list = { $action }: “{ $key }” is also the list's own key for { $other }
keymap-problem-prefix = { $action }: “{ $key }” and { $other }'s “{ $other_key }” start the same way
keymap-problem-only-f-keys = { $action } has only F-keys
keymap-problem-no-unshifted = { $action } has no key without Shift on the { $layouts }

## Search suggestions (ui-model/src/search_hints.rs): what each operator and value finds

search-hint-operator-from = Sender's name or address
search-hint-operator-to = Recipient's name or address
search-hint-operator-subject = Words in the subject
search-hint-operator-sender = Mail from exactly this address
search-hint-operator-domain = Mail from a domain and its subdomains
search-hint-operator-has = Messages with attachments
search-hint-operator-is = Unread, read, starred or subscription messages
search-hint-operator-before = Sent before a day
search-hint-operator-after = Sent on or after a day
# What the values of has: and is: find.
search-hint-value-attachment = Messages with attachments
search-hint-value-unread = Unread messages
search-hint-value-read = Read messages
search-hint-value-starred = Starred messages
search-hint-value-subscription = Newsletters and other mail you can unsubscribe from
# The days suggested after after: (today, a week, a month, a year back) and what each finds.
search-hint-after-today = Today
search-hint-after-week = The last 7 days
search-hint-after-month = The last month
search-hint-after-year = The last year
# The same after before:.
search-hint-before-today = Before today
search-hint-before-week = Older than a week
search-hint-before-month = Older than a month
search-hint-before-year = Older than a year
# How a day is typed. { $example } is a search such as "before:2026-10-01", never translated.
search-hint-day-format = A day, such as { $example }

## The signature dialog (Signature… on an account)

# { $account } is the account's name. The dialog's title.
signature-dialog-title = Signature for { $account }
signature-preview-title = Preview
# Under the Preview heading. “-- ” is the line that separates a signature from the message.
signature-preview-description = As it is sent, in light and in dark mail, under the “-- ” line
# The name screen readers read for the preview of the signature.
signature-preview-label = Signature preview
# A row choosing which of the account's addresses the signature is for.
signature-from = From
# The labels of the signature's entry fields.
signature-field-name = Name
signature-field-title = Title
signature-field-company = Company
signature-field-address = Address
signature-field-phone = Phone
signature-field-email = Email
signature-field-website = Website
signature-group-you = You
signature-group-picture = Picture
signature-group-contact = Contact
signature-group-social = Social
signature-group-social-hint = Web addresses; each shows as its icon, a link to it
signature-picture-title = Photo or logo
signature-picture-hint = A photo or a logo: PNG, JPEG or GIF, up to 1 MB
# A button that opens a file chooser.
signature-picture-choose = Choose…
signature-picture-remove = Remove
signature-picture-too-large = That image is larger than 1 MB; choose a smaller one
signature-picture-not-image = That file isn't a PNG, JPEG or GIF; choose another
signature-picture-unreadable = That file can't be read
# The file chooser's filter and title.
signature-picture-filter = PNG, JPEG or GIF
signature-picture-chooser = Choose a Picture
signature-round-title = Round
signature-round-hint = For a photo of you; a logo stays as it is
signature-remove = Remove Signature
signature-empty = Fill in at least one detail, or add a picture, to save a signature.
# A notification. { $address } is the email address the signature belongs to.
signature-saved = Signature saved: new messages from { $address } have it
# The reason in the notification below when the work stopped without an error of its own.
signature-save-lost = the signature couldn't be saved
signature-remove-lost = the signature couldn't be removed
# A notification. { $reason } is the error's text.
signature-save-failed = The signature couldn't be saved: { $reason }
# A notification. { $address } is the email address the signature belonged to.
signature-removed = Signature removed from { $address }; its files stay in the signatures folder
# A notification. { $reason } is the error's text.
signature-remove-failed = The signature couldn't be removed: { $reason }

## Start at Login (the main menu's toggle)

# Shown by the desktop's Background portal when it asks whether Sealwax may run in the background.
autostart-background-reason = Sealwax keeps syncing mail and notifying new mail while its window is closed.
# The heading of the question before the entry that starts Sealwax at login is written.
autostart-question-title = Start Sealwax at login?
autostart-flatpak-question =
    Sealwax will start without a window when you log in, so mail syncs and new mail is notified from the start. Open Sealwax as usual to see its window.

    Sealwax asks your desktop to start it at login, and the desktop may ask you as well.

    To undo: turn Start Sealwax at Login off.
autostart-unavailable-title = Start at Login isn't available here
autostart-unavailable-body = Sealwax runs as a Flatpak, which can start at login only through the desktop's Background portal, and this desktop doesn't have one (Hyprland's portals don't offer it). On Omarchy, Sealwax's own package can start at login. Nothing was changed.
# The question's text when Sealwax is installed. { $path } is the file Sealwax writes;
# { $program } and { $option } are the command and option it runs (not translated).
autostart-question-installed =
    Sealwax will start without a window when you log in, so mail syncs and new mail is notified from the start. Open Sealwax as usual to see its window.

    Sealwax writes { $path }, which runs “{ $program } { $option }”. Nothing else changes.

    To undo: turn Start Sealwax at Login off, or delete that file.
# The same question when the running Sealwax is not the installed one. { $option } is an option (not translated).
autostart-question-build =
    Sealwax will start without a window when you log in, so mail syncs and new mail is notified from the start. Open Sealwax as usual to see its window.

    Sealwax writes { $path }, which runs this build with { $option }. Nothing else changes.

    To undo: turn Start Sealwax at Login off, or delete that file.
# Added to the end of the question when Sealwax runs from a build outside the program path.
autostart-note-development = This is a development build: the entry starts it where it is now, and does nothing once it is gone.
autostart-note-other = This Sealwax isn't the one installed: the entry starts it where it is now, and does nothing once it is gone.
# Notifications. Their wording is the state the setting is in now.
autostart-turned-off = Sealwax won't start at login
autostart-turned-on = Sealwax will start at login
autostart-already-on = Sealwax already starts at login
# { $path } is a file; { $error } the system's reason.
autostart-delete-failed = Couldn't delete { $path }: { $error }
autostart-write-failed = Couldn't write { $path }: { $error }
autostart-turn-off-failed = Turning off Start at Login failed
autostart-turn-on-failed = Turning on Start at Login failed
autostart-path-unwritable = Sealwax's path can't be written into an autostart entry
autostart-desktop-refused = The desktop didn't allow Sealwax to start at login
autostart-desktop-failed = The desktop couldn't change Start at Login
autostart-close = Close
# The question's confirming button.
autostart-start = Start at Login

## Make Sealwax the Default Mail App… (the main menu)

# What the desktop's handler is when there is none; part of { $now } and { $still } below.
default-app-none = no app
# An error. { $ours } is a desktop entry's file name.
default-app-gone = { $ours } isn't installed any more
default-app-question-title = Make Sealwax the default mail app?
# { $mime } is the content type for mailto: links, { $ours } Sealwax's desktop entry, { $list } the file
# changed, { $now } the app that opens mailto: links now, { $command } the command that undoes it.
default-app-question-undo-command =
    Links that start with mailto:, in your browser and other apps, will open a new message in Sealwax.

    Sealwax sets the desktop's handler for { $mime } to { $ours } in { $list } (now: { $now }). Nothing else changes.

    To undo: { $command }
# The same when no app handles mailto: links now; the undo is to remove a line from { $list }.
default-app-question-undo-line =
    Links that start with mailto:, in your browser and other apps, will open a new message in Sealwax.

    Sealwax sets the desktop's handler for { $mime } to { $ours } in { $list } (now: { $now }). Nothing else changes.

    To undo: remove the { $mime } line under [Default Applications] in { $list }
default-app-already-title = Sealwax is already the default mail app
# { $ours } is Sealwax's desktop entry.
default-app-already-body = The desktop opens mailto: links with { $ours }. Nothing was changed.
default-app-development-title = A development build can't be the default mail app
default-app-development-body = This is a development build, which has no desktop entry ({ $ours } isn't installed), so the desktop couldn't start it for a mailto: link. Install Sealwax's package and use this command in the installed Sealwax. Nothing was changed.
default-app-missing-title = Sealwax can't be the default mail app yet
default-app-missing-body = Sealwax's desktop entry, { $ours }, isn't installed (Sealwax's package installs it), so the desktop couldn't start Sealwax for a mailto: link. Nothing was changed.
default-app-flatpak-title = Choose Sealwax in your system's settings
# { $command } is a terminal command, not translated.
default-app-flatpak-body =
    Sealwax runs as a Flatpak, which can't change the desktop's default apps itself. Choose Sealwax as the mail app in your system's settings (GNOME: Settings, Apps, Default Apps; KDE: System Settings, Default Applications), or run this in a terminal:

    { $command }

    Nothing was changed.
# Notifications and buttons.
default-app-lookup-failed = Couldn't look up the default mail app
default-app-make = Make Default
default-app-now = Sealwax is now the default mail app
default-app-failed = Setting the default mail app failed
default-app-close = Close
default-app-elsewhere-title = The desktop still opens mailto: links elsewhere
# { $mime } is the content type for mailto: links, { $list } a file, { $still } the app that
# still opens them.
default-app-elsewhere-body = Sealwax was written to { $list } as the handler for { $mime }, but the desktop still reports { $still }: a desktop-specific list (such as ~/.config/hyprland-mimeapps.list) may name another app first.
default-app-failed-title = Sealwax couldn't be made the default mail app

## Contact Support and About (the Help menu)

support-heading = Contact Support
support-body = Write to Sealwax's support and say what happened and what you expected. The details below say which Sealwax you have and where it runs, and nothing about your mail or accounts; they help find the cause. Many answers are in the user guide.
# Shown when no account is set up to write from.
support-body-no-account = Write to Sealwax's support from your webmail or another mail app, and say what happened and what you expected. Copy the address and the details below into your message: they say which Sealwax you have and where it runs, and nothing about your mail. Many answers are in the user guide.
# Dialog buttons.
support-close = Close
support-user-guide = User Guide
support-write = Write to Support
# Buttons that copy the support address and the details; the button then reads support-copied.
support-copy-address = Copy Address
support-copy-details = Copy Details
support-copied = Copied
# Announced to screen readers after a copy.
support-address-copied = The support address is copied
support-details-copied = The details are copied
# The About dialog: a short description of the app, under its name.
support-about-comments = Fast, keyboard-first email client

## Check for Updates (the Help menu)

# The dialog's heading while it asks, and its text.
updates-checking = Checking for updates…
updates-asking = Asking GitHub for the latest release of Sealwax.
updates-failed-title = Couldn't check for updates
updates-offline = GitHub, where Sealwax's releases are, couldn't be reached. Check your internet connection and try again.
updates-timeout = GitHub didn't answer in time. Try again later.
updates-certificate = The connection to GitHub couldn't be verified, so its answer wasn't used. A network that intercepts secure connections can cause this.
updates-busy = GitHub is limiting requests from your network right now. Try again in an hour.
updates-no-release = GitHub has no Sealwax release to compare with.
updates-unreadable = GitHub's answer couldn't be read. Try again later.
updates-latest-title = You have the latest version
# { $running } is the version of this Sealwax, such as 1.6.6.
updates-latest-body = Sealwax { $running } is the newest release.
# { $latest } is the newest release's version; this Sealwax is newer than it.
updates-ahead-body = This Sealwax, { $running }, is newer than the latest release, { $latest }.
# { $latest } is the new version, such as 1.7.0.
updates-available-title = Sealwax { $latest } is available
# { $running } is this Sealwax's version; { $key } is the key that quits Sealwax, such as Ctrl+Q.
updates-available-body-key = You have { $running }. To update, copy this command, paste it into a terminal and press Enter; it asks for your computer's password. Then press { $key } in Sealwax and start Sealwax again. Your mail, accounts and settings stay as they are.
# The same when Quit has no key.
updates-available-body-menu = You have { $running }. To update, copy this command, paste it into a terminal and press Enter; it asks for your computer's password. Then choose Quit in Sealwax's menu and start Sealwax again. Your mail, accounts and settings stay as they are.
updates-close = Close
# The button that copies the update command; it then reads updates-copied.
updates-copy = Copy Command
updates-copied = Copied
# Announced to screen readers after the copy.
updates-command-copied = The update command is copied
# Update Now (shown when this Sealwax can install the update itself). { $running } is this Sealwax's version.
updates-now-body = You have { $running }. Update Now downloads the new version and installs it; your computer asks for its password. Sealwax then starts again by itself. Your mail, accounts and settings stay as they are.
updates-now = Update Now
# An expander under Update Now, with the terminal command inside.
updates-terminal = Update in a terminal instead
# { $latest } is the version being installed.
updates-updating-title = Updating to Sealwax { $latest }
updates-downloading = Downloading the update. You can close this; the update goes on, and Sealwax starts again when it's done.
# { $received } and { $total } are sizes, such as 4.2 MB.
updates-downloaded = { $received } of { $total }
updates-installing = Installing. Enter your password when your computer asks for it.
updates-cancel = Cancel Update
# { $latest } is the version installed.
updates-installed-title = Sealwax { $latest } is installed
updates-restarting = Sealwax starts again now.
updates-restart-ask = Sealwax needs to start again to use it. Drafts you're writing are saved first and open again; a backup or restore under way stops.
updates-restart = Restart Now
updates-later = Later
# { $latest } is the version that wasn't installed.
updates-not-installed-title = Sealwax { $latest } wasn't installed
updates-try-again = Try Again
updates-now-unavailable = This Sealwax can't install its update itself. Update in a terminal instead.
updates-now-missing = The release has no file that Update Now can install. Update in a terminal instead.
updates-now-disk = The download couldn't be saved on this computer. Check that the disk isn't full, then try again.
updates-now-unverified = The download's signature didn't match Sealwax's release key, so nothing was installed. Try again later; if it happens again, contact Sealwax's support.
updates-now-dismissed = The password wasn't given, so nothing was installed.
updates-now-not-allowed = Your computer didn't allow the install. Update in a terminal instead.
updates-now-not-newer = This version or a newer one is already installed. Quit Sealwax and start it again to use it.
updates-now-busy = Another install or a system update is running. Try again when it's done.
updates-now-failed = pacman couldn't install it. Update in a terminal instead, which shows why.

## Settings files (Preferences…, Customize Shortcuts…): notifications

# { $file } is a file name such as config.toml; { $error } the system's reason.
preferences-unreadable = { $file } could not be read: { $error }
# { $file } is a file name; { $first } describes its first mistake; { $others } is how many more
# mistakes there are (0 or more).
preferences-not-applied = { $file } not applied: { $first }{ $others ->
    [0] { "" }
    [one] { " " }(and 1 more mistake)
   *[other] { " " }(and { $others } more mistakes)
}
preferences-create-failed = Could not create { $file }: { $error }
preferences-created = Created { $file } with every default commented out; Sealwax applies it when you save
preferences-opened = Opened { $file }; Sealwax applies it when you save
# { $path } is the file's whole path.
preferences-open-failed = Could not open { $path }: { $error }

## GnuPG: Sign Message and Encrypt Message (shown in the composer)

# Why Sign and Encrypt can't be used here: the tooltip of the disabled commands.
pgp-unavailable-flatpak = In the Flatpak, Sealwax can't reach your GnuPG keyring
pgp-unavailable-install = Install GnuPG to sign or encrypt
pgp-list-failed = GnuPG couldn't list your keys
pgp-export-failed = GnuPG couldn't export your key
# { $from } is the sender's email address.
pgp-own-key-missing = There's no secret key for { $from } in your GnuPG keyring
pgp-own-key-unusable = Your key for { $from } can't sign or encrypt
# pgp_key and accounts.toml are a setting and a file name: not translated.
pgp-own-key-several = You have several keys for { $from }: name the one to use as pgp_key in accounts.toml
# A notification when sending stops. { $reason } is one of the pgp-reason- messages or
# pgp-own-key- messages, which continue the sentence.
pgp-not-sent = Not sent: { $reason }
# These continue "Not sent: " (and stand alone under the composer's fields); in English they
# begin in lower case. { $addresses } are email addresses, separated by commas.
pgp-reason-flatpak = in the flatpak, sealwax can't reach your gnupg keyring
pgp-reason-install = install gnupg to sign or encrypt
pgp-reason-missing = there's no key to encrypt to for { $addresses }. Import it into GnuPG, or turn Encrypt off to send without encryption
pgp-choose = Pick a key for { $addresses }
# Lines under the composer's fields while Encrypt is on. { $addresses } are email addresses.
pgp-unverified = Key not verified: { $addresses }. Check its fingerprint with the recipient
pgp-several-keys = Several keys for { $addresses }: you pick one when you send
pgp-no-key-line = No key to encrypt to: { $addresses }

## The account assistant: what it says about a failed sign-in, a failed check and what it found
## (app/src/setup/text.rs)

# Names of the servers, which start the sentences below as { $server }.
setup-server-imap = The incoming mail server (IMAP)
setup-server-smtp = The outgoing mail server (SMTP)
setup-server-pop3 = The incoming mail server (POP3)
# Stand in for the provider's name when it isn't known: at the start of a sentence, in the
# middle of one, and after "Start" (a provider's Bridge program).
setup-this-provider = This provider
setup-your-provider = your provider
setup-the-provider = The provider

# Wrong password: a title above its explanation. { $server } is one of the setup-server- messages;
# { $provider } the provider's name, or setup-this-provider.
setup-wrong-login-title = Wrong username or password
setup-wrong-login-app-password = { $server } didn't accept them. { $provider } needs an app password here, not your account password.
setup-wrong-login = { $server } didn't accept them. Check both, then try again.
setup-app-password-required-title = The server asked for an app password
setup-app-password-required = { $provider } lets mail apps in with an app password: turn on two-step verification in your account if it isn't on, then create an app password for Sealwax and type it here.
setup-pop3-off-title = POP3 is turned off for this account
# { $provider } is the provider's name, or setup-your-provider.
setup-pop3-off = Turn on POP3 in { $provider }'s web settings, then try again.
setup-imap-off-title = IMAP is turned off for this account
setup-imap-off = Turn on IMAP in { $provider }'s web settings, then try again.
setup-smtp-off-title = Sending is turned off for this account
setup-smtp-off = { $server } says SMTP AUTH, which mail apps send with, is turned off for this mailbox or its organization. Ask your organization's admin to turn it on, then try again.
setup-oauth-only-title = Only a browser sign-in works here
setup-oauth-only = { $server } doesn't take passwords from mail apps. Sealwax offers browser sign-in for Microsoft accounts only.
setup-declined-title = The sign-in was declined
setup-declined = Microsoft didn't let Sealwax in. Sign in again and approve Sealwax; for a work account, your organization's admin may have to approve it first.
setup-no-tls-title = No secure connection
# { $host } is a server name; { $port } a port number.
setup-no-tls = { $host } offers neither TLS nor STARTTLS on port { $port }, and Sealwax never sends a password unencrypted. Check the server, port and security below.
setup-cert-title = The server's certificate isn't trusted
setup-cert-loopback = { $host } is on this computer, and Sealwax signs in to it only with a certificate you trusted. Check settings again to see its certificate.
setup-cert = { $host } showed a certificate Sealwax can't verify. Check the server name; if it is right, ask your provider about its certificate.
setup-unreachable-title = Couldn't reach the server
setup-unreachable = Nothing answers at { $host } on port { $port }. Check the server name and port, and that you're online.
setup-timeout-title = The server didn't answer in time
setup-timeout = { $host } took too long to answer. Check that you're online, then try again.
setup-no-uidl-title = This POP3 server can't keep track of messages
# UIDL is a POP3 command's name: not translated.
setup-no-uidl = { $server } doesn't number its messages for good (no UIDL), so Sealwax would download everything again on every check and couldn't leave mail on the server. Use IMAP if your provider offers it.
setup-busy-title = The mailbox is busy
setup-busy = { $server } says the mailbox is in use or wants a pause between sign-ins. Another mail app may be downloading from it: close that app, or try again in a few minutes.
setup-refused-title = The server refused the sign-in
setup-refused-pop3 = { $server } reported a problem Sealwax doesn't recognise. Another mail app downloading from this mailbox at the same time can cause it: close that app, check the settings below, then try again.
setup-refused = { $server } reported a problem Sealwax doesn't recognise. Check the settings below, or try again later.
setup-not-microsoft-title = This account's server isn't Microsoft's
setup-not-microsoft = { $server } saved for this account isn't one of Microsoft's, and Sealwax gives a Microsoft sign-in only to Microsoft's servers. Remove the account and add it again: Sealwax then uses the servers the sign-in is checked on.

# After a browser sign-in with Microsoft failed.
setup-signin-timeout-title = The sign-in didn't finish in time
setup-signin-timeout = Sealwax stopped waiting for the browser or for Microsoft's servers. Check that you're online, then sign in again.
setup-signin-not-accepted-title = The sign-in wasn't accepted for mail
setup-signin-not-accepted = { $server } refused the sign-in. Sign in again with the Microsoft account this address belongs to.
setup-signin-refused-title = The server refused this sign-in
setup-signin-refused = { $server } didn't take the sign-in from Microsoft. Sign in again; if it keeps happening, the account may not allow mail apps, which a work account's admin can change.
# { $provider } is the provider's name, "Outlook.com" when it isn't known.
setup-signin-imap-off = Turn on IMAP in { $provider }'s settings, or ask your organization's admin, then sign in again.
setup-signin-smtp-off = { $server } says Microsoft 365 has SMTP AUTH, which mail apps send with, turned off for this mailbox or its organization. Ask your organization's admin to turn it on for your mailbox, then sign in again.
setup-signin-unreachable-title = Couldn't reach Microsoft
setup-signin-unreachable = Microsoft's servers didn't answer. Check that you're online, then sign in again.
setup-signin-no-tls = { $server } offered no secure connection, and Sealwax never signs in without one. Check your network, then sign in again.
setup-signin-cert = { $server } showed a certificate Sealwax can't verify. A network that inspects secure connections can cause this: try another network, then sign in again.
setup-signin-failed-title = The sign-in didn't work
setup-signin-failed = { $server } reported a problem Sealwax doesn't recognise. Sign in again, or try later.
setup-signin-keyring-title = Couldn't save the sign-in
setup-signin-keyring = The keyring refused it. Make sure a Secret Service such as gnome-keyring is running, then sign in again.

# The Microsoft account signed in with isn't the address typed: a choice of which to send from.
setup-identity-title = Not the address you typed
# { $signed_in } and { $typed } are email addresses.
setup-identity-body = You signed in to Microsoft as { $signed_in }, but your mail would be sent from { $typed }. Microsoft refuses mail from an address your account isn't allowed to send from. Keep { $typed } only if it's an alias or a shared mailbox you may send from.
# The two buttons of that choice. { $address } is an email address.
setup-send-from = Send from { $address }
setup-keep-address = Keep { $address }

# A note under "Waiting for the browser…" after a minute.
setup-still-waiting = Still waiting for Microsoft. If the browser shows “Need admin approval”, your organization must approve Sealwax first: see the user guide.
setup-microsoft-unavailable = Microsoft sign-in isn't available in this build of Sealwax yet.
# client_id, [oauth.microsoft] and config.toml are a setting and a file: not translated.
setup-microsoft-client-id-hint = It needs a Microsoft client ID: set client_id under [oauth.microsoft] in config.toml (Preferences opens it). docs/OAUTH-SETUP.md shows how to register one.
# delete_after_days and accounts.toml are a setting and a file: not translated.
setup-pop3-note = Sealwax downloads new mail to folders on this computer and leaves it on the server. To delete it there after some days, set delete_after_days in accounts.toml.

# A notification. { $name } is the account's name.
setup-signed-in-again = { $name } is signed in again
setup-password-accepted = Password accepted for { $name }

# After a password typed again was refused.
setup-wrong-password-title = Wrong password
setup-wrong-password-app-password = { $server } didn't accept it. { $provider } needs an app password here, not your account password.
setup-wrong-password = { $server } didn't accept it. Check it and try again; if you changed it at your provider, type the new one.
setup-oauth-only-again = { $server } no longer takes passwords from mail apps. Sealwax offers browser sign-in for Microsoft accounts only.
setup-again-no-tls = { $host } offered no secure connection on port { $port }, and Sealwax never sends a password without one. Check your network, then try again.
setup-again-cert = { $host } showed a certificate Sealwax can't verify. A network that inspects secure connections can cause this: try another network, then try again.
setup-again-unreachable = Nothing answers at { $host } on port { $port }. Check that you're online, then try again.
setup-password-not-saved-title = The password wasn't saved
setup-password-not-saved = { $server } or the keyring reported a problem Sealwax doesn't recognise. Try again, or try later.

# When no server settings were found. { $provider } is a provider's name; { $domain } the part of
# the address after the @.
setup-unsupported-title = { $provider } doesn't work with mail apps
setup-unsupported = { $provider } offers no IMAP, so no mail app can connect to it. Use { $provider }'s own app for this address.
setup-no-mail-title = { $domain } receives no mail
setup-no-mail = The domain says it doesn't receive mail. Check the address for typos.
setup-not-found-title = No settings found for { $domain }
setup-not-found = Copy them from your provider's help pages.
# The mail engine isn't running.
setup-no-engine-title = Not connected to the mail engine
setup-no-engine = This build of Sealwax has no mail engine attached yet, so it can't look up or check an account.
# Why saving an account failed. accounts.toml is a file name.
setup-keyring-title = Couldn't save the password
setup-keyring = The keyring refused it. Make sure a Secret Service such as gnome-keyring is running, then try again.
setup-save-failed-title = Couldn't save the account
setup-settings-file = Sealwax couldn't write accounts.toml. Check that its settings folder is writable, then try again.
setup-store = The local mail store failed. Try again; if it keeps failing, the log has the details.
setup-save-missing = Something went wrong on the way. Try again.
setup-exists-title = This account is already set up
setup-exists = An account with this address is already in Sealwax.
setup-expired-title = The sign-in expired
setup-expired = Sign in with Microsoft again, then add the account.

# The list of places the assistant looks for server settings. { $domain } is the part of the
# address after the @.
setup-source-preset = Built-in providers
setup-source-autoconfig = { $domain } autoconfig
setup-source-ispdb = Mozilla's provider list
setup-source-mx = DNS (MX)
setup-source-srv = DNS (SRV)
setup-source-probe = Common server names
# The found settings card: how the username is formed.
setup-username-address = Username: your full address
setup-username-local-part = Username: the part before the @
setup-username-other = Username: the one your provider gave you
# { $provider } is a provider's name.
setup-confirm-note-provider = Found through { $provider }, which handles this domain's mail. Check the username before you sign in.
setup-confirm-note = Found through the domain's mail host. Check the username before you sign in.
setup-app-password-hint = { $provider } needs an app password, not your account password.
# The password field's label for a provider reached through its Bridge program on this computer,
# and its hint. { $provider } is the provider's name, or setup-the-provider.
setup-bridge-password = Bridge password
setup-bridge-hint = Start { $provider } Bridge on this computer, then type the password it shows for this address, not your { $provider } password.
setup-enable-imap-hint = Turn on IMAP in { $provider }'s settings first.
# The step that asks whether to trust a certificate of a server on this computer.
setup-certificate-title = Trust this server's certificate?
setup-trust = Trust and Sign In
setup-dont-trust = Don't Trust
# { $host } is a server name; { $port } a port number.
setup-certificate-imap = The incoming mail server (IMAP) at { $host }, port { $port }, runs on this computer, and your system doesn't trust its certificate. Programs such as Proton Mail Bridge make their own. Trust it if you run one here: Sealwax will accept this certificate from this server and no other.
setup-certificate-pop3 = The incoming mail server (POP3) at { $host }, port { $port }, runs on this computer, and your system doesn't trust its certificate. Programs such as Proton Mail Bridge make their own. Trust it if you run one here: Sealwax will accept this certificate from this server and no other.
setup-certificate-smtp = The outgoing mail server (SMTP) at { $host }, port { $port }, runs on this computer, and your system doesn't trust its certificate. Programs such as Proton Mail Bridge make their own. Trust it if you run one here: Sealwax will accept this certificate from this server and no other.

## The account assistant's screens (app/src/setup/view.rs)

# The checking mark's name for screen readers, and the words in the list of sources.
setup-checking = Checking
setup-state-checking = checking…
setup-state-found = found
setup-state-no-match = no match
setup-state-not-used = not used
setup-state-checked = checked
# Short words after the "Server check" row.
setup-check-passed = passed
setup-check-next = next
setup-server-check = Server check
# Captions of the manual fields; the screen reader's names follow (Port and Security alone
# are the captions, so each server's gets its own name).
setup-imap-server = IMAP server
setup-smtp-server = SMTP server
setup-pop3-server = POP3 server
setup-imap-port = IMAP port
setup-imap-security = IMAP security
setup-smtp-port = SMTP port
setup-smtp-security = SMTP security
setup-pop3-port = POP3 port
setup-pop3-security = POP3 security
setup-port = Port
setup-security = Security
setup-incoming-mail = Incoming mail
# A button that opens Contact Support, under a problem.
setup-help = Get help from Sealwax's support
# The name field's placeholder: what the account's name is for.
setup-label-placeholder = Shown in the sidebar
setup-name-placeholder = Shown to the people you write to
setup-caption = Add an account
# The same place when an account that stopped working is signed in again.
setup-caption-again = Sign in again
setup-email-address = Email address
setup-your-name = Your name
setup-account-name = Account name
setup-colour = Colour
setup-microsoft-title = Sign in with Microsoft
setup-microsoft-button = Sign in with Microsoft
setup-microsoft-note = Your browser opens Microsoft's sign-in page. Sealwax never sees your password; it keeps a sign-in token in your keyring.
# The spinner's name for screen readers, and the text beside it.
setup-waiting = Waiting
setup-waiting-label = Waiting for the browser…
setup-open-again = Open the sign-in page again
setup-microsoft-footnote = Outlook.com and Microsoft 365 accept only Microsoft sign-in for mail apps.
setup-microsoft-unavailable-tooltip = Not available in this build yet
setup-fingerprint = SHA-256 fingerprint
setup-username = Username
setup-password = Password
setup-app-password = App password
# The heading of the manual step, and the link that opens it.
setup-manual-caption = Set up manually
setup-manual-link = Set up manually
# Under the first step's fields, while there is no account: opens the restore dialog.
setup-restore-link = Restore from a Backup…
setup-back = Back
setup-next = Next
setup-sign-in = Sign in
setup-check-settings = Check settings
# The assistant's close button: its tooltip and name.
setup-close = Cancel (Escape)
# The heading and the line under it on each screen.
setup-heading-address = Type your address
setup-looking-up = Looking up your provider…
setup-checking-login = Checking your login with the server…
setup-saving = Saving the account…
setup-finds-settings = Sealwax finds the server settings for you.
setup-signin-again-note = Sealwax keeps your mail; nothing syncs until you sign in.
# { $provider } is the provider's name, "Microsoft" when it isn't known.
setup-microsoft-account = { $provider } account
setup-password-again-note = The server stopped accepting the password Sealwax has. Type it again; nothing syncs until you do.
setup-blocked-title = Can't add this address
setup-identity-heading = Check the sending address
setup-certificate-heading = A server on this computer
setup-manual-note = Copy the settings from your provider's help pages.
setup-failed-title = Couldn't sign in

## What to fix in a field of the account assistant (app/src/setup/form.rs)

setup-not-sendable = Sealwax can't send from this address yet: before the @ it may hold only English letters, digits and symbols such as . _ + -
# name@example.test is an example address.
setup-invalid-address = An email address looks like name@example.test.
setup-invalid-pop3-host = The POP3 server is a name such as pop.example.test, in letters, digits, dots and hyphens, or an IP address.
setup-invalid-imap-host = The IMAP server is a name such as imap.example.test, in letters, digits, dots and hyphens, or an IP address.
setup-invalid-smtp-host = The SMTP server is a name such as smtp.example.test, in letters, digits, dots and hyphens, or an IP address.
setup-invalid-pop3-port = The POP3 port is a number from 1 to 65535.
setup-invalid-imap-port = The IMAP port is a number from 1 to 65535.
setup-invalid-smtp-port = The SMTP port is a number from 1 to 65535.
setup-invalid-username = Type the username.
setup-invalid-password = Type the password.

## Account colours: the names of the swatches (their tooltips and names for screen readers)

setup-color-none = No colour
setup-color-rose = Rose
setup-color-clay = Clay
setup-color-olive = Olive
setup-color-sage = Sage
setup-color-teal = Teal
setup-color-slate = Slate
setup-color-iris = Iris
setup-color-mauve = Mauve

## Edit Account… (app/src/setup/edit.rs)

# { $account } is the account's name. The heading when there is one account.
setup-edit-account-title = Edit { $account }
# The heading when there are several accounts to choose from.
setup-edit-account-title-many = Edit an account
setup-edit-account-body = Sealwax shows the account by this name and colour in the sidebar. The name people see on your mail stays as it is.
# The caption of the list of accounts to choose from.
setup-edit-account-choice = Account
# The caption of the choice of how far back the account's mail reaches (issue #59), and its
# three choices. A longer choice also brings older mail into the folders already synced.
setup-edit-account-first-sync = Sync mail from
setup-edit-account-first-sync-recent = The last 90 days
setup-edit-account-first-sync-year = The last year
setup-edit-account-first-sync-all = Everything
# Notifications. { $title } is the account's name; { $error } the reason.
setup-edit-account-saved = Saved { $title }
setup-edit-account-save-failed = Couldn't save { $title }: { $error }

## Remove Account… (app/src/setup/remove.rs)

# { $account } is the account's name. The heading when there is one account.
setup-remove-account-title = Remove { $account }?
setup-remove-account-title-many = Remove an account?
setup-remove-account-button = Remove
# The name of the list of accounts to choose from, for screen readers.
setup-remove-account-choice = Account to remove
setup-remove-account-body = Sealwax deletes the account's mail stored on this computer, its password in the keyring and its entry in accounts.toml. The mail on the server stays.
setup-remove-account-body-pop3 = Sealwax deletes the account's mail stored on this computer, its password in the keyring and its entry in accounts.toml. This POP3 account's folders are only on this computer: its sent mail, its drafts and mail the server no longer has are gone for good.
# Notifications. { $address } is the account's email address; { $error } the reason.
setup-remove-account-removed = Removed { $address }
setup-remove-account-failed = Couldn't remove { $address }: { $error }
# Why saving or removing an account failed: the { $error } above and in the Edit Account toast.
setup-account-why-keyring = the keyring refused the secret
setup-account-why-settings-file = accounts.toml could not be written
setup-account-why-store = the local store failed
setup-account-why-exists = an account with this address exists
setup-account-why-missing = no such account
setup-account-why-sign-in-expired = the sign-in expired

## The account assistant: the notification when it is done

# { $address } is the new account's email address.
setup-added = Added { $address }


## Export Backup… (backup.rs): one encrypted file with the mail and settings on this computer

# The dialog's title.
backup-title = Export Backup
backup-body = Makes one encrypted file with the mail, drafts, accounts, rules and settings Sealwax has on this computer. Passwords and sign-ins are left out.
backup-passphrase = Passphrase
backup-passphrase-again = Passphrase again
# { $count } is the fewest characters a passphrase can have, 12.
backup-hint = At least { $count } characters; a few unrelated words work well. Without the passphrase nobody can open the backup, and Sealwax can't recover it.
# { $count } is how many characters are still missing.
backup-too-short = { $count ->
    [one] { $count } more character is needed.
   *[other] { $count } more characters are needed.
}
backup-differs = The two passphrases aren't the same yet.
backup-ready = Keep the passphrase somewhere safe. Sealwax can't recover it.
# { $size } is a size such as 1.2 GB.
backup-size = The file will be about { $size }.
# Button: opens the desktop's file chooser.
backup-choose = Choose Where…
# The file chooser's title.
backup-chooser = Save the Backup
backup-not-local = Sealwax can't write there. Choose a folder on this computer or on a disk connected to it.
backup-running = Making the Backup
# While the backup is made: the mail database is copied first.
backup-copying = Copying the mail database…
# { $percent } is a whole number, { $size } a size such as 1.2 GB.
backup-writing = { $percent } % of { $size }
backup-finishing = Waiting for the disk…
backup-stopping = Stopping…
backup-running-body = You can close this and keep using Sealwax. Export Backup… shows it again.
# The progress bar's name for screen readers.
backup-progress = Backup progress
# Button: ends the backup under way and removes the unfinished file.
backup-stop = Stop Backup
backup-close = Close
backup-done = Backup Finished
# { $name } is the file's name, { $size } its size, { $messages } is backup-messages.
backup-done-body = “{ $name }” is { $size } and holds { $messages }.
# { $count } decides the plural, { $formatted } is the number to show, such as 1,234.
backup-messages = { $count ->
    [one] { $formatted } message
   *[other] { $formatted } messages
}
# Messages or attachments whose files were gone or damaged before the backup was made.
backup-missing = { $count ->
    [one] The content of { $count } message or attachment was already missing or damaged on this computer.
   *[other] The content of { $count } messages or attachments was already missing or damaged on this computer.
}
# Files in the signatures folder that no signature can use.
backup-skipped = { $count ->
    [one] { $count } file in the signatures folder was left out: Sealwax can't use it.
   *[other] { $count } files in the signatures folder were left out: Sealwax can't use them.
}
backup-failed = The Backup Wasn't Made
# Button: back to the passphrase, to choose another place.
backup-again = Try Again
backup-why-busy = Another backup is being made. Wait until it is finished.
# { $size } is about how much the backup takes.
backup-why-no-space = There isn't enough free space there: the backup needs about { $size }.
# The copy of the mail database that is made first, on the disk with Sealwax's own folder.
backup-why-no-space-here = There isn't enough free space on the disk where Sealwax keeps its mail: making a backup needs about { $size } there for a while.
backup-why-too-large = That disk can't hold a file this large. FAT32, which many USB sticks use, ends at 4 GB; choose another disk.
# { $file } is a settings file's name, such as accounts.toml or rules/work.sieve.
backup-why-settings = { $file } can't be read, so the backup would be incomplete. Check the file and try again.
# { $folder } is rules or signatures, a folder beside Sealwax's settings files.
backup-why-folder = Sealwax's “{ $folder }” folder can't be read, so the backup would be incomplete. Check the folder and try again.
# { $mistake } says where and what, as Sealwax says it of a settings file: "line 3, column 1: unknown key".
backup-why-accounts = There is a mistake in accounts.toml ({ $mistake }). A backup with it couldn't be restored. Fix accounts.toml and try again.
backup-why-store = Sealwax's mail database couldn't be copied.
# { $name } is the backup's file name; .part is added to it while it is being written.
backup-why-in-the-way = A file called “{ $name }.part” is in the way there. Move it, or choose another name.
backup-why-not-allowed = Sealwax isn't allowed to write there. Choose another folder.
backup-why-target = The file couldn't be written. The disk may be full, removed or write-protected.
backup-why-lost = The backup stopped unexpectedly.
# A toast's or a notification's button: shows how the backup went.
backup-show = Show
backup-quit-title = Stop the Backup and Quit?
backup-quit-body = The backup isn't finished. If it was to replace an older one, that one stays as it is.
# Button: doesn't quit.
backup-quit-stay = Keep Going
backup-quit-stop = Stop and Quit

## Restore from a Backup… (restore/): a file made with Export Backup… read, shown and put in place

# The dialog's title.
restore-title = Restore from a Backup
restore-body = Puts the mail, drafts, accounts, rules and settings from a backup into this Sealwax. You see what is in it before anything is changed.
# The row that shows the chosen file's name, and what it says before one is chosen.
restore-file = Backup file
restore-no-file = None chosen
# Button: opens the desktop's file chooser.
restore-choose = Choose File…
# The file chooser's title, and its two choices of which files to show.
restore-chooser = Choose a Backup
restore-filter = Sealwax backups
restore-filter-all = All files
# Button: reads the file. It changes nothing yet.
restore-open = Open Backup
restore-hint-file = Choose a file made with Export Backup…, such as sealwax-2026-12-15.tar.age.
restore-hint-passphrase = Type the passphrase the backup was made with.
restore-hint-ready = The whole file is checked first.
restore-wrong-passphrase = That passphrase doesn't open this backup. Check capital letters, spaces and your keyboard layout, and try again.
restore-not-local = Sealwax can't read files there. Copy the backup to this computer or to a disk connected to it, and choose it there.
restore-reading-title = Reading the Backup
# While the passphrase is checked, which takes a moment on purpose.
restore-opening = Opening the backup…
# { $percent } is a whole number, { $size } a size such as 1.2 GB.
restore-reading = { $percent } % of { $size }
restore-checking = Checking the mail…
restore-reading-body = Nothing on this computer has been changed yet.
# The progress bar's name for screen readers.
restore-progress = Progress
restore-stop = Stop
# The title of the page that shows what is in the backup.
restore-review-title = What's in the Backup
# { $date } is such as 15 December 2026, { $clock } such as 14:32, { $version } such as 1.8.0.
restore-made = Made on { $date } at { $clock } with Sealwax { $version }.
restore-made-unknown = Made with Sealwax { $version }.
# { $messages } is backup-messages, { $size } a size such as 1.2 GB.
restore-amount = It holds { $messages }, { $size } in all.
restore-accounts = Accounts
restore-accounts-body = Check that these are your mail servers. They get your passwords when you type them again.
# { $server } is a server and its port, such as imap.example.com:993.
restore-account-in = Incoming mail: { $server }
restore-account-out = Outgoing mail: { $server }
restore-commands = Open With commands
restore-commands-body = The backup's settings have commands that run programs on this computer. They are switched off unless you keep them. Keep them only if you know them.
restore-keep-commands = Keep these commands
# { $file } is a settings file's name, such as keys.toml or rules/work.sieve; { $mistake } is restore-mistake with a space before it, or nothing.
restore-unusable = { $file } has a mistake{ $mistake }. It is restored as it is, and doesn't apply until you correct it.
# Where and what, as Sealwax says it of a settings file: "line 3, column 1: unknown key".
restore-mistake = {" "}({ $error })
restore-missing = { $count ->
    [one] The content of { $count } message or attachment isn't in the backup. Sealwax downloads it again if the server still has it.
   *[other] The content of { $count } messages or attachments isn't in the backup. Sealwax downloads them again if the server still has them.
}
restore-held = { $count ->
    [one] { $count } message was waiting to be sent. The other computer may have sent it since, so Sealwax asks you before it sends it.
   *[other] { $count } messages were waiting to be sent. The other computer may have sent them since, so Sealwax asks you about each before it sends it.
}
restore-back-to-drafts = { $count ->
    [one] { $count } message that was waiting to be sent goes back to your drafts.
   *[other] { $count } messages that were waiting to be sent go back to your drafts.
}
# { $account } is the account's name or address.
restore-pop3 = { $account } deletes mail from its POP3 server. If you go on using it on the other computer too, each computer gets only some of the mail.
restore-passwords = Passwords and sign-ins aren't in a backup: each account asks for its own again.
restore-copy = This copies Sealwax to this computer. It doesn't keep two computers in step afterwards.
restore-restarts = Sealwax restarts when you press Restore.
# Button: puts the backup in place and restarts Sealwax.
restore-restore = Restore
restore-placing-title = Restoring
restore-placing = Getting ready to restart Sealwax…
# A toast after the restart.
restore-done = Backup restored. Each account asks for its password again.
restore-failed = The Backup Wasn't Restored
restore-why-busy = Another backup is being made or read. Wait until it is finished.
restore-why-full = There isn't enough free space on the disk where Sealwax keeps its mail.
# { $size } is about how much the restore takes.
restore-why-no-space = There isn't enough free space on the disk where Sealwax keeps its mail: the backup needs about { $size } there.
restore-why-not-a-backup = That file isn't a Sealwax backup.
restore-why-newer = A newer Sealwax made this backup. Update Sealwax first.
restore-why-damaged = The backup is damaged or incomplete, so nothing was taken from it. If you have another copy of the file, try that one.
restore-why-unreadable = The file couldn't be read. The disk may be gone, or Sealwax isn't allowed to read it.
# { $mistake } is restore-mistake or nothing. { $theirs } is the version that made the backup, { $ours } this one's.
restore-why-accounts = The list of accounts in the backup can't be read{ $mistake }. Sealwax { $theirs } made the backup and this is Sealwax { $ours }; if that one is newer, update Sealwax first.
restore-why-store = The backup couldn't be unpacked in the folder where Sealwax keeps its mail.
restore-why-not-empty = This Sealwax has an account already, or a mistake in its accounts.toml. A backup can only be restored while there is no account.
restore-why-settings = Sealwax couldn't write its settings. The disk may be full or write-protected. Nothing was changed.
restore-why-lost = Reading the backup stopped unexpectedly. Nothing was changed.

# The window shown in place of Sealwax's own when it can't put the restored files in place at its start.
restore-blocked-title = The Restore Isn't Finished
restore-blocked-busy = Another Sealwax is still running. Close it, then try again.
restore-blocked-failed = Sealwax couldn't move the restored mail and settings into place. It opens once that is done. Nothing is lost: check that the disk isn't full or write-protected, then try again.
# { $error } is the system's own words, often in English.
restore-blocked-reason = The reason given: { $error }
restore-blocked-again = Try Again
restore-blocked-quit = Quit
restore-given-up = Sealwax has an account on this computer now, or part of what was prepared is gone. Your mail and settings are as they were. While there is no account you can restore the backup again.
# Button: opens Sealwax as usual.
restore-open-sealwax = Open Sealwax
