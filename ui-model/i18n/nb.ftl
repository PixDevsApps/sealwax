# Sealwax på norsk bokmål (ADR-033), gjennomlest av vedlikeholderen 2026-12-04. Holdes komplett:
# en ny engelsk melding trenger en norsk i samme endring (ui-model/src/i18n/tests.rs sjekker det).
# Norwegian Bokmål, reviewed by the maintainer; kept complete: a new English message needs its
# Norwegian in the same change (the catalog tests check). "# Note:" lines say where a phrase is
# put into another sentence, for whoever changes it next.

## The command registry: the main menu, the command palette and the keyboard shortcuts

category-navigation = Navigasjon
category-messages = Meldinger
category-compose = Skriv
category-view = Visning
category-general = Generelt
category-rules = Regler

main-menu = Hovedmeny
menu-help = Hjelp

action-next-message = Neste melding
action-previous-message = Forrige melding
action-next-in-conversation = Neste melding i samtalen
action-previous-in-conversation = Forrige melding i samtalen
action-scroll-message-down = Rull meldingen ned
action-scroll-message-up = Rull meldingen opp
action-open-message = Åpne melding
action-back-to-list = Tilbake til listen
action-search = Søk
action-save-search = Lagre søk…
action-rename-search = Gi søk nytt navn…
action-remove-search = Fjern søk
action-go-to-inbox = Gå til innboks
action-go-to-starred = Gå til Med stjerne
action-go-to-sent = Gå til Sendt
action-go-to-drafts = Gå til Utkast
action-go-to-all-inboxes = Gå til Alle innbokser
action-go-to-folder = Gå til mappe…
action-go-to-account = Gå til konto { $number }
action-archive = Arkiver
action-delete = Slett
action-junk = Flytt til søppelpost
action-move-to = Flytt til…
action-star = Stjernemerk eller fjern stjerne
action-mark-read = Merk som lest
action-mark-unread = Merk som ulest
action-mark-folder-read = Merk mappe som lest
action-empty-trash = Tøm papirkurv
action-new-folder = Ny mappe…
action-rename-folder = Gi mappe nytt navn…
action-delete-folder = Slett mappe…
action-load-older-mail = Last inn eldre e-post…
action-stop-loading-older-mail = Stopp innlasting av eldre e-post
action-select = Velg
action-undo = Angre
action-print = Skriv ut…
action-show-original = Vis original
action-save-message = Lagre som .eml…
action-open-with-number = Åpne med { $number }
action-unsubscribe = Meld av…
action-pin-sender = Fest avsender
action-pin-domain = Fest domene
action-unpin-sender = Løsne avsender
action-compose = Ny melding
action-reply = Svar
action-reply-all = Svar alle
action-reply-sender = Svar til avsender
action-forward = Videresend
action-forward-as-attachment = Videresend som vedlegg
action-send = Send
action-edit-draft = Rediger utkast
action-quick-reply = Hurtigsvar
action-reply-in-composer = Åpne svar i skrivevindu
action-attach-file = Legg ved fil…
action-sign-message = Signer melding
action-encrypt-message = Krypter melding
action-attach-public-key = Legg ved min offentlige nøkkel
action-show-cc-bcc = Legg til Kopi og Blindkopi
action-discard-draft = Forkast utkast
action-close-composer = Lukk skrivevindu
action-bold = Fet
action-italic = Kursiv
action-underline = Understreking
action-strikethrough = Gjennomstreking
action-bulleted-list = Punktliste
action-numbered-list = Nummerert liste
action-insert-link = Lenke…
action-quote = Siter
action-indent = Øk innrykk
action-outdent = Reduser innrykk
action-clear-formatting = Fjern formatering
action-composer-undo = Angre skriving
action-composer-redo = Gjør om skriving
action-paste-as-text = Lim inn som ren tekst
action-expand-all = Utvid alle meldinger
action-collapse-all = Skjul alle meldinger
action-show-images = Vis bilder
action-always-show-images = Vis alltid bilder fra denne avsenderen
action-refresh = Oppdater
action-toggle-sidebar = Vis eller skjul sidepanel
action-toggle-reading-pane = Vis eller skjul lesepanel
action-command-palette = Kommandopalett
action-group-by-sender = Grupper etter avsender
action-group-by-domain = Grupper etter domene
action-group-by-conversation = Grupper etter samtale
action-dont-group = Ikke grupper
action-add-account = Legg til konto
action-move-account-up = Flytt konto opp
action-move-account-down = Flytt konto ned
action-edit-account = Rediger konto
action-edit-signature = Signatur…
action-remove-account = Fjern konto
action-shortcuts = Tastatursnarveier
action-preferences = Innstillinger (config.toml)
action-customize-shortcuts = Tilpass snarveier (keys.toml)
action-language = Språk…
action-rebuild-search-index = Bygg søkeindeks på nytt
action-start-at-login = Start Sealwax ved innlogging
action-export-backup = Eksporter sikkerhetskopi…
action-restore-backup = Gjenopprett fra en sikkerhetskopi…
action-default-mail-app = Gjør Sealwax til standard e-postprogram…
action-user-guide = Brukerveiledning
action-contact-support = Kontakt brukerstøtte…
action-report-issue = Rapporter et problem
action-about = Om Sealwax
action-check-for-updates = Se etter oppdateringer…
action-quit = Avslutt
action-pinned-senders = Festede avsendere…
action-edit-rules = Regler…
action-new-rule-from-message = Lag regel fra melding…
# Note: long for a menu item; meaning: always treat messages from this sender as junk.
action-junk-sender = Alltid søppelpost fra avsender
# Note: meaning: never treat messages from this sender as junk.
action-trust-sender = Aldri søppelpost fra avsender
action-apply-rules = Bruk regler på denne mappen

## Mail commands on the selected messages

triage-not-junk = Ikke søppelpost
triage-star = Stjernemerk
triage-unstar = Fjern stjerne

## Buttons many dialogs share

dialog-cancel = Avbryt
dialog-save = Lagre

## The Language dialog (Language… in the main menu)

language-heading = Språk
language-body = Menyene og meldingene i Sealwax bytter til språket du velger neste gang Sealwax starter. E-post du mottar eller skriver blir ikke oversatt.
language-choice = Språk
language-system = System ({ $language })
language-saved = Språket er lagret
language-saved-restart = Sealwax blir på { $language } fra neste start
# Note: "på { $language }" depends on the language name's form (e.g. "på norsk bokmål"); check how names are passed.
language-file-mistakes = config.toml har feil; rett dem, og velg språket på nytt
language-not-saved = Språket kunne ikke lagres i config.toml

## The keyboard shortcuts dialog: where a command's keys work, under its title

shortcuts-in = { $place ->
    [panes] I sidepanelet, meldingslisten og lesepanelet
    [list] I meldingslisten
    [reader] I lesepanelet
    [composer] I skrivevinduet
   *[mail] I meldingslisten og lesepanelet
}
shortcuts-keys-in = { $keys } { $place ->
    [panes] i sidepanelet, meldingslisten og lesepanelet
    [list] i meldingslisten
    [reader] i lesepanelet
    [composer] i skrivevinduet
   *[mail] i meldingslisten og lesepanelet
}
shortcuts-not-available = Ikke tilgjengelig ennå

## The command palette (Ctrl+Shift+P)

palette-placeholder = Skriv en kommando
palette-entry = Kommandopalett
palette-list = Kommandoer
palette-empty = Ingen samsvarende kommando

## Dates and times (app/src/dates.rs, app/src/reader/format.rs): the names and the order of
## a date's parts. The clock is always 24-hour (14:05), passed as { $time } or { $clock }.

date-weekday-short = { $weekday ->
    [1] man.
    [2] tir.
    [3] ons.
    [4] tor.
    [5] fre.
    [6] lør.
   *[7] søn.
}
date-weekday = { $weekday ->
    [1] mandag
    [2] tirsdag
    [3] onsdag
    [4] torsdag
    [5] fredag
    [6] lørdag
   *[7] søndag
}
date-month-short = { $month ->
    [1] jan.
    [2] feb.
    [3] mars
    [4] apr.
    [5] mai
    [6] juni
    [7] juli
    [8] aug.
    [9] sep.
    [10] okt.
    [11] nov.
   *[12] des.
}
date-month = { $month ->
    [1] januar
    [2] februar
    [3] mars
    [4] april
    [5] mai
    [6] juni
    [7] juli
    [8] august
    [9] september
    [10] oktober
    [11] november
   *[12] desember
}
date-day-month = { $day }. { $month }
date-day-month-year = { $day }. { $month } { $year }
date-long = { $day }. { $month } { $year }
date-numeric = { $day }.{ $month }.{ $year }
date-line-today = { $time } ({ $ago })
date-ago-now = nå nettopp
date-ago-minutes = for { $minutes } min siden
date-ago-hours = for { $hours } t siden
date-line-yesterday = I går { $time }
date-yesterday = I går
date-line-week = { $weekday } { $time }
date-line-year = { $date }, { $time }
date-line-future = { $date }, { $time }
date-full = { $weekday } { $date } kl. { $time } ({ $offset })

## The reader's header: recipients, attachments (app/src/reader/format.rs)

reader-to-undisclosed = til skjulte mottakere
# Note: English reads "to me, Leah Kim"; here "til meg, Leah Kim".
reader-to-me = meg
reader-to = { $rest ->
    [0] til { $names }
    [one] til { $names } og { $rest } til
   *[other] til { $names } og { $rest } andre
}
reader-type-file = FIL
reader-attachment-count = { $count ->
    [one] { $count } vedlegg
   *[other] { $count } vedlegg
}

## The certificate banner's Details dialog (status.rs)

status-details-close = Lukk
status-details-retry = Prøv igjen
status-details-heading = Hvorfor Sealwax sluttet å koble til { $name }
status-server-line = { $what }: { $host }, port { $port }, { $security }
status-server-imap = Innkommende e-post (IMAP)
status-server-pop3 = Innkommende e-post (POP3)
status-server-smtp = Utgående e-post (SMTP)
# Keep "accounts.toml" and the line breaks (the empty lines) as they are.
status-details-pinned =
    Sealwax sjekker en e-posttjeners sertifikat før den logger inn, og { $host } viser ikke lenger sertifikatet du stolte på for den. { $host } ligger på denne datamaskinen: programmet som kjører tjeneren, for eksempel Proton Mail Bridge, kan ha laget et nytt, for eksempel etter en ominstallering. Sealwax logger aldri inn på en tjener den ikke kan verifisere.

    For å stole på det nye sertifikatet legger du SHA-256-fingeravtrykket inn på tjenerens sertifikatlinje i accounts.toml (brukerveiledningen viser hvordan), og velger så Prøv igjen.

    { $imap }
    { $smtp }
status-details-unverified =
    Sealwax sjekker en e-posttjeners sertifikat før den logger inn, og sertifikatet til { $host } kan ikke lenger verifiseres. Det kan ha endret seg eller gått ut på dato, eller et nettverk som inspiserer sikre tilkoblinger, slik enkelte arbeidsplass-, skole- og hotellnettverk gjør, kan stå imellom. Sealwax logger aldri inn på en tjener den ikke kan verifisere.

    Prøv et annet nettverk, og velg så Prøv igjen. Hvis det fortsetter, kan du spørre leverandøren din om sertifikatet.

    { $imap }
    { $smtp }

## Desktop notifications for new mail (notify.rs)

notify-archive = Arkiver
notify-mark-read = Merk som lest
notify-count-title = Ny e-post
notify-gone = Meldingen ble flyttet eller slettet
notify-unknown-sender = Ukjent avsender
notify-no-subject = (uten emne)
notify-new-messages = { $count ->
    [one] { $count } ny melding
   *[other] { $count } nye meldinger
}
notify-senders-two = { $first } og { $second }
notify-senders-three = { $first }, { $second } og { $third }
notify-senders-more = { $first }, { $second }, { $third } og { $others }
notify-others = { $count ->
    [one] { $count } annen
   *[other] { $count } andre
}

## Move to… and Go to Folder… (move_to.rs)

move-title = { $count ->
    [one] Flytt { $count } melding til…
   *[other] Flytt { $count } meldinger til…
}
move-go-title = Gå til mappe…
move-all-inboxes = Alle innbokser
move-list = Mapper
move-empty = Ingen samsvarende mappe
move-spoken-move = Flytt til { $title }
move-spoken-move-detail = Flytt til { $title }, { $detail }
move-spoken-go = Gå til { $title }
move-spoken-go-detail = Gå til { $title }, { $detail }
move-detail-account = { $detail } — { $account }

## Saved searches (saved_searches.rs)

saved-search-save-heading = Lagre søk
saved-search-limit = Sealwax beholder opptil { $count } søk; fjern ett først
saved-search-folder-gone = Mappen til dette søket er borte; fjern søket eller lagre det på nytt
saved-search-rename-heading = Gi «{ $name }» nytt navn
saved-search-rename = Gi nytt navn
saved-search-name = Navn

## Folders: New Folder, Rename and Delete (folders.rs)

folder-why-gone = Mappen er borte
folder-why-no-subfolders = Denne mappen kan ikke ha undermapper
folder-why-special = Spesialmapper beholder navn og plassering
folder-why-holds-special = Den inneholder en spesialmappe
folder-why-not-folder = Ikke en mappe
folder-why-no-account = Kontoen er borte
folder-why-closing = Sealwax avsluttes
folder-offline = { $name } er frakoblet. Mappene kan endres når den er tilkoblet igjen.
folder-new-heading = Ny mappe i { $account }
folder-new-sub-heading = Ny undermappe i «{ $name }»
folder-rename-heading = Gi «{ $name }» nytt navn
folder-create = Opprett
folder-rename = Gi nytt navn
folder-delete = Slett
folder-name = Mappenavn
folder-created = Opprettet «{ $name }»
folder-create-failed = Kunne ikke opprette «{ $name }»: { $why }
folder-renamed = Ga «{ $old }» nytt navn til «{ $name }»
folder-rename-failed = Kunne ikke gi «{ $old }» nytt navn: { $why }
folder-deleted = Slettet «{ $name }»
folder-delete-failed = Kunne ikke slette «{ $name }»: { $why }
folder-no-engine = Ikke koblet til e-postmotoren
folder-delete-heading = Slette «{ $name }» og alt i den?
# Note: { $place } is "local" or "server"; { $held } / { $under } are phrases from folder-the-messages / folder-its-subfolders.
folder-delete-empty = { $place ->
    [local] Sealwax sletter «{ $name }» fra denne datamaskinen for godt. Den inneholder ingen meldinger.
   *[server] Tjeneren sletter «{ $name }» for godt. Den inneholder ingen meldinger.
}
folder-delete-subfolders = { $place ->
    [local] Sealwax sletter «{ $name }» og { $under } fra denne datamaskinen for godt. De inneholder ingen meldinger.
   *[server] Tjeneren sletter «{ $name }» og { $under } for godt. De inneholder ingen meldinger.
}
folder-delete-messages = { $place ->
    [local] Sealwax sletter «{ $name }» og { $held } i den fra denne datamaskinen for godt.
   *[server] Tjeneren sletter «{ $name }» og { $held } i den for godt.
}
folder-delete-all = { $place ->
    [local] Sealwax sletter «{ $name }», { $under } og { $held } i dem fra denne datamaskinen for godt.
   *[server] Tjeneren sletter «{ $name }», { $under } og { $held } i dem for godt.
}
# Note: spliced into folder-delete-* sentences ("og undermappen", "og de 3 undermappene"); check the grammar reads naturally.
folder-its-subfolders = { $count ->
    [one] undermappen
   *[other] de { $count } undermappene
}
folder-the-messages = { $count ->
    [one] meldingen
   *[other] de { $count } meldingene
}
folder-name-empty = Skriv inn et navn på mappen.
folder-name-delimiter = Et mappenavn kan ikke inneholde «{ $delimiter }»: det skiller mappenivåer på denne kontoen.
folder-name-wildcard = Et mappenavn kan ikke inneholde «*» eller «%».
folder-name-control = Et mappenavn kan ikke inneholde linjeskift.
folder-name-taken = Det finnes allerede en mappe med dette navnet her.
folder-name-hidden = Sealwax skjuler mapper med dette navnet: andre e-postprogrammer lagrer sine egne ting i dem.
folder-why-name-empty = skriv inn et navn på mappen
folder-why-name-delimiter = et mappenavn kan ikke inneholde «{ $delimiter }»: det skiller mappenivåer på denne kontoen
folder-why-name-wildcard = et mappenavn kan ikke inneholde «*» eller «%»
folder-why-name-control = et mappenavn kan ikke inneholde linjeskift
folder-why-name-taken = det finnes allerede en mappe med dette navnet her
folder-why-name-hidden = Sealwax skjuler mapper med dette navnet: andre e-postprogrammer lagrer sine egne ting i dem
folder-why-offline = kontoen er frakoblet
folder-why-not-allowed = denne mappen kan ikke endres på den måten
folder-why-missing = mappen er borte
folder-why-refused = tjeneren sa «{ $text }»
folder-why-lost = tilkoblingen ble brutt; Sealwax leser mappene på nytt når den kobler til igjen
folder-why-store = det lokale lageret feilet

## Pinned senders (pins.rs)

pins-why-select = Velg en melding
pins-why-unloaded = De valgte meldingene er ikke lastet inn
pins-why-sender-pinned = Denne avsenderen er festet
pins-why-group-sender = Grupper etter avsender for å feste én avsender
pins-why-domain-pinned = Dette domenet er festet
pins-why-group-domain = Grupper etter domene for å feste et domene
pins-why-group-not-pinned = Denne gruppen er ikke festet
pins-why-sender-is-pinned = Avsenderen er festet
pins-why-no-domain = Avsenderen har ikke noe domene
pins-why-domain-is-pinned = Domenet er festet
pins-why-sender-not-pinned = Avsenderen er ikke festet
pins-why-not-command = Ikke en festekommando
pins-n-senders = { $count } avsendere
pins-pinned = { $who } er festet
pins-pinned-until-read = { $who } er festet til den er lest
pins-keep-pinned = Behold festet
pins-unpinned = { $key } er løsnet
pins-removed = { $count } festinger fjernet
pins-undo = Angre
pins-heading = Festede avsendere
pins-description = E-posten deres kommer først i hver innboks og i Alle innbokser. Fest en avsender eller et domene fra høyreklikkmenyen til en melding.
pins-none = Ingenting er festet
pins-none-hint = Velg Fest avsender eller Fest domene på en melding
pins-kind-sender = Avsender
pins-kind-domain = Domene
pins-until-read = Til den er lest
pins-always = Alltid
pins-mode-tooltip = Hvor lenge e-posten deres kommer først: til du har lest den, eller så lenge den ligger i innboksen
pins-mode-label = Behold øverst
pins-unpin = Løsne

## The message list's right-click menu (message_menu.rs)

message-menu-label = Meldingsmeny

## Load Older Mail… (older.rs, issue #59)

older-dialog-heading = Last inn eldre e-post
# { $folder } is the folder's name.
older-dialog-body-folder = Sealwax laster ned den eldre e-posten i { $folder } fra serveren, i bakgrunnen: hodene og forhåndsvisningen til hver melding, og hele meldingen når du åpner den. Stopp det fra mappens meny.
# { $account } is the account's name.
older-dialog-body-account = Sealwax laster ned den eldre e-posten i hver mappe i { $account } som synkroniseres, i bakgrunnen: hodene og forhåndsvisningen til hver melding, og hele meldingen når du åpner den. Stopp det fra kontoens meny.
# A choice, above the day: the mail from the day chosen on.
older-dialog-since = Tilbake til denne dagen
# The captions over the day, the month and the year of that day.
older-dialog-day = Dag
older-dialog-month = Måned
older-dialog-year = År
# The other choice: the whole folder.
older-dialog-all = All e-post
# The dialog's button.
older-dialog-load = Last inn
# A toast once the dialog sent the request.
older-started = Laster inn eldre e-post…
# Toasts when an account's loads end. { $account } is the account's name, { $count } the messages loaded.
older-done = { $count ->
    [one] { $account }: { $count } eldre melding lastet inn
   *[other] { $account }: { $count } eldre meldinger lastet inn
}
older-stopped = { $count ->
    [one] { $account }: stoppet etter { $count } eldre melding
   *[other] { $account }: stoppet etter { $count } eldre meldinger
}
# Why the commands don't apply (tooltips).
older-why-pop3 = All e-posten i en POP3-konto ligger på denne datamaskinen
older-why-not-loading = Ingen eldre e-post lastes inn her

## Mail commands: role folder names, toasts, tooltips (triage.rs)

folder-role-inbox = Innboks
folder-role-drafts = Utkast
folder-role-sent = Sendt
folder-role-archive = Arkiv
folder-role-junk = Søppelpost
folder-role-trash = Papirkurv
triage-why-already-read = allerede lest
triage-why-already-unread = allerede ulest
triage-why-no-other-folder = kontoen har ingen andre mapper
triage-why-not-mail-action = ikke en e-posthandling
triage-why-already-archived = allerede arkivert
triage-why-no-archive = kontoen har ingen arkivmappe
triage-why-no-inbox = kontoen har ingen innboks
triage-why-no-junk = kontoen har ingen søppelpostmappe
triage-why-already-there = allerede der
triage-why-no-folder-for-it = kontoen har ingen mappe til det
triage-why-folders-gone = meldingenes mapper er borte
triage-why-several-accounts = meldingene ligger i mer enn én konto
triage-messages = { $count ->
    [one] { $count } melding
   *[other] { $count } meldinger
}
triage-conversation-messages = { $count ->
    [one] { $count } melding i samtalen
   *[other] { $count } meldinger i samtalen
}
# Note: these toasts splice { $n } ("3 meldinger") into sentences; check word order and the definite forms ("til innboksen").
triage-done-read = Merket { $n } som lest
triage-done-unread = Merket { $n } som ulest
triage-done-star = Stjernemerket { $n }
triage-done-unstar = Fjernet stjerne fra { $n }
triage-done-archive = Arkiverte { $n }
triage-done-delete-for-good = Slettet { $n } for godt
triage-done-delete-moved = Flyttet { $n } til { $folder }
triage-done-delete = Slettet { $n }
triage-done-not-junk = Flyttet { $n } til innboksen som ikke søppelpost
triage-done-junk = Flyttet { $n } til søppelpost
triage-done-move = Flyttet { $n } til { $folder }
triage-another-folder = en annen mappe
triage-done-and-left = { $text }. { $left }
triage-left-already-archived = { $count ->
    [one] { $n } var allerede arkivert
   *[other] { $n } var allerede arkivert
}
triage-left-already-junk = { $count ->
    [one] { $n } lå allerede i søppelpost
   *[other] { $n } lå allerede i søppelpost
}
triage-left-already-in = { $count ->
    [one] { $n } lå allerede i { $folder }
   *[other] { $n } lå allerede i { $folder }
}
triage-left-no-archive = { $count ->
    [one] { $n } ble liggende der den var: ingen arkivmappe
   *[other] { $n } ble liggende der de var: ingen arkivmappe
}
triage-left-no-junk = { $count ->
    [one] { $n } ble liggende der den var: ingen søppelpostmappe
   *[other] { $n } ble liggende der de var: ingen søppelpostmappe
}
triage-left-no-messages-folder = { $count ->
    [one] { $n } ble liggende der den var: { $folder } tar ikke imot meldinger
   *[other] { $n } ble liggende der de var: { $folder } tar ikke imot meldinger
}
triage-left-gone = { $count ->
    [one] { $n } var allerede borte
   *[other] { $n } var allerede borte
}
triage-left-as-was = { $count ->
    [one] { $n } ble ikke endret
   *[other] { $n } ble ikke endret
}
triage-folder-nothing-unread = Ingenting i { $name } var ulest
triage-folder-read = Merket { $n } i { $name } som lest
# Note: "{ $account }s papirkurv" (genitive s on the account's name) may read oddly for some names.
triage-trash-empty = Papirkurven til { $account } er allerede tom
triage-trash-emptied = Tømte papirkurven til { $account } — { $n } slettet for godt
triage-undone = Angret
triage-undone-and-lost = Angret. { $text }
triage-lost-deleted = { $count ->
    [one] { $n } ble slettet for godt og kan ikke hentes tilbake
   *[other] { $n } ble slettet for godt og kan ikke hentes tilbake
}
triage-lost-unknown = { $n } ble ikke funnet og kunne ikke hentes tilbake
triage-lost-read-below = { $n } lenger bak på tjeneren forblir lest
triage-lost-expunge-below = { $n } lenger bak på tjeneren forblir slettet for godt
triage-notice-lead = { $text }. { $lead }
triage-store-failed = Endringen kunne ikke lagres i e-postlageret
triage-nothing-to-change = Ingenting å endre
triage-undo-failed = Endringen kunne ikke angres

triage-refused-flags = { $count ->
    [one] { $named ->
        [yes] { $account }: tjeneren endret ikke { $n }; den er tilbake som den var
       *[no] Tjeneren endret ikke { $n }; den er tilbake som den var
    }
   *[other] { $named ->
        [yes] { $account }: tjeneren endret ikke { $n }; de er tilbake som de var
       *[no] Tjeneren endret ikke { $n }; de er tilbake som de var
    }
}

triage-refused-move = { $count ->
    [one] { $named ->
        [yes] { $account }: tjeneren flyttet ikke { $n }; den er tilbake der den var
       *[no] Tjeneren flyttet ikke { $n }; den er tilbake der den var
    }
   *[other] { $named ->
        [yes] { $account }: tjeneren flyttet ikke { $n }; de er tilbake der de var
       *[no] Tjeneren flyttet ikke { $n }; de er tilbake der de var
    }
}

triage-refused-expunge = { $count ->
    [one] { $named ->
        [yes] { $account }: tjeneren slettet ikke { $n }; den er tilbake
       *[no] Tjeneren slettet ikke { $n }; den er tilbake
    }
   *[other] { $named ->
        [yes] { $account }: tjeneren slettet ikke { $n }; de er tilbake
       *[no] Tjeneren slettet ikke { $n }; de er tilbake
    }
}

triage-refused-folder-read = { $count ->
    [one] { $named ->
        [yes] { $account }: tjeneren merket ikke { $n } som lest; den er tilbake som den var
       *[no] Tjeneren merket ikke { $n } som lest; den er tilbake som den var
    }
   *[other] { $named ->
        [yes] { $account }: tjeneren merket ikke { $n } som lest; de er tilbake som de var
       *[no] Tjeneren merket ikke { $n } som lest; de er tilbake som de var
    }
}

triage-refused-copy = { $named ->
    [yes] { $account }: tjeneren kopierte ikke { $n } dit en regel ba om
   *[no] Tjeneren kopierte ikke { $n } dit en regel ba om
}

triage-refused-empty-trash = { $count ->
    [one] { $named ->
        [yes] { $account }: tjeneren slettet ikke { $n } lenger bak i papirkurven; den ligger der fortsatt
       *[no] Tjeneren slettet ikke { $n } lenger bak i papirkurven; den ligger der fortsatt
    }
   *[other] { $named ->
        [yes] { $account }: tjeneren slettet ikke { $n } lenger bak i papirkurven; de ligger der fortsatt
       *[no] Tjeneren slettet ikke { $n } lenger bak i papirkurven; de ligger der fortsatt
    }
}

## The application: toasts and headings (application.rs)

app-reconnecting = Kobler til igjen…
app-trying-again = Prøver igjen…
app-search-heading = Søk
app-selection-not-loaded = Noen av de valgte meldingene ble ikke lastet i tide; ingenting er endret
app-selection-changed = Utvalget ble endret. Ingenting ble gjort.
app-conversation-not-loaded = Samtalens meldinger ble ikke lastet; ingenting er endret
app-sender-not-loaded = Avsenderens meldinger ble ikke lastet; ingenting er endret
app-all-inboxes = Alle innbokser
app-the-account = kontoen
app-undo = Angre
# { $error } is the reason, in English (from the mail store).
app-store-not-opened = E-postlageret kunne ikke åpnes: { $error }

## Rebuilding the search index, and the notice when the window closes (search.rs, background.rs)

app-index-rebuilding = Bygger søkeindeksen på nytt…
app-index-failed = Søkeindeksen kunne ikke bygges på nytt
app-index-messages = { $count ->
    [one] { $count } melding
   *[other] { $formatted } meldinger
}
app-index-rebuilt = Søkeindeksen er bygget på nytt: { $messages } på { $seconds } s
mailbox-account-number = Konto { $number }
app-background-title = Sealwax kjører videre
app-background-quit-key = Åpne Sealwax og trykk { $key } for å avslutte.
app-background-quit-menu = Åpne Sealwax og velg Avslutt i menyen for å avslutte.
# Note: "Quit" is the menu item's label in the app; check it matches the Norwegian main menu ("Avslutt").
app-background-body = E-posten synkroniseres videre, og du får fortsatt varsler om ny e-post mens vinduet er lukket. { $quit } For å avslutte når vinduet lukkes, sett enabled = false under [background] i config.toml.

## The main window: panes, buttons and empty states (window/mod.rs, window/empty.rs, window/tooltips.rs)

window-folders = Mapper
window-new = Ny
window-new-message = Ny melding
window-back-to-list = Tilbake til listen
window-page-messages = Meldinger
window-page-message = Melding
window-page-mail = E-post
window-tooltip-keys = { $label } ({ $keys })
empty-folder-title = Ingen meldinger
empty-folder-description = Meldinger i denne mappen vises her.
empty-add-account = Legg til en konto
empty-no-accounts-title = Ingen kontoer ennå
empty-no-accounts-body = Legg til din første konto. En adresse og et passord, eller Microsoft-pålogging, er alt du trenger.
empty-palette-hint = eller trykk { $keys } for alle kommandoer
empty-palette-hint-unbound = eller åpne kommandopaletten for alle kommandoer
empty-no-message-title = Ingen melding valgt
empty-no-message-body = Velg en melding i listen for å lese den her.
empty-batch-title = Ingen meldinger valgt
empty-batch-hint = Alle handlinger her gjelder alle sammen. Escape avslutter merkemodus.
empty-messages-selected = { $count ->
    [one] { $count } melding valgt
   *[other] { $count } meldinger valgt
}
empty-group-count = { $count ->
    [one] { $count } melding
   *[other] { $count } meldinger
}
empty-group-count-unread = { $count ->
    [one] { $count } melding, { $unread } ulest
   *[other] { $count } meldinger, { $unread } uleste
}
empty-group-hint = { $counted }. Alle handlinger her gjelder alle sammen; Enter viser dem.

## The banner above the window: problems with the keyring, the accounts and the network (window/banner.rs)

banner-no-keyring-title = Fant ingen nøkkelring
banner-no-keyring-body = Passord og pålogginger holdes i minnet til Sealwax avsluttes, så du må skrive dem inn igjen neste gang. Start en Secret Service, for eksempel gnome-keyring, for å beholde dem.
banner-certificate-title = Sealwax sluttet å koble til { $name }
banner-certificate-body = { $host } viser et sertifikat som ikke lenger kan bekreftes, og Sealwax logger aldri inn på en tjener det ikke kan bekrefte. Et nettverk som inspiserer sikre tilkoblinger kan forårsake dette: prøv et annet nettverk, og deretter Prøv igjen.
banner-sign-in-title = { $name } krever at du logger inn på nytt
banner-sign-in-browser-body = Microsoft avsluttet økten. Sealwax beholder e-posten din; ingenting synkroniseres før du logger inn.
banner-sign-in-password-body = Tjeneren godtar ikke lenger passordet Sealwax har. Sealwax beholder e-posten din; ingenting synkroniseres før du skriver det inn igjen.
banner-add-again-title = { $name } må legges til på nytt
banner-add-again-body = En tjener som er lagret for kontoen, er ikke en av Microsofts, og Sealwax bruker Microsoft-pålogging bare mot Microsofts tjenere, så det kobler ikke til der. Fjern kontoen (Fjern konto, i hovedmenyen) og legg den til på nytt.
# Note: "Remove Account" is a menu item name; check it matches the Norwegian command label.
banner-sending-off-title = Sending er slått av for { $name }
banner-sending-off-body = Microsoft 365 har slått av SMTP AUTH, som e-postprogrammer sender med, for denne postboksen eller organisasjonen, så meldingene dine venter i utboksen. Be administratoren i organisasjonen din om å slå det på for postboksen din; Sealwax prøver igjen av seg selv.
banner-quota-title = Postboksen til { $name } er full
banner-quota-body = Tjeneren har ikke plass til mer e-post: nye meldinger kan sprette tilbake, og endringer kan ikke lagres. Slett e-post du ikke trenger, eller be leverandøren din om mer plass.
banner-partial-title = Noen mapper i { $name } er ikke oppdatert
banner-partial-body = Sealwax kunne ikke synkronisere dem. De andre mappene virker fortsatt, og Sealwax prøver igjen av seg selv.
banner-uncertain-title = En melding kan ha blitt sendt
banner-sent-copy-title = En sendt melding er ikke i Sendt-mappen
banner-offline-title = Du er frakoblet
banner-offline-body = Sealwax viser e-posten den har, og synkroniserer igjen når nettverket er tilbake.
banner-offline-waiting-body = Sealwax viser e-posten den har, beholder endringene dine og sender dem når nettverket er tilbake.
banner-unreachable-one-title = Får ikke kontakt med e-posttjeneren din
banner-unreachable-title = Får ikke kontakt med e-posttjenerne dine
banner-unreachable-body = Sealwax viser e-posten den har og prøver igjen av seg selv. Sjekk tilkoblingen din, eller prøv et annet nettverk.
banner-unreachable-waiting-body = Sealwax viser e-posten den har, beholder endringene dine og prøver igjen av seg selv. Sjekk tilkoblingen din, eller prøv et annet nettverk.
banner-waiting = { $count } venter
banner-dismiss = Avvis
banner-details = Detaljer
banner-retry = Prøv igjen
banner-try-again = Prøv igjen
banner-sign-in = Logg inn
banner-type-password = Skriv passordet på nytt
banner-choose = Velg…
banner-open-file = Åpne fil
banner-more-sign-in = { $count ->
    [one] { $count } konto til trenger det også.
   *[other] { $count } kontoer til trenger det også.
}
banner-more-alike = { $count ->
    [one] { $count } konto til har samme problem.
   *[other] { $count } kontoer til har samme problem.
}
banner-more-problems = { $count ->
    [one] { $count } problem til venter etter dette.
   *[other] { $count } problemer til venter etter dette.
}
banner-body-more = { $body } { $more }

## The sidebar (window/sidebar.rs)

sidebar-status-synced = synkronisert
sidebar-status-syncing = synkroniserer…
sidebar-status-offline = frakoblet
sidebar-status-needs-sign-in = må logge inn
sidebar-status-bad-certificate = ugyldig sertifikat
sidebar-status-add-again = må legges til på nytt
sidebar-status-sending-off = sending av
sidebar-status-quota-full = postboks full
sidebar-status-partial = delvis synkronisert
# While Load Older Mail… runs (issue #59): { $percent } is how far it has come, 0 to 100.
sidebar-status-loading-older = eldre e-post { $percent } %
sidebar-summary-sign-in = pålogging kreves
sidebar-summary-add-again = må legges til på nytt
sidebar-summary-all-synced = alt synkronisert
sidebar-summary = { $accounts } · { $state }
sidebar-no-accounts = Ingen kontoer
sidebar-accounts = { $count ->
    [one] { $count } konto
   *[other] { $count } kontoer
}
sidebar-unread-accounts = { $unread } uleste · { $accounts }
sidebar-count-account = { $count } · { $account }
sidebar-all-inboxes = Alle innbokser
sidebar-count-drafts = { $count } utkast
sidebar-count-unread = { $count } uleste
sidebar-folder-count = { $name }, { $count }
sidebar-folder-unread-below = { $name }, { $count } uleste med undermapper
sidebar-rail-folder = { $folder } · { $account }
sidebar-account-label = { $name }, { $status }
sidebar-account-label-unread = { $name }, { $status }, { $unread } uleste
sidebar-why-nothing-unread = Ingenting her er ulest
sidebar-new-subfolder = Ny undermappe…
sidebar-open-config = Åpne config.toml
sidebar-searches = Søk
# Note: heading above saved searches; "Lagrede søk" may be clearer.
sidebar-saved-search = Lagret søk { $name }
sidebar-more-folders = Flere mapper
sidebar-more-folders-in = Flere mapper i { $account }

## The message list: date sections (list/sections.rs)

list-section-pinned = Festet
list-section-today = I dag
list-section-yesterday = I går
list-section-this-week = Denne uken
list-section-this-month = Denne måneden
list-section-older = Eldre

## The message list: rows, groups and suggestions (list/row.rs, list/groups.rs, list/suggestions.rs)

list-row-unread = Ulest
list-row-no-subject = uten emne
list-row-thread = { $count ->
    [one] { $count } meldinger
   *[other] { $count } meldinger
}
list-row-pinned-sender = festet avsender
list-row-starred = med stjerne
list-row-attachments = har vedlegg
list-row-selected = Valgt
list-pinned-sender = Festet avsender
list-pinned = Festet
list-no-subject = (uten emne)
list-groups-senders = Avsendere
list-groups-conversations = Samtaler
list-group-conversation-of = samtale med { $counted }
list-group-label = { $name }, { $key }, { $counted }, nyeste { $time }
list-group-label-pinned = { $name }, { $key }, { $counted }, nyeste { $time }, festet
list-group-count = { $count ->
    [one] { $count } melding
   *[other] { $count } meldinger
}
list-group-count-unread = { $count ->
    [one] { $count } melding, { $unread } ulest
   *[other] { $count } meldinger, { $unread } uleste
}
list-suggestions = Søkeforslag
list-suggestion-detail = { $count ->
    [one] { $address } · { $count } melding
   *[other] { $address } · { $count } meldinger
}

## The message list: search, chips, empty states and Group by (list/mod.rs)

list-search-placeholder = Søk — from: has:attachment is:unread
list-search-label = Søk i e-post
list-searching-all = Søker i alle mapper…
list-searching = Søker…
list-no-results = Ingen treff
list-results = { $count ->
    [one] { $count } treff
   *[other] { $count } treff
}
list-results-more = { $count }+ treff
list-results-everywhere = { $counted } i alle mapper
list-chip-all = Alle
list-chip-unread = Uleste
list-chip-starred = Med stjerne
list-chip-attachments = Vedlegg
list-scope-caption = Søk i
list-scope-all = Alle mapper
list-loading-older = Laster eldre meldinger…
list-empty-nothing-title = Ingen mappe
list-empty-nothing = Velg en mappe for å se meldingene i den.
list-empty-search = Ingen meldinger passer til søket.
list-empty-unread-title = Ingen uleste meldinger
list-empty-unread = Alt her er lest.
list-empty-starred-title = Ingen meldinger med stjerne
list-empty-starred = Meldinger med stjerne vises her.
list-empty-attachments-title = Ingen vedlegg
list-empty-attachments = Meldinger med vedlegg vises her.
# Note: the English reads oddly ("Conversations of messages here appear here"); I translated the evident intent.
list-empty-conversations = Samtaler med meldinger herfra vises her.
list-empty-senders = Avsendere av meldinger herfra vises her.
list-group-by = Grupper etter
list-group-none = Ikke grupper
list-group-conversation = Samtale
list-group-sender = Avsender
list-group-domain = Domene
list-group-tooltip-none = Grupper etter: én rad per melding
list-group-tooltip-conversation = Grupper etter: samtale
list-group-tooltip-sender = Grupper etter: avsender
list-group-tooltip-domain = Grupper etter: domene
list-capped-conversations = Bare de { $count } nyeste samtalene vises. Søk for å finne eldre e-post.
list-capped-domains = Bare de { $count } nyeste domenene vises. Søk for å finne eldre e-post.
list-capped-senders = Bare de { $count } nyeste avsenderne vises. Søk for å finne eldre e-post.


## The reading pane: the toolbar, the conversation and its message cards

reader-previous = Forrige melding
reader-next = Neste melding
reader-more = Mer
reader-position = { $number } av { $total }
reader-tooltip-keys = { $title } ({ $keys })
reader-tooltip-reason = { $named } — { $reason }

reader-no-subject = (Uten emne)
reader-details = Detaljer
reader-details-label = Detaljer
reader-details-from = Fra
reader-details-reply-to = Svar til
reader-details-to = Til
reader-details-cc = Kopi
reader-details-date = Dato
reader-details-list = Liste
reader-card-header-label = { $name }, { $date }, utvidet
reader-text-label = Meldingstekst
reader-body-label = Meldingsinnhold

reader-fold = { $count ->
    [one] { $count } tidligere melding
   *[other] { $count } tidligere meldinger
}
reader-fold-label = { $count ->
    [one] { $count } tidligere melding, skjult; vis den
   *[other] { $count } tidligere meldinger, skjult; vis dem
}
reader-conversation-size = { $count ->
    [one] { $count } melding
   *[other] { $count } meldinger
}
reader-conversation-label = Samtale, { $size }
reader-conversation-announce = Samtale, { $size }, { $expanded } utvidet
reader-row-label = { $sender }, { $time }, skjult
reader-row-label-unread = { $sender }, { $time }, ulest, skjult

reader-notice-gone = Denne meldingen finnes ikke lenger.
reader-notice-empty = Denne meldingen har ingen tekst.
reader-notice-not-downloaded = Resten av denne meldingen er ikke lastet ned ennå.
reader-downloading = Laster ned…
reader-retry = Prøv igjen
reader-try-again = Prøv igjen
reader-text-fallback = Denne meldingen vises som tekst: den formaterte visningen er ikke tilgjengelig.
reader-text-no-sandbox = Denne meldingen vises som tekst: i denne Flatpak-pakken kan ikke WebKit holde den formaterte visningen i en egen sandkasse, så Sealwax bruker den ikke.
# Note: "sandbox" translated as "sandkasse"; check the term.
reader-download-offline = Denne meldingen kunne ikke lastes ned: får ikke kontakt med e-posttjeneren.
reader-download-sign-in = Denne meldingen kunne ikke lastes ned: kontoen krever at du logger inn på nytt.
reader-download-gone = Denne meldingen finnes ikke lenger på tjeneren.
reader-download-store = Denne meldingen kunne ikke lagres på denne datamaskinen.
reader-download-keyring = Denne meldingen kunne ikke lastes ned: Sealwax fikk ikke lest kontoens passord eller pålogging fra nøkkelringen din. Hvis nøkkelringen er låst, lås den opp og prøv igjen.
reader-download-other = Denne meldingen kunne ikke lastes ned.

reader-reason-offline = får ikke kontakt med e-posttjeneren
reader-reason-sign-in = kontoen krever at du logger inn på nytt
reader-reason-gone = meldingen finnes ikke lenger på tjeneren
reader-reason-store = den kunne ikke leses på denne datamaskinen
reader-reason-keyring = kontoens passord eller pålogging kunne ikke leses fra nøkkelringen din
reader-reason-download = den kunne ikke lastes ned
reader-reason-not-downloaded = meldingen er ikke lastet ned ennå
reader-reason-unreadable = den kunne ikke leses fra meldingen
reader-reason-closed = meldingen er ikke lenger åpen

## Quoted text in a message

reader-quote-show = Vis sitert tekst
reader-quote-hide = Skjul sitert tekst

## A message attached to another message, opened in the reading pane

reader-attached-bar = Vedlagt melding · { $name }
reader-attached-label = Vedlagt melding
reader-attached-back = Tilbake
reader-attached-back-tooltip = Tilbake til meldingen den er vedlagt
reader-attached-too-deep = Den meldingen er for dypt nøstet til å åpnes her.

## Links in a message that go somewhere other than they say

reader-link-disguised-title = Lenkens adresse er skjult
reader-link-mismatch-title = Lenketeksten og målet er ulike
reader-link-shows = Den viser <b>{ $shown }</b>
reader-link-says = Teksten sier <b>{ $text }</b>
reader-link-shows-plain = Den viser { $shown }
reader-link-says-plain = Teksten sier { $text }
reader-link-opens = Åpner <b>{ $opens }</b>{ $path }
reader-link-announce = { $title }. { $said }. Åpner { $opens }{ $path }
reader-link-ask-heading = Åpne denne lenken?
reader-link-ask-mismatch = Lenkens tekst sier <b>{ $text }</b>, men den åpner <b>{ $target }</b>.
reader-link-ask-disguised = Lenkens adresse viser <b>{ $shown }</b> først, men den åpner <b>{ $target }</b>.
reader-link-open = Åpne

## The quick reply under a conversation

reader-quick-placeholder = Skriv et svar…
reader-quick-label = Hurtigsvar
reader-quick-reply = Svar
reader-quick-reply-to = Svar til { $name }
reader-quick-reply-to-others = { $rest ->
    [one] Svar til { $name } og { $rest } annen
   *[other] Svar til { $name } og { $rest } andre
}
reader-quick-expand = Utvid til hele skriveviduet
reader-quick-expand-keys = Utvid til hele skriveviduet med { $keys }
# Note: "full composer" translated as "skrivevinduet"; check the term used elsewhere.
reader-quick-send = Send
reader-quick-send-label = Send
reader-quick-send-tooltip = Send

reader-card-reply = Svar
reader-card-reply-all = Svar alle
reader-card-reply-sender = Svar til avsender
reader-card-forward = Videresend
reader-card-edit-draft = Rediger utkast
reader-unsubscribe = Meld av
reader-unsubscribe-tooltip = Forlat denne e-postlisten

## Pictures a message loads from the internet

remote-banner-label = Eksterne bilder
remote-banner-text = Bilder er skjult slik at avsenderen ikke kan se at du åpnet denne.
remote-show-images = Vis bilder
remote-always = Alltid for denne avsenderen
remote-no-sender = Denne meldingen har ingen avsenderadresse
remote-always-tooltip = Last inn bilder fra denne avsenderen uten å spørre, i alle meldinger
remote-sender-note-label = Eksterne bilder
remote-sender-note-text = Bilder fra denne avsenderen vises alltid.
remote-hide = Skjul
remote-hide-tooltip = Skjul bildene fra denne avsenderen igjen og spør først

## Attachments

attachment-download-all = Last ned alle
attachment-download-all-tooltip = Lagre alle vedlegg i en mappe
attachment-download-all-label = Last ned alle
attachment-size-estimate = omtrent { $size }
attachment-open = Åpne
attachment-save = Lagre
attachment-cancel = Avbryt
attachment-retry = Prøv igjen
attachment-open-named = Åpne { $name }
attachment-save-named = Lagre { $name }
attachment-cancel-named = Avbryt nedlasting av { $name }
attachment-retry-named = Prøv å laste ned { $name } igjen
attachment-label = { $name }, { $kind }, { $size }
attachment-danger-label = { $name }, { $kind }, { $size }, kan ikke åpnes: { $warning }
attachment-downloading = Laster ned…
attachment-danger-program = Sealwax åpner ikke denne filen: den kan kjøre programmer på datamaskinen din. Lagre den bare hvis du stoler på avsenderen.
attachment-danger-disguised = Sealwax åpner ikke denne filen: navnet skjuler hva slags fil det er. Lagre den bare hvis du stoler på avsenderen.
attachment-save-title = Lagre vedlegg
attachment-folder-title = Last ned alle vedlegg
attachment-saved = Lagret { $name }
attachment-save-failed = Kunne ikke lagre den: { $error }
attachment-not-a-message = Kunne ikke lese den som en melding. Lagre den for å se på den i et annet program.
attachment-copy-failed = Kunne ikke åpne den: den kunne ikke kopieres på denne datamaskinen.
attachment-download-failed = Kunne ikke laste den ned. { $reason }.
attachment-get-failed = Kunne ikke hente den. { $reason }.
# Note: { $reason } arrives as a Norwegian sentence starting with a capital and without a full stop (from the reader-reason-* style messages).
attachment-saved-none = Ingen vedlegg ble lagret
attachment-saved-all = { $saved ->
    [one] Lagret { $saved } vedlegg i { $place }
   *[other] Lagret { $saved } vedlegg i { $place }
}
attachment-saved-some = { $total ->
    [one] Lagret { $saved } av { $total } vedlegg i { $place }
   *[other] Lagret { $saved } av { $total } vedlegg i { $place }
}

## Encrypted and signed mail

protection-encrypted-smime = Denne meldingen er kryptert. Sealwax kan ikke lese S/MIME-krypterte meldinger ennå.
protection-encrypted-flatpak = Denne meldingen er kryptert. I Flatpak-pakken får ikke Sealwax tilgang til GnuPG-nøkkelringen din for å dekryptere den; Arch-pakken gjør det.
protection-encrypted-no-gnupg = Denne meldingen er kryptert. Installer GnuPG for å lese den: Sealwax dekrypterer med nøkkelringen din.
protection-encrypted-no-key = Denne meldingen er kryptert. Ingen av de hemmelige nøklene i GnuPG-nøkkelringen din kan åpne den.
protection-encrypted-failed = Denne meldingen er kryptert. GnuPG kunne ikke dekryptere den: passordfrasen ble avbrutt, eller meldingen er skadet.
protection-signed-opaque = Denne meldingen er signert på en måte Sealwax ikke kan åpne ennå, så teksten kan ikke vises.
protection-signed-not-checked = Signert · ikke kontrollert
protection-signed-smime-tooltip = Sealwax kan ikke kontrollere S/MIME-signaturer ennå
protection-signed-flatpak-tooltip = I Flatpak-pakken får ikke Sealwax tilgang til GnuPG-nøkkelringen din
protection-signed-no-gnupg-tooltip = Installer GnuPG for å kontrollere PGP-signaturer
protection-signed-partial-tooltip = Bare en del av denne meldingen er signert, så signaturen kontrolleres ikke
protection-signed-checked = Signert av { $signer } · kontrollert
protection-signed-checked-tooltip = Signaturen er gyldig, og GnuPG-nøkkelringen din garanterer for nøkkelen og for avsenderadressen på den
protection-signed-unverified = Signert av { $signer } · nøkkelen er ikke bekreftet
protection-signed-unverified-tooltip = Signaturen er gyldig, men GnuPG-nøkkelringen din garanterer ikke for nøkkelen, eller for avsenderadressen på den. Kontroller nøkkelens fingeravtrykk med avsenderen, og sertifiser den i GnuPG.
protection-signed-other = Signert av { $signer }, ikke av avsenderen
protection-signed-other-tooltip = Signaturen er gyldig, men nøkkelen tilhører ikke avsenderadressen
protection-signed-distrusted = Signert av { $signer } · en nøkkel du ikke stoler på
protection-signed-distrusted-tooltip = GnuPG-nøkkelringen din sier at denne nøkkelen ikke skal stoles på
protection-signed-bad = Signaturen stemmer ikke: meldingen kan ha blitt endret
protection-signed-bad-tooltip = GnuPG sier at innholdet ikke er det som ble signert
protection-signed-expired = Signert av { $signer } · utløpt
protection-signed-expired-tooltip = Nøkkelen eller signaturen har utløpt
protection-signed-revoked = Signert av { $signer } · nøkkelen er tilbakekalt
protection-signed-revoked-tooltip = Nøkkelens eier har tilbakekalt den: ikke stol på denne signaturen
protection-signed-missing-key = Signert · nøkkelen finnes ikke i nøkkelringen din
protection-signed-missing-key-tooltip = Importer nøkkelen { $key } til GnuPG for å kontrollere signaturen
protection-signed-error = Signert · kunne ikke kontrolleres
protection-signed-error-tooltip = GnuPG kunne ikke kontrollere denne signaturen
protection-decrypted = Kryptert · dekryptert med nøkkelen din
protection-decrypted-tooltip = Den dekrypterte teksten blir i minnet: den lagres ikke, søkes ikke i og siteres ikke i svar
protection-left-out-unsigned = Innhold utenfor den signerte delen vises ikke
protection-left-out-unencrypted = Tekst utenfor den krypterte delen vises ikke
protection-left-out-tooltip = Hvem som helst kan legge til ord rundt en signert eller kryptert tekst. Vis original viser hele meldingen
protection-note-label = { $text }. { $tooltip }.

## Print, Show Original and Save as .eml

export-no-subject = (Uten emne)
export-header-from = Fra
export-header-to = Til
export-header-cc = Kopi
export-header-date = Dato
export-print-failed = Kunne ikke skrive ut meldingen: { $error }.
export-print-store-closed = e-postlageret er ikke åpent
export-print-gone = den finnes ikke lenger her
export-print-no-filter = den formaterte visningen er ikke tilgjengelig
export-print-no-view = alle meldingsvisningene er i bruk
export-print-no-sandbox = WebKit kan ikke holde den i en egen sandkasse i denne Flatpak-pakken
export-print-layout = den lot seg ikke legge ut
export-print-header = toppteksten lot seg ikke legge til
export-print-refused = skriveren avviste den
export-print-not-downloaded = Resten av denne meldingen er ikke lastet ned ennå.
export-original-title = Originalmelding
export-original-text-label = Originalmelding
export-original-reading = Leser meldingen …
export-original-downloading = Laster ned originalmeldingen fra tjeneren …
export-original-failed = Originalen kunne ikke vises: { $reason }.
export-original-retry = Prøv igjen
export-original-save = Lagre som .eml …
export-original-save-tooltip = Lagre meldingen slik tjeneren har den
export-original-save-rest = Lagre som .eml …
export-original-cut = Viser de første { $shown } av { $total }. Lagre som .eml for å lese alt.
export-save-title = Lagre melding
export-save-downloading = Laster ned meldingen fra tjeneren …
export-save-done = Lagret { $name }
export-save-failed-reason = Kunne ikke lagre meldingen: { $reason }.
export-save-failed = Kunne ikke lagre meldingen: { $error }

## Open With: handing a message to another program

open-with-title = Åpne med { $name }
open-with-downloading = Laster ned meldingen fra tjeneren …
open-with-not-started = { $title } startet ikke: { $reason }.
open-with-write-failed = meldingen kunne ikke skrives til en fil ({ $error })
open-with-not-found = Sealwax finner ikke programmet «{ $program }»; oppgi hele stien hvis det ikke ligger i PATH
open-with-denied = «{ $program }» kan ikke kjøres; sjekk at det er et program og at det er kjørbart
open-with-start-failed = «{ $program }» kunne ikke startes ({ $error })

## Unsubscribe

unsubscribe-why-select = Velg en melding
unsubscribe-why-conversation-no-link = Denne samtalen har ingen avmeldingslenke
unsubscribe-why-conversation-not-loaded = Samtalens e-post er ikke lastet
unsubscribe-why-sender-no-link = E-posten fra denne avsenderen har ingen avmeldingslenke
unsubscribe-why-sender-not-loaded = Avsenderens e-post er ikke lastet
unsubscribe-why-selected-no-link = De valgte meldingene har ingen avmeldingslenke
unsubscribe-why-selected-not-loaded = Noen av de valgte meldingene er ikke lastet

unsubscribe-heading-one = Melde av { $name }?
unsubscribe-heading-many = { $count ->
    [one] Melde av { $count } avsender?
   *[other] Melde av { $count } avsendere?
}
unsubscribe-body-offer = Sealwax kontakter avsenderen først når du velger Meld av.
unsubscribe-body = Sealwax kontakter hver avsender først når du velger Meld av. E-post du allerede har, blir liggende der den er.
unsubscribe-confirm = Meld av
unsubscribe-how-one-click = Ett klikk: Sealwax gir beskjed til { $host }
unsubscribe-how-mail = Med e-post til { $address }, fra { $sender }
unsubscribe-how-web = På { $host } sin side, i nettleseren din
unsubscribe-how-none = Ingen måte å melde av på som Sealwax kan bruke
unsubscribe-host-fallback = avsenderen
unsubscribe-mail-subject = Emne: { $subject }
unsubscribe-mail-text = Tekst: { $text }
unsubscribe-row-done = Meldt av { $day }. { $how }
unsubscribe-open-page = Åpne siden
unsubscribe-then-title = { $count ->
    [one] Meldingen deres her
   *[other] De { $count } meldingene deres her
}
unsubscribe-then-keep = Behold
unsubscribe-then-archive = Arkiver
unsubscribe-then-delete = Slett
unsubscribe-toast-one = Meldt av
unsubscribe-toast-many = { $count ->
    [one] Meldt av { $count } avsender
   *[other] Meldt av { $count } avsendere
}
unsubscribe-toast-failed = Ikke meldt av: det gikk ikke gjennom. Prøv igjen senere.
unsubscribe-toast-some = Meldt av { $done }; { $failed } gikk ikke gjennom. Prøv dem igjen senere.

## The composer card: header, fields, toolbar and footer (app/src/composer/card.rs)

composer-new-message = Ny melding
composer-title-reply = Svar
composer-title-reply-all = Svar alle
composer-title-forward = Videresend
composer-title-draft = Utkast
composer-from = Fra
composer-senders = Avsendere
composer-send-from = Send fra
composer-minimize = Minimer
composer-restore = Gjenopprett
composer-expand = Utvid
composer-shrink = Krymp
composer-save-and-close = Lagre og lukk
composer-field-to = Til
composer-field-cc = Kopi
composer-field-bcc = Blindkopi
composer-field-to-recipients = Mottakere (Til)
composer-field-cc-recipients = Mottakere (kopi)
composer-field-bcc-recipients = Mottakere (blindkopi)
composer-subject = Emne
composer-style-paragraph = Avsnitt
composer-style-heading-1 = Overskrift 1
composer-style-heading-2 = Overskrift 2
composer-style-heading-3 = Overskrift 3
composer-style-preformatted = Forhåndsformatert
composer-paragraph-style = Avsnittsstil
composer-undo = Angre
composer-send = Send
composer-getting-message = Henter meldingen …
composer-unsafe-filter = Skrivevinduet kan ikke åpnes trygt: innholdsfilteret ble ikke kompilert.
composer-unsafe-sandbox = Skrivevinduet kan ikke åpnes trygt: i denne Flatpak-en kan ikke WebKit holde det i en egen sandkasse.
composer-draft-saved = Utkast lagret { $time }
composer-draft-not-saved = Utkast ikke lagret
composer-unsaved-heading = Utkastet ble ikke lagret
composer-unsaved-body = Sealwax kunne ikke lagre det du skrev. Det finnes bare her, så dette blir stående åpent.
composer-unsaved-stay = Fortsett å skrive
composer-unsaved-retry = Prøv igjen
composer-unsaved-close = Lukk likevel
composer-unsaved-quit = Avslutt likevel
composer-saving-heading = Lagrer fortsatt
composer-saving-body = Et utkast lagres fortsatt, eller en fil er fortsatt på vei inn i det.
composer-saving-stay = Hold åpent
composer-too-large-warning = For stor til å sendes: { $size } med vedlegg; tjeneren til denne kontoen tar høyst { $limit }
composer-lacking-heading = Noen filer kunne ikke tas med
composer-lacking-body =
    { $names }

    { $count ->
        [one] Videresende uten denne filen? For å få den med, videresend meldingen på nytt når Sealwax er tilkoblet.
       *[other] Videresende uten disse filene? For å få dem med, videresend meldingen på nytt når Sealwax er tilkoblet.
    }
composer-lacking-cancel = Avbryt
composer-lacking-forward = Videresend uten filer
# In the composer's footer, on a draft that came from a restored backup.
composer-restored-warning = Denne ventet på å bli sendt da sikkerhetskopien ble laget. Den andre datamaskinen kan ha sendt den siden.

## Toasts and errors in the composer

composer-attach-failed = Kunne ikke legge ved { $name }
composer-attachments-store-closed = Vedlegg kan ikke legges til før e-postlageret er åpent
composer-images-store-closed = Bilder kan ikke legges til før e-postlageret er åpent
composer-key-store-closed = Nøkkelen din kan ikke legges ved før e-postlageret er åpent
composer-image-failed = Kunne ikke legge til bildet
composer-editor-stopped = Editoren stoppet; utkastet slik det sist ble lagret, er beholdt
composer-not-sent-stopped = Ikke sendt: editoren stoppet, så de siste ordene kan mangle. Lukk denne og åpne den fra Utkast igjen.
composer-not-sent-not-ready = Ikke sendt: editoren er ikke klar. Prøv igjen om et øyeblikk.
composer-signature-failed-plain = HTML-signaturen kan ikke brukes: { $why }; den vanlige brukes
composer-signature-failed-none = HTML-signaturen kan ikke brukes: { $why }; meldingen har ingen
composer-fix-address = Rett eller fjern adressen som er merket med rødt først
composer-add-recipient = Legg til en mottaker først
composer-wait-attachments = Vent til vedleggene er lagt til
composer-from-unsendable = Ikke sendt: Sealwax kan ikke sende fra denne Fra-adressen ennå (før @ kan den bare ha engelske bokstaver, sifre og tegn som . _ + -)
composer-not-sent-too-large = Ikke sendt: { $size } er mer enn tjeneren til denne kontoen tar ({ $limit })
composer-discard-failed = Utkastet kunne ikke forkastes

## Dialogs of the composer

composer-attach-files = Legg ved filer
composer-pick-key-heading = Hvilken nøkkel for { $address }?
composer-pick-key-body = GnuPG-nøkkelringen din har mer enn én nøkkel for denne adressen, og har ikke verifisert noen av dem. Sjekk fingeravtrykket med mottakeren før du velger.
composer-pick-key-use = Bruk denne nøkkelen
composer-discard-heading = Forkaste dette utkastet?
composer-discard-body = Meldingen og vedleggene slettes.
composer-discard-confirm = Forkast
composer-link-insert = Sett inn lenke
composer-link-edit = Rediger lenke
composer-link-body = En nettadresse (http eller https) eller en e-postadresse (mailto:).
composer-link-address = Lenkeadresse
composer-link-remove = Fjern lenke
composer-link-apply = Bruk

## Recipient chips and suggestions (app/src/composer/recipients.rs)

composer-chip-remove = Fjern { $name }
composer-chip-invalid = { $address }: ikke en gyldig adresse
composer-suggestion-detail = { $address } · { $count ->
        [one] { $count } melding
       *[other] { $count } meldinger
    }

## Attachments (app/src/composer/attachments.rs)

composer-attachment-adding = Legger til …
composer-attachment-remove = Fjern vedlegg
composer-attachment-remove-named = Fjern { $name }

## The message body (app/src/composer/editor.rs)

composer-body = Meldingstekst

## Errors from the composer's mail store (app/src/composer/store_backend.rs), shown in the card

composer-error-quitting = Sealwax avslutter
composer-error-store-closed = E-postlageret er ikke åpent.
composer-error-no-account = Det finnes ingen konto å sende fra. Legg til en først.
composer-error-message-unreadable = Meldingen kunne ikke leses.
composer-error-message-gone = Meldingen finnes ikke lenger.
composer-error-folder-gone = Meldingens mappe finnes ikke lenger.
composer-error-draft-unsaved = Utkastet kunne ikke lagres.
composer-error-download-failed = Meldingen kunne ikke lastes ned. Prøv igjen når Sealwax er tilkoblet.
composer-error-files-unsaved = Filene i meldingen kunne ikke lagres på denne datamaskinen. Se etter at disken ikke er full, og prøv igjen.
composer-error-no-forward = Ingen melding å videresende.
composer-error-draft-unreadable = Utkastet kunne ikke leses.
composer-error-draft-gone = Dette utkastet finnes ikke lenger: det ble sendt eller forkastet.
composer-error-draft-sending = Denne meldingen sendes nå; Angre i hovedvinduet tar den tilbake.
composer-error-attach-message = Meldingen kunne ikke legges ved.
composer-error-not-a-draft = Denne meldingen er ikke et utkast Sealwax kan åpne.
composer-error-send-unsaved = Utkastet kunne ikke lagres, så det ble ikke sendt.
composer-error-send-not-allowed = Dette utkastet kan ikke sendes: det sendes nå, eller finnes ikke lenger.
composer-error-queue-failed = Meldingen kunne ikke settes i kø.
composer-error-no-server = Ikke sendt: denne kontoen har ingen e-posttjener å sende fra.
composer-error-already-sending = Denne meldingen sendes allerede.
composer-signature-store-closed = e-postlageret er ikke åpent ennå
composer-signature-images-failed = bildene lot seg ikke lagre
composer-signature-store-failed = den lot seg ikke lagre
composer-signature-file-failed = filen kunne ikke leses
composer-signature-needs-store = HTML-signaturer trenger e-postlageret

composer-save-store-closed = e-postlageret er ikke åpent
composer-save-store-failed = lageret feilet
composer-save-being-sent = utkastet sendes nå
composer-save-gone = utkastet finnes ikke lenger

## Sending a quick reply (app/src/compose_actions.rs)

compose-quick-not-sent = Svaret ble ikke sendt. { $why }
compose-quick-choose-key = En mottaker har flere nøkler: åpne svaret i skrivevinduet for å velge en.
compose-quick-pgp-problem = { $problem }.

## Sending, Undo and sends of uncertain outcome (app/src/outbox.rs)

outbox-queued = Melding satt i kø
outbox-sent = Melding sendt
outbox-undone = Sendingen er angret
outbox-undone-quick = Sendingen er angret: svaret ligger igjen under samtalen
outbox-undo = Angre
outbox-open = Åpne
outbox-too-late-sent = For sent å angre: meldingen er sendt
outbox-too-late-uncertain = For sent å angre: meldingen kan ha blitt sendt
outbox-too-late-sending = For sent å angre: meldingen sendes nå
outbox-not-queued = Meldingen ventet ikke på å bli sendt
outbox-undo-failed = Sendingen kunne ikke angres
outbox-record-failed = Sealwax kunne ikke registrere svaret ditt
outbox-already-dealt = Den meldingen er allerede håndtert
outbox-sending-again = Sender den på nytt
outbox-filed-as-sent = Arkivert som sendt
outbox-failed = Meldingen din ble ikke sendt: { $why }. Den ligger tilbake i utkastene dine.
outbox-failed-plain = Meldingen din ble ikke sendt. Den ligger tilbake i utkastene dine.
outbox-why-refused-recipients = tjeneren avviste { $count ->
        [one] { $count } mottaker
       *[other] { $count } mottakere
    }
outbox-why-too-large-limit = den er større enn tjeneren tar ({ $limit })
outbox-why-too-large = den er større enn tjeneren tar
outbox-why-refused = tjeneren avviste den
outbox-why-sign-in = kontoen krever at du logger inn på nytt
outbox-why-offline = e-posttjeneren kan ikke nås
outbox-why-interrupted = Sealwax stoppet mens den ble klargjort
outbox-why-no-gnupg = GnuPG er ikke tilgjengelig for å signere eller kryptere den
outbox-why-own-key-missing = du har ingen nøkkel for adressen den sendes fra
outbox-why-own-key-unusable = nøkkelen din for adressen den sendes fra kan ikke signere eller kryptere
outbox-why-own-key-several = du har flere nøkler for adressen den sendes fra; angi én som pgp_key i accounts.toml
outbox-why-missing-keys = { $count ->
        [one] { $count } mottaker har ingen nøkkel å kryptere til
       *[other] { $count } mottakere har ingen nøkkel å kryptere til
    }
outbox-why-choose-key = en mottakers nøkkel må velges
outbox-why-protect-failed = den lot seg ikke signere eller kryptere; passordfrasen kan ha blitt avbrutt

## The question about a send that may have gone out (banner and dialog)

outbox-decide-heading = Ble meldingen sendt?
outbox-decide-later = Senere
outbox-answer-back-to-drafts = Tilbake til utkast
outbox-answer-was-sent = Den ble sendt
outbox-answer-send-again = Send på nytt
outbox-cause-stopped = Sealwax stoppet mens { $what } ble sendt, så tjeneren kan ha den.
outbox-cause-no-reply = Tjeneren svarte ikke da Sealwax sendte { $what }, så den kan ha den.
outbox-cause-unreadable-reply = Sealwax kunne ikke lese tjenerens svar på { $what }, så den vet ikke om tjeneren tok imot den.
outbox-cause-unknown = Sealwax kunne ikke bekrefte at { $what } ble sendt.
# The send came from a backup that was restored on this computer.
outbox-cause-restored = { $what } ventet på å bli sendt da sikkerhetskopien ble laget, så den andre datamaskinen kan ha sendt den siden.
outbox-banner = { $cause } Se i Sendt-mappen din, eller spør en mottaker, før du sender den på nytt.
outbox-decide-body =
    { $cause } Se i Sendt-mappen din, eller spør en mottaker.

    Send på nytt sender den samme meldingen, som mottakerne da kan få to ganger. Den ble sendt arkiverer den som sendt. Tilbake til utkast åpner den, slik at du kan endre eller sende den senere.
# Note: { $what } is substituted into the sentences above ("mens { $what } ble sendt"); check that the three outbox-described-* and outbox-subject-* forms read well there, e.g. «Kvartalsrapport» fra Jobb (i dag kl. 14:32).
outbox-subject-quoted = «{ $subject }»
outbox-subject-none = en melding uten emne
outbox-described-account-when = { $subject } fra { $account } ({ $when })
outbox-described-account = { $subject } fra { $account }
outbox-described-when = { $subject } ({ $when })
outbox-when-today = i dag kl. { $clock }
outbox-when-yesterday = i går kl. { $clock }
outbox-when-day = { $day } kl. { $clock }

## En sendt melding uten kopi i Sendt-mappen (banner og dialog)

outbox-copy-no-folder = { $what } ble sendt, men kontoen har ingen Sendt-mappe å ha en kopi i.
outbox-copy-quota = { $what } ble sendt, men postboksen er for full til en kopi.
outbox-copy-refused = { $what } ble sendt, men tjeneren tar ikke imot en kopi.
outbox-copy-unreadable = { $what } ble sendt, men kopien på denne datamaskinen kan ikke leses.
outbox-copy-delayed = { $what } ble sendt, men kopien er ikke lagret i Sendt-mappen ennå.
outbox-copy-banner = { $cause } Sealwax fortsetter å prøve.
outbox-copy-heading = Hva med denne sendte meldingen?
outbox-copy-body =
    { $cause } Mottakerne merker ikke noe til dette. Sealwax beholder meldingen og prøver igjen hver halvtime.

    Prøv å lagre igjen gjør det nå. Det lagrer bare kopien og sender ikke meldingen på nytt. Lagre til fil … legger en kopi der du velger. Ikke behold sletter meldingen fra denne datamaskinen, og det finnes kanskje ingen annen kopi.
outbox-copy-try-again = Prøv å lagre igjen
outbox-copy-save = Lagre til fil …
outbox-copy-discard = Ikke behold
outbox-copy-position = Melding { $at } av { $count }
outbox-copy-next = Neste melding

## Rules: a rule in one line, and the toasts and banner words of Apply Rules, Always Junk and Never Junk (app/src/rules/text.rs)

rules-condition-field = { $field } { $operator } { $value }
rules-condition-size-over = Størrelse over { $size }
rules-condition-size-under = Størrelse under { $size }
rules-size-bytes = { $amount } byte
rules-size-kb = { $amount } KB
rules-size-mb = { $amount } MB
rules-folder-missing = { $name } (mangler)

rules-field-from = Fra
rules-field-to = Til
rules-field-cc = Kopi
rules-field-to-or-cc = Til eller kopi
rules-field-subject = Emne
rules-field-list-id = List-Id
rules-field-reply-to = Reply-To
rules-field-header = En topptekst …
rules-field-size = Størrelse

# Note: operators are shown after the field in one line ("Fra inneholder kari@example.test"); check they read well in all fields, including "Størrelse".
rules-operator-contains = inneholder
rules-operator-not-contains = inneholder ikke
rules-operator-is = er
rules-operator-is-not = er ikke
rules-operator-begins-with = begynner med
rules-operator-ends-with = slutter med
rules-operator-matches = samsvarer med

rules-action-move-to = Flytt til { $folder }
rules-action-copy-to = Kopier til { $folder }
rules-action-mark-read = Merk som lest
rules-action-star = Stjernemerk
rules-action-junk = Flytt til søppelpost
rules-action-not-junk = Ikke søppelpost
rules-action-delete = Slett
rules-action-stop = Stopp

rules-join-and = { $left } og { $right }
rules-join-or = { $left } eller { $right }
rules-join-actions = { $left }, { $right }
rules-summary = { $conditions } → { $actions }
rules-summary-every-message = Alle meldinger
rules-summary-nothing = ingenting
rules-unnamed = Regel uten navn

rules-script-error = Linje { $line }, kolonne { $column }: { $message }
rules-problem-file = Regelfilen kan ikke leses: den må være UTF-8-tekst på høyst 1 MiB
rules-problem-store = E-postlageret kunne ikke leses
rules-failed-title = Regler i { $account } kan ikke kjøres
rules-failed-body = { $problem }. Ingen regler kjøres før regelfilen er rettet.

rules-applying = Bruker reglene på { $folder } …
rules-applied-none = Ingen regel samsvarte i { $folder }
rules-applied-changed = { $count ->
    [one] Reglene endret 1 melding i { $folder }
   *[other] Reglene endret { $count } meldinger i { $folder }
}
rules-applied-failed = Reglene ble ikke kjørt. { $problem }

rules-rule-applying = Bruker «{ $name }» på { $folder } …
rules-rule-applied-none = Ingen melding i { $folder } samsvarer med «{ $name }»
rules-rule-applied-moved = { $count ->
    [one] Flyttet 1 melding fra { $folder } til { $to }
   *[other] Flyttet { $count } meldinger fra { $folder } til { $to }
}
rules-rule-applied-changed = { $count ->
    [one] «{ $name }» endret 1 melding i { $folder }
   *[other] «{ $name }» endret { $count } meldinger i { $folder }
}
rules-rule-applied-failed = «{ $name }» ble ikke kjørt. { $problem }
rules-moved-to-junk = Søppelpost
rules-moved-to-trash = Papirkurv

rules-listed-always = E-post fra { $address } havner i søppelpost fra nå av
rules-listed-always-already = E-post fra { $address } havner allerede i søppelpost
rules-listed-never = E-post fra { $address } holdes utenfor søppelpost fra nå av
rules-listed-never-already = E-post fra { $address } holdes allerede utenfor søppelpost
rules-always-junk-from = Alltid søppelpost for meldinger fra { $address }
rules-always-junk-from-sender = Alltid søppelpost for meldinger fra avsenderen
rules-never-junk-from = Aldri søppelpost for meldinger fra { $address }
rules-never-junk-from-sender = Aldri søppelpost for meldinger fra avsenderen
rules-dialog-title = Regler for { $account }

## The Rules dialog (app/src/rules/dialog.rs)

rules-dialog-rules = Regler
rules-dialog-always-junk = Alltid søppelpost
rules-dialog-always-junk-description = E-post fra disse avsenderne havner i søppelpost.
rules-dialog-never-junk = Aldri søppelpost
rules-dialog-never-junk-description = E-post fra disse avsenderne som havner i søppelpost, flyttes tilbake til innboksen.
rules-dialog-rules-file = Regelfil
rules-dialog-rules-list = Regler
rules-dialog-always-junk-list = Alltid søppelpost
rules-dialog-never-junk-list = Aldri søppelpost
rules-dialog-apply-list = Bruk regler
rules-dialog-new-rule = Ny regel
rules-dialog-edit-rule = Rediger regel
rules-dialog-unreadable-title = Regelfilen kan ikke leses
rules-dialog-unreadable-description = { $why }. Rett det i filen, eller fjern filen for å begynne på nytt.
rules-dialog-hand-edited-title = Redigert for hånd
rules-dialog-hand-edited-description = Deler av regelfilen er Sieve skrevet for hånd. De kjøres som skrevet, på sin plass blant reglene; endre dem i filen.
rules-dialog-open-file = Åpne filen
rules-dialog-apply-title = Bruk på mappe …
rules-dialog-apply-subtitle = Kjør disse reglene nå på meldingene i en mappe
rules-dialog-empty-title = Ingen regler ennå
rules-dialog-empty-subtitle = Ny regel legger til én; Lag regel fra melding i en melding sin meny fyller ut én ut fra den.
rules-dialog-hand-written-title = Skrevet for hånd
rules-dialog-hand-written-lines = { $count ->
    [one] 1 linje med Sieve som denne dialogen ikke viser
   *[other] { $count } linjer med Sieve som denne dialogen ikke viser
}
rules-dialog-on-or-off = På eller av
rules-dialog-move-up = Flytt opp
rules-dialog-move-down = Flytt ned
rules-dialog-edit = Rediger
rules-dialog-delete = Slett
rules-dialog-whole-domain = Alle adresser på dette domenet
rules-dialog-remove = Fjern
rules-dialog-remove-sender = Fjern { $sender }
rules-dialog-add-sender = Legg til en adresse eller et domene
rules-dialog-not-added = { $typed } er ikke en adresse eller et domene, eller står allerede på listen
rules-dialog-deleted = Slettet «{ $name }»
rules-dialog-undo = Angre
rules-dialog-folders = Mapper
rules-dialog-apply-page-title = Bruk regler på en mappe
rules-dialog-apply-caption = Reglene kjøres på hver melding i mappen, som om den nettopp var kommet dit.
rules-dialog-changed-outside = Regelfilen ble endret utenfor Sealwax; den vises slik den er nå
rules-dialog-save-failed = Reglene kunne ikke lagres
rules-dialog-back = Tilbake

## The rule editor (app/src/rules/editor.rs, draft.rs)

rules-editor-name = Navn
rules-editor-conditions = Vilkår
rules-editor-actions = Handlinger
# Note: the sentence "If [all] of the following:" is three pieces around a menu; Norwegian word order ("Hvis [alle] av følgende:") works the same, but check it reads well.
rules-editor-if = Hvis
rules-editor-all = alle
rules-editor-any = noen
rules-editor-of-the-following = av følgende:
rules-editor-all-or-any = Alle eller noen
rules-editor-every = Ingen vilkår: regelen gjelder alle meldinger.
rules-editor-save = Lagre
rules-editor-add-condition = Legg til vilkår
rules-editor-add-action = Legg til handling
rules-editor-field = Felt
rules-editor-header-name = Navn på topptekst
rules-editor-operator = Operator
rules-editor-value = Verdi
rules-editor-over-or-under = Over eller under
rules-editor-is-over = er over
rules-editor-is-under = er under
rules-editor-size = Størrelse
rules-editor-unit = Enhet
rules-editor-remove-condition = Fjern vilkår
rules-unit-bytes = byte
rules-unit-kb = KB
rules-unit-mb = MB
rules-editor-action = Handling
rules-editor-folder = Mappe
rules-editor-remove-action = Fjern handling
rules-editor-no-folder = Velg en mappe
rules-choice-move-to = Flytt til mappe
rules-choice-copy-to = Kopier til mappe
rules-choice-mark-read = Merk som lest
rules-choice-star = Stjernemerk
rules-choice-junk = Flytt til søppelpost
rules-choice-not-junk = Ikke søppelpost
rules-choice-delete = Slett
rules-choice-stop = Stopp behandling av flere regler
rules-problem-no-action = Legg til en handling
rules-problem-no-folder = Velg en mappe for hver flytting og kopiering
rules-problem-no-header-name = Skriv navnet på toppteksten
rules-problem-bad-header-name = Navnet på en topptekst kan ikke inneholde mellomrom, kolon eller aksenttegn
rules-problem-no-value = Skriv en verdi for hvert vilkår
rules-problem-bad-size = Skriv størrelsen som et helt tall

## Rules in the window (app/src/rules/mod.rs)

rules-why-closing = Sealwax lukkes
rules-why-choose-folder = Velg én mappe
rules-why-folder-gone = Mappen finnes ikke lenger
rules-why-no-messages = Denne mappen har ingen meldinger
rules-why-only-set-up = Bare kontoer satt opp i Sealwax har regler
rules-why-no-list = Det finnes ingen meldingsliste
rules-why-select = Velg en melding
rules-why-not-loaded = Noen av de valgte meldingene er ikke lastet
rules-why-no-sender = Meldingen har ingen avsenderadresse
rules-why-many-senders = Meldingene er fra mer enn én avsender
rules-why-many-accounts = Meldingene ligger i mer enn én konto
rules-why-no-account = Ingen konto har regler
rules-why-no-junk = Kontoen har ingen søppelpostmappe
rules-why-no-inbox = Kontoen har ingen innboks
rules-why-not-rules = Ikke en regelkommando
rules-not-listed-unreadable = { $address } ble ikke lagt på listen: regelfilen kan ikke leses
rules-not-listed-changed = { $address } ble ikke lagt på listen: regelfilen ble endret i mellomtiden
rules-not-listed-unsaved = { $address } ble ikke lagt på listen: regelfilen kunne ikke lagres
rules-open-file = Åpne filen
rules-undo = Angre
rules-undone = Angret
rules-undo-failed = Regelfilen kunne ikke endres tilbake
rules-no-engine = Ikke koblet til e-postmotoren
rules-open-failed = Kunne ikke åpne regelfilen: { $why }
rules-rename-not-followed = Regler som arkiverer til «{ $folder }» bruker fortsatt det gamle navnet: regelfilen kan ikke endres

## Keyboard shortcut file problems (ui-model/src/keymap.rs): shown when keys.toml has mistakes

# What can't take a key. Used in "never reaches Sealwax: { $by } takes it".
# Note: the phrase "{ $by } takes it" is built from these; check it reads naturally with "tar den" or similar in keymap-fault-grabbed.
keymap-grabber-input-method = fcitx5s bytte av inndatametode
keymap-grabber-unicode-entry = fcitx5s Unicode-inntasting
keymap-grabber-preedit = fcitx5s innebygde forhåndsvisning av tekst
keymap-grabber-system = systemet
keymap-grabber-window-switching = vindusbytte
keymap-grabber-screenshot = Omarchys skjermbilde
keymap-grabber-screen-recording = Omarchys skjermopptak
keymap-grabber-virtual-terminals = bytte av virtuelle terminaler
# The keyboard layouts the checks know.
keymap-layout-us = US
keymap-layout-norwegian = norsk
# One layout, or two: "on the US layout", "on the US and Norwegian layouts".
# Note: "på US-oppsettet" / "på US- og norsk oppsett" needs a gender-neutral phrase; check the sentence these fill.
keymap-layouts-one = { $name }-oppsettet
keymap-layouts-two = { $first }- og { $second }-oppsettene

# What is wrong with one key. { $key } is the key as the user wrote it in keys.toml, in
# quotes; { $layout } is a layout's name.
keymap-fault-super = «{ $key }» bruker Super, som tilhører Hyprland
# Note: { $layout } is substituted as "US-oppsettet"/"norsk" etc.; "på { $layout }" may need a different form.
keymap-fault-altgr = «{ $key }» krever AltGr på { $layout }; velg en tast som både det amerikanske og det norske oppsettet skriver uten den
keymap-fault-missing = «{ $key }» finnes ikke på { $layout }
keymap-fault-shifted-symbol = «{ $key }» legger Shift til et siffer eller et symbol, noe som skriver et annet symbol; skriv selve symbolet, for eksempel question for ?
keymap-fault-one-key-in-composer = «{ $key }» har ikke Ctrl eller Alt; skriveren beholder bokstavene sine, så tastene der må ha Ctrl eller Alt (F-taster er unntaket)
keymap-fault-grabbed = «{ $key }» når aldri Sealwax: { $by } tar den
keymap-fault-focus-key = «{ $key }» flytter tastaturfokuset eller åpner en meny
keymap-fault-text-key = «{ $key }» er en egen tast for tekstfelt eller for meldingsskriveren, og en tast med Ctrl for en kommando som virker overalt ville tatt den fra dem

# A mistake in keys.toml. { $name } is an action's name in keys.toml; { $written } is a key as
# written.
# { $hint } is empty, or a suggestion that starts with "; ".
keymap-unknown-action = ukjent handling { $name }{ $hint }
keymap-hint-without-group = ; skriv den uten gruppen, som { $name }
keymap-not-a-list = { $name } tar en liste med taster i klammer, slik: { $name } = ["<Control>k"]
# { $found } is what was there instead, with its article: "an integer".
# Note: { $found } comes with an English article ("an integer") from code; its Norwegian form needs the code side translated too.
keymap-not-a-string = en tast er en tekststreng i anførselstegn, som "e" eller "<Control>e", ikke { $found }
keymap-not-a-key = «{ $written }» er ikke en tast; taster ser slik ut: e, <Shift>i, <Control>r, F5 eller g i
keymap-too-many-keys = «{ $written }» har flere enn to taster; en sekvens er to, som g i
keymap-listed-twice = «{ $written }» er oppført to ganger for { $name }
# { $owner } is a command's title; { $line } is a line number.
keymap-taken-line = «{ $written }» er også gitt til { $owner } på linje { $line }
keymap-taken-list-key = «{ $written }» er meldingslistens egen tast for { $title }; velg en annen tast
keymap-taken = «{ $written }» er allerede tasten til { $owner } ({ $name }); fjern den først med { $name } = []
keymap-prefix-starts-with = «{ $written }» begynner med { $first }, som er tasten til { $owner } ({ $name }); en tast kan ikke også begynne en sekvens
keymap-prefix-sequence = «{ $written }» begynner sekvensen { $sequence } til { $owner } ({ $name }); velg en annen tast
keymap-only-f-keys = { $name } ville bare hatt F-taster, som mange tastaturer sender som mediataster med mindre Fn holdes nede; legg til en tast uten
# { $layouts } is "US layout" or "US and Norwegian layouts".
keymap-no-unshifted = alle tastene til { $name } trenger Shift for symbolet sitt på { $layouts }; legg til en som ikke gjør det, for eksempel en bokstav eller en tast med Ctrl

# The same mistakes when keys.toml can't say where they are. { $action } is an action's name;
# { $problem } is a sentence from the list above.
keymap-problem-key = { $action }: { $problem }
keymap-problem-taken = { $action }: «{ $key }» er også { $other }
keymap-problem-taken-list = { $action }: «{ $key }» er også listens egen tast for { $other }
keymap-problem-prefix = { $action }: «{ $key }» og «{ $other_key }» til { $other } begynner på samme måte
keymap-problem-only-f-keys = { $action } har bare F-taster
keymap-problem-no-unshifted = { $action } har ingen tast uten Shift på { $layouts }

## Search suggestions (ui-model/src/search_hints.rs): what each operator and value finds

search-hint-operator-from = Avsenderens navn eller adresse
search-hint-operator-to = Mottakerens navn eller adresse
search-hint-operator-subject = Ord i emnet
search-hint-operator-sender = E-post fra akkurat denne adressen
search-hint-operator-domain = E-post fra et domene og underdomenene
search-hint-operator-has = Meldinger med vedlegg
search-hint-operator-is = Uleste, leste, stjernemerkede eller abonnementsmeldinger
search-hint-operator-before = Sendt før en dag
search-hint-operator-after = Sendt på eller etter en dag
# What the values of has: and is: find.
search-hint-value-attachment = Meldinger med vedlegg
search-hint-value-unread = Uleste meldinger
search-hint-value-read = Leste meldinger
search-hint-value-starred = Meldinger med stjerne
search-hint-value-subscription = Nyhetsbrev og annen e-post du kan melde deg av
# The days suggested after after: (today, a week, a month, a year back) and what each finds.
search-hint-after-today = I dag
search-hint-after-week = De siste 7 dagene
search-hint-after-month = Den siste måneden
search-hint-after-year = Det siste året
# The same after before:.
search-hint-before-today = Før i dag
search-hint-before-week = Eldre enn en uke
search-hint-before-month = Eldre enn en måned
search-hint-before-year = Eldre enn et år
# How a day is typed. { $example } is a search such as "before:2026-10-01", never translated.
search-hint-day-format = En dag, for eksempel { $example }

## The signature dialog (Signature… on an account)

# { $account } is the account's name. The dialog's title.
signature-dialog-title = Signatur for { $account }
signature-preview-title = Forhåndsvisning
# Under the Preview heading. “-- ” is the line that separates a signature from the message.
signature-preview-description = Slik den sendes, i lys og mørk e-post, under linjen «-- »
# The name screen readers read for the preview of the signature.
signature-preview-label = Forhåndsvisning av signatur
# A row choosing which of the account's addresses the signature is for.
signature-from = Fra
# The labels of the signature's entry fields.
signature-field-name = Navn
signature-field-title = Tittel
signature-field-company = Firma
signature-field-address = Adresse
signature-field-phone = Telefon
signature-field-email = E-post
signature-field-website = Nettsted
signature-group-you = Deg
signature-group-picture = Bilde
signature-group-contact = Kontakt
signature-group-social = Sosiale medier
signature-group-social-hint = Nettadresser; hver vises som ikonet sitt, en lenke til adressen
signature-picture-title = Bilde eller logo
signature-picture-hint = Et bilde eller en logo: PNG, JPEG eller GIF, opptil 1 MB
# A button that opens a file chooser.
signature-picture-choose = Velg…
signature-picture-remove = Fjern
signature-picture-too-large = Bildet er større enn 1 MB; velg et mindre
signature-picture-not-image = Filen er ikke en PNG, JPEG eller GIF; velg en annen
signature-picture-unreadable = Filen kan ikke leses
# The file chooser's filter and title.
signature-picture-filter = PNG, JPEG eller GIF
signature-picture-chooser = Velg et bilde
signature-round-title = Rund
signature-round-hint = For et bilde av deg; en logo forblir som den er
signature-remove = Fjern signatur
signature-empty = Fyll ut minst én opplysning, eller legg til et bilde, for å lagre en signatur.
# A notification. { $address } is the email address the signature belongs to.
signature-saved = Signaturen er lagret: nye meldinger fra { $address } får den
# The reason in the notification below when the work stopped without an error of its own.
signature-save-lost = signaturen kunne ikke lagres
signature-remove-lost = signaturen kunne ikke fjernes
# A notification. { $reason } is the error's text.
signature-save-failed = Signaturen kunne ikke lagres: { $reason }
# A notification. { $address } is the email address the signature belonged to.
signature-removed = Signaturen er fjernet fra { $address }; filene blir liggende i signaturmappen
# A notification. { $reason } is the error's text.
signature-remove-failed = Signaturen kunne ikke fjernes: { $reason }

## Start at Login (the main menu's toggle)

# Shown by the desktop's Background portal when it asks whether Sealwax may run in the background.
autostart-background-reason = Sealwax holder e-posten synkronisert og varsler om ny e-post mens vinduet er lukket.
# The heading of the question before the entry that starts Sealwax at login is written.
autostart-question-title = Starte Sealwax ved innlogging?
autostart-flatpak-question =
    Sealwax starter uten vindu når du logger inn, slik at e-posten synkroniseres og du får varsler om ny e-post fra start. Åpne Sealwax som vanlig for å se vinduet.

    Sealwax ber skrivebordet om å starte det ved innlogging, og skrivebordet kan spørre deg også.

    For å angre: slå av Start Sealwax ved innlogging.
autostart-unavailable-title = Start ved innlogging er ikke tilgjengelig her
autostart-unavailable-body = Sealwax kjører som Flatpak, som bare kan starte ved innlogging gjennom skrivebordets Background-portal, og dette skrivebordet har ingen (Hyprlands portaler tilbyr den ikke). På Omarchy kan Sealwax' egen pakke starte ved innlogging. Ingenting ble endret.
# The question's text when Sealwax is installed. { $path } is the file Sealwax writes;
# { $program } and { $option } are the command and option it runs (not translated).
autostart-question-installed =
    Sealwax starter uten vindu når du logger inn, slik at e-posten synkroniseres og du får varsler om ny e-post fra start. Åpne Sealwax som vanlig for å se vinduet.

    Sealwax skriver { $path }, som kjører «{ $program } { $option }». Ingenting annet endres.

    For å angre: slå av Start Sealwax ved innlogging, eller slett den filen.
# The same question when the running Sealwax is not the installed one. { $option } is an option (not translated).
autostart-question-build =
    Sealwax starter uten vindu når du logger inn, slik at e-posten synkroniseres og du får varsler om ny e-post fra start. Åpne Sealwax som vanlig for å se vinduet.

    Sealwax skriver { $path }, som kjører denne versjonen med { $option }. Ingenting annet endres.

    For å angre: slå av Start Sealwax ved innlogging, eller slett den filen.
# Added to the end of the question when Sealwax runs from a build outside the program path.
autostart-note-development = Dette er en utviklingsversjon: oppføringen starter den der den er nå, og gjør ingenting når den er borte.
autostart-note-other = Denne Sealwax er ikke den installerte: oppføringen starter den der den er nå, og gjør ingenting når den er borte.
# Notifications. Their wording is the state the setting is in now.
autostart-turned-off = Sealwax starter ikke ved innlogging
autostart-turned-on = Sealwax starter ved innlogging
autostart-already-on = Sealwax starter allerede ved innlogging
# { $path } is a file; { $error } the system's reason.
autostart-delete-failed = Kunne ikke slette { $path }: { $error }
autostart-write-failed = Kunne ikke skrive { $path }: { $error }
autostart-turn-off-failed = Kunne ikke slå av Start ved innlogging
autostart-turn-on-failed = Kunne ikke slå på Start ved innlogging
autostart-path-unwritable = Sealwax' sti kan ikke skrives inn i en oppstartsoppføring
autostart-desktop-refused = Skrivebordet tillot ikke at Sealwax starter ved innlogging
autostart-desktop-failed = Skrivebordet kunne ikke endre Start ved innlogging
autostart-close = Lukk
# The question's confirming button.
autostart-start = Start ved innlogging

## Make Sealwax the Default Mail App… (the main menu)

# What the desktop's handler is when there is none; part of { $now } and { $still } below.
default-app-none = ingen app
# An error. { $ours } is a desktop entry's file name.
default-app-gone = { $ours } er ikke installert lenger
default-app-question-title = Gjøre Sealwax til standard e-postprogram?
# { $mime } is the content type for mailto: links, { $ours } Sealwax's desktop entry, { $list } the file
# changed, { $now } the app that opens mailto: links now, { $command } the command that undoes it.
default-app-question-undo-command =
    Lenker som begynner med mailto:, i nettleseren og andre apper, åpner en ny melding i Sealwax.

    Sealwax setter skrivebordets håndterer for { $mime } til { $ours } i { $list } (nå: { $now }). Ingenting annet endres.

    For å angre: { $command }
# The same when no app handles mailto: links now; the undo is to remove a line from { $list }.
default-app-question-undo-line =
    Lenker som begynner med mailto:, i nettleseren og andre apper, åpner en ny melding i Sealwax.

    Sealwax setter skrivebordets håndterer for { $mime } til { $ours } i { $list } (nå: { $now }). Ingenting annet endres.

    For å angre: fjern linjen for { $mime } under [Default Applications] i { $list }
default-app-already-title = Sealwax er allerede standard e-postprogram
# { $ours } is Sealwax's desktop entry.
default-app-already-body = Skrivebordet åpner mailto:-lenker med { $ours }. Ingenting ble endret.
default-app-development-title = En utviklingsversjon kan ikke være standard e-postprogram
default-app-development-body = Dette er en utviklingsversjon, som ikke har noen skrivebordsoppføring ({ $ours } er ikke installert), så skrivebordet kunne ikke startet den for en mailto:-lenke. Installer Sealwax-pakken og bruk denne kommandoen i den installerte Sealwax. Ingenting ble endret.
default-app-missing-title = Sealwax kan ikke være standard e-postprogram ennå
default-app-missing-body = Sealwax' skrivebordsoppføring, { $ours }, er ikke installert (Sealwax-pakken installerer den), så skrivebordet kunne ikke startet Sealwax for en mailto:-lenke. Ingenting ble endret.
default-app-flatpak-title = Velg Sealwax i systeminnstillingene
# { $command } is a terminal command, not translated.
default-app-flatpak-body =
    Sealwax kjører som Flatpak, som ikke selv kan endre skrivebordets standardapper. Velg Sealwax som e-postprogram i systeminnstillingene (GNOME: Innstillinger, Apper, Standardapper; KDE: Systeminnstillinger, Standardprogrammer), eller kjør dette i en terminal:

    { $command }

    Ingenting ble endret.
# Notifications and buttons.
default-app-lookup-failed = Kunne ikke slå opp standard e-postprogram
default-app-make = Gjør til standard
default-app-now = Sealwax er nå standard e-postprogram
default-app-failed = Kunne ikke angi standard e-postprogram
default-app-close = Lukk
default-app-elsewhere-title = Skrivebordet åpner fortsatt mailto:-lenker et annet sted
# { $mime } is the content type for mailto: links, { $list } a file, { $still } the app that
# still opens them.
default-app-elsewhere-body = Sealwax ble skrevet til { $list } som håndterer for { $mime }, men skrivebordet melder fortsatt { $still }: en skrivebordsspesifikk liste (som ~/.config/hyprland-mimeapps.list) kan nevne en annen app først.
default-app-failed-title = Sealwax kunne ikke gjøres til standard e-postprogram

## Contact Support and About (the Help menu)

support-heading = Kontakt support
support-body = Skriv til Sealwax' support og fortell hva som skjedde og hva du forventet. Detaljene under sier hvilken Sealwax du har og hvor den kjører, og ingenting om e-posten eller kontoene dine; de hjelper å finne årsaken. Mange svar står i brukerveiledningen.
# Shown when no account is set up to write from.
support-body-no-account = Skriv til Sealwax' support fra nettleseren eller et annet e-postprogram, og fortell hva som skjedde og hva du forventet. Kopier adressen og detaljene under inn i meldingen: de sier hvilken Sealwax du har og hvor den kjører, og ingenting om e-posten din. Mange svar står i brukerveiledningen.
# Dialog buttons.
support-close = Lukk
support-user-guide = Brukerveiledning
support-write = Skriv til support
# Buttons that copy the support address and the details; the button then reads support-copied.
support-copy-address = Kopier adresse
support-copy-details = Kopier detaljer
support-copied = Kopiert
# Announced to screen readers after a copy.
support-address-copied = Supportadressen er kopiert
support-details-copied = Detaljene er kopiert
# The About dialog: a short description of the app, under its name.
support-about-comments = Rask e-postklient med tastaturet i første rekke

## Check for Updates (the Help menu)

# The dialog's heading while it asks, and its text.
updates-checking = Ser etter oppdateringer…
updates-asking = Spør GitHub om den nyeste Sealwax-utgaven.
updates-failed-title = Kunne ikke se etter oppdateringer
updates-offline = Fikk ikke kontakt med GitHub, der Sealwax-utgavene ligger. Sjekk internettforbindelsen og prøv igjen.
updates-timeout = GitHub svarte ikke i tide. Prøv igjen senere.
updates-certificate = Forbindelsen til GitHub kunne ikke verifiseres, så svaret ble ikke brukt. Et nettverk som avskjærer sikre forbindelser kan forårsake dette.
updates-busy = GitHub begrenser forespørsler fra nettverket ditt akkurat nå. Prøv igjen om en time.
updates-no-release = GitHub har ingen Sealwax-utgave å sammenligne med.
updates-unreadable = GitHubs svar kunne ikke leses. Prøv igjen senere.
updates-latest-title = Du har den nyeste versjonen
# { $running } is the version of this Sealwax, such as 1.6.6.
updates-latest-body = Sealwax { $running } er den nyeste utgaven.
# { $latest } is the newest release's version; this Sealwax is newer than it.
updates-ahead-body = Denne Sealwax, { $running }, er nyere enn den siste utgaven, { $latest }.
# { $latest } is the new version, such as 1.7.0.
updates-available-title = Sealwax { $latest } er tilgjengelig
# { $running } is this Sealwax's version; { $key } is the key that quits Sealwax, such as Ctrl+Q.
updates-available-body-key = Du har { $running }. For å oppdatere, kopier denne kommandoen, lim den inn i en terminal og trykk Enter; den ber om passordet til datamaskinen din. Trykk deretter { $key } i Sealwax og start Sealwax på nytt. E-posten, kontoene og innstillingene dine forblir som de er.
# The same when Quit has no key.
updates-available-body-menu = Du har { $running }. For å oppdatere, kopier denne kommandoen, lim den inn i en terminal og trykk Enter; den ber om passordet til datamaskinen din. Velg deretter Avslutt i Sealwax' meny og start Sealwax på nytt. E-posten, kontoene og innstillingene dine forblir som de er.
# Note: "Avslutt" must match the Quit menu item's translation elsewhere.
updates-close = Lukk
# The button that copies the update command; it then reads updates-copied.
updates-copy = Kopier kommando
updates-copied = Kopiert
# Announced to screen readers after the copy.
updates-command-copied = Oppdateringskommandoen er kopiert
updates-now-body = Du har { $running }. Oppdater nå laster ned den nye versjonen og installerer den; datamaskinen ber om passordet sitt. Deretter starter Sealwax på nytt av seg selv. E-posten, kontoene og innstillingene dine forblir som de er.
updates-now = Oppdater nå
updates-terminal = Oppdater i en terminal i stedet
updates-updating-title = Oppdaterer til Sealwax { $latest }
updates-downloading = Laster ned oppdateringen. Du kan lukke dette; oppdateringen fortsetter, og Sealwax starter på nytt når den er ferdig.
updates-downloaded = { $received } av { $total }
updates-installing = Installerer. Skriv inn passordet ditt når datamaskinen ber om det.
updates-cancel = Avbryt oppdateringen
updates-installed-title = Sealwax { $latest } er installert
updates-restarting = Sealwax starter på nytt nå.
updates-restart-ask = Sealwax må starte på nytt for å bruke den. Utkast du skriver lagres først og åpnes igjen; en sikkerhetskopi eller gjenoppretting som pågår stopper.
updates-restart = Start på nytt nå
updates-later = Senere
updates-not-installed-title = Sealwax { $latest } ble ikke installert
updates-try-again = Prøv igjen
updates-now-unavailable = Denne Sealwax kan ikke installere oppdateringen selv. Oppdater i en terminal i stedet.
updates-now-missing = Utgaven har ingen fil som Oppdater nå kan installere. Oppdater i en terminal i stedet.
updates-now-disk = Nedlastingen kunne ikke lagres på denne datamaskinen. Sjekk at disken ikke er full, og prøv igjen.
updates-now-unverified = Signaturen på nedlastingen stemte ikke med Sealwax' utgivelsesnøkkel, så ingenting ble installert. Prøv igjen senere; hvis det skjer igjen, kontakt Sealwax' brukerstøtte.
updates-now-dismissed = Passordet ble ikke oppgitt, så ingenting ble installert.
updates-now-not-allowed = Datamaskinen tillot ikke installasjonen. Oppdater i en terminal i stedet.
updates-now-not-newer = Denne versjonen eller en nyere er allerede installert. Avslutt Sealwax og start den på nytt for å bruke den.
updates-now-busy = En annen installasjon eller en systemoppdatering pågår. Prøv igjen når den er ferdig.
updates-now-failed = pacman kunne ikke installere den. Oppdater i en terminal i stedet, så ser du hvorfor.

## Settings files (Preferences…, Customize Shortcuts…): notifications

# { $file } is a file name such as config.toml; { $error } the system's reason.
preferences-unreadable = { $file } kunne ikke leses: { $error }
# { $file } is a file name; { $first } describes its first mistake; { $others } is how many more
# mistakes there are (0 or more).
preferences-not-applied = { $file } ble ikke brukt: { $first }{ $others ->
    [0] { "" }
    [one] { " " }(og 1 feil til)
   *[other] { " " }(og { $others } feil til)
}
preferences-create-failed = Kunne ikke opprette { $file }: { $error }
preferences-created = Opprettet { $file } med alle standardverdier kommentert ut; Sealwax bruker den når du lagrer
preferences-opened = Åpnet { $file }; Sealwax bruker den når du lagrer
# { $path } is the file's whole path.
preferences-open-failed = Kunne ikke åpne { $path }: { $error }

## GnuPG: Sign Message and Encrypt Message (shown in the composer)

# Why Sign and Encrypt can't be used here: the tooltip of the disabled commands.
pgp-unavailable-flatpak = I Flatpak-versjonen kan Sealwax ikke nå GnuPG-nøkkelringen din
pgp-unavailable-install = Installer GnuPG for å signere eller kryptere
pgp-list-failed = GnuPG kunne ikke liste nøklene dine
pgp-export-failed = GnuPG kunne ikke eksportere nøkkelen din
# { $from } is the sender's email address.
pgp-own-key-missing = Det finnes ingen hemmelig nøkkel for { $from } i GnuPG-nøkkelringen din
pgp-own-key-unusable = Nøkkelen din for { $from } kan ikke signere eller kryptere
# pgp_key and accounts.toml are a setting and a file name: not translated.
pgp-own-key-several = Du har flere nøkler for { $from }: angi den som skal brukes som pgp_key i accounts.toml
# A notification when sending stops. { $reason } is one of the pgp-reason- messages or
# pgp-own-key- messages, which continue the sentence.
pgp-not-sent = Ikke sendt: { $reason }
# These continue "Not sent: " (and stand alone under the composer's fields); in English they
# begin in lower case. { $addresses } are email addresses, separated by commas.
# Note: kept lower case at the start, like the English; product names flatpak/gnupg/sealwax are lower case here too.
pgp-reason-flatpak = i flatpak kan ikke sealwax nå gnupg-nøkkelringen din
pgp-reason-install = installer gnupg for å signere eller kryptere
pgp-reason-missing = det finnes ingen nøkkel å kryptere til for { $addresses }. Importer den i GnuPG, eller slå av Krypter for å sende uten kryptering
pgp-choose = Velg en nøkkel for { $addresses }
# Lines under the composer's fields while Encrypt is on. { $addresses } are email addresses.
pgp-unverified = Nøkkelen er ikke verifisert: { $addresses }. Sjekk fingeravtrykket med mottakeren
pgp-several-keys = Flere nøkler for { $addresses }: du velger én når du sender
pgp-no-key-line = Ingen nøkkel å kryptere til: { $addresses }

## The account assistant: what it says about a failed sign-in, a failed check and what it found
## (app/src/setup/text.rs)

# Names of the servers, which start the sentences below as { $server }.
setup-server-imap = Innkommende e-posttjener (IMAP)
setup-server-smtp = Utgående e-posttjener (SMTP)
setup-server-pop3 = Innkommende e-posttjener (POP3)
# Stand in for the provider's name when it isn't known: at the start of a sentence, in the
# middle of one, and after "Start" (a provider's Bridge program).
setup-this-provider = Denne leverandøren
setup-your-provider = leverandøren din
setup-the-provider = Leverandøren

# Wrong password: a title above its explanation. { $server } is one of the setup-server- messages;
# { $provider } the provider's name, or setup-this-provider.
setup-wrong-login-title = Feil brukernavn eller passord
# Note: "Wrong username or password" then "didn't accept them": "dem" refers to brukernavn og passord.
setup-wrong-login-app-password = { $server } godtok dem ikke. { $provider } trenger et app-passord her, ikke kontopassordet ditt.
setup-wrong-login = { $server } godtok dem ikke. Sjekk begge og prøv igjen.
setup-app-password-required-title = Tjeneren ba om et app-passord
setup-app-password-required = { $provider } slipper inn e-postprogrammer med et app-passord: slå på tofaktorautentisering i kontoen din hvis det ikke er på, og lag deretter et app-passord for Sealwax og skriv det inn her.
setup-pop3-off-title = POP3 er slått av for denne kontoen
# { $provider } is the provider's name, or setup-your-provider.
setup-pop3-off = Slå på POP3 i nettinnstillingene til { $provider }, og prøv igjen.
setup-imap-off-title = IMAP er slått av for denne kontoen
setup-imap-off = Slå på IMAP i nettinnstillingene til { $provider }, og prøv igjen.
setup-smtp-off-title = Sending er slått av for denne kontoen
setup-smtp-off = { $server } sier at SMTP AUTH, som e-postprogrammer sender med, er slått av for denne postkassen eller organisasjonen. Be administratoren i organisasjonen din om å slå det på, og prøv igjen.
setup-oauth-only-title = Bare pålogging i nettleseren fungerer her
setup-oauth-only = { $server } tar ikke imot passord fra e-postprogrammer. Sealwax tilbyr pålogging i nettleseren bare for Microsoft-kontoer.
setup-declined-title = Påloggingen ble avvist
setup-declined = Microsoft slapp ikke Sealwax inn. Logg inn på nytt og godkjenn Sealwax; for en jobbkonto kan administratoren i organisasjonen din måtte godkjenne det først.
setup-no-tls-title = Ingen sikker forbindelse
# { $host } is a server name; { $port } a port number.
setup-no-tls = { $host } tilbyr verken TLS eller STARTTLS på port { $port }, og Sealwax sender aldri passord ukryptert. Sjekk tjener, port og sikkerhet under.
setup-cert-title = Tjenerens sertifikat er ikke klarert
setup-cert-loopback = { $host } er på denne datamaskinen, og Sealwax logger bare inn der med et sertifikat du har klarert. Sjekk innstillingene igjen for å se sertifikatet.
setup-cert = { $host } viste et sertifikat Sealwax ikke kan verifisere. Sjekk tjenernavnet; er det riktig, spør leverandøren din om sertifikatet.
setup-unreachable-title = Fikk ikke kontakt med tjeneren
setup-unreachable = Ingenting svarer på { $host } på port { $port }. Sjekk tjenernavnet og porten, og at du er tilkoblet.
setup-timeout-title = Tjeneren svarte ikke i tide
setup-timeout = { $host } brukte for lang tid på å svare. Sjekk at du er tilkoblet, og prøv igjen.
setup-no-uidl-title = Denne POP3-tjeneren kan ikke holde styr på meldinger
# UIDL is a POP3 command's name: not translated.
setup-no-uidl = { $server } nummererer ikke meldingene sine varig (ingen UIDL), så Sealwax ville lastet ned alt på nytt ved hver sjekk og kunne ikke latt e-post ligge igjen på tjeneren. Bruk IMAP hvis leverandøren din tilbyr det.
setup-busy-title = Postkassen er opptatt
setup-busy = { $server } sier at postkassen er i bruk eller ber om en pause mellom pålogginger. Et annet e-postprogram kan laste ned fra den: lukk det programmet, eller prøv igjen om noen minutter.
setup-refused-title = Tjeneren avviste påloggingen
setup-refused-pop3 = { $server } meldte et problem Sealwax ikke gjenkjenner. Et annet e-postprogram som laster ned fra denne postkassen samtidig kan forårsake det: lukk det programmet, sjekk innstillingene under og prøv igjen.
setup-refused = { $server } meldte et problem Sealwax ikke gjenkjenner. Sjekk innstillingene under, eller prøv igjen senere.
setup-not-microsoft-title = Kontoens tjener er ikke Microsofts
setup-not-microsoft = { $server } som er lagret for denne kontoen er ikke en av Microsofts, og Sealwax gir bare Microsofts tjenere en Microsoft-pålogging. Fjern kontoen og legg den til på nytt: Sealwax bruker da tjenerne påloggingen er sjekket mot.

# After a browser sign-in with Microsoft failed.
setup-signin-timeout-title = Påloggingen ble ikke fullført i tide
setup-signin-timeout = Sealwax sluttet å vente på nettleseren eller Microsofts tjenere. Sjekk at du er tilkoblet, og logg inn på nytt.
setup-signin-not-accepted-title = Påloggingen ble ikke godtatt for e-post
setup-signin-not-accepted = { $server } avviste påloggingen. Logg inn på nytt med Microsoft-kontoen denne adressen hører til.
setup-signin-refused-title = Tjeneren avviste denne påloggingen
setup-signin-refused = { $server } godtok ikke påloggingen fra Microsoft. Logg inn på nytt; hvis det fortsetter, tillater kanskje ikke kontoen e-postprogrammer, noe administratoren for en jobbkonto kan endre.
# { $provider } is the provider's name, "Outlook.com" when it isn't known.
setup-signin-imap-off = Slå på IMAP i innstillingene til { $provider }, eller spør administratoren i organisasjonen din, og logg inn på nytt.
setup-signin-smtp-off = { $server } sier at Microsoft 365 har SMTP AUTH, som e-postprogrammer sender med, slått av for denne postkassen eller organisasjonen. Be administratoren i organisasjonen din om å slå det på for postkassen din, og logg inn på nytt.
setup-signin-unreachable-title = Fikk ikke kontakt med Microsoft
setup-signin-unreachable = Microsofts tjenere svarte ikke. Sjekk at du er tilkoblet, og logg inn på nytt.
setup-signin-no-tls = { $server } tilbød ingen sikker forbindelse, og Sealwax logger aldri inn uten en. Sjekk nettverket ditt og logg inn på nytt.
setup-signin-cert = { $server } viste et sertifikat Sealwax ikke kan verifisere. Et nettverk som inspiserer sikre forbindelser kan forårsake dette: prøv et annet nettverk, og logg inn på nytt.
setup-signin-failed-title = Påloggingen fungerte ikke
setup-signin-failed = { $server } meldte et problem Sealwax ikke gjenkjenner. Logg inn på nytt, eller prøv senere.
setup-signin-keyring-title = Kunne ikke lagre påloggingen
setup-signin-keyring = Nøkkelringen avviste den. Sørg for at en Secret Service, som gnome-keyring, kjører, og logg inn på nytt.

# The Microsoft account signed in with isn't the address typed: a choice of which to send from.
setup-identity-title = Ikke adressen du skrev inn
# { $signed_in } and { $typed } are email addresses.
setup-identity-body = Du logget inn på Microsoft som { $signed_in }, men e-posten din ville blitt sendt fra { $typed }. Microsoft avviser e-post fra en adresse kontoen din ikke har lov til å sende fra. Behold { $typed } bare hvis det er et alias eller en delt postkasse du kan sende fra.
# The two buttons of that choice. { $address } is an email address.
setup-send-from = Send fra { $address }
setup-keep-address = Behold { $address }

# A note under "Waiting for the browser…" after a minute.
setup-still-waiting = Venter fortsatt på Microsoft. Hvis nettleseren viser «Need admin approval», må organisasjonen din godkjenne Sealwax først: se brukerveiledningen.
# Note: "Need admin approval" is Microsoft's English dialog text; Norwegian Microsoft pages may show it translated.
setup-microsoft-unavailable = Microsoft-pålogging er ikke tilgjengelig i denne versjonen av Sealwax ennå.
# client_id, [oauth.microsoft] and config.toml are a setting and a file: not translated.
setup-microsoft-client-id-hint = Den trenger en Microsoft-klient-ID: angi client_id under [oauth.microsoft] i config.toml (Innstillinger åpner den). docs/OAUTH-SETUP.md viser hvordan du registrerer en.
# delete_after_days and accounts.toml are a setting and a file: not translated.
setup-pop3-note = Sealwax laster ned ny e-post til mapper på denne datamaskinen og lar den ligge igjen på tjeneren. For å slette den der etter noen dager, angi delete_after_days i accounts.toml.

# A notification. { $name } is the account's name.
setup-signed-in-again = { $name } er logget inn igjen
setup-password-accepted = Passordet er godtatt for { $name }

# After a password typed again was refused.
setup-wrong-password-title = Feil passord
setup-wrong-password-app-password = { $server } godtok det ikke. { $provider } trenger et app-passord her, ikke kontopassordet ditt.
setup-wrong-password = { $server } godtok det ikke. Sjekk det og prøv igjen; hvis du har endret det hos leverandøren din, skriv inn det nye.
setup-oauth-only-again = { $server } tar ikke lenger imot passord fra e-postprogrammer. Sealwax tilbyr pålogging i nettleseren bare for Microsoft-kontoer.
setup-again-no-tls = { $host } tilbød ingen sikker forbindelse på port { $port }, og Sealwax sender aldri passord uten en. Sjekk nettverket ditt og prøv igjen.
setup-again-cert = { $host } viste et sertifikat Sealwax ikke kan verifisere. Et nettverk som inspiserer sikre forbindelser kan forårsake dette: prøv et annet nettverk, og prøv igjen.
setup-again-unreachable = Ingenting svarer på { $host } på port { $port }. Sjekk at du er tilkoblet, og prøv igjen.
setup-password-not-saved-title = Passordet ble ikke lagret
setup-password-not-saved = { $server } eller nøkkelringen meldte et problem Sealwax ikke gjenkjenner. Prøv igjen, eller prøv senere.

# When no server settings were found. { $provider } is a provider's name; { $domain } the part of
# the address after the @.
setup-unsupported-title = { $provider } fungerer ikke med e-postprogrammer
setup-unsupported = { $provider } tilbyr ikke IMAP, så ingen e-postprogrammer kan koble til. Bruk { $provider } sin egen app for denne adressen.
setup-no-mail-title = { $domain } mottar ikke e-post
setup-no-mail = Domenet sier at det ikke mottar e-post. Sjekk adressen for skrivefeil.
setup-not-found-title = Fant ingen innstillinger for { $domain }
setup-not-found = Kopier dem fra leverandørens hjelpesider.
# The mail engine isn't running.
setup-no-engine-title = Ikke koblet til e-postmotoren
setup-no-engine = Denne versjonen av Sealwax har ingen e-postmotor koblet til ennå, så den kan ikke slå opp eller sjekke en konto.
# Why saving an account failed. accounts.toml is a file name.
setup-keyring-title = Kunne ikke lagre passordet
setup-keyring = Nøkkelringen avviste det. Sørg for at en Secret Service, som gnome-keyring, kjører, og prøv igjen.
setup-save-failed-title = Kunne ikke lagre kontoen
setup-settings-file = Sealwax kunne ikke skrive accounts.toml. Sjekk at innstillingsmappen kan skrives til, og prøv igjen.
setup-store = Det lokale e-postlageret feilet. Prøv igjen; hvis det fortsetter å feile, har loggen detaljene.
setup-save-missing = Noe gikk galt underveis. Prøv igjen.
setup-exists-title = Denne kontoen er allerede satt opp
setup-exists = En konto med denne adressen finnes allerede i Sealwax.
setup-expired-title = Påloggingen har utløpt
setup-expired = Logg inn med Microsoft på nytt, og legg deretter til kontoen.

# The list of places the assistant looks for server settings. { $domain } is the part of the
# address after the @.
setup-source-preset = Innebygde leverandører
setup-source-autoconfig = { $domain } autoconfig
setup-source-ispdb = Mozillas leverandørliste
setup-source-mx = DNS (MX)
setup-source-srv = DNS (SRV)
setup-source-probe = Vanlige tjenernavn
# The found settings card: how the username is formed.
setup-username-address = Brukernavn: hele adressen din
setup-username-local-part = Brukernavn: delen før @
setup-username-other = Brukernavn: det leverandøren din ga deg
# { $provider } is a provider's name.
setup-confirm-note-provider = Funnet via { $provider }, som håndterer e-posten til dette domenet. Sjekk brukernavnet før du logger inn.
setup-confirm-note = Funnet via domenets e-postvert. Sjekk brukernavnet før du logger inn.
setup-app-password-hint = { $provider } trenger et app-passord, ikke kontopassordet ditt.
# The password field's label for a provider reached through its Bridge program on this computer,
# and its hint. { $provider } is the provider's name, or setup-the-provider.
setup-bridge-password = Bridge-passord
setup-bridge-hint = Start { $provider } Bridge på denne datamaskinen, og skriv inn passordet den viser for denne adressen, ikke { $provider }-passordet ditt.
setup-enable-imap-hint = Slå på IMAP i innstillingene til { $provider } først.
# The step that asks whether to trust a certificate of a server on this computer.
setup-certificate-title = Stole på tjenerens sertifikat?
setup-trust = Stol på og logg inn
setup-dont-trust = Ikke stol på
# { $host } is a server name; { $port } a port number.
setup-certificate-imap = Den innkommende e-posttjeneren (IMAP) på { $host }, port { $port }, kjører på denne datamaskinen, og systemet ditt stoler ikke på sertifikatet. Programmer som Proton Mail Bridge lager sine egne. Stol på det hvis du kjører et her: Sealwax godtar dette sertifikatet fra denne tjeneren og ingen andre.
setup-certificate-pop3 = Den innkommende e-posttjeneren (POP3) på { $host }, port { $port }, kjører på denne datamaskinen, og systemet ditt stoler ikke på sertifikatet. Programmer som Proton Mail Bridge lager sine egne. Stol på det hvis du kjører et her: Sealwax godtar dette sertifikatet fra denne tjeneren og ingen andre.
setup-certificate-smtp = Den utgående e-posttjeneren (SMTP) på { $host }, port { $port }, kjører på denne datamaskinen, og systemet ditt stoler ikke på sertifikatet. Programmer som Proton Mail Bridge lager sine egne. Stol på det hvis du kjører et her: Sealwax godtar dette sertifikatet fra denne tjeneren og ingen andre.

## The account assistant's screens (app/src/setup/view.rs)

# The checking mark's name for screen readers, and the words in the list of sources.
setup-checking = Sjekker
setup-state-checking = sjekker…
setup-state-found = funnet
setup-state-no-match = ingen treff
setup-state-not-used = ikke brukt
setup-state-checked = sjekket
# Short words after the "Server check" row.
setup-check-passed = bestått
setup-check-next = neste
setup-server-check = Tjenersjekk
# Captions of the manual fields; the screen reader's names follow (Port and Security alone
# are the captions, so each server's gets its own name).
setup-imap-server = IMAP-tjener
setup-smtp-server = SMTP-tjener
setup-pop3-server = POP3-tjener
setup-imap-port = IMAP-port
setup-imap-security = IMAP-sikkerhet
setup-smtp-port = SMTP-port
setup-smtp-security = SMTP-sikkerhet
setup-pop3-port = POP3-port
setup-pop3-security = POP3-sikkerhet
setup-port = Port
setup-security = Sikkerhet
setup-incoming-mail = Innkommende e-post
# A button that opens Contact Support, under a problem.
setup-help = Få hjelp fra Sealwax' support
# The name field's placeholder: what the account's name is for.
setup-label-placeholder = Vises i sidepanelet
setup-name-placeholder = Vises for dem du skriver til
setup-caption = Legg til en konto
# The same place when an account that stopped working is signed in again.
setup-caption-again = Logg inn igjen
setup-email-address = E-postadresse
setup-your-name = Navnet ditt
setup-account-name = Kontonavn
setup-colour = Farge
setup-microsoft-title = Logg inn med Microsoft
setup-microsoft-button = Logg inn med Microsoft
setup-microsoft-note = Nettleseren åpner Microsofts påloggingsside. Sealwax ser aldri passordet ditt; den beholder et påloggingstoken i nøkkelringen din.
# The spinner's name for screen readers, and the text beside it.
setup-waiting = Venter
setup-waiting-label = Venter på nettleseren…
setup-open-again = Åpne påloggingssiden igjen
setup-microsoft-footnote = Outlook.com og Microsoft 365 godtar bare Microsoft-pålogging for e-postprogrammer.
setup-microsoft-unavailable-tooltip = Ikke tilgjengelig i denne versjonen ennå
setup-fingerprint = SHA-256-fingeravtrykk
setup-username = Brukernavn
setup-password = Passord
setup-app-password = App-passord
# The heading of the manual step, and the link that opens it.
setup-manual-caption = Sett opp manuelt
setup-manual-link = Sett opp manuelt
# Under the first step's fields, while there is no account: opens the restore dialog.
setup-restore-link = Gjenopprett fra en sikkerhetskopi…
setup-back = Tilbake
setup-next = Neste
setup-sign-in = Logg inn
setup-check-settings = Sjekk innstillinger
# The assistant's close button: its tooltip and name.
setup-close = Avbryt (Escape)
# The heading and the line under it on each screen.
setup-heading-address = Skriv inn adressen din
setup-looking-up = Slår opp leverandøren din…
setup-checking-login = Sjekker påloggingen din hos tjeneren…
setup-saving = Lagrer kontoen…
setup-finds-settings = Sealwax finner tjenerinnstillingene for deg.
setup-signin-again-note = Sealwax beholder e-posten din; ingenting synkroniseres før du logger inn.
# { $provider } is the provider's name, "Microsoft" when it isn't known.
setup-microsoft-account = { $provider }-konto
setup-password-again-note = Tjeneren sluttet å godta passordet Sealwax har. Skriv det inn på nytt; ingenting synkroniseres før du gjør det.
setup-blocked-title = Kan ikke legge til denne adressen
setup-identity-heading = Sjekk sendeadressen
setup-certificate-heading = En tjener på denne datamaskinen
setup-manual-note = Kopier innstillingene fra leverandørens hjelpesider.
setup-failed-title = Kunne ikke logge inn

## What to fix in a field of the account assistant (app/src/setup/form.rs)

setup-not-sendable = Sealwax kan ikke sende fra denne adressen ennå: før @ kan den bare ha engelske bokstaver, sifre og symboler som . _ + -
# name@example.test is an example address.
setup-invalid-address = En e-postadresse ser slik ut: name@example.test.
setup-invalid-pop3-host = POP3-tjeneren er et navn som pop.example.test, med bokstaver, sifre, punktum og bindestreker, eller en IP-adresse.
setup-invalid-imap-host = IMAP-tjeneren er et navn som imap.example.test, med bokstaver, sifre, punktum og bindestreker, eller en IP-adresse.
setup-invalid-smtp-host = SMTP-tjeneren er et navn som smtp.example.test, med bokstaver, sifre, punktum og bindestreker, eller en IP-adresse.
setup-invalid-pop3-port = POP3-porten er et tall fra 1 til 65535.
setup-invalid-imap-port = IMAP-porten er et tall fra 1 til 65535.
setup-invalid-smtp-port = SMTP-porten er et tall fra 1 til 65535.
setup-invalid-username = Skriv inn brukernavnet.
setup-invalid-password = Skriv inn passordet.

## Account colours: the names of the swatches (their tooltips and names for screen readers)

setup-color-none = Ingen farge
setup-color-rose = Rose
setup-color-clay = Leire
setup-color-olive = Oliven
setup-color-sage = Salvie
setup-color-teal = Blågrønn
setup-color-slate = Skifer
setup-color-iris = Iris
setup-color-mauve = Lilla

## Edit Account… (app/src/setup/edit.rs)

# { $account } is the account's name. The heading when there is one account.
setup-edit-account-title = Rediger { $account }
# The heading when there are several accounts to choose from.
setup-edit-account-title-many = Rediger en konto
setup-edit-account-body = Sealwax viser kontoen med dette navnet og denne fargen i sidepanelet. Navnet folk ser på e-posten din forblir som det er.
# The caption of the list of accounts to choose from.
setup-edit-account-choice = Konto
# The caption of the choice of how far back the account's mail reaches (issue #59), and its
# three choices. A longer choice also brings older mail into the folders already synced.
setup-edit-account-first-sync = Synkroniser e-post fra
setup-edit-account-first-sync-recent = De siste 90 dagene
setup-edit-account-first-sync-year = Det siste året
setup-edit-account-first-sync-all = Alt
# Notifications. { $title } is the account's name; { $error } the reason.
setup-edit-account-saved = Lagret { $title }
setup-edit-account-save-failed = Kunne ikke lagre { $title }: { $error }

## Remove Account… (app/src/setup/remove.rs)

# { $account } is the account's name. The heading when there is one account.
setup-remove-account-title = Fjerne { $account }?
setup-remove-account-title-many = Fjerne en konto?
setup-remove-account-button = Fjern
# The name of the list of accounts to choose from, for screen readers.
setup-remove-account-choice = Konto som skal fjernes
setup-remove-account-body = Sealwax sletter kontoens e-post som er lagret på denne datamaskinen, passordet i nøkkelringen og oppføringen i accounts.toml. E-posten på tjeneren blir liggende.
setup-remove-account-body-pop3 = Sealwax sletter kontoens e-post som er lagret på denne datamaskinen, passordet i nøkkelringen og oppføringen i accounts.toml. Mappene til denne POP3-kontoen finnes bare på denne datamaskinen: sendt e-post, utkast og e-post tjeneren ikke har lenger, er borte for godt.
# Notifications. { $address } is the account's email address; { $error } the reason.
setup-remove-account-removed = Fjernet { $address }
setup-remove-account-failed = Kunne ikke fjerne { $address }: { $error }
# Why saving or removing an account failed: the { $error } above and in the Edit Account toast.
setup-account-why-keyring = nøkkelringen avviste hemmeligheten
setup-account-why-settings-file = accounts.toml kunne ikke skrives
setup-account-why-store = det lokale lageret feilet
setup-account-why-exists = en konto med denne adressen finnes
setup-account-why-missing = ingen slik konto
setup-account-why-sign-in-expired = påloggingen har utløpt

## The account assistant: the notification when it is done

# { $address } is the new account's email address.
setup-added = La til { $address }

## Export Backup… (backup.rs): one encrypted file with the mail and settings on this computer

# The dialog's title.
backup-title = Eksporter sikkerhetskopi
backup-body = Lager én kryptert fil med e-posten, utkastene, kontoene, reglene og innstillingene Sealwax har på denne datamaskinen. Passord og pålogginger er ikke med.
backup-passphrase = Passordfrase
backup-passphrase-again = Passordfrasen én gang til
# { $count } is the fewest characters a passphrase can have, 12.
backup-hint = Minst { $count } tegn; noen ord som ikke hører sammen, fungerer godt. Uten passordfrasen kan ingen åpne sikkerhetskopien, og Sealwax kan ikke finne den igjen.
# { $count } is how many characters are still missing.
backup-too-short = { $count ->
    [one] Det mangler { $count } tegn.
   *[other] Det mangler { $count } tegn.
}
backup-differs = De to passordfrasene er ikke like ennå.
backup-ready = Ta godt vare på passordfrasen. Sealwax kan ikke finne den igjen.
# { $size } is a size such as 1.2 GB.
backup-size = Filen blir på omtrent { $size }.
# Button: opens the desktop's file chooser.
backup-choose = Velg hvor…
# The file chooser's title.
backup-chooser = Lagre sikkerhetskopien
backup-not-local = Sealwax kan ikke skrive der. Velg en mappe på denne datamaskinen eller på en disk som er koblet til den.
backup-running = Lager sikkerhetskopien
# While the backup is made: the mail database is copied first.
backup-copying = Kopierer e-postdatabasen…
# { $percent } is a whole number, { $size } a size such as 1.2 GB.
backup-writing = { $percent } % av { $size }
backup-finishing = Venter på disken…
backup-stopping = Stopper…
backup-running-body = Du kan lukke dette og fortsette å bruke Sealwax. Eksporter sikkerhetskopi… viser det igjen.
# The progress bar's name for screen readers.
backup-progress = Fremdrift for sikkerhetskopien
# Button: ends the backup under way and removes the unfinished file.
backup-stop = Stopp sikkerhetskopien
backup-close = Lukk
backup-done = Sikkerhetskopien er ferdig
# { $name } is the file's name, { $size } its size, { $messages } is backup-messages.
backup-done-body = «{ $name }» er på { $size } og inneholder { $messages }.
# { $count } decides the plural, { $formatted } is the number to show, such as 1,234.
backup-messages = { $count ->
    [one] { $formatted } melding
   *[other] { $formatted } meldinger
}
# Messages or attachments whose files were gone or damaged before the backup was made.
backup-missing = { $count ->
    [one] Innholdet i { $count } melding eller vedlegg manglet eller var skadet på denne datamaskinen fra før.
   *[other] Innholdet i { $count } meldinger eller vedlegg manglet eller var skadet på denne datamaskinen fra før.
}
# Files in the signatures folder that no signature can use.
backup-skipped = { $count ->
    [one] { $count } fil i signaturmappen er ikke med: Sealwax kan ikke bruke den.
   *[other] { $count } filer i signaturmappen er ikke med: Sealwax kan ikke bruke dem.
}
backup-failed = Sikkerhetskopien ble ikke laget
# Button: back to the passphrase, to choose another place.
backup-again = Prøv igjen
backup-why-busy = En annen sikkerhetskopi er under arbeid. Vent til den er ferdig.
# { $size } is about how much the backup takes.
backup-why-no-space = Det er ikke nok ledig plass der: sikkerhetskopien trenger omtrent { $size }.
# The copy of the mail database that is made first, on the disk with Sealwax's own folder.
backup-why-no-space-here = Det er ikke nok ledig plass på disken der Sealwax har e-posten: å lage en sikkerhetskopi trenger omtrent { $size } der en stund.
backup-why-too-large = Den disken kan ikke ha en så stor fil. FAT32, som mange minnepinner bruker, stopper ved 4 GB; velg en annen disk.
# { $file } is a settings file's name, such as accounts.toml or rules/work.sieve.
backup-why-settings = { $file } kan ikke leses, så sikkerhetskopien ville blitt ufullstendig. Se på filen og prøv igjen.
# { $folder } is rules or signatures, a folder beside Sealwax's settings files.
backup-why-folder = Sealwax-mappen «{ $folder }» kan ikke leses, så sikkerhetskopien ville blitt ufullstendig. Se på mappen og prøv igjen.
# { $mistake } says where and what, as Sealwax says it of a settings file: "line 3, column 1: unknown key".
backup-why-accounts = Det er en feil i accounts.toml ({ $mistake }). En sikkerhetskopi med den kunne ikke blitt gjenopprettet. Rett accounts.toml og prøv igjen.
backup-why-store = E-postdatabasen til Sealwax kunne ikke kopieres.
# { $name } is the backup's file name; .part is added to it while it is being written.
backup-why-in-the-way = En fil som heter «{ $name }.part», er i veien der. Flytt den, eller velg et annet navn.
backup-why-not-allowed = Sealwax har ikke lov til å skrive der. Velg en annen mappe.
backup-why-target = Filen kunne ikke skrives. Disken kan være full, fjernet eller skrivebeskyttet.
backup-why-lost = Sikkerhetskopieringen stoppet uventet.
# A toast's or a notification's button: shows how the backup went.
backup-show = Vis
backup-quit-title = Stoppe sikkerhetskopien og avslutte?
backup-quit-body = Sikkerhetskopien er ikke ferdig. Hvis den skulle erstatte en eldre, blir den eldre liggende som den er.
# Button: doesn't quit.
backup-quit-stay = Fortsett
backup-quit-stop = Stopp og avslutt

## Restore from a Backup… (restore/): a file made with Export Backup… read, shown and put in place

# The dialog's title.
restore-title = Gjenopprett fra en sikkerhetskopi
restore-body = Legger e-posten, utkastene, kontoene, reglene og innstillingene fra en sikkerhetskopi inn i dette Sealwax. Du ser hva som er i den, før noe blir endret.
# The row that shows the chosen file's name, and what it says before one is chosen.
restore-file = Sikkerhetskopi
restore-no-file = Ingen valgt
# Button: opens the desktop's file chooser.
restore-choose = Velg fil…
# The file chooser's title, and its two choices of which files to show.
restore-chooser = Velg en sikkerhetskopi
restore-filter = Sikkerhetskopier fra Sealwax
restore-filter-all = Alle filer
# Button: reads the file. It changes nothing yet.
restore-open = Åpne kopien
restore-hint-file = Velg en fil laget med Eksporter sikkerhetskopi…, for eksempel sealwax-2026-12-15.tar.age.
restore-hint-passphrase = Skriv passordfrasen sikkerhetskopien ble laget med.
restore-hint-ready = Hele filen blir kontrollert først.
restore-wrong-passphrase = Den passordfrasen åpner ikke denne sikkerhetskopien. Se på store bokstaver, mellomrom og tastaturoppsettet, og prøv igjen.
restore-not-local = Sealwax kan ikke lese filer der. Kopier sikkerhetskopien til denne datamaskinen eller til en disk som er koblet til den, og velg den der.
restore-reading-title = Leser sikkerhetskopien
# While the passphrase is checked, which takes a moment on purpose.
restore-opening = Åpner sikkerhetskopien…
# { $percent } is a whole number, { $size } a size such as 1.2 GB.
restore-reading = { $percent } % av { $size }
restore-checking = Kontrollerer e-posten…
restore-reading-body = Ingenting på denne datamaskinen er endret ennå.
# The progress bar's name for screen readers.
restore-progress = Fremdrift
restore-stop = Stopp
# The title of the page that shows what is in the backup.
restore-review-title = Dette er i sikkerhetskopien
# { $date } is such as 15 December 2026, { $clock } such as 14:32, { $version } such as 1.8.0.
restore-made = Laget { $date } klokken { $clock } med Sealwax { $version }.
restore-made-unknown = Laget med Sealwax { $version }.
# { $messages } is backup-messages, { $size } a size such as 1.2 GB.
restore-amount = Den inneholder { $messages }, { $size } til sammen.
restore-accounts = Kontoer
restore-accounts-body = Se etter at dette er e-posttjenerne dine. De får passordene når du skriver dem inn igjen.
# { $server } is a server and its port, such as imap.example.com:993.
restore-account-in = Innkommende e-post: { $server }
restore-account-out = Utgående e-post: { $server }
restore-commands = Kommandoer i «Åpne med»
restore-commands-body = Innstillingene i sikkerhetskopien har kommandoer som kjører programmer på denne datamaskinen. De blir slått av hvis du ikke beholder dem. Behold dem bare hvis du kjenner dem.
restore-keep-commands = Behold kommandoene
# { $file } is a settings file's name, such as keys.toml or rules/work.sieve; { $mistake } is restore-mistake with a space before it, or nothing.
restore-unusable = { $file } har en feil{ $mistake }. Den blir gjenopprettet som den er, og gjelder ikke før du retter den.
# Where and what, as Sealwax says it of a settings file: "line 3, column 1: unknown key".
restore-mistake = {" "}({ $error })
restore-missing = { $count ->
    [one] Innholdet i { $count } melding eller vedlegg er ikke i sikkerhetskopien. Sealwax laster det ned igjen hvis tjeneren fortsatt har det.
   *[other] Innholdet i { $count } meldinger eller vedlegg er ikke i sikkerhetskopien. Sealwax laster dem ned igjen hvis tjeneren fortsatt har dem.
}
restore-held = { $count ->
    [one] { $count } melding ventet på å bli sendt. Den andre datamaskinen kan ha sendt den siden, så Sealwax spør deg før den blir sendt.
   *[other] { $count } meldinger ventet på å bli sendt. Den andre datamaskinen kan ha sendt dem siden, så Sealwax spør deg om hver av dem før den blir sendt.
}
restore-back-to-drafts = { $count ->
    [one] { $count } melding som ventet på å bli sendt, går tilbake til utkastene dine.
   *[other] { $count } meldinger som ventet på å bli sendt, går tilbake til utkastene dine.
}
# { $account } is the account's name or address.
restore-pop3 = { $account } sletter e-post fra POP3-tjeneren sin. Hvis du fortsetter å bruke kontoen på den andre datamaskinen også, får hver av dem bare en del av e-posten.
restore-passwords = Passord og pålogginger er ikke med i en sikkerhetskopi: hver konto spør etter sitt på nytt.
restore-copy = Dette kopierer Sealwax til denne datamaskinen. To datamaskiner blir ikke holdt like etterpå.
restore-restarts = Sealwax starter på nytt når du trykker Gjenopprett.
# Button: puts the backup in place and restarts Sealwax.
restore-restore = Gjenopprett
restore-placing-title = Gjenoppretter
restore-placing = Gjør klart til å starte Sealwax på nytt…
# A toast after the restart.
restore-done = Sikkerhetskopien er gjenopprettet. Hver konto spør etter passordet sitt på nytt.
restore-failed = Sikkerhetskopien ble ikke gjenopprettet
restore-why-busy = En annen sikkerhetskopi blir laget eller lest. Vent til den er ferdig.
restore-why-full = Det er ikke nok ledig plass på disken der Sealwax har e-posten.
# { $size } is about how much the restore takes.
restore-why-no-space = Det er ikke nok ledig plass på disken der Sealwax har e-posten: sikkerhetskopien trenger omtrent { $size } der.
restore-why-not-a-backup = Den filen er ikke en sikkerhetskopi fra Sealwax.
restore-why-newer = Et nyere Sealwax har laget denne sikkerhetskopien. Oppdater Sealwax først.
restore-why-damaged = Sikkerhetskopien er skadet eller ufullstendig, så ingenting ble hentet fra den. Hvis du har en annen kopi av filen, prøv den.
restore-why-unreadable = Filen kunne ikke leses. Disken kan være borte, eller Sealwax har ikke lov til å lese den.
# { $mistake } is restore-mistake or nothing. { $theirs } is the version that made the backup, { $ours } this one's.
restore-why-accounts = Listen over kontoer i sikkerhetskopien kan ikke leses{ $mistake }. Sealwax { $theirs } laget sikkerhetskopien, og dette er Sealwax { $ours }; hvis det andre er nyere, oppdater Sealwax først.
restore-why-store = Sikkerhetskopien kunne ikke pakkes ut i mappen der Sealwax har e-posten.
restore-why-not-empty = Dette Sealwax har en konto fra før, eller en feil i accounts.toml. En sikkerhetskopi kan bare gjenopprettes mens det ikke er noen konto.
restore-why-settings = Sealwax kunne ikke skrive innstillingene sine. Disken kan være full eller skrivebeskyttet. Ingenting er endret.
restore-why-lost = Lesingen av sikkerhetskopien stoppet uventet. Ingenting er endret.

# The window shown in place of Sealwax's own when it can't put the restored files in place at its start.
restore-blocked-title = Gjenopprettingen er ikke ferdig
restore-blocked-busy = Et annet Sealwax kjører fortsatt. Lukk det, og prøv igjen.
restore-blocked-failed = Sealwax kunne ikke flytte den gjenopprettede e-posten og innstillingene på plass. Det åpner seg når det er gjort. Ingenting er mistet: se etter at disken ikke er full eller skrivebeskyttet, og prøv igjen.
# { $error } is the system's own words, often in English.
restore-blocked-reason = Oppgitt grunn: { $error }
restore-blocked-again = Prøv igjen
restore-blocked-quit = Avslutt
restore-given-up = Sealwax har en konto på denne datamaskinen nå, eller noe av det som var gjort klart, er borte. E-posten og innstillingene dine er som de var. Du kan gjenopprette sikkerhetskopien på nytt mens det ikke er noen konto.
# Button: opens Sealwax as usual.
restore-open-sealwax = Åpne Sealwax
