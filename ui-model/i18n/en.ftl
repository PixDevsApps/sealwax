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
action-edit-account = Edit Account
action-edit-signature = Signature…
action-remove-account = Remove Account
action-shortcuts = Keyboard Shortcuts
action-preferences = Preferences (config.toml)
action-customize-shortcuts = Customize Shortcuts (keys.toml)
action-language = Language…
action-rebuild-search-index = Rebuild Search Index
action-start-at-login = Start Sealwax at Login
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

# $place: mail (the message list and the reader), list, reader or composer.
shortcuts-in = { $place ->
    [list] In the message list
    [reader] In the reader
    [composer] In the composer
   *[mail] In the message list and the reader
}
# $keys: the keys, such as "j" or "x, space".
shortcuts-keys-in = { $keys } { $place ->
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
